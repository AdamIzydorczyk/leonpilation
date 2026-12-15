//! The animation bake: `BakeCtx` and the one pass that reads a
//! level's ANIMACJE states into `ObjectAnim` rows — loops, commands
//! and pulls as their records write them.

use crate::cook::{CookError, decode_text, find_record, payload};
use crate::manifest::{ObjectPhysics, SpriteSheet, StateTimeline};
use ll_format::llrs::Container;
use ll_format::{des, mov, pal};
use std::collections::BTreeMap;
use std::path::Path;

use super::CookOptions;
use super::entities::asks_for_its_sound;
use super::locate::fmt_err;
use super::pixels::pal_rgb;
use super::sheets::bake_sheet;

/// Bake sprite sheets for every SEQ stem the .MOV state machine references,
/// plus one timeline per state that plays a sheet.
/// Everything the sprite bakers need that is shared across levels and
/// stages: both ANIMACJE trees (CD art, HD scripts) and the level
/// palette. Bundling it keeps the bake functions under the argument
/// limit instead of growing signatures every time a stage needs one more.
pub(super) struct BakeCtx<'a> {
    pub(super) opts: &'a CookOptions<'a>,
    pub(super) level_dir: &'a Path,
    pub(super) anim_cd: &'a Container<'a>,
    pub(super) anim_hd: &'a Container<'a>,
    pub(super) palette: Vec<[u8; 3]>,
}

impl<'a> BakeCtx<'a> {
    pub(super) fn new(
        opts: &'a CookOptions<'a>,
        level_dir: &'a Path,
        anim_cd: &'a Container<'a>,
        anim_hd: &'a Container<'a>,
        palette: &pal::Palette,
    ) -> Self {
        Self { opts, level_dir, anim_cd, anim_hd, palette: pal_rgb(palette) }
    }
}

