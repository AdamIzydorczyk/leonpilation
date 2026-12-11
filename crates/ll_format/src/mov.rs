//! `*.MOV` object scripts: plain-text state machines ("A_WALK", "A_JUMP", …).
//!
//! Grammar (verified on the shipped scripts; unknown lines are collected for
//! diagnostics, never fatal):
//!
//! ```text
//! file     state-name declaration lines (bare identifiers)
//!          then `[STATE]` blocks:
//! block    control=<flag|flag|...> | F=a,b | T=a,b | G=a,b | seq=<stem>
//!          | sample=N | transition lines `STATE[(start)] = COND`
//!          | frame lines `idx,duration[,directive...]`
//!          | art-switch frame lines `s <stem> idx,duration[,directive...]`
//! COND     comma = AND, `|` = OR, `!` = NOT over condition tokens
//! ```
//!
//! Frame lines index the current `seq=` blob's frames; the original 1-based
//! indexing is preserved verbatim here (`frame_index_1based`) — the mapping
//! onto actual frames is a documented heuristic performed by the cooker,
//! which logs anything out of range. Frame durations and the F/T/G physics
//! numbers are kept as **legacy hints**: the engine runs on its own clean
//! physics constants and its own animation timings (a level manifest may
//! copy these numbers, but nothing in the engine interprets their original
//! units).

use std::collections::BTreeMap;

use crate::error::Result;

#[derive(Clone, Debug, Default)]
pub struct MovState {
    pub name: String,
    pub control_flags: Vec<String>,
    /// Raw `F=a,b` / `T=a,b` / `G=a,b` physics words, kept verbatim.
    pub f: Option<[i32; 2]>,
    pub t: Option<[i32; 2]>,
    pub g: Option<[i32; 2]>,
    /// Art stem selected by `seq=` (names a `<stem>.SEQ` in the leaf table).
    pub seq: Option<String>,
    pub sample: Option<u32>,
    /// `time=N` on the state header: a countdown the state holds for
    /// itself, which one of its `TARGET(ROW)=AC_TIME` lines is written to
    /// act on. The unit is not readable from the shipped data — this is
    /// the only word in the scripts that is not frames, milliseconds or a
    /// pixel count — so the value is carried, not interpreted here. The
    /// pair form — a state writing two numbers, RAN.01's `[A_FLY_WUL]`
    /// with `time=90,120` beside its idle edge — carries nothing: no u32
    /// reads it, and the one engine reading of that word states its own
    /// reading at the record it reads it from (`lion::RIDE_-
    /// IDLE_WAIT_SECONDS`, docs/roadmap/v0.3-0.9.md Pass XXIX).
    pub time: Option<u32>,
    /// Transitions: `(target_state, authored start row or None, condition text)`.
    pub transitions: Vec<(String, Option<String>, String)>,
    pub frames: Vec<MovFrameLine>,
    pub properties: Vec<(String, String)>,
}

#[derive(Clone, Debug)]
pub struct MovFrameLine {
    /// 1-based frame index into the current art blob. The authored sign is
    /// not an index: a negative number means the SAME frame drawn mirrored
    /// (verified against the original blitter, PR-49/FUN_00051660);
    /// 0 = draw no element.
    pub frame_index_1based: u32,
    /// True when the authored line was negative (mirrored drawing).
    pub mirrored: bool,
    /// Nominal duration in milliseconds, as authored (validated/clamped later).
    pub duration_ms: u32,
    /// Art stem from an `s <stem>` prefixed line, if any.
    pub art_stem: Option<String>,
    /// Trailing directive tokens, kept verbatim for engine-side mapping.
    pub directives: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct MovScript {
    /// State names declared before the blocks (the game's own enumeration).
    pub declared: Vec<String>,
    pub states: BTreeMap<String, MovState>,
    /// State names in document order — the game reads the script top-down;
    /// the first art state is usually the rest/idle pose, so alphabetical
    /// map order is NOT a substitute.
    pub order: Vec<String>,
    /// Lines the parser did not recognize — surfaced for logging.
    pub ignored: Vec<(usize, String)>,
}

pub fn parse(text: &str) -> Result<MovScript> {
    let mut out = MovScript::default();
    let mut current: Option<MovState> = None;
    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|header| header.strip_suffix(']')) {
            if let Some(state) = current.take() {
                out.order.push(state.name.clone());
                out.states.insert(state.name.clone(), state);
            }
            current = Some(MovState { name: name.trim().to_string(), ..Default::default() });
            continue;
        }
        let state = match current.as_mut() {
            Some(state) => state,
            None => {
                // Declaration-section identifier (or junk before any block).
                if is_ident(line) {
                    out.declared.push(line.to_string());
                } else {
                    out.ignored.push((lineno, raw.to_string()));
                }
                continue;
            }
        };

