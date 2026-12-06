//! `*.PLT` ground-walkability files: plain-text polylines in world
//! coordinates (x right, **y down**).
//!
//! Grammar (verified on the shipped level files):
//!
//! ```text
//! file    <blank lines> count-of-polylines line
//! line    <segment-count> x,y[;|!]x,y[;|!] ... ;
//! ```
//!
//! `;` and `!` occur as exact equivalents inside one polyline; the leading
//! per-line number declares the segment count — all coordinate pairs are
//! parsed regardless, and a mismatch is reported in `segments_declared` so
//! the caller can log it.

use crate::error::{FormatError, Result};

#[derive(Clone, Debug)]
pub struct GroundPolyline {
    /// World-coordinate vertices, in order.
    pub points: Vec<[i32; 2]>,
    /// Segment count declared by the line header (may differ from reality).
    pub segments_declared: u32,
}

#[derive(Clone, Debug, Default)]
pub struct GroundDoc {
    pub polylines: Vec<GroundPolyline>,
}

pub fn parse(text: &str) -> Result<GroundDoc> {
    let mut doc = GroundDoc::default();
    let mut lines = text.lines().map(|line| line.trim()).filter(|line| !line.is_empty());
    let header = loop {
        let line = lines.next().ok_or(FormatError::Text { line: 0, reason: "no count header line".into() })?;
        if !line.starts_with('#') {
            break line;
        }
    };
    let declared: u32 = header
        .trim_end_matches(';')
        .trim()
        .parse()
        .map_err(|_| FormatError::Text { line: 1, reason: format!("bad count line {header:?}") })?;
    let mut lineno = 1;
    for line in lines {
        lineno += 1;
        let line = line.trim_end_matches(';');
        let mut words = line.split_whitespace();
        let Some(count_text) = words.next() else { continue };
        let Ok(segments_declared) = count_text.parse::<u32>() else { continue };
        let body = words.collect::<Vec<_>>().join(" ");
        let mut points = Vec::new();
        for pair in body.split([';', '!']) {
            let pair = pair.trim();
            if pair.is_empty() {
                continue;
            }
            let (across_text, line_text) =
                pair.split_once(',').ok_or(FormatError::Text { line: lineno, reason: format!("bad pair {pair:?}") })?;
            let across = across_text
                .trim()
                .parse::<i32>()
                .map_err(|_| FormatError::Text { line: lineno, reason: format!("bad x {across_text:?}") })?;
            let line = line_text
                .trim()
                .parse::<i32>()
                .map_err(|_| FormatError::Text { line: lineno, reason: format!("bad y {line_text:?}") })?;
            points.push([across, line]);
        }
        if points.len() >= 2 {
            if points.len() as u32 - 1 != segments_declared {
                log::warn!("plt line {lineno}: declares {segments_declared} segments, has {}", points.len() - 1);
            }
            doc.polylines.push(GroundPolyline { points, segments_declared });
        }
    }
    if (doc.polylines.len() as u32) < declared {
        log::warn!("plt: header declares {declared} polylines, {} parsed", doc.polylines.len());
    }
    Ok(doc)
}

/// Interpolated surface y at x across all polylines, restricted to
/// segments whose y stays within `tolerance` of `want_line` (ground-following
/// while walking). Returns the nearest such surface.
pub fn surface_at(doc: &GroundDoc, at_across: i32, want_line: i32, tolerance: i32) -> Option<i32> {
    let mut best: Option<i32> = None;
    for polyline in &doc.polylines {
        for segment in polyline.points.windows(2) {
            let [from_across, from_line] = segment[0];
            let [to_across, to_line] = segment[1];
            if to_across == from_across
                || at_across < from_across.min(to_across)
                || at_across > from_across.max(to_across)
            {
                continue;
            }
            let line = from_line + (to_line - from_line) * (at_across - from_across) / (to_across - from_across);
            if (line - want_line).abs() <= tolerance {
                best = Some(best.map_or(line, |held: i32| held.min(line)));
            }
        }
    }
    best
}

/// First surface strictly at/below `start_line` under column `x` (falling);
/// returns the highest candidate reached first.
pub fn first_below(doc: &GroundDoc, at_across: i32, start_line: i32) -> Option<i32> {
    let mut best: Option<i32> = None;
    for polyline in &doc.polylines {
        for segment in polyline.points.windows(2) {
            let [from_across, from_line] = segment[0];
            let [to_across, to_line] = segment[1];
            if to_across == from_across
                || at_across < from_across.min(to_across)
                || at_across > from_across.max(to_across)
            {
                continue;
            }
            let line = from_line + (to_line - from_line) * (at_across - from_across) / (to_across - from_across);
            if line >= start_line {
                best = Some(best.map_or(line, |held: i32| held.min(line)));
            }
        }
    }
    best
}
