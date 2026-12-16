//! Level environmental hazards: volcanoes, chain-hung anchors, ceiling drips,
//! storm lightning, and painted solid rock faces.

use super::{FightState, boxes_hit, separate_from_body};
use crate::creatures::UNPRICED_HAZARD_PRICE;
use crate::lion::{Lion, PHYS_DT};
use crate::present::{lion_body, plane_shift};
use crate::{kind_of, placed_picture_box, rides_a_plane, rows, sound};
use ll_format::manifest::PlacedObject;

/// THE LEVEL'S VOLCANOES RUN THE STATE CHAINS THEIR OWN RECORDS WRITE, AND
/// THE STATE THEY ARE ON DECIDES THE ANSWER (the user, 2026-12-07, at
/// RAN.01, in two orders the same day, the second read with the first in
/// it: "volcanos should be solid", then "now its blocking at the end on
/// lava from volcanno, but shouldn't, lava should be penetrable, but
/// eruptions should be with some interval to not give demage every time and
/// give oportunity to move without hurt").
///
/// THE INTERVAL IS IN THE LEVEL, NOT IN THIS ENGINE. `wulkany.des` and
/// `DYMY.DES` write these placements a chain of art states with hand-offs,
/// not a strip: the geyser at (12 930,230) is `[A_RUN]` — four rows of
/// 500 ms drawing 45…49 px of cone — `=AC_TIME→ [A_HIGH]`, eight rows of
/// 500 ms drawing 185…213 px of column, `=AC_TIME→ [A_RUN]` again; the lava
/// channel at (14 459,281) is `[A_RUN]`(11…14 px) `=AC_TIME→ [A_MIDDLE]`
/// (73…179) `=K_GEN1→ [A_RUN1]`(11…14) `=AC_TIME→ [A_HIGH]`(217…235)
/// `=AC_TIME→ [A_RUN]`. So a geyser is a cone for 2 s and a column for 4,
/// a channel throws a column that stands until the lion is in it, and the
/// cycles run 6 s to 25 s of the rows' own milliseconds (measured over the
/// shipped bundle's 14 volcanoes, 2026-12-07). `step_the_volcano_cycle`
/// plays those rows at those durations and follows those edges: `AC_TIME` is
/// the state's own clock running out — the reading `gadgets` already runs
/// for the level's trees — and `K_GEN1` is contact with the lion, the
/// engine's standing mapping for that key (`ll_format::manifest::ObjectAnim::
/// transitions`), which is how the class itself says an eruption that burned
/// him has thrown what it had. A state that names no hand-off keeps its last
/// row, as `rows::Tempo::LegacyHold` means elsewhere.
///
/// ONE CLOCK FOR THE PICTURE AND THE BODY: the physics runs that chain and
/// `present::volcano_sprite` draws the row it reached, so the box below is
/// always the picture the player is steering by — the law this file has
/// always had for the class, now with the states the records authored
/// instead of the first one looped for ever.
///
/// What the state is telling, the level's own art says: the state drawing
/// the SHORTEST pictures is the placement's vent, its `cone`, and every
/// state above that line is what it throws. So ONE question, for every
/// placement of the class:
///
/// - **AT ITS VENT** the machine stands: `gejzer` and `kamole` are faces of
///   the level's ground for a walk and a ride alike, on the same
///   `separate_from_body` the animals' bodies answer, with the same
///   exception (a surface at or under his feet is a thing he is above, not a
///   thing in his way). `lawa` at its vent is a channel on the ground and
///   stops nobody: the user's word on the level's second stage was that its
///   lava is flown through.
/// - **ERUPTING** it is lava, whatever its element was. `separate_from_body`
///   is never reached — that is the block the second order refused — the
///   drive keeps its line, the lion walks through it, and the class's
///   authored `damage=` is paid through the same blow path every other
///   damaging body pays (`Lion::hit_in_the_air` for a ride, `Lion::hit_-`
///   `from` on foot).
///
/// AND ONE ERUPTION BURNS ONCE: the placement carries a `burned` word, set
/// when a blow of its lands and cleared when it is back at its vent. A ride
/// held inside a column pays for that eruption once and nothing more until
/// the cone comes back; a ride that waits the eruption out, or crosses while
/// the vent is showing, pays nothing at all — the "opportunity to move
/// without hurt" the order asks for, on the level's own timetable.
///
/// What this law still does NOT do: ask a blink. The hit-window keep-off in
/// `push_lion_off_bodies` is about a body that is not there to hurt him; a
/// face of the level's ground is not a thing his being briefly unhittable
/// can undo, and letting him stand inside a volcano for a second of flicker
/// is a picture, not a mercy. (`powers.takes_damage()` still gates the
/// blow, as it does every other one, so two things meeting him in one tick
/// are one price.)
pub(super) fn answer_the_volcanoes(lion: &mut Lion, state: &mut FightState<'_>) {
    let level = state.level;
    let objects = &level.manifest.objects;
    let powers = &mut *state.powers;
    let sound = state.sound;
    let hit_len = state.fight.map_or(1, |fight| fight.hit_len);
    let held = state.inventory.selected();
    let (machines, channels) = (&mut *state.volcanoes, &mut *state.lava);
    let view = (state.view_left, state.view_right);
    // The class in two lists because the answer at its vent splits by the
    // element the level's own states name — the machine stands, the channel
    // does not. The answer while it throws is one law for all of them.
    for (volcanoes, stands_at_its_vent) in [(machines, true), (channels, false)] {
        for volcano in volcanoes {
            let Some(object) = objects.get(volcano.object) else {
                continue;
            };
            // AND THE WORD ITS OWN ROWS ASK, AT THE ROW THEY REACH. This class
            // writes two: measured on the shipped bundle (2026-12-10), 25 of
            // RAN.01's 133 `DNGANI` placements ask row 0 of their quiet states
            // `[A_RUN]`-family with `bulgoty.wav` — a vent bubbling — and 25
            // ask row 0 of their eruption states `[A_HIGH…]`/`[A_MIDDLE…]` with
            // `wulkan2.wav`. Nothing in this engine asked either; the class's
            // only sound was the blow it costs a body that came through it.
            // Gated to the picture by `ask_the_rows_word`, the same rule the
            // level's own lightning is asked on.
            step_the_volcano_cycle(volcano, object, PHYS_DT, |state_index, row| {
                ask_the_rows_word(sound, object, view, state_index, row)
            });
            let Some((state_index, frame, _)) = volcano.shown_picture(object) else {
                continue;
            };
            let Some(body) = placed_picture_box(&level.manifest, object, state_index, frame) else {
                continue;
            };
            if !volcano.erupting() {
                // Back at its vent: this eruption's price is done, and the
                // next one may ask its own.
                volcano.burned = false;
                if !stands_at_its_vent || lion.foot_line <= body.1 {
                    continue;
                }
                let Some(here) = lion_body(level, lion, held) else {
                    return;
                };
                separate_from_body(lion, here, body, true, (body.0 + body.2) * 0.5);
                continue;
            }
            let Some(here) = lion_body(level, lion, held) else {
                return;
            };
            if !boxes_hit(body, here) {
                continue;
            }
            // Met. Where the state names a `K_GEN1` hand-off, that is this
            // meeting: the eruption that reached him is over, and the next
            // one is the next chance it gets.
            end_the_eruption_the_lion_ends(volcano, object);
            if volcano.burned {
                continue;
            }
            // What the eruption costs is the class's authored `damage=` at
            // this level's price scale — the same ask `creatures::from_-
            // placed` makes of an animal's record, because it is one law
            // for every body the level places (`combat::DAMAGE_PRICE_-
            // SCALE`).
            let cost = state.props.price_of(object.damage.unwrap_or(0) as f32);
            if cost <= 0.0 || !powers.takes_damage() {
                continue;
            }
            // His energy, one ledger, whoever is carrying him — `answer_-
            // blow`'s two branches with no animal to keep a per-swing
            // budget, because this is not an animal: it is the level's
            // ground, and the ground is paid for the touching.
            let landed = if lion.riding() {
                lion.hit_in_the_air((body.0 + body.2) * 0.5, cost, hit_len)
            } else {
                lion.hit_from((body.0 + body.2) * 0.5, cost, hit_len)
            };
            if landed {
                volcano.burned = true;
                sound.play("au.wav");
                log::info!(
                    "the {} at ({},{}) burns the lion for {cost:.0}: energy {:.0}",
                    kind_of(objects, volcano.object),
                    object.pos.left,
                    object.pos.top,
                    lion.energy(),
                );
            }
        }
    }
}