#[allow(clippy::too_many_arguments)]
// Baking every `.SEQ` of the level in one pass: art is looked up in
// the CD tree first and the HD tree after, the palette is resolved
// once, and the rest frame of each loop stays first
// (docs/asset-pipeline.md, "The pipeline's laws").
#[allow(clippy::too_many_lines)]
pub(super) fn bake_animations(
    ctx: &BakeCtx<'_>,
    level_des: &des::LevelDes,
    sheets: &mut BTreeMap<String, usize>,
    sheet_list: &mut Vec<SpriteSheet>,
    timelines: &mut Vec<StateTimeline>,
    poses: &mut BTreeMap<String, Vec<(i32, i32)>>,
) -> Result<(), CookError> {
    // `lew=Class,LeafBlock,Script.MOV,Script.DES` — the leaf table names
    // the hero's own art tables.
    let lew = level_des.get("lew").unwrap_or("");
    let fields: Vec<&str> = lew.split(',').map(str::trim).collect();
    let leaf = fields[1].to_lowercase();
    let script_name = fields.get(2).copied().unwrap_or("lew.mov");
    let mov_rec = find_record(ctx.anim_hd, ctx.opts.level, script_name)?;
    let script = mov::parse(&decode_text(payload(ctx.anim_hd, &mov_rec)?)).map_err(fmt_err(script_name))?;

    // The states this record declares. A `TARGET(ROW)=COND` line is only
    // a hand-off when TARGET is one of them: `[A_DRAP]`'s `time=350`
    // reaches the parser as a line whose target is `time`, and that is a
    // property of the state, not a state it hands to.
    for (state, mstate) in &script.states {
        let Some(stem) = mstate.seq.as_deref().map(str::to_lowercase) else { continue };
        if mstate.frames.is_empty() {
            continue;
        }
        let sheet_idx = match sheets.get(&stem) {
            Some(index) => *index,
            None => {
                let sheet = bake_sheet(ctx, &leaf, &stem, &stem, poses)?;
                sheet_list.push(sheet);
                let index = sheet_list.len() - 1;
                sheets.insert(stem.clone(), index);
                index
            }
        };
        let frame_count = sheet_list[sheet_idx].frames.len();
        // NOTE: unlike object scripts (see `object_timeline`), the lion's
        // `0,duration` pacing rows are dropped here: the hero's timing is
        // separately tuned and window-verified (`lion` module), not fed
        // by the row clock, so the authored holds must not change it.
        let mut timeline: Vec<(usize, u32)> = Vec::new();
        // An `m dx,dy` word on a frame row moves the BODY while that row's
        // art is drawn. Kept with the row it belongs to: `A_KILOF`, the
        // pickaxe climb, is the only lion state that writes one, and its
        // whole climb is those words (`10,300,m 9,-40`).
        let mut moves: Vec<(usize, i32, i32)> = Vec::new();
        let mut loops: Vec<(usize, usize)> = Vec::new();
        // ATC_ON arms the state's attack, ATC_OFF disarms it; paired as
        // they are written, inclusive. This is how the original lets a
        // hit land — damage flows only through these windows.
        let mut atc: Vec<(usize, usize)> = Vec::new();
        // `smpauto` on a row is the script asking for the sound its
        // `sample=` names, on THAT row: the sword of `[A_FIGHT]` is
        // asked from two rows because the state swings twice, the
        // pickaxe of `[A_KILOF]` from one row the state's own loop
        // reaches twice. See `StateTimeline::sound`.
        let mut asked: Vec<usize> = Vec::new();
        // An `s <stem> <frame>,<dur>` line names the art for its OWN row,
        // which may be a different sheet than the state's `seq=`. Carried
        // as `(row, sheet)` and checked against the sheet it names — see
        // [`StateTimeline::art`]. ZARIA.01's `[A_TO_BOR]` sits down on
        // `idle` and takes up his radio on `borring`; the frames of those
        // five rows were being checked against `idle`, which has more
        // frames than `borring`, so nothing looked wrong and the picture
        // was simply the wrong art.
        let mut art: Vec<(usize, String)> = Vec::new();
        let mut pull: Vec<(usize, f32, f32)> = Vec::new();
        let mut armed: Option<usize> = None;
        for frame in &mstate.frames {
            let Some(frame_index) = frame.frame_index_1based.checked_sub(1) else { continue };
            let frame_index = frame_index as usize;
            // This row's sheet: found or baked exactly like the state's
            // own, because a state that names art the level does not carry
            // is a data error either way.
            let switch = match frame.art_stem.as_deref() {
                Some(stem) => {
                    let stem = stem.to_lowercase();
                    let index = match sheets.get(&stem) {
                        Some(index) => *index,
                        None => {
                            let sheet = bake_sheet(ctx, &leaf, &stem, &stem, &mut BTreeMap::new())?;
                            sheet_list.push(sheet);
                            let index = sheet_list.len() - 1;
                            sheets.insert(stem, index);
                            index
                        }
                    };
                    Some((index, sheet_list[index].name.clone()))
                }
                None => None,
            };
            let frame_count = match switch {
                Some((index, _)) => sheet_list[index].frames.len(),
                None => frame_count,
            };
            if frame_index >= frame_count {
                continue;
            }
            let row = timeline.len();
            if let Some((_, name)) = switch {
                art.push((row, name));
            }
            if asks_for_its_sound(&frame.directives) {
                asked.push(row);
            }
            if let Some(mv) = commanded_move(&frame.directives) {
                moves.push((row, mv.0, mv.1));
            }
            if let Some(pl) = commanded_pull(&frame.directives) {
                pull.push((row, pl.0, pl.1));
            }
            if let Some(to) = loop_target(&frame.directives, row) {
                loops.push((row, to));
            }
            for directive in &frame.directives {
                if directive.eq_ignore_ascii_case("ATC_ON") {
                    armed.get_or_insert(row);
                } else if directive.eq_ignore_ascii_case("ATC_OFF")
                    && let Some(from) = armed.take()
                {
                    atc.push((from, row));
                }
            }
            timeline.push((frame_index, frame.duration_ms));
        }
        // An attack armed but never disarmed stays armed to the state's
        // last row — that is what the script wrote, and the original's
        // getter reads the window open until the state ends.
        if let Some(from) = armed {
            atc.push((from, timeline.len() - 1));
        }
        // A loop that jumps past the rows this state actually has is
        // dropped with the rest of what the sheet cannot draw.
        loops.retain(|&(_, to)| to < timeline.len());
        // The hand-offs the state's own lines name — `A_FIGHT_END(1)
        // =AC_BREAK_NEXT`, `A_FG_PACKA(x)=K_FIRE` — in the order the
        // record wrote them. Which state an attack hands to, and which
        // key keeps it running, is the record's business: the packa's
        // answer is not the machete's.
        let transitions: Vec<(String, Option<String>, String)> =
            mstate.transitions.iter().filter(|(target, _, _)| script.states.contains_key(target)).cloned().collect();
        // A line that draws no art but writes a directive is the script
        // speaking to the object, not to the animator: `0,0,pos 1020,692`
        // places the body, `0,0,ldir` turns it. Kept verbatim, in the
        // order they appear; the `0,400` rows without a directive stay
        // dropped with the rest of the hero's authored holds.
        let commands: Vec<String> = mstate
            .frames
            .iter()
            .filter(|frame| frame.frame_index_1based == 0 && !frame.directives.is_empty())
            .map(|frame| frame.directives.join(",")) // the parser split on ',': put it back
            .collect();
        if !timeline.is_empty() {
            timelines.push(StateTimeline {
                state: state.clone(),
                sheet: sheet_list[sheet_idx].name.clone(),
                timeline,
                art,
                commands,
                moves,
                loops,
                transitions,
                pull,
                atc,
                // A state with no `sample=` asks for nothing, whatever
                // its rows say; one that names a sound and writes no
                // `smpauto` row keeps an empty list, which the game
                // reads as "ask it at the first row".
                sound: mstate.sample.map(|sample| (sample, asked)),
                time: mstate.time,
                // The `F`/`T`/`G` the state's header commands, carried
                // like an object script's — the ride runs by them and
                // the RAN.01 census answer 5 forbids inventing a gait
                // the record already wrote (`FORMAT_VERSION` 43).
                physics: match (mstate.f, mstate.t, mstate.g) {
                    (Some(accel), Some(cap), Some(gravity)) => Some(ObjectPhysics {
                        accel: [accel[0] as f32, accel[1] as f32],
                        cap: [cap[0] as f32, cap[1] as f32],
                        gravity: [gravity[0] as f32, gravity[1] as f32],
                    }),
                    _ => None,
                },
            });
        }
    }
    Ok(())
}

