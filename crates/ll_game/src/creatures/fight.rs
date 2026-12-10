//! THE STAGE ANIMAL'S OWN RECORD WRITES — the machine a leaf can carry
//! when its states are not the walking class'. `SEP_RAN` of RAN.01 is the
//! one record of this set that does: `[A_STAY]` answers `K_GEN1` by
//! rising, four flight states walk a circle on `K_GEN2`, and `A_ODLOT_*`
//! are its ways of leaving (`Creature::has_own_fight`,
//! `FightScript::read`). The state names, their physics, their row
//! lengths and their edges are the record's, read once at the build; what
//! the record does not state is stated by name at the top of this file —
//! `BOSS_FIGHT_SECONDS`, `BOSS_BOMB_SECONDS`, `BOSS_STOP_PX`,
//! `BOSS_ARENA_PX` — and each says which gap it answers.
//!
//! This lives beside [`Creature`] as a child module because it is a part
//! of what an animal is, not a separate body in the level: the states it
//! runs are the same rows the animal's picture draws, and the animal's
//! own fields are what it runs them from.

use super::{Creature, Facing, Phase, anim_seconds};
use crate::combat::boxes_hit;
use crate::lion::{BODY_HALF, BODY_TOP};
use ll_cook::manifest::{ObjectAnim, PlacedObject};
use std::collections::BTreeMap;

/// How long a scripted boss fight runs before the engine raises the
/// bird's OWN leaving word (the eleventh word on RAN.01, 2026-12-07:
/// "after a while, it should stop"). ENGINE LAW and an answered gap, not
/// a read value: his leaf writes no length for his stage at all. A state's
/// `time=` IS a length and this engine reads it as ms — that is how a
/// question-mark box's pop is timed (`entities::box_pop_seconds`) — but
/// the only `time=` words his leaf carries are the two leaving states'
/// 150 ms, shorter than their own 400 ms rows, and his rest and flight
/// states carry none. A length is what the word asks for, so a length is
/// what this engine states, and the record whose gap it answers is cited
/// here and in docs/roadmap/v0.3-0.9.md §Pass J.
pub const BOSS_FIGHT_SECONDS: f32 = 20.0;

/// The interval at which a fighting bird lets go of the body its own
/// record carries, while a flight state is running. ENGINE LAW again —
/// his leaf writes the body (`POCISK…jajo…`) and its falling rows, but
/// no row and no word of his says when he releases one. Two things set
/// it, and both are this stage's: it is a rhythm the lion can step out
/// of — the body his record states falls at `G=0,65`, which is ~2.4 s
/// from the bird's line to the arena's floor, so two seconds apart is
/// never more than one or two in the air at a time — and it is what
/// walks his circle, since the burst of a body he dropped is what raises
/// `K_GEN2`. His circle is `[A_FLY_L]` (90 px/s left) → `[A_FLY_TR]`
/// (held, ≤30) → `[A_FLY_R]` (90 px/s right) → `[A_FLY_TL]` (held, ≤30);
/// at 2 s per word the left and right legs are the same length and he
/// stays over his own arena, where at 4 s he drifts a kilometre west
/// (measured the day this law was written: 14 800 → 14 255 inside the
/// first two drops). The gap it answers is cited with it.
pub const BOSS_BOMB_SECONDS: f32 = 2.0;

/// How near the level's own bird an arena stands, px: inside this line a
/// `KORONA` belongs to that bird's stage and waits for the fight to end
/// before it appears, and inside it a ride is set down when the level's
/// own ground rises under it (the eleventh word, 2026-12-07: "The camera
/// should also stop before the boss fight; in the middle of the lava
/// volcanoes, the character should get out of the balloon"; and 2026-12-08
/// on the crown). RAN.01 is the whole case and it is what the number is
/// measured against: the bird sits at x=14 800 on the arena's own ground,
/// which `ran.blk` paints 500 px wide, and the level's centre crown
/// stands 280 px west of him at the middle of that ground — while its
/// other two crowns stand 2 040 px west (the sky checkpoint) and 1 300 px
/// east, and both are plain checkpoints, untouched.
/// How near the level's own bird a ride must be before the engine asks
/// it to set him down — nearer than the arena line above, and for a
/// measured reason: the arena's own floor is the 500 px strip `ran.blk`
/// paints from x=14 450 to x=14 950 at y=339, with the bird at its
/// middle, so 350 px is the line at which the balloon is over THAT
/// ground. Asked at the arena line instead, the ride was set down at
/// (14 200,314) — the top of a volcano's own body 250 px west of the
/// arena, measured on the sky route the day this law was written — which
/// is the band's art, not its floor.
pub const BOSS_STOP_PX: f32 = 350.0;

/// How near the level's own bird an arena stands, px: inside this line a
/// How far above the ground he was seated on the level's own bird holds
/// his flight line, px: the thirteenth word's "boss should fly bit
/// higher" (the user, 2026-12-08), stated because his own leaf does not
/// state it and this engine will not pretend to read it there. CITED, NOT
/// DROPPED: `SEP_RAN`'s take-off `[A_START_FLY]` writes `G=-50,-40` under
/// a cap of `(40,10)` — an up force of 40 px/s² with his vertical speed
/// capped at 10 px/s. The state is authored eight rows × 250 ms — 2 s of
/// row time, which this engine feeds at `rows::TIME_FEED_SCALE` (4×), so it
/// runs half a second of clock — and those numbers carry him 5 px off his
/// rock. That is the whole of what his leaf says about height. His four
/// circle states (`A_FLY_L/R`, cap `(90,10)`) write a force on x and NO
/// force on y, which this engine reads as *hold here* (`run_his_state`), so
/// what he holds is whatever line the rise reached — a line 5 px off his
/// seat, in the middle of the picture. The line is therefore the engine's
/// and not the record's: the 90 px is carried over that take-off state's
/// own rows at the height divided by their length, and the number is this
/// repository's own, asserted in the ±1 px block of
/// `creatures::tests::the_levels_own_bird_fights_the_fight_his_own_leaf_writes`.
/// The number is bounded by the arena, not by his seat. The sixteenth
/// word's picture says where the player wants him: a line drawn across the
/// arena at its very top (2026-12-08, the arena screenshot: the red line
/// is the arena's width, the blue line where the boss should fly), measured
/// off that picture at y≈47 in a 400 px air. RAN.01's arena floor is
/// y=339, so his LINE (his feet) stands 225 px above the ground his stage
/// is fought over: 339 − 225 = 114, and his 67 px body sits just under the
/// line the player drew and wholly inside the level's own air. CITED, NOT
/// DROPPED: the earlier reading of the same geometry held him 90 px off his
/// rock — feet 147 — because the level's own roof record (`ran.suf`,
/// `20,100,28800`) stands at y=100 and a bird higher than that shows
/// above it; that line is a CEILING FOR A RIDE (the balloon's,
/// `lion::ride_fly`), not a lid on the boss's picture, and the word asked
/// the bird at the top of the sky, so the roof is what this now overrides.
/// Where his level laid no ground under his post the same number is
/// measured from the line he stands on, which is what it always was.
pub const BOSS_FLIGHT_LIFT_PX: f32 = 225.0;