/// THE CHAIN-HUNG ANCHORS — their swing, and what touching the metal costs.
///
/// ENA.03 hangs two `KOTWICA` pictures from the top of its opening on the
/// level's own nearest drifting plan (`level_build::Anchor` states the
/// element, the owner's word that named it, and what the records leave
/// unwritten). Three questions are answered here, in the order the records
/// can be asked:
///
/// 1. THE SWING, on this clock. Like the volcanoes and the lightning, the
///    picture is a state chain and one clock has to answer for the picture
///    and for the body, so the rows run at `PHYS_DT` and the draw asks the
///    row they reached (`present::anchor_sprite`); the row-word law asks the
///    `kotwica.wav` these two states name at rows 0 and 19, gated to the
///    picture like every other row word (`ask_the_rows_word`).
/// 2. WHERE THEY STAND. Both placements ride the level's `plan1a`, whose
///    scroll is (130,130): the plan drifts against the camera, and a body
///    meets the anchor where the plan stands it, which is where the player
///    sees it (`present::plane_shift`, the same shift the draw adds). That
///    is the moving the owner described, and it is the level's own — this
///    engine adds no motion of its own to the anchor, on either axis. CITED,
///    NOT DROPPED: since 2026-12-13 the plan's own PICTURE is pinned to the
///    world's floor (`present::the_level_leaves_this_plan_no_vertical_room`
///    — 700 px of picture standing in a 574 px world has no room to drift
///    up and down), and that pinning deliberately stops at the picture.
///    Pinning these two with it was tried and measured: their metal moved
///    into the lane every accepted route of this level swims, and no route
///    reached the mount again. The anchor law stays as accepted; if his own
///    play at the window says the anchors hang wrong over a still seabed,
///    that word moves them, and the place it lands is `present::plane_shift`.
/// 3. WHAT TOUCHING IT COSTS — at the anchor part of the picture and
///    nowhere else, so the chain a ride flies through takes nothing
///    ("only by touch anchor part not chain", 2026-12-13). The number is
///    the level's own for a hazard it did not price, at the level's own
///    scale (`creatures::UNPRICED_HAZARD_PRICE`, `Tunables::price_of`), and one
///    touch pays once: the metal is a window, and it re-arms when the touch
///    ends, exactly as a touch-biting animal does (`Creature::open_touch_
///    window`). The anchor itself is never hurt, never held and never felled:
///    the records name no life in it and the owner asked for none.
pub(super) fn answer_the_chain_hung_anchors(lion: &mut Lion, state: &mut FightState<'_>) {
    let level = state.level;
    let objects = &level.manifest.objects;
    let sound = state.sound;
    let props = state.props;
    let view = (state.view_left, state.view_right);
    let hit_len = state.fight.map_or(1, |fight| fight.hit_len);
    let held = state.inventory.selected();
    let camera = state.camera;
    for anchor in &mut *state.anchors {
        let Some(object) = objects.get(anchor.object) else {
            continue;
        };
        // The rows, at the milliseconds they were written in. The state
        // names no hand-off and no meeting, so its rows ARE the loop — the
        // anchor swings out along its chain and back, forever (`advance_the_
        // placements_chain`, `the_state_loops_its_own_rows`).
        advance_the_placements_chain(
            object,
            &mut anchor.state,
            &mut anchor.row,
            &mut anchor.clock,
            PHYS_DT,
            true,
            |state_index, row| ask_the_rows_word(sound, object, view, state_index, row),
        );
        let Some(metal) = anchor.the_anchors_part_of_the_picture(object, &level.manifest) else {
            continue;
        };
        let shift = match (rides_a_plane(&level.manifest.layers, object), camera) {
            (Some(plane), Some(camera)) => plane_shift(&level.manifest.layers[plane], camera),
            _ => (0.0, 0.0),
        };
        let metal = (metal.0 + shift.0, metal.1 + shift.1, metal.2 + shift.0, metal.3 + shift.1);
        let Some(here) = lion_body(level, lion, held) else {
            // A body the level draws no picture of meets nothing — but its
            // swing has already run, and the next body that does arrive is
            // a fresh touch.
            anchor.met = false;
            continue;
        };
        if !boxes_hit(metal, here) {
            // Off the metal: the next touch may pay its price.
            anchor.met = false;
            continue;
        }
        if anchor.met {
            continue;
        }
        let cost = props.price_of(object.damage.unwrap_or(UNPRICED_HAZARD_PRICE) as f32);
        if cost <= 0.0 || !state.powers.takes_damage() {
            continue;
        }
        anchor.met = true;
        let landed = if lion.riding() {
            lion.hit_in_the_air((metal.0 + metal.2) * 0.5, cost, hit_len)
        } else {
            lion.hit_from((metal.0 + metal.2) * 0.5, cost, hit_len)
        };
        if landed {
            sound.play("au.wav");
            log::info!(
                "the chain-hung anchor at ({},{}) hits the lion for {cost:.0} at ({:.0},{:.0}): energy {:.0}",
                object.pos.left,
                object.pos.top,
                (metal.0 + metal.2) * 0.5,
                (metal.1 + metal.3) * 0.5,
                lion.energy(),
            );
        }
    }
}

