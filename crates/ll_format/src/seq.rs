//! `.SEQ` sprite-animation blobs (the `.SEQ` records inside the llrs
//! containers; one blob = one animation, its elements are frames).
//!
//! Element grammar (verified against every shipped payload; see tests):
//!
//! ```text
//! blob     u16 frame_count; frame_count x element
//! element  u16 flags              bit0 = carries patch art, bit1 = carries shape,
//!                                 bit2 = extra words present, bit3 = row codec select
//!          u16 chunk_count, u16 tail_width, u16 shape_rows
//!                                 frame width = chunk_count*80 + tail_width
//!          i16 anchor_x, i16 anchor_y      (0x7fff sentinel = "no anchor")
//!          i16 anchor2_x, i16 anchor2_y    (0x7fff sentinel = none)
//!          [4 x u16 extra]                 when flags & 4
//!          [shape_rows x u8 left-margin][shape_rows x u8 right-margin]
//!                                 when flags & 3 and shape_rows > 0; 0xFF = empty row
//!          (chunk_count+1) x [u16 len; bytes]  unless (flags&2 && !(flags&1))
//! ```
//!
//! A frame's chunks are vertical strips placed side by side at x = 80*i;
//! each chunk is a stream of length-prefixed rows with two opcode dialects
//! selected by bit 3 of the flags (see [`RowCodec`]). The element's screen
//! origin is `(position - anchor)`; horizontal mirroring flips across the
//! full frame width — both stay engine-side decisions; this module only
//! parses and rasterizes one frame into indices + a coverage mask.

use crate::byte::Cursor;
use crate::error::{FormatError, Result};

pub const ANCHOR_NONE: i16 = 0x7fff;
const CHUNK_WIDTH: usize = 80;

/// Element flag bits (`w0`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ElementFlags(pub u16);

impl ElementFlags {
    pub const HAS_PATCH: u16 = 1;
    pub const HAS_SHAPE: u16 = 2;
    pub const HAS_EXTRA: u16 = 4;
    /// Row codec selector: set = the `Dc80` dialect, clear = `D9b8`.
    pub const CODEC_DC80: u16 = 8;

    #[inline]
    pub fn contains(self, bits: u16) -> bool {
        self.0 & bits != 0
    }
}

/// Row opcode dialect, selected per element by flag bit 3.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RowCodec {
    /// The default sprite dialect: copy/fill runs with gap and marker bytes.
    Dc80,
    /// The simpler dialect used by the player's `I.SEQ` (and a handful of
    /// other elements): plain copy runs only, larger gap advances.
    D9b8,
}

#[derive(Clone, Debug)]
pub struct SeqFrame {
    pub flags: ElementFlags,
    /// Full frame width: chunk_count*80 + tail width.
    pub width: i32,
    /// Declared shape row count (<= 0 = no shape).
    pub shape_rows: i32,
    pub anchor: Option<[i32; 2]>,
    pub anchor2: Option<[i32; 2]>,
    pub codec: RowCodec,
    pub left_margins: Option<Vec<u8>>,
    pub right_margins: Option<Vec<u8>>,
    pub chunks: Vec<(u32, u32)>,
}

/// One decoded rasterized frame: palette indices plus a coverage mask
/// (mask 0 = untouched/transparent pixel).
#[derive(Clone, Debug)]
pub struct RasterFrame {
    pub width: usize,
    pub height: usize,
    pub indices: Vec<u8>,
    pub mask: Vec<u8>,
}

pub struct SeqBlob<'a> {
    blob: &'a [u8],
    frames: Vec<SeqFrame>,
}

impl<'a> SeqBlob<'a> {
    pub fn parse(blob: &'a [u8]) -> Result<Self> {
        let mut cursor = Cursor::new(blob);
        let count = cursor.u16()?;
        let mut frames = Vec::with_capacity(count as usize);
        for index in 0..count {
            let at = cursor.pos();
            let frame = Self::parse_element(&mut cursor).map_err(|cause| annotate(cause, at, index as u32))?;
            frames.push(frame);
        }
        cursor.expect_end().map_err(|cause| annotate(cause, cursor.pos(), count as u32))?;
        Ok(Self { blob, frames })
    }

