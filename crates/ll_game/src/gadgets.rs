//! Scripted set pieces: the level's first interactive props, driven by
//! data the cook already baked — the palm-like `KATAPULT` that flings
//! the lion skyward, the `DRABINKA` ladder and `LINA` ropes that
//! unroll downward on touch, the `PALMA` palms that shake.
//!
//! The machine is exactly the authored row semantics (drab.mov/kat.mov):
//! a state whose first row says `WAIT <cond>` holds its rest frame;
//! `K_GEN1` (lion contact) releases it. A state with a `K_GEN1`
//! transition moves to that state (ladder A_UP → A_DROP unroll → via
//! AC_BREAK_NEXT → A_DOWN, a `K_NEVER` gate = hold the extended frame
//! forever). A gated state WITHOUT transitions — the catapult, the
//! palms — plays its one-shot cycle once and re-arms. ZARIA.02 writes
//! a second shape of wound machine: no `WAIT` row, but its rest
//! state's only start is keyed to the level's ask on the transition
//! itself (`is_asked_machine`, spelled `K_GEN1` by its signs and
//! plants and `K_GEN2` by its `TREE`) — the level's `A_KONEWKA` pour
//! answers it,
//! and grown plants become ground and springs. Only the impulses are
//! engine constants: the original's throw lives in the platform
//! (SOLID-family) code the reference project still lists as unmodeled,
//! so they are clean tuned values like the lion's own.

use std::collections::BTreeSet;

use ll_format::manifest::{PlacedObject, PointI32};

use crate::assets::LevelAssets;
use crate::lion::{Lion, PHYS_DT};

use crate::creatures::ask_at;
use crate::playback;
use crate::rows::{self, TIME_FEED_SCALE, row_seconds};
use crate::sound;
use crate::terrain::Wall;
use crate::tunables::Tunables;

/// The catapult fling: apex ≈55 px above the plant (v²/2g against
/// the lion's rise gravity) — the arc tops out at the MIDDLE of the
/// stowed ladder (y≈550, inside its box 512..560) and never rises
/// above the prop, so the lion taps the ladder and falls back down
/// beside it, instead of sailing up into the tree line.
pub const FLING_VELOCITY: f32 = 420.0;

/// The fling's AIM: up-and-LEFT just enough to cross the ladder's
/// contact window (KATAPULT at x=300, stowed DRABINKA at x=180–232)
/// around mid-arc, and to LAND the lion beside the ladder — not fly
/// it past. The player can still steer ±80 around the aim (see
/// `Lion::launch_vx`). Keep the pair (FLING_VELOCITY, FLING_DRIFT_ACROSS)
/// in balance: any retune of one shifts the crossing point.
pub const FLING_DRIFT_ACROSS: f32 = -260.0;

/// Whether a placement is a scripted set piece: a machine the level
/// wound up, whose REST state — the first one its record carries, the
/// one it is drawn in and the one `Gadget::from_placed` holds — waits
/// behind a gate for the contact that starts it. ZARIA.01's machines
/// are all shaped like that: `PALMA`/`KATAPULT` `A_RUN` behind
/// `K_GEN1`, `DRABINKA`/`LINA` `A_UP` behind `K_GEN1`, `POCISK`
/// `A_WISI` and `KORONA` `A_IDLE` behind `K_NEVER`.
///
/// A gate further down the list is NOT a wound machine: it is a
/// condition inside a state some other body drives. The level's last
/// vulture is the case — `SEP2` gates its `A_DEAD` with `K_NEVER`,
/// which is the death that holds (`Creature::death_holds`), not a
/// machine waiting to start. Claiming such an object as a gadget froze
/// it on its rest frame, drawn by a machine that never moves, while
/// its own animal body went on chasing and hitting the lion.
pub fn is_gadget(object: &PlacedObject) -> bool {
    object.anims.first().is_some_and(|anim| anim.gate.is_some()) || is_asked_machine(object)
}

/// The other shape of a wound machine, which ZARIA.02 writes: the rest
/// state carries NO `WAIT` line — it holds its picture because its own
/// rows key their only start to the level's ask
/// (`[A_IDLE] A_GROW(1)=K_GEN1`, `[A_TO_GROW] A_GROW(1)=K_GEN2`,
/// `[A_IDLE] A_MORPH…(1)=K_GEN1`).
/// That is the same waiting the `WAIT K_GEN1` gate says in `DRAB.MOV`,
/// spelled on the transition instead of the row, and the level's
/// `A_KONEWKA` pour is its answer (the user, 2026-12-03: the can
/// "should make the JBRANCH plants grow so the lion can jump on
/// them", and "that puring close rigno should invoke growing of
/// tree_tree"). The key's own name is the record's, never the
/// engine's (see `pour_ask`). The shape alone would claim animals,
/// balloons and boxes whose laws this engine has not written (the
/// census, docs/roadmap/v0.3-0.9.md §CENSUS), so the family names it
/// out: the ZTABL sign, the JBRANCH and TREE plants, and the roped
/// spring `JROPE`, whose law is written below (`spring_the_rope`, the
/// user, 2026-12-04: "line on the top should work like trampoline,
/// throw lion up sync with animation"). Nothing else.
fn is_asked_machine(object: &PlacedObject) -> bool {
    is_plant(&object.kind)
        || is_sign(&object.kind)
        || is_rope_spring(&object.kind)
        || is_branch(&object.kind)
        || is_wall_target(&object.kind)
        || is_mount(&object.kind)
}

/// THE INTERACTIVE WALL AND ITS MARKED TARGET: ENA.03's set piece at the
/// east of its open water (the owner's word, the v0.4 order: "it is
/// interactive wall with own animation… the marked target, shot until one
/// block crumbles with its own animation"). The wall is `SKALA` at
/// (1896,704) — its `A_RUN` state writes `SOLID2` AND waits behind a
/// `K_GEN1` gate, its rows end on `AC_BREAK_NEXT` → `A_DESTROY` (thirteen
/// rows, `sample=` row 32 — `walisie.wav` — asked at its first row) →
/// `A_IDLE`, the rubble frame, which stays `SOLID2`. The target is
/// `SKALA_A` at (1815,521), the small rock drawn ON the wall's face
/// (both west edges stand at x=1807, measured): no gate word, but every
/// start of its chain is keyed to the ask on the transition —
/// `[A_RUN1] A_MOVE1(1)=K_GEN1 → [A_MOVE1] …=AC_BREAK_NEXT → [A_RUN2]
/// A_MOVE2(1)=K_GEN1 → … → [A_RUN3]`, no line after — the same second
/// spelling of a wound machine ZARIA.02's plants write, and claimed the
/// same way: BY THE FAMILY NAME, because the shape alone would claim
/// animals this engine drives elsewhere. The order first named `RBLOK`
/// for the crumble; measured (2026-12-12), all 44 `RBLOK` placements are
/// swimmers — `physics cap=(25,0)`, `A_ATAK` rows, `AC_ENEMY` lines —
/// and the wall the records actually wrote is this SKALA/SKALA_A pair;
/// the named class is cited, not quietly dropped. What the family is
/// NOT: the `GLAZ` głaz at (1 880,703) beside the wall writes `SOLID2`
/// but no gate and no keyed line — one drawn frame, answering nothing and
/// owning no state to walk, so the bolt never asks it and no machine
/// claims it; the painted `ANIBACK` rocks answer nothing either. What
/// this family decides is only who is ASKED and whose faces follow a
/// state by state; whether a picture stands faces at all is the face
/// law's own question (§THE LOAD'S HALF OF THE FACE LAW), and by that law
/// this głaz — the wall's foot — stands its faces and holds the wall to
/// the sand. Only the bolt asks either of this pair
/// (`Gadget::answer_shot` — the body's `K_GEN1` ask is replaced there,
/// citing the meet-ring law the `KONIK` still keeps).
pub(crate) fn is_wall_target(kind: &str) -> bool {
    crate::level::ObjectRole::classify_kind(kind) == crate::level::ObjectRole::WallTarget
}

/// The wall itself: the family member whose states write the `SOLID`
/// words, which is the whole of what makes it stand faces. Its kind is
/// never asked by a face law of its own — a machine's faces follow its
/// states' own `SOLID` words (`wall_faces`), and of the machines any
/// staged level writes, only this one writes them (measured 2026-12-12
/// over every cooked manifest: `SKALA` is the only claimed machine with
/// a `SOLID` word in any state).
pub(crate) fn is_wall_rock(kind: &str) -> bool {
    crate::level::ObjectRole::classify_kind(kind) == crate::level::ObjectRole::WallRock
}

/// The set piece as one family: what never answers a body and what a
/// bolt is aimed at.
pub(crate) fn is_wall_family(kind: &str) -> bool {
    matches!(
        crate::level::ObjectRole::classify_kind(kind),
        crate::level::ObjectRole::WallRock | crate::level::ObjectRole::WallTarget
    )
}

/// WHETHER THIS WALL MACHINE HAS COME DOWN — read from the record's
/// structure, not its letters. ENA.03's `SKALA` writes
/// `A_RUN →(AC_BREAK_NEXT) A_DESTROY →(AC_BREAK_NEXT) A_IDLE`, and of
/// those states only the last is terminal: `A_RUN` is the machine's first
/// state and `A_DESTROY` names its own hand-off, so neither counts, while
/// `A_IDLE` — and the unused `A_DEAD` this record also carries, the same
/// sheet at the same frame 20 with the same `SOLID2` word and nothing
/// leading to it — draws the rubble and stands the rubble's faces. Either
/// one is the wall come down. No state NAME is matched and no engine-side
/// count of bolts or seconds is asked: the chain's end is the record's own
/// ending. Asked by the crown that stands in the same corridor
/// (`entities::Crown::waits_for_wall`, his words of 2026-12-15:
/// "eventually the entire structure should collapse, unlocking the passage.
/// In its place, a crown with a checkpoint should appear"); reached by
/// nothing else, because `SKALA` is placed by ENA.03 alone (the census
/// `is_wall_rock` cites, measured 2026-12-12 over every cooked manifest).
pub(crate) fn wall_is_down(object: &PlacedObject, state: usize) -> bool {
    is_wall_rock(&object.kind) && state > 0 && object.anims.get(state).is_some_and(|anim| anim.transitions.is_empty())
}

/// HOW MANY BOLTS BRING A STANDING WALL DOWN, and what each of them is
/// allowed to show — the owner's count at ENA's wall: FIVE on 2026-12-15
/// (docs/JOURNAL.md), FOUR from 2026-12-16, his word that the shots the
/// wall needs should be reduced by one. The first three are not the fall.
///
/// THE ART SAYS WHERE THE FALL BEGINS. `SKALA`'s own STANDING cycle, not
/// its `A_DESTROY`, is where the bottom stone works loose: `A_RUN` is
/// seven rows — `(0,100)` then six of 400 ms — and its pictures go
/// intact, then out, then broken (measured over `skala_0001` on
/// 2026-12-15, every frame aligned to its anchor: frame 1 differs from
/// frame 0 by ZERO px; frames 2…6 change the base band y≥560 by 1 448,
/// 2 912, 3 888, 4 926 and 5 972 px while the tower band above it moves
/// by less than that again; the first `A_DESTROY` row — frame 7 — is
/// where the tower band's change jumps past the base's and the whole
/// pile starts to fall). So the first three bolts invoke that loosening
/// frame by frame in order — its FIRST, SECOND and THIRD moving frame,
/// rows 2, 3 and 4 of the cycle (`loosen_row`) — and the fourth sets
/// the REST of that same cycle running: rows 4, 5 and 6 walk at their
/// own 400 ms, then the record's OWN `AC_BREAK_NEXT` hand-off runs the
/// crumble as it wrote it, 13 rows of 300 ms of fall to the rubble,
/// with nothing cut into it. The owner asked for exactly this reading
/// of 2026-12-16: the taps should invoke the animation's frames one by
/// one and the last shot should run the rest of it continuously
/// (docs/JOURNAL.md).
///
/// CITED, NOT DROPPED, three times over. The same sitting's first
/// reading cut the record's `A_DESTROY` rows into five frozen stages and
/// stood the first tap at its first frame — the owner saw the whole
/// tower come down on shot one and refused it (docs/JOURNAL.md, the
/// same day: the shots before the last may only move the bottom stone,
/// the last brings the rest of the pile down). Its second reading
/// shared the taps out over rows 2, 4 and 6 and jumped the cycle's end
/// whole on the last tap — the owner refused that too: skipping rows
/// and holding deep stages read as stones frozen in air. And no record
/// asks a bolt for any of this: the records run the whole chain as one
/// unprompted cycle. The rows, their order, their clock and their sound
/// stay the record's — only the holds between taps are the engine's
/// (`Gadget::answer_the_wall`). A named property (`tunables`,
/// `wall_crumble_shots`); one is the record's own single cycle.
pub(crate) const WALL_CRUMBLE_SHOTS: i64 = 4;

/// The first row of a standing wall's own cycle whose picture differs
/// from the standing picture. `SKALA`'s row 0 is the wall intact and its
/// row 1 is the SAME picture again — measured over `skala_0001` on
/// 2026-12-15, frame 1 differs from frame 0 by zero px over the whole
/// aligned canvas — so its base slab only starts to move at row 2. A
/// cycle shorter than this has nothing to loosen; `answer_the_wall`
/// refuses the ask and the record's own hand-off stands.
const STANDING_LEAD_IN_ROWS: usize = 2;

/// The row of a standing wall's cycle that tap `tap` (from nought)
/// parks it at: the NEXT moving row, in order, from the first past the
/// record's lead-in — the first, second, third frame of the loosening
/// itself, invoked one per tap (the owner's reading of 2026-12-16,
/// docs/JOURNAL.md: the shots should invoke the animation's frames one
/// by one; sharing them out and skipping rows read as stones frozen in
/// air). At ENA.03 (`A_RUN`'s 7 rows, three taps before the fall):
/// rows 2, 3 and 4 — the slab out a step further at every tap, the
/// tower standing all the while. A cycle too short to yield a row per
/// tap parks at its last standing row for the extra taps; nothing here
/// reaches the hand-off, which only the last tap releases.
fn loosen_row(total_rows: usize, tap: usize) -> usize {
    (STANDING_LEAD_IN_ROWS + tap).min(total_rows - 1)
}

/// The seconds a state's row clock has run when it REACHES row `row`: the
/// summed hold of every row before it. This is the clock `current_frame`
/// draws at, so parking it at this point draws exactly that row.
fn row_start_seconds(anim: &ll_format::manifest::ObjectAnim, row: usize, feed: f32) -> f32 {
    anim.timeline.iter().take(row).map(|(_, hold, _)| row_seconds(*hold, feed)).sum()
}

/// THE PICTURES THE LEVEL PAINTS ITS ATMOSPHERE WITH — the `ANIBACK`
/// backdrop family (an *animacja tła*: ENA.03's coral, kelp and rocks,
/// 42 placements here, 88 at SADES.06, 53 at TUNGA.12) and the `OLEJ`
/// surface film (*olej*: the level's one oil slick, at (1 620,2)). Named
/// by family because the families' own letters say what they are, the
/// same grammar that names `KONIK` a mount and `PILARYB` deathless.
///
/// CITED, NOT DROPPED: three of those pictures write `SOLID2` — two of
/// the 42 `ANIBACK`, the coral plant at (305,610) and the ship's art at
/// (1 467,0), and the one `OLEJ`. Since the owner's list of 2026-12-13
/// the face law refuses the word for TWO of them, and the plant is no
/// longer one: his later word the same day stood it ("here lion should be
/// blocked… solid plant is option", `is_a_solid_plant`). What stays
/// refused, at the level's own records, is the ship and the oil: the ship's box
/// x=1288..1630, y=0..481 walls the mid corridor (measured 2026-12-12 —
/// a swimmer at y=300 stops at x=1592 and the level's own ride never
/// reaches its mount); the oil's box x=1619..2241, y=10..60 IS the water's
/// line, starting 10 px above the level's roof record at y=20 in a level
/// that authors no `DRECT` at all, and stood it closes the one lane the
/// `RBLOK` staircases leave (that swimmer stops at x=1587 instead). The
/// owner's census answer 2 of 2026-12-11 said the same of that art —
/// "animated, not ground" — and `is_wall_target`'s own comment refused
/// these placements the day the family name was first read.
pub(crate) fn is_painted_atmosphere(kind: &str) -> bool {
    crate::level::ObjectRole::classify_kind(kind) == crate::level::ObjectRole::Atmosphere
}

