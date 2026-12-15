//! Creatures: placed objects the level authored as physics actors
//! (`bounds=` plus a BY_X walking state carrying F/T/G — or, when the
//! level's own rows speak the water that IS the level, that water's
//! unboxed animals: see `is_actor`). They patrol
//! their authored bounds, notice the lion within `scope=`, attack
//! inside the reference project's pinned danger box, and land on the
//! same one-way terrain as the lion. Every movement number is the
//! authored F/T/G verbatim — the originals ARE the feel (worms crawl
//! at their authored 40 px/s).
//!
//! Two animation feeds, exactly as the originals control (the
//! reference's measured `obj_walk` law): a BY_X walk state is fed by
//! DISTANCE — its timeline "durations" are per-frame px thresholds
//! (2..10 px in the real data), so legs stay synced to the stride at
//! any speed and a standing creature freezes mid-pose. Time-fed states
//! (A_ATAK, A_DOSTAL, …) carry real ms and play on the clock.
//!
//! Physics body: `foot_line` is the rest frame's bottom line (its foot). That
//! makes the resting draw position byte-identical to the authored
//! placement — `pos.top + h_rest - h_rest == pos.top` — while giving the
//! swept landing a true foot to land with.
//!
//! Facing: every walk frame in this game is authored `-n`, and play
//! shows the creatures must face their direction of travel — facing
//! left draws the art UNflipped, facing right flips it (verified
//! against the original's look: the `-n` sign marks art stored for the
//! entity's natural left-facing pose, the sign itself is then the
//! flip request for right). The draw flag is the authored sign XOR-ed
//! with "facing right": `-n` art shows unflipped facing left.

//! The stage an animal's own record writes — its states, its physics and
//! its edges, run off the leaf — lives in [`fight`] beside the body that
//! runs them. Its four named gaps are re-stated here because the rest of
//! this crate reads them by this path (`tunables`, `entities`, `lib`).
mod fight;

pub(crate) use fight::{
    BOSS_ARENA_PX, BOSS_BOMB_SECONDS, BOSS_FIGHT_SECONDS, BOSS_FLIGHT_LIFT_PX, BOSS_STOP_PX, writes_its_own_fight,
};
use fight::{FightScript, RunningFight};

use ll_cook::manifest::{NO_ART_FRAME, ObjectAnim, PlacedObject, StateTimeline};

use crate::combat::{BlowBudget, blow_is_out};
use crate::lion::{Facing, MAX_FALL, STEP_TOL, approach};
use crate::playback::{self, Animator};
use crate::rows::{self, TIME_FEED_SCALE};
use crate::terrain::Terrain;
use crate::tunables::Tunables;

/// The reference recompile's pinned class attack box (0x61b6e): a
/// DANGER-flagged object enters A_ATAK when the lion is this close.
/// A named stand-in for the original per-class attack AI, same as there.
pub const ATTACK_BOX: (f32, f32) = (40.0, 50.0);

/// How far out an animal that CARRIES a thrown body reaches with its own
/// body. ENGINE LAW, read off the art the level ships for the gesture:
/// `sep_attack` is twelve rows whose `ATC_ON` row is the egg leaving the
/// hand and whose next rows are the bird throwing its whole weight after
/// it — wings out, the drawn body reaching some 60 px past its own
/// anchor where its standing art ends at 30. So a lion inside that line
/// is met by the animal, and only what is past it is answered with what
/// the animal carries: the throw's near edge IS the body's far edge, and
/// the same box is what the blow then lands in. An animal with nothing
/// to throw keeps the 40 px reach of the class box — a rhino, a lizard,
/// a fish are met at contact, which is what their rows are for.
pub const MELEE_REACH: f32 = 60.0;

/// Cooldown after an attack completes, so a creature does not stutter
/// its attack animation while the lion stands in the box.
pub(crate) const ATTACK_COOLDOWN: f32 = 0.8;

/// How far an animal's THROW carries, px from its hand. ENGINE LAW, and
/// nothing in the data says it: `bounds=` is the strip it walks, `scope=`
/// is what it CHASES (ZARIA.01 writes its birds 40 and 200 — body
/// ranges, and a bird that only notices a lion 40 px away has no
/// throwing range at all), and no record has a word for the reach of a
/// body it lets go of. This number is the arm, not the eye: it is what a
/// body let go at `THROW_PUSH` from a perch above the ground actually
/// carries in this level's geometry, so an animal never starts a gesture
/// at a lion the thing it carries could not reach.
pub const THROW_RANGE: f32 = 260.0;

/// How far above the lion's foot point an animal aims a throw at him:
/// his middle. The foot point itself is ON the ground he stands on, so
/// a line drawn to it is always cut by that ground — and a body let go
/// from a perch meets him somewhere in between, not at his shoes. Half
/// of the lion's authored body box (`lion_body` draws him y-92..y-32).
const LION_MID: f32 = 62.0;

/// The point an animal aims a throw at: the lion's middle.
fn lion_aim(lion: (f32, f32)) -> (f32, f32) {
    (lion.0, lion.1 - LION_MID)
}

/// Safety floor for one state's playback length when its timeline
/// carries no usable durations.
pub(crate) const FALLBACK_STATE_SECONDS: f32 = 1.2;

/// When an animal's blow is out as a fraction of its own `A_ATAK` row
/// list — ONLY for a state that arms no window of its own, since every
/// attacking animal on this level writes its own `ATC_ON`…`ATC_OFF`
/// rows and those are read instead (`strike_rows`). ENGINE LAW for that
/// leftover case, and it has to be: with no rows to read, which part of
/// a state reaches the lion is unreadable and was always going to be
/// this engine's. It follows the shape every 2D action game gives an
/// attack: startup (the wind-up the player reads), active (the strike),
/// recovery (the pull-back that can be punished), and it is calibrated
/// on the art the animals actually draw — the frames they draw WIDE. A
/// worm's attack sheet goes five narrow rearing frames (20×27 … 24×36)
/// and then `52×22`, `38×19`: its 6th and 7th of eight, 0.62…0.87 of
/// the state. The sep's widest frame, 140 px across, is 6th of the
/// twelve rows its state walks. Everything the animals draw as a strike
/// falls in 0.4…0.8, so that is the window; a touch before it or after
/// it is the animal standing with its mouth open. Where the record does
/// say, that reading was wrong: it puts the spider's bite at rows
/// 7…12 of twelve, not 5…10, and the lion was being bitten a whole
/// wind-up before the spider's art reached its fangs.
pub(crate) const STRIKE_START: f32 = 0.4;
pub(crate) const STRIKE_END: f32 = 0.8;

/// How far the rhinoceros at least notices the lion, px, on either axis.
/// ENGINE LAW, and the record is what needs it: `NOSOROG` is the only
/// animal on this level with a `scope=` that is tall and thin —
/// `[40, 150]`: forty px along the path, a hundred and fifty up and
/// down. Read literally it can only ever see a lion that is already on
/// top of it, because the box it strikes with is 40 px wide
/// (`ATTACK_BOX`) — so the `accel: (180, 0)` its `A_RUN` carries, the
/// hardest-starting locomotion of any animal here (the spiders and the
/// lizards start at 100, the seps at 110, and every one of them caps at
/// the same 40 px/s), is never asked to do anything: a lion walking at
/// 180 px/s covers those forty px in a fifth of a second, while the
/// rhino's own horn comes out 1.2 s into its attack (rows 3…7 of nine
/// 400 ms rows). A rhino that first notices the lion when the lion is
/// inside its own reach is a prop with legs. The floor is the record's
/// OWN second number — it already claims to notice 150 px up and down —
/// and 150 is inside the range the level's other placements use
/// sideways (the spiders 100, the SEP2 on the terrace 200), and inside
/// the 270 px `bounds=` strip it was given.
///
/// THE SAME FLOOR APPLIES TO BOTH HALVES OF THE BOX (2026-12-05, the
/// second rhino report: "rihno seems be inconsistent in context of
/// attack moment with zaria 1 rihno"). ZARIA.02's `NOSOROG` at (500,650)
/// writes `scope=60` — one number, so its vertical half repeats it —
/// while ZARIA.01's at (1700,600) writes `scope=40,150`. What the two
/// records DO spell the same is the animal: `accel=(180,0)`, the same
/// cap, nine 400 ms attack rows with the horn at the same rows. Only the
/// notice differs — and the notice box's height is what decides whether
/// the animal CHASES, which is what decides where it happens to be
/// standing when the lion arrives. (Its `bounds=` strip and its energy
/// are the level's own and stay different: 340…700 at 80 against
/// 1680…1950 at 60.) One floor on both axes is one rhino, on both
/// levels; `the_two_rhinos_of_the_two_levels_are_driven_by_one_law`
/// pins the built boxes, the motion and the gesture equal and asks both
/// animals the same approach.
pub const RHINO_NOTICE_PX: f32 = 150.0;

/// A creature that sinks this far past the world floor fell into a pit:
/// return it to its authored post.
pub(crate) const PIT_RESPAWN_MARGIN: f32 = 200.0;

/// How fast a generator's bird flies its screen, px/s west. CITED, NOT
/// DROPPED: all five `GPTAK_RA` members state `T=5,5` — five px/s — and
/// the level's own films cannot tell a bird moving at five px/s from one
/// not moving at all (roadmap §Q8). Five px/s is what the user's eighth
/// word on this sky refused, verbatim: "all birds stay in place, should
/// be as obstacles along the way randomly appears from right edge of
/// screen and fly to left edge" (2026-12-07). The same sitting's ninth
/// word asked the flight slower: "should be slower" — 150 px/s, half
/// the 300 that word first shipped at. The twenty-sixth word asked for
/// less (2026-12-08: "birds are bit to fast"), and 150 → 120 is that
/// word read as "a bit": a 1 700 px view crossed at 120 px/s is ~14.2 s
/// of visible flight — still longer than a whole ride-screen of warning,
/// still an object the player has TIME to steer around — and at the
/// ride's own authored 90 px/s (`[A_RIGHT_WUL]` `T=90`) it still closes
/// on the balloon in ~8.1 s. At 150 that closing was ~7 s, which the
/// user's hands refused. That is the standing order
/// (playability over the literal record, AGENTS.md invariants) applied
/// to one number; the drive's PUSH stays the record's (`G=20,0`), and a
/// bird entering from behind the right edge is put in at this speed
/// because a bird flying in is already flying.
pub const FLOCK_BIRD_SPEED: f32 = 120.0;

/// The shortest wait, seconds, between a flock bird leaving the view's
/// left edge and flying in again behind its right one. The ninth word
/// asked the density higher (2026-12-07: "density appeard birds should
/// be higher"): with FIVE birds (the level's generator writes five),
/// ~11.3 s of flight each and waits drawn 4…16 s, the stream carries
/// roughly two to three birds in its sky at a time and enters one every
/// ~3 s — an obstacle FIELD, not the sparse crossing the first reading
/// measured (one every 4…6 s, mostly an empty sky between). The floor
/// came down to 2 s by the sixteenth word (2026-12-08: "density of birds
/// still seems be too low"), with `FLOCK_STREAM_SIZE` and the span both
/// moved: what those two numbers reach is measured at
/// `creatures::tests::a_strip_of_the_flock_keeps_the_picture_it_crosses_busy`,
/// and the cost of the fuller sky is paid at the bird's own `damage=20`,
/// which is why RAN.01's ride shell moved with it (`config/levels.ron`).
pub const FLOCK_RETURN_SECONDS: f32 = 2.0;

/// How much wider than `FLOCK_RETURN_SECONDS` that wait may be drawn:
/// the random the user asked for ("randomly appears"). The draw is
/// `FLOCK_RETURN_SECONDS + unit × this`, `unit` from the level run's own
/// seeded stream (`FlockDraw`), so `--seed` replays the same sky and a
/// windowed run does not. The tenth word narrowed it (2026-12-07:
/// "density still is to low, avarage should be visible 3+- birds on
/// screen at once"): with `FLOCK_STREAM_SIZE` birds per generator strip
/// and a 1 700 px picture closing on the ride at 240 px/s (~7.8 s in
/// frame each pass), waits drawn 4…12 s put SIX passes in a cycle of
/// ~15.8 s — an on-screen average of ~3, the number the word asked. That
/// band is still what a picture the level CARRIES sees, not what the word
/// asked for: at those numbers a picture running at the ride's own drive
/// was empty for 6.8% of the flight and held 2.7 of them on average; at
/// 2…6 s it is empty for 2.3% and holds 5.5 (the measurement named on
/// `FLOCK_RETURN_SECONDS`).
pub const FLOCK_RETURN_RAND_SECONDS: f32 = 4.0;

/// How many birds of its own the stream keeps running for each
/// generator's strip. The tenth word asked for it by a number, not a
/// mood (2026-12-07: "density still is to low, avarage should be
/// visible 3+- birds on screen at once") — and it cannot be met inside
/// the placement list: `ptaki.des` places TWO members on the west strip
/// and THREE on the east, so even five always-in-frame birds never show
/// three on one picture alongside a moving ride. CITED, NOT DROPPED:
/// that list — five entries, superseded by this number on
/// playability's standing order, the record named in the code and in
/// `level_build::actors`, which reads the strip's members and streams
/// this many of them. `GEN_RAN` is a generator's word — §C2 read it as
/// saying WHERE birds appear and HOW OFTEN, not how many exist — so a
/// count over it is this engine's to write, and the members' records
/// (their art, states and `damage=`) are what it duplicates; which of
/// the flock's models a strip carries is now the engine's share too
/// (`level_build::actors`, the nineteenth word's view and this word).
/// Raised from six to nine by the sixteenth word; back down to five by
/// the twentieth (2026-12-08: "now there is to many birds after fix" —
/// that nine was measured against a picture that DREW one bird in ten;
/// the fix that drew them all made nine a swarm). At five, every model
/// flies every strip exactly once, and the picture — entry clear of
/// neighbours, lines inside the level's sky — is re-measured at
/// `creatures::tests::a_strip_of_the_flock_keeps_the_picture_it_crosses_-
/// busy`: the 3± the tenth word named is the target again, both for a
/// picture that waits and one the level carries.
pub const FLOCK_STREAM_SIZE: f32 = 5.0;

/// The shortest wait between one animal's own calls, seconds (the next word
/// about the same sky, 2026-12-10: "currently sounds of birds sounds like
/// looped").
/// The record gives the ask — row 1 of the flock's `[A_RUN]` names the bird
/// call every 2.45 s cycle — and says nothing about silence, so with the
/// one-voice filter one seamless 10.7 s call ran while any bird was in
/// the picture: a loop. The gaps are the user's own numbers, chosen when
/// the options were put ("Sparingly" — about every 20–45 s per bird): each
/// animal draws its own wait between `ANIMAL_CALL_GAP_SECONDS` and that
/// plus [`ANIMAL_CALL_GAP_RAND_SECONDS`], from its own stream
/// ([`CallDraw`]). The law and the measurement are
/// `docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS OWN VOICE.
pub const ANIMAL_CALL_GAP_SECONDS: f32 = 20.0;

/// How much wider than `ANIMAL_CALL_GAP_SECONDS` that wait may be drawn:
/// 25 s of room, so one bird's calls land 20…45 s apart and the birds of a
/// flock never come back into step with one another — which is what a loop
/// is, and what the word refused.
pub const ANIMAL_CALL_GAP_RAND_SECONDS: f32 = 25.0;

/// The bird-free band a level's sky keeps clear at its top and bottom,
/// px (2026-12-08, the twentieth word: "there should be some buffer on
/// bottom and on top of level without birds 40px"). A pass may draw its
/// line anywhere the level's framed world allows a whole body: its feet
/// no higher than `world_height − this` in the level's own y, and its
/// head no lower than the top of the world plus this. A level's own
/// `sufity=` ceiling line bounds no flight: the twenty-eighth word
/// settled that reading for the rider — "nothing this game frames, no
/// bird and no rider, flies outside the band" (`lion::hold_his_ride_-
/// under_the_sky`) — and the word of 2026-12-10 that asked the top of
/// the picture back for the flock gave it the same air (the user,
/// 2026-12-10: "currently on top of level still birds not appears"). The
/// authored spread alone breaks the frame: RAN.01's members seat their
/// feet at y≈230, and 300 px of air above that line reaches y=−70, clean
/// out of the world, where a bird's head would be drawn past the top of
/// the level. `Creature::band_for_line` measures this band in at either
/// edge of the world and the member's own body at the top; it never
/// moves a line the record could fly.
pub const FLOCK_EDGE_BUFFER_PX: f32 = 40.0;

/// The air two birds of one strip keep between them as one flies in
/// behind the view (2026-12-08, the twentieth word: "also birds should-
/// nt overlap"). Every bird of a stream crosses at one speed
/// (`FLOCK_BIRD_SPEED`), so a gap held at the entry is held across the
/// whole passage — and the pass that would open inside it is simply
/// not drawn yet. The clear is measured between bodies: this is the
/// air beyond the two half-widths.
const FLOCK_ENTRY_CLEAR_PX: f32 = 24.0;

/// How far inside the picture's corners the eagle opens its hunt: the
/// corner it is drawn at, inset in both directions (the user's picture
/// of the hunt, 2026-12-07: the orzel starts at "right corner… down
/// and up"). The corner is INSIDE the view, not behind its edge — the
/// first frame of the hunt has to be SEEN — and in x it is the stream's
/// own east end.
const EAGLE_CORNER_INSET: f32 = 40.0;

/// The slope of the orzel's swoop as the tangent of its angle from
/// horizontal: 1.0 is a 45° diagonal up or down from the corner. The
/// word asked the shape by name (2026-12-07: "should attack at an
/// angle and then fly horizontally to the left"), and the orzel's own
/// sheets draw exactly that — `gptak_ra_orzel1` runs frame 0 to 9 down
/// a diagonal, `gptak_ra_orzel2` along the level.
const EAGLE_SWOOP_SLOPE: f32 = 1.0;

/// How level the eagle's pass is as it crosses the balloon's line: it
/// levels out AT the crossing, not a pixel past it, so the strike lands
/// on the diagonal and the level-off is the exit the art draws. The
/// distance it acts at is the record's own (`FLOCK_NOTICE_PX`); this
/// only says where the fly-through ends.
const EAGLE_LEVEL_AT: f32 = 8.0;

/// How far off a body a generator's bird ACTS at, px. This is the
/// record's own number: every member of RAN.01's `ptaki.des` writes
/// `attack_dist=150`, and the generator block is what says at what
/// distance its birds act (docs/roadmap/v0.3-0.9.md §CENSUS RAN.01, the
/// film reading §C2, which names `attack_dist` among the fields the cook
/// drops). The tenth word asked that word to run (2026-12-07: "that
/// bird should have separated mechanic adjusted to animation of
/// attacking"), and a word the cook drops cannot reach the engine — so
/// the number is stated here and cited there, exactly as the bird's
/// speed and its flight line are. It becomes the animal's NOTICE range
/// where its record wrote no `scope=`, which is what makes the wind-up
/// come before the touch instead of at it.
pub const FLOCK_NOTICE_PX: f32 = 150.0;

/// How tall an area the flock's flight lines are drawn across, px, and
/// WHICH SIDE of the authored line that area stands on: ABOVE it. The
/// ninth word asked the area (2026-12-07: "apperas over a larger area"):
/// the generator put ALL FIVE members at one post — (200,200) at RAN.01 —
/// so every bird of the stream first flew exactly one line, and the
/// whole sky above and below it was empty. What would separate them is
/// the group's own `offset=`/`time_rand=` words, which nothing
/// downstream of the cook carries (the film reading, roadmap §C2) — the
/// generator's word for a spread, cited and read here as this engine's
/// area: every pass draws its flight line within `this` of the line its
/// record placed it at, at draw time like the wait. The area's
/// measure is the level's own playable sky: a ride flies foot lines
/// 156 (`ran.suf`'s roof) to 416 (the bottom of `BAL_RAN`'s own
/// mount, 62×206 at (14 520,210)), a bird's box reaches 100 px of
/// that from its foot line — 300 px of air above the authored line is
/// the area that can meet a balloon at EVERY line the level lets it fly.
///
/// CITED, NOT DROPPED: the ninth word's area was read as CENTRED on the
/// authored line — `± this/2`, which at RAN.01 reaches 150 px BELOW the
/// post, into the level's ground band. Measured on that level's own
/// opening ride (2026-12-10): 13 of 79 drawn lines at y≥300 — at and
/// below the arena plate `ran.blk` lays at y=339 — and 18% of the
/// flock's on-screen frames there. The user's own word refused that
/// half (2026-12-10: "birds shouldnt spawn on the bottom of level, and
/// should spawn at the top… i suggest to spawn less amount of them on
/// the bottom to give more possiblity hide behind elements on first
/// plane"): the area ran UP from the line the record drew, and that
/// record's own line was the LOWEST line the stream may fly. The width
/// the ninth word named was untouched; what moved was which side of the
/// record's line it stands on. AND THE SAME USER'S NEXT WORD ASKED THE
/// TOP OF THE LEVEL BACK ("currently on top of level still birds not
/// appears", 2026-12-10, with the level's own picture marked up: a major
/// zone from the top edge of the view down past its middle — the world's
/// 0…213 at that window — and a minor zone below it down to the
/// bird-free band). So this number is now only the OUTER bound on how
/// far above the record's line a pass may be drawn; the level's own
/// framed air is what bounds the area, and the record's line is where
/// the SHAPE of the draw bends, not where the floor is. At RAN.01 that
/// outer bound never binds: the air this level leaves above its birds'
/// own line is 166 px, inside it. A level whose framed air is taller
/// than this reaches this far, and its own acceptance re-reads the
/// sentence.
pub const FLOCK_LINE_SPREAD: f32 = 300.0;

/// Whether a placement is a walking creature (vs a prop or static):
/// authored bounds plus a BY_X state with authored locomotion — or
/// an armed strike window, which is the still animal (see below).
/// Authored water life: the fish scripts carry F/T/G and a DANGER
/// flag but no `bounds=` — the pond owns them. The art (surfacing
/// ripple, leap, turn, dive — bottom-anchored frames) shows they
/// are spot loops, not side-swimmers: they hold their position and
/// their loop stages the leap itself.
pub fn is_swimmer(object: &PlacedObject) -> bool {
    object.kind.eq_ignore_ascii_case("RYBA") && !object.raw && object.physics.is_some() && !object.anims.is_empty()
}

// Swimmer art has no single consistent anchor: each frame packs the
// surface ring wherever its leap needs it. The cook bakes that ring
// row into `water_line`, and the game pins it to the body line at
// the placed position (see `main.rs::swimmer_sprite`) — so a
// swimmer's body IS the placed position, and the whole loop reads
// as one fish leaping out of a single fixed hole in the water.

/// What kind of blow the lion landed. His own fight states distinguish
/// them — a swing of the blade against the fruit he throws — and some
/// animals answer the two differently (`CROCODIL.MOV` names a reaction
/// for each, see `Creature::named_reactions`), so the kind is carried
/// to `hit_by_lion` with the blow.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LionBlow {
    /// A thrown body — the coconut/fruit of `thrown.rs`.
    Thrown,
    /// The blade, and the armour that ends a life on touch (`combat.rs`).
    Blade,
}

/// How the lion's body is committed this tick, as the animals see it.
/// The three cases are not one case to an animal: an animal's records
/// were written along the ground it shares with a lion who STANDS; a
/// lion in his jump arc is a body a bite can still meet, which is the
/// settled law of `throw_reach_covers` and the strike window; and a lion
/// whose HAND is on a rung — a ladder or a rope he is gripping — holds
/// himself off that ground entirely, which is what no animal has a word
/// for (`gesture_is_asked`, the user, 2026-12-04: "sep attacking when
/// lion is on ladder but shouldnt"). Carried as one value rather than a
/// `grounded` flag because the two unsupported cases must not be
/// confused by the caller.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LionStance {
    /// His foot stands on the level's ground.
    Standing,
    /// His hand is on a rung (`Lion::gripping`): no footing of his own.
    Hanging,
    /// A jump, a fall, a fling: his arc.
    Airborne,
}

/// A reaction a record names for one kind of blow, read the same way
/// the plain one is: its state index, its seconds at the object row
/// clock, and the sound its own row asks.
#[derive(Clone, Copy)]
struct NamedReaction {
    blow: LionBlow,
    anim: usize,
    duration: f32,
    ask: Option<(u32, f32)>,
}

/// The reactions a record names BY THE BLOW, keyed by the kind of
/// blow each one's name says. A record naming neither builds nothing,
/// and its plain `A_DOSTAL` answers every blow as it always did.
fn named_reactions(object: &PlacedObject, props: &Tunables) -> Vec<NamedReaction> {
    let name_reaction = |blow: LionBlow, state: &str| -> Option<NamedReaction> {
        let anim_index = object.anims.iter().position(|anim| anim.state == state)?;
        Some(NamedReaction {
            blow,
            anim: anim_index,
            duration: anim_seconds(&object.anims[anim_index], props.fallback_state_seconds),
            ask: ask_at(Some(&object.anims[anim_index])),
        })
    };
    [name_reaction(LionBlow::Thrown, "A_DOSTAL_KOKOSEM"), name_reaction(LionBlow::Blade, "A_DOSTAL_MIECZEM")]
        .into_iter()
        .flatten()
        .collect()
}

