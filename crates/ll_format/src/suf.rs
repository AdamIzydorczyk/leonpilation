//! `*.SUF` ceiling files: the roofs of a level's `sufity=` entry.
//!
//! The same shape as a `.BLK` file (see [`crate::blk`]) — the level's
//! descriptor names one record and the file is a stream of integers:
//!
//! ```text
//! file    count [ x,y,width ]*
//! ```
//!
//! One record is a HORIZONTAL ceiling: at line `y`, from x `x` across
//! `width` px. Where a wall's third number runs DOWN, this one runs
//! ACROSS — `ran.suf` is `1` then `20,100,28800` on a world 28880 px
//! wide: one span starting 20 px in from the world's left face, where
//! `ran.blk` puts the faces at -1 and 28880. Read as a run down, 28 800
//! from y=100 on a level 400 tall says nothing; across, it is the
//! ride's roof and the sky's edge the RAN.01 census read
//! (docs/roadmap/v0.3-0.9.md, answers 4 and 5, 2026-12-06). `kara.suf`
//! and the three `sufity.des` files write the same shape, and
//! `none.des` — the record the other levels name — is `0`: no ceiling.

use crate::error::Result;

/// One `sufity` record, exactly as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ceiling {
    /// Where the span starts, across.
    pub left: i32,
    /// The line the ceiling is at.
    pub top: i32,
    /// How far across it runs from `left`.
    pub width: i32,
}

/// Every record the file declares. The stream grammar is the wall
/// file's — one count, then triples — and only the meaning of the
/// third number differs (across, not down).
pub fn parse(text: &str) -> Result<Vec<Ceiling>> {
    Ok(crate::blk::parse(text)?
        .into_iter()
        .map(|wall| Ceiling { left: wall.face, top: wall.top, width: wall.length })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RAN.01's `ran.suf` verbatim — the record that opened this file
    /// (the RAN.01 census answers 4 and 5) — and KARA.07's, which the
    /// same reading carries without asking anything of it yet.
    #[test]
    fn a_sufity_file_is_a_count_and_that_many_spans() {
        let ceilings = parse("1\r\n20,100,28800\r\n").expect("ran.suf");
        assert_eq!(ceilings, vec![Ceiling { left: 20, top: 100, width: 28800 }]);
        let kara = parse("3\n0,0,1600\n125,290,10\n1535,40,10\n").expect("kara.suf");
        assert_eq!(kara.len(), 3, "the count it declares, no more");
        assert_eq!(kara[1], Ceiling { left: 125, top: 290, width: 10 });
    }

    /// `none.des` is a real record — the number 0 — so every level
    /// naming it parses clean and says nothing.
    #[test]
    fn none_des_is_the_record_zero() {
        assert_eq!(parse("0\r\n").expect("none.des"), Vec::new());
    }
}