/// The row a `GOTO n` / `GOTO_REL n` / `GOTOREL n` word jumps back to, as
/// an index into the rows kept here. The absolute spelling numbers its
/// rows from 1. A relative word counts back from the row that wrote it:
/// `[A_DEAD]` of `SEP.MOV` ends `-12,400,GOTO_REL -3`, which names its
/// own last four rows — the bird hanging under its parachute, over and
/// over, and NOT the standing and tumbling rows before them. ENGINE
/// READING of the spellings: the shipped scripts write all three and never
/// disagree about which row is meant, and a negative number cannot name a
/// row from 1.
pub(super) fn loop_target(directives: &[String], current: usize) -> Option<usize> {
    let joined = directives.join(",");
    let (head, rest) = joined.split_once(' ')?;
    if head != "GOTO" && head != "GOTO_REL" && head != "GOTOREL" {
        return None;
    }
    let target: i64 = rest.trim().parse().ok()?;
    if target > 0 { (target as usize).checked_sub(1) } else { current.checked_sub((-target) as usize) }
}

/// The `m dx,dy` a frame row commands the body, when it writes one. The
/// `.MOV` parser splits a frame line on commas, so the word's two numbers
/// arrive as two directive pieces (`"m 9"`, `"-40"`): put them back the
/// way `commands` does.
pub(super) fn commanded_move(directives: &[String]) -> Option<(i32, i32)> {
    let joined = directives.join(",");
    let (head, rest) = joined.split_once(' ')?;
    if head != "m" {
        return None;
    }
    let (dx, dy) = rest.split_once(',')?;
    Some((dx.trim().parse().ok()?, dy.trim().parse().ok()?))
}

/// The `FC dx,dy` word on a frame row: the state's request on the
/// engine's PULL channel, kept with the row that wrote it (see
/// `StateTimeline::pull`). Same comma-split shape as `m`.
pub(super) fn commanded_pull(directives: &[String]) -> Option<(f32, f32)> {
    let joined = directives.join(",");
    let (head, rest) = joined.split_once(' ')?;
    if head != "FC" {
        return None;
    }
    let (dx, dy) = rest.split_once(',')?;
    Some((dx.trim().parse().ok()?, dy.trim().parse().ok()?))
}