/// Whether a placement is a walking creature (vs a prop or static):
/// authored bounds plus a script that moves it — or an armed strike
/// window, which is the still animal (see below). Authored water
/// life: the fish scripts carry F/T/G and a DANGER flag but no
/// `bounds=` — the pond owns them. The art (surfacing ripple, leap,
/// turn, dive — bottom-anchored frames) shows they are spot loops,
/// not side-swimmers: they hold their position and their loop stages
/// the leap itself.
///
/// The air is the same answer for the sky: `air` is the span the
/// level's `sufity=` ceilings cover, or `None` when the level wrote no
/// ceiling (see `level_build::the_air_the_level_authors`). A flying
/// body with no authored box belongs to that air exactly as the pond
/// owns a swimmer — the medium is its bounds, and the engine invents
/// no patrol a record never wrote (the RAN.01 census answer 4,
/// 2026-12-06: RAN.01's vulture sits at (14800,230) under a
/// `ran.suf` of 20..28820 and its script says it flies).
///
/// THE WATER THAT IS THE LEVEL OWNS ITS ANIMALS (the v0.4 order's
/// C5, 2026-12-12). `water` is the sea between the barriers a level
/// authored for it (its `walls` record, the `blokady=` word), and it
/// exists ONLY when the level's own lion rows speak swimming — the
/// whole-or-not medium reading `lion::load_swim_medium` answers, the
/// same reading the C1 law keeps. Such a level has no dry ground an
/// animal could stand a box on: its unboxed animals belong to that
/// water exactly as the pond owns a swimmer and the ceiling's span
/// owns a flyer. No swim-word is asked of the body, and that is
/// stated, not hidden: measured over the bundle, ENA.03's 46
/// `PILARYB` (sawfish) and 44 `RBLOK` rows write no swim state —
/// only `A_RUN` with a commanded gait and an armed `A_ATAK` — while
/// the level's own lion rows (`A_TO_SWIM`, `A_SWIM`, `A_UP`,
/// `A_DOWN`) are what speak the medium. The half asked of the body
/// is the half this law has always asked — locomotion or an armed
/// strike window — and the medium half is the level's word, never a
/// kind letter. Measured at the C1 sitting and re-run at this one:
/// of every staged bundle only ENA.03's animations answer
/// `load_swim_medium`, so ZARIA's and RAN's loads cannot move here.
pub fn is_actor(object: &PlacedObject, air: Option<[i32; 2]>, water: Option<[i32; 2]>) -> bool {
    if object.raw || object.anims.is_empty() {
        return false;
    }
    let moves = object.physics.is_some_and(|physics| physics.accel[0] > 0.0 || physics.cap[0] > 0.0);
    // The still sentry, and the law this crosses is cited (the ZARIA.02
    // census, docs/roadmap/v0.3-0.9.md §CENSUS, ZARIA.02): `SNAKE.MOV`
    // writes `[A_RUN] BY_TIME F=0,0 T=0,0` — a coil, not a walk — and
    // the same record notices at `scope=100`, arms `ATC_ON` at row 4
    // and `ATC_OFF` at row 8 of its `[A_ATAK]`, answers `A_DOSTAL`, and
    // dies under `A_DEAD`. Asked for locomotion, this engine made those
    // two props, and a prop that cannot bite what steps into the window
    // its own record armed contradicts that record — on film the animal
    // is exactly that: coiled, still, striking what comes to it. What
    // makes an animal here is the authored play, not the legs: an armed
    // strike window says it, as clearly as locomotion does.
    let strikes = object.anims.iter().any(|anim| anim.state == "A_ATAK" && strike_rows(anim).is_some());
    // Ground/air actors need authored bounds; swimmers own a default,
    // a body whose own script speaks flight owns the air its level
    // spans, and on a level whose rows speak the water that IS the
    // level (the `water` span below, `None` anywhere else) an
    // unboxed animal belongs to that water — in every case the
    // medium answers, never an invented patrol.
    (moves || strikes)
        && (object.bounds.is_some()
            || is_swimmer(object)
            || (air.is_some() && its_script_speaks_flight(object))
            || water.is_some())
}

/// True when the body's own script speaks flight: it carries a state
/// named in the script's flight word (`A_FLY_*`) — the same shared
/// state-name grammar this engine already reads for running (`A_RUN`),
/// striking (`A_ATAK`) and dying (`A_DEAD`). A role word, not a kind
/// letter: which kind token placed it is never asked
/// (docs/engine-conventions.md §A name names its role, not its letter).
fn its_script_speaks_flight(object: &PlacedObject) -> bool {
    object.anims.iter().any(|anim| anim.state.starts_with("A_FLY"))
}

/// THE DEATHLESS CAST — the one animal family of the medium whose
/// life no blow ends: ENA.03's `PILARYB`, the sawfish of the ride's
/// chase (the owner, 2026-12-12: "Sawfish unkillable"). Named by
/// family because the record names no life to spend and no gated
/// death to hold — the silence is cited at the `from_placed` life
/// read, where the engine's answer stands. This is the same grammar
/// that names `KONIK` a mount (C4) and `grabobj_lejce` the reins
/// (C3): a family the records cannot speak of, stated by name with
/// the record's silence cited beside it.
pub(crate) fn is_deathless(object: &PlacedObject) -> bool {
    object.kind.eq_ignore_ascii_case("PILARYB")
}

/// THE SCHOOL THAT GIVES UP RATHER THAN BLEEDS — ENA.03's `PERLOPL`,
/// thirteen clams over the level's opening (the owner, 2026-12-14, at the
/// four phases this family had just been walked through: "in context of
/// that enemy, it shouldnt blink on give up animation, and lion not
/// getting demage on touch (phicical contact between lion and enemy model),
/// touching should be only way to get demage from that enemy"). Five laws
/// follow, each with the record it answers or overrides named on it.
///
/// THE GIVE-UP IS NOT A WOUND, SO NOTHING FLICKERS OVER IT. The reel this
/// family plays is its own `[A_DOSTAL]` — 47 rows whose last ten cycles
/// hold frames 7…10, a flag held out — and the struck look this engine
/// puts over a reaction is the same blink it puts over the lion's own hurt
/// (`present` asks `Creature::blinking`). Over a flag that reads as
/// invulnerability, not as giving up, and the owner refused it by name.
///
/// WHILE THE GIVE-UP RUNS IT HURTS NOBODY. That half needed no new law:
/// `may_bite_now` asks an animal for its `Alive` phase, so a flagged clam
/// puts out no blow, and no state of this family writes a `SOLID`-family
/// word, so its body holds nobody either (`combat::push_lion_off_bodies`).
/// Pinned now, because the owner asked for it in words.
///
/// WHAT IT COSTS, IT COSTS AT THE MEETING OF THE TWO MODELS. Its price is
/// asked through `bites_on_contact`, at its own `body_box`, and the touch is
/// what arms the blow again (`open_touch_window`, the fish law) with the
/// lion's own grace keeping one press to one hit. THE ROWS THIS OVERRIDES,
/// CITED: `[A_ATAK]` writes `ATC_ON…ATC_OFF` at rows 1…16 of eighteen,
/// opened on its `contact` row 11, which this engine read as a bite reaching
/// past its picture at 2.40…3.40 s of its 3.80 s tell. The gesture itself is
/// kept — the art, the standing, the rows — because that tell is what the
/// owner asked to be able to read; what its rows no longer arm is the REACH,
/// and `striking()` says so. Named by family because no record word says it:
/// this is the same grammar that names `PILARYB` deathless and `RBLOK` a
/// priced lane. The census over the staged bundles is this: `PERLOPL` is
/// placed in ENA.03 alone, so no other accepted level's animals are reached
/// by any of it.
///
/// AND WHAT IT COSTS IS THIS ENGINE'S NUMBER, NOT THE RECORD'S. Measured at
/// the shipped bundle the same day the ask was given: the ask the order
/// names is a 26×16 px model (the rest cell's 43×20 ink less the standing
/// 16 px of side and 4 px of line), and the thirteen placements lay those
/// models as a ladder across the level's only opening — rungs at y=34, 64,
/// 94 … 410, 30 px apart with 16-px bodies and 13-px gaps, never moving in
/// line, each walking 100…200 px across its own strip. The level's one way
/// out of its opening is UP that ladder: the `ANIBACK` plant's faces stand
/// from its top ink at y=206 down to the world's own floor with no gap in
/// the run of bands (their edges are the plant's own drawing since
/// 2026-12-14 — `wall_art::measure`; the box reading this replaced,
/// x=209…375 to the floor at 574, is cited at `is_a_solid_plant`), and the
/// tool the
/// level hides sits in the cavity inside them. So the accepted dive to the
/// reins (`u3.3,w2.2,d3.3`) meets landed touches on its way down — four at
/// the stem's neck, six where the wall was the box — and the authored 60
/// each is
/// 360 against the 100 he
/// starts a life with — he is out of energy at the second touch and never
/// reaches the tool at any price, because the throw-back a hit gives him
/// moves the line off its marks. Asked what the school should cost on that
/// reading, the owner chose the lower price (2026-12-14): the record's
/// `damage=60` is cited here, not quietly dropped, and the family is priced
/// at `GIVE_UP_SCHOOL_PRICE`. That is a cost, not a wall — the same climb
/// spends a fifth of what he carries today, a third of it at the wall the
/// box made, a lion who presses on the school or
/// stands in it pays again at the grace, and the bolts still open the lane,
/// since a flagged clam asks nothing for its whole 5.00 s reel.
///
/// AND THE TOUCH DOES NOT THROW HIM. Measured with the price lowered: the
/// level's accepted dive met six touches in its first 1.5 s — at the
/// opening line the box faces made, the six this level's records now print
/// are four, at the stem — and each one
/// set his speed to the reaction's impulse (`hit_impulse_across`, the same
/// for every body in the game — the amount priced is nothing to it), so he
/// was hurried from x=177 to x=76 and then as far east as x=600, never
/// reaching the tool the route exists to carry. The same order the ride
/// keeps — its drive holds its line through every blow of RAN.01's flock,
/// `Lion::hit_in_the_air` — is what the family is given: the health, the
/// window and the blink are paid, the reaction's rows are shown, and
/// nothing moves him (`Lion::price_without_throw`, asked at
/// `combat::answer_blow`). Cited against the record: no state of this
/// family writes an `I` impulse of its own, so the throw this engine drops
/// was never the clam's word — it is this engine's general hit reaction,
/// and what is being refused is its application to a body that gives up.
pub(crate) fn is_a_giving_up_school(object: &PlacedObject) -> bool {
    object.kind.eq_ignore_ascii_case("PERLOPL")
}

/// WHAT A GIVE-UP SCHOOL COSTS THE LION — see `is_a_giving_up_school` for
/// the order and the measurement, and note the record it overrides: ENA.03
/// writes `damage=60` on all thirteen `PERLOPL`. Five is this engine's number
/// because the level's own geometry decides what a price means there: its only
/// opening is crossed through a 13-rung ladder of these models, and the
/// accepted line up it lands six touches — 360 at the authored number, 60 at
/// ten, against the 100 a life starts with and on top of the fields the level
/// itself prices at 30 each. Measured over all four of the level's accepted
/// routes the same day the number was asked (2026-12-14): at ten the long
/// routes run out of energy mid-level and never reach their marks; at five
/// every one of them walks its line and pays 30 for the crossing. Like
/// `UNPRICED_HAZARD_PRICE`, it is stated at the family and paid at
/// the LEVEL's price scale (`Tunables::price_of`), so a level that asks
/// another scale pays its own; ENA.03 asks 1.0.
pub(crate) const GIVE_UP_SCHOOL_PRICE: i32 = 5;

/// What being MET does to this animal, read off its own states. Most
/// animals key a reel to the enemy-hit words (`A_DOSTAL`, asked by
/// `AC_ENEMY`/`AC_ENEMY_ATC`) and this engine plays that reel. RAN's
/// members write no reel at all and key the SAME word to their death:
/// `[A_ATAK] … AC_ENEMY → A_DEAD`, the burst of feathers the
/// `gptak_ra_uj03`/`uj014`/`nowy03`/`drugi04` sheets draw in four or five
/// rows. So a balloon that meets a bird ends it because the bird's record
/// says a bird that is met dies (the user, 2026-12-07: "birds shouldnt
/// block ballon, they have animation of death after hit"); and the wall of
/// `chmury.des` is NOT ended, because all 184 cloud records write
/// `transitions: []` — the level states nothing happens to a cloud, and it
/// is the level that says so.
fn the_death_a_meeting_ends(object: &PlacedObject) -> bool {
    object
        .anims
        .iter()
        .any(|anim| anim.transitions.iter().any(|(to, word)| word.starts_with("AC_ENEMY") && to == "A_DEAD"))
}

/// THE NOTICE RANGE A FLOCK'S BIRD TAKES WHEN ITS RECORD NAMES NONE. The
/// range the record states is the range it acts at; a generator's bird —
/// one of `ptaki.des`'s `GPTAK` members, which fly one way and are
/// generated, not placed — writes no `scope=` at all but does write
/// `attack_dist=150`, the generator's word for how far off a bird acts.
/// That distance IS its notice range then, and it is the same number the
/// notice law and the opened `attack_box` already ask of a `scope=`: the
/// ask at 150 px, the blow measured in the rows' own window, a wind-up the
/// player can fly out of. §C2 quotes the block and names `attack_dist`
/// among the fields the cook drops, so the reading is here, cited, and not
/// invented; nothing else in the carried data writes the word, and nothing
/// that writes it also writes a `scope=`.
fn the_notice_a_flock_without_a_range_names(
    authored: (f32, f32),
    flock_bird: bool,
    the_flocks_own_number: f32,
) -> (f32, f32) {
    if authored.0 == 0.0 && flock_bird { (the_flocks_own_number, the_flocks_own_number) } else { authored }
}

/// THE BLOCKS THE LEVEL LANES ITS PASSAGES WITH — ENA.03's `RBLOK`,
/// placed in four diagonal chains across its corridor (x=1 600…1 980,
/// 2 600…2 980, 3 600…3 980, 4 500…4 880), five steps and a foot stone
/// each, the shape the plan's second reading called "narrow passages,
/// moving hazards, and tight gaps frequently catch the hitbox". What the
/// name answers is ONE thing the record leaves unwritten: what one costs
/// him (`UNPRICED_HAZARD_PRICE`). It answers no face, no hold and no box — the
/// box its blow is asked in is its picture like every other body's
/// (`Creature::blow_box`), and what its gesture reaches past that picture
/// is what wakes and aims it (`attack_box`, unchanged for it).
/// CITED, BOTH OF THE OWNER'S WORDS, the later one governing: on
/// 2026-12-12 he said of these walls "Solid AND they hurt" and the
/// family was named a body that holds — the hard half of
/// `mechanics::body_push`, cited at the record that made it a swimmer
/// (`[A_RUN] physics cap=(25,0) accel=(0,0)`, an `A_ATAK` with
/// `AC_ENEMY` lines, no `SOLID` word in any state). The next day at the
/// same window he took the holding back — "for now nothing is solid
/// except that elements that i mentioned, i will tell what should be
/// solid step by step" — and the named list is the law at
/// docs/gameplay-mechanics.md §Walls and SOLID: in that level the wall
/// and its foot stand faces, and no animal's body does. What "and they
/// hurt" still owns is this price, and it is the whole of it.
/// THE PICTURES AGREE WITH THE PHYSICS WORDS, NOT WITH THE OLD NAME:
/// `rblok_0001` draws a red fish, and its `[A_ATAK]` sheet inflates it
/// into a spiked ball, 76×76 of picture out of the 54×31 it rests in —
/// what makes one hurt is what it does when he comes into it.
/// The census is re-read over every staged bundle and stands: 44
/// placements, all in ENA.03, no `damage=` on any of them — so no other
/// accepted level's animals change at all.
pub(crate) fn is_a_lane_block(object: &PlacedObject) -> bool {
    object.kind.eq_ignore_ascii_case("RBLOK")
}

/// WHAT A LEVEL-PLACED HAZARD COSTS WHEN ITS RECORD PRICES NOTHING — the
/// second half of the same owner's word ("Solid AND they hurt", 2026-12-12),
/// which the records do not carry. Measured over the bundle the next day:
/// ENA.03 authors a `damage=` of 30 for every hazard it put in the water —
/// `KOLC`, `REKIN`, `RYBKA`, `KRAB`, `RPILA`, `PIRANIA`, `RMLOT`, `ROZGW` —
/// and none for any of its 44 blocks, so a puffer that closed on him cost
/// nothing while an urchin a screen away cost 30. Asked directly, the owner
/// chose the level's own number: **30** (2026-12-13). It is stated at the
/// family, not in `config/levels.ron`, for two reasons that are this
/// repository's law: a per-level section may never reach what the level's own
/// `manifest.ron` states, and this number is not a level's — it is what the
/// family is, the shape of the default life `from_placed` states for an animal
/// that names none. It is paid at the LEVEL's price scale (`Tunables::price_-
/// of`), so a level that asks another scale pays its own; ENA.03 asks 1.0.
/// The chain-hung anchors answer here too (2026-12-13, `level_build::Anchor`):
/// the level priced none of the hazards it placed — one rule, one number.
pub(crate) const UNPRICED_HAZARD_PRICE: i32 = 30;

/// Which of an object's baked states is its locomotion state.
pub(crate) fn run_anim_index(object: &PlacedObject) -> usize {
    object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0)
}

/// The rest frame an actor draws with: the first real timeline entry of
/// its standing state — authored `0,duration` pacing rows hold no art,
/// so they are skipped (or `frame` when the state is a static hold).
pub fn rest_frame(object: &PlacedObject) -> usize {
    let anim = &object.anims[run_anim_index(object)];
    anim.timeline
        .iter()
        .find(|(frame_number, _, _)| *frame_number != NO_ART_FRAME)
        .map_or(anim.frame as usize, |(frame_number, _, _)| *frame_number)
}

/// THE TWO RECTANGLES ONE PLACEMENT'S ART SIZES, from one reading of one
/// picture: the PHYSICS body (`half_width`, `top_off`) and the PICTURE
/// the same art paints (`art_half`, `art_top` — the ink cell itself,
/// which is the box its blow is asked in, `Creature::blow_box`,
/// docs/gameplay-mechanics.md §Walls and SOLID). They are sized in one
/// place because they are the same rectangle read two ways: the physics
/// body is the picture less 16 px of side and 4 px of line — the inset
/// that keeps a picture's fringe from stopping a body or spending a
/// push — and its bottom line is the picture's own. CITED, NOT DROPPED:
/// the floor of 8 px on the half-width and of 8 px on the height is
/// what bodies smaller than a cell still answer (`KROPLA`'s 6×3 raindrop
/// is one), so for those the physics body is deliberately BIGGER than
/// the art, and the ask is the art.
fn the_boxes_the_art_sizes(rest_frame: (i32, i32)) -> (f32, f32, f32, f32) {
    (
        ((rest_frame.0 - 16) / 2).max(8) as f32,
        (rest_frame.1 - 4).max(8) as f32,
        rest_frame.0 as f32 / 2.0,
        rest_frame.1 as f32,
    )
}

/// The actor spawn: the physics foot line at the rest frame's bottom line, so
/// the resting draw (`foot_line - frame.height`) lands exactly at the
/// authored `pos.top` — props and actors share one placement semantics.
pub fn spawn_pos(object: &PlacedObject, rest_height: i32) -> (f32, f32) {
    (object.pos.left as f32, object.pos.top as f32 + rest_height as f32)
}

/// The level's own ground catches an animal its placement buried: when
/// the record sets the foot line UNDER the surface of its own column
/// and nothing at all stands under the feet, the body is stood on that
/// surface. The ZARIA.02 census (docs/roadmap/v0.3-0.9.md §CENSUS,
/// ZARIA.02, 2026-12-03) is the record this answers: its `ZWIERZ2.DES`
/// gives the lizard, both snakes and the rhino one and the same `y`
/// (650; the crocodile 640) whatever their art's height — read as the
/// placement law above says (the sprite's top line), those feet come
/// 13..33 px UNDER that level's floor (690), and a body under every
/// surface in its column has nothing to land on: it only ever falls,
/// and the pit law hauls it back to a post under the map, forever —
/// the rhino walking below the world. That level's ground, and the
/// original's own playthrough with every animal on its floor, say the
/// records name the surface and not the depth; on this order the
/// record is cited, not quietly dropped. One rule for every case that
/// meets it — the same animals of other levels' records are caught the
/// same way. A body the ground already holds, or a body the ground is
/// under, is untouched: every ZARIA.01 animal stands exactly where its
/// record placed it, as ever. Water life is never touched: the pond is
/// its ground.
pub fn catch_in_the_ground(creature: &mut Creature, terrain: &Terrain) {
    if creature.swimmer {
        return;
    }
    // Anything at all at or under the feet: the body already stands.
    if terrain
        .surface_below(creature.centre, creature.foot_line - 1.0, creature.foot_line + crate::lion::STEP_TOL)
        .is_some()
    {
        return;
    }
    // Only the ground the body itself fits under — no surface higher
    // above the feet than the top of its own art.
    if let Some((surface, surface_line)) = terrain.surface_above(creature.centre, creature.foot_line, creature.top_off)
    {
        log::debug!(
            "the body at ({:.0},{:.0}) stands under the ground it was placed under: the surface at {:.0} catches it",
            creature.centre,
            creature.foot_line,
            surface_line
        );
        creature.foot_line = surface_line;
        creature.speed_down = 0.0;
        creature.grounding = Some(surface);
    }
}

/// What a creature is doing with its body: walking, taking a hit
/// (`A_DOSTAL`, the authored `*_hit` sheets), or dying (`A_DEAD`, the
/// authored `*_death` sheets). The original's own animal scripts carry
/// all three — the same three-state law as the lion's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Alive,
    Hit,
    Dying,
}

pub struct Creature {
    /// Index into `manifest.objects`; the draw path reads art from there.
    pub src_index: usize,
    /// Foot position (physics body), world px, y down.
    pub centre: f32,
    pub foot_line: f32,
    pub speed_across: f32,
    pub speed_down: f32,
    pub facing: Facing,

    spawn: (f32, f32),
    bounds: (f32, f32),
    /// The strip THIS record authored — the placement's own `bounds=`, or
    /// the `x_start`/`x_end` of the `GEN_…` block that generated it, which
    /// the cook carries as its `bounds=`. `None` when nothing authored a
    /// strip for it. `keep_the_flock_in_the_view` re-times a one-way bird's
    /// loop against the view but may never carry it past what its own
    /// record drew a sky for: the user's law of 2026-12-07 on RAN.01's
    /// stages, "after crown before stage with colorfoul lava birds should
    /// stop appears" — and the level had already written that, twice: its
    /// two west birds' strips END at x=12 250, a little before its first
    /// crown at 12 760, and its three east birds' strips BEGIN at 16 200,
    /// past the lava. Only the view-following flow ignored it, so a west
    /// bird came back into the sky east of the crown. Cited, not dropped:
    /// the flow was mine, the strip is the record's, and the record wins.
    authored_bounds: Option<(f32, f32)>,
    /// Whether this animal is the level's OWN bird sitting its stone —
    /// see `sit_his_stone`. The tenth word's correction made it (2026-
    /// 12-07: "fight with sep should be in the middle of vulcans with
    /// lava"), replacing the sixth-word reading of the same sitting that
    /// flew the bird to the arena at the level's end.
    perched_on_stone: bool,
    /// Whether this generator's bird is the EAGLE of its flock — the
    /// member the level's own record separated by its art: `ptaki.des`
    /// gives it `orzel.mov` ("orzel" is the level's word for eagle),
    /// and its sheets arrive named `gptak_ra_orzel1`/`_orzel2`. Asked
    /// at the read from the record's own name, never from a kind list.
    eagle_hunt: bool,
    /// Whether the eagle is still on its swoop (set at the entry the
    /// flow draws, cleared as its pass levels out at the balloon's
    /// line). The shape it walks is the one the words asked
    /// (2026-12-07: "should attack at an angle and then fly
    /// horizontally to the left"; 2026-12-08, twenty-fifth word:
    /// "eagle always starts from the bottom of screen" — the corner is
    /// the picture's BOTTOM one, always, superseding that sitting's
    /// "both down and up", which stays cited in
    /// docs/engine-conventions.md): in at the bottom corner, UP a
    /// diagonal, level at the balloon's line, west off the picture
    /// from there.
    eagle_swooping: bool,
    /// Whether the eagle's CURRENT pass has LEVELLED OUT at the
    /// balloon's line. The picture law of the user's twenty-fifth word
    /// (2026-12-08, with its sheets pasted: "The animation should have
    /// two phases: first, a flight at an angle [gptak_ra_orzel2], then
    /// a straight flight [gptak_ra_orzel1], eagle always starts from
    /// the bottom of screen"): the orzel's animation IS two phases, and
    /// its records' own sheets say which art wears which — `A_RUN` is
    /// baked onto `gptak_ra_orzel2`, the ANGLED-flight sheet, so the
    /// diagonal phase flies in `A_RUN`; `A_RUN1` is baked onto
    /// `gptak_ra_orzel1` frames 0..3, the straight-flight art, so the
    /// levelled remainder flies in `A_RUN1`. Set at the walk's
    /// level-off, cleared by every pass draw.
    eagle_levelled: bool,
    /// The line THIS pass aims at: the balloon's line as it stood the
    /// frame the bird appeared at its corner, held for the whole pass.
    /// `None` while no pass is aimed — cleared by every pass draw and at
    /// the appearance, taken by the walk on the first step after it (the
    /// only party that knows where the balloon stands). The target is
    /// TAKEN, not followed: the bird aims at the balloon it was shown,
    /// not at the one running across its sky (the user, 2026-12-08:
    /// "eagle/orzel should targeting lion when appears on screen and not
    /// following him whole time"). CITED, NOT DROPPED: the tenth word's
    /// "should attack at an angle and then fly horizontally to the left"
    /// is the shape and stands; what moves is WHEN the line is read.
    eagle_target_line: Option<f32>,
    /// The flock stream's wait, seconds: how long this generator's bird
    /// sits out of sight behind the view's right edge before it flies in
    /// again. `0.0` means the bird is flying — its own pass, in the
    /// picture or on its way through it. Drawn once each time a bird
    /// leaves the view's sky, by `keep_the_flock_in_the_view`, from the
    /// run's seeded `FlockDraw` (the user, 2026-12-07: "randomly appears
    /// from right edge of screen and fly to left edge"). Only a
    /// generator's bird ever holds a non-zero number here.
    flock_wait: f32,
    /// The line this bird's CURRENT pass flies: drawn, like the wait,
    /// each time it is put into the stream — in the level's framed air,
    /// no further above the height its record placed it at than
    /// `FLOCK_LINE_SPREAD`, the air above that line asked twice for the
    /// higher of the two lines so it takes the majority of the passes and
    /// the air below them only a few (the user, 2026-12-07, ninth word:
    /// birds should appear "over a larger area" — all five members share
    /// ONE authored post, and the group's own `offset=`/`time_rand=`
    /// words, which would separate them, are read by nothing downstream of
    /// the cook, roadmap §C2; the same user on 2026-12-10: "should spawn
    /// at the top… less amount of them on the bottom", and the next word
    /// of the same day with the level's picture marked up: "currently on
    /// top of level still birds not appears"). Set at the
    /// draw, held by the walk through the pass, never a jump mid-flight.
    flock_line: f32,
    /// Whether this bird still sits at the post its record placed it at,
    /// unstreamed. The level generated all five of its flock birds at
    /// one and the same post — (200,200) at RAN.01 — and no bird of the
    /// stream is ever SHOWN there: the flow draws its first wait and
    /// parks it behind the view's right edge like every later pass (the
    /// user, 2026-12-07: birds "randomly appears from right edge of
    /// screen", not sits at its authored post). `false` for every animal
    /// that is not a generator's bird.
    unstreamed: bool,
    /// The framed world this animal lives in — `(top, bottom)` from the
    /// manifest's `world_size.h`. Set at the read for the flock's birds
    /// (`level_build::actors`); `(0.0, f32::MAX)` is no frame.
    /// `draw_the_next_pass` keeps a drawn line inside it, less the
    /// level's bird-free edge band (`FLOCK_EDGE_BUFFER_PX`, the user,
    /// 2026-12-08: "there should be some buffer on bottom and on top of
    /// level without birds 40px").
    flock_band: (f32, f32),
    scope: (f32, f32),
    /// Spot-loop water life: no patrol, no facing flips (see
    /// `is_swimmer`).
    swimmer: bool,
    accel: f32,
    cap: f32,
    gravity: f32,
    /// The `G` word of this animal's own `A_DEAD`: the gravity its body
    /// obeys WHILE IT IS DYING, which the cook keeps per state
    /// (`ObjectAnim::physics`). `SEP.MOV` writes `G=0,70` there, against
    /// the 100 of its walk. An animal whose death writes no `G` of its own
    /// is under its usual one. This is a falling body, not a slow one: the
    /// parachute is in the ART (`sep_death`), and that plays as it drops.
    dead_gravity: f32,
    /// Whether this animal's own `A_DEAD` says its dying body is not
    /// standing: it carries an `F` word of its own. `SEP.MOV` is the only
    /// animal record on this level that does (eight rows of `F 0,-70`),
    /// and it is the bird whose death art is the animal hanging under a
    /// parachute. See `left_ground`.
    death_leaves_the_ground: bool,
    /// The surface this body was standing on when its life ran out, which
    /// therefore does not catch it again on the way down.
    left_ground: Option<usize>,
    /// Last non-zero patrol intent (survives the pause at the bounds).
    dir: f32,