/// THE PLANT THE OWNER STOOD SOLID (2026-12-13, at the window, pointing
/// at the coral at the level's opening: "here lion should be blocked,
/// find best way to do it, solid plant is option"). It is a painted
/// atmosphere picture — its kind word says so — and the owner's list
/// refused it by name the same day ("the first one is not solid"); his
/// later word took that back, and the list being step by step is the
/// whole of how one element of a refused family stands. Named as the
/// records name everything: the `ANIBACK` placement that draws the
/// plant's OWN art — `aniback_krzak`, the *krzak* whose sheet file the
/// owner himself attached to the ask. The `SOLID` word is still asked
/// where faces are stood (`wall_faces`), never here. Measured over every
/// bundle this repository cooks: exactly one placement answers it,
/// ENA.03's coral at (305,610), its record's box x=209..375 y=206..612,
/// hung from its
/// (305,610) ring at the ground line to y=206 at the high lane. The faces
/// it stands are that picture's own edges since 2026-12-14 — 27 of them,
/// stepping in from x=209 and x=375 at the crown to x=270 and x=308 at the
/// neck, 38 px of stem against a 64 px body (`wall_art::measure`; the
/// owner's "the wall can be as thin as possible, but it should be tall
/// enough that the oysters can't be easily bypassed, so the wall should
/// align with the plant's stem"); his "coral whole box" of the day before
/// is the shape that order took back, not the standing, and the height is
/// unchanged.
/// The
/// consequence is the level's own and was read before the word stood:
/// the box holds the TOOL it hands its lion — the reins at (330,500) —
/// and the way into it is over the top, above the faces' y=206 edge.
/// MEASURED AT THE ACCEPTED ROUTES, the same day the word stood: held
/// east along the opening lane the body came to rest at centre 177
/// (209 − `lion::BODY_HALF`) at every depth down to
/// the seabed, and every route of this level's recipe now crosses above
/// the faces' top edge — the accepted ones climb to it on their `u3.3` leg, bolts
/// out at the `RYBKA` gauntlet the level authored above the plant — and
/// reach the tool by diving in, `collected reins at (333,516)`. That one
/// number for every depth is retired by the drawing: held east now stops
/// the body at centre 177 at foot 300, 220 at foot 500 and 243 at the sand
/// (2026-12-14, the same day the faces moved). The
/// worded backdrops of SADES.06 and TUNGA.11 draw other art and stay
/// painted, and so do this level's own ship art and oil film beside it —
/// he has not named those, and the ship's refusal keeps its own
/// measurement (a body at y=300 stops at x=1 592 and the ride never
/// reaches its mount).
pub(crate) fn is_a_solid_plant(object: &PlacedObject) -> bool {
    crate::level::ObjectRole::classify(object) == crate::level::ObjectRole::SolidPlant
}

/// THE MOUNT THE REINS ANSWER: ENA.03's `KONIK` at (4 996,450) — the
/// level's only ride, and the third spelling of a wound machine: its
/// first state `A_RUN` writes no `WAIT` gate, and its only exit is
/// keyed to the level's ask, `[A_RUN] A_IDLE(0)=K_GEN1` — the very
/// line the wall law already cited as the ride's ask ("the `KONIK`'s
/// `K_GEN1` is the ride's ask", `Gadget::touch`). What it is NOT is
/// stated by the record's silences: no `damage=`, no `energy=`, no
/// `physics=` anywhere on it (manifest.ron:30363-30450, measured) —
/// it is no animal this engine chases or kills — and its `[A_IDLE]`
/// idle loop hands back to `A_RUN` by `AC_BREAK_NEXT`, so its own
/// free picture is an animal pacing for a rider. The machine claims
/// BY FAMILY NAME like every other (`is_asked_machine`'s law: the
/// shape alone would claim animals); its ask — arrival-with-reins at
/// the `ZONE` the level marks beside it — is answered in
/// `Lion::step_ride`, and the ride keeps `A_RUN` running for its
/// whole length (`keep_the_mount_running`).
pub(crate) fn is_mount(kind: &str) -> bool {
    crate::level::ObjectRole::classify_kind(kind) == crate::level::ObjectRole::Mount
}

/// THE BRANCH THAT BREAKS OFF: ZARIA.02's bare (`without leafs`) branch at
/// (1532,279), the one the parrots' hill ends on. `BRANCH.MOV` writes a
/// cycle a BODY starts — `[A_IDLE] A_WAIT(1)=AC_START`, the rest state's
/// only start keyed to a condition on the transition, the second spelling of
/// a wound machine (`is_asked_machine`) — and `[A_WAIT]` answers
/// `A_BREAK(1)=AC_TIME` / `A_IDLE(1)=AC_OFF`. The user asked for exactly
/// that picture's behaviour at it (2026-12-05: "near parrots is branch
/// without leafs it should be solid and after while of touching it should
/// fall down with animation branch_branch.png"), and the ground half is the
/// level's own: `level_build::branch_ground`.
pub(crate) fn is_branch(kind: &str) -> bool {
    kind.eq_ignore_ascii_case("BRANCH")
}

/// The ZARIA.02 water-raised families. `JBRANCH` grows (and, grown,
/// is the authored platform and its own `A_JUMP` spring); `TREE` —
/// the tree at (750,660) under the can-taught sign at (780,630), in
/// the rhino's ground — grows into its authored `0,0;60,0` platform
/// (the user, 2026-12-03: "that pouring close rhino should invoke
/// growing of tree_tree"); `ZTABL` morphs to its answer number. None
/// is ever asked through `touch` — a plant's other body ask, its
/// leaves' shake, is in `Gadget::shake`.
pub(crate) fn is_plant(kind: &str) -> bool {
    kind.eq_ignore_ascii_case("JBRANCH") || kind.eq_ignore_ascii_case("TREE")
}

/// Whether this plant's OWN rows name a throw at all: `JBRANCH.MOV`'s
/// `[A_WAIT] A_JUMP(1)=K_GEN2`, and nothing else. `TREE.MOV` is a grow and a
/// rest — the user at the plant by the rhino, 2026-12-05: "that plant should
/// simply grow up on use water can, and be after grown platform to go higher,
/// no additional logic" — so its crown is ground and nothing more. The same
/// reading keeps `plant_throw` from sizing a tree for a throw it never makes:
/// the chains it writes are chains of throws.
pub(crate) fn is_spring(object: &PlacedObject) -> bool {
    is_plant(&object.kind) && object.anims.iter().any(|anim| anim.state == "A_JUMP")
}

fn is_sign(kind: &str) -> bool {
    kind.eq_ignore_ascii_case("ZTABL")
}

/// The roped spring: ZARIA.02's line across the gap at the top of the
/// level (`JROPE` at (490,230), the drawn line its `collision` carries
/// from (490,235) to (695,230), tied to the level's own ledge
/// (460,235)…(495,235)). The solution glossary names this prop a rope
/// (docs/research/lew-leon-internet.md) and its record draws it as a
/// strung head — the sheets are `jrope_bat1/2/3`. It is NOT the other
/// rope in this game: `LINA` is a climbable (see `climb_zone`) and
/// never a spring, and the two families stay separate.
pub(crate) fn is_rope_spring(kind: &str) -> bool {
    kind.eq_ignore_ascii_case("JROPE")
}

/// The machines a lion CLIMBS: the `DRABINKA` ladders and `LINA` ropes
/// of both levels. One definition of that set, read by the two places
/// that ask it — the rung column (`climb_zone`) and the let-down that
/// comes before any column exists (`LETDOWN_SPEEDUP`).
pub(super) fn is_climbable(kind: &str) -> bool {
    kind.eq_ignore_ascii_case("LINA") || kind.eq_ignore_ascii_case("DRABINKA")
}

/// The machines the watering can owns: the plants and the sign. The
/// gate is not decoration — ZARIA.02's `POCISK` fruit wait on the
/// same `K_GEN1` the sign and plants do, so a pour aimed without a
/// family gate waters fruit and puts machines in flight that the
/// level hung for a throw. A word that reaches everything is not the
/// can's word (the user, 2026-12-03: pouring where none of the
/// puzzle stands "should do nothing").
///
/// The `DRABINKA` ladders USED to stand in this list: the engine read
/// their `[A_UP] WAIT K_GEN1` gate as the can's too, and the 2026-12-03
/// walkway measurements repeat `drabinka answered by the level's pour`.
/// That reading is superseded (the user, 2026-12-04, of the ladder
/// under the walkway — "ladder back to snake can be scroll down from
/// the grown, it should be possible only from platform above", and
/// asked, "only body touch from above"): a ladder is the level's way
/// for the LION, and what rolls it down is his body meeting the
/// stowed art — from the platform it hangs over, or up from a jump
/// below it as 2026-12-04's own SEP law reads (unchanged). The
/// record's gate spelling stays; the ask is no longer the water's.
fn is_cans_machine(kind: &str) -> bool {
    is_plant(kind) || is_sign(kind)
}

/// The families the lion's BODY never asks THROUGH `touch`, whatever
/// its position:
///
/// - the plant and the sign — the growth behind their `K_GEN1` is the
///   level's pour to answer (see `tick_gadgets`). Brushing one would
///   hand over the puzzle the can exists for, and the level placed
///   both out of a mere jump's reach for exactly that reason. A plant
///   IS asked one thing by a body — its own leaves' shake, never a
///   growth state, and never while the lion stands on the shape it
///   laid (`Gadget::shake`, `plant_body_asks`); a sign is asked
///   nothing;
/// - the roped spring — it asks its OWN question, a body CROSSING the
///   middle of its line with fall on him (`spring_the_rope`). The box
///   test would answer that for a walk off the ledge the line is tied
///   to, and its art box is the whole 460 px of a frame, not the line;
/// - the mount — a body brushing it asks its idle hop, and the level
///   already said what asks this machine: arrival-with-reins at the
///   `ZONE` it marks (`Lion::step_ride`, `is_mount`). The swim carries
///   a body through the mount's box on the way to that mark.
fn body_never_asks(kind: &str) -> bool {
    is_plant(kind) || is_sign(kind) || is_rope_spring(kind) || is_mount(kind)
}

/// When the caught lion is released: a fraction of the one-shot
/// cycle. The plant bends (0–~60%), whips back up (~60–80%) and
/// settles (last fifth). Throwing AT the end forced the impulse to
/// wait for the settle — it dragged; ~0.8 releases him WITH the
/// upswing, while the recovery frames still play behind him.
pub(crate) const FLING_MOMENT: f32 = 0.8;

/// How much faster the engine plays a climbable's LET-DOWN than the
/// record writes it. ENGINE LAW over a record, on the user's word
/// (2026-12-04, from the same ZARIA.02 play: "ladder near sep have
/// little lag since ladder roll down"). `DRAB.MOV`'s `[A_DROP]` is
/// nine rows of 500…200 ms — 2 700 source ms, 0.675 s on this engine's
/// ÷4 row clock, and 0.625 s for the 8-row ropes of ZARIA.01 — and no
/// ladder or rope is climbable before those rows END: the `K_NEVER`
/// park is the extended art, and until it is drawn the rung column
/// has not reached the lion. Measured at ZARIA.02's ladder at (180,245)
/// with the Up key held through the fall: the ask at presented frame
/// 24, the park and the grip at frame 65 — 41 frames, 0.68 s, the
/// rows exactly. Nor is there an earlier grip to be had for the asking:
/// the rung column IS the extended art (`climb_zone` asks `parked`),
/// and mid-fall the drawn column's bottom still stands tens of px
/// above the platform he stands on — only the 56 px slack of `in_reach`
/// reaches it, for a row or two, and it would hand the lion a column
/// whose rungs move under him. What answers the report is therefore
/// the clock, not a new state: the same nine frames, in half the time
/// — their order, their number and their sound row (`[A_DROP]
/// sample=6`, `drab.wav` at the second row) unchanged. The same
/// licence the climb's own pace takes on the rows that draw it (§The
/// climb), and a named property, never an edit to the cooked records.
pub(crate) const LETDOWN_SPEEDUP: f32 = 2.0;

/// How much faster a wall's marked target walks an ANSWERED line than
/// the record's own rows — the plate law made visible. His first
/// ask of this set piece (2026-12-15) was that the target flash and
/// move for a shot; this engine's own following reading retired the
/// plate at the end of that line. But the line is 5 200 ms of the
/// mark's own rows, ÷4 feed, 1.3 s in play — measured in a window the
/// same day, the plate read as never leaving at all (his word, the
/// owner's follow-up list of 2026-12-15, docs/JOURNAL.md). The answer
/// is the clock, as `LETDOWN_SPEEDUP` answered the ladder: the row
/// content, order and picture unchanged, the answered line run eight
/// times fast — 0.65 s of visible move, then gone. Only the line a
/// bolt ASKED runs at this tempo; the unasked flash before the first
/// shot keeps the record's 1.3 s cycle exactly. A named property
/// (`tunables`, `mark_line_speedup`), never an edit to the cooked
/// records.
pub(crate) const MARK_LINE_SPEEDUP: f32 = 8.0;

pub struct Gadget {
    /// Index into `manifest.objects`.
    pub src_index: usize,
    /// Which baked state of the object is live (starts at 0 = rest).
    state: usize,
    /// Gate engaged: draw the rest frame, wait for contact.
    held: bool,
    /// The properties this machine runs by — the values resolved for
    /// the level that placed it, from `from_placed`.
    props: Tunables,
    /// One-shot playback clock in real seconds.
    clock: f32,
    /// A caught lion: the plant is doing its full cocking gesture;
    /// the fling fires when the one-shot animation ENDS (see
    /// `take_fling`).
    pending_fling: bool,
    /// Set the tick the one-shot gesture completes.
    fling_ready: bool,
    /// Contact state last tick — PALMA crowns answer only the edge.
    was_touching: bool,
    /// Whether he was in the air and descending last tick — with
    /// `feet_on_polyline` two ticks later this is the difference between a
    /// landing (the plant's trampoline ask, and its only one) and a step
    /// onto its edge.
    falling_onto: bool,
    /// Whether THIS plant let him go and his feet have not found ground since
    /// — his own body, coming back down. The brush of its leaves is refused
    /// for the length of that flight (`answer_a_body`): the body a branch
    /// threw is not brushing it, it is returning to it, and asking `A_SHAKE`
    /// for the arc it started is what refused the landing its throw
    /// ("after fall when hit the ground branch throw it again", 2026-12-05).
    thrown_off: bool,
    /// Whether his feet were above a spring line last tick — the
    /// crossing edge is what makes a landing a landing for a line that
    /// is not terrain (the roped spring, `spring_the_rope`).
    feet_above_line: bool,
    /// Where a roped spring's surface stood last tick. Its picture
    /// moves — the line bends down and recoils up through its rows — and
    /// what the hold may carry him is as far as that surface moved, no
    /// further: the picture's own step, never a typed slack (the law is
    /// on `carry_on_rope`, 2026-12-04).
    held_surface: Option<f32>,
    /// The current state's clock, extended in seconds. The one engine-
    /// authored hold: `BRANCH.MOV`'s `[A_WAIT] time=10,30` is a RANGE and
    /// this repository's parser carries `time` as a single `Option<u32>`
    /// (`ll_format::mov`), so no number arrives with the state; what a
    /// touched branch waits before it breaks is the engine's named property
    /// (`tend_branch`, `branch_hold_ticks`). Cleared with every state, like
    /// the clock it lengthens.
    state_hold: f32,
    /// The row of the level's sound list this machine's running state
    /// asked for on this tick (`just_asked`), from its `sample=` and the
    /// `smpauto` written on one of its rows. `asked_state_done` keeps it
    /// to one ask per run of a state — a machine re-arms, and each run
    /// of its rows is one act.
    asked: Option<u32>,
    asked_done: bool,
    /// The faces this machine currently stands in the level's terrain
    /// (`wall_faces`): both side faces of the live state's picture
    /// where that state writes a `SOLID` word, and nothing where it
    /// does not. Armed at the load by `arm_the_wall_faces`, swapped at
    /// every state boundary by `reface_wall`.
    wall_faces: Vec<Wall>,
    /// A wall's marked target whose one line has run: its part is GONE
    /// from the level — not drawn, not asked, not stepped — the owner's
    /// ruling of 2026-12-15, at the same wall (docs/JOURNAL.md): a
    /// marked plate disappears after its first shot. The record's chain
    /// kept flashing its mark
    /// for a second keyed line and standing it in front of the wall
    /// for the rest of the level; this engine runs one line and then
    /// retires the picture (cited at the hand-off in `step`).
    gone: bool,
    /// Whether the marked target has been asked at all — whether its
    /// keyed line has been walked once. While its FIRST, unasked state
    /// loops its flash that clock is the record's, unaltered; once a
    /// bolt has walked a keyed line, the walk of that line runs at
    /// `MARK_LINE_SPEEDUP`, so the plate visibly moves and is gone
    /// inside a beat (the owner's follow-up at this wall, 2026-12-15,
    /// docs/JOURNAL.md: the plate must visibly disappear after its
    /// shot, and a 1.3 s walk of the record's rows read as never
    /// leaving). CITED, NOT DROPPED: the row content, order and
    /// picture are the record's; only the tempo of the answered line
    /// is the engine's, on the same authority as `LETDOWN_SPEEDUP`.
    mark_line_walked: bool,
    /// A standing wall's shot-by-shot loosening: how many bolts its own
    /// cycle has answered, and whether its row clock stands PARKED at a
    /// loosening row (its picture held there, faces and all, until the
    /// next bolt). The law and its sizing are on `WALL_CRUMBLE_SHOTS`;
    /// `answer_the_wall` sets the park and the last bolt releases it.
    wall_taps: usize,
    wall_parked: bool,
}