/// How near the level's own bird a lion stands, px: inside this line the
/// level's centre `KORONA` belongs to that bird's stage and waits for the
/// fight to end before it appears, and inside it a lion on foot is at his
/// arena. RAN.01 is the whole case and it is what the number is measured
/// against: the bird sits at x=14 800 and the level's centre crown stands
/// 280 px west of him on the arena's own ground, while its other two
/// crowns stand 2 040 px west (the sky checkpoint) and 1 300 px east, and
/// both are plain checkpoints, untouched.
pub const BOSS_ARENA_PX: f32 = 600.0;

/// The fight one animal's OWN record writes — RAN.01's vulture, the
/// eleventh word's boss stage (2026-12-07: "the vulture should take
/// flight and drop bombs on the lion walking on the ground; after a
/// while, it should stop"; clarified 2026-12-08: he flies OUT, and the
/// level's centre crown appears when the attack stops). `FightScript::
/// read` answers only an animal whose leaf writes that whole shape by
/// itself: a rest state whose `K_GEN1` edge rises, `A_FLY_*` states that
/// walk a circle on `K_GEN2`, and `A_ODLOT_*` ways of leaving — the
/// state names are the record's own words, the same way this engine
/// reads the lion's chain (`A_MA_KORONE`, `A_GO_BALON`, `A_LADOW`).
/// Every edge, physics and row length below is the record's, read at
/// the same row clock every other state runs at; the only two things
/// the record does not state — who raises `K_GEN2`, and what ends the
/// fight after a while — are the caller's, stated as `BOSS_BOMB_SECONDS`
/// and `BOSS_FIGHT_SECONDS`, and neither is invented quietly here.
pub(super) struct FightScript {
    /// The rest state that answers the reach: `SEP_RAN`'s `A_STAY`
    /// writes `K_GEN1 → A_START_FLY` — when something reaches him, he
    /// rises. The index is into the placement's own `anims`, so the
    /// picture the animal draws and the state it runs are always the
    /// same rows.
    pub(super) stay: usize,
    /// The rise itself — `[A_START_FLY]`, the state the rest state's
    /// `K_GEN1` leads to. Named here because it is the one state of his
    /// that CARRIES him: the line he ends his flight at is reached over
    /// its rows and nothing else (`BOSS_FLIGHT_LIFT_PX`).
    pub(super) rise: usize,
    /// The states the machine can run, each with what the record says
    /// of it: seconds its rows run, its signed forces and per-axis
    /// caps (the same reading of `F`/`T`/`G` a ride's states get), and
    /// its transitions by word — `K_GEN1`, `K_GEN2`, `AC_BREAK_NEXT`.
    pub(super) states: BTreeMap<usize, FightState>,
    /// The stage's own picture: the way in and his flight cycle
    /// (`StagePicture`).
    picture: StagePicture,
}

/// One row of a stage's picture: the sheet's frame, its authored row-ms,
/// and the authored mirror flag.
#[derive(Clone, Copy)]
struct PictureRow {
    frame: usize,
    ms: u32,
    mirrored: bool,
    /// Which way the bird this row draws is pointed — read off the record by
    /// `StagePicture::the_round`, where it is only asked to find the two
    /// poses the round begins at; `None` on the take-off's rows, which are
    /// the way into his picture and stand no way.
    stands: Option<Facing>,
}

impl PictureRow {
    /// Its length in this engine's seconds — the same ÷`TIME_FEED_SCALE`
    /// row clock every other state in this game runs at.
    fn seconds(&self) -> f32 {
        self.ms as f32 / crate::rows::TIME_FEED_SCALE / 1000.0
    }

    /// Does this row draw a picture at all? An authored pacing row
    /// (`NO_ART_FRAME`) holds the previous picture instead, and a cycle
    /// this engine walks on its own has no way to hold one.
    fn plays(&self) -> bool {
        self.frame != ll_cook::manifest::NO_ART_FRAME
    }
}