    /// The body the lion is blocked by: the authored sprite frame's
    /// box around the foot position. ENGINE READING: the original asks
    /// shape boxes it never wrote out numerically; what this engine
    /// uses is the drawn frame itself, inset 8 px so neighbouring art
    /// (a spider's legs) does not count as shoulders.
    half_width: f32,
    top_off: f32,
    /// The body's PICTURE, half as wide and as tall as the ink cell the
    /// art paints: the rectangle `present::actor_sprite` stands on this
    /// body's point, which is what a blow is asked in (`blow_box`). Not
    /// the two above — those are the physics body, inset from the picture
    /// by `from_placed`'s 16 px of side and 4 px of line so that a
    /// picture's fringe neither stops a body nor spends a blow.
    art_half: f32,
    art_top: f32,

    /// STAGE ONE OF THE SKY (the user, 2026-12-07, at RAN.01): a
    /// `GPTAK*` member — the word `ptaki.des`'s `GEN_RAN` generator
    /// header writes for its birds — keeps ONE authored direction across
    /// its strip: WEST, toward the balloon the level drives east; the
    /// meeting is what the player steers around. The strip's west end
    /// RE-ARMS the bird at its east end — a generator's flow, not the
    /// patrol flip. What the group also writes (`time_no_move`,
    /// `time_relax`, `time_rand`, `offset`, `direction`) exists nowhere
    /// downstream of the cook (the film reading §C2 measured exactly
    /// that), so the re-entry stands on the strip's own ends until those
    /// fields are read. The records' `direction=1` sign — which nothing
    /// decodes — is overruled by the user's word, cited here and never
    /// dropped, and so are the strip's ends: they follow the player's
    /// view (`keep_the_flock_in_the_view`, same date), not the authored
    /// `x_start`/`x_end` box. What stays the record's is every
    /// magnitude: the drive is the member's own `G` magnitude under its
    /// own `T` cap, and the height and damage are its placement and
    /// states, untouched.
    oneway_west: bool,

    /// Whether this animal's OWN states answer being hit with death
    /// rather than a reel — see `from_placed` (RAN's `AC_ENEMY →
    /// A_DEAD` birds). What the balloon's meet may do is this answer.
    dies_when_met: bool,

    /// Whether this animal gives up instead of taking a wound — see
    /// `is_a_giving_up_school` for the three laws the word carries: no
    /// blink over its reel, no blow out of a reel, and its price asked
    /// at the meeting of the two models, never at a reach its rows name.
    gives_up: bool,

    /// Whether the gesture now running was opened at a lion this animal
    /// had to REACH — the half of `docs/gameplay-mechanics.md` §Animals
    /// that says a body already standing in an animal's picture is met by
    /// its body, not by its blow. Set on the tick the gesture opens,
    /// which is the only tick that can tell the two apart, and read only
    /// where a body holds his body in the first place (`Lion::in_his_-
    /// water`, the same census as `load_swim_medium`). True for a body
    /// that never opened a gesture, so nothing changes for an animal that
    /// was not asked this question.
    bite_is_a_reach: bool,

    /// Life: the authored `energy=` (worm 20, spider 50, rhino 60 —
    /// the reference's PR-551 read that these placement properties ARE
    /// applied by the class property reader), spent by what the lion's
    /// hits carry. `authored_hp` keeps that number beside it, so a body
    /// the level's flow sends in again (`come_back_into_the_flock`)
    /// starts with the life its record wrote, not with what it died on.
    hp: f32,
    authored_hp: f32,
    /// What its own attack carries: the authored `damage=` (worm 10/15,
    /// spider 15, rhino 10 on ZARIA.01). Applied verbatim, exactly as
    /// the reference's PR-550 read does for the lion's own 22×16/10.
    damage: f32,
    /// PAINTED SCENERY — this placement is one the level rides on a
    /// parallax plane of its own (`rides_a_plane`), so it is drawn where
    /// that plane carries it and it is part of the picture, not of the
    /// melee: it takes nothing from anybody it is walked or flown into
    /// (`attack_damage`). RAN.01's 184 cloud pictures of `chmury.des` are
    /// the whole of what this marks in the shipped records; the user named
    /// the law at them on 2026-12-07 ("clouds never hurts", and of the
    /// level's first stage "only birds hurting"). Their authored
    /// `damage=100` is cited here, not quietly dropped: it is a number the
    /// engine now asks of nothing, because the level put those pictures
    /// behind the sky it plays in, at the plane's slower pace.
    painted_scenery: bool,
    /// `Alive` walks; `Hit` plays the authored `A_DOSTAL` (the `*_hit`
    /// sheets exist for every creature); `Dying` plays the authored
    /// `A_DEAD` once and asks to be removed when it ends.
    phase: Phase,
    phase_seconds: f32,
    /// The per-swing budget against blows reaching THIS body: which
    /// attack (`Lion::fight_id`, a thrown body's id, the armor's
    /// fixed touch) last spent its blow on it. One gesture lands at
    /// most one hit — the shared `combat::BlowBudget`.
    hit_budget: BlowBudget,
    /// Counts the attacks this body has started: the identity its own
    /// gesture carries, which is what `lion_blow` budgets below.
    gesture: u32,
    /// The per-gesture budget for the blow this body puts out: armed
    /// when a NEW attack starts (the count moves past it) or, for a
    /// body whose bite IS its body — `bites_on_contact` — when a new
    /// contact ends, spent by the first aim that lands. One started
    /// attack puts ONE blow on the lion, exactly as `hit_budget`
    /// makes one swing of the lion's land one hit here — one law,
    /// both directions of a hit, the same `combat::BlowBudget`. His
    /// own grace was the only thing standing between two aims of the
    /// SAME strike window, and this level's spiders and bird have
    /// windows longer than his reaction: "spiders and sep can do
    /// double hit" (the user, 2026-11-30).
    lion_blow: BlowBudget,
    /// The animal's own grace after a blow lands: the engine's grace, the
    /// same floor the lion's body keeps over his own reaction
    /// (`Lion::hit_from`, `lion::HIT_GRACE_TICKS`). While it runs no
    /// second blow reaches the body, and it is drawn as a blink — one
    /// window, the visible part IS the invisible one (2026-11-30, the
    /// user). It is NOT the reaction's rows: what a record's rows govern
    /// is the art, and `hit_by_lion` keeps the two apart (2026-12-05).
    hit_cd: f32,
    /// The reaction a record named for a blow that landed while this animal
    /// was in the middle of its OWN gesture — the animal pays for the blow
    /// at once and finishes the gesture it began; this is what it plays
    /// when those rows are done. See `hit_by_lion`, where it is asked, and
    /// `run_attack_gesture`, where it is spent.
    pending_hit: Option<LionBlow>,

    grounding: Option<usize>,
    run_anim: usize,
    /// The object's `A_RUN1` state, when its record writes one — the
    /// SECOND locomotion state. For the orzel it is the straight-flight
    /// art of the hunt's levelled phase (`gptak_ra_orzel1` frames 0..3,
    /// the twenty-fifth word); for other actors it is the record's own
    /// alternate-walk state, drawn by nothing until a law asks it.
    run1_anim: Option<usize>,
    atk_anim: Option<usize>,
    /// The reaction to the blow that landed: the record's plain
    /// `A_DOSTAL`, or the variant that record named for this kind of
    /// blow (see `named_reactions`). Re-chosen by `hit_by_lion` as
    /// each blow lands; what plays between blows is never read.
    hit_anim: Option<usize>,
    /// Reactions this record names BY THE BLOW. `CROCODIL.MOV` writes
    /// `[A_DOSTAL_KOKOSEM]` (by the coconut) and `[A_DOSTAL_MIECZEM]`
    /// (by the sword) and raises them with `A_DOSTAL_KOKOSEM(1)=
    /// K_GEN3`, `A_DOSTAL_MIECZEM(1)=K_GEN4` — two entries of the
    /// original's signal table whose raisers are not readable here;
    /// the NAMES are the readable word, and they name exactly the two
    /// blows this engine already tells apart at its hit sites: a
    /// thrown body (`thrown.rs`) and the blade (`combat.rs`). Found by
    /// the ZARIA.02 census (docs/roadmap, §CENSUS, ZARIA.02,
    /// 2026-12-03); the plain `A_DOSTAL` of every other record answers
    /// both, as it always did.
    named_reactions: Vec<NamedReaction>,
    /// The plain `A_DOSTAL` this record writes — kept beside the
    /// variants because one variant playing does not spend the other:
    /// each new blow re-reads its own answer.
    hit_base: Option<usize>,
    hit_base_len: f32,
    hit_base_ask: Option<(u32, f32)>,
    dead_anim: Option<usize>,
    /// The authored `A_DEAD` waits on `K_NEVER`: this animal's death is
    /// a hold, so it is never taken out (see `death_holds`).
    death_holds: bool,
    /// The authored `A_DEAD` writes `GEN AC_XCHG_LEVEL` on one of its
    /// rows: the level's own word that the end of this animal's death
    /// ENDS the level (see `death_asks_level_change` and the ZARIA.02
    /// census, docs/roadmap/v0.3-0.9.md §CENSUS, ZARIA.02).
    death_level_change: bool,
    attack_len: f32,
    /// The seconds of its own `A_ATAK` when the blow is out, read from
    /// the `ATC_ON`…`ATC_OFF` rows its record writes (`strike_rows`) —
    /// except that its OPENING is never earlier than the row the animal's
    /// own art reaches on (`art_opens`): the row a record arms is often
    /// the swing under way, and the next one is the swing landed.
    /// `None` only for a state that arms no window, where the shape of
    /// an attack below is what answers.
    strike_at: Option<(f32, f32)>,
    /// Wall-clock lengths of the authored reaction and death states,
    /// at the object row-clock scale — the same clock their art plays
    /// at, so the state and the animation end together. `hit_len`
    /// follows the reaction the last blow chose.
    hit_len: f32,
    dead_len: f32,
    /// True while the A_ATAK state is playing (the combat pass will
    /// read this to apply contact damage).
    pub attacking: bool,
    attack_timer: f32,
    cooldown: f32,
    /// Whether the level wrote this animal a body of the `POCISK` class
    /// to carry — the `POCISK,…,0,0` line inside its own record, which
    /// the cook keeps attached to it. Set once at load by
    /// [`Creature::carries_thrown_body`]; nothing else makes an animal a
    /// thrower, and an animal the level gave none of never throws.
    ammo: bool,
    /// Seconds into its own `A_ATAK` when the body it carries leaves it:
    /// the row its record writes `ATC_ON` on — the row its own reach
    /// opens — which is the same moment its blow is asked of the lion.
    /// Only asked of when the attack was aimed away from the body
    /// (see `throwing`).
    throw_at: f32,
    /// What the attack that is running now was aimed at: its body (the
    /// authored ATC window) or a lion standing out of reach below it
    /// (the throw). One throw per gesture.
    throwing: bool,
    threw: bool,
    /// What each of this animal's own states says it sounds like, and
    /// where in that state its row asks: `(row of the level's sound
    /// list, seconds into the state)`. Read from the state's `sample=`
    /// and the `smpauto` written on one of its rows — the level's own
    /// words, and the only way to know them: ZARIA.01 answers its louse
    /// with `liszka.wav` (a LIZARD's row, for a class named louse),
    /// points the louse's hurt AND its death at that one row, and gives
    /// its vulture a pain (`sep`) with no death at all.
    ask_attack: Option<(u32, f32)>,
    ask_hurt: Option<(u32, f32)>,
    ask_death: Option<(u32, f32)>,
    /// One-shot for the caller: the sound this animal's running state
    /// asked for on this tick (`just_asked`). `asked_state`/`asked_done`
    /// keep it to one ask per state — the animal's states are one shot
    /// each, and `smpauto` is written once in them.
    asked: Option<u32>,
    /// The word of the state that is simply RUNNING, asked at the row its
    /// record writes it on, and taken once (`just_asked_row_word`). A
    /// different slot from `asked` for the reason stated there.
    row_word: Option<u32>,
    /// Seconds until this animal may start its own call again — its own
    /// countdown, aged on the simulation's clock and redrawn from
    /// [`CallDraw`] when it calls (`called_now`, asked in
    /// `combat::answer_the_animals_rows`). Since the word that made the call an
    /// event (2026-12-10, "every bite asks; only the cap"), this gates ONLY the
    /// class with no strike to catch: a record that gives its call to a row of a
    /// running state, where the row's own cycle is the clock and, unchecked, it
    /// is a tape loop. A call asked at a blow needs no gap — the record's own
    /// attack cadence and the voice cap are its floor.
    call_gap_left: f32,
    /// The word this animal's own record gives its RUNNING state — its call
    /// (`state_reads`). None for an animal whose attack writes a word of its
    /// own, and for one whose running state writes none.
    call_word: Option<u32>,
    /// The second in its own attack at which the call is asked: the SECOND ITS
    /// `A_ATAK` STATE BEGINS, so the sound opens with the animation the player
    /// sees (the user, 2026-12-10: "seems that only it works on hit not on
    /// attack animation") — an override of the 2026-11-30 desync ruling, cited at
    /// [`the_call_it_carries`], which does NOT move an attack word the record
    /// writes itself. None when its record gives no blow to ride, which is the
    /// case [`Creature::call_to_ask`] asks the call at the authored row for,
    /// exactly as [`ask_at_strike`] does. Some here is also what makes the call
    /// an EVENT: it carries [`Creature::call_span`] and needs no gap of its own.
    call_at: Option<f32>,
    /// How LONG this animal's call is: the seconds its own `[A_ATAK]` state runs,
    /// first row to last — the animation, not the `ATC_ON…ATC_OFF` window, which
    /// in the shipped records is 0.19 s of a 0.50 s attack in one variant and
    /// 1.14 s of a 1.23 s one in another (`state_reads`, measured 2026-12-10).
    /// The row of the level's list is played for this long PLUS the animal's own
    /// re-arm interval on top of it, and no longer (`Creature::call_window`,
    /// `Sound::hold_row_word_window`), which is what makes a 10.75 s flock
    /// chorus answer an attack as a call instead of as a bed (the user,
    /// 2026-12-10: "currently sounds like long loop after first attack", and the
    /// word after it: "bird sound starts at attack and is continued bit longer
    /// after that").
    call_span: Option<f32>,
    /// Where in the row this animal's own copy starts, in seconds of it. Drawn
    /// once, from the run's own [`CallDraw`], and kept: that is the bird's
    /// voice, and what keeps a flock of the same recording from sounding like
    /// one bird repeated ([`Creature::call_window`]). Another bird's bite carries
    /// that SAME voice on — it does not jump to the second bird's place.
    call_offset: Option<f32>,
    /// The row of the level's list whose call this animal HOLDS — the last of
    /// them whose bite opened it or carried it on. One animal holds one call at a
    /// time, and that is what answers the fourth word's third point (2026-12-10:
    /// "dead bird, end of sound or continue if meantime appears attack"): the
    /// animal that OPENED a call stops owning it as soon as another one's bite
    /// carries it on, so its death is silent, and the one that last carried it
    /// takes the sound with it ([`Creature::the_call_a_dying_animal_takes_with_
    /// it`]). Kept on the animal and not in the mixer, because the animal is the
    /// thing that dies and the mixer has no way to know which body asked.
    call_held: Option<u32>,
    /// Whether this attack has already had its call. Cleared when a new
    /// attack opens, so one blow is one call at most.
    call_asked_this_attack: bool,
    asked_state: u8,
    asked_done: bool,
    /// The `GEN …` words these same three states write on their rows, at
    /// the seconds into the state its own row starts on, in row order:
    /// the level speaking from inside an animation
    /// (`ObjectAnim::signals`, carried by the cook verbatim). Only these
    /// three can be asked at their rows, because these are the only
    /// states whose clock this engine owns (`run_clocks`,
    /// `attack_timer`); every other state of an animal is played by the
    /// Animator alone. What a word MEANS is not this module's business —
    /// the caller answers it by name (see `words_of_the_running_state`).
    words_attack: Vec<(f32, String)>,
    words_hurt: Vec<(f32, String)>,
    words_death: Vec<(f32, String)>,
    /// One-shot for the caller: the words the running state asked for on
    /// this tick (`just_asked_words`). `asked_words_state` counts how
    /// many of that state's words it has already handed out, so each row
    /// speaks exactly once.
    asked_words: Vec<String>,
    asked_words_state: u8,
    asked_words_count: usize,
    /// Where the aim of the attack that is running now points: the
    /// middle of the lion, as of the row the attack BEGAN on. The
    /// animal's own answer to "what am I throwing at".
    aim_at: (f32, f32),
    animator: Animator,
    /// Horizontal px travelled since the animation was last fed
    /// (distance feed for BY_X states, `obj_walk`'s accumulator).
    moved: f32,
    /// Which anim entry the animator last advanced to; the caller
    /// resolves frame + authored mirror from the manifest with it.
    entry: usize,
    /// The properties this animal runs by — the values resolved for
    /// the level that placed it, handed down at `from_placed`. The
    /// module's constants are its defaults, as everywhere.
    props: Tunables,
    /// The fight this animal's own record writes, read once at the
    /// build (`FightScript::read`) — `None` for every animal whose
    /// record does not write that whole machine, which is every animal
    /// in this repository except RAN.01's `SEP_RAN`.
    fight_script: Option<FightScript>,
    /// The running fight, once his machine has been started. Nothing
    /// starts it quietly: the engine raises it when its level's ride
    /// is set down in his arena, or when the lion reaches him (the
    /// record's own `K_GEN1` edge), and says so in the log.
    running_fight: Option<RunningFight>,
    /// True when his leaving states carried him out of the picture:
    /// the word's "vulture fly out", and the reason he is taken out
    /// without ever playing his authored `A_DEAD` — cited in
    /// `step_fight`.
    fight_stage_over: bool,
    /// The ground his level laid under his stone, x-west and x-east: the
    /// line his STAGE is fought inside. Said by `level_build::
    /// seat_the_levels_own_bird`, which is where the load already asks
    /// what surface the level's own records stand at his post, and read
    /// from the same polyline the arena law brings the ride to
    /// (`lib::answer_the_ground_the_levels_bird_waits_on`) — RAN.01:
    /// `ran.blk` at x=14 450…14 950. Nothing here is a distance this
    /// engine keeps: it is the level's own ground, and it is asked of his
    /// rising and circle states only, never of his leaving ones (the way
    /// off the arena is his record's own and ends out of the picture).
    stage_ground: Option<(f32, f32, f32)>,
}

/// What one record's three owned states read as: how long each runs,
/// where its blow is armed, what it says it sounds like, and what words
/// its rows write. Read ONCE, from the rows the body is built on, so a
/// state's length, its ask and its words can never end up read on two
/// different clocks — `anim_seconds`, `strike_rows`, `art_opens`,
/// `ask_at*` and `words_at` all ride the rows the cook carried
/// verbatim (`ObjectAnim::signals` included), and none of these numbers
/// is this engine's.
struct StateReads {
    attack_len: f32,
    strike_at: Option<(f32, f32)>,
    /// THE CALL: its word, the second it is asked at, and how long it lasts —
    /// the word this record gives the animal's RUNNING state, the moment its own
    /// blow goes out, and the window its blow is armed. Read here, once, on the
    /// same rows the body is built on; the law is [`Creature::call_to_ask`] and
    /// `docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS OWN VOICE.
    call_word: Option<u32>,
    call_at: Option<f32>,
    call_span: Option<f32>,
    ask_attack: Option<(u32, f32)>,
    ask_hurt: Option<(u32, f32)>,
    ask_death: Option<(u32, f32)>,
    words_attack: Vec<(f32, String)>,
    words_hurt: Vec<(f32, String)>,
    words_death: Vec<(f32, String)>,
    hit_base_len: f32,
    hit_len: f32,
    dead_len: f32,
}

/// THE CALL THIS ANIMAL CARRIES: ITS WORD, ITS SECOND, AND ITS LENGTH — the one
/// reading of that rule, next to the rest of the state reads so the two cannot
/// disagree.
///
/// The WORD is the record's and nothing here changes it: the row of the level's
/// list that the animal's RUNNING state names (RAN.01's flock:
/// `GPTAK_RA [A_RUN] sample=1`, `ptactwo.wav`). The MOMENT and the LENGTH are
/// the animal's own action: the call is asked when its attack state OPENS and
/// lasts as long as that state runs — `its_attack`, the record's own `[A_ATAK]`
/// from its first row to its last. Both at the user's words (2026-12-10: "mayby
/// better sync sounds with animation of attack", "currently sounds like long loop
/// after first attack and long silence event when apperas new attacks", and the
/// word after it: "seems that only it works on hit not on attack animation"): that
/// flight cycle is seven rows of nothing but flying with no event in it to hear,
/// while this same record's `[A_ATAK]` writes **no word at all**. Asking at the
/// state's opening is an override of the ear's ruling of 2026-11-30 that a sound
/// leading an animation reads as a desync — that ruling is about a sound written
/// BEFORE the animation, and `ask_at_strike` still holds for every attack word a
/// record writes itself (the frog, the crocodile); it is cited here and at
/// [`Creature::call_to_ask`], not quietly dropped. An animal whose attack DOES
/// write a word of its own — kara-07's frog (its level's list row 28), ZARIA.02's
/// crocodile (list row 30), the only two in the shipped data — carries no call:
/// its bite already speaks, and asking both would be two sounds for one blow. With
/// no attack to ride, the window is None and [`Creature::call_to_ask`] asks at the
/// authored row for the whole of the row instead, which is [`ask_at_strike`]'s own
/// fallback. The record that is overridden — an ask written on row 1 of
/// `[A_RUN]` — is named here and at the place it is overridden, never quietly
/// dropped.
fn the_call_it_carries(
    object: &PlacedObject,
    run_anim: usize,
    attack_anim: Option<usize>,
    its_attack: Option<(f32, f32)>,
) -> (Option<u32>, Option<(f32, f32)>) {
    if attack_anim.is_some_and(|anim_index| object.anims[anim_index].sound.is_some()) {
        return (None, None);
    }
    (ask_at(Some(&object.anims[run_anim])).map(|(row, _)| row), its_attack)
}

/// The reads above, taken off the record's own three states. A state the
/// record does not write reads as nothing — the fallback length only
/// where the engine has always used one. `run_anim` is the state the animal
/// wears while it travels, which is the state that carries its call.
fn state_reads(
    object: &PlacedObject,
    run_anim: usize,
    attack_anim: Option<usize>,
    hurt: Option<usize>,
    death: Option<usize>,
    props: &Tunables,
) -> StateReads {
    let seconds = |anim_index: Option<usize>| {
        anim_index.map_or(props.fallback_state_seconds, |anim_index| {
            anim_seconds(&object.anims[anim_index], props.fallback_state_seconds)
        })
    };
    let strike_at = attack_anim.and_then(|anim_index| {
        strike_rows(&object.anims[anim_index])
            .map(|(from, to)| (art_opens(&object.anims[anim_index]).unwrap_or(from).max(from), to))
    });
    // THE CALL RIDES THE WHOLE ATTACK THE LEVEL DRAWS, not the armed window: the
    // animal's `[A_ATAK]` from its first row to its last. The armed window was
    // the wrong quantity — measured on the shipped records 2026-12-10, `ATC_OFF`
    // is the state's last row in two of RAN.01's four `GPTAK_RA` attack variants
    // and is not in the other two, so `ATC_ON…ATC_OFF` is 1.14 s of a 1.23 s
    // animation in one and 0.19 s of a 0.50 s one in another, and the short
    // birds' calls read as a chirp at the hit (the user, 2026-12-10: "seems that
    // only it works on hit not on attack animation"). A record with no rows to
    // arm a blow has no attack to ride, and keeps the row ask its own rows wrote.
    let its_attack = strike_at.map(|_| (0.0_f32, seconds(attack_anim)));
    let (call_word, call_window) = the_call_it_carries(object, run_anim, attack_anim, its_attack);
    StateReads {
        attack_len: seconds(attack_anim),
        strike_at,
        call_word,
        call_at: call_window.map(|(from, _)| from),
        call_span: call_window.map(|(from, to)| to - from),
        // What its own states say they sound like, at the second in the
        // state their own row asks — the ATTACK caught up to its own
        // strike (`ask_at_strike`), the reactions as written.
        ask_attack: attack_anim.and_then(|anim_index| ask_at_strike(&object.anims[anim_index])),
        ask_hurt: ask_at(hurt.map(|anim_index| &object.anims[anim_index])),
        ask_death: ask_at(death.map(|anim_index| &object.anims[anim_index])),
        // The words these same states write on their rows, at the second
        // their own rows start on: ZARIA.02's crocodile is the record
        // that names two (`GEN AC_SHOW_CROWN` on the first row of
        // `[A_DEAD]`, `AC_XCHG_LEVEL` on the last). Read off the cook's
        // signals verbatim — this engine invents no word and drops none.
        words_attack: words_at(attack_anim.map(|anim_index| &object.anims[anim_index])),
        words_hurt: words_at(hurt.map(|anim_index| &object.anims[anim_index])),
        words_death: words_at(death.map(|anim_index| &object.anims[anim_index])),
        // The plain reaction's length and the one currently in force:
        // they start equal, and a blow that names its own reaction moves
        // only the second (`Creature::hit_by_lion`).
        hit_base_len: seconds(hurt),
        hit_len: seconds(hurt),
        dead_len: seconds(death),
    }
}

