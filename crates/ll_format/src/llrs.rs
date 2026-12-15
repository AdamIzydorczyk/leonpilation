//! Longsoft "llrs" resource containers (`ANIMACJE`, `ETAPY`, `SOUND`,
//! `LEVELDES`, and the HD-install twins).
//!
//! Grammar (little-endian), verified against every shipped container:
//!
//! ```text
//! header  0x00  magic "llrs"; u32 version(1); u32 capacity; u32 zero; u32 actual
//! table   0x14  capacity x 26-byte slot:
//!                 key[14] (NUL-padded; may be binary), u32 id, u32 data_off, u32 size
//!                 id: 1 = payload record, 2 = nested index block, 0 = free/padding
//! data    0x14 + 26*capacity
//! ```
//!
//! A nested index block (id == 2) is itself:
//!
//! ```text
//! u32 used_count, then (payload_len-4)/26 slot records of the same 26-byte
//! shape, where `data_off` is again ABSOLUTE in the container file and holes
//! carry id == 0. used_count counts USED records, not a prefix length.
//! ```

use crate::byte::Cursor;
use crate::error::{FormatError, Result};

pub const KEY_LEN: usize = 14;
pub const SLOT_SIZE: usize = 26;
const HEADER_SIZE: usize = 0x14;

/// One table entry, either at container level or inside a nested block.
#[derive(Clone, Debug)]
pub struct Slot {
    pub key: [u8; KEY_LEN],
    /// Printable form of the key (`None` for binary/padding keys).
    pub name: Option<String>,
    pub id: u32,
    /// Absolute byte offset into the container file.
    pub data_off: u32,
    pub size: u32,
}

impl Slot {
    fn parse(cursor: &mut Cursor<'_>) -> Result<Slot> {
        let key_bytes = cursor.bytes(KEY_LEN)?;
        let mut key = [0u8; KEY_LEN];
        key.copy_from_slice(key_bytes);
        let id = cursor.u32()?;
        let data_off = cursor.u32()?;
        let size = cursor.u32()?;
        Ok(Slot { key, name: printable_key(&key), id, data_off, size })
    }
}

fn printable_key(key: &[u8; KEY_LEN]) -> Option<String> {
    // Same rule established on the originals: a non-empty printable run
    // followed only by NUL padding.
    let end = key.iter().position(|&byte| byte == 0).unwrap_or(KEY_LEN);
    if end == 0 || !key[..end].iter().all(|byte| byte.is_ascii_graphic() || *byte == b' ') {
        return None;
    }
    if key[end..].iter().any(|&byte| byte != 0) {
        return None;
    }
    Some(String::from_utf8_lossy(&key[..end]).into_owned())
}

/// A parsed, opened container. Borrows the backing bytes.
pub struct Container<'a> {
    bytes: &'a [u8],
    capacity: u32,
    actual: u32,
    data_start: usize,
    slots: Vec<Slot>,
}

impl<'a> Container<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self> {
        let mut cursor = Cursor::new(bytes);
        let magic_bytes = cursor.bytes(4)?;
        let magic = [magic_bytes[0], magic_bytes[1], magic_bytes[2], magic_bytes[3]];
        if magic != *b"llrs" {
            return Err(FormatError::BadMagic(magic));
        }
        let version = cursor.u32()?;
        if version != 1 {
            return Err(FormatError::UnsupportedVersion(version));
        }
        let capacity = cursor.u32()?;
        let _zero = cursor.u32()?;
        let actual = cursor.u32()?;
        let data_start = HEADER_SIZE + SLOT_SIZE * capacity as usize;
        if data_start > bytes.len() {
            return Err(FormatError::OutOfRange { what: "data_start", at: 8, value: data_start as i64 });
        }
        let mut slots = Vec::new();
        for _ in 0..capacity {
            let slot = Slot::parse(&mut cursor)?;
            if slot.id != 0 && slot.size != 0 {
                let end = slot.data_off as usize + slot.size as usize;
                if slot.data_off as usize >= data_start && end <= bytes.len() {
                    slots.push(slot);
                }
            }
        }
        if slots.len() != actual as usize {
            log::warn!(
                "llrs: header claims {actual} used slots, {slots_len} validate against file bounds",
                slots_len = slots.len()
            );
        }
        Ok(Self { bytes, capacity, actual, data_start, slots })
    }

    pub fn actual(&self) -> u32 {
        self.actual
    }

    pub fn capacity(&self) -> u32 {
        self.capacity
    }

    pub fn data_start(&self) -> usize {
        self.data_start
    }

    pub fn slots(&self) -> &[Slot] {
        &self.slots
    }

    /// Case-insensitive lookup of a printable top-level key.
    pub fn find(&self, name: &str) -> Option<&Slot> {
        self.slots.iter().find(|listed| listed.name.as_deref().is_some_and(|held| held.eq_ignore_ascii_case(name)))
    }

    /// Payload bytes of a slot.
    pub fn payload(&self, slot: &Slot) -> Result<&'a [u8]> {
        let start = slot.data_off as usize;
        let end = start + slot.size as usize;
        self.bytes.get(start..end).ok_or(FormatError::OutOfRange { what: "slot payload", at: start, value: end as i64 })
    }

    /// Parse a nested index block (slot with id == 2) into its slot records.
    /// Returns every whole record in the block, including id == 0 holes;
    /// callers should skip holes.
    pub fn block(&self, slot: &Slot) -> Result<Vec<Slot>> {
        let payload = self.payload(slot)?;
        let mut cursor = Cursor::new(payload);
        let used = cursor.u32()?;
        let mut records = Vec::new();
        while cursor.remaining() >= SLOT_SIZE {
            let record = Slot::parse(&mut cursor)?;
            if record.id != 0 {
                // Offsets are absolute in the container.
                let end = record.data_off as usize + record.size as usize;
                if end > self.bytes.len() {
                    return Err(FormatError::OutOfRange {
                        what: "nested record",
                        at: record.data_off as usize,
                        value: end as i64,
                    });
                }
                records.push(record);
            }
        }
        let found = records.iter().filter(|record| record.id != 0).count();
        if found != used as usize {
            log::warn!("llrs block {:?}: header claims {used} used, {found} found", slot.name);
        }
        Ok(records)
    }

    /// Find a printable record inside a nested block.
    pub fn block_find(&self, slot: &Slot, name: &str) -> Result<Option<Slot>> {
        Ok(self
            .block(slot)?
            .into_iter()
            .find(|listed| listed.name.as_deref().is_some_and(|held| held.eq_ignore_ascii_case(name))))
    }

    /// The nested index block that carries a printable record, searching
    /// every block in the container. Iteration is the container's own slot
    /// order, so the answer is the same on every run of the same bytes.
    pub fn record_block(&self, name: &str) -> Result<Option<(Slot, Slot)>> {
        for block in self.slots.iter().filter(|listed| listed.id == 2) {
            if let Some(record) = self.block_find(block, name)? {
                return Ok(Some((block.clone(), record)));
            }
        }
        Ok(None)
    }
}