    fn parse_element(cursor: &mut Cursor<'a>) -> Result<SeqFrame> {
        let flags = ElementFlags(cursor.u16()?);
        let chunk_count = cursor.i16()?;
        let tail_width = cursor.i16()?;
        let shape_rows = cursor.i16()?;
        let anchor_pos = [cursor.i16()?, cursor.i16()?];
        let anchor2_pos = [cursor.i16()?, cursor.i16()?];
        if flags.contains(ElementFlags::HAS_EXTRA) {
            for _ in 0..2 {
                cursor.u16()?;
            }
        }

        let mut left_margins = None;
        let mut right_margins = None;
        // Verified grammar: margin lists are present whenever flags & 3 is
        // nonzero and the declared row count is positive — including plain
        // art elements that also carry a collision shape.
        if flags.0 & (ElementFlags::HAS_PATCH | ElementFlags::HAS_SHAPE) != 0 && shape_rows > 0 {
            let row_count = shape_rows as usize;
            left_margins = Some(cursor.bytes(row_count)?.to_vec());
            right_margins = Some(cursor.bytes(row_count)?.to_vec());
        }

        let mut chunks = Vec::new();
        let carries_art = !(flags.contains(ElementFlags::HAS_SHAPE) && !flags.contains(ElementFlags::HAS_PATCH));
        if carries_art && chunk_count >= 0 {
            for _ in 0..=chunk_count {
                let len = cursor.u16()? as usize;
                let off = cursor.pos() as u32;
                cursor.bytes(len)?;
                chunks.push((off, len as u32));
            }
        }

        let anchor =
            if anchor_pos[0] == ANCHOR_NONE { None } else { Some([anchor_pos[0] as i32, anchor_pos[1] as i32]) };
        let anchor2 =
            if anchor2_pos[0] == ANCHOR_NONE { None } else { Some([anchor2_pos[0] as i32, anchor2_pos[1] as i32]) };
        let codec = if flags.contains(ElementFlags::CODEC_DC80) { RowCodec::Dc80 } else { RowCodec::D9b8 };

        Ok(SeqFrame {
            width: chunk_count as i32 * CHUNK_WIDTH as i32 + tail_width as i32,
            shape_rows: shape_rows as i32,
            anchor,
            anchor2,
            codec,
            left_margins,
            right_margins,
            chunks,
            flags,
        })
    }

    pub fn frames(&self) -> &[SeqFrame] {
        &self.frames
    }

    /// Rasterize one frame into a full-frame bitmap (width = declared frame
    /// width; height = the tallest decoded chunk). Keeps the original strip
    /// coordinates so anchor arithmetic stays exactly as authored.
    pub fn render(&self, frame: &SeqFrame) -> Result<RasterFrame> {
        let mut decoded = Vec::with_capacity(frame.chunks.len());
        let mut height = 0usize;
        for (chunk_index, (off, len)) in frame.chunks.iter().enumerate() {
            let rows = decode_rows(&self.blob[*off as usize..(*off + *len) as usize], frame.codec)
                .map_err(|cause| annotate(cause, *off as usize, chunk_index as u32))?;
            height = height.max(rows.len());
            decoded.push(rows);
        }
        let width = frame.width.max(0) as usize;
        if width == 0 || height == 0 {
            return Ok(RasterFrame { width, height, indices: Vec::new(), mask: Vec::new() });
        }
        let mut indices = vec![0u8; width * height];
        let mut mask = vec![0u8; width * height];
        for (index, rows) in decoded.iter().enumerate() {
            let chunk_left = index * CHUNK_WIDTH;
            for (row, run) in rows.iter().enumerate() {
                let mut across = chunk_left as isize + run.gap.unwrap_or(0) as isize;
                for opcode in &run.ops {
                    match opcode {
                        PatchOp::Gap(amount) => across += *amount as isize,
                        PatchOp::Fill(value, length) => {
                            for _ in 0..*length {
                                paint(&mut indices, &mut mask, width, across, row, *value);
                                across += 1;
                            }
                        }
                        PatchOp::Copy(bytes) => {
                            for &value in bytes {
                                paint(&mut indices, &mut mask, width, across, row, value);
                                across += 1;
                            }
                        }
                    }
                }
            }
        }
        Ok(RasterFrame { width, height, indices, mask })
    }

