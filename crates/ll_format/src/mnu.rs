//! `*.MNU` menu-menu definitions: the plain-text screen lists the HD
//! containers carry (`hd/ANIMACJE/MENU/GLOWNE.MNU`, every level block's
//! `PAUZA.MNU` …). Unlike every other record, an `.MNU` is not a
//! picture or a table: it is a SCREEN — what stands behind it, which
//! pictures live on it, where they stand, and which key answers which
//! of them.
//!
//! Grammar (verified against all 66 records the two HD containers
//! carry, 2026-12-03 — 6 in `ANIMACJE/MENU`, the rest in the level
//! blocks of `ETAPY` and `ANIMACJE` and in `ETAPY/CHEATS`):
//!
//! ```text
//! file    line*
//! line    `;` text                a comment, e.g. `;Esc` naming the key below
//!       | name `=` file           background · palette · mask · cursor
//!       | name `=` n `,` n       default · key
//!       | name `=` n `,` n `,` file              static · arrow · anime · canime · _select
//!       | name `=` n `,` n `,` file `,` n       button · _vol · _calibrate · arrow · anime
//! ```
//!
//! The numbers are the record's own: an x,y offset (every `.SEQ` the
//! HD records place carries the offset 0,0 — the picture's own anchor
//! is what stands it), a key code, an argument whose meaning belongs to
//! its kind (a button's answer id, a slider's track length or row, an
//! animation's speed). No kind is validated here: the engine reads what
//! it has a law for and passes the rest over — an unknown kind is the
//! data's, not an error of the reader's. A comment line is dropped: it
//! labels the line below it for a human (`;Esc` before `key=27,1`), and
//! `key=` already carries the key itself.

use crate::error::{FormatError, Result};

/// One line of a menu definition, its fields as written. `value` is the
/// single name for a one-name line; the record's `x`/`y` pair — read
/// here as `left`/`top` — which every other form
/// carries; `file` the named record; `arg` the trailing number. Fields
/// a form does not carry stay `None` — they were not written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MnuEntry {
    /// The kind word before `=`: `background`, `button`, `key`, …
    pub kind: String,
    pub value: Option<String>,
    pub left: i32,
    pub top: i32,
    pub file: Option<String>,
    pub arg: Option<i32>,
}

/// One screen: the record's own lines, in the record's own order. A
/// screen's name is its file stem, which is what the containers call
/// the screen (`GLOWNE`, `OPCJE`, `PAUZA`, `CHEAT00`, …).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MnuScreen {
    pub entries: Vec<MnuEntry>,
}

impl MnuScreen {
    /// Every line of one kind, in order — the shape every reader here
    /// asks for (`entries_of("arrow")`, `entries_of("key")`).
    pub fn entries_of(&self, kind: &str) -> impl Iterator<Item = &MnuEntry> {
        self.entries.iter().filter(move |entry| entry.kind == kind)
    }
}