/// THE DRIPPING CEILINGS — their swell, the drops they release, and what a drop
/// costs him.
///
/// ENA.03 hung seven `KROPLA` pictures at the roof of its mid-water run, on the
/// level's nearest drifting plan; the owner named the element in his second
/// ENA.03 list (2026-12-14): "should be implemented droped drops — dripping at
/// designated points, dealing damage on contact". CITED, NOT DROPPED: the same
/// pictures were this repository's "painted ambience" until that word
/// (`docs/engine-conventions.md`, §the swim medium). The whole law — the record,
/// what it leaves unwritten, the measured geometry of the seven columns, and the
/// scope that keeps every other level out — stands at `level_build::CeilingDrip`.
/// What this function owns is the ONE CLOCK, as for every placed chain before it:
///
/// 1. THE SWELL AND ITS RELEASE, at the milliseconds the rows were written in
///    (`advance_the_placements_chain`) and with the row-word the release names —
///    the `plum.wav` of `sample=` row 17 — asked at the row it stands on, gated
///    to the picture like every other word (`ask_the_rows_word`). At the moment
///    the chain reaches `A_GEN` the generator releases a drop AT ITS OWN POINT.
///    The release is never waited for and never synchronised: at a member's own
///    cap a fall to that floor takes ~26 s while the swell needs 13.1 s, so two
///    or three of one generator's drops stand in the air at once, and that is
///    what its records say — adding a wait would be this engine's word.
/// 2. THE FALL, on the member's `physics=` verbatim — its acceleration, its cap
///    — at the x the plan stands the generator in, the anchors' standing
///    (`plane_shift`), and this engine adds no motion of its own. It ENDS where
///    the level's ground is: the same swept landing query an animal's body
///    answers (`Terrain::surface_below`), measured as standing there — at those
///    seven columns it is the level's one sea line, y=560→570, with no other
///    horizontal surface under any of them. At that point its `A_DEAD` is asked:
///    the record's blank 1 s, drawn as nothing, and when that row has run out
///    the body is gone.
/// 3. WHAT TOUCHING IT COSTS — at the drop's picture and nowhere else, so the
///    swell on the ceiling, the plan it rides, and the paint order of it all take
///    nothing and cost nothing. The number is the level's own for a hazard its
///    records left unpriced, at the level's own scale
///    (`creatures::UNPRICED_HAZARD_PRICE` — the SAME constant the `RBLOK` lanes
///    and the chain-hung anchors pay, not a new number); one touch pays once and
///    re-arms when the touch ends, exactly as a touch-biting animal and an
///    anchor's metal do (`Creature::open_touch_window`, `Anchor::met`), and the
///    lion's grace window is the only other gap. The drop is never hurt, never
///    held and never stopped: its states write no `SOLID` word, and it stands
///    outside the 2026-12-14 body law not by an exception but by its nature —
///    that law reaches the level's animals through `world.creatures`, and no
///    drop of this family ever joined that list.
pub(super) fn answer_the_dripping_ceiling(lion: &mut Lion, state: &mut FightState<'_>) {
    if state.drips.is_empty() {
        return;
    }
    let level = state.level;
    let objects = &level.manifest.objects;
    let terrain = state.terrain;
    let props = state.props;
    let sound = state.sound;
    let view = (state.view_left, state.view_right);
    let hit_len = state.fight.map_or(1, |fight| fight.hit_len);
    let held = state.inventory.selected();
    for drip in &mut *state.drips {
        let Some(object) = objects.get(drip.object) else {
            continue;
        };
        // The generator's own chain, and the release the moment it comes to the
        // row its record leaves the ceiling empty at — the same row its `sample=`
        // asks its sound on.
        let release = object.anims.iter().position(|anim| anim.state == "A_GEN");
        let mut releasing = false;
        advance_the_placements_chain(
            object,
            &mut drip.state,
            &mut drip.row,
            &mut drip.clock,
            PHYS_DT,
            true,
            |reached, row| {
                releasing |= Some(reached) == release;
                ask_the_rows_word(sound, object, view, reached, row);
            },
        );
        let Some(member) = drip.member.and_then(|index| objects.get(index)) else {
            continue;
        };
        if releasing {
            drip.released.push(crate::level_build::ReleasedDrop { fallen: 0.0, speed: 0.0, ended: None, met: false });
        }
        // Where the plan stands this generator for this camera — the same one
        // question the anchors ask, asked once for the whole column.
        let shift = match (rides_a_plane(&level.manifest.layers, object), state.camera) {
            (Some(plane), Some(camera)) => plane_shift(&level.manifest.layers[plane], camera),
            _ => (0.0, 0.0),
        };
        let post = (object.pos.left as f32 + shift.0, object.pos.top as f32 + shift.1);
        let (accelerate, cap) = crate::level_build::CeilingDrip::fall_numbers(member);
        let end_length = crate::level_build::CeilingDrip::the_end_rows_length(member);
        let base = drip.the_drops_box(member, &level.manifest, post);
        let here = lion_body(level, lion, held);
        for drop in &mut drip.released {
            if let Some(ran) = &mut drop.ended {
                *ran += PHYS_DT;
                continue;
            }
            let Some(base) = base else {
                // No picture to ask: the record still owns the fall, and the
                // drop falls on.
                drop.speed = (drop.speed + accelerate * PHYS_DT).min(cap);
                drop.fallen += drop.speed * PHYS_DT;
                continue;
            };
            let before = base.3 + drop.fallen;
            drop.speed = (drop.speed + accelerate * PHYS_DT).min(cap);
            drop.fallen += drop.speed * PHYS_DT;
            let landed =
                terrain.and_then(|ground| ground.surface_below((base.0 + base.2) * 0.5, before, base.3 + drop.fallen));
            if let Some((_, surface)) = landed {
                // Stood: the box sits on the level's ground and the record's
                // blank `A_DEAD` row begins its second of nothing. The touch is
                // still asked first — a drop ending at his feet met him.
                drop.fallen = surface - base.3;
                drop.speed = 0.0;
            }
            let Some(here) = here else {
                drop.met = false;
                continue;
            };
            let at = (base.0, base.1 + drop.fallen, base.2, base.3 + drop.fallen);
            if !boxes_hit(at, here) {
                // Off the drop: the next touch may pay its price.
                drop.met = false;
            } else if !drop.met {
                let cost = props.price_of(member.damage.unwrap_or(UNPRICED_HAZARD_PRICE) as f32);
                if cost > 0.0 && state.powers.takes_damage() {
                    drop.met = true;
                    // THE DROP PRICES, IT DOES NOT THROW. The owner's word of
                    // 2026-12-16 at what moves him: a falling drop is a touch
                    // like the ceiling it swells from, not a blow — the health,
                    // the window and the reaction are paid, and nothing moves
                    // him (`Lion::price_without_throw`, the one form the
                    // touching bodies take; docs/JOURNAL.md).
                    let paid = if lion.riding() {
                        lion.hit_in_the_air((at.0 + at.2) * 0.5, cost, hit_len)
                    } else {
                        lion.price_without_throw(cost, hit_len)
                    };
                    if paid {
                        sound.play("au.wav");
                        log::info!(
                            "the drop from the ceiling at ({},{}) hits the lion for {cost:.0} at ({:.0},{:.0}): energy {:.0}",
                            object.pos.left,
                            object.pos.top,
                            (at.0 + at.2) * 0.5,
                            (at.1 + at.3) * 0.5,
                            lion.energy(),
                        );
                    }
                }
            }
            if landed.is_some() {
                drop.ended = Some(0.0);
            }
        }
        drip.released.retain(|drop| drop.ended.is_none_or(|ran| ran < end_length));
    }
}