/// A STAGE PICTURES ITS OWN ANIMATION, ONCE — AND WHERE IT HAS ONLY A POSE
/// IT BORROWS THE WING, TURNED THE WAY ITS BODY FLIES (the user, 2026-12-09
/// and 2026-12-10, at this boss, in thirteen words at one picture: "animation
/// also seems be stuck … i see only one freezed frame of animation"; "that
/// animation including rotating"; "now model continously spinning, whithout
/// relation of move direction"; "does not flap its wings while flying"; "now
/// boss spining, still not flapping"; "still not using this animation on
/// straight fly" — with the animation attached, six frames that measure out as
/// this record's frames 8…13; "The boss has animations that make it look like
/// he's constantly turning, even when he's flying straight"; "animations still
/// dont works … somwhere is bug, animation of flapping wings never appears";
/// "use same animation like on start when boss is on air"; "still boss looks
/// like spinning, not flying during throwing bombs/pocisk, use animation of
/// fly with flapping like on vegining"; and, once the flap read, the last
/// word asked for what had been refused: "now i dont see animation of
/// rotating when boss change direction". Their word on what the record is
/// worth here: "in orginal game it was bugged". His art is one sheet, frames
/// 0…20 of `sep_ran_uj01`; read it at
/// `assets_cooked/ran-01/sheets/sep_ran_uj01.png`.)
///
/// THE RECORD, AS IT LITERALLY WRITES IT: `[A_START_FLY]` = eight rows
/// 0…7 at 250 ms under `F=+110,0` and `G=-50,-40` — he climbs and his
/// row-end hands him to `[A_FLY_L]` on `AC_BREAK_NEXT`. `[A_FLY_L]` is one
/// row `(8,400)` under `G=-290,0` — the west pose, flown west — and
/// `[A_FLY_R]` one row `(15,400)` under `G=+290,0`, the east pose; the two
/// states between write NO force on that axis and carry six frames and five:
/// `[A_FLY_TR]` = 9…14, `[A_FLY_TL]` = 16…20. His own edges walk that order
/// (`K_GEN2` walks L→TR→R→TL and `A_FLY_TL` closes the circle on its own
/// row-end), and his LEAVING states name the pose per direction outright:
/// `[A_ODLOT_L]` draws frame 8 at `G=-60,-20`, `[A_ODLOT_R]` frame 15 at
/// `G=+60,-20`. Read as four states each looping its own rows, two of them
/// loop ONE frame — and this engine holds a flight state until the burst of a
/// body he let go raises `K_GEN2`, ~2 s later. That is the frozen picture the
/// first word saw. The PHYSICS of all of that stands unchanged, below,
/// exactly as written; only the picture law is this engine's to decide.
///
/// WHAT HIS ART IS, MEASURED OFF THE PACKED PIXELS — TWO DIFFERENT
/// ANIMATIONS, AND THE STATES NAME WHICH IS WHICH. Frames 0…7: his head sits
/// WEST of his own ground point on EVERY row (−14 … −53 px, steadily over his
/// left foot) while his whole silhouette RISES AND FALLS around it — 58, 65,
/// 91, 77, 58, 55, 76, 49 px tall: wings up at row 2, wings down at row 7,
/// and row 7 ends exactly where his own edge's west pose begins. That is a
/// wing beating — the only one his sheet holds. Frames 8…20 are the other
/// thing: his height stays small (27…57 px, wings nearly folded) while his
/// ink and head ROCK across his ground point — west at 8…10, over it at 11,
/// east at 12…16, over it at 17, 18, west again at 19, 20. That arc is his
/// BODY going from the west pose to the east pose and back: a TURN. His own
/// states put each animation at its own moment — the rise and its rows, the
/// turns `[A_FLY_TR]`/`[A_FLY_TL]` and their arcs, and the straight flights
/// with ONE posed frame each. Walking the arc on a STRAIGHT leg moved his
/// body where his states said it should hold, and that is what his words
/// named: "constantly turning", "looks like spinning, not flying".
///
/// SO EACH STATE PICTURES ITS OWN ANIMATION, FROM ITS OWN BEGINNING. A state
/// that carries rows that CHANGE (more than one row, more than one frame, no
/// authored pacing hold) pictures THOSE rows: once through, at their own
/// lengths, holding the last while the state holds — for this bird that is
/// his rise and exactly his two turns, walked at the moments his own machine
/// turns him ("now i dont see animation of rotating when boss change
/// direction"). Their art turns inside itself: it is never flipped. A state
/// whose rows are ONE POSED FRAME borrows the wing instead — the take-off's
/// rows, at their own lengths, forward and never reversed, round after round
/// from the moment that state began, the take-off itself being the first
/// round, so the animation at the start IS the animation in the air (the
/// user's sentence made literal: "use same animation like on start when boss
/// is on air"). What keeps the borrowed wing pointed is the mirror: a row is
/// flipped whenever the way IT STANDS is the way his body is NOT flying
/// (`row_mirror`). And which way those rows stand is his record's own saying
/// at its strongest: the take-off's row-end hands him to `[A_FLY_L]`, whose
/// force flies him WEST — its art faces west on every row, matching. CITED,
/// NOT DROPPED: that same state's own `F=+110` pushes him EAST, contradicting
/// its art and its own hand-off inside one state — the record argues with
/// itself there, this record the user calls bugged; the picture follows the
/// hand-off and the art, the body follows `F`, as ever. One clock per state:
/// `RunningFight::state_seconds`, reset at every state's beginning; his
/// states' own row clocks are not consulted.
///
/// CITED, NOT DROPPED, the readings refused on the way here, each named
/// rather than quietly dropped: the states' own rows looping forever (one row
/// looped is a frozen pose — the "stuck" word); a cycle on a clock with no
/// relation to which way he flies (the "spinning, whithout relation of move
/// direction" word); one pose held per leg (no flap in it at all); the
/// frames that stand one way walked FORWARD as a loop (kept on the sheet of
/// options; the user refused its jump-cut at the pose); the same frames
/// walked THERE AND BACK, shipped for a day and refused — a wave that
/// reverses is not a wave; the flight arc 8…20 as one forward mirrored wave,
/// which this engine shipped the same day as the fifty-first word and which
/// the fifty-second refused — that arc walked on a straight leg is the
/// rocking that reads as spinning, above; the take-off rows as his ONLY
/// picture, shipped minutes later the same day, refused by the last word for
/// what it left out, not for what it drew — the flap it found stands, and it
/// is kept as the borrowed wing; and a hand-written frame table of which rows
/// face which way, refused by this repository's own invariant — the standing
/// comes from the record (a state's force, or the state its row-end hands him
/// to) and the packed pixels are its asserted corroboration, never its
/// author. Their licence is the user's own words, quoted above, at moving
/// pictures, on a record they call bugged.
///
/// A stage this cannot be read from keeps its states' own rows exactly as
/// they were: `StagePicture::read` answers a picture that changes nothing
/// when the states do not all draw one sheet, when the take-off writes no
/// rows or an authored pacing hold (`NO_ART_FRAME`), or when its row-end edge
/// leads no state that flies him.
pub(super) struct StagePicture {
    /// His one wave: the take-off's own rows, at their authored lengths,
    /// walked FORWARD, round after round, for as long as his stage runs — the
    /// take-off itself being the first round, so the animation at the start is
    /// the animation in the air (the user, 2026-12-10: "use same animation
    /// like on start when boss is on air"). Every row stands the way the state
    /// his row-end edge hands him to flies him (see [`row_mirror`]).
    round: Vec<PictureRow>,
    /// The states that carry their OWN animation — and for this bird those
    /// are precisely his TURNS: `[A_FLY_TR]` 9…14 and `[A_FLY_TL]` 16…20 are
    /// the record drawing his body round at exactly the moments its own
    /// states turn him, and `[A_START_FLY]` is the rise. Each one's rows,
    /// walked ONCE from the moment the state begins, its last row held while
    /// the state holds. Their art turns inside itself: it is never flipped.
    /// ("now i dont see animation of rotating when boss change direction",
    /// 2026-12-10 — the word that asked for these back, having refused the
    /// arc as a STRAIGHT-FLY picture, which stands.)
    turns: BTreeMap<usize, Vec<PictureRow>>,
    /// The sheet every one of those rows draws. Said because the animal is
    /// asked at whichever state its machine happens to be in: a state that
    /// draws another sheet has no claim on these frames.
    sheet: String,
}

/// The mirror of a row of his picture: the authored flag, OR the flip that
/// turns the row's own standing onto the way his body is flying. A row's
/// standing is the record's own saying, never a frame table written by hand:
/// his take-off's rows stand the way of flying its row-end edge hands him to
/// (`AC_BREAK_NEXT → A_FLY_L`, whose force flies him west — its art faces
/// west on every row, and the test measures that off the packed pixels as
/// corroboration). CITED, NOT DROPPED: the general law is that a stage's art
/// is never flipped toward the lion, because his frames carry the turn inside
/// themselves — that is what the forty-third word's "direcion of boss is not
/// synced with animation" asked for, and it still holds for a body flying the
/// way the art stands. What the fifty-first word added is the other half: the
/// same picture must fly both ways, so the flip is asked of the row's standing
/// against his body, and the wave is allowed to travel.
fn row_mirror(row: &PictureRow, flying: Option<Facing>) -> bool {
    row.mirrored
        || matches!(
            (row.stands, flying),
            (Some(art), Some(body)) if art != body
        )
}

