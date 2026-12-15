//! The level's placed objects: the object records and the state
//! scripts behind them — timelines, asks, atc, loops, launches and
//! generators read from the record grammar.

use crate::cook::{CookError, decode_text, find_leaf_record, find_record, owning_leaf, payload};
use crate::manifest::{self, ObjectAnim, ObjectPhysics, PlacedObject, PointI32, PowerUp, SpriteSheet};
use crate::objects;
use ll_format::llrs::Container;
use ll_format::{des, mov};
use std::collections::BTreeMap;

use super::anim::{BakeCtx, loop_target};
use super::geometry::{placement_list_texts, plane_for_cell};
use super::sheets::{bake_sheet, contact_row, rest_pose_key};

/// Resolve the level's object-placement lists into world instances:
/// kind, every art state of the object's script (rest loop first), the
/// authored position, and the authored behaviour data (bounds=, scope=,
/// F/T/G physics) that makes creatures walk.
// The level's placement lists resolved into world instances in the
// one order the records give them, with the authored behaviour data
// that makes a creature walk and an attached body hang off its parent
// (docs/asset-pipeline.md, "Level descriptor reference").
#[allow(clippy::too_many_lines)]
pub(super) fn bake_objects(
    ctx: &BakeCtx<'_>,
    etapy_hd: &Container<'_>,
    level_des: &des::LevelDes,
    sheets: &mut BTreeMap<String, usize>,
    sheet_list: &mut Vec<SpriteSheet>,
    poses: &mut BTreeMap<String, Vec<(i32, i32)>>,
) -> Result<Vec<PlacedObject>, CookError> {
    let mut placements = Vec::new();
    for (cell, text) in placement_list_texts(etapy_hd, ctx.opts.level, level_des) {
        let plane = plane_for_cell(level_des.get("plany").unwrap_or(""), cell);
        placements.extend(objects::parse_placements(&text).into_iter().map(|placed| (plane, placed)));
    }

    // THE LION'S OWN PLACEMENTS. `lew=`'s fourth field names the lion's
    // own descriptor, and it is a placement record (the RAN.01 census,
    // answer 5): RAN's `lewran.des` — carried in the level's own
    // `LEW.RAN` leaf table — is `BAL_RAN,dummy,balon.mov,14520,210`, the
    // balloon his chain walks to and rides. Its lines join the bundle
    // like any other placement. A line whose position is (0,0) is a class
    // of his equipment, not a thing at the world origin — ZARIA's
    // `POCISK,kokos.ani,kokos.mov,0,0` says what his throw IS — the same
    // empty-slot reading the (0,0) pass below already gives an unclaimed
    // bird-record line. A block that carries no such record answers, it
    // is not a hole: that lion carries nothing extra and every state of
    // his comes from the third field's `.MOV` — so this speaks at
    // `debug`, and the clean-cook law stands untouched (the census's
    // honest counts keep the thirteen-target loop at its three film
    // warns). The mount rides the plane the level gives a balloon of its
    // own, or its own kind if the level placed one: it IS one of them.
    let lion_fields: Vec<&str> = level_des.get("lew").unwrap_or("").split(',').map(str::trim).collect();
    let own_record = lion_fields.get(3).copied().filter(|name| !name.is_empty() && !name.eq_ignore_ascii_case("none"));
    if let Some(name) = own_record
        && let Ok(record) = find_record(ctx.anim_hd, ctx.opts.level, name)
    {
        let text = decode_text(payload(ctx.anim_hd, &record)?);
        for placed in objects::parse_placements(&text) {
            if placed.left == 0 && placed.top == 0 {
                continue; // a class of his equipment, not a world object
            }
            let plane = placements
                .iter()
                .find(|(_, other)| other.kind.eq_ignore_ascii_case(&placed.kind))
                .or_else(|| placements.iter().find(|(_, other)| other.kind.eq_ignore_ascii_case("BAL")))
                .map_or(0, |(plane, _)| *plane);
            let mut placed = placed;
            placed.lions_own = true;
            placements.push((plane, placed));
        }
    } else if let Some(name) = own_record {
        log::debug!("the lion's own record {name} is not carried: that lion carries nothing extra");
    }

    // Group expansion: `<TOKEN>,x,y,stem.grp` headers place the members
    // written in the `.grp` record (ANIMACJE, leaf table TOKEN) at
    // offsets from the header — how the original places its pickables
    // (ZARIA.01: stick 190,210, pickaxe 2113,350) and its waterfalls
    // (ZWODOSPD 992,610 / 1090,610 / 1190,600).
    let mut expanded = Vec::new();
    for (plane, placed) in placements {
        let Some(grp) = placed.group.clone() else {
            expanded.push((plane, placed));
            continue;
        };
        let found = find_record(ctx.anim_hd, ctx.opts.level, &grp)
            .map(|record| (ctx.anim_hd, record))
            .or_else(|_| find_record(ctx.anim_cd, ctx.opts.level, &grp).map(|record| (ctx.anim_cd, record)));
        let Ok((cont, rec)) = found else {
            log::warn!("group {grp} not found ({} at {},{})", placed.kind, placed.left, placed.top);
            continue;
        };
        let text = decode_text(payload(cont, &rec)?);
        for mut state in objects::parse_placements(&text) {
            state.left += placed.left;
            state.top += placed.top;
            // Remember the header: the members of one group are one
            // authored set (the game removes the whole set together).
            state.from_group = Some((placed.left, placed.top));
            expanded.push((plane, state));
        }
    }
    let placements = expanded;

    let mut script_cache: BTreeMap<(String, String), Option<ObjectScript>> = BTreeMap::new();
    let mut out = Vec::new();
    for (plane, placed) in placements {
        // A scripted (0,0) line no animal's own record claimed: an empty
        // ammo slot, not an object at the world origin. The ones a bird's
        // record DID write come through as that animal's own — placed at
        // the animal, with `attached_to` set (`objects::parse_placements`).
        if placed.left == 0 && placed.top == 0 && matches!(placed.kind.as_str(), "POCISK" | "ZARROW") {
            continue;
        }
        // Field 1 of a placement names the ANIMACJE leaf table; art and
        // scripts resolve inside it (SEP and LICHA both own a MOVE.SEQ).
        let kind_leaf = placed.kind.to_lowercase();
        let script = match (&placed.seq_stem, &placed.mov) {
            (Some(stem), _) => Some(ObjectScript {
                leaf: kind_leaf.clone(),
                states: vec![ObjState {
                    stem: stem.clone(),
                    name: String::new(),
                    lines: Vec::new(),
                    directives: Vec::new(),
                    // A `seq=`-only placement has no script, so no state
                    // header: no `sample=` and no `time=` either.
                    sample: None,
                    time: None,
                    by_x: false,
                    // No script, so no `control=` words: nothing in the
                    // data says this placement is a body.
                    solid: None,
                    gate: None,
                    transitions: Vec::new(),
                    physics: None,
                }],
                physics: None,
            }),
            (None, Some(mov_name)) => match script_cache.get(&(kind_leaf.clone(), mov_name.clone())) {
                Some(hit) => hit.clone(),
                None => {
                    let hit = parse_object_script(ctx, &kind_leaf, mov_name);
                    script_cache.insert((kind_leaf.clone(), mov_name.clone()), hit.clone());
                    hit
                }
            },
            (None, None) => None,
        };
        let Some(script) = script else { continue };

        // Bake every art state of the script; index 0 is the rest state.
        let mut anims = Vec::new();
        for st in &script.states {
            // Leaf-qualify object sheet names: the same stem (move,
            // attack, death…) legitimately exists in several leaves.
            let sheet_name = format!("{}_{}", script.leaf, st.stem);
            let sheet_idx = match sheets.get(&sheet_name) {
                Some(index) => *index,
                None => match bake_sheet(ctx, &script.leaf, &st.stem, &sheet_name, poses) {
                    Ok(sheet) => {
                        let index = sheet_list.len();
                        sheet_list.push(sheet);
                        sheets.insert(sheet_name.clone(), index);
                        index
                    }
                    Err(_) => continue, // art hole: skip this state
                },
            };
            // Retarget to 0-based sheet indices; the authored 0 ("draw
            // nothing") and out-of-range frames are dropped.
            let frame_count = sheet_list[sheet_idx].frames.len();
            let timeline: Vec<(usize, u32, bool)> = object_timeline(&st.lines, frame_count);
            let atc = object_atc(&st.lines, &st.directives, frame_count);
            let loops = object_loops(&st.lines, &st.directives, frame_count);
            let sound = st.sample.map(|sample| (sample, object_asks(&st.lines, &st.directives, frame_count)));
            let launch = object_launch(&st.lines, &st.directives, frame_count);
            let signals = object_gen(&st.lines, &st.directives, frame_count);
            let (frame, mirrored) = timeline
                .iter()
                .find(|(index, _, _)| *index != manifest::NO_ART_FRAME)
                .map_or((0, false), |&(index, _, state)| (index as u32, state));
            anims.push(ObjectAnim {
                state: st.name.clone(),
                sheet: sheet_name,
                frame,
                mirrored,
                timeline,
                atc,
                loops,
                launch,
                sound,
                time: st.time,
                signals,
                by_x: st.by_x,
                solid: st.solid.clone(),
                gate: st.gate.clone(),
                transitions: st.transitions.clone(),
                physics: st.physics,
                contact: None,
            });
        }
        // WHERE each armed state's blow belongs: the row inside its own
        // `ATC_ON`…`ATC_OFF` window whose art is furthest out of the
        // animal's rest pose. The window's first row is the swing under
        // way, not the swing landed.
        if let Some(rest) = poses.get(&rest_pose_key(&anims)).cloned() {
            for anim in anims.iter_mut() {
                anim.contact = contact_row(poses, &rest, anim);
            }
        }
        if anims.is_empty() {
            continue;
        }

        let prop = |name: &str| {
            placed.props.iter().find(|(key, _)| key == name).map(|(_, value)| {
                value.split(',').filter_map(|sample| sample.trim().parse().ok()).collect::<Vec<i32>>()
            })
        };
        // The power-up words are TEXT properties, not number lists, so
        // they do not go through `prop`; and a level that writes them
        // writes them on a box (`power_up`, `PowerUp`).
        let power = power_up(&placed.props);
        // `sample=` is a different thing, and the shape of the data says
        // so: ZARIA.01 writes it on three placements, and the crown's is
        // NOT a power-up record — the crown writes that one word alone.
        // It is an index into the level's own sound list, so the cook
        // keeps it on the placement whatever class wrote it.
        let sound = placement_sound(&placed.props);
        let bounds = prop("bounds")
            .filter(|value| value.len() == 2)
            .map(|value| [value[0].min(value[1]), value[0].max(value[1])]);
        // Authored collision polyline: `x,y` offsets resolved to world.
        let collision = placed
            .props
            .iter()
            .find(|(key, _)| key == "collide")
            .map(|(_, value)| {
                value
                    .split(';')
                    .filter_map(|pt| {
                        let (left, top) = pt.split_once(',')?;
                        Some(PointI32 {
                            left: placed.left + left.trim().parse::<i32>().ok()?,
                            top: placed.top + top.trim().parse::<i32>().ok()?,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        out.push(PlacedObject {
            kind: placed.kind.clone(),
            pos: PointI32 { left: placed.left, top: placed.top },
            raw: placed.kind.eq_ignore_ascii_case("PICT"),
            collision,
            anims,
            bounds,
            scope: prop("scope").unwrap_or_default(),
            damage: prop("damage").into_iter().flatten().next(),
            energy: prop("energy").into_iter().flatten().next(),
            power,
            sound,
            physics: script.physics,
            group: placed.from_group.map(|(left, top)| PointI32 { left, top }),
            attached_to: placed.attached_to.map(|(left, top)| PointI32 { left, top }),
            plane: Some(plane),
            params: placed.params,
            lions_own: placed.lions_own,
        });
    }
    // Backdrop pictures first so actors draw on top of them.
    out.sort_by_key(|entry| u8::from(!entry.raw));
    Ok(out)
}

/// The sound a placement was authored to make: its own `sample=` word,
/// kept as the index into the level's sound list that it is. Read for
/// EVERY placement, not only the boxes: ZARIA.01 writes it on five, and
/// the word is not always alone — the two tool groups author it on their
/// member lines (`leaf GRABG → KIJ.GRP` / `KILOF.GRP`: `GRABOBJ,kijek.
/// seq,0,0` then `sample=10`, `FKey=3`), the crown writes it alone
/// (`sample=18`, which is why a lone `sample=` is not a power-up
/// record), and the boxes write it among their power-up words
/// (`sample=19`). The row names confirm the reading: 10 is `przedm.wav`
/// — `przedmiot`, "object", the sound of taking a thing off the map —
/// 18 is `korona.wav`, 19 is `surprise.wav`.
pub(super) fn placement_sound(props: &[(String, String)]) -> Option<u32> {
    props.iter().find(|(key, _)| key == "sample").and_then(|(_, value)| value.trim().parse::<u32>().ok())
}

/// The four power-up words of one placement, kept as the one record the
/// class's property reader reads them as (`PowerUp`: `0x3e5e0` parses
/// `sample=`, `effects=`, `count=`, `div=`, in that order, into four
/// fields of the same object). `None` is a placement that writes none
/// of them — which is every placement in the shipped levels except the
/// 50 `SURPRISE` boxes. One placement writes `sample=` alone and is
/// therefore NOT a box: ZARIA.01's `KORONA`, whose word is a sound
/// (`PlacedObject::sound`, not this record).
///
/// Two of the readings are the original's own defaults, not inventions:
/// a `count=` that is missing is no box at all, a `count=` of 0 or less
/// is a dead box (`0x3e6b6: cmp [obj+0xf2],0` → the pick does nothing),
/// and `div=` absent or ≤ 0 is forced to 1 (`0x3e637`…`0x3e64b`). The
/// letters of `effects=` are kept verbatim, upper-cased, and are not
/// interpreted: what they mean is not readable yet (see
/// `PowerUp::effects`).
pub(super) fn power_up(props: &[(String, String)]) -> Option<PowerUp> {
    let text = |name: &str| props.iter().find(|(key, _)| key == name).map(|(_, value)| value.trim().to_owned());
    if props.iter().all(|(key, _)| key != "count" && key != "effects") {
        return None;
    }
    Some(PowerUp {
        sample: text("sample").and_then(|value| value.parse().ok()).unwrap_or(0),
        effects: text("effects")
            .unwrap_or_default()
            .chars()
            .filter(|letter| letter.is_ascii_alphabetic())
            .map(|letter| letter.to_ascii_uppercase())
            .collect(),
        // Kept as authored, including 0 and a missing word: the pick
        // verb asks `cmp [obj+0xf2],0` and does NOTHING when the count
        // is gone, so an authored 0 is a dead box and this cooker
        // invents no charges. (`div=` is the one word the original's
        // own reader forces: absent or ≤ 0 becomes 1.)
        count: text("count").and_then(|value| value.parse().ok()).unwrap_or(0),
        div: text("div").and_then(|value| value.parse().ok()).filter(|divisor| *divisor > 0).unwrap_or(1),
    })
}

/// A parsed object script: its art states in document order (the game's
/// own first art state is the rest pose — alphabetical order would pick
/// a worm's A_ATAK over its A_RUN), and the locomotion parameters of
/// its walking (BY_X) state.
#[derive(Clone)]
pub(super) struct ObjectScript {
    /// Leaf the script (and therefore its art) actually lives in.
    leaf: String,
    states: Vec<ObjState>,
    physics: Option<ObjectPhysics>,
}

/// Authored frame lines of a state: (1-based index, mirror, step).
/// The step is a duration in ms for time-fed states, or a per-frame
/// distance threshold in px when the state is BY_X.
pub(super) type FrameLines = Vec<(u32, bool, u32)>;

/// Bake authored frame lines into a playable timeline: 1-based indices
/// map to sheet frames; a `0,duration` pacing line becomes a
/// [`manifest::NO_ART_FRAME`] hold (draw nothing new, keep the current
/// picture — every shipped object loop ends with one, e.g. the fish's
/// `0,4400,GOTO 2` rests at its surface-ring frames between leaps);
/// indices outside the sheet are dropped.
pub(super) fn object_timeline(lines: &FrameLines, frame_count: usize) -> Vec<(usize, u32, bool)> {
    lines
        .iter()
        .filter_map(|(frame, mirrored, duration)| match *frame {
            0 => Some((manifest::NO_ART_FRAME, *duration, *mirrored)),
            frame if (frame as usize) <= frame_count => Some(((frame - 1) as usize, *duration, *mirrored)),
            _ => None,
        })
        .collect()
}

/// Whether a row asks for the sound its state names: the `smpauto` word
/// on it. PR-432's read of the verb table — `smp` plays a row written on
/// the line, `smpauto` plays the `sample=` the state header carries — and
/// every `sample=` in the shipped scripts is paired with a row written
/// this way, so the word is where the sound belongs, not the state's
/// first frame.
pub(super) fn asks_for_its_sound(directives: &[String]) -> bool {
    directives.iter().any(|directive| directive.eq_ignore_ascii_case("smpauto"))
}

/// The rows of one of these states that ask for its sound, numbered in
/// the COOKED timeline exactly as [`object_atc`] numbers its windows: a
/// word written on a row the sheet cannot draw is a word nobody hears.
/// Empty means the state names a sound and writes no row for it.
pub(super) fn object_asks(lines: &FrameLines, directives: &[Vec<String>], frame_count: usize) -> Vec<usize> {
    let mut rows = Vec::new();
    let mut row = 0usize;
    for (line, words) in lines.iter().zip(directives) {
        if line.0 != 0 && (line.0 as usize) > frame_count {
            continue;
        }
        if asks_for_its_sound(words) {
            rows.push(row);
        }
        row += 1;
    }
    rows
}

/// The attack windows one of these states arms for itself: `ATC_ON`
/// opens a hit, `ATC_OFF` closes it — the same words the lion's states
/// write, and an animal's `A_ATAK` is no different: `PAJAKZ.MOV` ends
/// its `-7,400,ATC_ON` … `-12,400,ATC_OFF` at the last row its spider
/// draws, `NOS.MOV` closes its charge at `-8,400,ATC_OFF`. Rows are
/// numbers in the COOKED timeline, so the words are read off the rows
/// that survive `object_timeline`: a directive written on a row the
/// sheet cannot draw is a word nobody hears. A window the state opens
/// and never closes stays open to its last row, as the lion's does.
pub(super) fn object_atc(lines: &FrameLines, directives: &[Vec<String>], frame_count: usize) -> Vec<(usize, usize)> {
    let mut windows = Vec::new();
    let mut armed: Option<usize> = None;
    let mut row = 0usize;
    for (line, words) in lines.iter().zip(directives) {
        if line.0 != 0 && (line.0 as usize) > frame_count {
            continue;
        }
        for directive in words {
            if directive.eq_ignore_ascii_case("ATC_ON") {
                armed.get_or_insert(row);
            } else if directive.eq_ignore_ascii_case("ATC_OFF")
                && let Some(from) = armed.take()
            {
                windows.push((from, row));
            }
        }
        row += 1;
    }
    if let Some(from) = armed {
        windows.push((from, row.saturating_sub(1)));
    }
    windows
}

/// The row loops one of these states writes for itself: `GOTO n`,
/// `GOTO_REL n`, `GOTOREL n` — the state saying "these rows again". Read
/// off the rows that survive [`object_timeline`], exactly as
/// [`object_atc`] reads its words, so a jump written on a row the sheet
/// cannot draws is a word nobody hears.
pub(super) fn object_loops(lines: &FrameLines, directives: &[Vec<String>], frame_count: usize) -> Vec<(usize, usize)> {
    let mut jumps = Vec::new();
    let mut row = 0usize;
    for (line, words) in lines.iter().zip(directives) {
        if line.0 != 0 && (line.0 as usize) > frame_count {
            continue;
        }
        if let Some(to) = loop_target(words, row) {
            jumps.push((row, to));
        }
        row += 1;
    }
    jumps
}

/// The `F dx,dy` words one state writes, each with the row that wrote it
/// — rows numbered the way [`object_timeline`] numbers them, so a row the
/// sheet cannot draw does not move a word off its row. Only the throw
/// word is read here; the state's own `F=`/`T=`/`G=` line is the
/// object's physics and is carried in [`ObjectAnim::physics`].
pub(super) fn object_launch(
    lines: &FrameLines,
    directives: &[Vec<String>],
    frame_count: usize,
) -> Vec<(usize, f32, f32)> {
    let mut flings = Vec::new();
    let mut row = 0usize;
    for (line, words) in lines.iter().zip(directives) {
        if line.0 != 0 && (line.0 as usize) > frame_count {
            continue;
        }
        if let Some((dx, dy)) = commanded_launch(words) {
            flings.push((row, dx, dy));
        }
        row += 1;
    }
    flings
}

/// The `F dx,dy` a frame row writes: the velocity the body takes at that
/// row. The `.MOV` parser splits the line on commas, so the word's two
/// numbers arrive as two directive pieces (`"F 1200"`, `"-300"`) — the
/// same comma-split shape [`commanded_pull`] puts back together.
pub(super) fn commanded_launch(directives: &[String]) -> Option<(f32, f32)> {
    let joined = directives.join(",");
    let (head, rest) = joined.split_once(' ')?;
    if head != "F" {
        return None;
    }
    let (dx, dy) = rest.split_once(',')?;
    Some((dx.trim().parse().ok()?, dy.trim().parse().ok()?))
}

/// The `GEN <command>` words one state writes, each with the row that
/// wrote it — rows numbered the way [`object_atc`] numbers its windows.
/// The word is the level signalling the engine from inside an animation;
/// its command is carried verbatim and read by the game, exactly as the
/// `WAIT …` gate word is carried for the game to answer. The one this
/// cook found first is ZARIA.02's `[A_DEAD]`: `GEN AC_SHOW_CROWN` on
/// its first row and `GEN AC_XCHG_LEVEL` on its last. The `.MOV`
/// parser splits on commas, so the whole `GEN …` phrase is one piece.
pub(super) fn object_gen(lines: &FrameLines, directives: &[Vec<String>], frame_count: usize) -> Vec<(usize, String)> {
    let mut signals = Vec::new();
    let mut row = 0usize;
    for (line, words) in lines.iter().zip(directives) {
        if line.0 != 0 && (line.0 as usize) > frame_count {
            continue;
        }
        for directive in words {
            if directive.len() > 4 && directive[..4].eq_ignore_ascii_case("GEN ") {
                signals.push((row, directive[4..].trim().to_string()));
            }
        }
        row += 1;
    }
    signals
}

/// One art state of an object script as parsed from its .MOV.
#[derive(Clone)]
pub(super) struct ObjState {
    stem: String,
    name: String,
    lines: FrameLines,
    /// The directive words written on each line, in the same order as
    /// `lines` — `ATC_ON`/`ATC_OFF` (the state arming its own attack),
    /// `WAIT …`, `GOTO …`, `I dx,dy`, `smpauto`. Kept apart from the
    /// rows because the rows are re-indexed by `object_timeline` and the
    /// words belong to the row they were written on.
    directives: Vec<Vec<String>>,
    by_x: bool,
    /// The SOLID-family word this state's `control=` writes, verbatim
    /// (`SOLID`, `SEMI_SOLID`, `SOLID2`), `None` when it writes none:
    /// whether the object is a body WHILE IN THIS STATE. Carried as
    /// written because the words differ in what they do — a plain
    /// `SOLID` neither gives way, `SEMI_SOLID` mostly does — and that
    /// difference belongs to the game, not to the cook.
    solid: Option<String>,
    /// First row's WAIT condition ("K_GEN1", "K_NEVER", …), if any.
    gate: Option<String>,
    /// The row of the level's sound list this state names with
    /// `sample=`, if it names one. Paired with the rows that write
    /// `smpauto` when the animation is built — see [`ObjectAnim::sound`].
    sample: Option<u32>,
    /// `time=N` on the state header, verbatim — see [`ObjectAnim::time`].
    time: Option<u32>,
    /// Transition lines (target state, condition), verbatim.
    transitions: Vec<(String, String)>,
    /// This state's own `F`/`T`/`G` words: the physics the object
    /// obeys while it is in this state, which the shipped scripts write
    /// out per state (a stone holds still but falls in `A_STOP`, and
    /// rolls down the cliff in `A_GO`).
    physics: Option<ObjectPhysics>,
}

pub(super) fn parse_object_script(ctx: &BakeCtx<'_>, kind_leaf: &str, mov_name: &str) -> Option<ObjectScript> {
    // The script lives in the leaf the placement names (its art tables
    // live there too); a flat scan is only a fallback — and then the
    // OWNING leaf wins (SEP2.MOV lives in leaf SEP).
    let mut found =
        find_leaf_record(ctx.anim_hd, ctx.opts.level, kind_leaf, mov_name).map(|record| (ctx.anim_hd, record)).or_else(
            |_| find_leaf_record(ctx.anim_cd, ctx.opts.level, kind_leaf, mov_name).map(|record| (ctx.anim_cd, record)),
        );
    if found.is_err() {
        found = find_record(ctx.anim_hd, ctx.opts.level, mov_name)
            .map(|record| (ctx.anim_hd, record))
            .or_else(|_| find_record(ctx.anim_cd, ctx.opts.level, mov_name).map(|record| (ctx.anim_cd, record)));
    }
    let (container, slot) = found.ok()?;
    // Art resolves in the leaf the PLACEMENT names — that is where its
    // class's tables live (GWIAZDKI owns a ZARIA.SEQ even when its
    // script zaria01.mov lives under SURPRISE: the same script drives
    // both, the class picks the art). The owner of the mov only wins
    // when the placement's kind names no leaf table at all.
    let names_leaf = container.find(ctx.opts.level).is_some()
        && [ctx.anim_hd, ctx.anim_cd].iter().any(|container| find_record(container, ctx.opts.level, kind_leaf).is_ok());
    let leaf = if names_leaf {
        kind_leaf.to_owned()
    } else if container.find(ctx.opts.level).is_some() {
        owning_leaf(container, ctx.opts.level, mov_name).unwrap_or_else(|| kind_leaf.to_owned())
    } else {
        kind_leaf.to_owned()
    };
    let script = mov::parse(&decode_text(payload(container, &slot).ok()?)).ok()?;
    let mut states = Vec::new();
    let mut physics = None;
    for name in &script.order {
        let mstate = &script.states[name];
        let Some(stem) = mstate.seq.as_deref().map(str::to_lowercase) else { continue };
        let lines =
            mstate.frames.iter().map(|flag| (flag.frame_index_1based, flag.mirrored, flag.duration_ms)).collect();
        // The words written on each row, kept in the rows' own order:
        // `ATC_ON`/`ATC_OFF` arm the state's hit, `WAIT …` gates it,
        // `I dx,dy` moves it, `smpauto` sounds it. They belong to the
        // row they were written on, and `object_timeline` renumbers the
        // rows, so they are carried beside them rather than inside them.
        let directives = mstate.frames.iter().map(|flag| flag.directives.clone()).collect();
        let by_x = mstate.control_flags.iter().any(|flag| flag == "BY_X");
        // The SOLID-family word, as written: which of them it is changes
        // what the contact does, and that is the game's question, so the
        // word is copied rather than read here.
        let solid = mstate
            .control_flags
            .iter()
            .find(|flag| matches!(flag.as_str(), "SOLID" | "SOLID2" | "SEMI_SOLID"))
            .cloned();
        // The first row's WAIT directive gates the state: it holds the
        // rest pose until the named condition (K_GEN1 = lion contact).
        let gate = mstate.frames.first().and_then(|flag| {
            flag.directives.iter().find_map(|directive| directive.strip_prefix("WAIT ").map(str::to_owned))
        });
        let transitions =
            mstate.transitions.iter().map(|(target, _, conditions)| (target.clone(), conditions.clone())).collect();
        // The sound this state names, and the rows that ask for it, are
        // carried apart because `object_timeline` renumbers the rows —
        // the same reason the `ATC_ON` words are.
        let sample = mstate.sample;
        let time = mstate.time;
        // The physics this state itself commands, when it writes any.
        let state_physics = match (mstate.f, mstate.t, mstate.g) {
            (Some(accel), Some(cap), Some(gravity)) => Some(ObjectPhysics {
                accel: [accel[0] as f32, accel[1] as f32],
                cap: [cap[0] as f32, cap[1] as f32],
                gravity: [gravity[0] as f32, gravity[1] as f32],
            }),
            _ => None,
        };
        states.push(ObjState {
            stem,
            name: name.clone(),
            lines,
            directives,
            by_x,
            solid,
            gate,
            sample,
            time,
            transitions,
            physics: state_physics,
        });
        // The walking/moving state drives the physics: its own rows
        // command a gait (`owns_a_movers_gait`), with the authored F
        // (accel), T (speed cap) and G (gravity).
        if physics.is_none()
            && let Some(gait) = state_physics.as_ref().filter(|gait| owns_a_movers_gait(&mstate.control_flags, gait))
        {
            physics = Some(*gait);
        }
    }
    (!states.is_empty()).then_some(ObjectScript { leaf, states, physics })
}

/// What makes the body this script drives a mover: the control word the
/// record writes (`BY_X`), the authored hostile flag (`DANGER` — the
/// fish, `BY_TIME|DANGER`), or the gait its own rows command: an
/// `F`/`T` pair with a number that moves it.
///
/// ENGINE LAW (2026-12-06, the RAN.01 census answer 4,
/// docs/roadmap/v0.3-0.9.md). The record this extends is the one this
/// file wrote — physics from `BY_X` or `DANGER` only — and the record it
/// answers is RAN.01's `chmury.des`: 184 placements of kind `ZWIERZ`,
/// each with `damage=100`, `bounds=40,6550`, `scope=0,0` and `energy=150`
/// authored, walking `chmura1.mov`'s `[A_RUN] BY_TIME F=-10,0 T=5,5`.
/// The patrol box, the damage and the energy are an animal's own words;
/// only the two control words failed to reach them, so every cloud
/// arrived with no physics and the load said `creatures alive: 0`. A gait
/// that commands speed IS locomotion, whatever word controls its clock.
/// The animated-backdrop answer is untouched by this: RAN.01's bats
/// (`niet1/2*.mov`), smoke, lava and lightning, and the `ANIBACK` cells
/// of every level, command no `F` and no `T` at all — a loop of pictures,
/// which stays the decor it is.
pub(super) fn owns_a_movers_gait(control_flags: &[String], gait: &ObjectPhysics) -> bool {
    control_flags.iter().any(|flag| flag == "BY_X" || flag == "DANGER") || (gait.accel[0] != 0.0 || gait.cap[0] != 0.0)
}