impl Gadget {
    pub fn from_placed(src_index: usize, object: &PlacedObject, props: Tunables) -> Option<Self> {
        is_gadget(object).then(|| Self {
            src_index,
            state: 0,
            // The rest state holds — behind a `WAIT` gate, or asked by
            // its own keyed transition (see `is_asked_machine`). The
            // key's NAME is the record's: ZTABL/JBRANCH write
            // `K_GEN1`, `TREE` writes `K_GEN2` on its `[A_TO_GROW]`,
            // `BRANCH` writes `AC_START` on its `[A_IDLE]` — a condition
            // the lion's body answers, which is no key of the level's and
            // is still the record's own spelling of a waiting machine
            // (`is_branch`). ONE OF THEM IS NOT PARKED AT THE LOAD: a wall's
            // marked target writes no `WAIT` gate word anywhere (its wall
            // does, `WAIT K_GEN1` on `A_RUN`), and its first state's rows are
            // a picture the level wants SEEN — the flash of `SKALA_A`'s
            // `A_RUN1`, which his list of 2026-12-15 asked for ("Before the
            // first shot, the target should flash"). `step` re-arms those rows
            // for this family below; nothing parks them.
            held: object.anims.first().is_some_and(|anim| anim.gate.is_some())
                || (is_asked_machine(object)
                    && !is_wall_target(&object.kind)
                    && object.anims.first().is_some_and(|anim| {
                        anim.transitions
                            .iter()
                            .any(|(_, condition)| condition.starts_with("K_") || condition == "AC_START")
                    })),
            clock: 0.0,
            pending_fling: false,
            fling_ready: false,
            was_touching: false,
            falling_onto: false,
            thrown_off: false,
            feet_above_line: false,
            held_surface: None,
            state_hold: 0.0,
            asked: None,
            asked_done: false,
            wall_faces: Vec::new(),
            gone: false,
            mark_line_walked: false,
            wall_taps: 0,
            wall_parked: false,
            props,
        })
    }

    pub fn held(&self) -> bool {
        self.held
    }

    /// Whether a wall's row clock is PARKED at a loosening row of its own
    /// cycle — the moment the next press asks (the law is on
    /// `answer_the_wall` and `WALL_CRUMBLE_SHOTS`). Test-facing: the live
    /// engine reads the flag where it stands, inside this module, and
    /// nothing outside it asks — a plain build must carry no dead getter.
    #[cfg(test)]
    pub(crate) fn wall_park_holds(&self) -> bool {
        self.wall_parked
    }

    /// Let this machine down to the state that simply STAYS — the one its
    /// record parks behind (`K_NEVER`), which is exactly the state its
    /// own trigger reaches in play: a ladder or rope extended to the
    /// ground, ready to be gripped. Asked for by `--climbs-down` and
    /// nothing else, because a mechanism the level only reaches after a
    /// long route still has to be verifiable from one command, like every
    /// other part of it. `false` is a machine with no such state.
    pub fn park(&mut self, object: &PlacedObject) -> bool {
        let Some(at) = object.anims.iter().position(|anim| anim.gate.as_deref() == Some("K_NEVER")) else {
            return false;
        };
        self.state = at;
        self.held = true;
        self.clock = 0.0;
        true
    }

    /// Which of the placement's authored states this machine is in —
    /// the one its `clock` is playing, and the one whose SHEET its
    /// frames belong to. The level's machines change state as they
    /// work (`POCISK`'s `A_RZUT` throw and its `A_DEAD` smoke are
    /// different sheets), so the draw path has to be told which one.
    pub fn state_index(&self) -> usize {
        self.state
    }

    /// Whether this picture is out of the level: a wall's marked target
    /// whose one line has run (the plate law, the owner's ruling of
    /// 2026-12-15).
    /// The draw, the ask and the face laws all refuse a gone machine.
    pub fn gone(&self) -> bool {
        self.gone
    }

    /// Per-tick contact plumbing. `PALMA` crowns answer only the
    /// rising EDGE: one brush is exactly one sway cycle, and standing
    /// on a crown never re-arms the machine — otherwise the lion
    /// would rattle it forever. Every other family answers while
    /// contact lasts (their machines self-lock once started).
    pub fn contact(&mut self, object: &PlacedObject, touching: bool) -> bool {
        // Palms sway once per brush, and a plant shakes its leaves once
        // per brush — standing under one, or walking past it slowly, is
        // one contact and one gesture, not one per tick. A branch breaks
        // once per brush for the same reason: its regrowth reaches its rest
        // state under a lion who never moved (`tend_branch`), and a branch
        // that re-asked there would fall on him for ever.
        let edge_only = object.kind.eq_ignore_ascii_case("PALMA") || is_plant(&object.kind) || is_branch(&object.kind);
        let fire = if edge_only { touching && !self.was_touching } else { touching };
        self.was_touching = touching;
        fire
    }

    /// True once a ladder/rope has reached its fully-extended parked
    /// state (the `K_NEVER` gate). That extended art is the climbable
    /// column — its rungs span the current frame's box.
    pub fn parked(&self, object: &PlacedObject) -> bool {
        self.held && object.anims[self.state].gate.as_deref() == Some("K_NEVER")
    }

    /// The row clock this machine plays its CURRENT state at: the
    /// level's ÷4 feed, except for a climbable's let-down, which the
    /// engine plays faster — the law and the record it overrides are on
    /// `LETDOWN_SPEEDUP`. Read from the live state instead of stored,
    /// so the frame draw, the hand-off at the end of the rows and the
    /// state's own sound ask can never disagree about what time it is.
    fn row_feed(&self, object: &PlacedObject) -> f32 {
        if is_climbable(&object.kind) && object.anims[self.state].state == "A_DROP" {
            TIME_FEED_SCALE * self.props.letdown_speedup
        } else if is_wall_target(&object.kind) && self.mark_line_walked {
            TIME_FEED_SCALE * self.props.mark_line_speedup
        } else {
            TIME_FEED_SCALE
        }
    }

    /// What to draw: (frame index, authored mirror) of the live state.
    /// Authored `0,duration` pacing rows hold the current picture
    /// (the playback component resolves them), they are never drawn
    /// as an index.
    pub fn current_frame(&self, object: &PlacedObject) -> (usize, bool) {
        let anim = &object.anims[self.state];
        if self.held || anim.timeline.is_empty() {
            return playback::held_frame(anim, 0);
        }
        let feed = self.row_feed(object);
        let mut elapsed = 0.0;
        let mut entry = anim.timeline.len() - 1;
        for (entry_index, (_, duration, _)) in anim.timeline.iter().enumerate() {
            elapsed += row_seconds(*duration, feed);
            if self.clock < elapsed {
                entry = entry_index;
                break;
            }
        }
        playback::held_frame(anim, entry)
    }

    /// Starting a state's rows again — its one-shot, a hand-off to the
    /// next state, or a spring machine re-arming. One run of a state's
    /// rows is one act, so it asks its sound once: this is where that
    /// counter is cleared.
    fn rewind(&mut self) {
        self.clock = 0.0;
        self.asked_done = false;
        self.held_surface = None;
        self.state_hold = 0.0;
    }

    /// Lengthen the CURRENT state's clock — the hold a record asked for in a
    /// form the cook could not carry (`state_hold`). Asked after the state is
    /// started; a state's one run of its rows is one act, so like the clock
    /// it lengthens it is cleared at every start.
    pub(crate) fn hold_state(&mut self, seconds: f32) {
        self.state_hold = seconds;
    }

    /// Start one of this machine's OWN states by name. The one case this
    /// engine runs today is a hand-off to a state the cook had to drop for
    /// want of art (`tend_branch`); the chain's next link is the record's
    /// word, not a new one.
    pub(crate) fn start_named(&mut self, object: &PlacedObject, state: &str) -> bool {
        let Some(next) = object.anims.iter().position(|anim| anim.state == state) else {
            return false;
        };
        self.state = next;
        self.held = false;
        self.rewind();
        true
    }

    /// The row of the level's sound list this machine asked for on this
    /// tick, from the state its clock is playing — taken once, like the
    /// fling.
    pub fn just_asked(&mut self) -> Option<u32> {
        self.asked.take()
    }

    /// The row of the level's sound list the live state asks for at this
    /// point of its own rows — asked once per run of the state
    /// (`rewind` clears it). `ask_at` reads the authored row-ms at the
    /// level's own feed; a state this engine re-clocks (`row_feed`) asks
    /// at the same point of ITS rows, so the word rides the picture
    /// however fast that picture runs.
    fn ask_of_state(&self, object: &PlacedObject, anim: &ll_format::manifest::ObjectAnim) -> Option<u32> {
        if self.asked_done {
            return None;
        }
        ask_at(Some(anim))
            .map(|(row, at)| (row, at * (TIME_FEED_SCALE / self.row_feed(object))))
            .filter(|(_, at)| self.clock >= *at)
            .map(|(row, _)| row)
    }

    /// Advance one physics tick: play the one-shot, follow its
    /// authored `AC_BREAK_NEXT` edge, or re-arm when there is none.
    pub fn step(&mut self, object: &PlacedObject, dt: f32) {
        if self.held || self.gone || self.wall_parked {
            // A held machine waits for its ask; a GONE mark is out of the
            // level; a wall PARKED at a loosening row keeps the picture
            // that row drew — rows, faces and all — until the next bolt
            // (`answer_the_wall` and `WALL_CRUMBLE_SHOTS`).
            return;
        }
        self.clock += dt;
        let anim = &object.anims[self.state];
        // What this machine SOUNDS like is its state's own word: `sample=`
        // names a row of the level's list and `smpauto` on one of the
        // state's rows says WHERE in the state to ask it, on the same row
        // clock `current_frame` draws these frames at. ZARIA.01 writes it
        // for two of its machines, and one of them was silent in every
        // reading this engine had: `[A_DROP] sample=6` of `DRAB.MOV` —
        // `drab.wav`, the ladder going down, asked at its SECOND row — and
        // `[A_RUN] sample=3` of `KAT.MOV`, the plant's own whip, asked at
        // the seventh row of its ten. A machine that names nothing makes
        // nothing: the palms, the rope and the parked crown are that
        // silence (`ask_of_state` is where that is read).
        if let Some(row) = self.ask_of_state(object, anim) {
            self.asked = Some(row);
            self.asked_done = true;
        }
        // THE WALL'S FALL IS NOT CUT. An earlier law of the same day
        // stopped an intermediate state of a wall rock at each stage
        // boundary until the next bolt; the owner refused it, because the
        // frames past the first row of `A_DESTROY` are the TOWER already
        // coming down and his four first shots may only move the bottom
        // stone (docs/JOURNAL.md, 2026-12-15). The holds now live in the
        // wall's own standing cycle — `answer_the_wall` parks its clock —
        // and once the record's hand-off is taken the rows run as the
        // record wrote them: their order, their clock, their sound.
        let total = rows::object_span_seconds(anim, self.row_feed(object));
        let total = total.max(0.05) + self.state_hold;
        // The launch moment: the upswing, a beat before the gesture
        // fully settles — full cocking motion first, but the impulse
        // rides the whip instead of waiting for it.
        if self.pending_fling && self.clock >= total * self.props.fling_moment {
            self.pending_fling = false;
            self.fling_ready = true;
        }
        if self.clock < total {
            return;
        }
        // The two authored hand-offs a state's rows can end on: the
        // `AC_BREAK_NEXT` break, and `AC_TIME` — the state's own clock
        // running out, the same reading this engine gives the lion's
        // `A_DEAD(33)=AC_TIME` line (lion.rs). ZARIA.02's `TREE` comes
        // home from its leaves' shake on only the second — `[A_SHAKE]
        // A_WAIT(1)=AC_TIME` — and `JBRANCH`, which writes the break
        // edge, is unchanged.
        if let Some(target) = anim
            .transitions
            .iter()
            .find(|(_, condition)| condition == "AC_BREAK_NEXT" || condition == "AC_TIME")
            .map(|(to_state, _)| to_state.clone())
            && let Some(next) = object.anims.iter().position(|anim| anim.state == target)
        {
            if is_wall_target(&object.kind) {
                // THE MARK IS GONE WHEN ITS ONE LINE HAS RUN (the owner's
                // ruling at the same wall, 2026-12-15, docs/JOURNAL.md, of
                // the blue target plate: a marked plate disappears after its
                // first shot). CITED, NOT DROPPED: the
                // chain this ends is the record's — `[A_MOVE1] AC_BREAK_NEXT →
                // A_RUN2`, a second flash and a second keyed line for a second
                // bolt — and this engine runs one line and retires the
                // picture. A mark no bolt ever met keeps flashing: this edge
                // is only ever reached from a state a bolt walked.
                self.gone = true;
                self.rewind();
                log::info!(
                    "the wall's marked target is gone: its one line ({}) ran, and the plate law takes the part out of the level",
                    anim.state
                );
                return;
            }
            log::debug!("gadget {} state → {target}", object.kind.to_lowercase());
            self.state = next;
            self.held = object.anims[next].gate.is_some();
            self.wall_taps = 0;
            self.wall_parked = false;
        } else if is_wall_target(&object.kind) {
            // THE MARK KEEPS FLASHING WHILE ITS LINE WAITS (his list of
            // 2026-12-15, his wall element: "Before the first shot, the
            // target should flash"). Every one of this mark's `A_RUN*` states
            // writes the SAME four rows — `[(0,2400),(1,200),(0,2400),
            // (2,200)]`, 5.2 s of its own row clock — and its only way
            // forward is a bolt on its keyed line, so the state it is waiting
            // in is a loop at that clock, not a park. Nothing of ours is
            // added: the rows are the timing, exactly as
            // `combat::the_state_loops_its_own_rows` reads them for a placed
            // object, and the two bright rows are bright in the sheet — frame
            // 1 recolours 116 px to (84,84,170) and frame 2 92 px to
            // (112,74,101) over the (22,37,71) they sit on (measured
            // 2026-12-15). CITED AS THE BOUNDARY of the law above, which
            // stands for every other machine this engine runs: the sign's
            // answer number, the branch's shake and the catapult's cock all
            // park at the frame their rows end on, and `is_wall_target` is
            // `SKALA_A`, a kind no staged level but ENA.03 places.
            self.held = false;
        } else if self.state != 0 {
            // A state whose rows end WITHOUT a hand-off stays: asked
            // again by its own transition lines (`[A_WAIT]`'s
            // `A_SHAKE(1)=K_GEN1`, `A_JUMP(1)=K_GEN2`) or asked by
            // nothing at all (the ZTABL's `A_NUMBER` — the answer
            // number, held for the rest of the level). The rest frame
            // is not a start line to return to; only a machine still
            // on its first state re-arms, as the catapult and the
            // palms do.
            self.held = true;
        } else {
            self.state = 0; // spring machines (catapult, palms) re-arm
            self.held = true;
        }
        self.rewind();
    }

