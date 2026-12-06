//! `*.DES` text records — two distinct dialects:
//!
//! **Level descriptor** (`LEVELDES/<CHAPTER>.DES`): flat `key=value` lines
//! wiring a level together (`tlo`, `main_back`, `speed`, `pozycja`, `lew`,
//! `platformy`, `paleta`, `animacje`/`zwierzaki`/`ani_plat`, `belka`, …).
//!
//! A third, tiny dialect is the HUD belt the descriptor names via
//! `belka=` (`BELKA.DES` inside the level's ETAPY block) — see
//! [`parse_hud`].
//! Values are kept verbatim; interpretation belongs to the loader/cooker.
//!
//! **Placement files** (`ANI*.DES`, `ZWIERZ*.DES` referenced from the level
//! descriptor): a count line followed by placement entries —
//!
//! ```text
//! count
//! class,dummy,script.mov,x,y      object placement (5 fields)
//! LEAF,name.seq,x,y               static single image (3 fields)
//! (entries authored at 0,0 follow another entry and are attached CHILDREN
//!  of it — parsed and linked, never placed at the world origin)
//! ```
//!
//! then indented property lines (`damage=`, `bounds=`, `scope=`, `energy=`,
//! `sample=`, `effects=`, `count=`) attached to the preceding entry.

use crate::error::{FormatError, Result};

// --- level descriptor ------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct LevelDes {
    pub entries: Vec<(String, String)>,
}

impl LevelDes {
    pub fn parse(text: &str) -> Result<Self> {
        let mut entries = Vec::new();
        for (lineno, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            let (key, value) = line
                .split_once('=')
                .ok_or(FormatError::Text { line: lineno, reason: format!("no '=' in {line:?}") })?;
            entries.push((key.trim().to_string(), value.trim().to_string()));
        }
        Ok(Self { entries })
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.iter().find(|(written, _)| written.eq_ignore_ascii_case(key)).map(|(_, value)| value.as_str())
    }
}

// --- placement files -------------------------------------------------------

#[derive(Clone, Debug)]
pub struct PlacedObject {
    /// Class token (`RYBA`, `LICHA`, `PICT`, …; verbatim).
    pub class: String,
    /// Script/art fields as authored (`dummy,script.mov` or `name.seq`).
    pub art: Vec<String>,
    pub left: i32,
    pub top: i32,
    /// Properties from the following `key=value` lines.
    pub props: Vec<(String, String)>,
    /// True for entries authored at (0,0): attached to the previous entry.
    pub is_child_of_previous: bool,
}

#[derive(Clone, Debug, Default)]
pub struct PlacementDoc {
    pub entries: Vec<PlacedObject>,
}

pub fn parse_placement(text: &str) -> Result<PlacementDoc> {
    let mut doc = PlacementDoc::default();
    let mut lines = text.lines().map(|line| line.trim()).filter(|line| !line.is_empty());
    let header =
        lines.next().ok_or(FormatError::Text { line: 0, reason: "placement file without count line".into() })?;
    let declared: u32 = header
        .trim_end_matches(';')
        .parse()
        .map_err(|_| FormatError::Text { line: 0, reason: format!("bad count {header:?}") })?;
    for (offset, line) in lines.enumerate() {
        let lineno = offset + 1;
        if line.contains('=') && !line.contains(',') {
            // property line attached to the last entry
            let (key, value) = line.split_once('=').unwrap();
            match doc.entries.last_mut() {
                Some(entry) => entry.props.push((key.trim().to_string(), value.trim().to_string())),
                None => {
                    return Err(FormatError::Text { line: lineno, reason: "property before any entry".into() });
                }
            }
            continue;
        }
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        let (class, art, left, top) = match fields.len() {
            5 => (
                fields[0].to_string(),
                vec![fields[1].to_string(), fields[2].to_string()],
                parse_coord(fields[3], lineno)?,
                parse_coord(fields[4], lineno)?,
            ),
            4 => (
                fields[0].to_string(),
                vec![fields[1].to_string()],
                parse_coord(fields[2], lineno)?,
                parse_coord(fields[3], lineno)?,
            ),
            3 => (
                "PICT".to_string(),
                vec![fields[0].to_string()],
                parse_coord(fields[1], lineno)?,
                parse_coord(fields[2], lineno)?,
            ),
            field_count => {
                return Err(FormatError::Text {
                    line: lineno,
                    reason: format!("{field_count} fields in placement line {line:?}"),
                });
            }
        };
        let is_child = left == 0 && top == 0 && !doc.entries.is_empty();
        doc.entries.push(PlacedObject { class, art, left, top, props: Vec::new(), is_child_of_previous: is_child });
    }
    let placed = doc.entries.iter().filter(|entry| !entry.is_child_of_previous).count() as u32;
    if placed > declared {
        log::warn!("placement: header declares {declared}, found {placed}");
    }
    Ok(doc)
}

fn parse_coord(field: &str, line: usize) -> Result<i32> {
    field.trim().parse().map_err(|_| FormatError::Text { line, reason: format!("bad coord {field:?}") })
}

// --- HUD belt (`belka.des`, the level descriptor's `belka=`) ---------------

/// One authored interface element: art file + its top-left on the
/// 320x200 game screen. Shipped belts lay out the energy head and
/// lives digits bottom-left, and the item slot (frame, count
/// digits, coconut icon) bottom-right — exactly what the reference
/// videos show.
#[derive(Clone, Debug)]
pub struct HudItem {
    pub left: i32,
    pub top: i32,
    /// Art file as authored (`energia.seq`, verbatim).
    pub name: String,
    /// The optional numeric prefix before the name (`10 energia.seq`):
    /// the original's frame/state count for that art.
    pub frames_hint: Option<u32>,
}

/// A whole belt, as authored: the placements, and the switches.
#[derive(Clone, Debug)]
pub struct Belt {
    pub items: Vec<HudItem>,
    /// `key=value` lines the belt carries — `crown=on` in ZARIA.02,
    /// a switch the authored game asks its interface to hold. This
    /// reading keeps them named, not guessed past; acting on one is
    /// the level work that owns that switch.
    pub switches: Vec<(String, String)>,
}

/// Grammar (verified against the belts of BOTH shipped levels):
///
/// ```text
/// x,y
/// [N ]name.seq
/// key=value     (a switch, seen first in ZARIA.02's belt)
/// ```
pub fn parse_hud(text: &str) -> Result<Belt> {
    let mut items = Vec::new();
    let mut switches = Vec::new();
    let mut pending: Option<(i32, i32)> = None;
    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some((left_text, top_text)) = line.split_once(',') {
            pending = Some((parse_coord(left_text, lineno)?, parse_coord(top_text, lineno)?));
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let word = |candidate: &str| {
                !candidate.is_empty()
                    && !candidate.contains(char::is_whitespace)
                    && candidate.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
            };
            if word(key) && word(value) {
                switches.push((key.to_owned(), value.to_owned()));
                continue;
            }
        }
        let (frames_hint, name) = match line.split_once(char::is_whitespace) {
            Some((hint, rest)) => match hint.trim().parse::<u32>() {
                Ok(frames) => (Some(frames), rest.trim()),
                Err(_) => (None, line),
            },
            None => (None, line),
        };
        let (left, top) = pending
            .take()
            .ok_or(FormatError::Text { line: lineno, reason: "art line without a preceding coordinate".into() })?;
        items.push(HudItem { left, top, name: name.to_owned(), frames_hint });
    }
    Ok(Belt { items, switches })
}
