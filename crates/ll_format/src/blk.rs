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
//! engine's record constructor wrote. One record is a VERTICAL wall: the
//! three integers are its face, its TOP line and how far DOWN it runs, so
//! the face covers `top..top+length` (the record's own column names are
//! `x,y,len`, as the grammar above keeps them; `Blockade` carries the
//! words). The shipped set writes one triple per line and every file
//! carries exactly `1+3*count` integers; negative lengths also occur, and
//! the engine's line test is an overlap of both ends symmetrically, so the
//! face here is the span between `top` and `top+length` either way.

use crate::error::{FormatError, Result};

/// One `blokady` record, exactly as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blockade {
    /// The face: the world across it stands at.
    pub face: i32,
    /// Its top line (the line grows down).
    pub top: i32,
    /// How far down it runs from `top`.
    pub length: i32,
}

/// The wall the record covers: `(face, from_line, to_line)`, sign-normalised.
pub fn face(blockade: &Blockade) -> (i32, i32, i32) {
    let (from_line, to_line) = if blockade.length < 0 {
        (blockade.top + blockade.length, blockade.top)
    } else {
        (blockade.top, blockade.top + blockade.length)
    };
    (blockade.face, from_line, to_line)
}

/// Every record the file declares. Err only when the file is not a
/// blokady file at all — no leading number, the same answer the original's
/// loader gives (it reports nothing about a short file and reads no further).
pub fn parse(text: &str) -> Result<Vec<Blockade>> {
    let mut numbers = numbers(text);
    let count = numbers.next().ok_or(FormatError::Text { line: 0, reason: "no count header".into() })?;
    if count < 0 {
        return Err(FormatError::Text { line: 0, reason: format!("negative record count {count}") });
    }
    // A short file keeps the zero the engine's record constructor wrote
    // for every number it never reached, exactly as its loader does.
    let mut out = Vec::with_capacity(count as usize);
    for _ in 0..count {
        out.push(Blockade {
            face: numbers.next().unwrap_or(0),
            top: numbers.next().unwrap_or(0),
            length: numbers.next().unwrap_or(0),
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
            let start = if bytes[self.at].is_ascii_digit() { self.at } else { self.at + 1 };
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
        assert_eq!(walls[2], Blockade { face: 1299, top: 341, length: 118 });
        assert_eq!(face(&walls[2]), (1299, 341, 459), "the face it covers");
    }

    #[test]
    fn separators_do_not_matter_and_a_short_file_keeps_zeros() {
        // The engine scans one token cursor: the same numbers written any
        // other way are the same file.
        let walls = parse(" 2 100,300,50 \n 200\n400 \n").expect("a stream of numbers");
        assert_eq!(
            walls,
            vec![Blockade { face: 100, top: 300, length: 50 }, Blockade { face: 200, top: 400, length: 0 }],
            "two records, the second with no length"
        );
        assert!(parse("\n").is_err(), "no count is not a blokady file");
        assert_eq!(
            face(&Blockade { face: 100, top: 500, length: -100 }),
            (100, 400, 500),
            "a negative length is the same face, read the other way"
        );
    }
}