    /// What the `K_GEN1` contact edge asks (main verifies geometry first).
    /// Returns whether the machine started. A parked `K_NEVER` gate
    /// never fires. The catapult CATCHES the lion instead of flinging
    /// it on the spot: the throw arrives when the cocking gesture
    /// ends (see `take_fling`), keeping art and impulse in step.
    pub fn touch(&mut self, object: &PlacedObject) -> bool {
        // THE WALL AND ITS TARGET ANSWER THE BOLT, NEVER THE BODY
        // (the v0.4 order's C2b, the owner's word at the set piece:
        // "the marked target, SHOT until one block crumbles"). This
        // replaces the body-contact arming this engine's `K_GEN1` law
        // gave `SKALA` on its own gate word: the meet ring the signal
        // usually is (the `KONIK`'s `K_GEN1` is the ride's ask, the
        // C6 plan names it) stands cited and overridden HERE, for
        // this family only — its ask is the shot, and a body brushing
        // the rock opens nothing.
        if is_wall_family(&object.kind) {
            return false;
        }
        // THE MOUNT ANSWERS ITS ARRIVAL, NEVER A BRUSH: its body ask
        // is the marked arrival with the reins (`Lion::step_ride`,
        // `is_mount`) — and this line's own citation, the `KONIK`'s
        // `K_GEN1` as the ride's ask, is kept there now, not on the
        // contact edge.
        if is_mount(&object.kind) {
            return false;
        }
        if !self.held {
            return false;
        }
        let anim = &object.anims[self.state];
        if anim.gate.as_deref() == Some("K_NEVER") {
            return false;
        }
        if let Some(target) =
            anim.transitions.iter().find(|(_, condition)| condition == "K_GEN1").map(|(to_state, _)| to_state.clone())
            && let Some(next) = object.anims.iter().position(|anim| anim.state == target)
        {
            self.state = next;
            self.held = false;
            self.rewind();
            return true;
        }
        self.held = false;
        self.rewind();
        self.pending_fling = object.kind.eq_ignore_ascii_case("KATAPULT");
        true
    }

    /// THE BOLT'S ASK, the wall family's only answer (see `touch` for
    /// why the body never asks them). A bolt that meets one of them
    /// asks its CURRENT state's `K_GEN1` line in either spelling the
    /// record wrote — a `WAIT K_GEN1` gate, which releases the state's
    /// own rows, or a transition keyed `K_GEN1`, which walks the chain
    /// (`is_asked_machine`'s second spelling) — and nothing else.
    /// WHAT THE BOLTS DO at ENA's set piece, since his list of
    /// 2026-12-15 (the two laws this engine runs over the records —
    /// each cited at its place in `step`): the FIRST met bolt walks
    /// the target's first keyed line, and when that line's rows end
    /// the mark is GONE — the owner's ruling that a marked plate
    /// disappears after its first shot; every met bolt after it asks
    /// the wall, whose own standing cycle is what those taps walk,
    /// one row each, until the last takes the record's hand-off and
    /// the pile comes down (`answer_the_wall`). The
    /// records' own thirds — two keyed lines on the mark, one gate on
    /// the wall — are CITED AT EACH of those two overrides, not
    /// dropped. The state's rows, the hand-offs and the crumble's own
    /// `sample=` row (ENA's `A_DESTROY` asks `walisie.wav` at its
    /// first row) are the row machine `step` already runs — this only
    /// answers the ask.
    pub fn answer_shot(&mut self, object: &PlacedObject) -> bool {
        // THE MOUNT ANSWERS NO BOLT: its one keyed line is the ride's
        // ask (`is_mount`) — no record asks a harpoon of the animal,
        // and the shot law is the wall family's alone (the C2b order).
        if is_mount(&object.kind) {
            return false;
        }
        // A GONE MARK answers nothing — it is out of the level (the plate
        // law in `step`).
        if self.gone {
            return false;
        }
        // A WALL answers every met bolt itself, parked or not: its own
        // cycle is what the taps walk (`answer_the_wall`), and the
        // parked-machine law below would refuse a wall mid-cycle.
        if is_wall_rock(&object.kind) {
            return self.answer_the_wall(object);
        }
        // A PARKED machine answers a bolt. ONE OF THEM ANSWERS WHILE ITS OWN
        // ROWS ARE RUNNING, because the mark of a wall set piece is never
        // parked (see `from_placed`, and the loop `step` keeps for it): its
        // next line is keyed to the ask, and the record lets it flash until
        // that ask arrives, so the ask is answered at any point of the flash.
        // No other machine moves here — for every other family in this engine,
        // including the wall itself, only a parked state is asked.
        if !self.held && !is_wall_target(&object.kind) {
            return false;
        }
        let anim = &object.anims[self.state];
        if anim.gate.as_deref() == Some("K_NEVER") {
            return false;
        }
        if let Some(target) =
            anim.transitions.iter().find(|(_, condition)| condition == "K_GEN1").map(|(to_state, _)| to_state.clone())
            && let Some(next) = object.anims.iter().position(|anim| anim.state == target)
        {
            self.state = next;
            self.held = false;
            self.mark_line_walked = is_wall_target(&object.kind);
            self.wall_taps = 0;
            self.wall_parked = false;
            self.rewind();
            return true;
        }
        // The gated spelling answers only a state that IS gated; a
        // state asked by nothing — the target once its chain has run
        // out — starts nothing, whatever met it.
        if anim.gate.is_none() {
            return false;
        }
        self.held = false;
        self.rewind();
        true
    }

    /// A WALL'S OWN ANSWER, one met bolt at a time (the law and its
    /// measurement are on `WALL_CRUMBLE_SHOTS`). Every tap is the same
    /// met ask; what differs is where it leaves the wall's ROW CLOCK.
    /// While taps remain before the last, the clock is PARKED at the
    /// NEXT row of the wall's own standing cycle — the cycle the record
    /// wrote as the wall's idle, which is where this art actually
    /// loosens its base slab — in order, one moving row per tap, so
    /// each shot moves the bottom stone a step further and nothing
    /// else, and the wall stays exactly as solid as it was. The last
    /// tap SETS THE REST OF THAT CYCLE RUNNING: the parked clock is
    /// simply let go, its remaining rows walk at their own holds, and
    /// the record's own `AC_BREAK_NEXT` then carries the wall into its
    /// fall, which runs with no cut in it (the owner's reading of
    /// 2026-12-16 — the last shot invokes the rest of the animation
    /// continuously; CITED AS REPLACED: this first jumped the clock to
    /// the cycle's end, which skipped those rows whole). A wall past
    /// its first state is falling or is rubble: its rows answer
    /// themselves and a bolt asks nothing of them.
    fn answer_the_wall(&mut self, object: &PlacedObject) -> bool {
        let anim = &object.anims[self.state];
        if self.state > 0 {
            return false;
        }
        // The taps that walk the cycle, and the one that ends it: the
        // property is the TOTAL count, so a property of one is the
        // record's own single cycle and parks nothing. A cycle with no
        // loosening rows past the lead-in is that case too — there is
        // nothing to hold, and the record's own rows are the answer.
        let taps_before_the_fall = (self.props.wall_crumble_shots.max(1) as usize) - 1;
        let loosens = anim.timeline.len() > STANDING_LEAD_IN_ROWS;
        if loosens && self.wall_taps < taps_before_the_fall {
            let row = loosen_row(anim.timeline.len(), self.wall_taps);
            self.held = false;
            self.wall_parked = true;
            self.clock = row_start_seconds(anim, row, self.row_feed(object));
            self.wall_taps += 1;
            log::info!(
                "the wall's base stone works loose at row {row} of its own {} cycle and holds there until the next bolt ({} of {} taps before the fall)",
                anim.state.to_lowercase(),
                self.wall_taps,
                taps_before_the_fall,
            );
            return true;
        }
        self.held = false;
        self.wall_parked = false;
        if self.wall_taps == 0 {
            // Nothing has been walked yet — the record's cycle runs from
            // its first row, as its own record runs it.
            self.rewind();
        }
        // The rest of the cycle has been invoked but not walked: this
        // bolt lets the parked clock GO — nothing more is set. Its
        // remaining rows walk at their own holds and the hand-off the
        // record wrote is what follows — not a stage of an engine-
        // authored cut, and no jump to the cycle's end (replaced
        // 2026-12-16: the first reading parked the clock AT the span,
        // which skipped every row past the last hold).
        self.wall_taps += 1;
        if loosens {
            log::info!(
                "the wall's {} bolts are answered: its own hand-off brings the pile down",
                self.props.wall_crumble_shots
            );
        } else {
            log::info!("the wall's cycle writes no rows to hold: its own hand-off runs the fall from this bolt");
        }
        true
    }

    /// What the lion's BODY asks of a plant (the user, 2026-12-04:
    /// "first plant (near rihno) should react on touch by animation of
    /// moving leafs", "branches should react on touch using animation").
    /// The ask is the held state's line AIMED AT `A_SHAKE` — the TARGET
    /// decides, whatever condition the record keyed that line to:
    /// `JBRANCH` writes `[A_WAIT] A_SHAKE(1)=K_GEN1`, `TREE` writes
    /// `[A_WAIT] A_SHAKE(1)=AC_START` — two spellings of one gesture,
    /// each read from the record that wrote it. Because the target, not
    /// the condition, names the ask, a touch can never start a growth
    /// state: `A_GROW(1)=K_GEN1` stays the pour's word (the same key on
    /// two lines, answered apart), and a rest state that never wrote an
    /// `A_SHAKE` line is asked nothing at all. A landing on a GROWN
    /// plant is not this ask either — it is `A_JUMP`'s, in
    /// `spring_the_jump`; the two answers never share a contact (the
    /// user's own answer at the same report: no shake when jumping on).
    pub fn shake(&mut self, object: &PlacedObject) -> bool {
        self.answer_toward(object, "A_SHAKE")
    }

    /// THE ASK IS READ BY THE STATE IT ANSWERS, NOT BY THE CONDITION — the
    /// same reason `shake` reads its target. One condition on two states is
    /// two different asks: the `JBRANCH` family keys `[A_WAIT] A_JUMP(1)=
    /// K_GEN2`, its throw, while the `TREE` by the rhino keys the SAME
    /// condition to its growth, `[A_TO_GROW] A_GROW(1)=K_GEN2`. A spring
    /// that asked the condition grew a tree that draws no throw and bounced
    /// the lion off it (the user, 2026-12-05: "first plant close rihno now
    /// can throw up lion and grown withoud use water can (hard to
    /// reproduce), appears when i jumping on platform above").
    pub(crate) fn answer_toward(&mut self, object: &PlacedObject, target: &str) -> bool {
        if !self.held {
            return false;
        }
        let Some(cond) = object.anims[self.state]
            .transitions
            .iter()
            .find(|(to_state, _)| to_state == target)
            .map(|(_, condition)| condition.clone())
        else {
            return false;
        };
        self.answer(object, &cond)
    }

    /// THE STRONGER ASK CUTS THE WEAKER ONE SHORT, AND TAKES THE RECORD'S OWN
    /// WAY HOME FIRST (2026-12-05, at the branch by the water-can sign: "branch
    /// should reacts not on jump but on contact after fall, so it throw up not
    /// when lion standing on branch nad presing jump, should after press jump
    /// normally go up, and bounce after hit surface of branch"). Measured live,
    /// the same day: a lion who jumps up onto the branch brushes its leaves on
    /// the way up (`gadget jbranch shakes: its A_SHAKE answers the touch at
    /// (1305,526)` — four rows of 500 ms), his feet meet the surface it laid
    /// half a second later, and the throw was refused: the branch was still
    /// shaking. The brush is a real ask and keeps its gesture; what outranks it
    /// is the contact, and the user's sentence says so — the bounce comes when he
    /// HITS the surface. So: ask the ask; where the current state's rows do not
    /// name it, follow that state's OWN hand-off line — the `AC_BREAK_NEXT` /
    /// `AC_TIME` edge `Gadget::step` follows when its rows run out — one step
    /// nearer the rest state, and ask again. Nothing is invented: the way home is
    /// the record's, the ask is the record's, and the only thing this engine adds
    /// is that it answers the landing before the leaf-shake has finished. A
    /// machine whose states name no way home answers nothing, exactly as before.
    pub(crate) fn answer_at_rest(&mut self, object: &PlacedObject, target: &str) -> bool {
        for _ in 0..object.anims.len() {
            if self.answer_toward(object, target) {
                return true;
            }
            // THE STATE THAT NAMES THE ASK IS ONLY FINISHING ITS ROWS. The
            // engine's law for a wound machine is that a state runs its rows
            // once and then STAYS, held, asking its own lines — so a machine
            // standing at the state that names this ask is one beat away from
            // asking it (`Gadget::step` ends the rows and sets `held` when they
            // run out). The landing does not wait out that beat: the rows are
            // ended, which is all their ending is, and the ask is made.
            if object.anims[self.state].transitions.iter().any(|(to_state, _)| to_state == target) {
                self.held = true;
                continue;
            }
            let Some((home, _)) = object.anims[self.state]
                .transitions
                .iter()
                .find(|(_, condition)| condition == "AC_BREAK_NEXT" || condition == "AC_TIME")
                .and_then(|(to_state, condition)| {
                    object
                        .anims
                        .iter()
                        .position(|anim| &anim.state == to_state)
                        .map(|anim_index| (anim_index, condition.clone()))
                })
            else {
                return false;
            };
            log::debug!("gadget {} state → {}", object.kind.to_lowercase(), object.anims[home].state);
            self.state = home;
            self.held = object.anims[home].gate.is_some();
            self.rewind();
        }
        false
    }

    /// Answer one named condition on the held state: the transition its
    /// own rows keyed to that condition starts, and nothing else moves.
    /// A state with no such line is not asking this thing — the level's
    /// pour answers a plant's `A_GROW(1)=K_GEN1`, the jump off a grown
    /// plant answers its `A_JUMP(1)=K_GEN2`, and neither answer reaches
    /// any other state. Unlike `touch`, there is no one-shot fallback:
    /// an ask this machine never wrote is simply not answered.
    pub fn answer(&mut self, object: &PlacedObject, cond: &str) -> bool {
        if !self.held {
            return false;
        }
        let Some(next) = object.anims[self.state]
            .transitions
            .iter()
            .find(|(_, condition)| condition == cond)
            .and_then(|(to_state, _)| object.anims.iter().position(|anim| &anim.state == to_state))
        else {
            return false;
        };
        self.state = next;
        self.held = false;
        self.rewind();
        true
    }

    /// True while the plant holds a caught lion through its cocking
    /// gesture (bend and release).
    pub fn winding(&self) -> bool {
        self.pending_fling
    }

    /// Catch the lion on this machine: it holds him through the rest of
    /// its own one-shot gesture and the release edge comes at
    /// `FLING_MOMENT` into it (see `take_fling`). The catapult arms
    /// this from its `K_GEN1` contact; the roped spring arms it from
    /// the landing that just asked its `A_JUMP2`. One law for a machine
    /// that has a lion on it: the impulse rides the art, it does not
    /// arrive before it.
    pub fn catch_lion(&mut self) {
        self.pending_fling = true;
    }