impl Creature {
    /// Spawn an actor. `rest_frame` is the size of the art `rest_frame()`
    /// paints (`present::frame_body`: the frame's ink, which is its cell
    /// for every frame baked tight): its height places the foot, its
    /// width bounds the body the lion can be stopped by. `air` is the
    /// span the level's `sufity=` ceilings cover — the medium of a
    /// flying body whose record authored no box (see `is_actor`).
    // One body built from one reading of one record: the state reads,
    // the bounds, the boxes and the clocks are set out beside each
    // other so no two of them can be read on different clocks — the
    // same reason `state_reads` keeps the reads in one place. Naming
    // those words out (docs/engine-conventions.md §A) is what puts
    // this build one line past the budget; splitting it to satisfy the
    // linter would move a read away from the body it builds.
    #[allow(clippy::too_many_lines)]
    pub fn from_placed(
        src_index: usize,
        object: &PlacedObject,
        rest_frame: (i32, i32),
        props: Tunables,
        air: Option<[i32; 2]>,
        water: Option<[i32; 2]>,
    ) -> Option<Self> {
        if !is_actor(object, air, water) {
            return None;
        }
        let swimmer = is_swimmer(object);
        // Swimmers hold the authored spot; their art aligns at the
        // source anchor at the placed position (see `swimmer_sprite`).
        // A body whose own script speaks flight, with no box authored,
        // patrols the air the level itself wrote — the medium, not an
        // invented patrol. And on the level whose rows speak the
        // water that IS the level, its unboxed animal takes the sea
        // between that level's own barriers (see `is_actor`, and
        // `level_build::the_water_the_level_authors` for where the
        // span comes from): the record wrote the animal inside its
        // water and no strip, and the water answers. `is_actor`
        // keeps any other placement out of this arm.
        let bounds = match object.bounds {
            Some(authored) => authored,
            None if swimmer => [object.pos.left, object.pos.left],
            None if its_script_speaks_flight(object) => air?,
            None => water?,
        };
        let phys = object.physics?;
        let run_anim = run_anim_index(object);
        let run1_anim = object.anims.iter().position(|anim| anim.state == "A_RUN1");
        let atk_anim = object.anims.iter().position(|anim| anim.state == "A_ATAK");
        let hit_base = object.anims.iter().position(|anim| anim.state == "A_DOSTAL");
        let dead_anim = object.anims.iter().position(|anim| anim.state == "A_DEAD");
        // The reactions named by the blow, read exactly as the plain
        // one is read. A record that names none (every other animal
        // here) builds none; the plain answer stays the whole answer.
        let named_reactions = named_reactions(object, &props);
        // What its three states read as — their lengths, where the blow
        // is armed, what each says it sounds like, what words their rows
        // write. One reading of one set of rows, taken beside the body it
        // builds (`state_reads`; the reads stay in one place so no two of
        // them can be read on different clocks).
        let reads = state_reads(object, run_anim, atk_anim, hit_base, dead_anim, &props);
        let mut scope_across = object.scope.first().copied().unwrap_or(0) as f32;
        let mut scope_down = object.scope.get(1).map_or(scope_across, |value| *value as f32);
        // The rhinoceros is the one animal whose authored notice box is
        // too thin to play at all: BOTH of its halves are floored at the
        // record's other number (see `RHINO_NOTICE_PX`). The sideways
        // half was the first finding; the vertical half is the second,
        // and it is what made the two rhinos of these two levels behave
        // differently at the same distance (asked 2026-12-05: "verify
        // sync of attack, rihno seems be inconsistent in context of
        // attack moment with zaria 1 rihno"). The records differ only in
        // this one number: ZARIA.01 writes `scope=40,150`, ZARIA.02
        // writes `scope=60` — one value, which this same reading repeats
        // on the vertical half, so ZARIA.02's rhino claims to notice a
        // lion 60 px up or down and ZARIA.01's 150. Every other number
        // of the two records is byte-identical (same `A_ATAK` rows, same
        // `ATC_ON…ATC_OFF` rows 3…7, same `F=180 T=40`), and measured at
        // the same geometry both open the gesture at 130 px — so the
        // record difference is the whole of the inconsistency, and one
        // rhino behaving like the other is what the consistency law asks.
        // The floor is the same record's OWN number: `scope=40,150`
        // claims 150 px up and down, and a rhino is meant to be seen
        // coming whichever level placed it.
        if object.kind.eq_ignore_ascii_case("NOSOROG") {
            scope_across = scope_across.max(props.rhino_notice_px);
            scope_down = scope_down.max(props.rhino_notice_px);
        }
        let spawn =
            if swimmer { (object.pos.left as f32, object.pos.top as f32) } else { spawn_pos(object, rest_frame.1) };
        // The generator's own word-mark: `ptaki.des` places no birds, it
        // GENERATES them — the `GEN_RAN` header and `GPTAK_RA` members —
        // and the cook carries the strip and the physics and nothing of
        // the aim (`objects.rs`, and the film reading §C2). Stage one of
        // the sky reads that mark back: these birds fly one way, west,
        // and their drive takes the magnitude the member states itself —
        // a `GPTAK` record states force as its `G` pair (`G=20,0` on all
        // five), which for a flying body is the walk's push, not a fall.
        let oneway_west = object.kind.to_ascii_uppercase().starts_with("GPTAK");
        // THE SAME READING FOR THE WATER'S OWN ANIMALS (the v0.4
        // order's C5, 2026-12-12): ENA.03's sawfish rows write
        // `F=0,0 T=20,40 G=300,0` — force stated only in the `G`
        // pair's FIRST slot, with the y slot 0. A bird of that air
        // with its force in the same slot, carried the engine's
        // stated reading above: the pair drives a medium-borne body,
        // it does not fall it. One rule, applied the same way to
        // every case that meets it, is this repository's first law —
        // and the water that IS this level bears the fish exactly as
        // the air bears the bird. The `RBLOK` of that same level
        // writes no force in either slot: the sentry law below
        // stands for it unchanged — a record that names no drive
        // names a place to hold.
        let water_drives = water.is_some() && object.bounds.is_none() && !swimmer && !its_script_speaks_flight(object);
        let walk_force = phys.accel[0].abs().max(phys.gravity[0].abs());
        // THE EAGLE OF THE FLOCK, read off the record's own separation:
        // `ptaki.des` gives one of its five members `orzel.mov`, and its
        // art arrives named `gptak_ra_orzel1`/`_orzel2` — the level
        // itself wrote that one as something apart ("orzel" is eagle).
        // The tenth word asks what it acts like, and the second word on
        // it settled the shape (2026-12-07: "this orzel should attack
        // from right corner both down and up, should attack at an angle
        // and then fly horizontally to the left"), which
        // `walk_the_authored_path` runs for exactly this member. The
        // name is asked of the record's art, never of a kind list: a
        // level whose records name no orzel has no eagle.
        let eagle_hunt =
            oneway_west && object.anims.iter().any(|anim| anim.sheet.to_ascii_lowercase().contains("orzel"));
        // THE DISTANCE AN ACT AT, the record's own number where it states
        // one and, for a generator's bird that states none, the range the
        // same record's `attack_dist=` names — `the_notice_a_flock_without_a_range_names`.
        let (scope_across, scope_down) =
            the_notice_a_flock_without_a_range_names((scope_across, scope_down), oneway_west, props.flock_notice_px);
        let dies_when_met = the_death_a_meeting_ends(object);
        // The family that gives up rather than bleeds, asked once here
        // because three gates read it: `striking`, `bites_on_contact`,
        // `blinking`. `is_a_giving_up_school` carries the laws and the
        // records each one answers or overrides.
        let gives_up = is_a_giving_up_school(object);
        // The family the level lanes its passages with, asked once here
        // because the load reads it after: what one of them costs him.
        let lane_block = is_a_lane_block(object);
        // The two rectangles this body starts with, from one reading of
        // one picture — see `the_boxes_the_art_sizes`.
        let (half_width, top_off, art_half, art_top) = the_boxes_the_art_sizes(rest_frame);
        // What ending this body costs, stated once: the record's own
        // `energy=`, the families this engine refuses an end for at all,
        // and the engine's default where a record names none. `hp` starts
        // there and `authored_hp` carries it for the records' sake.
        let life = if is_deathless(object) { f32::INFINITY } else { object.energy.unwrap_or(20) as f32 };
        Some(Self {
            src_index,
            centre: spawn.0,
            foot_line: spawn.1,
            speed_across: 0.0,
            speed_down: 0.0,
            facing: Facing::Left, // '-n' art's natural pose faces left
            spawn,
            bounds: (bounds[0] as f32, bounds[1] as f32),
            authored_bounds: object.bounds.map(|[from, to]| (from as f32, to as f32)),
            perched_on_stone: false,
            eagle_hunt,
            eagle_swooping: false,
            eagle_levelled: false,
            eagle_target_line: None,
            flock_wait: 0.0,
            flock_line: spawn.1,
            unstreamed: oneway_west,
            flock_band: (0.0, f32::MAX),
            scope: (scope_across, scope_down),
            accel: if oneway_west || water_drives { walk_force } else { phys.accel[0] },
            // A generator's bird flies at the stream's speed, not its
            // stated 5 px/s: `FLOCK_BIRD_SPEED` states whose record this
            // overrides and why. Every other animal caps at what its own
            // script writes.
            cap: if oneway_west { props.flock_bird_speed } else { phys.cap[0] },
            gravity: phys.gravity[1],
            dead_gravity: dead_anim
                .and_then(|anim_index| object.anims[anim_index].physics)
                .map_or(0.0, |physics| physics.gravity[1]),

            // A death state with an `F` word of its own is a body that is
            // not standing any more. What direction that word points is
            // the record's, and read literally it is not one this engine
            // can play: `SEP.MOV` sets the same `F 0,-70` at EVERY row of
            // its death, which held verbatim carries the bird off the top
            // of the level. What is taken from it is only what it says —
            // this death leaves the ground — and the body then falls under
            // the `G=0,70` the same state writes. ENGINE LAW, and the
            // standing steer (playable before exact) chose it: the player
            // watched a parachute and expects the bird to go down.
            death_leaves_the_ground: dead_anim.is_some_and(|anim_index| !object.anims[anim_index].launch.is_empty()),
            left_ground: None,
            swimmer,
            dir: -1.0,
            oneway_west,
            dies_when_met,
            gives_up,
            bite_is_a_reach: true, // no gesture has been asked yet: the first one decides this
            half_width,
            top_off,
            art_half,
            art_top,
            // THE SAWFISH ANSWERS NO END (the owner's word at the
            // ride's chase, 2026-12-12: "Sawfish unkillable"). Its
            // record cannot say it — no `energy=`, no `damage=`, and
            // its `A_DEAD` carries no `K_NEVER` gate, so the last
            // vulture's hold (`death_holds`) is not what asks here
            // either — and nothing is quietly taken: the life is
            // stated as the engine's named answer to the word,
            // unspendable by any blow. Every bolt and thrown body
            // still lands, spends itself and is answered — the fish
            // runs its `A_RUN` and its armed strike as its rows
            // command — and only ENDING it is refused. The other
            // half of that same sitting's word stands with the
            // record: "the harpoon does fell fauna after several
            // shots (their authored energy answers, not a new rule)"
            // — the fauna that name their life answer at their own
            // numbers, and the `RBLOK` that names none keeps this
            // engine's stated default below, cited there, not
            // raised to a new number.
            hp: life,
            authored_hp: life,
            // What this body's `damage=` COSTS is the record's number at
            // the level's scale — the same ask the volcano class makes of
            // its own record (`combat::answer_the_volcanoes`), because it
            // is one law for every body the level places; the one level
            // that asks another scale is `combat::DAMAGE_PRICE_SCALE`. The
            // one family of animals answered a number its record does not
            // write is the lane blocks, at `UNPRICED_HAZARD_PRICE`, cited
            // there — the level's other unpriced hazards answer at that same
            // number; the law is docs/gameplay-mechanics.md §Walls and SOLID.
            // The one family answered a number its record DOES write and this
            // engine overruled is the give-up school, at `GIVE_UP_SCHOOL_-
            // PRICE`: the record's `damage=60` is cited there, with the
            // geometry that made it a wall and the owner's order of the day.
            damage: props.price_of(if gives_up {
                GIVE_UP_SCHOOL_PRICE
            } else {
                object.damage.unwrap_or(if lane_block { UNPRICED_HAZARD_PRICE } else { 0 })
            } as f32),
            painted_scenery: false,
            phase: Phase::Alive,
            phase_seconds: 0.0,
            hit_budget: BlowBudget::OPEN,
            gesture: 0,
            lion_blow: BlowBudget::OPEN,
            hit_cd: 0.0,
            pending_hit: None,
            grounding: None,
            run_anim,
            run1_anim,
            atk_anim,
            hit_anim: hit_base,
            named_reactions,
            hit_base,
            hit_base_len: reads.hit_base_len,
            hit_base_ask: ask_at(hit_base.map(|anim_index| &object.anims[anim_index])),
            dead_anim,
            // Its own `A_DEAD` gated `K_NEVER`: a hold, not a death
            // animation — see `death_holds`.
            death_holds: dead_anim
                .is_some_and(|anim_index| object.anims[anim_index].gate.as_deref() == Some("K_NEVER")),
            death_level_change: dead_anim.is_some_and(|anim_index| {
                object.anims[anim_index].signals.iter().any(|(_, command)| command == "AC_XCHG_LEVEL")
            }),
            attack_len: reads.attack_len,
            strike_at: reads.strike_at,
            ask_attack: reads.ask_attack,
            ask_hurt: reads.ask_hurt,
            ask_death: reads.ask_death,
            asked: None,
            row_word: None,
            // A bird that has just arrived may call at its first row: a flock
            // announces itself. After that the gap is its own (`called_now`).
            call_gap_left: 0.0,
            call_word: reads.call_word,
            call_at: reads.call_at,
            call_span: reads.call_span,
            call_offset: None,
            call_held: None,
            call_asked_this_attack: false,
            asked_state: u8::MAX,
            asked_done: false,
            words_attack: reads.words_attack,
            words_hurt: reads.words_hurt,
            words_death: reads.words_death,
            asked_words: Vec::new(),
            asked_words_state: u8::MAX,
            asked_words_count: 0,
            // Where in its own attack the throw would be let go: the row
            // its reach opens on. `strike_bounds` answers the same
            // question for the bite, fallback included.
            throw_at: atk_anim.map_or(0.0, |_| {
                strike_rows(&object.anims[atk_anim.unwrap()])
                    .map_or(props.fallback_state_seconds * props.strike_start, |(from, _)| from)
            }),
            hit_len: reads.hit_len,
            dead_len: reads.dead_len,

            attacking: false,
            attack_timer: 0.0,
            cooldown: 0.0,
            ammo: false,
            throwing: false,
            threw: false,
            aim_at: (0.0, 0.0),
            animator: Animator::new(),
            moved: 0.0,
            entry: 0,
            fight_script: FightScript::read(&object.anims, props.fallback_state_seconds),
            running_fight: None,
            fight_stage_over: false,
            stage_ground: None,
            props,
        })
    }

    /// The body as the lion meets it: a rectangle standing on the foot
    /// line. WHETHER it is a body at all is the authored SOLID word of
    /// the state it is in (`ObjectAnim::solid`, asked in `main.rs`) —
    /// where it is one, the law is push-out and not damage: a touch
    /// shoves, it does not hurt. He clears it by jumping over it, and
    /// the rectangle is only as wide as the creature's own drawn frame.
    pub fn body_box(&self) -> (f32, f32, f32, f32) {
        (self.centre - self.half_width, self.foot_line - self.top_off, self.centre + self.half_width, self.foot_line)
    }

    /// THE BOX ITS BLOW IS ASKED IN: the picture it stands in —
    /// `picture_box`, the ink cell exactly where the art is drawn. Every
    /// body, one answer.
    /// THE OWNER ASKED FOR THIS AT THE WINDOW, twice over: "lion is hurt
    /// to much, its one hit and im not even touch it" (2026-12-13 — the
    /// ask was 40 px of side and 10 px of line OUTSIDE the art, which
    /// priced the lanes the level authors between its pictures); then,
    /// shown the boxes side by side — the physics body is the ink cell
    /// less 16 px of side and 4 px of line, so the ask sat 8 px inside
    /// each edge of the fish he could see — "Exactly the picture it
    /// draws… Every animal's blow". So the class reach is no longer a
    /// question of hurting. It stays what WAKES and AIMS an animal
    /// (`reach_covers`, `notice_range_covers`: the puffer still inflates
    /// as he comes, exactly as its `atc=(3,18)` rows write, and a bird
    /// still sees him with its wings out). Only the asking follows the
    /// picture. Measured at the first chain's crown: the swimming lion's
    /// own picture reaches y=77 at the water's line and that block's art
    /// starts at y=81, so the 4 px the level drew between them is a lane,
    /// not a price — asked in the class box it was a price, and the
    /// accepted threading route paid its chains over and never reached its
    /// mark. The law is docs/gameplay-mechanics.md §Walls and SOLID.
    pub(crate) fn blow_box(&self) -> (f32, f32, f32, f32) {
        self.picture_box()
    }

    /// The art's own rectangle: the ink cell the picture paints, stood on
    /// this body's point exactly as `present::actor_sprite` stands it —
    /// wider than the physics body by 8 px on each side and taller by the
    /// 4 px `from_placed` takes off its top.
    pub(crate) fn picture_box(&self) -> (f32, f32, f32, f32) {
        (self.centre - self.art_half, self.foot_line - self.art_top, self.centre + self.art_half, self.foot_line)
    }

    /// Where its gesture ANSWERS FROM: its own body, reached out by the
    /// same distance the lion's blow uses (`ATTACK_BOX`), or by the reach
    /// of a whole-body lunge when the animal has something to throw
    /// (`MELEE_REACH`) — the near edge of its throw is the far edge of
    /// its body, so an animal never lets go of a body at a lion it could
    /// have reached. This is the box the animal WAKES and AIMS in
    /// (`reach_covers`, `notice_range_covers`); the box its blow is
    /// MEASURED in is `blow_box`, which is this for every animal and its
    /// own body for the one family whose answer is the hold. ENGINE
    /// READING: the original arms the attack from the state and measures
    /// the hit between shape boxes whose numbers it never writes;
    /// measuring the reach from the body — not from the foot point — is
    /// what lets a wide animal still reach what it is blocking.
    pub fn attack_box(&self) -> (f32, f32, f32, f32) {
        let (left, top, right, bottom) = self.body_box();
        let reach = if self.ammo { self.props.melee_reach } else { ATTACK_BOX.0 };
        (left - reach, top - 10.0, right + reach, bottom + 10.0)
    }

    /// Whether the lion stands where this animal's blow would reach —
    /// the same box the hit is measured in, so an animal that can reach
    /// him does swing at him. The reach is still measured from the
    /// animal's body, never its foot point (a rhino must strike what it
    /// is blocking). The lion's whole body answers, not just
    /// his feet: the hit itself is asked of the lion's picture box
    /// (`combat` measures `attack_box` against `lion_body` with the same
    /// `boxes_hit`), and a foot-point test made the opening SMALLER than
    /// the hit for exactly one shape — a bird that flies at the height
    /// above the lion's head. The low-branch parrot of ZARIA.02 (500,380)
    /// is that shape: it chased a lion walking the branch under it,
    /// pressed its body into him, and never once opened its `A_ATAK` —
    /// "parrot was to far" while it hung over him (the user,
    /// 2026-12-03). The middle point is the one the notice and aim laws
    /// already use (`lion_aim`), so nothing new is measured here: an
    /// animal meets a lion who stands inside its reach, feet or body.
    fn reach_covers(&self, lion: (f32, f32)) -> bool {
        let (left, top, right, bottom) = self.attack_box();
        let covers = |point: (f32, f32)| point.0 >= left && point.0 <= right && point.1 >= top && point.1 <= bottom;
        covers(lion) || covers(lion_aim(lion))
    }

    /// Whether his body ALREADY STANDS inside the picture this animal's
    /// blow is asked in — asked of the same two points `reach_covers`
    /// asks (his feet and the middle of his body), against `blow_box`
    /// instead of the class box, so the question is exactly the one the
    /// price is asked in and no wider. This is the meeting that is
    /// being-on-a-body rather than being-reached: where it is true, the
    /// body's own answer (the hold, `mechanics::body_push`) is what the
    /// meeting is, and the rows the animal goes on to play are the
    /// warning, not a second payment. Only `run_attack_gesture` asks it,
    /// on the tick the gesture opens — no later tick can tell whether the
    /// animal had anything to reach.
    pub(crate) fn picture_holds_him(&self, lion: (f32, f32)) -> bool {
        let (left, top, right, bottom) = self.blow_box();
        let holds = |point: (f32, f32)| point.0 >= left && point.0 <= right && point.1 >= top && point.1 <= bottom;
        holds(lion) || holds(lion_aim(lion))
    }

    /// The notice-range ASK, and only an ask: this animal's strike box
    /// with its SIDE halves opened to the `scope=` its own record
    /// writes, its top and bottom left exactly as `attack_box` sets
    /// them. So the ask widens along the ground an animal and a lion
    /// share — the range the level says it watches — and never up or
    /// down: what is asked is still a blow that could land, and the
    /// box the hit is measured in is what decides that (a bird 200 px
    /// over a lion is nothing to it, however wide its own `scope=` —
    /// pinned by `a_bird_flying_over_a_lion_opens_its_attack_on_his_body`).
    /// The law this serves is `run_attack_gesture`'s notice-range
    /// clause; the range of the blow is `reach_covers`, unchanged.
    fn notice_range_covers(&self, lion: (f32, f32)) -> bool {
        let (left, top, right, bottom) = self.attack_box();
        let side = self.scope.0;
        let covers = |point: (f32, f32)| {
            point.0 >= left - side && point.0 <= right + side && point.1 >= top && point.1 <= bottom
        };
        covers(lion) || covers(lion_aim(lion))
    }

    /// The reach of a THROW, for an animal the level gave ammunition: a
    /// lion STANDING on ground within the distance its arm carries
    /// (`THROW_RANGE`), with nothing of the level standing between, and
    /// not standing where the animal's own body already reaches him — a
    /// lion next to an animal is met by the animal, which is what its
    /// rows are for.
    ///
    /// ENGINE LAW, and the level is why. Both of ZARIA.01's birds stand
    /// on a ledge that runs OVER the path below them: a body let go from
    /// the perch lands on the perch, 180 px above the lion it was aimed
    /// at, and a throw that can only ever land at the thrower's own feet
    /// is not a throw — so the ground, not a distance box, is what says
    /// whether the animal has a target. And the distance is this engine's
    /// because the record gives none: the authored `scope=` says what an
    /// animal CHASES (the SEP's 40 px is a body reach, not a throwing
    /// range), and what an animal carrying ammunition reaches with it is
    /// nowhere in the data.
    ///
    /// And the target is a lion who STANDS. The playability question
    /// settled this: the player jumping up onto a terrace had the bird
    /// committed to the throw the moment his head crossed the ledge
    /// edge, a line of egg spent on a lion who only meant to arrive and
    /// often fell back off. A thrown weapon commits to the ground the
    /// target holds, not to a body in passing air: the animal waits for
    /// the landing, and a lion who never lands is never a target. (A
    /// bite keeps its answer for a lion in the air too — the body's
    /// reach is a contact, and contact does not need the landing first.)
    fn throw_reach_covers(&self, terrain: &Terrain, lion: (f32, f32), stance: LionStance) -> bool {
        self.ammo && stance == LionStance::Standing && !self.reach_covers(lion) && {
            let (hx, hy) = self.throwing_hand();
            let (ax, ay) = lion_aim(lion);
            (ax - hx).hypot(ay - hy) <= self.props.throw_range && !terrain.line_crosses_ground((hx, hy), (ax, ay))
        }
    }

    /// The animal carries a body of the thrown class: its record wrote
    /// the `POCISK,…,0,0` line, and the level's own art and script for
    /// that body exist. Asked of it once at load; an animal the level
    /// gave nothing to throw never throws.
    pub fn carries_thrown_body(&mut self) {
        self.ammo = true;
    }

    /// Where the body this animal carries leaves it: the top of its
    /// body, the end of it a creature throws with, on the side it is
    /// facing. The thrown body's point is its own bottom, so nothing of
    /// it starts inside the animal.
    pub fn throwing_hand(&self) -> (f32, f32) {
        let (_, top, _, bottom) = self.body_box();
        let dir = if self.facing == Facing::Right { 1.0 } else { -1.0 };
        (self.centre + dir * self.half_width, top + (bottom - top) * 0.25)
    }

    /// WHERE THE BODY LEAVES HIM WHEN HE OWNS NO THROW: his own column, at
    /// the line his feet hang at — under him. `Thrown::dropped` is the one
    /// way a body leaves the animal whose leaf writes a fight of its own,
    /// and it is a let-go and nothing more: the body's record (`POCISK`,
    /// `[A_RZUT] T=0,0 G=0,65`) states no `F` impulse at all, and the word
    /// that asked the stage is "drop bombs on the lion walking on the
    /// ground" (2026-12-07). `throwing_hand` above is the answer for the
    /// animals that DO own a throw state — a gesture, a forelimb, an aim —
    /// and asked of a bird whose picture is 58 px tall it stands an 8×22
    /// grenade beside his head: measured at RAN.01, the bird's feet at
    /// y=112 and the body let go at y=66, drawn across y=44..66 while his
    /// own body hangs from y=45 down (the user, 2026-12-09: "bombs appears
    /// above boss, not looks like he throw them"). His column, not the side
    /// he faces: the body falls straight from under him, which is what the
    /// record's `G=0,65` with no `F` says.
    pub fn fight_drop_point(&self) -> (f32, f32) {
        (self.centre, self.foot_line)
    }

    /// The point the throw this animal is making is aimed at: the middle
    /// of the lion, as of the row the attack BEGAN on. Not where he is
    /// going — an animal that aims where its target is going cannot be
    /// avoided by walking, which is the only answer this game gives —
    /// and not where he got to while the gesture ran either: the wind-up
    /// and the aim are one gesture, so what the player sees beginning is
    /// what the animal will let go at (the user, 2026-11-30: "targeting
    /// for distance attack should be done on begining of animation, not
    /// same way like mlee attacks"). Walking is the answer twice over:
    /// during the wind-up out of the line the animal took its aim along,
    /// and during the whole of `THROW_SECONDS` out of where it lands.
    pub fn throw_aim(&self) -> (f32, f32) {
        self.aim_at
    }

    /// The body it carries is out: true once per attack, at the row its
    /// own reach opens on (`ATC_ON` of its `A_ATAK`) — the same row its
    /// blow is asked of the lion at, so the throw and the gesture are one
    /// thing. Only an attack aimed away from the body throws; the caller
    /// still has to have a record to fly it under.
    pub fn throw_due(&mut self) -> bool {
        if !self.ammo || !self.attacking || !self.throwing || self.threw {
            return false;
        }
        if self.attack_len - self.attack_timer < self.throw_at {
            return false;
        }
        self.threw = true;
        true
    }

    /// The authored life left in it.
    pub fn hp(&self) -> f32 {
        self.hp
    }