    /// Per-row solid spans from the shape margins: `(row, x_start, x_end)`
    /// (inclusive); rows whose left margin is the `0xFF` empty marker are
    /// skipped. Only meaningful when the frame carries margins.
    pub fn solid_spans(frame: &SeqFrame) -> impl Iterator<Item = (usize, usize, usize)> {
        let width = frame.width.max(0);
        frame.left_margins.clone().unwrap_or_default().into_iter().enumerate().filter_map(move |(row, left_margin)| {
            if left_margin == 0xFF {
                return None;
            }
            let right_margin = frame.right_margins.as_ref()?.get(row).copied()?;
            if right_margin == 0xFF {
                return None;
            }
            let span_left = left_margin as i32;
            let span_right = width - 1 - right_margin as i32;
            if span_right < span_left {
                return None;
            }
            Some((row, span_left as usize, span_right as usize))
        })
    }

    /// The lowest solid row index ("foot line") derived from shape margins,
    /// when the frame carries a shape. Used by the cooker to sanity-check
    /// per-animation anchor consistency — the original data keeps this at a
    /// near-constant offset through a cycle; we do NOT chase its wobble.
    pub fn contact_row(frame: &SeqFrame) -> Option<usize> {
        Self::solid_spans(frame).last().map(|(row, _, _)| row)
    }
}

fn paint(indices: &mut [u8], mask: &mut [u8], canvas_width: usize, across: isize, row: usize, value: u8) {
    if across < 0 || across >= canvas_width as isize {
        return;
    }
    let index = row * canvas_width + across as usize;
    indices[index] = value;
    mask[index] = 1;
}

fn annotate(error: FormatError, at: usize, frame: u32) -> FormatError {
    match error {
        FormatError::Truncated { want, at: _, have } => FormatError::Malformed {
            what: "seq element",
            at,
            reason: format!("frame {frame}: truncated, wanted {want} bytes, had {have}"),
        },
        FormatError::Malformed { what, at: _, reason } => {
            FormatError::Malformed { what, at, reason: format!("frame {frame}: {reason}") }
        }
        other => other,
    }
}

// --- row patch codecs -----------------------------------------------------

#[derive(Clone, Debug)]
enum PatchOp {
    Copy(Vec<u8>),
    Fill(u8, usize),
    Gap(usize),
}

#[derive(Clone, Debug)]
pub struct DecodedRow {
    gap: Option<usize>,
    ops: Vec<PatchOp>,
}

/// Decode one chunk into rows. Row framing is identical in both dialects:
/// `(0x80 | len)` header, then `len` content bytes; a zero-length row is an
/// empty (fully transparent) row.
pub fn decode_rows(chunk: &[u8], codec: RowCodec) -> Result<Vec<DecodedRow>> {
    match codec {
        RowCodec::Dc80 => decode_dc80(chunk),
        RowCodec::D9b8 => decode_d9b8(chunk),
    }
}