    /// Consumes the release edge: true on the tick the throw
    /// animation reaches its upswing (`FLING_MOMENT`) — main
    /// launches the lion then, riding the whip of the cocking
    /// motion rather than waiting for the plant to settle.
    pub fn take_fling(&mut self) -> bool {
        std::mem::replace(&mut self.fling_ready, false)
    }
}

/// How far the level's one pour carries its ask. ENGINE LAW — no
/// record states a reach. The number is read off the level's own
/// geometry: standing on the ground it reaches the plant shelf at the
/// first tower of ZARIA.02, and standing on that shelf it reaches the
/// next step of the route.
pub(crate) const POUR_REACH: f32 = 150.0;

/// The grown plant's spring, asked of the ENGINE rather than the level: the
/// extra a throw is given as a body leaves the grown shape
/// (`[A_WAIT] A_JUMP(1)=K_GEN2`). ENGINE LAW — the record writes the spring and
/// the row it sounds like, never its size. It ADDS to the lion's own jump rather
/// than replacing it, so his control over the jump (cut, steer, chain) is kept.
///
/// SINCE 2026-12-05 THIS IS WHAT STANDS WHERE THE LEVEL CANNOT BE ASKED, not a
/// number over every plant: `plant_throw` measures, per plant, the least let-go
/// that reaches that plant's next platform, and a plant the level sized throws by
/// that and nothing more ("only check that strenght of throwing will be
/// enought/not to big to achive, from first branch second, from second third and
/// from third platform close to two parrots", then "only that much as neccessary
/// to achive next platform"). ZARIA.02's three plants answer +46, +149 and +605
/// px/s; a plant with no measurable art, a level that places one isolated branch,
/// and every test fixture fall back here.
///
/// What makes a sound fallback was measured on 2026-12-04 at this same chain, and
/// the reading still holds as a window rather than as a value: the probe
/// `gadgets::tests::probes::branch_chain_probe_prints_the_hops` prints the hops —
/// at 700 a landing on one branch carries him to the next from any normal landing
/// spot, and from anywhere along the third branch the throw reaches the hill,
/// never its shelf below:
///
/// ```text
/// branch 1 (1375,585) + west, air-brake  -> (1182,438)  branch 2
/// branch 2 (1155,448) + cancel the drift -> (1197,273)  branch 3
/// branch 3 (1150,285) + east             -> (1415,317)  the hill
/// branch 3 (1170,276) + east             -> (1433,311)  the hill
/// branch 3 (1195,273) + east             -> (1455,300)  the hill
/// ```
///
/// The window is wide (the same take-off at 800 lands (1486,280), still on the
/// hill) and its floor is that last hop: at 500 the arc dips short of the hill's
/// west end and lands on the shelf under it at (1439,501); at 600 only a
/// take-off from the branch's very east tip clears it. The value this replaced —
/// 160, enough for single hops off the valley floor but not for the chain — is
/// quoted in docs/JOURNAL.md, with the day the chain stopped being one number's
/// business.
pub(crate) const PLANT_SPRING: f32 = 200.0;

/// How far ABOVE the lion's own feet a pour still reaches — measured
/// to where the machine is ROOTED (its placement anchor), not to its
/// art. ENGINE LAW, no record states it, read off ZARIA.02's tower at
/// x≈1300, the level's own three placements at each side of the line:
/// the plant rooted at (1308,575) MUST answer a lion on the floor at
/// 690 — 115 px up, the level's first pour ask ("make the JBRANCH
/// plants grow so the lion can jump on them") — while the sign rooted
/// at (1310,545), 145 px up, and the ladder rooted at (1350,505),
/// 185 px up, must NOT answer that ground pour; they wait for the
/// pour poured from the grown plant up the route (the user,
/// 2026-12-03: "150 px is ok, but it shouldn't catch object when it
/// is far upper place of pouring" and "on pouring on ground nothing
/// should happen in that place"). 130 px sits between the plant and
/// the sign: water answers machines standing near the lion's level,
/// not ones rooted on a terrace above him.
pub(crate) const POUR_UP: f32 = 130.0;

/// How long a touched branch holds before its own `AC_TIME` break, in
/// physics ticks. ENGINE LAW, and the record it stands in for cannot be
/// carried: `BRANCH.MOV` writes `[A_WAIT] time=10,30` — a RANGE, while this
/// repository's parser carries `time` as one `Option<u32>` (`ll_format::mov`)
/// — so no number reaches the engine with the state, and its two numbers are
/// in a unit no record here defines. What the user asked for is a while:
/// "after while of touching it should fall down" (2026-12-05), and a day
/// later the use that while is for: "branch near 2 parrots should give more
/// time before fall, it should make achivable next tree close of the berlo
/// using standard jump" — so the while is measured as the level's own
/// crossing, not as a feeling. The branch is 80 px and `run_speed` is 100
/// px/s: walking its full length and taking the jump off its far end is
/// 0.8 s + 0.7 s of flight. 300 ticks (2.5 s at the fixed step) is three of
/// those crossings — room to walk it, stop, and aim the jump — and the break
/// still comes to a body that simply stands there. A named property,
/// `branch_hold_ticks`; whether 2.5 s READS as a while is the window half of
/// this law and stays the human's.
pub(crate) const BRANCH_HOLD_TICKS: i64 = 300;

/// How far a `ZTABL` sign may stand from a plant and still be THAT
/// plant's number. ENGINE LAW, read off ZARIA.02 — the only level the
/// records carry the pair on, and they carry it three times over, each
/// sign laid beside one branch: (1310,545) stands 30 px above JBRANCH
/// (1308,575), (1090,390) 71 px from (1140,440), (1090,235) 63 px from
/// (1138,275). The NEXT branch of every one of those stands 125 px away
/// or further, so the pairing is the record's and this number only says
/// what "beside" measures — it sits in the gap between 71 and 125. It is
/// a bound on reading the record, not a feel knob, and no level's own
/// numbers state it.
pub(crate) const SIGN_BRANCH_PX: f32 = 96.0;

/// The branch a sign's number belongs to (see `SIGN_BRANCH_PX`): the
/// nearest of the can's plants within that distance of where the record
/// laid the sign. A sign with no plant beside it answers nothing — the
/// number of no branch is no branch's number.
fn paired_branch(objects: &[PlacedObject], sign: &PlacedObject) -> Option<usize> {
    let (sign_across, sign_line) = (sign.pos.left as f32, sign.pos.top as f32);
    objects
        .iter()
        .enumerate()
        .filter(|(_, object)| is_plant(&object.kind))
        .map(|(object_index, object)| {
            ((object.pos.left as f32 - sign_across).hypot(object.pos.top as f32 - sign_line), object_index)
        })
        .filter(|(distance, _)| *distance <= SIGN_BRANCH_PX)
        .min_by(|nearer, further| nearer.0.total_cmp(&further.0))
        .map(|(_, object_index)| object_index)
}

/// Whether a pour from `lion` (feet) reaches the machine: the box
/// itself, or an open gap no wider than the reach (`pour_reach`), AND
/// the machine not rooted far above the lion's own level — `root_y` is
/// the placement's own anchor, what the machine stands on. What is
/// rooted higher than the pour is poured past, not over (`pour_up`).
fn pour_reaches(lion: (f32, f32), b: (f32, f32, f32, f32), root_y: f32, reach: f32, up: f32) -> bool {
    if lion.1 - root_y > up {
        return false; // the machine is rooted far above the pour
    }
    let dx = (b.0 - lion.0).max(lion.0 - b.2).max(0.0);
    let dy = (b.1 - lion.1).max(lion.1 - b.3).max(0.0);
    dx * dx + dy * dy <= reach * reach
}

/// Which part of a spring's own line throws, as a fraction of that
/// line's length from its first authored point. ENGINE LAW, and the
/// user's word for it twice over (2026-12-04: "in context o line only
/// middle part of them shoud throw lion, in place when it is scraped,
/// rest of line should not invoke animation and throwing"; then, of the
/// same rope in play: "before first knot and after last knot line
/// should be penetrable and lion shouldnt bounce"). Where a line is
/// tied and where it simply runs out the art is drawn thin against its
/// anchor and there is nothing to bend under the lion; the part that
/// BENDS is the spring, and this engine reads that off the picture
/// rather than typing a shape to it.
///
/// MEASURED off ZARIA.02's rope art the same day, and pinned by
/// `the_ropes_spring_span_is_what_its_art_draws`, which decodes the
/// cooked sheet and refuses if these numbers drift. The
/// picture is drawn 460 px wide from world x=476 with four thick tie
/// blobs (knots) at x≈491-507, 610-623, 799-805, 905-921 and its
/// sagging section between the middle two; the level authored its
/// surface as x=490..695, which runs from inside the first knot across
/// the plain rope, over the knot at 610-623, and stops 72 px into the
/// sag. So the part that bends is x=623..799 — between the two free
/// knots, `SPRING_START` = 0.649 of that line.
///
/// THE SPAN IS THE PICTURE'S, NOT THE RECORD'S LAST POINT (same day,
/// the user's own drawing of this rope: its `jrope_bat1` picture pasted
/// with a red line at each of the two free knots — the middle of the
/// picture between them is "the middle area" he had asked for twice,
/// and his words with the picture were that the lion jumps on the rope
/// there, "it is similar to implemented"). The record's `collision`
/// array ENDS at x=695, 104 px short of the second knot, and that gap
/// is what made the chain the user asked for impossible: nothing
/// answered past 695, and the top path on the far side of the rope
/// (`(859,283)…(1145,269)`, where the level places its `JBRANCH` at
/// (1138,275)) begins 164 px past the line's end, measured short by
/// ~50 px of air. So the surface is read on PAST the record's last
/// point, along that point's own direction, as far as the picture's
/// next knot — `SPRING_STOP` = 1.507 of the authored line, which is
/// x=799, the near edge of the second knot. That IS an override of the
/// record cited here, and it costs little in the picture: measured off
/// the same sheet, the drawn rope's top edge across that stretch is
/// straight (a fit of its columns between the two knots leaves at most
/// 1.3 px of residual), and the record's own direction diverges from
/// that edge by under 4 px across the whole 104 px. So the line read on
/// continues the picture rather than inventing a shape. Everything outside the two
/// knots penetrates — no gesture, no throw, the body falls through the
/// picture — including the 104 px of rope the record never wrote and the
/// tie past the second knot.
pub(crate) const SPRING_START: f32 = 0.649;
pub(crate) const SPRING_STOP: f32 = 1.507;

/// How hard a roped spring throws: ENGINE LAW and the user's word for
/// it (2026-12-04, same play: "rope trampoline should continously
/// bumping lion, not only once" and "rope trampoline throw lion to
/// high"; then, at the same rope once its bed began following its own
/// picture, "lion on rope should be bump higher"). A trampoline is only
/// a trampoline while the body comes back DOWN onto it, so this is one
/// of two numbers that set how high he goes: the impulse, and the bed's
/// own recoil.
///
/// THE MEASUREMENT, AT THE DRAWN BED (the same day, ZARIA.02, standing
/// at one x on the middle of the bend, `--spawn 711,150 --script
/// 'i12.0'`, apex taken above the place the line caught him). The bed
/// gives him 30 px before any impulse is applied: the held lion rides the
/// format's deepest row ~76 px down and is lifted back up past the catch
/// point by the recoil row, which is where the impulse lands
/// (`FLING_MOMENT`, 210 ms of the 263 ms cycle). On top of that the
/// impulse carries `lift²/2g`:
///
/// | `rope_bounce` | impulse | highest point above the catch point |
/// |---|---|---|
/// | 240 (the first number) | 24 px | 53 px |
/// | 280 | 33 px | 61 px |
/// | **300** | **38 px** | **66 px** |
/// | 320 | 43 px | 71 px |
/// | 360 | 54 px | 82 px |
///
/// 300 px/s is the highest number that keeps both laws the reports
/// asked for: standing, the rope re-asks forever (16 takings in 12 s at
/// one x, `grounded` never true, no drift) and his rise stays under his
/// own jump's 100 px, where a jump and not a spring decides
/// (`the_ropes_bump_stays_under_his_own_jump`). 360 reaches 82 px, too
/// near a jump to be a spring.
///
/// WHAT SUPERSEDES THE OLD CAUTION. This constant carried 240 because
/// 320 px/s had been measured as a launch — "43 px of height and ~50 px
/// of drift per bounce… one landing of a walking lion was already past
/// the knot". That measurement was of the FIRST bed: a straight 205 px
/// array, an ask that stopped at its 72 px of drawn sag, and a hold that
/// pinned his x. The bed is now the picture's own bend, 176 px of it
/// answers, and the hold keeps the surface under him wherever he has
/// walked (`carry_on_rope`); measured at those, 300 px/s drifts nothing
/// when he asks nothing and carries him to the level's far side when he
/// holds a direction. The old number's argument was about the width of
/// the bed, and the width changed.
pub(crate) const ROPE_BOUNCE: f32 = 300.0;

// `ROPE_SIDEWAYS` (0.2) is GONE, superseded the same day at the same
// rope: it scaled a bouncing lion's sideways intent because a 72 px bend
// and free air cannot both be true, and the user's next report was of
// the keep itself — "when im pressing button forward on rope lion
// barerly moving forward", and asked for, "when lion is bumped
// up it should works similar like during jump in air". So his air is the
// level's one air after a rope's throw (`rope_throw`, `Lion::bounce`) and
// what bounds a bounce is the height plus the hold, which now keeps the
// LINE under him wherever he has walked (`carry_on_rope`) instead of the
// place that took him. The numbers that law is measured on are on its
// pins: `the_ropes_bump_is_vertical_and_its_hold_walks_with_him` and
// `a_lion_at_rest_bounces_on_the_rope_for_as_long_as_he_stays_on_it`.

/// The ride's picture, kept running: see the call in `tick_gadgets`
/// for the law. A mount he is NOT riding keeps its own hold — the
/// rest frame, waiting for the arrival the level marked.
fn keep_the_mount_running(gadgets: &mut [Gadget], level: &LevelAssets, lion: &Lion) {
    for gadget in gadgets.iter_mut() {
        if lion.mounted_on() != Some(gadget.src_index) || !gadget.held() {
            continue;
        }
        if let Some(object) = level.manifest.objects.get(gadget.src_index)
            && is_mount(&object.kind)
        {
            gadget.start_named(object, "A_RUN");
        }
    }
}

