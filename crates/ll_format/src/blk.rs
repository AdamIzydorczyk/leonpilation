//! `*.BLK` blockade files: the walls of a level's `blokady=` entry.
//!
//! Grammar, read the way the original reads it: the reference build's
//! `ll_blkreg_parse` is a port of the engine's scanner (0x49920) run over
//! ONE token cursor, so the file is a STREAM OF INTEGERS and not a set of
//! lines —
//!
//! ```text
//! file    count [ x,y,len ]*
//! ```
//!
//! the count first, then that many triples; anything past the count is not
//! read, and a triple whose numbers are missing keeps the zero the
//! engine's record constructor wrote. One record is a VERTICAL wall: its
//! `x`, its TOP `y`, and how far DOWN it runs (`len`, so the face covers
//! `y..y+len`). The shipped set writes one triple per line and every file
//! carries exactly `1+3*count` integers; negative lengths also occur, and
//! the engine's y test is an overlap of both ends symmetrically, so the
//! face here is the span between `y` and `y+len` either way.

use crate::error::{FormatError, Result};

/// One `blokady` record, exactly as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blockade {
    /// The face: a vertical barrier at this world x.
    pub x: i32,
    /// Its top y (y down).
    pub y: i32,
    /// How far down it runs from `y`.
    pub len: i32,
}

/// The wall the record covers: `(x, top, bottom)`, sign-normalised.
pub fn face(b: &Blockade) -> (i32, i32, i32) {
    let (lo, hi) = if b.len < 0 {
        (b.y + b.len, b.y)
    } else {
        (b.y, b.y + b.len)
    };
    (b.x, lo, hi)
}

/// Every record the file declares. Err only when the file is not a
/// blokady file at all — no leading number, the same answer the original's
/// loader gives (it reports nothing about a short file and reads no further).
pub fn parse(text: &str) -> Result<Vec<Blockade>> {
    let mut numbers = numbers(text);
    let count = numbers.next().ok_or(FormatError::Text {
        line: 0,
        reason: "no count header".into(),
    })?;
    if count < 0 {
        return Err(FormatError::Text {
            line: 0,
            reason: format!("negative record count {count}"),
        });
    }
    // A short file keeps the zero the engine's record constructor wrote
    // for every number it never reached, exactly as its loader does.
    let mut out = Vec::with_capacity(count as usize);
    for _ in 0..count {
        out.push(Blockade {
            x: numbers.next().unwrap_or(0),
            y: numbers.next().unwrap_or(0),
            len: numbers.next().unwrap_or(0),
        });
    }
    Ok(out)
}

/// The integers of a stream, in order: an optional sign and digits, with
/// everything else (commas, newlines, spaces) a separator.
fn numbers(text: &str) -> Numbers<'_> {
    Numbers { text, at: 0 }
}

struct Numbers<'a> {
    text: &'a str,
    at: usize,
}

impl Iterator for Numbers<'_> {
    type Item = i32;

    fn next(&mut self) -> Option<i32> {
        let bytes = self.text.as_bytes();
        while self.at < bytes.len() {
            let sign = match bytes[self.at] {
                b'-' => -1,
                b'+' | b'0'..=b'9' => 1,
                _ => {
                    self.at += 1;
                    continue;
                }
            };
            let start = if bytes[self.at].is_ascii_digit() {
                self.at
            } else {
                self.at + 1
            };
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            if end == start {
                self.at += 1;
                continue; // a lone sign: not a number
            }
            let digits = self.text[start..end].parse::<i32>().ok()?;
            self.at = end;
            return Some(sign * digits);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blokady_file_is_a_count_and_that_many_triples() {
        // ZARIA.01's `zar.blk` verbatim: the world's two faces, one wall
        // inside the third waterfall's column, and three at the cliff top
        // behind the boulders.
        let text = "6\n0,0,700\n2240,0,700\n1299,341,118\n1462,244,28\n1540,194,27\n1620,0,200\n";
        let walls = parse(text).expect("a blokady file");
        assert_eq!(walls.len(), 6, "the count it declares, no more");
        assert_eq!(walls[2], Blockade { x: 1299, y: 341, len: 118 });
        assert_eq!(face(&walls[2]), (1299, 341, 459), "the face it covers");
    }

    #[test]
    fn separators_do_not_matter_and_a_short_file_keeps_zeros() {
        // The engine scans one token cursor: the same numbers written any
        // other way are the same file.
        let walls = parse(" 2 100,300,50 \n 200\n400 \n").expect("a stream of numbers");
        assert_eq!(
            walls,
            vec![
                Blockade { x: 100, y: 300, len: 50 },
                Blockade { x: 200, y: 400, len: 0 }
            ],
            "two records, the second with no length"
        );
        assert!(parse("\n").is_err(), "no count is not a blokady file");
        assert_eq!(
            face(&Blockade { x: 100, y: 500, len: -100 }),
            (100, 400, 500),
            "a negative length is the same face, read the other way"
        );
    }
}
