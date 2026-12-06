//! Minimal bounds-checked little-endian cursor over a byte slice.

use crate::error::{FormatError, Result};

#[derive(Clone, Copy)]
pub struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn at(data: &'a [u8], pos: usize) -> Self {
        Self { data, pos }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    pub fn is_empty(&self) -> bool {
        self.pos >= self.data.len()
    }

    pub fn slice(&self, range: std::ops::Range<usize>) -> Result<&'a [u8]> {
        self.data.get(range.clone()).ok_or(FormatError::Truncated {
            want: range.end,
            at: self.pos,
            have: self.data.len(),
        })
    }

    fn take(&mut self, count: usize) -> Result<&'a [u8]> {
        if self.data.len() - self.pos < count {
            return Err(FormatError::Truncated { want: count, at: self.pos, have: self.data.len() - self.pos });
        }
        let taken = &self.data[self.pos..self.pos + count];
        self.pos += count;
        Ok(taken)
    }

    pub fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    pub fn u16(&mut self) -> Result<u16> {
        let bytes = self.take(2)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    pub fn i16(&mut self) -> Result<i16> {
        Ok(self.u16()? as i16)
    }

    pub fn u32(&mut self) -> Result<u32> {
        let bytes = self.take(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    pub fn bytes(&mut self, count: usize) -> Result<&'a [u8]> {
        self.take(count)
    }

    /// Reject any unread trailing data.
    pub fn expect_end(&self) -> Result<()> {
        if self.pos != self.data.len() {
            return Err(FormatError::Malformed {
                what: "record",
                at: self.pos,
                reason: format!("{} trailing bytes", self.data.len() - self.pos),
            });
        }
        Ok(())
    }
}