impl StagePicture {
    /// Read the picture off the record: the take-off's own rows — its state,
    /// its lengths, its order — standing the way its row-end edge hands him to.
    /// `creatures::tests::the_levels_own_birds_picture_is_the_way_he_flies`
    /// pins every part of that from the record and measures the standing off
    /// his art's pixels: the proof the wave and its way are the record's and
    /// not this engine's.
    fn read(anims: &[ObjectAnim], rise: usize, fly: &[usize], states: &BTreeMap<usize, FightState>) -> Self {
        let nothing = Self { round: Vec::new(), turns: BTreeMap::new(), sheet: String::new() };
        let on_his_sheet = |at: usize| anims[at].sheet == anims[rise].sheet;
        if !fly.iter().chain(std::iter::once(&rise)).all(|at| on_his_sheet(*at)) {
            return nothing;
        }
        let rows = &anims[rise].timeline;
        if rows.is_empty() {
            return nothing;
        }
        // A state that carries an animation carries a PICTURE — his turns,
        // above. Asked only of states on this sheet, and only of rows that
        // actually change: rows that hold one frame are a pose, and a pose
        // borrows the wing; rows an authored pacing hold splits are no
        // picture at all.
        let turns: BTreeMap<usize, Vec<PictureRow>> = states
            .keys()
            .filter(|at| on_his_sheet(**at))
            .filter_map(|at| {
                let rows: Vec<PictureRow> = anims[*at]
                    .timeline
                    .iter()
                    .map(|(frame, ms, mirrored)| PictureRow {
                        frame: *frame,
                        ms: *ms,
                        mirrored: *mirrored,
                        stands: None,
                    })
                    .collect();
                let animated = rows.len() >= 2
                    && rows.iter().all(PictureRow::plays)
                    && rows.iter().any(|row| row.frame != rows[0].frame);
                animated.then_some((*at, rows))
            })
            .collect();
        // WHICH WAY THOSE ROWS STAND — the way of flying his take-off hands
        // him to at its own row-end. CITED, NOT DROPPED: that same state's
        // `F` pushes him the other way; its art and its own edge agree with
        // each other and with the pose they name, and this record is the one
        // the user calls bugged (see the law above).
        let Some((_, handed_to)) = states[&rise].edges.iter().find(|(word, _)| word == "AC_BREAK_NEXT") else {
            return nothing;
        };
        let stands = match states[handed_to].accel[0] + states[handed_to].gravity[0] {
            force if force > 0.0 => Some(Facing::Right),
            force if force < 0.0 => Some(Facing::Left),
            _ => return nothing,
        };
        let round: Vec<PictureRow> = rows
            .iter()
            .map(|(frame, ms, mirrored)| PictureRow { frame: *frame, ms: *ms, mirrored: *mirrored, stands })
            .collect();
        if round.iter().any(|row| !row.plays()) {
            return nothing;
        }
        Self { round, turns, sheet: anims[rise].sheet.clone() }
    }

    /// Whether this record gave a picture to walk at all.
    pub(super) fn walks_nothing(&self) -> bool {
        self.round.is_empty()
    }

    /// What a state's own animation draws `seconds` after that state began:
    /// its rows, at their lengths, ONCE — past the last row the picture holds
    /// it, exactly as a held state holds its last row. This is his turn: it
    /// is walked once, at the one moment his own machine turns him.
    fn at_row_once(rows: &[PictureRow], seconds: f32) -> &PictureRow {
        let mut at = seconds.max(0.0);
        for row in rows {
            let length = row.seconds();
            if at < length {
                return row;
            }
            at -= length;
        }
        rows.last().expect("a state with a picture has rows")
    }

    /// What his wave draws `seconds` into it: its rows, at their own lengths,
    /// FORWARD and never reversed, round after round, from the beginning of
    /// the state that borrows it. A wave that reverses at its ends is a shiver, not a flap
    /// ("animation of flapping wings never appears", 2026-12-10 — see the law
    /// above and docs/JOURNAL.md for the day).
    fn at_row(rows: &[PictureRow], seconds: f32) -> &PictureRow {
        let all: f32 = rows.iter().map(PictureRow::seconds).sum();
        let mut at = if all > 0.0 { seconds.max(0.0) % all } else { 0.0 };
        for row in rows {
            let length = row.seconds();
            if at < length {
                return row;
            }
            at -= length;
        }
        rows.last().expect("a picture that walks something has a last row")
    }
}

/// The way his BODY is actually flying — the same ±1 px/s line
/// `fly_his_body` turns his body by, asked here because his picture follows
/// it (the user, 2026-12-09: "without relation of move direction"). `None`
/// is his record's own "no force on this axis": a hold is not a direction,
/// and the picture holds its answer through it.
pub(super) fn flying_his_body(speed_across: f32) -> Option<Facing> {
    if speed_across > 1.0 {
        Some(Facing::Right)
    } else if speed_across < -1.0 {
        Some(Facing::Left)
    } else {
        None
    }
}

pub(super) struct FightState {
    pub(super) seconds: f32,
    pub(super) accel: [f32; 2],
    pub(super) cap: [f32; 2],
    pub(super) gravity: [f32; 2],
    /// Which state each word leads to, in the record's own row order.
    /// `AC_BREAK_NEXT` is the state's own rows running out — raised by
    /// this runtime when its clock ends.
    pub(super) edges: Vec<(String, usize)>,
    /// True for the `A_ODLOT_*` states: the animal is leaving.
    pub(super) leaving: bool,
    /// True for the `A_FLY_*` states and the rise: the states from
    /// which the bird carries the body its record wrote him.
    pub(super) armed: bool,
    /// The sample this state's OWN ROWS ask — read once at the build, from
    /// this state's `sample=` word (`rows::the_sample_this_row_asks`). RAN.01's
    /// `SEP.MOV` writes two: `[A_START_FLY]` asks `vulstart.wav` and
    /// `[A_FLY_R1]` asks `vulture.wav`, both on their first row. This machine
    /// has no row-indexed clock — its picture is its own (`StagePicture`, and
    /// the reason is there) — so what it can honour is the word a state asks as
    /// it BEGINS, which is what both of these records write. A stage state that
    /// asked a word on a later row would be the record this engine has to read
    /// further before it can be asked at the moment; that is stated, not assumed
    /// away.
    pub(super) word: Option<u32>,
}

/// Whether one placement's leaf writes the whole fight machine — asked of
/// a class, not of a `Creature`, so the load can say which crowns belong
/// to which animal (`entities::stage_the_bird_waits_on`). It reads the
/// same rows `Creature::from_placed` reads, the same one time.
pub fn writes_its_own_fight(anims: &[ObjectAnim], fallback: f32) -> bool {
    FightScript::read(anims, fallback).is_some()
}