fn decode_dc80(chunk: &[u8]) -> Result<Vec<DecodedRow>> {
    let mut cursor = Cursor::new(chunk);
    let mut rows = Vec::new();
    while !cursor.is_empty() {
        let at = cursor.pos();
        let header = cursor.u8()?;
        if header & 0x80 == 0 {
            return Err(FormatError::Malformed { what: "seq row header", at, reason: "missing high bit".into() });
        }
        let len = (header & 0x7F) as usize;
        let content = cursor.bytes(len).map_err(|cause| at_err(cause, at))?;
        let mut row = DecodedRow { gap: None, ops: Vec::new() };
        if len > 0 {
            let mut rest = &content[1..];
            row.gap = Some(content[0] as usize);
            let mut want_opcode = true;
            let mut last_was_fill = false;
            while !rest.is_empty() {
                if want_opcode {
                    let opcode = rest[0];
                    rest = &rest[1..];
                    if opcode >= 0x80 {
                        // fill: (opcode & 0x7f) copies of the next byte
                        if rest.is_empty() {
                            return Err(FormatError::Malformed {
                                what: "seq fill run",
                                at,
                                reason: "value byte missing".into(),
                            });
                        }
                        row.ops.push(PatchOp::Fill(rest[0], (opcode & 0x7F) as usize));
                        rest = &rest[1..];
                        last_was_fill = true;
                    } else {
                        // copy: exactly `opcode` literal bytes
                        if rest.len() < opcode as usize {
                            return Err(FormatError::Malformed {
                                what: "seq copy run",
                                at,
                                reason: "run exceeds row".into(),
                            });
                        }
                        row.ops.push(PatchOp::Copy(rest[..opcode as usize].to_vec()));
                        rest = &rest[opcode as usize..];
                        last_was_fill = false;
                    }
                    want_opcode = false;
                } else {
                    // marker position: chains more runs onto the row
                    let marker = rest[0];
                    rest = &rest[1..];
                    if marker >= 0x80 {
                        return Err(FormatError::Malformed {
                            what: "seq marker",
                            at,
                            reason: format!("row-header byte {marker:02x} inside content"),
                        });
                    }
                    if marker < 0x40 {
                        row.ops.push(PatchOp::Gap(marker as usize));
                        want_opcode = true;
                        continue;
                    }
                    if last_was_fill {
                        // marker 0x40..0x7f after a fill = short copy
                        let length = (marker & 0x3F) as usize;
                        if rest.len() < length {
                            return Err(FormatError::Malformed {
                                what: "seq short copy",
                                at,
                                reason: "run exceeds row".into(),
                            });
                        }
                        row.ops.push(PatchOp::Copy(rest[..length].to_vec()));
                        rest = &rest[length..];
                        last_was_fill = false;
                    } else {
                        // after a copy = short fill (value byte follows)
                        if rest.is_empty() {
                            return Err(FormatError::Malformed {
                                what: "seq short fill",
                                at,
                                reason: "value byte missing".into(),
                            });
                        }
                        row.ops.push(PatchOp::Fill(rest[0], (marker & 0x3F) as usize));
                        rest = &rest[1..];
                        last_was_fill = true;
                    }
                    want_opcode = false;
                }
            }
        }
        rows.push(row);
    }
    Ok(rows)
}

fn decode_d9b8(chunk: &[u8]) -> Result<Vec<DecodedRow>> {
    let mut cursor = Cursor::new(chunk);
    let mut rows = Vec::new();
    while !cursor.is_empty() {
        let at = cursor.pos();
        let header = cursor.u8()?;
        if header & 0x80 == 0 {
            return Err(FormatError::Malformed { what: "seq row header", at, reason: "missing high bit".into() });
        }
        let len = (header & 0x7F) as usize;
        let content = cursor.bytes(len).map_err(|cause| at_err(cause, at))?;
        let mut row = DecodedRow { gap: None, ops: Vec::new() };
        if len > 0 {
            let mut rest = &content[1..];
            row.gap = Some(content[0] as usize);
            while !rest.is_empty() {
                let count = rest[0];
                rest = &rest[1..];
                if count >= 0x80 {
                    return Err(FormatError::Malformed {
                        what: "seq copy count",
                        at,
                        reason: format!("count byte {count:02x}"),
                    });
                }
                if rest.len() < count as usize {
                    return Err(FormatError::Malformed { what: "seq copy run", at, reason: "run exceeds row".into() });
                }
                row.ops.push(PatchOp::Copy(rest[..count as usize].to_vec()));
                rest = &rest[count as usize..];
                if !rest.is_empty() {
                    let gap_byte = rest[0];
                    if gap_byte >= 0x80 {
                        return Err(FormatError::Malformed {
                            what: "seq gap",
                            at,
                            reason: format!("gap byte {gap_byte:02x}"),
                        });
                    }
                    row.ops.push(PatchOp::Gap(gap_byte as usize));
                    rest = &rest[1..];
                }
            }
        }
        rows.push(row);
    }
    Ok(rows)
}

fn at_err(error: FormatError, at: usize) -> FormatError {
    match error {
        FormatError::Truncated { want, at: _, have } => {
            FormatError::Malformed { what: "seq row", at, reason: format!("len {want} > {have}") }
        }
        other => other,
    }
}