pub(crate) fn tick_gadgets(
    gadgets: &mut [Gadget],
    level: &LevelAssets,
    lion: &mut Lion,
    terrain: &mut crate::terrain::Terrain,
    pour_ask: bool,
    sound: &sound::Sound,
    props: &Tunables,
) {
    // THE CHAIN OF BRANCHES STARTS AGAIN WHERE HIS FEET FIND THE LEVEL'S OWN
    // GROUND ("on fail lion must start on first", 2026-12-05) — asked once a
    // tick, about every plant in play, before any plant is allowed to answer.
    let in_play = grown_plants(gadgets, level);
    ends_the_flight(lion, &in_play);
    // THE MET MOUNT RUNS ITS OWN PICTURE FOR THE WHOLE RIDE. Its
    // `A_RUN` rows end every pass on no auto hand-off — the state-0
    // re-arm holds it like the catapult's — and the ride has no
    // end the record writes, because the corridor's end is the
    // level's (`states_its_own_end`), not the machine's. So the
    // engine starts the state again at every re-arm, on the state's
    // own name: `[A_IDLE] A_RUN(0)=AC_BREAK_NEXT` is the record's
    // word for starting `A_RUN` at its first row, and that named
    // start (`Gadget::start_named`, built for the branch hand-off)
    // is the one run kept going — the chain's next link is the
    // record's word, never a new one.
    keep_the_mount_running(gadgets, level, lion);
    // Where the water lands, asked once for the whole pour: the same reach
    // measured of every machine of the can's family, and a sign may only be
    // asked by the branch it stands beside (`the_water_lands_on`).
    let watered: BTreeSet<usize> =
        if pour_ask { the_water_lands_on(gadgets, level, lion, props) } else { BTreeSet::new() };
    let (pictures, throws) = (&level.plant_pictures, &level.plant_throws);
    for gadget in gadgets {
        let Some(object) = level.manifest.objects.get(gadget.src_index) else { continue };
        let was_state = object.anims[gadget.state_index()].state.clone();
        gadget.step(object, PHYS_DT);
        lay_grown_plant(object, &was_state, gadget.state_index(), level.plant_pictures.get(&gadget.src_index), terrain);
        // A wall machine's faces belong to its live state: when the
        // machine crosses a state boundary this tick — a chain the
        // bolt started, a one-shot ending on its `AC_BREAK_NEXT`
        // edge — the old state's faces come down and the new
        // state's go up, before any body is next asked against them
        // (`reface_wall`, the same `was_state` grammar as
        // `lay_grown_plant` above).
        reface_wall(gadget, &was_state, object, level, terrain);
        // What a machine sounds like is written on its own state
        // (`sample=` + `smpauto`), so it ASKS, at the row and on the clock
        // its own art plays at: the ladder's `A_DROP` is `drab.wav` at its
        // second row, and `[A_RUN]` of `KATAPULT` asks the plant's own
        // `katapult.wav` at the seventh row of ten — the whip of the
        // throw, which is why the fling below no longer plays it. A machine
        // the level said nothing about (palms, rope, the parked crown) is
        // silent, and that is its silence.
        if let Some(row) = gadget.just_asked() {
            sound.play_index(row);
        }
        // The throw invokes at the END of the plant's animation —
        // and only while the lion is still on it. If he walked or
        // jumped off meanwhile, the cycle completes into nothing.
        if gadget.take_fling() {
            let_go(gadget, object, level, lion, props);
            continue;
        }
        if gadget.winding() {
            carry(gadget, object, level, lion, props);
            continue;
        }
        if pour_ask {
            answer_the_pour(gadget, object, &level.manifest.objects, &watered);
        }
        spring_the_jump(gadget, object, pictures.get(&gadget.src_index), throws.get(&gadget.src_index), lion, props);
        spring_the_rope(gadget, object, level.rope_pictures.get(&gadget.src_index), lion, props);
        answer_a_body(gadget, object, level, lion, terrain);
        tend_branch(gadget, object, &was_state, level, lion, terrain, props);
    }
}

/// The two spring families hold the lion through their own art, and the
/// surface they hold him ON is the difference: the rope has an authored
/// `collision` LINE and no body of its own in the level, so its hold is
/// that line; the catapult (and every plant that winds) carries him on
/// its PICTURE box, which is what its art moves under him.
fn carry(gadget: &mut Gadget, object: &PlacedObject, level: &LevelAssets, lion: &mut Lion, props: &Tunables) {
    if is_rope_spring(&object.kind) {
        carry_on_rope(gadget, object, level.rope_pictures.get(&gadget.src_index), lion, props);
    } else {
        carry_on_winding(gadget, object, level, lion);
    }
}

/// …and lets him go at the row its own gesture reaches the end of. Same
/// family split, same reason: the rope throws from its line's own
/// recoil, the plant from its art's whip.
fn let_go(gadget: &Gadget, object: &PlacedObject, level: &LevelAssets, lion: &mut Lion, props: &Tunables) {
    if is_rope_spring(&object.kind) {
        rope_throw(gadget, object, level.rope_pictures.get(&gadget.src_index), lion, props);
    } else {
        catapult_throw(object, level, lion, props);
    }
}

/// The machine in a WAITING state reads the lion's body against its own
/// PICTURE — the box its current frame draws, widened per family by
/// `gadget_touches` — and answers the touch its family allows. The edge
/// is `Gadget::contact`, so one brush is exactly one gesture: standing
/// on a palm never re-arms its sway.
///
/// A PLANT answers a body differently: never through `touch` — its
/// growth stays the can's word — but through its own leaves' shake
/// (`Gadget::shake`) where its art is brushed WITHOUT standing on the
/// shape it laid as ground. On that shape the body's ask is `A_JUMP`,
/// which `spring_the_jump` asked a few lines above and answers alone
/// (the user, 2026-12-04, answered at the report: no shake when
/// jumping on).
fn answer_a_body(
    gadget: &mut Gadget,
    object: &PlacedObject,
    level: &LevelAssets,
    lion: &mut Lion,
    terrain: &crate::terrain::Terrain,
) {
    // A machine that is not waiting for anything — mid-gesture, or at
    // rest with nothing keyed to its state — asks nothing of a body.
    if !gadget.held() {
        return;
    }
    let (frame, mirrored) = gadget.current_frame(object);
    let Some(body) = gadget_box(level, object, frame, mirrored) else {
        return;
    };
    if is_plant(&object.kind) {
        let surface = plant_surface(object, level.plant_pictures.get(&gadget.src_index));
        if shake_a_brush(gadget, object, body, &surface, lion) {
            log::info!(
                "gadget {} shakes: its `A_SHAKE` answers the touch at ({:.0},{:.0})",
                object.kind.to_lowercase(),
                lion.centre,
                lion.foot_line
            );
        }
        return;
    }
    if is_branch(&object.kind) {
        // Its body ask is `tend_branch` — this family's rest state keys its
        // start to `AC_START`, not to the `K_GEN1` that `touch` answers, and
        // its other ask, `AC_OFF`, is a body LEAVING.
        return;
    }
    if !gadget.contact(object, gadget_touches(&object.kind, body, lion, terrain)) {
        return;
    }
    if gadget.touch(object) {
        log::info!("gadget {} triggered", object.kind.to_lowercase());
    }
}

/// THE BRANCH BY THE PARROTS IS GROUND, AND A BODY STANDING ON IT BREAKS IT
/// OFF AFTER A WHILE (2026-12-05, the user at ZARIA.02: "near parrots is
/// branch without leafs it should be solid and after while of touching it
/// should fall down with animation branch_branch.png"). `BRANCH.MOV` writes
/// the cycle its art draws — `[A_IDLE] A_WAIT(1)=AC_START`, `[A_WAIT]
/// A_BREAK(1)=AC_TIME` and `A_IDLE(1)=AC_OFF`, `[A_BREAK]` six rows of 200
/// with `sample=33` (`galaz.wav`, asked at its second row) and
/// `A_TO_GROW(1)=AC_BREAK_NEXT`, `[A_GROW]` five rows of 300 back to
/// `A_IDLE` — and this function is the body's half of it, in the engine's
/// order each tick: the ground the record wrote going and coming back, the
/// hand-off the bundle cannot carry, then the two asks.
///
/// THE GROUND IS THE RECORD'S LINE, NOT A MEASURED PICTURE. `(1532,269)-
/// (1612,269)` is put down at load beside the palm crowns
/// (`level_build::branch_ground`), the `PALMA` precedent: measured off
/// `branch_branch.png`, the settled `A_WAIT` frame draws its top edge at
/// y≈265 along x 1531..1592 against that line's 269 — under 4 px, one
/// picture and one record saying one place. Where they disagree the picture
/// wins (`crate::plant_art`); where they agree there is nothing to choose.
/// It is ground while its rest state and `A_WAIT` hold it, and it falls with
/// `A_BREAK`: the surface goes when the break starts and comes back only
/// when the record's own regrowth reaches `A_IDLE`.
///
/// THE ASKS ARE THE BODY'S, EDGE BOTH WAYS: standing inside the picture its
/// current frame draws asks `AC_START`; walking off before it breaks asks
/// `AC_OFF` and the branch hangs again. One stand is one fall — `Gadget::
/// contact` is edge-only for this family, so the regrown branch waits for a
/// body that left and came back.
///
/// THE CLOCK THE RECORD COULD NOT CARRY: `[A_WAIT] time=10,30` is written as
/// a RANGE, and `ll_format::mov` carries `time` as one `Option<u32>`, so no
/// number reaches this engine with the state. What a touched branch waits is
/// therefore the engine's named property `branch_hold_ticks`, read as the
/// user's word — "after while of touching it should fall down".
///
/// THE HAND-OFF OUT OF `A_BREAK` NAMES A STATE THE BUNDLE CANNOT CARRY:
/// `[A_BREAK] A_TO_GROW(1)=AC_BREAK_NEXT`, and `[A_TO_GROW]` writes no
/// `seq=` line, so the cook has no sheet to bake and `ll_cook::pipeline`
/// drops the state — the manifest carries no `A_TO_GROW` to step into. That
/// block's own only line was `A_GROW(1)=AC_TIME`, and `[A_GROW]` begins at
/// frame 1, the frame `[A_TO_GROW]`'s single row `1,300` draws: the chain
/// continues into `A_GROW`, and what is lost is the artless beat between
/// them. No other family this engine drives hands off to a dropped state.
fn tend_branch(
    gadget: &mut Gadget,
    object: &PlacedObject,
    was_state: &str,
    level: &LevelAssets,
    lion: &Lion,
    terrain: &mut crate::terrain::Terrain,
    props: &Tunables,
) {
    if !is_branch(&object.kind) {
        return;
    }
    // Same box as every other machine's: `gadget_box` of the frame it is
    // drawing and the shared test of `gadget_touches`, so a body that never
    // meets the picture asks nothing however near it stands.
    let (frame, mirrored) = gadget.current_frame(object);
    let touching = gadget_box(level, object, frame, mirrored)
        .is_some_and(|body| gadget_touches(&object.kind, body, lion, terrain));
    branch_cycle(gadget, object, was_state, touching, terrain, props);
}

/// The cycle itself, asked by a `touching` its caller measured against the
/// picture the machine is drawing — split out for the same reason the
/// ladder's geometry is split from its ask: the box is the shared law
/// (`gadget_box`, `gadget_touches`), this record's cycle is the family's.
pub(crate) fn branch_cycle(
    gadget: &mut Gadget,
    object: &PlacedObject,
    was_state: &str,
    touching: bool,
    terrain: &mut crate::terrain::Terrain,
    props: &Tunables,
) {
    let state = object.anims[gadget.state_index()].state.clone();
    if was_state == "A_WAIT" && state == "A_BREAK" {
        terrain.remove_platforms(std::slice::from_ref(&object.collision));
        log::info!("the branch at ({},{}) breaks: its ground falls with it", object.pos.left, object.pos.top);
    } else if was_state == "A_GROW" && state == "A_IDLE" {
        terrain.add_platforms(std::slice::from_ref(&object.collision));
        log::info!("the branch at ({},{}) hangs again: its record's line is ground", object.pos.left, object.pos.top);
    }
    if state == "A_BREAK" && gadget.held() {
        // Its rows ended and the hand-off found nothing to step into — the
        // parked state. Follow the record's chain one link further.
        if gadget.start_named(object, "A_GROW") {
            log::debug!(
                "the branch at ({},{}) regrows: its `A_TO_GROW` carries no art",
                object.pos.left,
                object.pos.top
            );
        }
        return;
    }
    if gadget.contact(object, touching) && state == "A_IDLE" && gadget.answer(object, "AC_START") {
        gadget.hold_state(props.branch_hold_ticks as f32 * PHYS_DT);
        log::info!("gadget branch waits: its `A_WAIT` answers the body's touch");
    } else if state == "A_WAIT" && !touching {
        // `[A_WAIT] A_IDLE(1)=AC_OFF` — keyed on a state whose rows are
        // RUNNING (the record's clock and the engine's hold on them), so the
        // ask cannot wait for a `held` state the way `answer` does. The
        // target is still the record's own: read off the line, started by
        // name.
        let named = object.anims[gadget.state_index()]
            .transitions
            .iter()
            .find(|(_, condition)| condition == "AC_OFF")
            .map(|(to_state, _)| to_state.clone());
        if let Some(named) = named
            && gadget.start_named(object, &named)
        {
            log::info!("gadget branch hangs again: its `[A_WAIT] {named}(1)=AC_OFF` answers the body leaving");
        }
    }
}

/// THE PLANT'S HALF OF THAT ASK, in one question: are its leaves brushed
/// right now, and is its `A_SHAKE` started if so? Split out of
/// `answer_a_body` so a scenario pin can ask the live tick's own question —
/// `tick_gadgets` needs a `LevelAssets`, which needs a renderer, and the
/// level's own picture box does not.
fn shake_a_brush(
    gadget: &mut Gadget,
    object: &PlacedObject,
    picture: (f32, f32, f32, f32),
    surface: &[PointI32],
    lion: &Lion,
) -> bool {
    // THE BODY A PLANT THREW IS NOT BRUSHING IT — it is coming back to it.
    // His arc passes back through the same leaves it was thrown through, and
    // `[A_WAIT] A_SHAKE` runs four rows of 500 ms: the shake asked for that
    // flight is what refused his landing its second throw, one tick before he
    // reached the surface — "after fall when hit the ground branch throw it
    // again" (2026-12-05, at the water-can sign's branch). The flight ends at
    // his feet, wherever they find ground (`spring_the_jump` keeps the flag);
    // after that, a brush is a brush.
    if gadget.thrown_off {
        return false;
    }
    gadget.contact(object, plant_body_asks(picture, surface, lion)) && gadget.shake(object)
}

/// The body meets a plant's PICTURE (real contact with the art box, as
/// palms ask it — no halo) while NOT standing on the plant's own laid
/// shape: a brush of the leaves from the side or below. Standing or
/// landing on the laid line is `spring_the_jump`'s ground, not a brush;
/// a walk of a grown branch never sets its leaves moving.
///
/// "Standing on its own laid shape" is the engine's ONE standing question —
/// within one step of the surface (`lion::STEP_TOL`), the same reading
/// `Terrain::support` and the claim law use — and not an exact-geometry one.
/// The exact reading was the report: walking west along the branch at
/// (1308,575) his feet stood 5 px off its drawn edge at x=1214 (one step of
/// a sloped surface), so the engine called that a brush, asked `A_SHAKE`, and
/// for the 0.9 s of its rows the branch refused every jump he made —
/// "bouncable branches shoud make posible throw up not only at part on end
/// of branch close leafs" (2026-12-05). The walk is a stand; only a body the
/// surface does not hold is brushing it.
fn plant_body_asks(body: (f32, f32, f32, f32), surface: &[PointI32], lion: &Lion) -> bool {
    let on_its_own_ground =
        lion.grounded() && feet_on_polyline(surface, lion.centre, lion.foot_line, crate::lion::STEP_TOL);
    !on_its_own_ground
        && lion.foot_line > body.1
        && lion.foot_line - 56.0 < body.3
        && lion.centre + 20.0 > body.0
        && lion.centre - 20.0 < body.2
}

/// The catapult lets go: the full cocking gesture first, the impulse
/// at its upswing (FLING_MOMENT) — and only while the lion is still
/// on the plant (`still_on`); if he left it mid-gesture the cycle
/// completes into nothing.
fn catapult_throw(object: &PlacedObject, level: &LevelAssets, lion: &mut Lion, props: &Tunables) {
    let still_on = gadget_box(level, object, 0, object.anims[0].mirrored).is_some_and(|body| {
        lion.centre + 20.0 > body.0
            && lion.centre - 20.0 < body.2
            && lion.foot_line > body.1 - 40.0
            && lion.foot_line < body.1 + 60.0
    });
    if still_on {
        lion.launch(props.fling_velocity, props.fling_drift_across);
        log::info!("catapult fling at ({:.0},{:.0})", lion.centre, lion.foot_line);
    } else {
        log::debug!("catapult throw cancelled: the lion left the plant");
    }
}

/// While the plant animates, its (moving) top is a temporary one-way
/// surface: the lion can stand on it — natural idle pose, can walk or
/// jump off like any ground — and it carries him down through the bend.
fn carry_on_winding(gadget: &Gadget, object: &PlacedObject, level: &LevelAssets, lion: &mut Lion) {
    let (frame, mirrored) = gadget.current_frame(object);
    let Some(body) = gadget_box(level, object, frame, mirrored) else {
        return;
    };
    if lion.speed_down >= 0.0
        && lion.centre + 20.0 > body.0
        && lion.centre - 20.0 < body.2
        && lion.foot_line >= body.1 - 6.0
        && lion.foot_line <= body.1 + 30.0
    {
        lion.foot_line = body.1;
        lion.speed_down = 0.0;
        lion.set_temp_ground();
    }
}