impl FightScript {
    /// Read the machine off the leaf, or answer `None` for an animal
    /// whose record does not write one. The shape asked for is the
    /// whole one — rise, circle, leaving — because a run that started
    /// half of it could never end.
    pub(super) fn read(anims: &[ObjectAnim], fallback: f32) -> Option<Self> {
        let index_of = |name: &str| anims.iter().position(|anim| anim.state == name);
        let rise = anims.iter().position(|anim| anim.state == "A_START_FLY")?;
        let fly: Vec<usize> =
            anims.iter().enumerate().filter(|(_, anim)| anim.state.starts_with("A_FLY_")).map(|(at, _)| at).collect();
        let leaving: Vec<usize> =
            anims.iter().enumerate().filter(|(_, anim)| anim.state.starts_with("A_ODLOT")).map(|(at, _)| at).collect();
        if fly.is_empty() || leaving.is_empty() {
            return None;
        }
        let stay = anims.iter().position(|anim| {
            anim.transitions.iter().any(|(to, word)| word == "K_GEN1" && index_of(to) == Some(rise))
        })?;
        let mut states = BTreeMap::new();
        for at in
            std::iter::once(stay).chain(std::iter::once(rise)).chain(fly.iter().copied()).chain(leaving.iter().copied())
        {
            let anim = &anims[at];
            let (accel, cap, gravity) =
                anim.physics.map_or(([0.0; 2], [0.0; 2], [0.0; 2]), |ph| (ph.accel, ph.cap, ph.gravity));
            states.insert(
                at,
                FightState {
                    seconds: anim_seconds(anim, fallback),
                    accel,
                    cap,
                    gravity,
                    // The record's edges, turned word-first — the word
                    // is what arrives at runtime, and the target is
                    // resolved to its index in this same table now, at
                    // the build, while the names are in front of us.
                    edges: anim
                        .transitions
                        .iter()
                        .filter_map(|(to, word)| index_of(to).map(|target| (word.clone(), target)))
                        .collect(),
                    leaving: leaving.contains(&at),
                    armed: at == rise || fly.contains(&at),
                    word: crate::rows::the_sample_this_row_asks(anim, 0),
                },
            );
        }
        let picture = StagePicture::read(anims, rise, &fly, &states);
        Some(Self { stay, rise, states, picture })
    }
}

/// A running fight: which of his states the bird is in, the clocks this
/// engine owns for it, and the words raised at it that it has not
/// answered yet.
pub(super) struct RunningFight {
    pub(super) state: usize,
    /// Seconds left of the state's rows. Past zero the state HOLDS its
    /// last row and keeps its physics, exactly as a held ride state
    /// does, until a word leads elsewhere — a record that ends a state
    /// with a word means the state to go on, not to stop.
    pub(super) left: f32,
    pub(super) fought: f32,
    pub(super) since_bomb: f32,
    /// Seconds since the state his machine is in BEGAN — the clock his
    /// picture plays on: that state's own animation once, if it has one, or
    /// the wing loop from its first row, if its rows are only a pose
    /// (`StagePicture`). Every state begins its picture at its beginning.
    pub(super) state_seconds: f32,
    /// Which way his BODY has been flying: his picture asks his art's own
    /// heading against it (`row_mirror`) and holds its answer through his
    /// record's own "no force on this axis" states.
    pub(super) picture_facing: Option<Facing>,
    /// The line his feet end the rise at: where he was seated, less
    /// `BOSS_FLIGHT_LIFT_PX`. Set once when his stage starts, and the
    /// rise state's rows are the clock that carries him there
    /// (`fly_his_body`); after that his circle states write no force on y
    /// and hold it (`run_his_state`).
    pub(super) lift_to: f32,
    /// The word of the state this machine has just ENTERED, waiting to be handed
    /// to the animal's row-word slot (`Creature::row_word`), which the fight
    /// pass asks through `Sound::play_row_word`. Set when a state begins, asked
    /// once,
    /// and never again for that entry (`FightState::word`).
    word: Option<u32>,
    gen1: bool,
    gen2: bool,
}

impl Creature {
    // —— THE FIGHT THE ANIMAL'S OWN RECORD WRITES (RAN.01's boss, the
    // eleventh word's stage). State names are the record's own words;
    // physics, row lengths and edges were read at the build. What the
    // record does not state is stated by name: `BOSS_BOMB_SECONDS`
    // answers when he lets a body go, `BOSS_FIGHT_SECONDS` answers
    // "after a while", and the word that walks his circle (`K_GEN2`)
    // is raised by the burst of the body he last let go — see
    // `thrown::step_throws`, which cites it there.

    /// Whether this animal's leaf writes the whole machine. Asked at
    /// the load to say so in the log, and at the ride's stop to know
    /// whose arena that stop is in.
    pub fn has_own_fight(&self) -> bool {
        self.fight_script.is_some()
    }

    /// Whether his machine is armed and waiting: the state in which the
    /// engine's ride-stop or the lion's reach is his record's `K_GEN1`
    /// — the rest state that answers a reach by rising.
    pub fn fight_waits(&self) -> bool {
        self.fight_script.is_some() && self.running_fight.is_none() && !self.fight_stage_over
    }

    /// Whether his machine is running — rising, circling, or leaving.
    pub fn fighting(&self) -> bool {
        self.running_fight.is_some()
    }

    /// Whether his stage is over: his leaving states' rows have run, and
    /// his record's `AC_TIME → A_DEAD` is answered. The word's "vulture
    /// fly out" (2026-12-08), asked of his own leaf — the rows are the
    /// leaving and their end is the end. What the record does NOT say is
    /// read here and in docs/roadmap/v0.3-0.9.md §Pass J, and his
    /// `[A_DEAD]` state itself is never entered: a state with no rows is
    /// nothing to run, so the caller takes the bird out of the level.
    pub fn fight_stage_over(&self) -> bool {
        self.fight_stage_over
    }

    /// Say that his leaving has run its rows: his machine holds, answers
    /// no more, and the caller takes him out.
    pub fn mark_fight_gone(&mut self) {
        self.fight_stage_over = true;
        self.running_fight = None;
    }