/// Runs one volcano's own state chain for one physics tick: the rows of the
/// state it is on, at the milliseconds those rows were written in, and at
/// the end of them the hand-off its record names. `AC_TIME` is the state's
/// clock run out and is the edge this follows; a state that names no such
/// edge keeps the last row it drew, because the level wrote no next picture
/// for it. The state names, not the row number: a hand-off is to another
/// state of the same placement, and the only ones the records write are of
/// that kind.
pub(super) fn step_the_volcano_cycle(
    volcano: &mut crate::level_build::Volcano,
    object: &ll_format::manifest::PlacedObject,
    dt: f32,
    crossed: impl FnMut(usize, usize),
) {
    // The one row clock every placed state chain runs on. Its states whose only
    // way out is the meeting loop while they wait, and the word a state's rows
    // ask is passed out to `crossed` — `answer_the_volcanoes` asks it, gated to
    // the picture like the level's own lightning.
    advance_the_placements_chain(object, &mut volcano.state, &mut volcano.row, &mut volcano.clock, dt, true, crossed);
}

/// Advances one placement's own state chain by one physics step — the one clock
/// every placed state chain in this engine runs on (`step_the_volcano_cycle`
/// and `answer_the_lightning` both call it, so the two cannot drift).
///
/// `AC_TIME` is the state's clock run out and is the edge this follows; a state
/// that names no such edge keeps the last row it drew, because the level wrote
/// no next picture for it — unless `may_loop` says otherwise, which is the volcano
/// class's answer for a state whose only way out is the meeting (`K_GEN1`).
///
/// `crossed` is called for every `(state, row)` the chain COMES TO: the first
/// row of a state it hands to, and every later row of the state it is on. A
/// state's own words — the `sample=` its rows ask — belong at that moment, and
/// this is the only place that knows it. A chain does not ask for the state it
/// was loaded standing in: only for the rows and hand-offs after it.
pub(super) fn advance_the_placements_chain(
    object: &ll_format::manifest::PlacedObject,
    state: &mut usize,
    row: &mut usize,
    clock: &mut f32,
    dt: f32,
    may_loop: bool,
    mut crossed: impl FnMut(usize, usize),
) {
    let Some(rows) = object.anims.get(*state).map(|anim| &anim.timeline) else {
        return;
    };
    if rows.is_empty() {
        return; // a state that names one still frame holds it, as written
    }
    *row = (*row).min(rows.len() - 1);
    *clock += dt;
    while *row + 1 < rows.len() && *clock >= rows[*row].1 as f32 / 1_000.0 {
        *clock -= rows[*row].1 as f32 / 1_000.0;
        *row += 1;
        crossed(*state, *row);
    }
    if *row + 1 < rows.len() || *clock < rows[*row].1 as f32 / 1_000.0 {
        return;
    }
    if let Some(next) = the_states_own_hand_off(object, *state) {
        *state = next;
        *row = 0;
        *clock = 0.0;
        crossed(next, 0);
        return;
    }
    // THE ERUPTION KEEPS ERUPTING WHILE IT WAITS FOR THE MEETING. A state
    // whose only way out is the meeting (`K_GEN1`) has no way out on the
    // clock, and holding its last row left the level's own ground standing
    // stiff: RAN.01's five channels of `lawa` and its nine `gejzer`/`kamole`
    // machines each write one such state — `[A_MIDDLE]`, eight rows of
    // eruption at 500 ms, hand-ing only `[A_RUN1]=K_GEN1` — so a plume the
    // balloon never reached froze at its last eruption frame indefinitely
    // (the user, 2026-12-10: "red lava sometimes stucking without animation
    // until touch"). The meeting still owns the way out: the touch asks
    // `end_the_eruption_the_lion_ends` at the moment of the meet, which is
    // the earlier path whenever the lion is there, and the price stays one
    // price (`volcano.burned`). What this says is only that a state's own
    // rows are a loop while it waits — the same loop the level's smoke and
    // bat pictures run on (`object_animator`'s `LegacyLoop`), applied to the
    // one class whose playback the physics owns.
    if may_loop && the_state_loops_its_own_rows(object, *state) {
        *row = 0;
        *clock = 0.0;
    }
}