pub fn parse(text: &str) -> Result<MnuScreen> {
    let mut screen = MnuScreen::default();
    for (offset, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        let lineno = offset + 1;
        let bad = |reason: String| FormatError::Text { line: lineno, reason };
        let (kind, rest) = line.split_once('=').ok_or_else(|| bad(format!("no '=' in {line:?}")))?;
        let kind = kind.trim().to_owned();
        if kind.is_empty() {
            return Err(bad(format!("no kind word in {line:?}")));
        }
        let parts: Vec<&str> = rest.split(',').map(str::trim).collect();
        let number = |text: &str| text.parse::<i32>().map_err(|_| bad(format!("bad number {text:?} in {line:?}")));
        let entry = match parts.len() {
            // `background=back.pcx` — one name, no place.
            1 if !parts[0].is_empty() => {
                MnuEntry { kind, value: Some(parts[0].to_owned()), left: 0, top: 0, file: None, arg: None }
            }
            // `key=27,1`, `default=100,60` — a pair of plain numbers.
            2 => MnuEntry { kind, value: None, left: number(parts[0])?, top: number(parts[1])?, file: None, arg: None },
            // `static=0,0,pomoc00.seq` — a place and a record.
            3 => MnuEntry {
                kind,
                value: None,
                left: number(parts[0])?,
                top: number(parts[1])?,
                file: Some(parts[2].to_owned()),
                arg: None,
            },
            // `button=0,0,plok.seq,1` — and what its record answers with.
            4 => MnuEntry {
                kind,
                value: None,
                left: number(parts[0])?,
                top: number(parts[1])?,
                file: Some(parts[2].to_owned()),
                arg: Some(number(parts[3])?),
            },
            _ => return Err(bad(format!("unrecognized form {line:?}"))),
        };
        screen.entries.push(entry);
    }
    Ok(screen)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The map's own screen, as `hd/ANIMACJE/MENU/GLOWNE.MNU` writes
    /// it — the full text of that record, which this repository carries
    /// (docs/provenance.md names the container's SHA-256). Every line
    /// form the grammar claims, and the ORDER is the record's: eleven
    /// chapter arrows, four corner buttons, the Esc answer.
    #[test]
    fn the_map_screen_parses_as_written() {
        let text = "background=back.pcx\r\nmask=mask.pcm\r\npalette=back.pal\r\ncursor=mouse.seq\r\ndefault=100,60\r\narrow=0,0,level01.seq,11\r\nbutton=0,0,wyjscie.seq,1\r\n;Esc\r\nkey=27,1\r\n";
        let screen = parse(text).expect("the map screen parses");
        assert_eq!(screen.entries_of("background").next().unwrap().value.as_deref(), Some("back.pcx"));
        assert_eq!(screen.entries_of("mask").next().unwrap().value.as_deref(), Some("mask.pcm"));
        assert_eq!(
            screen.entries_of("default").next().unwrap(),
            &MnuEntry { kind: "default".into(), value: None, left: 100, top: 60, file: None, arg: None }
        );
        assert_eq!(
            screen.entries_of("arrow").next().unwrap(),
            &MnuEntry {
                kind: "arrow".into(),
                value: None,
                left: 0,
                top: 0,
                file: Some("level01.seq".into()),
                arg: Some(11),
            }
        );
        assert_eq!(screen.entries_of("button").count(), 1);
        assert_eq!(screen.entries_of("key").next().unwrap().left, 27);
        // The comment is dropped, and it is the ONLY line dropped: an
        // `.MNU` keeps every other line, in order.
        assert_eq!(screen.entries.len(), 8);
    }

    /// The options form's two sliders: the ONLY places in all 66 records
    /// that carry a non-zero offset, and the reason the engine's own
    /// measured slider rows can be checked against the records instead
    /// of the picture (`_music_vol=199,81,scroll.seq,70`).
    #[test]
    fn the_options_sliders_keep_their_places() {
        let text = "_music_vol=199,81,scroll.seq,70\n_sfx_vol=200,101,scroll.seq,71\n_joystick_calibrate=0,0,kalib.seq,2\nkey=27,0\n";
        let screen = parse(text).expect("the form parses");
        let vol = |kind: &str| {
            let entry = screen.entries_of(kind).next().unwrap();
            (entry.left, entry.top, entry.file.clone().unwrap(), entry.arg.unwrap())
        };
        assert_eq!(vol("_music_vol"), (199, 81, "scroll.seq".into(), 70));
        assert_eq!(vol("_sfx_vol"), (200, 101, "scroll.seq".into(), 71));
        assert_eq!(
            vol("_joystick_calibrate"),
            (0, 0, "kalib.seq".into(), 2),
            "a four-field line whose offset is zero reads the same"
        );
    }

    /// The pause screen: three lines, no background, no comments — the
    /// minimal screen parses too. A stray line without `=` is the one
    /// thing that stops a parse, said with its line number.
    #[test]
    fn a_pause_screen_and_a_broken_one() {
        let screen = parse("anime=0,0,pauza.seq,2\nkey=0,1\n").expect("the pause screen parses");
        assert_eq!(screen.entries.len(), 2);
        let error = parse("anime=0,0,pauza.seq,2\ngarbage\n").expect_err("a line without '=' is refused");
        assert!(matches!(error, FormatError::Text { line: 2, .. }), "the line is named: {error}");
    }
}