        if line.starts_with("s ") {
            // art-switch frame line: `s <stem> <idx>,<dur>[,directives...]`
            let mut parts = line.splitn(3, ' ').filter(|part| !part.is_empty());
            let stem = parts.nth(1).unwrap_or_default().to_string();
            if let Some(rest) = parts.next() {
                if let Some(frame_line) = parse_frame_line(rest) {
                    state.frames.push(MovFrameLine { art_stem: Some(stem), ..frame_line });
                } else {
                    out.ignored.push((lineno, raw.to_string()));
                }
            }
            continue;
        }

        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim();
            match key {
                "control" => {
                    state.control_flags = value.split('|').map(|flag| flag.trim().to_string()).collect();
                }
                "F" | "T" | "G" => {
                    let pair = parse_pair(value);
                    match key {
                        "F" => state.f = pair,
                        "T" => state.t = pair,
                        _ => state.g = pair,
                    }
                }
                "seq" => state.seq = Some(value.trim().to_string()),
                "sample" => state.sample = value.trim().parse().ok(),
                // A number the state holds for itself, not a state it
                // hands to: `[A_WAIT] time=350` on the level's boxes and
                // `[A_DRAP] time=350` on the lion's rest are both read
                // this way, and the hand-off each one belongs to is a
                // separate line naming a state that exists (`A_TO_BOR(1)
                // =AC_TIME`). Left in `transitions`, the parser invents a
                // state called `time` — which is what this engine did
                // until its box-pop law read the number back out of the
                // wrong list.
                "time" => state.time = value.trim().parse().ok(),
                _ => {
                    // transition: TARGET[(start)] = COND — only when the key
                    // is an identifier once any (start) suffix is stripped.
                    let (target, start) = match key.split_once('(') {
                        Some((written, rest)) => {
                            (written.trim().to_string(), rest.strip_suffix(')').map(str::to_string))
                        }
                        None => (key.to_string(), None),
                    };
                    if is_ident(&target) {
                        state.transitions.push((target, start, value.trim().to_string()));
                    } else {
                        state.properties.push((key.to_string(), value.trim().to_string()));
                    }
                }
            }
            continue;
        }

        if let Some(frame_line) = parse_frame_line(line) {
            state.frames.push(frame_line);
            continue;
        }

        out.ignored.push((lineno, raw.to_string()));
    }
    if let Some(state) = current.take() {
        out.order.push(state.name.clone());
        out.states.insert(state.name.clone(), state);
    }
    Ok(out)
}

fn parse_frame_line(text: &str) -> Option<MovFrameLine> {
    let mut parts = text.split(',');
    // Authored sign = mirror flag, magnitude = the 1-based index.
    let signed_index: i32 = parts.next()?.trim().parse().ok()?;
    let duration_ms: u32 = parts.next()?.trim().parse().ok()?;
    let directives =
        parts.map(|directive| directive.trim().to_string()).filter(|directive| !directive.is_empty()).collect();
    Some(MovFrameLine {
        frame_index_1based: signed_index.unsigned_abs(),
        mirrored: signed_index < 0,
        duration_ms,
        art_stem: None,
        directives,
    })
}

fn parse_pair(value: &str) -> Option<[i32; 2]> {
    let mut parts = value.split(',');
    let across = parts.next()?.trim().parse().ok()?;
    let down = parts.next()?.trim().parse().ok()?;
    Some([across, down])
}

fn is_ident(text: &str) -> bool {
    !text.is_empty()
        && !text.contains(',')
        && text.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.')
}