/// A PLACEMENT'S ROW-WORD, ASKED IF THE PICTURE HOLDS THAT PLACEMENT. Both the
/// level's volcanoes and its own lightning run their chains on the physics'
/// clock, and a state's rows may name a sample of the level's list; the word
/// belongs at the row the chain comes to (`rows::the_sample_this_row_asks`) and
/// only for what the player is looking at. WHY THE PICTURE, measured at the
/// shipped level on 2026-12-10: the 52 lightnings stand every few hundred px
/// apart with no offset written between them, so all of them reach their bolt on
/// the same tick, and asked everywhere at once the level thunders twice a second
/// from end to end — 17 330 asks in the 175 s of its own flight route, 367 with
/// this gate on. That is a machine, not weather; the storm
/// (`level_build::Storm`) is what cut the bolts themselves after this gate cut
/// where their words could be heard. It is the same reason the level's standing
/// sounds are carried by distance (`sound::carry`) and its end-guard bird is
/// asked whether it is in the picture (`Creature::in_the_picture`).
pub(super) fn ask_the_rows_word(sound: &sound::Sound, object: &PlacedObject, view: (f32, f32), at: usize, row: usize) {
    if !(view.0..=view.1).contains(&(object.pos.left as f32)) {
        return;
    }
    if let Some(sample) = object.anims.get(at).and_then(|anim| rows::the_sample_this_row_asks(anim, row)) {
        sound.play_row_word(sample);
    }
}