/// Where the level's one pour LANDS: every machine of the can's family the
/// reach covers, as manifest indices, and the machine his feet are on is
/// never among them. A plant under his boots is a plant he is standing on,
/// not a plant he is watering — the difference the 2026-12-05 report turns
/// on (below). Asked once for the whole pour, so every machine is measured
/// by the same reach and the sign law below can ask what the same water
/// reached.
///
/// THE NUMBER BESIDE A BRANCH ANSWERS WITH THAT BRANCH (2026-12-05, at
/// ZARIA.02's tower of three: "number sign next to branch should appears
/// after use water can next to it, currently using can on branch 3 shows
/// number 3 on top and number 2 next to branch below"). Standing on the
/// middle branch to water the top one, one pour reached the top sign AND
/// the sign standing by the branch under his feet, and the level showed
/// two numbers for one watering. `paired_branch` is the record's own
/// pairing, and the sign's answer now rides the branch it was laid beside:
/// one watered branch, one number.
fn the_water_lands_on(gadgets: &[Gadget], level: &LevelAssets, lion: &Lion, props: &Tunables) -> BTreeSet<usize> {
    gadgets
        .iter()
        .filter_map(|gadget| {
            let object = level.manifest.objects.get(gadget.src_index)?;
            if !is_cans_machine(&object.kind)
                || feet_on_this_plant(lion, object, level.plant_pictures.get(&gadget.src_index))
            {
                return None;
            }
            let (frame, mirrored) = gadget.current_frame(object);
            let body = gadget_box(level, object, frame, mirrored)?;
            if pour_reaches((lion.centre, lion.foot_line), body, object.pos.top as f32, props.pour_reach, props.pour_up)
            {
                Some(gadget.src_index)
            } else {
                None
            }
        })
        .collect()
}

/// Which machine the press may ask at all: the water reached it, and a
/// `ZTABL` is asked only by the water that reached the branch it was laid
/// beside (`the_water_lands_on`, 2026-12-05). A plant is asked by the water
/// on itself, sign law or no sign law.
fn the_pour_asks(object: &PlacedObject, objects: &[PlacedObject], index: usize, watered: &BTreeSet<usize>) -> bool {
    watered.contains(&index)
        && (!is_sign(&object.kind) || paired_branch(objects, object).is_some_and(|branch| watered.contains(&branch)))
}

/// The level's one pour answers the asks it raised itself for:
/// ZARIA.02 writes `[A_DRAP] A_KONEWKA(1)=K_FIRE,K_F3` — the standing
/// press with the can — and its signs, plants and ladders hold their
/// rest frames behind the level's key (gated in `DRAB.MOV`'s `[A_UP]
/// WAIT K_GEN1`, keyed on the row in the ZTABL/JBRANCH records — and
/// on `TREE`'s row as `K_GEN2`, which is that record's own name for
/// the same ask; the engine never asks a machine by a key it did not
/// write). The press is the player's word — the ask lands on the tick
/// the pose starts, the same reading the walk-ends-the-radio and the
/// blow-ends-the-radio edges use.
fn answer_the_pour(gadget: &mut Gadget, object: &PlacedObject, objects: &[PlacedObject], watered: &BTreeSet<usize>) {
    if !gadget.held() {
        return;
    }
    // The pour answers the can's own machines — the sign and the
    // plants. A hanging fruit, a rope, a palm, a ladder or a
    // catapult was wound for another body and another key; the can
    // is not a universal lever (the user, 2026-12-03: pouring where
    // nothing of the puzzle stands "should do nothing"; and
    // 2026-12-04 taking the ladders out of the can's hand — see
    // `is_cans_machine`).
    if !is_cans_machine(&object.kind) || !the_pour_asks(object, objects, gadget.src_index, watered) {
        return;
    }
    let key = pour_ask(object, gadget.state_index());
    if gadget.answer(object, key) {
        log::info!("gadget {} answered by the level's pour", object.kind.to_lowercase());
    }
}

/// Which key the pour answers for this machine: the condition its OWN
/// held state keys its growth to — `TREE`'s `[A_TO_GROW] A_GROW(1)=
/// K_GEN2` is spelled with the level's second name, `JBRANCH`'s
/// `[A_IDLE] A_GROW(1)=K_GEN1` with the first — and otherwise the
/// level's standing key, `K_GEN1`, which is what the ladder's gate
/// and the sign's morph row carry. Two spellings of the same water,
/// each read from the record that wrote it.
fn pour_ask(object: &PlacedObject, state: usize) -> &str {
    if is_plant(&object.kind)
        && let Some((_, cond)) = object.anims[state].transitions.iter().find(|(to_state, _)| to_state == "A_GROW")
    {
        return cond;
    }
    "K_GEN1"
}

/// A grown plant springs the lion that jumps off it: `[A_WAIT]
/// A_JUMP(1)=K_GEN2 sample=24` — its own art and the row it names are
/// asked when the jump leaves the grown shape. This engine reads that
/// ask as the level's second condition (`K_GEN2`), raised by the lion
/// leaving this platform by jump; walking off its edge is gravity, not
/// an ask. The answer rides the jump he already started — the plant
/// adds to it, it does not replace it.
/// The grown plant's `A_JUMP` has two asks, and both are its own
/// `K_GEN2`: the lion's jump off it (`[A_WAIT] A_JUMP(1)=K_GEN2`,
/// 2026-12-03) and the landing on it — TRAMPOLINE LAW (2026-12-04, the
/// user: "branches (jbranch_jbranch.png) should works as trempoline,
/// similar like catapolt mechanism on begining of zaria 1, but throwing
/// higher"). The record's own hand-off makes the gesture repeatable —
/// `A_JUMP` ends `AC_BREAK_NEXT` back to `A_WAIT` — so a branch that has
/// thrown once is waiting for the next landing, exactly as the catapult
/// is a trampoline. The lift is the pair this engine already named for
/// this plant: his own `jump_velocity` plus the plant's `plant_spring` —
/// the branch throws higher than the cat's 420, as asked, and no third
/// number is invented. The landing must be a landing: he came down onto
/// the laid shape with fall on him (the KATAPULT reads the same
/// difference — a fling, not a brush), and a step off its edge asks
/// nothing.
///
/// THE PLANT THROWS WHERE ITS OWN PICTURE BENDS (2026-12-05, the user at
/// these same three plants: "bouncable branches shoud make posible throw up
/// not only at part on end of branch close leafs, from middle of branch to
/// end should make bounce", then "first lowest branch should be bouncable
/// from middle to end, two shorter should be bouncable on whole surface").
/// Two things were wrong, and the second was the report. FIRST: the walk was
/// being read as a brush — see `plant_body_asks` — so the branch spent its
/// `A_SHAKE` rows refusing the very jump asked on it. SECOND: a branch is
/// fixed at its tree and free at its end, and its throw art draws that; the
/// engine asked a spring at every px of the surface it lays. Now the ask is
/// the run the picture moves (`plant_art::PlantArt::spring_span`, measured
/// when the bundle loads): the plant at (1308,575) throws over x 1190..1293
/// of the 1189..1308 it lays — its own art stands still at the tree end,
/// which is also where the level's walkway stands — while the two short
/// plants throw from x≈1148 to their tips, all of the free arm. With no
/// throw art to measure, the whole surface asks, as before.
///
/// THE THROW IS STRAIGHT UP, AT BOTH ASKS (same day, and it supersedes the
/// sideways half this engine had just added: "throwing shouldnt consider
/// vector of running, it always should be thoriwing line up"). The record's
/// `[A_WAIT] A_JUMP(1)=K_GEN2` is a spring under his feet: what it adds is
/// upward — the landing and the press alike — and it neither takes from nor
/// adds to the line his body is going. Where his arc lands is therefore his
/// own steering, the air-intent law, which is what makes the level's stair
/// his to walk rather than the branch's to aim; the height is measured at the
/// level and pinned by `the_branch_chain_stairs_one_branch_at_a_time`.
///
/// HOW HARD, AND WHICH STEP OF A CHAIN (2026-12-05, the same three plants:
/// "only check that strenght of throwing will be enought/not to big to
/// achive, from first branch second, from second third and from third platform
/// close to two parrots", "third branch can throw lion out of up line of
/// level, but only that much as neccessary to achive next platform",
/// "branches must be use in order, it is imposible to jump instantly form
/// third branch, first must be jump from first to second, and from second to
/// third, but it is possible to jump multiple time on same branch since jump
/// to next, on fail lion must start on first"). One typed number cannot do
/// this, and the measurement said so at these plants: 200 px/s of added spring
/// stairs the two short branches and never reaches the parrots' hill; 400 skips
/// a branch and lands on the top one. So the strength is the level's, not a
/// knob: `plant_throw` reads, per plant, the LEAST let-go that carries a body
/// to that plant's next step — the next branch where the level places one, the
/// platform beyond where it places none — and `plant_spring` is the floor,
/// standing where nothing was measured. And the stair is climbed in order: a
/// branch whose plan names a branch before it (`PlantThrow::previous`) answers
/// only a body whose last throw came from that branch or from itself — the
/// second half of the user's sentence, that he may bounce here as often as he
/// likes, and the end of the first, that he may not enter the stair at its
/// top. `Lion::thrown_from` carries that history, and `ends_the_flight` erases
/// it where his feet find the level's own ground: a fall puts him back at the
/// first branch, the only one that answers an arrival there.
fn spring_the_jump(
    gadget: &mut Gadget,
    object: &PlacedObject,
    art: Option<&crate::plant_art::PlantArt>,
    plan: Option<&crate::plant_throw::PlantThrow>,
    lion: &mut Lion,
    props: &Tunables,
) {
    if !is_plant(&object.kind) || object.collision.len() < 2 {
        return;
    }
    // NO THROW IN THE RECORD, NO SPRING IN THE WORLD. A plant whose own rows
    // name no `A_JUMP` state is not a spring at all: the user at the plant by
    // the rhino, 2026-12-05: "that plant should simply grow up on use water
    // can, and be after grown platform to go higher, no additional logic".
    // `TREE.MOV` is exactly that record — a grow and a rest — and the engine
    // keeps its word: the crown it lays is ground, and nothing else.
    if !is_spring(object) {
        return;
    }
    let surface = plant_surface(object, art);
    let on_it = lion.grounded() && feet_on_polyline(&surface, lion.centre, lion.foot_line, crate::lion::STEP_TOL);
    let landing = on_it && gadget.falling_onto;
    gadget.falling_onto = !lion.grounded() && lion.speed_down > 0.0;
    // Where the picture bends is where the branch throws. No measured bend:
    // the whole surface, which is what the engine asked before the art was
    // read, and what a plant with no throw frames still asks.
    let throws = plant_throw_span(art).is_none_or(|(from, to)| (from..=to).contains(&lion.centre));
    let (lift, its_step) = asked_by_this_branch(plan, gadget.src_index, lion, props);
    // HIS FLIGHT IS OVER WHEN HIS FEET FIND GROUND — anywhere, not only this
    // plant's line. Until then he is the body this branch threw, and nothing
    // he does on the way back down is a brush of its leaves (`answer_a_body`).
    if lion.grounded() {
        gadget.thrown_off = false;
    }
    // THE ASK IS HIS BODY HITTING THE SURFACE, NOT HIS FINGER ON THE JUMP
    // KEY (2026-12-05, the user at the branch by the water-can sign: "branch
    // should reacts not on jump but on contact after fall, so it throw up not
    // when lion standing on branch nad presing jump, should after press jump
    // normally go up, and bounce after hit surface of branch"). A press while
    // he stands on the branch is HIS jump — `lion::JUMP_APEX_PX`, no spring,
    // and the branch answers nothing; it is the half of the 2026-12-04
    // trampoline law that is struck here, and `Gadget::stood_on`, cited as replaced went with
    // it. What the branch answers is the meeting: feet on the surface it laid
    // (`feet_on_polyline`, the one standing question) while the tick before
    // found him in the air and falling (`falling_onto`). That is also what
    // makes the surface a trampoline rather than a launch pad: every fall
    // onto it asks again, as its own `[A_JUMP] A_WAIT(1)=AC_BREAK_NEXT`
    // hands it back to the rest state to be asked.
    //
    // THE ASK IS STILL READ BY THE STATE IT ANSWERS, NOT BY THE KEY
    // (`answer_toward`), because the same condition is not one word across
    // this family: the `TREE` by the rhino keys `K_GEN2` to its GROWTH
    // (`[A_TO_GROW] A_GROW(1)=K_GEN2`) while `JBRANCH.MOV` keys it to the
    // throw (`[A_WAIT] A_JUMP(1)=K_GEN2`).
    if landing && throws && its_step && gadget.answer_at_rest(object, "A_JUMP") {
        lion.bounce(lift);
        lion.thrown_from = Some(gadget.src_index);
        gadget.thrown_off = true;
        log::info!(
            "the grown plant springs: its `A_JUMP` answers the landing on it at ({:.0},{:.0}), \
             the lion let go at {lift:.0} px/s",
            lion.centre,
            lion.foot_line
        );
    } else if landing && throws && !its_step {
        log::info!(
            "the grown plant waits: it is a later step of a chain of branches, and the body on it was not thrown here by the branch before it"
        );
    }
}

/// HOW HARD, AND WHICH STEP: the two questions a plant's plan answers, kept
/// together because they are the same reading — the strength is the least that
/// reaches this plant's next platform, and the platform is the next STEP, in
/// order (`plant_throw`).
///
/// HOW HARD: the plant's own measured minimum; and where the level could not be
/// asked — no plan at all — `plant_spring` (the law on that constant says why
/// it is a fallback and not a floor). A measured size is the level's answer to
/// "only that much as neccessary"; a property over-riding it would be this
/// engine answering instead.
///
/// WHICH STEP: a branch whose plan names a branch before it refuses a body that
/// did not arrive from that branch; a body THIS branch threw is always welcome
/// back ("it is possible to jump multiple time on same branch since jump to
/// next"), which is what keeps a branch a trampoline and not a turnstile. A
/// plant with no plan — an isolated branch, a fixture — answers any arrival.
fn asked_by_this_branch(
    plan: Option<&crate::plant_throw::PlantThrow>,
    this: usize,
    lion: &Lion,
    props: &Tunables,
) -> (f32, bool) {
    let lift = props.jump_velocity + plan.map_or(props.plant_spring, |throw| throw.extra_px_per_s);
    let its_step = plan.is_none_or(|throw| {
        throw.previous.is_none_or(|from| lion.thrown_from == Some(from) || lion.thrown_from == Some(this))
    });
    (lift, its_step)
}