    /// What its own attack would take off the lion: the authored
    /// `damage=` at the level's price scale (`Tunables::price_of`, armed
    /// at `Creature::from_placed` — the record's own number wherever the
    /// level has not asked a scale, which is every level but one). Zero
    /// for a creature the level gave none, which is the same as not
    /// attacking at all — and zero for one the level painted on a
    /// drifting plane, which is scenery
    /// ([`Creature::sit_in_the_picture`]).
    pub fn attack_damage(&self) -> f32 {
        if self.painted_scenery { 0.0 } else { self.damage }
    }

    /// The level rode this placement onto one of its parallax planes
    /// (`rides_a_plane`): it goes on being drawn, at the plane's own
    /// pace, and from here on it hurts nobody. Asked at the read, once,
    /// because it is a fact about the level's records and not about any
    /// one meet.
    pub fn sit_in_the_picture(&mut self) {
        self.painted_scenery = true;
    }

    /// Whether the level put this one in its picture rather than its
    /// melee — the question the load's log answers by count.
    pub fn is_painted_scenery(&self) -> bool {
        self.painted_scenery
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Take the lion's strike: `blow_damage` is what his body carries
    /// (`LION_CONTACT_DAMAGE`, the value the original mirrors for
    /// him). One hit per started attack — the answer says whether this
    /// one was that hit, so the caller does not report a blow that its
    /// own state had already spent. The reaction is the creature's own
    /// `A_DOSTAL` — or, for a record that names its reactions by the
    /// blow (`blow`: the blade, or a thrown body), the named variant
    /// for the kind that landed. At zero life it plays its own
    /// `A_DEAD` instead and asks to be taken out when that ends. A blow
    /// that lands while the animal is already reeling costs it life and
    /// leaves the reel it is in running its own rows; a blow that lands
    /// while it is mid-gesture costs it life at once and leaves the
    /// gesture running, the reaction waiting for it. Both laws, and the
    /// records they answer, are written out on the branches.
    pub fn hit_by_lion(&mut self, fight_id: u32, blow_damage: f32, blow: LionBlow) -> bool {
        // A dying animal takes no more blows; a reeling one does — and
        // neither does an animal still inside the window its last blow
        // armed, which is exactly its reaction's own rows. The lion's
        // body keeps the same window over HIS reaction
        // (`Lion::hit_from`): one law, both sides of a hit. The
        // per-swing id stays too — the strike's id, not a clock, is
        // what makes one swing land one hit.
        if self.phase == Phase::Dying || self.hit_cd > 0.0 || !self.hit_budget.open(fight_id) {
            return false;
        }
        // What the body is IN decides what a blow may change, and that has
        // to be asked before anything below is written: an animal in the
        // middle of its OWN gesture, or in the middle of a reaction, keeps
        // the animation it is in and pays for the blow. Both laws are
        // written out on their own branches below.
        let gesturing = self.attacking;
        let reeling = self.phase == Phase::Hit;
        self.hit_budget.spend(fight_id);
        self.hp -= blow_damage;
        if self.hp <= 0.0 {
            // Death ends everything — the gesture it was in and any
            // reaction an earlier blow left waiting for it.
            self.attacking = false;
            self.attack_timer = 0.0;
            self.pending_hit = None;
            self.phase = Phase::Dying;
            self.phase_seconds = self.dead_len;
            // A death record that carries an `F` word of its own is the
            // animal saying its body is no longer standing. It is let go
            // of the surface it died on, and that surface does not catch
            // it again: the level's bird dies 180 px above the path under
            // its perch, and the player is meant to see it drop.
            if self.death_leaves_the_ground {
                self.left_ground = self.grounding.take();
                self.speed_down = 0.0;
            }
        } else if gesturing {
            // THE GESTURE AN ANIMAL IS IN IS ITS OWN (2026-12-05, same
            // report: "crocodile have no chance to answer by his attack").
            // ZARIA.02 gives its boss a twelve-row bite (`[A_ATAK]`,
            // `ATC_ON` at row 3, its art out at row 7 — 0.35 s of this
            // engine's clock into a 0.60 s state) and a 23-row blade
            // reaction; the lion's swing runs 108 steps = 0.90 s. A
            // pressing player therefore struck it again about a third of a
            // second after its reaction let go, and the old answer was to
            // cancel the gesture and start a fresh reaction: the boss's
            // bite was cut short every single time and never arrived. So
            // the gesture the animal began runs to the end its record
            // wrote, and the reaction it earned is played after it. The
            // damage is taken at once, which is the other half of what the
            // report asks for.
            //
            // THE RECORDS THIS OVERRIDES: most of the animals this
            // repository has read DO key a reaction out of their attack
            // state — `KRAB.MOV`, `LICHA.MOV`, `WAZ.MOV` and the rest all
            // write `A_ATAK … AC_ENEMY_ATC → A_DOSTAL` — and that literal
            // reading is what this engine followed. It is overridden on the
            // playability law; and for the animal in front of us the
            // record does not even ask for it: `CROCODIL.MOV` keys its
            // reactions (`K_GEN3`, `K_GEN4`) to `[A_RUN]` alone, and
            // `[A_ATAK]` names no way out of itself at all.
            self.pending_hit = Some(blow);
        } else if reeling {
            // THE REEL A BODY IS IN IS ITS OWN (2026-12-05, at the
            // crocodile: "fight with crocodile should be tuned"). ZARIA.02
            // names a 23-row blade reaction (`[A_DOSTAL_MIECZEM]`, 4 600
            // source ms = 1.15 s of this engine's clock) and the lion's
            // own swing runs 108 steps = 0.90 s, so a pressing player
            // struck the boss inside the reaction its last blow had
            // started. A reaction entered again from its first row is an
            // animal that never stands up: the boss spent the whole fight
            // flinching. The rows a record wrote for a reaction are the
            // animal's own time — the art runs to its end and the animal
            // is free when its OWN rows end, whatever landed in between.
            // What a further blow buys is the life it costs.
        } else {
            self.begin_reel(blow);
        }
        // The immunity a blow arms is the engine's grace — the same
        // window, the same floor, as the lion's body keeps over his own
        // reaction (`Lion::hit_from`, `lion::HIT_GRACE_TICKS`): one law,
        // one number, both sides of a hit. (2026-12-05: it used to be
        // `hit_len.max(grace)`, which for a record with a long reaction
        // kept the next blow off for the whole reel, and the boss below
        // never came up for air. What a reaction's ROWS govern is the
        // art and the hold — `phase_seconds`, and `blinking()` reads
        // that too — not the immunity.) The dying body arms it too and
        // takes no more blows on its own count anyway.
        self.hit_cd = self.props.hit_grace_ticks as f32 * crate::PHYS_DT;
        true
    }

    /// The reaction this record named for the kind of blow that landed —
    /// its own state, its own length, its own sound. A record that names
    /// none for this kind (every other animal this repository has read)
    /// plays the plain `A_DOSTAL`. Entered at the blow, or at the end of
    /// the gesture the blow landed in — both from `hit_by_lion`, which
    /// says why.
    fn begin_reel(&mut self, blow: LionBlow) {
        let named = self.named_reactions.iter().find(|named_reaction| named_reaction.blow == blow).copied();
        self.hit_anim = named.map(|named_reaction| named_reaction.anim).or(self.hit_base);
        self.hit_len = named.map_or(self.hit_base_len, |named_reaction| named_reaction.duration);
        self.ask_hurt = match named {
            // The variant plays its record's sound, or none — a named
            // reaction is not answered with the plain one's word.
            Some(named_reaction) => named_reaction.ask,
            None => self.hit_base_ask,
        };
        self.phase = Phase::Hit;
        self.phase_seconds = self.hit_len;
    }

    /// True once, on the tick its blow goes out (the first tick of its own
    /// `ATC_ON`…`ATC_OFF` window as its art opens it — see `struck`). The
    /// caller need not be in reach: a blow that reaches nothing still
    /// happened, and a row named `…at` is the level's word for the attack,
    /// not for its result.
    /// The row of the level's sound list this animal asked for on this
    /// tick, from the state it is in — taken once, like the blow.
    pub fn just_asked(&mut self) -> Option<u32> {
        self.asked.take()
    }

    /// Whether the animal is inside the part of its own attack where the
    /// blow reaches. `attacking` only says its state is running: the
    /// wind-up and the pull-back are not where anything gets bitten.
    /// The bounds are its own record's — the `ATC_ON`…`ATC_OFF` rows its
    /// `A_ATAK` writes (`strike_rows`) — with the opening held back to
    /// the row its art reaches on (`art_opens`), and the shape of an
    /// attack (`STRIKE_START`) only answers for a state that arms nothing.
    pub fn striking(&self) -> bool {
        if !self.attacking || self.attack_len <= 0.0 {
            return false;
        }
        // A give-up's rows arm no reach. Its gesture still runs — the
        // art, the standing, the rows are the warning the owner asked to
        // read — but what meets him is the body, asked at
        // `bites_on_contact`, and not a blow measured past its picture
        // at rows 1…16 of eighteen. `is_a_giving_up_school` cites the
        // record those rows are and the order that overrode them.
        if self.gives_up {
            return false;
        }
        let into = self.attack_len - self.attack_timer;
        // The same window test the lion's own blow passes through —
        // this clock runs in seconds of the state, his in fixed
        // steps, and the bounds stay this record's (the named-scales
        // law: `docs/engine-conventions.md`, §The row clock has two
        // feeds).
        blow_is_out(into, &[self.strike_bounds()])
    }

    /// Where the blow of the gesture now running STANDS: the seconds since
    /// that gesture opened, the length of its rows, and the window its
    /// record arms. Only the measurement log asks it — the whole point is
    /// that a reader can put a `hits the lion` line against the state rows
    /// that own it and see the two agree (`docs/gameplay-mechanics.md`
    /// §Animals).
    pub(crate) fn blow_clock(&self) -> (f32, f32, (f32, f32)) {
        (self.attack_len - self.attack_timer, self.attack_len, self.strike_bounds())
    }

    /// The seconds of its own attack state when the blow is out: the
    /// window the record armed, with its opening never earlier than the
    /// row the animal's art reaches on. The close stays where the record
    /// wrote it — a pull-back is still touching what it bit.
    fn strike_bounds(&self) -> (f32, f32) {
        self.strike_at.unwrap_or((self.attack_len * self.props.strike_start, self.attack_len * self.props.strike_end))
    }

    /// Whether this body asks its price with a throw-back — the give-up
    /// school, whose touch takes energy and a window and moves nothing
    /// (`is_a_giving_up_school` carries the owner's order and the measured
    /// geometry behind it; `Lion::price_without_throw` is the form). Every
    /// other body's blow is a reaction, and a reaction throws.
    pub(crate) fn prices_without_a_throw(&self) -> bool {
        self.gives_up
    }

    /// Whether this animal's body IS the bite. Its record writes
    /// `damage=` — what a blow costs the lion — and gives it no attack
    /// state to spend it in: every `RYBA` of this level carries
    /// `A_RUN` and nothing else, so its authored 20 was loaded, kept,
    /// and never asked of anybody. ENGINE LAW, and a small one: the
    /// rows are what make a reach here (the strike window, the attack
    /// box), so an animal with no rows is met where it stands — his
    /// box against its body. His own grace after a hit
    /// (`Lion::hit_from`) is what stops one fish biting on every step
    /// he is touching it, and an animal he has just struck is in its
    /// `A_DOSTAL` or its `A_DEAD` and answers nothing.
    ///
    /// A give-up school joins that second clause by name, not by its
    /// rows: ENA.03's clams DO write an attack state, and the owner's
    /// order of 2026-12-14 is that "touching should be only way to get
    /// demage from that enemy" — so the price is asked at the meeting of
    /// the two models and `striking()` refuses the reach its rows name.
    /// The same grace and the same re-arm-at-the-end-of-the-touch law
    /// govern it, one rule with the fish.
    pub fn bites_on_contact(&self) -> bool {
        (self.atk_anim.is_none() || self.gives_up) && self.attack_damage() > 0.0
    }

    /// Whether the gesture it is in was opened at a lion this animal had
    /// to REACH, or on one whose body already stood in its picture — the
    /// question `picture_holds_him` asks on the tick the gesture opens.
    /// Where the answer is no, the body's hold is what that meeting is
    /// and its rows price nothing; `combat::answer_their_blows` keeps the
    /// law and the record it is asked at.
    pub(crate) fn blow_reached_him(&self) -> bool {
        self.bite_is_a_reach
    }

    /// Whether this animal's record answers being hit with its own
    /// death. Only the meet law asks it (see `from_placed`, and
    /// `combat`'s balloon meet); an animal that writes a reel keeps the
    /// reel, and one that writes neither is answered nothing.
    pub fn dies_when_met(&self) -> bool {
        self.dies_when_met
    }

    /// Whether this animal is the generator's one-way bird — the kind
    /// whose flow runs between the SCREEN's edges, and whose meet the
    /// balloon ends (`keep_the_flock_in_the_view`, the user, 2026-12-07).
    pub(crate) fn flies_the_screen(&self) -> bool {
        self.oneway_west
    }

    /// The bird's strip follows the view — WITHIN the strip its own record
    /// authored. Its west end is just past the view's left edge — where the
    /// bird disappears — and its east end the line it comes back in behind.
    /// The walk and the re-entry are then one law: the walk reaches the
    /// west end, the stream re-arms the bird at the east end after its
    /// wait, and the view says where those ends are. The bird's authored
    /// height and drive are kept.
    ///
    /// The answer is whether the VIEW owns this bird's sky at all. The
    /// authored strip outranks the view's sky, and it is what keeps the
    /// level's stages apart (`Creature::authored_bounds`, the user,
    /// 2026-12-07: "after crown before stage with colorfoul lava birds
    /// should stop appears"). Nothing was invented for that: the strip is
    /// `PTAKI.DES`'s own `x_start`/`x_end`, and the level's two west birds
    /// end theirs at x=12 250 — a little before its first crown at 12 760 —
    /// while its three east birds begin theirs at 16 200, past the lava.
    /// `false` says none of the authored strip meets this view: the bird
    /// keeps the strip its record drew, and the flock's stream has no bird
    /// to place. Only a bird with no strip of its own — a level's end
    /// guard — ever flies a sky the view alone drew.
    /// The framed world this bird lives in, so a drawn pass stays inside
    /// the level's own sky (`level_build::actors` asks it once, at the
    /// read, with the manifest's `world_size`).
    pub(crate) fn fly_within_the_levels_sky(&mut self, top: f32, bottom: f32) {
        self.flock_band = (top, bottom);
    }

    /// Send this bird's stream over ANOTHER of its flock's strips: the
    /// copies a strip runs carry the flock's models over every sky the
    /// level generated a flock for (2026-12-08, the twentieth word:
    /// "that model of bird not appears" — the record lists its models
    /// two-on-west, three-on-east, so a player who never crosses the
    /// arena never sees the eastern models at all). WHAT a strip runs is
    /// already this engine's share (`FLOCK_STREAM_SIZE`); which models
    /// carry it joins that share, cited against the per-member strip
    /// list it re-shuffles. The strip laws of 2026-12-07 stand untouched:
    /// no bird of a west stream crosses the crown line, and no east
    /// bird comes before the lava — only the sky is re-shared, never
    /// widened.
    pub(crate) fn fly_this_strip(&mut self, strip: (f32, f32)) {
        self.authored_bounds = Some(strip);
        self.bounds = strip;
    }

    /// The framed sky a drawn line must stay inside, whole-body: feet no
    /// lower than the buffer, head no higher than it (`flock_edge_buffer_-
    /// px`, the user, 2026-12-08: "there should be some buffer on bottom
    /// and on top of level without birds 40px"). A world of no frame is
    /// no bound.
    fn band_for_line(&self, buffer: f32) -> (f32, f32) {
        if self.flock_band.1 == f32::MAX {
            return (f32::MIN, f32::MAX);
        }
        (self.flock_band.0 + buffer + self.top_off, (self.flock_band.1 - buffer).max(self.flock_band.0))
    }

    pub(crate) fn fly_between(&mut self, mut west_end: f32, mut east_end: f32) -> bool {
        if let Some((from, to)) = self.authored_bounds.filter(|s| s.1 > s.0) {
            west_end = west_end.max(from);
            east_end = east_end.min(to);
            if east_end <= west_end {
                // None of this bird's authored strip is in the sky the view
                // is asking it to fly: its record keeps it, and it walks
                // the strip it was given instead of the stream's pass.
                self.bounds = (from, to);
                return false;
            }
        }
        self.bounds = (west_end, east_end);
        true
    }

    /// Whether this animal is one of the level's GENERATED flock birds —
    /// a placement under a `GEN…` block, which the flock's stream drives
    /// (`oneway_west`). Asked at the read, where the stream's size is
    /// settled (`level_build::actors`, `FLOCK_STREAM_SIZE`).
    pub(crate) fn is_a_generated_flock_bird(&self) -> bool {
        self.oneway_west
    }

    /// THE LEVEL'S OWN BIRD SITS ITS STONE. The level placed this bird
    /// itself — no generator authored a strip for it — and it placed it
    /// IN THE MIDDLE OF ITS VOLCANOES: `SEP_RAN,dummy,sep_old.mov,
    /// 14800,230` stands between the eruption columns, and the rock it
    /// sits is the one the level's OWN PICTURE draws at that column:
    /// `plan1.png` column 2 000 is a rock top and the face built from it
    /// stands at y=237, while the record's line builds feet at 295 — 58
    /// px inside its own rock (`level_build::seat_the_levels_own_bird`
    /// asks the picture, not the walking ground: the floor of the band is
    /// at 339, and sitting him there put him at the foot of the rock he
    /// is drawn on top of, which the user refused the next day: "siting
    /// sep model is to low should sit on rock not below", 2026-12-07).
    /// The tenth word's correction
    /// put the fight there (same day: "fight with sep should be in the
    /// middle of vulcans with lava"), superseding this sitting's sixth
    /// word, which had it flying the arena at the level's end
    /// ("yellow bird should appears at the end and it is boss shouldnt
    /// appears before") — the record's own post is its stage, and the
    /// record wins. This says the bird is the perched one and sets its
    /// feet on that line. It sits as the walk already knows the still
    /// sentry (SNAKE.MOV): no intent to reach, answering only what
    /// comes into its window — with its own record's `damage=` and touch
    /// answering, while the boss's deeper fight (`time=50`, its egg)
    /// stays the open work it is.
    pub(crate) fn sit_his_stone(&mut self, post: f32, surface_line: f32) {
        self.perched_on_stone = true;
        self.centre = post;
        self.foot_line = surface_line;
        self.spawn = (post, surface_line);
        self.speed_down = 0.0;
        self.speed_across = 0.0;
    }

    /// Say what ground his level laid under his stone, and how far that
    /// ground reaches. See the field's own words.
    /// Says him the ground his stage is fought over: the two ends of that
    /// polyline and its own line, `(west, line, east)`. The ends bound
    /// where he may go; the line is what the height he holds in the air is
    /// measured from.
    pub(crate) fn tell_of_his_stage_ground(&mut self, ground: (f32, f32, f32)) {
        self.stage_ground = Some(ground);
    }

    /// The ground his level laid under his stone, as `tell_of_his_stage_-
    /// ground` was told it: the two ends of that polyline. Asked at the
    /// load by the wall reading that keeps such a plate free
    /// (`Terrain::take_walls_inside_arenas`) — the same record the arena
    /// law brings his ride down onto (`lib::the_plate_the_levels_bird_-
    /// waits_on`).
    pub(crate) fn his_stage_ground(&self) -> Option<(f32, f32, f32)> {
        self.stage_ground
    }

    /// The post his level placed him at: the x its own placement names
    /// and the line he was seated on there (`sit_his_stone` keeps it; the
    /// tenth word's law cited there — "the record's own post is its
    /// stage, and the record wins"). Asked by the arena law, which reads
    /// the ground his stage is fought over off that post and not off
    /// wherever his own machine has since carried him (the user,
    /// 2026-12-10: "jumping, and looking up still works during boss
    /// fight").
    pub(crate) fn his_post(&self) -> (f32, f32) {
        self.spawn
    }

    /// Whether this animal is in the level at all, given how far the view
    /// has come: everything always is. This is where the sitting's sixth
    /// word held the level's own bird out before its end stage; the
    /// tenth word's correction ended that law (see `sit_his_stone`), and
    /// the one line every ask — the draw, the meets, the flow — still
    /// routes through stays, so a future reading that holds an animal out
    /// has exactly one place to say it.
    pub(crate) fn in_the_picture(&self, _view_left: f32) -> bool {
        true
    }

    /// Whether his body still stands inside what the player is shown:
    /// asked of the camera's own span, with his body's width, because a
    /// body whose centre has passed the line is off the screen. This is
    /// NOT `in_the_picture` — that one is the level's law of which
    /// animals exist in it at all, and since the tenth word on RAN.01 it
    /// holds nothing out. This is the picture's edge, asked once: when a
    /// bird's OWN record says it is leaving (`FightState`'s leaving
    /// states), that edge is where its `AC_TIME → A_DEAD` is answered
    /// (`lib`'s creature loop, the user's "vulture fly out", 2026-12-08).
    pub(crate) fn stands_in_the_view(&self, view_left: f32, view_right: f32) -> bool {
        self.centre + self.half_width >= view_left && self.centre - self.half_width <= view_right
    }

    /// Whether this animal is the level's own bird, sitting its stone in
    /// the middle of the level's volcanoes. Asked by the flock's stream
    /// (a bird on its stone is no obstacle of it) and named by the load's
    /// log, which has to answer where the level's yellow bird is.
    pub(crate) fn is_perched_on_stone(&self) -> bool {
        self.perched_on_stone
    }

    /// How tall this animal's own body is above its foot line — the
    /// bound on where a surface may count as ITS stone. The seat of the
    /// level's own bird is only taken where the rock stands within two of
    /// these heights of his post (`level_build::seat_the_levels_own_bird`
    /// ); a surface further away is the level's floor. RAN.01's volcano
    /// bird is 61 px tall above its feet, the rock at his column stands
    /// 58 px above them and the band's floor is 44 px below: the bound is
    /// what keeps a surface two bodies away from being chosen as his
    /// stone by nearness alone.
    pub(crate) fn height_above_foot(&self) -> f32 {
        self.top_off
    }

    /// THE reach at which a surface may be read as HIS — the stone he is
    /// seated on and the ground under it: two of his own heights. ONE
    /// NUMBER because two readers ask the same question of the same
    /// polyline: the load, which seats him and names the ground his stage
    /// is fought over (`level_build::seat_the_levels_own_bird`), and the
    /// running frame, which finds the arena that level's ride is brought
    /// down onto (`lib::the_plate_the_levels_bird_waits_on`). If those
    /// asks reached differently, a bird could hold stage bounds at the
    /// load and no arena in play, or the other way round. For the
    /// volcano bird that is 122 px — the rock 58 px above his feet and
    /// the band's floor 102 px below are both inside it; a surface
    /// further than that is the level's floor, not his ground.
    pub(crate) fn surface_search_reach(&self) -> f32 {
        self.height_above_foot() * 2.0
    }

    /// The flow's own re-entry: a sky bird whose `A_DEAD` rows have run
    /// is wound back to its fly state, given the life its record wrote,
    /// and set down at the line the flock comes in behind
    /// (`keep_the_flock_in_the_view`, the user, 2026-12-07). Its height
    /// is its own; the death's fall is not, so the body is put back at
    /// the height it was placed at.
    ///
    /// EVERYTHING THE LIFE IT SPENT CARRIED GOES WITH IT — including the
    /// memory of which blow reached it. `combat::BALLOON_MEET` is ONE id
    /// for every meeting with the whole balloon, and a struck creature
    /// remembers the id last spent; left alone, a bird ended once took the
    /// balloon for the rest of the level — its `damage=20` paid, its body
    /// flown straight through his, its `AC_ENEMY → A_DEAD` never asked
    /// again. Measured on `ran-01-sky`: 10 birds ended in the first 1 200
    /// px, then 67 meets that ended nothing (the user, 2026-12-08: "birds
    /// not die with animation after hit", with `gptak_ra_uj03`/`_uj014`/
    /// `_drugi04` attached — the death art this level cooks and this
    /// engine had stopped playing). A bird sent in again carries its
    /// record's life again, so its record's answer is askable again; the
    /// window was already re-armed here, and the budget is that reset's
    /// other half.
    pub(crate) fn come_back_into_the_flock(&mut self, arm_line: f32) {
        self.phase = Phase::Alive;
        self.phase_seconds = 0.0;
        self.hp = self.authored_hp;
        self.hit_budget.rearm();
        self.hit_cd = 0.0;
        self.pending_hit = None;
        self.attacking = false;
        self.attack_timer = 0.0;
        self.left_ground = None;
        self.entry = 0;
        self.centre = arm_line;
        self.foot_line = self.spawn.1;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
        self.dir = -1.0;
        self.facing = Facing::Left;
    }

    // WHAT ANIMAL'S BODY THE LION IS HELD OFF BY IS THE RECORD'S, WHOLE:
    // there is no `is_body` here any more. The question is answered at the
    // meeting from the live state's own `SOLID`-family word
    // (`combat::push_lion_off_bodies` reads it through `solid_word`):
    // `SOLID` holds, `SEMI_SOLID` gives way, and no word is no body at all
    // — the owner's "hurts, doesn't hold" of 2026-12-13, which is what he
    // had already asked of these families on 2026-12-02 ("SEP and SEP2
    // models are permeable") — EXCEPT to a lion in the swim medium his own
    // rows author, where every living animal answers the giving-way half
    // (his "enemies should be blocking, not penetrable, same like in
    // zarias level" of 2026-12-14, the law at `push_lion_off_bodies`).
    // The engine's own default that used to answer
    // here — any animal with rows to bite with is a giving-way body — is
    // retired with its measurement kept at `docs/gameplay-mechanics.md`
    // §Walls and SOLID and at `combat::tests::a_lion_walks_through_the_
    // bird_the_owner_called_permeable`.

    /// Whether THIS attack (this contact, for a touch-biter) has
    /// already spent its one blow on the lion. The mirror of
    /// `hit_by_lion`'s per-swing budget — one started attack lands one
    /// hit, both directions of a hit — and it is what his grace alone
    /// could not be: a strike window outlasting his reaction
    /// re-landed the SAME attack on him (the user, 2026-11-30:
    /// "spiders and sep can do double hit"). Consumed by the aim that
    /// reaches him, whether or not his body was there to take it: a
    /// reach swallowed whole by his grace is spent on the grace, so one
    /// attack does not bite him again the moment the window closes (the
    /// user, 2026-12-02, on a lion still blinking being hit and thrown
    /// again — `combat::step_fight`).
    pub fn lion_bitten(&self) -> bool {
        !self.lion_blow.open(self.gesture)
    }

    /// The blow landed: this gesture is spent.
    pub fn note_lion_bite(&mut self) {
        self.lion_blow.spend(self.gesture);
    }

    /// A touch-biter's attack is the touching: its blow is armed again
    /// when the touch ENDS, so staying pressed on the lion cannot
    /// drain him one grace per blink. A row-armed animal's window is
    /// its own attack state and re-arms at its start, never mid-way.
    pub fn open_touch_window(&mut self) {
        self.lion_blow.rearm();
    }

    /// Whether this body is showing its struck look: the whole window a
    /// landed blow reads as on screen — the reaction's art for its own
    /// rows, or the engine's grace after it. The caller shows all of it
    /// as a blink, the same answer the lion's hurt window gets, so the
    /// player can see that a hit landed. What keeps the NEXT blow off is
    /// the narrower thing: `hurt_window` (`hit_by_lion` says which half
    /// is which).
    pub fn blinking(&self) -> bool {
        // A body already playing its `A_DEAD` is not asked to blink on
        // top of it: the dying art IS the answer to the blow, and the
        // player asked for nothing over it (the user, 2026-12-01:
        // "death animation should cancel blinking in context of
        // creatures"). The window itself keeps running — `hit_cd` — so
        // nothing else is asked of a body that is going out of the game.
        //
        // Nor is a give-up asked to blink at all: the reel this family
        // plays is a flag held out, not a wound, and the owner refused
        // the flicker over it by name (2026-12-14, cited at
        // `is_a_giving_up_school`). Its grace window keeps running all
        // the same — what is turned off here is the picture, never the
        // law.
        if self.gives_up {
            return false;
        }
        self.phase != Phase::Dying && (self.phase == Phase::Hit || self.hit_cd > 0.0)
    }

    /// Seconds left of the immunity its last blow armed — the engine's
    /// grace, the same floor the lion's body keeps (`hit_by_lion`). The
    /// level's bite loop asks it, so an animal that was just struck
    /// answers nothing yet.
    pub fn hurt_window(&self) -> f32 {
        self.hit_cd
    }

    /// Whether this animal is in a state that can put a blow on the lion
    /// now: it is itself — not reeling, not dying — and either its own
    /// gesture is already running or no blow has just landed on it. The
    /// blink after a hit means nobody is home to bite; a gesture that was
    /// already under way still bites, because the gesture the animal is in
    /// is its own (`hit_by_lion`, 2026-12-05).
    pub fn may_bite_now(&self) -> bool {
        self.phase == Phase::Alive && (self.attacking || self.hit_cd <= 0.0) && self.attack_damage() > 0.0
    }

    /// True once the authored death state has played out AND the body has
    /// nothing left to do with it: the caller hides the placement and
    /// drops the body. An animal whose death is a hold (`death_holds`)
    /// never finishes: its own record says the state waits on a condition
    /// that never fires, so the body stays where it stopped and the level
    /// answers with something else — see `main.rs`, the lion's authored
    /// departure.
    ///
    /// A body still in the air is not done with. ENGINE LAW: the state's
    /// clock ends the dying ART and gravity ends the falling BODY — they
    /// are not the same clock and for the level's bird they are far
    /// apart: its 14 rows of `sep_death` at the ÷4 row clock are 1.6 s,
    /// and its perch stands over 160 px above the path under it, which
    /// takes two seconds to reach. Taking the shorter of the two is what
    /// made a defeated bird vanish in mid-air with most of its parachute
    /// animation unplayed — and its own last row says `GOTO_REL -3`, so
    /// the art does not run out at all: the bird goes on swaying under
    /// the parachute until the ground or `left_the_level` ends the body.
    pub fn dying_finished(&self) -> bool {
        self.phase == Phase::Dying
            && self.phase_seconds <= 0.0
            && !self.death_holds
            // …and the body came down: a script that grounds nothing keeps
            // its authored height and is never in the air, and one that
            // does is only done when the ground has it back.
            && (self.gravity <= 0.0 || self.grounding.is_some())
    }

    /// True once the body is below the bottom edge of the map: the level
    /// has no place left to draw it. An animal that is still walking is
    /// sent back to its post instead (`Creature::step`) — falling into a
    /// pit is a hazard for the living, and the level's answer to one is
    /// to put the animal back where it belongs. A body that is already
    /// dying has no post: the player watched it go, and that is the end
    /// of it. ENGINE LAW, and the bird is the case the level actually
    /// shows — its perch has a gap in it, and its `A_DEAD` art is the
    /// animal under a parachute.
    pub fn left_the_level(&self, world_height: f32) -> bool {
        self.phase != Phase::Alive && self.foot_line > world_height
    }

    /// Whether this body's own death took it off the ground it stood on —
    /// so a caller can say which deaths ended somewhere else than where
    /// the animal was beaten.
    pub fn death_left_the_ground(&self) -> bool {
        self.left_ground.is_some()
    }

    /// Whether this animal's authored death is a HOLD rather than an
    /// animation: its `A_DEAD` waits on `K_NEVER`, a condition that
    /// never fires, and writes no rows of dying art of its own. `SEP`
    /// is the ordinary case — 13 rows of `sep_death`, no gate; `SEP2`,
    /// the level's last one, is the other — one frame of its own
    /// `sep_move` behind that gate. The difference is in the shipped
    /// data, not in this engine's reading of it.
    pub fn death_holds(&self) -> bool {
        self.death_holds
    }

    /// Whether this animal's own death is the level's end: its authored
    /// `A_DEAD` writes `GEN AC_XCHG_LEVEL` on one of its rows, the
    /// level's word that beating this animal CHANGES the level —
    /// ZARIA.02's crocodile, the last row after its dying art and its
    /// long hold (the census, docs/roadmap/v0.3-0.9.md §CENSUS,
    /// ZARIA.02, 2026-12-03). The word is the level's, carried by the
    /// cook verbatim (`ObjectAnim::signals`); answering it is the
    /// game's (`world::level_change_asked`).
    pub fn death_asks_level_change(&self) -> bool {
        self.death_level_change
    }

    /// Advance playback for one rendered frame (the draw path resolves
    /// the entry with `current_frame`). BY_X states are fed by the px
    /// travelled since the last call — `obj_walk`'s distance law, which
    /// keeps strides synced at any speed and freezes the pose at rest;
    /// time-fed states play on the real clock.
    pub fn advance_playback(&mut self, object: &PlacedObject, dt: f32) {
        // A bird whose own record writes a stage is fed by that stage's
        // cycle, on the simulation clock (`creatures::fight::StagePicture`
        // — the word and the record it cites are there). One animal, one
        // clock: the animator stands down while his machine runs.
        if self.stage_pictures_himself(object) {
            return;
        }
        let anim_i = self.active_anim();
        let anim = &object.anims[anim_i];
        let feed = if anim.by_x {
            std::mem::take(&mut self.moved) / 1000.0
        } else {
            // All time-fed object rows — water life included — ride the
            // original engine's row clock (authored durations are
            // multiples of its 100-unit tick; see `TIME_FEED_SCALE`).
            // The loops' authored trailing `0,4400`-style rest rows
            // (preserved as NO_ART holds) set the pause between cycles.
            dt * TIME_FEED_SCALE
        };
        let timeline = timeline_of(anim);
        // The rows this state repeats are the objects' span law,
        // named where that law lives (`rows::span_loop`; the law:
        // `docs/engine-conventions.md`, §Loop words).
        let cycles = rows::span_loop(&timeline);
        self.animator.set_timeline(&timeline, cycles);
        let before = self.entry;
        self.entry = self.animator.advance_entry(feed);
        // THE WORD THIS ROW ASKS. An animal's ordinary states name samples of
        // the level's list exactly as its attack, hurt and death states do.
        // RAN.01's flock writes `sample=1` on row 1 of `[A_RUN]` (`ptactwo.wav`,
        // the birds); the same shape is in every other bundle staged here — a
        // frog's `[A_RUN]` rows 6 and 20 (`KZABA`, kara-07), a seagull's
        // `[A_RUN]` row 0 (`KOTWICA`, ena-03), a cobra's and a gorilla's
        // `[A_RUN]` (`KOBRA`, kadmar-07; `GORYL`, tunga2-12), a crocodile's
        // `[A_RUN]` row 0 (`CROCODIL`, zaria-02). Those three event states are
        // already asked at their events (`sound_of_the_running_state`, `ask_at`,
        // `ask_at_strike`) and stay there, so nothing is asked twice; what was
        // never asked at all is a word written on a row of a state that simply
        // RUNS. This IS that state's row clock, so the word belongs here. It
        // lands in `row_word` and not in the event slot `asked`, and is drained
        // once per tick by `combat::answer_the_animals_rows` into
        // `Sound::play_row_word`; why the two slots are separate is stated at
        // [`Creature::just_asked_row_word`]. ONE MOVEMENT, the second word about
        // this sky (2026-12-10: "mayby better sync sounds with animation of
        // attack"): when the word this row asks IS this animal's call and its
        // record arms a blow, the row does not ask it — `Creature::call_to_ask`
        // asks that one word at the strike instead, where the art and the blow
        // open together. The record asked it on a row of `[A_RUN]`, and the row
        // is named at the place that overrides it, `state_reads`. Every other
        // state's word — RAN.01's own bird asks his take-off on
        // `[A_START_FLY]` and his `[A_FLY_R1]` word on its own rows — keeps
        // asking at its own row, where it is written.
        let its_call_rides_its_blow = self.call_at.is_some() && self.call_word.is_some() && anim_i == self.run_anim;
        if !its_call_rides_its_blow
            && self.entry != before
            && self.owned_state_running() == u8::MAX
            && let Some(sample) = rows::the_sample_this_row_asks(anim, self.entry)
        {
            self.row_word = Some(sample);
        }
    }

    /// What to draw right now: (anim index, frame index, mirror flag).
    /// The authored `-n` sign marks art for the natural left-facing
    /// pose: face left and it draws unflipped, face right flips it.
    pub fn current_frame(&self, object: &PlacedObject) -> (usize, usize, bool) {
        let anim_i = self.active_anim();
        // A stage draws its own cycle, and the mirror is the row's: his
        // frames carry the turn, so nothing here flips them toward the
        // lion (`creature::fight::StagePicture`; the forty-third word,
        // 2026-12-09: "direcion of boss is not synced with animation").
        if let Some((frame, mirrored)) = self.his_stages_picture(object) {
            return (anim_i, frame, mirrored);
        }
        let anim = &object.anims[anim_i];
        // The row → picture resolve is the component's (clamp the
        // cursor, hold the picture across `NO_ART` pacing rows).
        let (frame, authored_mirror) = playback::held_frame(anim, self.entry);
        // Swimmer art is drawn exactly as authored: the loop turns
        // the fish itself; there is no travel direction to sync to.
        let mirrored = !self.swimmer && playback::draw_mirror(authored_mirror, self.facing == Facing::Right);
        (anim_i, frame, mirrored)
    }

    /// THE PICTURE ITS ROWS REACHED, mirrored as the ROW authored it and not
    /// as its body travels. This is for a placement the level hung on one of
    /// its drifting planes: its frames are still the ones its record's
    /// timeline writes — that is what a timeline IS — but the picture never
    /// moves, so there is no travel direction for it to be drawn facing, and
    /// the row's own mirror flag is the only mirror the record wrote.
    /// (`present::plane_object_sprite`; the user, 2026-12-10: "clouds should
    /// be animated".)
    pub(crate) fn its_rows_picture(&self, object: &PlacedObject) -> (usize, usize, bool) {
        let anim_i = self.active_anim();
        let anim = &object.anims[anim_i];
        let (frame, authored_mirror) = playback::held_frame(anim, self.entry);
        (anim_i, frame, authored_mirror)
    }

    /// The word this animal's current state asks on one of its rows — the
    /// level's bird rising, a take-off — taken once by the fight pass. An
    /// animal's CALL usually does NOT come this way: its word is asked at its
    /// own blow (`call_to_ask`), and the row that wrote it is held back
    /// (`advance_playback`); a record with no strike to catch asks it here,
    /// which is that law's own fallback.
    /// Kept apart from [`Creature::just_asked`] on purpose: that slot is what
    /// an animal's attack, hurt and death states say about an EVENT, and one
    /// event is one voice; this slot is a word about a STATE the level places
    /// many times. What to DO with the ask is the pass's law, and since the
    /// word about this sky (2026-12-10) that law is not the placed-chain law:
    /// a PLACED chain's word (volcano, thunder) stays one voice per sample,
    /// while an ANIMAL'S call is its own voice at its own gaps
    /// ([`Creature::ready_to_call`], [`Sound::play_row_word_voice`]) —
    /// `docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS OWN VOICE.
    pub(crate) fn just_asked_row_word(&mut self) -> Option<u32> {
        self.row_word.take()
    }

    /// Ages this animal's call clock by one fixed step, run by the same pass
    /// that drains its word. Off-picture animals age too: the bird that flies
    /// in is ready, which is what makes a flock announce its arrival.
    pub(crate) fn age_the_call_clock(&mut self, dt: f32) {
        self.call_gap_left = (self.call_gap_left - dt).max(0.0);
    }

    /// Whether this animal may start its own call this moment: its gap is up.
    pub(crate) fn ready_to_call(&self) -> bool {
        self.call_gap_left <= 0.0
    }

    /// THE CALL THIS ANIMAL IS ASKING NOW, if it is asking one: at the second
    /// in its own attack when the blow goes out — the same second the art and
    /// the hit open (`strike_rows`) — never at the wind-up. The user asked for
    /// this plainly (2026-12-10: "mayby better sync sounds with animation of
    /// attack"), and it is the ruling this engine already applies to an
    /// attack's own word: `ask_at_strike`, from the ear's report of 2026-11-30
    /// that a sound leading the animation reads as a desync. RAN.01's flock is
    /// the class this reaches: `[A_ATAK]` writes no word of its own — 14 rows,
    /// its blow armed, its `contact` set, and silent — while `[A_RUN]` row 1
    /// asks the level's bird call on a cycle that has no action in it at all.
    /// The record's ask is cited here, not dropped: the WORD and the level's
    /// list row stay the record's, only the moment moves to the thing the
    /// animal is doing. An animal the record gives no strike to catch asks at
    /// the row its record names, which is `ask_at_strike`'s own fallback; and
    /// one blow asks its call at most once. A word another of its states asks
    /// on its own rows — a take-off, a fly-around — is not its call and keeps
    /// its own moment (`state_reads`, `advance_playback`).
    pub(crate) fn call_to_ask(&mut self) -> Option<u32> {
        let at_its_blow = match (self.call_word, self.call_at) {
            (Some(word), Some(at))
                if self.attacking && !self.call_asked_this_attack && self.elapsed_in_state(0) >= at =>
            {
                self.call_asked_this_attack = true;
                Some(word)
            }
            // No call of its own, or no strike to catch it: the row clock the
            // record wrote IS the moment, exactly as `ask_at_strike` falls back.
            _ => None,
        };
        at_its_blow.or_else(|| self.just_asked_row_word())
    }

    /// Whether this animal's call is an EVENT — asked at a blow of its own —
    /// rather than a word a running state's rows keep asking. That is the whole
    /// difference in what the fight pass does with the ask: an event needs no
    /// gap of its own (the record's attack cadence and the voice cap are its
    /// floor, at the user's word of 2026-12-10, "every bite asks; only the
    /// cap"), while the row-asked class is what the per-animal gap
    /// ([`Creature::called_now`]) was written for.
    pub(crate) fn call_is_an_event(&self) -> bool {
        self.call_at.is_some()
    }

    /// HOW MUCH of the row this animal's call is, and from where: seconds of
    /// the sample, `(from, until)`. The length is its own attack — the record's
    /// `[A_ATAK]` rows, first to last (`the_call_it_carries`) — PLUS the re-arm
    /// interval that follows it, `attack_cooldown`, the same clock the animal's
    /// own body waits before it may strike again (`run_attack_gesture`). So the
    /// sound starts with the animation the player sees and goes on past it for
    /// exactly as long as that bird could attack again — the fourth word's first
    /// point (2026-12-10: "bird sound starts at attack and is continued bit
    /// longer after that"), after the two before it ("mayby better sync sounds
    /// with animation of attack", "currently sounds like long loop after first
    /// attack"): the flock's row is ONE 10.75 s chorus for the level's whole
    /// flock, while its entire flock encounter runs 13.0 s and its longest attack
    /// is 1.23 s of rows. No invented number: the tail is the engine's own
    /// shipped re-arm, and a window that reaches the row's end stops there.
    ///
    /// The place in the recording is the animal's own and is drawn ONCE, from
    /// the run's seeded [`CallDraw`], then held: four birds of one record
    /// answering one meeting sound like four birds, not one bird four times.
    /// `row_seconds` is what the row actually holds ([`Sound::row_seconds`]);
    /// when that is shorter than the window the whole row is the call, and
    /// nothing is stretched or invented. `None` for the class with no attack to
    /// ride — that one asks the whole row, as written.
    pub(crate) fn call_window(&mut self, row_seconds: f32, draw: &mut CallDraw) -> Option<(f32, f32)> {
        let whole = (self.call_span? + self.props.attack_cooldown).min(row_seconds);
        let room = (row_seconds - whole).max(0.0);
        let from = match self.call_offset {
            Some(at) => at.min(room),
            None => {
                let at = draw.unit() * room;
                self.call_offset = Some(at);
                at
            }
        };
        Some((from, from + whole))
    }

    /// This animal holds the call of this row now, and every other animal of it
    /// does not: asked after the mixer started or carried the voice
    /// (`combat::answer_the_animals_rows`).
    pub(crate) fn take_the_call(&mut self, row: u32) {
        self.call_held = Some(row);
    }

    /// Lets go of the hold on a row's call — another animal carries it now.
    pub(crate) fn drop_the_call_of(&mut self, row: u32) {
        if self.call_held == Some(row) {
            self.call_held = None;
        }
    }

    /// THE CALL A DYING ANIMAL TAKES WITH IT: the row whose call this animal
    /// holds when its own death rows are running, and `None` for one that is
    /// standing or that no longer holds what another animal's bite carries. This
    /// is the whole of the fourth word's third point; the fight asks it every
    /// tick and what it answers is the end of a voice ([`Sound::end_row_word`]).
    pub(crate) fn the_call_a_dying_animal_takes_with_it(&mut self) -> Option<u32> {
        (self.phase == Phase::Dying).then(|| self.call_held.take()).flatten()
    }

    /// This animal's call started: its next gap is drawn between
    /// [`ANIMAL_CALL_GAP_SECONDS`] and that plus [`ANIMAL_CALL_GAP_RAND_SECONDS`],
    /// from the run's own [`CallDraw`] — the user's "Sparingly" (2026-12-10),
    /// why the record's own ask says nothing about silence
    /// ([`ANIMAL_CALL_GAP_SECONDS`]). Asked only of the class that keeps asking
    /// at its rows (`call_is_an_event`): a call asked at a blow needs no gap.
    pub(crate) fn called_now(&mut self, props: &Tunables, draw: &mut CallDraw) {
        self.call_gap_left = props.animal_call_gap_seconds + draw.unit() * props.animal_call_gap_rand_seconds;
    }

    /// One fixed physics tick, same cadence and terrain laws as the
    /// lion (`physics-tuning`: only ever called with the fixed dt).
    /// `stance` says how the lion's body is committed this tick — on his
    /// feet, off the ground with a hand on a rung, or in his arc. What
    /// each case is worth to an animal is the law in `gesture_is_asked`.
    // One animal's physics tick: aggro, walk, strike window, bite,
    // immunity and the end, all on the same clock and the same terrain
    // laws as the lion (docs/gameplay-mechanics.md, "Animals — the strike
    // window, the bite, the immunity, the aggro, the end"). The tick is
    // the parts in that order; each part is the law it names.
    pub fn step(&mut self, dt: f32, terrain: &Terrain, lion: (f32, f32), stance: LionStance, world_height: f32) {
        self.return_to_post(world_height);
        self.run_clocks(dt);

        // The bird whose own record writes a fight runs that machine
        // and nothing else — the record's states carry his body, his
        // physics and his endings, so there is no patrol, no notice and
        // no gesture of the walking class to run beside him.
        if self.step_fight(dt, lion) {
            return;
        }

        // Notice: the authored `scope=` box — and, for an animal the
        // level gave a thrown body to, the lion on the far side of a
        // clear line (see `noticed_the_lion`, ENGINE LAW).
        let noticed = self.noticed_the_lion(lion, terrain);
        self.run_attack_gesture(dt, terrain, lion, stance, noticed);

        // What the animal SOUNDS like is its state's own word, asked at
        // the state's own row, on the clock that state's art plays at
        // (see `sound_of_the_running_state`).
        self.sound_of_the_running_state();

        // And the words the SAME rows write to the game — the level
        // signalling from inside the animation (see
        // `words_of_the_running_state`); the caller answers them by name.
        self.words_of_the_running_state();

        // Intent and travel along the authored bounds (see
        // `walk_the_authored_path`), then the fall the script's `G`
        // asks for (see `fall_or_stand`).
        self.walk_the_authored_path(dt, lion, noticed);
        self.fall_or_stand(dt, terrain);
    }

    /// A creature that fell into a pit returns to its post — a body
    /// that is already dying has no post, and is left to fall away
    /// (`left_the_level`).
    fn return_to_post(&mut self, world_height: f32) {
        if self.phase == Phase::Alive && self.foot_line > world_height + self.props.pit_respawn_margin {
            self.centre = self.spawn.0;
            self.foot_line = self.spawn.1;
            self.speed_across = 0.0;
            self.speed_down = 0.0;
            self.grounding = None;
        }
    }

    /// The creature's own clocks, all on the tick. The window a landed
    /// blow armed falls on the same wall clock the reaction's art plays
    /// at: the blink and the immunity are one window and end with the
    /// animation (see `blinking`). Hit and dying are the creature's own
    /// authored states, run on the same row clock their art plays at;
    /// they own the body for their length — no patrol, no notice, no
    /// new attack.
    fn run_clocks(&mut self, dt: f32) {
        self.cooldown = (self.cooldown - dt).max(0.0);
        self.hit_cd = (self.hit_cd - dt).max(0.0);
        if self.phase != Phase::Alive {
            self.phase_seconds -= dt;
            if self.phase == Phase::Hit && self.phase_seconds <= 0.0 {
                self.phase = Phase::Alive;
            }
        }
    }

    /// Does this animal notice the lion: the authored `scope=` box —
    /// and, for an animal the level gave a thrown body to, the lion on
    /// the far side of a clear line. ENGINE LAW, and the level is why:
    /// both its birds stand on a ledge that runs OVER the path below
    /// them, so a lion walking that path under the ledge is something a
    /// bird on the ledge has no way to answer — not with its body, not
    /// with what it carries — and an animal that can only watch him walk
    /// by is not aggro, it is scenery. The line is asked of a thrower
    /// only: `scope=` remains the whole answer for an animal whose
    /// weapon is its body, which is what the authored rows are for.
    /// What the box decides is BOTH things the level's animals do with
    /// what they see — walking toward it (`walk_the_authored_path`) and
    /// committing to the gesture (`run_attack_gesture`, the notice-range
    /// ask): one answer for one box, so an animal never watches at a
    /// range it will not answer.
    fn noticed_the_lion(&self, lion: (f32, f32), terrain: &Terrain) -> bool {
        self.scope.0 > 0.0
            && (lion.0 - self.centre).abs() < self.scope.0
            && (lion.1 - self.foot_line).abs() < self.scope.1
            && (!self.ammo || !terrain.line_crosses_ground(self.throwing_hand(), lion_aim(lion)))
    }

    /// What asks this animal's attack gesture, its three ranges in one
    /// named part: its own body, its throw, or the notice range its own
    /// record writes along the ground it shares with the lion.
    ///
    /// THE NOTICE-RANGE ASK is the third of those (the user,
    /// 2026-12-04: "sep should attack when lion is on same platform,
    /// like on zaria 1"; "snake not attacking lion on ground").
    /// `scope=` is what an animal CHASES (see the note on
    /// `noticed_the_lion`), and the animals whose records write
    /// `F=0,0 T=0,0` — the still sentries, SNAKE.MOV among them — can
    /// never close a distance themselves, so read as only a head-turn
    /// that box leaves a sentry which claims to see 100 px biting
    /// nothing but what walks into its body. Playability outranks the
    /// literal reading: the notice box asks the gesture, for an animal
    /// whose weapon is its body and along the ground it shares with him
    /// — `notice_range_covers` keeps the ask inside the heights where a
    /// blow of its own could land. WHAT THE BLOW REACHES is untouched:
    /// the box it is measured in is still `attack_box`, so a gesture
    /// begun at the edge of the notice range is a wind-up the player can
    /// walk out of, and the bite lands where he walks in. A thrower
    /// keeps its own wider law (a clear line and a lion who STANDS at
    /// the end of it, `throw_reach_covers`), which already reaches
    /// further than any `scope=` in this game.
    ///
    /// And a lion HANGING FROM A RUNG is nothing to attack (the user,
    /// 2026-12-04: "sep attacking when lion is on ladder but
    /// shouldnt"). `Lion` keeps no `grounding` and no footing while a
    /// hand is on a rung: he holds himself off the level's ground, out
    /// of the band its walkers and sentries were written for, and no
    /// record gives an animal a word for striking a body up there. So
    /// the stance ask refuses this one case and ONLY this one: a lion on
    /// his feet and a lion in his jump arc are answered exactly as they
    /// have been since the strike window was written — `throw_reach_
    /// covers` keeps its own standing law and a bite still answers a
    /// body in the air, both of which are this engine's settled play
    /// (docs/gameplay-mechanics.md, and the 2026-11-30 word on the
    /// throw). Widening it further would quietly make a jump an escape
    /// from every animal in the game, and no report asked for that.
    ///
    /// The ask is what is refused, never a blow already under way: a
    /// running gesture is still measured in its own strike window
    /// against the lion's picture box, so an animal that began before he
    /// reached for the rung still lands it.
    fn gesture_is_asked(&self, terrain: &Terrain, lion: (f32, f32), stance: LionStance, noticed: bool) -> bool {
        !matches!(stance, LionStance::Hanging)
            && (self.reach_covers(lion)
                || self.throw_reach_covers(terrain, lion, stance)
                || (noticed && !self.ammo && self.notice_range_covers(lion)))
    }

    /// The attack gesture on the tick: a running one holds the aim it
    /// began with and spends itself, and a new one opens on the animal's
    /// own reach or on the range its own record says it watches (see the
    /// notice-law clause below). WHERE an animal's attack IS its bite: the
    /// first tick of the `ATC_ON`…`ATC_OFF` window its own record arms,
    /// opened no earlier than the row its art reaches on — and not the
    /// wind-up that leads to it. This is the window damage is spent
    /// inside, and the lion's blade is taken at the same point
    /// (`Lion::fight_hit_open`).
    fn run_attack_gesture(&mut self, dt: f32, terrain: &Terrain, lion: (f32, f32), stance: LionStance, noticed: bool) {
        if self.attacking {
            // The aim a gesture was begun with is the aim it is let go
            // with — a throw included. It was the law for a bite (the
            // rows of a BITE hold the aim they started with: a body
            // cannot turn mid-swing) and it is the law for a throw now,
            // because a player who saw the wind-up begin is playing that
            // gesture, not one whose target is chosen when the hand
            // opens: the aim is taken when the attack STARTS, and the
            // lion's chance is the flight (the user, 2026-11-30:
            // "targeting for distance attack should be done on begining
            // of animation, not same way like mlee attacks"). Nothing
            // here re-aims: while the state runs `dir` is 0, so no other
            // law turns this animal either.
            self.attack_timer -= dt;
            if self.attack_timer <= 0.0 {
                // (The orzel's hunt re-asked these rows down its dive
                // until the twenty-fifth word's sheets settled the
                // picture: its animation is TWO PHASES of `A_RUN` and
                // `A_RUN1`, never `A_ATAK`. No cycle clause here now —
                // a gesture ends at its rows, for every animal.)
                self.attacking = false;
                self.cooldown = self.props.attack_cooldown;
                // A blow that landed DURING this gesture was paid for when
                // it landed and left its reaction waiting (`hit_by_lion`,
                // 2026-12-05). The gesture is done: now the animal plays
                // the reaction its record named, at the rows it wrote.
                if let Some(blow) = self.pending_hit.take() {
                    self.begin_reel(blow);
                }
            }
        } else if self.phase == Phase::Alive
            && self.atk_anim.is_some()
            && self.cooldown <= 0.0
            // THE EAGLE'S ANIMATION IS ITS PASS, not a body ask: the
            // twenty-fifth word's two phases — the angled `A_RUN` of
            // the diagonal, the straight `A_RUN1` of the level — wear
            // no `A_ATAK`. The notice ask below would open one mid-air
            // — the 150 px `attack_dist=` every member of `ptaki.des`
            // writes reaches the balloon long before the levelled pass
            // crosses it — and that mid-air stand WAS the strange
            // behaviour the twenty-first word reported.
            && !self.eagle_hunt
            && self.gesture_is_asked(terrain, lion, stance, noticed)
        {
            // An attack is aimed at the creature it attacks. ENGINE LAW:
            // the ask and the blow are two ranges — `scope=` can open a
            // gesture at a body the blow cannot touch, and a body inside
            // the blow may be outside the notice box, so an animal can
            // strike at
            // a lion it has not noticed, and then it would play its rows
            // the way it happened to be walking, away from the blow it is
            // landing. So the first row of its own attack state turns it
            // to face the lion, and the rows hold that aim: while the
            // state runs `dir` is 0, so nothing else turns it again. This
            // is the same answer the engine already gives the catapult:
            // `Lion::launch` turns him toward what throws him.
            self.facing = if lion.0 < self.centre { Facing::Left } else { Facing::Right };
            // What the gesture is aimed with: its own body when the lion
            // stands where the body reaches, the thing it carries when he
            // does not. One throw per gesture, and the throw is asked of
            // only an attack aimed away from the body — the animal a lion
            // is standing next to bites him, it does not throw at him.
            let (from, to) = self.strike_bounds();
            // THE BLOW HAS TO REACH HIM: was there anything to reach? The
            // same two points the reach ask uses, against the picture the
            // blow is asked in. Where his body already stands in that
            // picture, the meeting is a body — and in his water every
            // living animal's body already holds him, so the rows this
            // animal goes on to play are the warning and not a second
            // payment (`docs/gameplay-mechanics.md` §Animals; `combat`'s
            // bite loop is what refuses the price, and it refuses it only
            // where the hold runs).
            self.bite_is_a_reach = !self.picture_holds_him(lion);
            self.attacking = true;
            // A new attack may ask its call once — at its own strike, which
            // this second opens fresh ([`Creature::call_to_ask`]).
            self.call_asked_this_attack = false;
            // A new attack is a new blow asked: whatever the last one
            // did to the lion is spent with it, and this gesture's
            // budget starts open because its count is new (see
            // `lion_bitten`).
            self.gesture += 1;
            self.attack_timer = self.attack_len;
            self.throwing = self.ammo && !self.reach_covers(lion);
            self.threw = false;
            self.aim_at = lion_aim(lion);
            log::debug!(
                "actor {} starts its attack at the lion {} px to its {}: \
                 {:.2} s of rows, its bite out at {:.2}..{:.2} ({}){}{}",
                self.src_index,
                (lion.0 - self.centre).abs().round() as i32,
                if self.facing == Facing::Left { "left" } else { "right" },
                self.attack_len,
                from,
                to,
                if self.strike_at.is_some() {
                    "its own ATC_ON…ATC_OFF rows, opened on the row its \
                     art reaches on"
                } else {
                    "no rows armed: this engine's shape of a strike"
                },
                if self.throwing { ", and the body it carries goes with it" } else { "" },
                if self.bite_is_a_reach {
                    ""
                } else {
                    ", and his body already stands in its picture: this gesture has nothing to reach"
                }
            );
        }
    }

    /// Ask the running state's own sound row, once. The word is the
    /// state's own, asked at the state's own row, on the clock that
    /// state's art plays at — with ONE exception: an ATTACK word written
    /// before its own `ATC_ON` is caught up to that row
    /// (`ask_at_strike`), so the hiss rides the blow, not the wind-up.
    /// That is the ear's ruling of 2026-11-30 — `PAJAKZ.MOV`'s word on
    /// its first row with the bite armed at row 6 reads as a desync,
    /// and playability outranks the record. Hurt and death are
    /// reactions, and they are heard exactly where written: `NOS.MOV`'s
    /// bellows on the first row of `[A_DOSTAL]` IS the tick the blow
    /// lands.
    fn sound_of_the_running_state(&mut self) {
        let state = self.owned_state_running();
        if state != self.asked_state {
            self.asked_state = state;
            self.asked_done = false;
        }
        if !self.asked_done {
            let ask = match state {
                2 => self.ask_death,
                1 => self.ask_hurt,
                0 => self.ask_attack,
                _ => None,
            };
            // Where in the running state this tick is: the state's length
            // less the time it has left, the same clock `current_anim`
            // draws these rows on.
            let elapsed = self.elapsed_in_state(state);
            if let Some((row, _)) = ask.filter(|(_, at)| elapsed >= *at) {
                self.asked = Some(row);
                self.asked_done = true;
            }
        }
    }

    /// Which of the states this engine owns a clock for is running: 0 =
    /// its attack, 1 = its hurt, 2 = its dying, nothing else. Both asks
    /// of a running state — the sound it says it makes and the `GEN`
    /// words its rows write — are read on this one slot and its clock, so
    /// the two can never fall out of step with each other or with the art.
    fn owned_state_running(&self) -> u8 {
        match self.phase {
            Phase::Dying => 2,
            Phase::Hit => 1,
            _ if self.attacking => 0,
            _ => u8::MAX,
        }
    }

    /// Seconds into the state on that slot, counted the same way
    /// `current_anim` draws these rows: the state's length less the time
    /// it has left.
    fn elapsed_in_state(&self, state: u8) -> f32 {
        match state {
            2 => self.dead_len - self.phase_seconds,
            1 => self.hit_len - self.phase_seconds,
            0 => self.attack_len - self.attack_timer,
            _ => 0.0,
        }
    }

    /// The `GEN …` words of the running state, asked at the rows their
    /// record writes them on: the level signalling the game from inside an
    /// animal's animation. ZARIA.02's crocodile is the record that names
    /// them — `[A_DEAD]` writes `GEN AC_SHOW_CROWN` on its FIRST row and
    /// `GEN AC_XCHG_LEVEL` on its last — which is why the crown is asked
    /// for before its dying art has run a row and the level's ending after
    /// the long hold that follows it (asked 2026-12-05: "after defeat
    /// crocodile should appears crown on the screen with first recovered
    /// part before start animation"). ENGINE LAW, and the one rule is the
    /// row: a word is asked where its record puts it, and what the word
    /// MEANS belongs to the caller, which answers each by name
    /// (`combat::step_fight`). `death_asks_level_change` stays the fact
    /// that this animal's death carries the level-ending word, which the
    /// path that takes a body out of the level still asks.
    fn words_of_the_running_state(&mut self) {
        let state = self.owned_state_running();
        if state != self.asked_words_state {
            self.asked_words_state = state;
            self.asked_words_count = 0;
        }
        let asks: &[(f32, String)] = match state {
            2 => &self.words_death,
            1 => &self.words_hurt,
            0 => &self.words_attack,
            _ => &[],
        };
        let elapsed = self.elapsed_in_state(state);
        // Row order, and each row exactly once: the count only moves
        // forward, so a state that was skipped (a key-skipped cut) or a
        // clock that went back never asks a word twice.
        while let Some((at, word)) = asks.get(self.asked_words_count) {
            if elapsed < *at {
                break;
            }
            self.asked_words.push(word.clone());
            self.asked_words_count += 1;
        }
    }

    /// The words this animal's running state asked for on this tick —
    /// taken once by the caller, exactly as `just_asked` takes its sound.
    pub fn just_asked_words(&mut self) -> Vec<String> {
        std::mem::take(&mut self.asked_words)
    }

    /// The walk law for the tick. Intent: stand while attacking, chase
    /// the lion once noticed (authored `scope=`), otherwise patrol the
    /// authored bounds. Spot-loop swimmers hold their post: the leap
    /// lives in the frames, not in travel. An animal whose script
    /// writes no sideways `F=`/`T=` has no intent to reach — it stands
    /// at its post and answers only what comes into its window (the
    /// still sentry: SNAKE.MOV, `F=0,0 T=0,0`).
    fn walk_the_authored_path(&mut self, dt: f32, lion: (f32, f32), noticed: bool) {
        // The still animal has no intent to reach: no edge rules, no
        // patrol, nothing that turns it while it stands — only the
        // head-turn the notice law already gives it, and the aim the
        // gesture takes when it opens. A bird the level set on its
        // stone answers this same way: it sits, and it answers only
        // what comes into its window (the tenth word, 2026-12-07: the
        // boss "should sit on stone"; see `sit_his_stone`).
        let still = self.cap == 0.0 || self.perched_on_stone;
        let mut dir = if self.swimmer || still { 0.0 } else { self.dir };
        if self.eagle_hunt {
            // THE ORZEL'S HUNT. It never turns: like every bird of this
            // sky it comes west at the oncoming balloon, and what makes it
            // the eagle is the LINE it flies — in at the picture's
            // BOTTOM-right corner (always, the twenty-fifth word), UP a
            // diagonal to the balloon's line, and level from there
            // ("should attack at an angle and then fly horizontally to
            // the left", the user, 2026-12-07). The stream places the
            // bird at its corner when its wait runs out (the twenty-second
            // word — never a bird standing at the edge while it waits);
            // the diagonal is walked here, on the
            // bird's own capped drive split across both axes; the level-
            // off opens as the pass CROSSES the balloon's line, and the
            // picture turns with it — angled art on the diagonal,
            // straight art from the level (the twenty-fifth word's two
            // phases, above the hunt branch).
            dir = -1.0;
        } else if self.oneway_west {
            // STAGE ONE OF THE SKY (the user, 2026-12-07): the
            // generator's birds do not turn at the ends of their strip —
            // they cross it, west into the oncoming balloon, and out of
            // the picture's left edge. Where the next pass starts is the
            // stream's, not the walk's (`keep_the_flock_in_the_view`).
            // The strip itself is the player's view, not the authored
            // `x_start`/`x_end` box: the flow re-points it every tick.
            dir = -1.0;
        } else if !self.swimmer && !still && self.centre <= self.bounds.0 {
            dir = 1.0;
        } else if !self.swimmer && !still && self.centre >= self.bounds.1 {
            dir = -1.0;
        }
        if self.attacking || self.phase != Phase::Alive {
            // Every animal stands through its own attack rows. The
            // orzel's hunt wears no attack rows at all — its picture
            // is the two locomotion phases (the twenty-fifth word),
            // and no bird on it is ever mid-gesture — so there is no
            // diving bird to exempt here any more.
            dir = 0.0;
        } else if noticed && !self.oneway_west {
            // Notice turns a patrol toward the lion. It does NOT turn a
            // generator's bird: its flow is the point of the sky stage —
            // it comes at the balloon from ahead, and turning east the
            // moment the balloon came into its scope would send it away
            // (the user, 2026-12-07: birds fly against the player).
            dir = (lion.0 - self.centre).signum();
        }
        if dir != 0.0 {
            self.dir = dir;
            self.facing = if dir < 0.0 { Facing::Left } else { Facing::Right };
        }
        // Authored acceleration toward the capped intent speed.
        let prev_centre = self.centre;
        // A REVERSAL IS A REVERSAL, NOT A BRAKE (the user, 2026-12-05,
        // at the ZARIA.02 parrot: "parrot when rotating left and right
        // stuck for moment"). The bounds rule above flips the intent;
        // `approach` then spent the animal's whole speed going back
        // through zero — at the parrot's `F=120 T=40` that is 0.33 s of
        // near-zero travel at each end of its strip, and because a
        // flying `A_RUN` is a BY_X state its wings are fed by distance
        // travelled, the picture holds still with the body: the stall
        // that was reported. No record brakes a patrol: `F=` is what
        // starts a body from its rest, and the flip at `bounds=` is the
        // walk, not a stop. So an intent that points the other way than
        // the body is going mirrors the speed instead of braking it, and
        // the authored `F=` still governs from there. One rule for every
        // walker and flyer that turns — the rhino at `F=180` gets the
        // same 0.22 s of hang removed.
        if dir != 0.0 && dir * self.speed_across < 0.0 {
            self.speed_across = -self.speed_across;
        }
        self.speed_across = approach(self.speed_across, dir * self.cap, self.accel * dt);
        if self.eagle_hunt {
            // The other half of the swoop: the same capped drive UP,
            // until the pass is level at the balloon's line. A flying
            // script states no vertical drive at all (`G=20,0`), so
            // nothing else in the engine would move this bird up or
            // down — the hunt's slope is asked here and nowhere else.
            // And the PICTURE wears the two phases the record's own
            // sheets name (the twenty-fifth word, 2026-12-08, its
            // sheets pasted: "The animation should have two phases:
            // first, a flight at an angle [gptak_ra_orzel2], then a
            // straight flight [gptak_ra_orzel1]"): the diagonal is
            // flown in `A_RUN` — the cook bakes that state onto
            // `gptak_ra_orzel2`, the angled-flight sheet — and the
            // walk turns the bird to its `A_RUN1` (`gptak_ra_orzel1`
            // frames 0..3, the straight flight) at the level-off. No
            // `A_ATAK` is asked on the pass: every hunt starts at the
            // picture's bottom (same word), so the slope never runs
            // down, and the beak-down rows draw on no part of it —
            // the twenty-first/twenty-third words' dive coupling is
            // superseded, and cited where the pass is drawn. The
            // level-off holds for the rest of the pass: one angle and
            // one exit per pass, not a chase of the balloon.
            if self.eagle_swooping && self.eagle_target_line.is_none() {
                // THE AIM IS TAKEN AT THE APPEARANCE, ONCE. This is the
                // first step of a pass whose bird has just shown at the
                // picture's corner (`keep_the_flock_in_the_view` cleared
                // the aim there), and the line it levels out at is the
                // balloon's line AT THAT FRAME — the hunt is a line
                // flown at what the player was shown, not a chase of the
                // balloon across the rest of the pass.
                self.eagle_target_line = Some(lion.1);
            }
            let to_line = self.eagle_target_line.unwrap_or(lion.1) - self.foot_line;
            if !self.eagle_swooping {
                self.speed_down = 0.0;
            } else if to_line.abs() <= EAGLE_LEVEL_AT {
                self.eagle_swooping = false;
                self.eagle_levelled = true;
                self.speed_down = 0.0;
            } else {
                let down = to_line.signum();
                self.speed_down = down * self.cap * EAGLE_SWOOP_SLOPE;
            }
            self.foot_line += self.speed_down * dt;
        }
        let next = self.centre + self.speed_across * dt;
        // The one-way bird holds its course to the strip's west end and
        // stops there for the one tick until the flow answers it — the
        // west end is off the picture's left edge by construction, and
        // the NEXT pass is the stream's to place (`keep_the_flock_in_the_
        // view`: wait, re-entry behind the right edge). No re-arm here:
        // a walk that re-armed its own next pass was a placement looping
        // on a beat, which is what the user's eighth word refused.
        self.centre = next.clamp(self.bounds.0, self.bounds.1);
        self.moved += (self.centre - prev_centre).abs();
    }

    /// Vertical: only for creatures the script grounds (a CHECK_LN
    /// walking state carries G>0; a G=0 script keeps its height — the
    /// flying shape, PARROT.MOV). A dying body obeys the `G` its own
    /// `A_DEAD` writes, not the one its walk does (`SEP.MOV`: `G=0,70`
    /// against the 100 of `A_RUN`).
    fn fall_or_stand(&mut self, dt: f32, terrain: &Terrain) {
        let gravity =
            if self.phase == Phase::Dying && self.dead_gravity > 0.0 { self.dead_gravity } else { self.gravity };
        if gravity > 0.0 {
            // No `T` limit here: the y side of a state's `T` belongs to
            // its hop, and a dying body's parachute is the ART
            // (`sep_death`'s frames ARE the bird hanging under one), not a
            // speed the engine invents for the fall.
            self.speed_down = (self.speed_down + gravity * dt).min(MAX_FALL);
            let prev_foot_line = self.foot_line;
            if self.grounding.is_some() {
                match terrain.support(self.centre, prev_foot_line, STEP_TOL) {
                    Some((surface, surface_line)) => {
                        self.grounding = Some(surface);
                        self.foot_line = surface_line;
                        self.speed_down = 0.0;
                    }
                    None => self.grounding = None,
                }
            }
            if self.grounding.is_none() {
                self.foot_line += self.speed_down * dt;
                let landed = if self.speed_down > 0.0 {
                    terrain.surface_below_ignoring(self.centre, prev_foot_line - 0.01, self.foot_line, self.left_ground)
                } else {
                    None
                };
                if let Some((surface, surface_line)) = landed {
                    self.foot_line = surface_line;
                    self.speed_down = 0.0;
                    self.grounding = Some(surface);
                }
            }
        }
    }

    /// The state it is IN right now — the one its picture comes from,
    /// and the one the body law asks its SOLID word of, because the
    /// original's solidity follows the CURRENT state of the object
    /// (`ll_level.c::FUN_00053ae0`).
    pub fn active_anim(&self) -> usize {
        match self.phase {
            Phase::Dying => self.dead_anim.unwrap_or(self.run_anim),
            Phase::Hit => self.hit_anim.unwrap_or(self.run_anim),
            // His own machine's state draws while the fight runs — the
            // picture and the physics are always the same rows.
            Phase::Alive if self.running_fight.is_some() => self.running_fight.as_ref().unwrap().state,
            // THE LEVELLED PHASE OF THE ORZEL'S HUNT draws its SECOND
            // locomotion state — the straight flight `gptak_ra_orzel1`
            // of the twenty-fifth word's second phase. The diagonal
            // before it wears `A_RUN` (`gptak_ra_orzel2`, the angled
            // art), the arm below; no `A_ATAK` is asked on the pass.
            Phase::Alive if self.eagle_hunt && self.eagle_levelled => self.run1_anim.unwrap_or(self.run_anim),
            Phase::Alive if self.attacking => self.atk_anim.unwrap_or(self.run_anim),
            Phase::Alive => self.run_anim,
        }
    }
}

pub(crate) fn timeline_of(anim: &ObjectAnim) -> StateTimeline {
    StateTimeline {
        state: anim.state.clone(),
        sheet: String::new(),
        timeline: anim.timeline.iter().map(|(frame_number, duration, _)| (*frame_number, *duration)).collect(),
        // No art switches: no object script of this level writes one, so
        // `ObjectAnim` has no such field (census: `ll_cook`'s
        // `examples/art_switches.rs`).
        art: Vec::new(),
        commands: Vec::new(),
        moves: Vec::new(),
        // The state's own jump words, kept with the row numbers this
        // engine plays them at: what to do with them is the caller's,
        // and for a body that is walking or dying it is "these rows
        // again" — see `Tempo::LegacyLoopFrom`.
        loops: anim.loops.clone(),
        transitions: Vec::new(),
        atc: Vec::new(),
        // What this state says it sounds like, kept with the rows it is
        // asked from: which of them is heard is the caller's business.
        sound: anim.sound.clone(),
        time: anim.time,
        physics: None,
        pull: Vec::new(),
    }
}

/// Wall-clock length of one playthrough of a time-fed state, at the
/// row-clock playback scale (this is also the attack state's lifetime,
/// keeping the state timer and the animation in lockstep). The
/// arithmetic is the rows module's; what stays here is the animal's
/// own floor for a record that writes no durations — an animal law,
/// not a row-maths one.
pub(crate) fn anim_seconds(anim: &ObjectAnim, fallback: f32) -> f32 {
    let seconds = rows::object_span_seconds(anim, TIME_FEED_SCALE);
    if seconds <= 0.0 { fallback } else { seconds }
}

/// The row of an armed state the same animal's own ART reaches on, in
/// seconds of that state: the `contact:` the cooker measured off the
/// packed frames — how far each row's pose sits from the pose the animal
/// stands in. `None` when the state names no such row (its art never
/// moves, or the bundle predates the measurement).
///
/// This is the eye's ruling of 2026-11-30, on the rhinoceros: its record
/// arms the blow on row 3 of its nine attack rows and lets go on row 7,
/// and its art comes DOWN through rows 3, 4 and 5 — the horn's tip is at
/// ground level, in the lion's legs, only at row 4. A blow spent at the
/// arming row reached the lion a tenth of a second before the animal had
/// finished its swing ("the rhino's damage arrives before its attack
/// art"). The record says WHEN A BLOW MAY LAND; the art says WHERE IT
/// LANDS, and the two are the same row only when the art says so.
fn art_opens(anim: &ObjectAnim) -> Option<f32> {
    let row = anim.contact?;
    (row < anim.timeline.len()).then(|| rows::object_row_start_seconds(anim, row, TIME_FEED_SCALE))
}

/// The part of an animal's own attack state when its blow is OUT, in
/// seconds: the rows between its `ATC_ON` and `ATC_OFF`, added up on
/// the same row clock `anim_seconds` runs the state at, so the hit and
/// the art open and shut together. Every attacking animal on this level
/// writes the pair, and they are NOT the same fraction of the state —
/// `[A_ATAK]` of `PAJAKZ.MOV` arms at `-7,400,ATC_ON` and lets go only
/// at `-12,400,ATC_OFF`, its last row (rows 6…11 of 12), while
/// `[A_ATAK]` of `LICHA3.MOV` arms at `-4,400` of eight rows (3…7).
/// The spider bites at the END of its state and the louse two rows
/// before its own end; pretending otherwise bit the lion a whole wind-up
/// before the spider had drawn its fangs out.
fn strike_rows(anim: &ObjectAnim) -> Option<(f32, f32)> {
    let (from, to) = *anim.atc.first()?;
    let (start, end) = (
        rows::object_row_start_seconds(anim, from, TIME_FEED_SCALE),
        rows::object_row_start_seconds(anim, to + 1, TIME_FEED_SCALE),
    );
    (end > start).then_some((start, end))
}

/// The sound a state asks for and WHEN: its `sample=` names a row of the
/// level's list and `smpauto` names the row of its own timeline that asks,
/// which is turned into seconds of the state exactly as [`strike_rows`]
/// turns the reach window — the same clock the state's art plays at. An
/// animal's states each write one such row (`SEP.MOV`'s `[A_ATAK]` puts
/// its word on the same row as its `ATC_ON`; its `[A_DOSTAL]` one row in)
/// so the first is the one: a state that wrote two would be asking twice,
/// and that is a lion's fight state, not an animal's.
///
/// Asked at exactly that row — with one exception, an animal's ATTACK
/// word: the level does not agree with itself, `[A_ATAK]` of `SEP.MOV`
/// and `LICHA3.MOV` write `smpauto` on the row that arms `ATC_ON`,
/// while `PAJAKZ.MOV` and `NOS.MOV` write it on their FIRST row, with
/// the bite armed at rows 6 and 3. As written the hiss runs through the
/// whole wind-up and the rhino grunts 0.3 s before anything can reach
/// the lion — and asked again, the ear called that a desync, not the
/// level's timing: an earlier build moved such asks to the bite
/// (`27b16b9`), was reverted to the record (`e34959a`), and the record
/// lost to the ear when the game was played (`2026-11-30`). An ATTACK
/// is now heard by [`ask_at_strike`]. HURT and death are reactions —
/// `[A_DOSTAL]` of `NOS.MOV` bellows from its first row, which IS the
/// tick the blow lands — and a machine asks its own question of its
/// own rows (`gadgets::Gadget::step`); both stay exactly as written,
/// which is why this is crate-visible.
pub(crate) fn ask_at(anim: Option<&ObjectAnim>) -> Option<(u32, f32)> {
    let anim = anim?;
    let (row, rows) = anim.sound.clone()?;
    let at = rows.first().copied().unwrap_or(0);
    let row_ms: f32 = anim.timeline.iter().take(at).map(|(_, duration, _)| *duration as f32).sum();
    Some((row, rows::seconds_of_ms(row_ms, TIME_FEED_SCALE)))
}

/// The word of an ATTACK, caught up to the moment its own animation
/// strikes: asked at the LATER of the row the level wrote and the row
/// that opens `ATC_ON`. A state that wrote its word at the bite
/// (`SEP.MOV`, `LICHA3.MOV`) is untouched; one that wrote no `ATC_ON`
/// asks as written — there is no authored strike to catch it. ENGINE
/// LAW, and the user asked for it plainly: the attack sound belongs to
/// the moment the attack animation attacks.
pub(crate) fn ask_at_strike(anim: &ObjectAnim) -> Option<(u32, f32)> {
    let (row, at) = ask_at(Some(anim))?;
    Some((row, strike_rows(anim).map_or(at, |(from, _)| at.max(from))))
}

/// The `GEN …` words one state's rows write, at the seconds into the
/// state each of its own rows starts on — the same row clock
/// `strike_rows` and `sound_of_the_running_state` read these states on.
/// The cook carries these verbatim (`ObjectAnim::signals`); this only
/// turns the row number into the moment that row is playing.
pub(crate) fn words_at(anim: Option<&ObjectAnim>) -> Vec<(f32, String)> {
    anim.map(|anim| {
        anim.signals
            .iter()
            .map(|(row, word)| (rows::object_row_start_seconds(anim, *row, TIME_FEED_SCALE), word.clone()))
            .collect()
    })
    .unwrap_or_default()
}

/// One placement of the stream draws BOTH numbers the next pass needs:
/// the wait it sits out and the line it will fly, from the same seeded
/// stream — every bird, every pass, no shared rhythm in either (the
/// user's ninth word on this sky, 2026-12-07: "density appeard birds
/// should be higher, should be slower, and apperas over a larger area").
/// Setting `foot_line` here is lawful and only here: a flying shape's
/// walk holds the height it is given (the `G=20,0` it states is
/// sideways), so a drawn line is flown and never jumped mid-pass.
fn draw_the_next_pass(creature: &mut Creature, props: &Tunables, draw: &mut FlockDraw) {
    creature.flock_wait = props.flock_return_seconds + draw.unit() * props.flock_return_rand_seconds;
    // THE AIR A PASS DRAWS ITS LINE IN IS THE LEVEL'S WHOLE FRAMED AIR,
    // AND THE LINE THE RECORD DREW IS WHERE THE SHAPE BENDS, NOT WHERE
    // THE FLOOR IS: the frame's edges are the world's own with the
    // twentieth word's bird-free band measured in from both of them
    // (`Creature::band_for_line`), and the draw reaches no further above
    // the member's own line than the ninth word's `flock_line_spread` —
    // at RAN.01 that bound never binds, because the air this level leaves
    // above its birds' own line is 166 px, inside it. (The ninth word's
    // area, 2026-12-07, was read as centred on that line and reached
    // 150 px below it; the word of 2026-12-10 first refused the lower
    // half — "birds shouldnt spawn on the bottom of level, and should
    // spawn at the top… less amount of them on the bottom" — and the same
    // user's next word, with the level's own picture marked up, asked the
    // top of it back: "currently on top of level still birds not appears",
    // its marked major zone running from the top edge of the view to the
    // middle of the level and its marked minor zone from there down to
    // the bird-free band at the bottom. §`FLOCK_LINE_SPREAD` carries all
    // three readings and the numbers each left behind.)
    let (air_top, air_floor) = creature.band_for_line(props.flock_edge_buffer_px);
    // A bird with no framed world has no floor but the one its own record
    // states: its line. (`band_for_line` answers an open frame for a
    // creature no level loaded with a `world_size`; the record's line is
    // then the only number under it, and nothing is invented.)
    let air_floor = if air_floor == f32::MAX { creature.spawn.1 } else { air_floor };
    let top = (creature.spawn.1 - props.flock_line_spread).max(air_top);
    // AND THE LOW AIR IS ASKED TWICE FOR THE HIGHER LINE: the line is
    // drawn from two numbers of the stream and keeps the higher of the
    // two. Over this frame that is the whole of the shape the word
    // marked, with no number added for either. The share of the two zones
    // follows from the frame, not from a weight: at these records the
    // band a line is drawn over is 296 px tall and the member's own line
    // stands 166 px below its top, so the air below that line is the
    // (130/296)² ≈ 19% tail of the min-of-two draw and the air above it
    // the rest — and the pictures agree: of the flock's on-view bodies on
    // the accepted `ran-01-sky` keys, counted with a temporary census line
    // on 2026-12-10, 83% stand at or above the line the members' records
    // place them at and 17% below it, 2% of them in the ground band under
    // y=300. §THE FLOCK'S AIR IS THE AIR, NOT THE GROUND carries the
    // reading. What the earlier word asked — the shape, not the count —
    // is what still decides the distribution; the count and the waits stay
    // the tenth word's. A level whose framed air leaves no room above the
    // record's line flies that line's edge, as the centred draw did.
    creature.flock_line = if air_floor > top { top + (air_floor - top) * draw.unit().min(draw.unit()) } else { top };
    creature.foot_line = creature.flock_line;
}

/// What the eagle's pass is DRAWN at: the wait it sits out and the
/// corner of THIS picture it comes in from — the BOTTOM-right one,
/// always. CITED, NOT DROPPED: the tenth-word sitting had it "attack
/// from right corner both down and up" (2026-12-07) and this engine
/// drew the corner per-pass; the twenty-fifth word settled it
/// (2026-12-08, its own sheets pasted: "eagle always starts from the
/// bottom of screen"). The corner is where the pass STARTS, inside the
/// frame on purpose — the hunt is to be seen from its first frame —
/// but the wait is parked OUT of the picture's right edge, and the
/// bird APPEARS at its corner only when the wait runs out (the
/// twenty-second word: "its appears for moment animation is executed
/// in place" was the wait parked visibly AT the corner). The line it
/// flies UP is aimed ONCE: at the balloon's line AS IT STOOD the frame the
/// bird appeared at its corner — `Creature::eagle_target_line`, taken by the
/// walk on that frame and held to it for the rest of the pass (the user,
/// 2026-12-08: "eagle/orzel should targeting lion when appears on screen and
/// not following him whole time"). CITED, NOT DROPPED: "should attack at an
/// angle and then fly horizontally to the left", the same tenth-word
/// sentence, stands unchanged as the shape itself; what moved is WHEN the
/// line is read.
///
/// AND THE PICTURE IS THE TWO PHASES THE RECORD'S OWN SHEETS NAME
/// (the twenty-fifth word, with `gptak_ra_orzel2` and
/// `gptak_ra_orzel1` pasted: "The animation should have two phases:
/// first, a flight at an angle, then a straight flight"). The cook
/// baked `A_RUN` onto `gptak_ra_orzel2` — the ANGLED-flight sheet —
/// and `A_RUN1` onto `gptak_ra_orzel1` frames 0..3 — the straight
/// flight. So the diagonal phase flies in `A_RUN` and the walk turns
/// the bird to its `A_RUN1` at the level-off. CITED, NOT DROPPED:
/// the twenty-first word's "`A_ATAK` is the dive" coupling and the
/// twenty-third's slope rule — both built on reading `gptak_ra_orzel1`
/// cells 4…9 (beak-DOWN) as the whole of the orzel's tilted art; the
/// user's sheets show the angled flight is a whole sheet of its own,
/// `orzel2`, the record's `A_RUN`. With the hunt always starting BELOW
/// the balloon's line, no slope runs down, and `A_ATAK` draws on no
/// part of the pass.
fn draw_the_eagles_pass(creature: &mut Creature, view: (f32, f32, f32, f32), props: &Tunables, draw: &mut FlockDraw) {
    let (_, _, _, bottom) = view;
    creature.flock_wait = props.flock_return_seconds + draw.unit() * props.flock_return_rand_seconds;
    let (band_low, band_high) = creature.band_for_line(props.flock_edge_buffer_px);
    creature.flock_line = (bottom - EAGLE_CORNER_INSET).clamp(band_low, band_high);
    creature.foot_line = creature.flock_line;
    creature.eagle_levelled = false;
    creature.eagle_target_line = None;
}

/// One bird of the flock, one frame of the stream: its sky re-pointed
/// at this view, its next pass drawn if it left the picture, a waiting
/// bird held out of sight at whichever edge that sky still reaches, a
/// beaten one wound back in. Every law it applies belongs to
/// `keep_the_flock_in_the_view`, the function that calls it.
fn stream_one_flock_bird(
    creature: &mut Creature,
    view: (f32, f32, f32, f32),
    world_width: f32,
    dt: f32,
    props: &Tunables,
    draw: &mut FlockDraw,
    entry_clear: bool,
) {
    if creature.is_perched_on_stone() || !creature.flies_the_screen() || !creature.in_the_picture(view.0) {
        return;
    }
    let (left, right, _, _) = view;
    // The bird's own body, plus the margin that keeps it clear of the
    // picture's edge at both ends of its passage.
    let body = 2.0 * creature.half_width + 8.0;
    if !creature.fly_between(left - body, (right + body).min(world_width)) {
        // None of this bird's authored strip is in this view: its
        // record keeps it, and the stream has no bird to place.
        return;
    }
    let (west_end, east_end) = creature.bounds;
    // WHERE a waiting bird sits out the draw — east, or west when the
    // strip ends inside this view and there is no invisible way in: the
    // law is at the stream's own doc, and `enters_east` is the whole
    // test for it.
    let enters_east = east_end - creature.half_width >= right;
    // THE PASS WALKS OUT OF THE PICTURE INSIDE ITS OWN SKY, OR IS NOT
    // DRAWN. `enters_east` above already asks this of the east end — where
    // the strip ends inside this view there is no invisible way IN. This is
    // the same question at the west end, which is the end every pass of
    // this flock walks out to: where the strip's WEST end stands inside
    // the view, a bird would walk to a halt at the end of its own sky in
    // front of the player and be snatched back by the stream — the stop-
    // and-go, standing-on-the-ground bird of the word of 2026-12-10
    // ("sometimes that bird is stucked on plane 1 texture"); and the same
    // corner of one stage's sky painted into the stage before it — that
    // word's other half ("that eagle should appears on last stage of level
    // (after level scrolling back after boss fight and erupting volcano
    // segment checkpoint)") is the RECORD's, which starts this eastern sky
    // at x=16 200, past the band's east crown at 16 100 where the level's
    // own drive resumes: what was broken was only that a view standing
    // short of the strip streamed its birds through anyway, measured on the
    // shipped level at the band's held view: the orzel was placed at the
    // picture's corner 16 438, walked west against its own west end at
    // 16 200 — 238 px of hunt, over the volcano stage, and stopped there
    // visibly. So NO pass — a hunt included — is drawn, and none re-arms,
    // unless the whole picture stands inside this bird's authored sky: its
    // west end at or west of `left − body`, the very line this function
    // parks every off-picture bird behind. No new number.
    let skies_the_picture = creature.authored_bounds.is_none_or(|(from, _)| from <= left - body);
    if !skies_the_picture {
        // A view standing west of this bird's authored sky streams none
        // of it — and it may hold none of it in the picture either. The
        // refusal above only stopped the STREAM from placing the bird;
        // the walk clamps a bird to its strip, so the refused bird
        // stood AT its sky's west end, inside the view, walking in
        // place — measured on the shipped level at the last stage's
        // resume, all five eastern birds stood at x=16 200 for 2.2 s
        // while the drive reached its sky: the same statue of the
        // word of 2026-12-10 ("sometimes that bird is stucked…"), at
        // the sky's other end, named again the same day ("birds still
        // can stuck, especialy in last stage"). So a bird this gate
        // refuses is held at the stream's own park line — `left −
        // body`, one body clear of the picture's west edge, exactly
        // where every waiting bird of this function already stands —
        // for as long as this view sits outside its sky, and drawn
        // into its flow at the entry line the frame the gate opens.
        // CITED, NOT DROPPED: the 2026-12-07 strip law is untouched —
        // no PASS of the bird leaves the record's strip; what stands
        // outside it is a parked body no view sees, and the walk's
        // clamp keeps it at the park line, not back at the strip's
        // edge, because the walk was given the picture's lines
        // (bounds), which is what every wait branch of this stream
        // already asks.
        creature.bounds = (left - body, right + body);
        if creature.centre > left - body {
            creature.centre = left - body;
            creature.speed_across = 0.0;
        }
        return;
    }
    // The very first time the flow sees this bird, treat it as out of
    // the picture even if its authored post happens to sit inside this
    // view — the level parked all five at (200,200), and no bird of
    // the stream is ever SHOWN at its post (the user, 2026-12-07:
    // "randomly appears from right edge of screen", not sits there).
    if creature.unstreamed || creature.centre <= west_end || creature.centre > east_end {
        // Out of the picture at one of its edges — the bird crossed
        // to the left, or the view moved past it, or it is being
        // placed for the first time. Its NEXT PASS is drawn here,
        // once: the wait it sits out and the line it will fly (the
        // ninth word, 2026-12-07: "density appeard birds should be
        // higher, should be slower, and apperas over a larger area"
        // — the wait and the speed carry its first two; this draws
        // its third). (This replaces both of the old flow's re-arm
        // rules: the beat said the next pass was immediate, at a
        // fixed one-screen-per-member line, at one shared height.)
        // The eagle draws a different pass: a corner and a diagonal
        // instead of a level line (the tenth word, same day).
        if creature.flock_wait <= 0.0 {
            if !entry_clear {
                // The entry is not clear — a bird of this strip is within
                // their bodies and a clear of air of this edge (`FLOCK_ENTRY_-
                // CLEAR_PX`, the twentieth word: "also birds shouldnt over-
                // lap"). The pass is not drawn YET. The bird already stands
                // off the picture at its own edge (that is what put it here),
                // and one shared speed (`FLOCK_BIRD_SPEED`) then holds the
                // gap for the whole passage once it does draw.
            } else if creature.eagle_hunt {
                draw_the_eagles_pass(creature, view, props, draw);
            } else {
                draw_the_next_pass(creature, props, draw);
            }
        }
        creature.unstreamed = false;
    }
    if creature.flock_wait > 0.0 {
        creature.flock_wait -= dt;
        let park = if enters_east { east_end } else { west_end };
        creature.centre = park;
        creature.foot_line = creature.flock_line;
        if creature.eagle_hunt {
            // The eagle waits OUT of the picture — as invisibly as every
            // other bird of the stream (the eighth word's law: never a
            // bird standing visibly in its sky), which means on the
            // invisible side: east of the right edge while its strip
            // reaches past it, and its strip's WEST end when the strip
            // ends inside this view — exactly what the shared `park`
            // above chooses. Its corner is where its PASS starts, not
            // where it waits — a bird standing AT the corner while it
            // waits, and cycling its dive pose there, is the “appears
            // for a moment, animation is executed in place” of the
            // user's twenty-second word (2026-12-08). It used to park
            // at the right edge unconditionally, and the walk's clamp
            // held the over-flow there: at a strip's last hundred
            // pixels the clamp dragged the waiting bird back to the
            // strip's east end and kept it INSIDE the picture, standing
            // and flapping — measured on the shipped level at the band's
            // final stretch, 186 frames frozen at x≈28 595 with the view
            // at (28 000,28 640): the “stuck on plane 1 texture” of the
            // user's word of 2026-12-10. Parked on the
            // invisible side instead, the hunt after the wait still
            // starts at the corner — the corner needs no strip of its
            // own, since the sky gate above says any view that draws a
            // hunt already stands wholly inside one.
            creature.centre = if enters_east { (right + body).min(east_end - creature.half_width) } else { west_end };
            if creature.flock_wait <= 0.0 {
                // The wait is spent: the hunt APPEARS AT its corner —
                // its first frame inside the picture, at the picture's
                // BOTTOM edge, which is where the twenty-fifth word
                // starts every hunt ("eagle always starts from the
                // bottom of screen"). Nothing is asked here but the
                // swoop: the two art phases — the angled `A_RUN` of
                // the diagonal, the straight `A_RUN1` of the level —
                // are the walk's to wear, and the walk is the one
                // that knows where the line runs.
                // …and the corner stands inside the bird's own sky: at a
                // view whose right edge has passed the strip's east end,
                // the corner IS that end — entered east of it, the walk's
                // clamp would hold the hunt at the end and the stream
                // would read it as an exit and re-draw the wait, the
                // one-frame flash of the word of 2026-12-10. The sky
                // gate above says the view that arms this hunt stands
                // wholly inside the strip, so this line is never west
                // of the picture either.
                creature.centre = (right - EAGLE_CORNER_INSET).min(east_end - creature.half_width);
                creature.foot_line = creature.flock_line;
                creature.eagle_swooping = true;
                creature.eagle_levelled = false;
                creature.eagle_target_line = None;
                log::debug!(
                    "actor {} enters its hunt at the bottom corner; its walk \
                     flies the diagonal in its angled `A_RUN` and turns to \
                     its straight `A_RUN1` at the balloon's line",
                    creature.src_index,
                );
            }
        }
        // A bird flying in is already flying: it enters at the
        // stream's speed rather than accelerating from its rest. (The
        // record's `G=20,0` push stays its own — it is what holds
        // the speed, not what starts it.) A bird parked at the west
        // line is held there by its own bounds until the view gives
        // it an east it can enter.
        creature.speed_across = -props.flock_bird_speed;
    }
    if creature.dying_finished() {
        let park = if enters_east { east_end } else { west_end };
        creature.come_back_into_the_flock(park);
        // A beaten EAGLE comes back to its HUNT, not to an ordinary
        // line: the draw branch above picks the eagle's pass by kind,
        // and the re-arm must ask the same question — the twenty-second
        // word watched the difference (a re-armed orzel crossing level
        // at the balloon's height with no corner and no swoop is an
        // animation and a motion that do not belong together).
        if creature.eagle_hunt {
            draw_the_eagles_pass(creature, view, props, draw);
        } else {
            draw_the_next_pass(creature, props, draw);
        }
    }
}

/// THE FLOCK IS AN OBSTACLE STREAM, NOT A ROW OF PLACEMENTS (the user,
/// 2026-12-07, at the level's end: "all birds stay in place, should be
/// as obstacles along the way randomly appears from right edge of screen
/// and fly to left edge"). A generator's bird flies the SCREEN, not the
/// level: it enters behind the view's right edge, crosses the picture at
/// `FLOCK_BIRD_SPEED`, and is gone past its left edge. There it stops
/// being a placement on the map and becomes the next draw of the stream:
/// its wait is drawn once (`FLOCK_RETURN_SECONDS` + a random span), it
/// sits out of sight behind the right edge until the wait runs out, and
/// it flies in from there. Every bird draws its own wait from the run's
/// own seeded stream (`FlockDraw`), which is what "randomly appears"
/// means here: five independent waits, so the birds come at no shared
/// rhythm — and a `--seed` run gets the same sky twice.
///
/// An earlier reading of the same law timed every bird to one fixed beat
/// — a screen per member, the first screen the view itself — and that is
/// what the eighth word refused: a beat that never changes is birds that
/// "stay in place" relative to the player, and the members' `T=5,5` cap
/// means a bird literally stays in place whenever the camera is not
/// carrying the meeting. The beat is now drawn, and the flight is a
/// flight (`FLOCK_BIRD_SPEED` cites that record).
///
/// RECORDS OVERIDDEN, cited and not dropped: `ptaki.des` writes a
/// `GEN_RAN` strip per member (`x_start=0 x_end=12250` for one,
/// `x_start=16200 x_end=28600` for another) and puts ALL FIVE members at
/// the same authored post, (200,200); what would separate them — the
/// group's `offset=`/`time_rand=`/`time_relax=` words — is read by nothing
/// downstream of the cook (the film reading §C2). THE STRIP'S ENDS STILL
/// OUTRANK THE VIEW (`Creature::authored_bounds`, the same day's "after
/// crown before stage with colorfoul lava birds should stop appears"): a
/// bird whose authored strip does not meet this view is not in this part
/// of the level, and the stream has no bird to place. Its `G=20,0` push,
/// its `damage=20` and its states stay the record's; its height is drawn
/// too, in the level's whole framed air — the world's own top and floor
/// with the bird-free band measured in from both — and no further above
/// the line its record placed it at than `FLOCK_LINE_SPREAD`: the ninth
/// word, "apperas over a larger area" (2026-12-07); that area's lower
/// half refused by the user on 2026-12-10 ("birds shouldnt spawn on the
/// bottom of level, and should spawn at the top… not to dense to cannot
/// avoid them"), and its top asked back by the same user's next word of
/// that day ("currently on top of level still birds not appears"), which
/// marked the level's own picture into a major zone reaching the top edge
/// and a minor one below the birds' own line. The draw's SHAPE is what
/// separates the two zones. §`FLOCK_LINE_SPREAD` carries the readings and
/// the numbers measured between them.
///
/// HOW MANY BIRDS THE STREAM RUNS is the tenth word's number, not the
/// placement list's (`FLOCK_STREAM_SIZE`, 2026-12-07: "density still is
/// to low, avarage should be visible 3+- birds on screen at once"):
/// `level_build::actors` reads the flock's membership and shares that
/// many birds a strip over ALL the flock's models (the twentieth word —
/// every model over every sky, citing the five-entry list it
/// supersedes). The members' records
/// — their art, states and `damage=` — are what the copies carry; the
/// count and the model-sharing over `GEN_RAN` are this engine's to
/// write.
///
/// ONE OF THEM IS THE EAGLE, and its pass is not a straight line. The
/// member `ptaki.des` gave `orzel.mov` enters at a drawn corner of the
/// picture — top-right or bottom-right, drawn like the wait — flies the
/// diagonal down (or up) to the balloon's line, strikes there, and
/// leaves level to the west: "this orzel should attack from right corner
/// both down and up, should attack at an angle and then fly horizontally
/// to the left" (2026-12-07). The flow draws the corner and the entry;
/// `walk_the_authored_path` walks the shape.
///
/// THE LEVEL'S OWN BIRD IS NOT IN THIS FLOW at all. It has no strip, so
/// the stream has no sky to re-point for it; the tenth word's correction
/// sits it on its stone in the middle of the level's volcanoes
/// (`Creature::sit_his_stone`), where it waits like the still sentry the
/// walk already knows. That replaces this sitting's sixth word, which
/// flew it the arena past the level's end line.
///
/// A beaten bird comes back through the stream too. `combat::answer_the_
/// levels_endings` leaves the sky's birds in the level, and when its
/// `A_DEAD` rows have run this function winds it back to its fly state —
/// and draws it a wait and a line like any other pass, so a beaten bird
/// is not instantly replaced in front of the balloon, at the height it
/// died at. The word `GEN_RAN` is a generator's word: five individuals
/// spent in one pass is what a placement list would read as, not that.
///
/// A WAITING BIRD PARKS OUT OF THE PICTURE, AT WHICHEVER EDGE ITS SKY
/// STILL REACHES. Behind the view's right edge when its sky reaches
/// past that edge — wholly clear of it, never half in the picture.
/// When the authored strip (or the level's own edge) ENDS inside this
/// view, this flock has no invisible way in here, and the stream parks
/// its birds off the LEFT edge instead, out of the picture, waiting for
/// a view they can enter — never a bird sitting visibly at the end of
/// its own strip, which is the very picture of "birds stay in place"
/// the user's eighth word refused (measured at the RAN.01 arena, where
/// the east flock's strip ends at x=28 600, 280 px short of the
/// level's edge: before this rule five birds parked visibly at 28 598
/// and the lion walked into a row of standing birds).
pub(crate) fn keep_the_flock_in_the_view(
    creatures: &mut [Creature],
    view: (f32, f32, f32, f32),
    world_width: f32,
    dt: f32,
    props: &Tunables,
    draw: &mut FlockDraw,
) {
    let (left, right, top, bottom) = view;
    if right - left <= 0.0 {
        return;
    }
    // Which entries are clear, asked BEFORE anyone moves: a bird may not
    // fly in closer to one already on the wing than their bodies plus a
    // clear of air (`FLOCK_ENTRY_CLEAR_PX`, 2026-12-08: "also birds
    // shouldnt overlap"). Reading the positions first, then placing, is
    // also what keeps the ask order-free — every bird answers the same
    // picture regardless of where it sits in the list.
    let entries: Vec<Option<(f32, bool)>> =
        creatures.iter().map(|bird| strip_and_entry(bird, left, right, world_width)).collect();
    let clear: Vec<bool> = entries
        .iter()
        .enumerate()
        .map(|(me, entry)| match entry {
            None => true,
            Some((at, _)) => creatures.iter().enumerate().all(|(i, other)| {
                i == me
                    || !other.oneway_west
                    || other.unstreamed
                    || other.flock_wait > 0.0
                    || other.phase() != Phase::Alive
                    || other.authored_bounds != creatures[me].authored_bounds
                    || (*at - other.centre).abs() >= other.half_width + creatures[me].half_width + FLOCK_ENTRY_CLEAR_PX
            }),
        })
        .collect();
    for (index, creature) in creatures.iter_mut().enumerate() {
        stream_one_flock_bird(creature, (left, right, top, bottom), world_width, dt, props, draw, clear[index]);
    }
}

/// The sky THIS bird's stream covers at THIS view and the edge it would
/// enter at — `Creature::fly_between` and the stream's own `enters_east`
/// ask, answered without touching the animal, so the entry-clear law can
/// read every bird's position before any of them moves. `None` is the
/// view owning no part of this bird's strip, or an animal that is not
/// one of the stream's birds.
fn strip_and_entry(bird: &Creature, left: f32, right: f32, world_width: f32) -> Option<(f32, bool)> {
    if bird.is_perched_on_stone() || !bird.flies_the_screen() || !bird.in_the_picture(left) {
        return None;
    }
    let body = 2.0 * bird.half_width + 8.0;
    let (mut west_end, mut east_end) = (left - body, (right + body).min(world_width));
    if let Some((from, to)) = bird.authored_bounds.filter(|s| s.1 > s.0) {
        west_end = west_end.max(from);
        east_end = east_end.min(to);
        if east_end <= west_end {
            return None;
        }
    }
    let enters_east = east_end - bird.half_width >= right;
    Some((if enters_east { east_end } else { west_end }, enters_east))
}

/// THE FLOCK'S OWN CHANCE — the same xorshift64 stream as
/// `powerups::Draw`, seeded the same way: `--seed` fixes it, a windowed
/// run takes the clock. A bird's wait is a draw, so a scripted run gets
/// the same birds in the same order and every acceptance anchor replays,
/// while a played run gets a sky that is not the same flight twice
/// (the user, 2026-12-07: "randomly appears").
#[derive(Clone, Debug)]
pub(crate) struct FlockDraw {
    state: u64,
}

impl FlockDraw {
    pub(crate) fn new(seed: Option<u64>) -> Self {
        Self {
            state: seed.unwrap_or_else(|| {
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0x2d65, |elapsed| elapsed.as_nanos() as u64)
            }) | 1,
        }
    }