/// ONE BOLT AT A TIME, AND THE ONE NEAREST THE LION. The storm draws the moment
/// — `level_build::Storm` states why a clock of its own is needed, what record
/// word it overrides and at what measurement. This answers that moment at the
/// placement of the class the picture holds and that stands nearest the lion:
/// the word's "appears close to lion", with the picture — not an invented
/// distance — bounding what "close" can mean. The bolt itself is the record's,
/// unchanged: the placement runs its own chain from the blank row its chain
/// opens on, draws the ink its rows draw, asks its thunder at the row that
/// names it, and stands down when its own `AC_TIME` hand-off comes back to that
/// opening row. Only a striking placement has its clock running, so the level's
/// 52 of them are 52 chances at the storm's pace and not a strobe of 52.
pub(super) fn answer_the_lightning(lion: &Lion, state: &mut FightState<'_>) {
    if state.lightning.is_empty() {
        return;
    }
    let objects = &state.level.manifest.objects;
    let view = (state.view_left, state.view_right);
    let asked_for_a_strike = state.storm.step(PHYS_DT, state.props);
    if asked_for_a_strike {
        let mut nearest: Option<(f32, usize)> = None;
        for (index, flash) in state.lightning.iter().enumerate() {
            if flash.striking {
                continue; // one bolt is the level's limit; two would be a strobe
            }
            let Some(object) = objects.get(flash.object) else {
                continue;
            };
            let stands_at = object.pos.left as f32;
            if !(view.0..=view.1).contains(&stands_at) {
                continue;
            }
            let from_the_lion = (stands_at - lion.centre).abs();
            if nearest.is_none_or(|(best, _)| from_the_lion < best) {
                nearest = Some((from_the_lion, index));
            }
        }
        if let Some((_, index)) = nearest {
            let object = &objects[state.lightning[index].object];
            let length = crate::level_build::Lightning::the_strikes_length_seconds(object, &state.level.manifest);
            state.storm.light_the_screen(length);
            let flash = &mut state.lightning[index];
            flash.state = 0;
            flash.row = 0;
            flash.clock = 0.0;
            flash.striking = true;
        }
    }
    let sound = state.sound;
    for flash in &mut *state.lightning {
        if !flash.striking {
            continue;
        }
        let Some(object) = objects.get(flash.object) else {
            continue;
        };
        // Whether the record has come round: its hand-off back to the state the
        // chain opens on is the end of one appearance, and that state's opening
        // row draws no ink — which is what this placement looks like when it is
        // not striking, and why standing down needs no other picture.
        let mut the_record_is_spent = false;
        advance_the_placements_chain(
            object,
            &mut flash.state,
            &mut flash.row,
            &mut flash.clock,
            PHYS_DT,
            false,
            |reached, row| {
                the_record_is_spent |= reached == 0;
                ask_the_rows_word(sound, object, view, reached, row);
            },
        );
        if the_record_is_spent {
            flash.striking = false;
        }
    }
}