    /// A LIFE SPENT MID-STAGE PUTS HIS STAGE BACK TO ITS FIRST SECOND
    /// (the user's word of 2026-12-10, at RAN.01: "fail during boss
    /// fight should reset timer of waiting to boss fly away"). The
    /// stage's length is the player's UNBROKEN try — `fought` counts
    /// from the frame his rising begins and the record's `AC_TIME` edge
    /// answers it at `BOSS_FIGHT_SECONDS` (the eleventh word's "after a
    /// while", roadmap Pass J) — and a life spent at the map's floor or
    /// of his energy breaks that try: the lion wakes at the spot the
    /// level stands him, and a bird already two-thirds through his
    /// circle would fly out seconds into the new life, ending a stage
    /// the player never fought. So the machine goes back to waiting:
    /// no running state, and his body back on the stone his level
    /// seated him on — `sit_his_stone`'s post, kept there as `spawn` —
    /// which is where the next rise begins from, the arena's ride-stop
    /// or the lion's own body raising `K_GEN1` again exactly as at the
    /// first attempt. CITED, NOT DROPPED: a bird already in his leaving
    /// states is NOT called back — that stage finished on its own
    /// terms, the prize its end pays was paid (the thirty-first word),
    /// and no lost life takes a won stage back. The wait before the
    /// rising is the record's and unchanged; only the running stage's
    /// clock is wound back, with the lion.
    pub fn stand_down_to_his_stone(&mut self) {
        if self.running_fight.is_none() || self.fight_stage_over || self.leaving_his_fight() {
            return;
        }
        log::info!(
            "the lion's life is spent: the level's own bird at ({:.0},{:.0}) stands down to his stone \
             and starts his stage again from its first second",
            self.spawn.0,
            self.spawn.1,
        );
        self.running_fight = None;
        self.centre = self.spawn.0;
        self.foot_line = self.spawn.1;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
    }

    /// Start his fight by raising its own first edge: the rest state's
    /// `K_GEN1 → A_START_FLY`. The raiser says which word reached him
    /// — the ride set down in his arena, or the lion's own body — and
    /// the record decides what rising costs him. False if his record
    /// writes no such edge or the fight already runs.
    pub fn start_his_fight(&mut self) -> bool {
        let Some(script) = &self.fight_script else {
            return false;
        };
        if self.running_fight.is_some() {
            return false;
        };
        let Some((_, rise)) = script.states[&script.stay].edges.iter().find(|(word, _)| word == "K_GEN1") else {
            return false;
        };
        let rise = *rise;
        let seconds = script.states[&rise].seconds;
        let lift_to = match self.stage_ground {
            // THE LINE HE HOLDS IS THE ARENA'S GROUND, NOT THE STONE HE
            // SAT ON: the height is measured from the ground his stage is
            // fought over, so the bird the level's own ride brought him
            // the lion's feet onto is at the height the player drew.
            Some((_, line, _)) => line - self.props.boss_flight_lift_px,
            None => self.foot_line - self.props.boss_flight_lift_px,
        };
        self.running_fight = Some(RunningFight {
            state: rise,
            left: seconds,
            fought: 0.0,
            since_bomb: 0.0,
            state_seconds: 0.0,
            picture_facing: None,
            lift_to,
            // THE RISE BEGINS WITH THE WORD ITS OWN ROWS ASK (`FightState::
            // word`): his take-off is `[A_START_FLY]`, and that record writes a
            // `sample=` on its first row — on RAN.01, row 9, `vulstart.wav`.
            word: script.states[&rise].word,
            gen1: false,
            gen2: false,
        });
        true
    }

    /// Raise a word at his running fight. `K_GEN1` is his record's word
    /// for something having reached him — every flight state of his table
    /// answers it with a way off the arena — and `K_GEN2` is the word
    /// that walks his circle. Who raises each is the engine's stated
    /// answer, cited at the top of this block: the ride set down in his
    /// arena and the fight's own length raise the first, the burst of a
    /// body he let go raises the second.
    pub fn fight_signal(&mut self, word: &str) {
        if let Some(fight) = &mut self.running_fight {
            match word {
                "K_GEN1" => fight.gen1 = true,
                "K_GEN2" => fight.gen2 = true,
                _ => {}
            }
        }
    }

    /// What his picture draws at this moment: (a frame of the sheet his
    /// machine's states name, the authored mirror). HIS PICTURE IS THE ONE
    /// ROUND HIS OWN FLIGHT STATES SPELL — the whole law and the record it
    /// cites are at [`StagePicture`]. It answers only while his machine runs
    /// and his body is in it: a hit or a dying bird draws its own state's
    /// rows, as every other animal does, and a stage whose record does not
    /// spell a flight cycle draws its states' rows exactly as it always did.
    ///
    /// The mirror is the ROW'S, never the facing: his own frames carry the
    /// way he stands — the bird is drawn standing west in frames 8…11 and
    /// 19, 20 and standing east in 12…18 — so a stage's picture is never
    /// flipped toward the lion. CITED, NOT DROPPED: the animal's facing is the
    /// walking class' rule and `Creature::step` still turns him, and
    /// `fly_his_body` still turns him with the leg he flies; what does not
    /// follow that facing is a body whose art already stands the way he flies,
    /// which is the forty-third word's "direcion of boss is not synced with
    /// animation" (2026-12-09).
    pub(crate) fn his_stages_picture(&self, object: &PlacedObject) -> Option<(usize, bool)> {
        let (Some(script), Some(fight)) = (&self.fight_script, &self.running_fight) else {
            return None;
        };
        if self.phase != Phase::Alive
            || script.picture.walks_nothing()
            || object.anims[self.active_anim()].sheet != script.picture.sheet
        {
            return None;
        }
        // WHAT THIS STATE PICTURES: if it carries an animation, that
        // animation, ONCE, from the moment the state began — for this bird
        // those states ARE his turns and his rise, the record's own drawing
        // of his body going round ("now i dont see animation of rotating
        // when boss change direction", 2026-12-10). A state whose rows are
        // one frozen pose borrows his wing instead: the take-off's loop from
        // its first row, round after round while the state runs, the mirror
        // asking its standing against the way his body flies.
        if let Some(rows) = script.picture.turns.get(&fight.state) {
            let row = StagePicture::at_row_once(rows, fight.state_seconds);
            return Some((row.frame, row.mirrored));
        }
        let row = StagePicture::at_row(&script.picture.round, fight.state_seconds);
        Some((row.frame, row_mirror(row, fight.picture_facing)))
    }

    /// Whether his stage's own picture — its take-off's way in and its flight
    /// cycle — and not his states' rows is what his picture draws right now;
    /// asked by the playback path so one animal is never fed by two clocks.
    pub(crate) fn stage_pictures_himself(&self, object: &PlacedObject) -> bool {
        self.his_stages_picture(object).is_some()
    }

    /// Whether the state his machine is running now is one of his
    /// `A_ODLOT_*` ways of leaving: the caller asks this to know when a
    /// bird who is out of the picture has flown out (the word's
    /// "vulture fly out") rather than merely drifted past the edge.
    pub fn leaving_his_fight(&self) -> bool {
        let (Some(script), Some(fight)) = (&self.fight_script, &self.running_fight) else {
            return false;
        };
        script.states.get(&fight.state).is_some_and(|state| state.leaving)
    }