    /// A number in [0,1), from the stream.
    fn unit(&mut self) -> f32 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        ((self.state >> 40) as f32) / (1u64 << 24) as f32
    }
}

/// When one animal may call its running state's word again is its own draw
/// from this stream — the same xorshift64 as `FlockDraw` and `powerups::Draw`,
/// seeded the same way, but kept a stream of its own on purpose: reading the
/// call gaps out of `FlockDraw` would move every flock's passes and entry
/// waits whenever a bird happened to call. `combat::answer_the_animals_rows`
/// draws the gaps; the law and its numbers are
/// `docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS OWN VOICE.
#[derive(Clone, Debug)]
pub(crate) struct CallDraw {
    state: u64,
}

impl CallDraw {
    pub(crate) fn new(seed: Option<u64>) -> Self {
        let asked = seed.unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0x9e37, |elapsed| elapsed.as_nanos() as u64)
        });
        Self {
            // MIXED, where `FlockDraw` is bare. A bare xorshift64 seeded with a
            // small number starts by returning small numbers, and this stream's
            // draws are places in a recording, not just waits: measured with
            // `--seed 0` on 2026-12-10, three of one flock's four birds started
            // their call at frame 0 of the level's row, which is exactly the one
            // bird repeated four times the draw exists to prevent. SplitMix64's
            // golden-ratio step puts the seed in the middle of the state space
            // before the first draw. `FlockDraw` keeps its bare seeding: its
            // numbers are waits, and the acceptance anchors replay on them.
            state: asked.wrapping_add(0x9e37_79b9_7f4a_7c15) | 1,
        }
    }

    /// A number in [0,1), from the stream.
    pub(crate) fn unit(&mut self) -> f32 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        ((self.state >> 40) as f32) / (1u64 << 24) as f32
    }
}

#[cfg(test)]
mod tests;