/// True when this state's rows are a loop while the state waits: either it
/// names a way out and every way out it names is the meeting (`K_GEN1`), so
/// the clock has nothing to take, or it names no way out at all — ENA.03's
/// `KOTWICA` swing, whose single `A_RUN` state writes 31 rows and an empty
/// transition list, because the level meant it to swing out and back forever
/// (2026-12-13). Measured the day this was widened, and pinned by
/// `combat::tests::no_state_of_the_class_this_clock_runs_names_no_way_out_at_all`:
/// over every bundle this repository carries, no state of the volcano class this
/// clock runs writes no edge — RAN.01's nine machines and five lava channels
/// every name one — so the second branch reaches the anchors and nothing else.
pub(super) fn the_state_loops_its_own_rows(object: &ll_format::manifest::PlacedObject, state: usize) -> bool {
    object.anims.get(state).is_some_and(|anim| {
        anim.transitions.is_empty() || anim.transitions.iter().all(|(_, condition)| condition == "K_GEN1")
    })
}

/// The state this one hands to when its rows have run: its own
/// `AC_TIME` line, in the order the level wrote them. `None` when the
/// placement names no timed hand-off — and the states whose only edge is
/// `K_GEN1` are reached at the meeting itself, below, not by the clock.
pub(super) fn the_states_own_hand_off(object: &ll_format::manifest::PlacedObject, state: usize) -> Option<usize> {
    let anim = object.anims.get(state)?;
    let (target, _) = anim
        .transitions
        .iter()
        .find(|(_, condition)| condition == "AC_TIME")
        .or_else(|| anim.transitions.iter().find(|(_, condition)| condition != "K_GEN1"))?;
    object.anims.iter().position(|other| other.state == *target)
}