    /// The body he carries is out: at most once per `BOSS_BOMB_SECONDS`
    /// while a flight state runs, never once he is out of the picture.
    /// The caller flies it under the body's own record (`Thrown::
    /// dropped`), not under an arm — his record writes no throw line.
    pub fn fight_bomb_due(&mut self) -> bool {
        let (Some(script), Some(fight)) = (&self.fight_script, &mut self.running_fight) else {
            return false;
        };
        if self.fight_stage_over || !script.states.get(&fight.state).is_some_and(|state| state.armed) {
            return false;
        }
        if fight.since_bomb < self.props.boss_bomb_seconds {
            return false;
        }
        fight.since_bomb = 0.0;
        true
    }

    /// Whether the lion's body meets his: the animal's own box and the
    /// lion's, asked the way every body in this game is asked
    /// (`crate::combat::boxes_hit`). Taken field by field because
    /// `body_box` would borrow the whole `self` while his machine is
    /// borrowed. `lion` is the lion's own point — his centre and the line
    /// he stands on — the same pair `Creature::step` is handed.
    pub(super) fn reached_by(&self, lion: (f32, f32)) -> bool {
        boxes_hit(
            (
                self.centre - self.half_width,
                self.foot_line - self.top_off,
                self.centre + self.half_width,
                self.foot_line,
            ),
            (lion.0 - BODY_HALF, lion.1 - BODY_TOP, lion.0 + BODY_HALF, lion.1),
        )
    }

    /// One physics tick of his own machine: the state's signed forces
    /// under its per-axis caps (the same reading of `F`/`T`/`G` a balloon
    /// ride's states ride — for these states the state's own name and the
    /// signs are the direction words, there is no key), its clocks, and
    /// the edges by word. True when the machine carries the body: no
    /// patrol, no notice, no gesture of the walking class runs beside it.
    pub(super) fn step_fight(&mut self, dt: f32, lion: (f32, f32)) -> bool {
        // THE REACH IS THE RECORD'S OWN WORD, at either end of the
        // machine. His rest state answers `K_GEN1` by rising, and every
        // one of his flight states answers the same word with a way off
        // the arena; so a lion whose body meets his — which takes a jump
        // at a bird that holds the air, and is the player choosing to
        // start or to end this stage — raises that word and nothing else.
        let reached = self.reached_by(lion);
        if reached && self.fight_waits() {
            // The reach that STARTED his machine this tick is not also
            // the reach that ends it: the rise his record authored gets
            // its rows.
            self.begin_his_fight();
            return true;
        }
        let (Some(script), Some(fight)) = (&self.fight_script, &mut self.running_fight) else {
            return false;
        };
        let Some(state) = script.states.get(&fight.state) else {
            return false;
        };
        if reached {
            fight.gen1 = true;
        }
        // The animal's own fields are handed one at a time, because the
        // state and the running machine are borrowed from that same
        // animal — and that borrow IS the law: the record's state moves
        // the body, never the body the state.
        // THE RISE CARRIES HIM AND HIS CIRCLE HOLDS THE LINE HE CAME TO.
        // His circle states name no force on y and hold the line (`fly_his_
        // body`'s law); the line they hold is the one the engine stated at
        // his start (`RunningFight::lift_to` — the ground his stage is
        // fought over, less `BOSS_FLIGHT_LIFT_PX`), and the climb to it is
        // his own takeoff's rows — the height divided by their length, so
        // he stands at it as their last row ends and his picture is rising
        // all the way to it. Held, not remembered: several of his circle
        // states DO write a force on y, and left to themselves they walk
        // him back down to his rock (measured 2026-12-08 against the
        // sixteenth word's picture of where he should fly: raised to his
        // line and found again at y=233, four px off the stone). What
        // brings him back is his own vertical cap, `T`'s second word — no
        // new number, and a correction no faster than the state that
        // drifted him says he may move. His LEAVING states hold nothing:
        // the way off the arena is his record's own.
        let lift_px = self.props.boss_flight_lift_px;
        let hold_rate = if state.leaving {
            0.0
        } else if fight.state == script.rise {
            lift_px / state.seconds.max(f32::EPSILON)
        } else {
            state.cap[1]
        };
        let carry = (hold_rate > 0.0 && self.foot_line > fight.lift_to).then_some((fight.lift_to, hold_rate));
        let stage_ground = self.stage_ground;
        run_his_state(
            script,
            fight,
            state,
            &mut HisBody {
                speed_across: &mut self.speed_across,
                speed_down: &mut self.speed_down,
                centre: &mut self.centre,
                foot_line: &mut self.foot_line,
                facing: &mut self.facing,
                stage_ground,
            },
            self.props.boss_fight_seconds,
            carry,
            dt,
        );
        // HIS STATE'S WORD, handed to the row-word slot: a word about a state of
        // the level, not about an event, so it is asked through
        // `Sound::play_row_word` and never stacked on itself. Drained once per
        // tick by `combat::answer_the_animals_rows`.
        let word = fight.word.take();
        if let Some(sample) = word {
            self.row_word = Some(sample);
        }
        true
    }

    /// Start his stage by raising his rest state's own edge — the caller
    /// asked whether the reach reached him, and this is what his record
    /// makes of that: `K_GEN1 → A_START_FLY`.
    fn begin_his_fight(&mut self) {
        if !self.start_his_fight() {
            return;
        }
        log::info!(
            "the lion's body reaches the level's own bird at ({:.0},{:.0}): its rest state's own K_GEN1 rises, \
             and his fight begins",
            self.centre,
            self.foot_line
        );
    }
}

/// The animal's own fields a running state moves. They are handed over
/// together, one borrow each, because the state and its running machine are
/// borrowed from that same animal — and that borrow IS the law: the
/// record's state moves the body, never the body the state.
struct HisBody<'a> {
    speed_across: &'a mut f32,
    speed_down: &'a mut f32,
    centre: &'a mut f32,
    foot_line: &'a mut f32,
    facing: &'a mut Facing,
    /// The two ends of the ground the level laid under this bird's stone,
    /// or `None` when his level laid none: the line his stage does not
    /// cross, said at the load by `level_build::seat_the_levels_own_bird`
    /// and read back at `Creature::step_fight`. It belongs to the body
    /// because it is a place, not a law of flight.
    stage_ground: Option<(f32, f32, f32)>,
}