/// THE ROPED SPRING — the second report of 2026-12-04, about the line
/// across the top of ZARIA.02 (the user: "line on the top should work
/// like trampoline, throw lion up sync with animation, look at video",
/// then "only middle part of them shoud throw lion … rest of line
/// should not invoke animation and throwing").
///
/// WHAT THE RECORD SAYS. `JROPE`'s `[A_IDLE]` keys three gestures to
/// the level's three conditions — `A_JUMP1(1)=K_GEN1`, `A_JUMP2(1)=
/// K_GEN2`, `A_JUMP3(1)=K_GEN3` — each on its own sheet
/// (`jrope_bat3/2/1`), each six rows (150,150,150,200,200,200 ms)
/// ending `AC_BREAK_NEXT` back to the rest. So the gesture is
/// repeatable by itself: a rope that has thrown once is waiting for the
/// next body, exactly as the cat's plant is. And the art is a spring's
/// art: frame 0 is the line at rest, frames 1-4 are the same line
/// drawn DEEPER (63→113 px below its anchor: the sag under a weight),
/// frame 5 moves the anchor up 39 px and draws the head above it (the
/// recoil), frames 6-7 are rest again.
///
/// WHAT THE ENGINE ASKS: one of the three, by WHERE the body landed —
/// see `deflection_ask` just above, which is that law and the record it
/// reads. (The first reading of this rope asked only `K_GEN2`, the same
/// key the grown branch's landing answers; that is superseded, and why
/// is written there.)
///
/// THE ASK IS A CROSSING, NOT A STAND: the rope's `collision` line is
/// not terrain, so nothing holds the lion there; the ask is his feet
/// crossing that line downward (`feet_above_line` last tick, on or past
/// it now, fall on him). Only the part of the line the picture BENDS
/// asks it — the rope between its knots, `SPRING_START`..`SPRING_STOP`;
/// its ties are silent, gesture included, and a body falls through them
/// — and the
/// throw is SYNCED: the rope keeps him on the line through its own rows
/// (`carry_on_rope`) and lets go at `FLING_MOMENT` into them, the one
/// law the cat's plant already runs. On the level's ÷4 row clock this
/// record's cycle is 263 ms — bend 163 ms, recoil row 163–213 ms — so
/// the impulse arrives at 210 ms, on that recoil row, a head shorter
/// than the gesture: the art and the impulse move together. Before this
/// the level had a picture and no body: the rope was a plain prop. The
/// throw is `ROPE_BOUNCE` — a bump sized to come back down onto the
/// line (the user asked for continuous bumping, and the measurement
/// that set the number is on that constant), not the plant's 1,190 px/s
/// pair, which turns a 205 px line into a one-time launch.
fn spring_the_rope(
    gadget: &mut Gadget,
    object: &PlacedObject,
    art: Option<&crate::rope_art::RopeArt>,
    lion: &mut Lion,
    props: &Tunables,
) {
    if !is_rope_spring(&object.kind) {
        return;
    }
    let Some((surface_line, at)) = rope_surface(gadget, object, art, lion.centre, props) else {
        gadget.feet_above_line = false;
        return;
    };
    let crossing = lion.speed_down > 0.0 && gadget.feet_above_line && lion.foot_line >= surface_line;
    gadget.feet_above_line = lion.foot_line < surface_line;
    let in_spring = (props.spring_start..=props.spring_stop).contains(&at);
    let asked = deflection_ask(object, art, lion.centre);
    if !crossing || !in_spring || !gadget.answer(object, asked) {
        return;
    }
    // The rope takes him: held on the line its own picture draws, the
    // throw coming with its own recoil row.
    gadget.catch_lion();
    lion.foot_line = surface_line;
    lion.speed_down = 0.0;
    lion.set_temp_ground();
    gadget.held_surface = Some(surface_line);
    log::info!(
        "the rope takes the landing at ({:.0},{:.0}): its `{}` asks, the lion is held on the line its picture draws",
        lion.centre,
        lion.foot_line,
        object.anims[gadget.state_index()].state
    );
}

/// Whether a roped spring has him this tick — the ONE test its hold and
/// its throw share, so the picture's own motion cannot cancel the throw
/// its own recoil row is supposed to make.
///
/// He is on the line if his feet are at it or through it (`slack`: the
/// 2 px the engine's own one-way surfaces use, `feet_on_polyline`, and
/// the 8 px the throw has always asked). Above it, he is on it only as
/// far as the line came to HIM: the distance its surface moved under him
/// since the last tick — `Gadget::held_surface`, the picture's own step,
/// never a typed slack. A body rising on his own key (`speed_down < 0.0`) has
/// left: the hold keeps its bed under him, it does not reel him in.
fn on_the_line(gadget: &Gadget, surface: f32, lion: &Lion, slack: f32) -> bool {
    let above = surface - lion.foot_line;
    if above <= slack {
        return true;
    }
    if lion.speed_down < 0.0 {
        return false;
    }
    let step = gadget.held_surface.map_or(0.0, |was| (surface - was).abs());
    above <= step + slack
}

/// The rope carries him while its rows run, and what carries him is the
/// line its PICTURE is drawing: the surface under his feet follows the
/// rope down through its bend and up through its recoil, at the x he has
/// walked to. The same hold the catapult's art gives (`carry_on_winding`),
/// read from the level's rope art instead of from a picture box — the
/// rope's frames are 460 px wide and their top is its anchor, not its
/// surface.
///
/// THE SURFACE MOVES, AND CARRIES HIM NO FURTHER THAN IT MOVED
/// (2026-12-04, the user at this rope: "bumping surface shouldnt by
/// flat it should follow the line shape(be lower)"). The first reading
/// kept him on the record's straight array; then the hold was the
/// authored polyline and he stood ~20 px above his own rope while its
/// art bent under him. The surface is now the drawn line of the frame
/// the machine is playing, so a hold is a trampoline's bed: it gives
/// under him by the 27-78 px the format he landed on draws and lifts him
/// back on its recoil row, which is where the impulse lands
/// (`FLING_MOMENT`) — the sync his first report asked for, now carried
/// by the body as well as the picture. What bounds the carry is the
/// picture's own step: the distance its surface moved under him since
/// the last tick, nothing typed. A body rising on his own key is never
/// pulled — the hold keeps its bed under him, it does not reel him in.
///
/// THE LINE IS A SURFACE UNDER HIM, NOT A PIN (2026-12-04, the user, at
/// the same rope: "when im pressing button forward on rope lion barerly
/// moving forward" and, asked how it should answer, "when lion is bumped
/// up it should works similar like during jump in air"). The first
/// reading held him AT the x that took him — `A_JUMP2` is the line's own
/// motion, drawn with nothing walking along it — and that made ~210 ms of
/// every 263 ms cycle deaf to his key: a held direction carried him 8 px
/// per cycle, which is the report. His feet are on the surface the rope
/// draws, and the engine's one answer for feet on a surface is that it is
/// ground: so the hold keeps the SURFACE under him wherever he has walked
/// to, never the place. That is the same rule the catapult's picture-box
/// hold runs (it carries its box; the lion walks inside it), and it costs
/// nothing in the picture: the rope's rows are its own vertical bend, and
/// its surface is a line that does not move sideways. Walking off the
/// part the picture bends ends the cycle as `rope_throw` already says —
/// into nothing, and the fall takes him.
fn carry_on_rope(
    gadget: &mut Gadget,
    object: &PlacedObject,
    art: Option<&crate::rope_art::RopeArt>,
    lion: &mut Lion,
    props: &Tunables,
) {
    let Some((surface, _)) = rope_surface(gadget, object, art, lion.centre, props) else {
        gadget.held_surface = None;
        return;
    };
    if on_the_line(gadget, surface, lion, 2.0) {
        lion.foot_line = surface;
        lion.speed_down = 0.0;
        lion.set_temp_ground();
    }
    gadget.held_surface = Some(surface);
}

/// The rope lets go at the recoil row of its own gesture, and only
/// while the lion still stands on the line; if he walked off it
/// mid-sag, the cycle completes into nothing. A BOUNCE, not a fling:
/// the height is `ROPE_BOUNCE` — a bump that brings him back down onto
/// the line, not a launch that carries him off it (the law and its
/// measurement are on the constant). AND THE BUMP IS ALONG THE ROPE'S
/// OWN LINE: the throw takes his landing speed with it, so he leaves
/// going straight up — `A_JUMP2` is a line bending back up, it has no
/// sideways word. HIS AIR IS HIS OWN, EXACTLY AS AFTER HIS OWN JUMP:
/// the throw is `Lion::bounce`, which is the one law that keeps a
/// body's air control after any impulse the level gave him, and the user
/// asked for nothing else at this rope (2026-12-04: "when lion is bumped
/// up it should works similar like during jump in air"). An earlier
/// reading scaled his sideways intent while a rope was bouncing him
/// (`rope_sideways`, `Lion::roped`, cited as replaced), because a 72 px bend and free air
/// cannot both be true — but the bounded bounce the reports wanted comes
/// from the hold being a surface he stands on (`carry_on_rope`) and the
/// throw's height, not from taking his air away from him; the keep is
/// superseded and his air is the level's one air.
fn rope_throw(
    gadget: &Gadget,
    object: &PlacedObject,
    art: Option<&crate::rope_art::RopeArt>,
    lion: &mut Lion,
    props: &Tunables,
) {
    let still_on = rope_surface(gadget, object, art, lion.centre, props)
        .is_some_and(|(surface, _)| on_the_line(gadget, surface, lion, 8.0));
    if !still_on {
        log::debug!("the rope's throw cancelled: the lion left the line");
        return;
    }
    let lift = props.rope_bounce;
    lion.bounce(lift);
    lion.speed_across = 0.0;
    let height = lift * lift / (2.0 * props.gravity_rise);
    log::info!(
        "the rope throws: its `{}` recoil lets the lion go at ({:.0},{:.0}) at {lift:.0} px/s, {height:.0} px up",
        object.anims[gadget.state_index()].state,
        lion.centre,
        lion.foot_line
    );
}

/// Who may trigger a gadget, per family:
/// - `KATAPULT`: only landing ON it from above (a fling, not a brush);
/// - `PALMA`: real body contact with the art box only — one sway
///   cycle per brush (edge-triggered, see `Gadget::contact`);
/// - `LINA` ropes and `DRABINKA` ladders: any body contact — you jump up
///   and grab the rope, or reach the stowed ladder from the platform
///   under it, and it comes down to where you can climb it. A ladder
///   asked from BELOW also needs the level's own say: it must hang
///   within one jump of the ground it hangs over
///   ([`ladder_asks_from_below`], the law and both readings it
///   balances).
///
/// The families the body never asks THROUGH this path are named in
/// `body_never_asks` — and a plant's one body ask, its leaves' shake,
/// lives beside it in `answer_a_body`, never in `touch`.
pub(crate) fn gadget_touches(
    kind: &str,
    body: (f32, f32, f32, f32),
    lion: &Lion,
    terrain: &crate::terrain::Terrain,
) -> bool {
    if body_never_asks(kind) {
        return false;
    }
    if kind.eq_ignore_ascii_case("KATAPULT") {
        return lion.speed_down > 0.0
            && lion.foot_line > body.1 - 8.0
            && lion.foot_line < body.1 + 24.0
            && (lion.centre - (body.0 + body.2) / 2.0).abs() < ((body.2 - body.0) / 2.0 - 4.0).max(8.0);
    }
    if kind.eq_ignore_ascii_case("PALMA") {
        // Palms are platforms: their sway starts on REAL contact
        // only — body inside the art box, no halo — and
        // `Gadget::contact` fires exactly one sway cycle per brush.
        return lion.foot_line > body.1
            && lion.foot_line - 56.0 < body.3
            && lion.centre + 20.0 > body.0
            && lion.centre - 20.0 < body.2;
    }
    // Shared body-vs-box test; `slack_x` widens the horizontal span
    // (ladders/ropes are thin props — their trigger zone reaches
    // ~25 px beyond the art box so a gentle aimed hop taps them).
    let within_line = lion.foot_line > body.1 - 58.0 && lion.foot_line - 56.0 < body.3;
    let overlap_across =
        |slack_across: f32| lion.centre + 20.0 + slack_across > body.0 && lion.centre - 20.0 - slack_across < body.2;
    // `DRABINKA` ladders ask the same test as the ropes: the lion's body
    // meets the hanging art, on foot or from a jump below it. That was
    // once narrowed to "only a catapult-launched arc" from ZARIA.01's
    // opening, which reaches its ladder flung off the cat at x=300 — and
    // that reading is what the user's two reports overrode (2026-12-04:
    // "ladder near sep still not roll down on touch", then "ladder should
    // roll down by jump from platform below in case of ladder below sep").
    // The level's own geometry is on their side: ZARIA.02 writes no
    // KATAPULT at all, and its ladder at (180,245) under the SEP's ledge
    // hangs its stowed bundle at (190,247)-(232,295) (the rest frame of
    // `drabinka_drabk`, 42x48 at `source_anchor (-10,-2)`) exactly one
    // held jump above the platform the level puts under it — the ground
    // line (117,384)…(456,399): from its 384 the apex carries his feet to
    // 271, inside that span. The same test is what lets him stand on the
    // walkway at (1294,569) and pull down the ladder at (1350,505), whose
    // drawn column reaches 599. A body that never meets the art still
    // asks nothing: the geometry below is the whole rule, plus the
    // level's own say on the one case of [`ladder_asks_from_below`].
    if kind.eq_ignore_ascii_case("DRABINKA") && !ladder_asks_from_below(body, lion, terrain) {
        return false;
    }
    within_line && overlap_across(25.0)
}

/// WHO MAY ASK A LADDER FROM BELOW — and THE LADDER HAS TO BE HIS TO
/// ASK (2026-12-05, the user at ZARIA.02: "ladder behind snake still
/// fallen on jump from ground"). A ladder let down is a route between
/// two levels; asked where it can be no route, its 0.675 s of `A_DROP`
/// is paid for nothing. So the level's own geometry decides: a body at
/// or above the bottom of the ladder's art is met where the ladder
/// hangs, and asks; a body UNDER it asks only where the level puts
/// ground within one held jump beneath that art. Where it does, the ask
/// is the shared test unchanged, exactly as the 2026-12-04 reports
/// asked ("ladder should roll down by platform below", quoted above):
/// ZARIA.02's ladder at (180,245) hangs its bundle at 247…295 over the
/// level's own platform `(117,384)…(456,399)` — 93 px, inside one jump
/// — and its one at (1350,505), bundle 507…555, over the walkway
/// `(1294,569)-(1361,569)` — 14 px. Where the level puts NO ground
/// within a jump under it the ladder hangs over a fall, and only a
/// body AT the level it hangs from asks it: its one at (1590,490),
/// bundle 492…540, has the ridge it hangs onto `(1368,513)…(1656,509)`
/// running THROUGH its art while the nearest ground below the bundle is
/// the valley floor `(1596,687)…(2289,691)` — 147 px, past one jump. A
/// lion on that floor asks nothing however he jumps there; a lion
/// standing on the ridge, inside its art, is answered. The reading this
/// narrows is that same 2026-12-04 sentence taken as "any platform
/// below"; it first read "the platform below, where the level put one
/// within a jump" — and the user's next report of the same day narrowed
/// it once more, to the platform under the BODY ([`stands_on_the_platform_
/// it_hangs_over`]), which is the only one its two routes ever were. A rope keeps the
/// unchanged ask: let down it brings its own line to the body that
/// touched it, so it is a route from wherever it is met (ZARIA.01's
/// rope at (525,525) is asked at the foot of an arc, not from a
/// platform).
fn ladder_asks_from_below(body: (f32, f32, f32, f32), lion: &Lion, terrain: &crate::terrain::Terrain) -> bool {
    lion.foot_line <= body.3 || stands_on_the_platform_it_hangs_over(body, lion, terrain)
}

/// WHETHER THE GROUND THIS BODY STANDS ON IS THE PLATFORM THE LADDER HANGS
/// ACROSS (2026-12-05, the user's next report at the same law: "ladder
/// behind snake still fall down when lion jump to it direction"). The gate
/// above it asked the LEVEL: is there ground within one held jump under
/// this bundle anywhere across the band a body could ask from. That answers
/// for a body standing on the walkway at (1294,569)…(1361,569), and it
/// answers just the same for a body on the valley floor 121 px under that
/// walkway — which is the report: the ladder at (1350,505) unrolls for a
/// lion who is not at the level it hangs across, and whose own jump cannot
/// reach the walkway it would lead him to. So the reach stays the level's
/// and the QUESTION becomes the body's: the surface asked is the one under
/// HIS OWN column, and it claims the ask only if it is the ground within
/// one held jump of the bundle — the platform he is standing on, or jumped
/// from. A body past the edge of that platform is not standing on it, and
/// the ask stops with it: the same one-rule reading `hangs_within_a_jump_
/// of_ground`'s band gave every body under the ladder, narrowed to the body
/// the route belongs to.
fn stands_on_the_platform_it_hangs_over(
    body: (f32, f32, f32, f32),
    lion: &Lion,
    terrain: &crate::terrain::Terrain,
) -> bool {
    terrain
        .surface_below(lion.centre, lion.foot_line - 1.0, body.3 + crate::lion::JUMP_APEX_PX)
        .is_some_and(|(_, surface_line)| surface_line - body.3 <= crate::lion::JUMP_APEX_PX)
}

mod overlays;
mod surfaces;

pub(crate) use overlays::*;
pub(crate) use surfaces::*;

#[cfg(test)]
mod tests;