/// `K_GEN1` is contact with the lion — the engine's standing mapping for
/// that key — and the volcano class is the record that says what it is for
/// on a machine: RAN.01's lava and rock write `[A_MIDDLE]=K_GEN1→[A_RUN1]`,
/// so the eruption that reached him collapses at that touch and its next one
/// waits for the chain to come round again. Asked at the meeting, not at the
/// clock: the touch IS the condition.
pub(super) fn end_the_eruption_the_lion_ends(
    volcano: &mut crate::level_build::Volcano,
    object: &ll_format::manifest::PlacedObject,
) {
    let Some(anim) = object.anims.get(volcano.state) else {
        return;
    };
    let Some((target, _)) = anim.transitions.iter().find(|(_, condition)| condition == "K_GEN1") else {
        return;
    };
    if let Some(next) = object.anims.iter().position(|other| other.state == *target) {
        volcano.state = next;
        volcano.row = 0;
        volcano.clock = 0.0;
    }
}

/// THE LEVEL'S PAINTED FIRST LAYER IS A WALL FOR A RIDE (the user,
/// 2026-12-07, at RAN.01: "not all volcanos are solid … all first layer
/// should be solid", with the balloon drawn inside a painted cone). The
/// boxes are the layer's own drawn top, read at load — no table, no
/// offset, no hand-laid line (`layer_art`, which carries the measurements
/// and the reason it is a module). A cone the artist painted is a cone the
/// balloon cannot fly through: the same `separate_from_body` the animals'
/// bodies and the volcano faces answer, so the three cannot drift apart,
/// and the same exception with it — a surface at or under his feet is a
/// thing he is above, not a thing in his way, which for a balloon drawn
/// over its foot line is exactly "the whole balloon is clear of it".
///
/// A WALL, NEVER A FLOOR. The same day's play asked for the other shape —
/// a surface the ride would be held up by, which lifts a balloon over
/// rising ground and lets it sit on a cone — and the user refused it:
/// "baloon shoudnt can land, in first phase should be can to block but it
/// can not say on the top of terrain". So the mountain stops the balloon
/// and never carries it: the answer is a shape push, and the ride that
/// wants the far side of a cone has to climb over it, as its own
/// `[A_UP_WUL]` is the only way to do that anyway.
///
/// ASKED OF A RIDE. The other half of the rule is the user's answer to
/// the question the measurement forced (2026-12-07, asked twice): the
/// painted field stands up to 217 px above the level's recorded walk
/// line, and read as walls under a walking lion it blocks 2 216 of his
/// last stretch's 3 111 columns in runs up to 547 px while his own jump
/// carries his feet 56 — his level would stop being walkable. So for him
/// the picture is laid as ground once, at the load, and only over the
/// level's last repetition of itself: `layer_art::PaintedGround::end_stage`,
/// in `world::level_records::build_the_ground_and_walls`. He stands on the
/// tops there and climbs them, exactly as he stands on every hill this
/// engine draws, whose sides are one-way surfaces too.
///
/// Like the volcano faces, it asks no damage and no blink: what stops the
/// ride is the rock, and `damage=` belongs to the meet of a body that can
/// be hit.
pub(super) fn answer_the_painted_faces(lion: &mut Lion, state: &mut FightState<'_>) {
    if !lion.riding() || state.painted_walls.is_empty() {
        return;
    }
    let Some(here) = lion_body(state.level, lion, state.inventory.selected()) else {
        return;
    };
    // The walls are sorted by the height of their top, so this stops at
    // the first face that hangs at or below his feet: a ride above the
    // painted ground meets a handful of cone faces, not the map.
    let upto = state.painted_walls.partition_point(|wall| wall[1] < lion.foot_line);
    for &[left, top, right, bottom] in &state.painted_walls[..upto] {
        separate_from_body(lion, here, (left, top, right, bottom), true, (left + right) * 0.5);
    }
}