/// One tick of a running stage: its clocks, the body under its state's own
/// `F`/`T`/`G`, and the word its edges are asked by.
fn run_his_state(
    script: &FightScript,
    fight: &mut RunningFight,
    state: &FightState,
    body: &mut HisBody<'_>,
    fight_seconds: f32,
    carry: Option<(f32, f32)>,
    dt: f32,
) {
    fight.fought += dt;
    fight.since_bomb += dt;
    fight.left -= dt;
    fight.state_seconds += dt;
    // HIS PICTURE IS ASKED OF THAT BODY, at the speed it actually has after its
    // state's force and the arena's ends have had their say on it. A hold is not
    // a direction: his record's carrying states write no force on this axis, and
    // his picture keeps the facing it had.
    if let Some(flying) = flying_his_body(*body.speed_across) {
        fight.picture_facing = Some(flying);
    }
    fly_his_body(state, body, carry, dt);
    // THE GROUND HIS LEVEL LAID UNDER HIM IS THE LINE HIS STAGE DOES NOT
    // CROSS (the user, 2026-12-07, on where this stage belongs: "fight
    // with sep should be in the middle of vulcans with lava"; and
    // 2026-12-08, on what stops at that stage: "auto camera move should be
    // stopped and camera should follow controled baloon"). His states' own
    // legs — their `F`, their `T`, their row lengths, and the burst word
    // that walks them — are what move him, and they are not changed here;
    // what is bounded is the place, at the two ends of the polyline the
    // level drew under his stone, because the circle's legs are not
    // symmetric and a stage that is asked for 20 s of them walks the bird
    // off his own arena (measured at the flight line's first day: 690 px
    // west of the rock he was placed on, his bodies falling on ground that
    // is no part of his stage). His LEAVING states are not held: the way
    // off the arena is his record's own, and it ends out of the picture.
    if !state.leaving
        && let Some((west, _, east)) = body.stage_ground
    {
        if *body.centre < west {
            *body.centre = west;
            *body.speed_across = 0.0;
        } else if *body.centre > east {
            *body.centre = east;
            *body.speed_across = 0.0;
        }
    }
    let Some(word) = his_word(fight, state, fight_seconds) else {
        return;
    };
    if let Some((_, target)) = state.edges.iter().find(|(edge, _)| edge == word).cloned() {
        fight.state = target;
        // The new state's own rows are its own length; a state the record
        // gives no rows of its own holds until the next word. Its PICTURE
        // begins at its beginning too (`StagePicture`).
        fight.left = script.states.get(&target).map_or(0.0, |next| next.seconds);
        fight.state_seconds = 0.0;
        // …and the new state's own word is asked at the moment it begins, once
        // (`FightState::word`).
        fight.word = script.states.get(&target).and_then(|next| next.word);
    }
    fight.gen1 = false;
    fight.gen2 = false;
}

/// The body under its state's own `F`/`T`/`G`, at the same row clock every
/// other state in this game runs at.
fn fly_his_body(state: &FightState, body: &mut HisBody<'_>, carry: Option<(f32, f32)>, dt: f32) {
    // THE PHYSICS, AS THE RECORD'S STATES' OWN: a signed force per axis
    // under a per-axis cap — the same reading of `F`/`T`/`G` a balloon
    // ride's states get (`lion::ride_fly`), so one rule stands for both:
    // the speed is held inside `T` on each axis, and a `T` of 0 pins that
    // axis. None of this bird's flight states writes a 0 cap; his
    // `[A_STAY]` sits under (40,10) and every flying state under (90,10)
    // or (30,10).
    //
    // A STATE THAT WRITES NO FORCE WRITES A PLACE TO HOLD. The same
    // reading one step further: a state with no force and no gravity on
    // an axis says nothing about moving on it, and an engine that carried
    // the old speed through it had this bird climbing out of his own
    // level — `[A_START_FLY]` lifts him at up to 40 px/s and his four
    // flight states cap the vertical at 10 px/s but name no force to
    // bring him back, so he rose 40 px every interval and was out of the
    // picture inside a minute (measured the day this law was written). His
    // `[A_FLY_TR]` and `[A_FLY_TL]` write no force at all, which is the
    // record saying *hold here*: with that read his circle is the two legs
    // his cap and the engine's own word interval give him, and at
    // `BOSS_BOMB_SECONDS` the west leg and the east leg are the same
    // length — he stays over the middle of his volcanoes, where the level
    // placed him and the crown he owns stands.
    for (speed, force, limit) in [
        (&mut *body.speed_across, state.accel[0] + state.gravity[0], state.cap[0]),
        (&mut *body.speed_down, state.accel[1] + state.gravity[1], state.cap[1]),
    ] {
        if force == 0.0 {
            *speed = 0.0;
        } else {
            *speed = (-limit).max(*speed + force * dt).min(limit);
        }
    }
    // Nothing is added to his legs: his circle is the four states' own
    // lengths (0.4 s, 1.2 s, 0.4 s, 1.0 s) and their own caps. Measured
    // the day this law was written, one circuit carries him ~100 px west
    // and back: `[A_FLY_L]` reaches its cap of 90 px/s in 0.31 s of its
    // 0.4 s, `[A_FLY_TR]` then holds him at 30 px/s for its 1.2 s, and
    // the two legs back are the same numbers with the sign of the state's
    // name.
    *body.centre += *body.speed_across * dt;
    *body.foot_line += *body.speed_down * dt;
    // AND THE RISE CARRIES HIM TO THE LINE. The take-off state is the one
    // state of his that moves him up, so the engine's stated lift
    // (`BOSS_FLIGHT_LIFT_PX`) rides its rows — the height divided by their
    // length, and no past the line. CITED there: what the record's own
    // numbers carry him is 20 px, and the word of 2026-12-08 asked for
    // higher; his circle states keep what this one reached, which is their
    // no-force-on-y read as *hold here*, unchanged.
    if let Some((line, px_per_s)) = carry {
        *body.foot_line = (*body.foot_line - px_per_s * dt).max(line);
    }
    if let Some(flying) = flying_his_body(*body.speed_across) {
        *body.facing = flying;
    }
}

/// WHICH WORD ASKS AN EDGE THIS TICK: the two the engine has raised —
/// `K_GEN1`, which the lion's body reaching him raises and the fight's own
/// length raises at `BOSS_FIGHT_SECONDS` (the stated answer to "after a
/// while, it should stop", and the gap his leaf leaves by stating no
/// length: see `BOSS_FIGHT_SECONDS`) — `K_GEN2`, which the burst of the
/// body he last let go raises (`thrown::step_throws` cites it there), and
/// the record's own `AC_BREAK_NEXT`, which its rows running out raises
/// where the record writes it.
fn his_word<'a>(fight: &RunningFight, state: &'a FightState, fight_seconds: f32) -> Option<&'a str> {
    if fight.gen1 {
        Some("K_GEN1")
    } else if fight.gen2 {
        Some("K_GEN2")
    } else if fight.left <= 0.0 && state.edges.iter().any(|(word, _)| word == "AC_BREAK_NEXT") {
        Some("AC_BREAK_NEXT")
    } else if !state.leaving && fight.fought >= fight_seconds {
        Some("K_GEN1")
    } else {
        None
    }
}
