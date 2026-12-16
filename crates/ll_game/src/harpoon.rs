//! The body a fire pose throws: a bolt flying the straight line the
//! pose's name says — the only thrown body in this engine that no
//! record places.
//!
//! THE RECORD'S ABSENCE, NAMED (the census's answer 5 on the bullet
//! art, confirmed 2026-12-06, and the v0.4 order's C2): ENA.03 states
//! the throw — the five poses, `harpun.wav` on their first row, and
//! the bullet's own art carried unclaimed as `pocisk_harpun` ("the
//! bullet art no record word reaches", the census) — but it states no
//! flying body: no `POCISK` placement, no `launch` word, no `F` pair.
//! Every other thrown body this engine runs is a level's own record
//! ([`crate::thrown`] — the fruit, the egg); this one has none, so
//! its numbers are the engine's, cited at the constants here in the
//! same grammar the swim gait's and the ride's vertical boost use:
//! the record's word kept for everything it does say — the shot's
//! MOMENT is the pose's own row zero, its SOUND is the pose's own
//! `sample=` row, its DIRECTION is the line the pose's own picture
//! points its tool, and its RANGE is the engine's, the owner asking
//! it by name on 2026-12-15 — and the engine's numbers named for what
//! none gives.
//!
//! WHY NO GRAVITY: a body the water carries falls under none — every
//! physics pair of this level's own records writes `G=0,0`, the lion's
//! poses included (docs/engine-conventions.md, §The water that IS the
//! level). The bolt flies the line the pose names and stops at what
//! it meets, with the land throw's ends in the same order (it ends
//! when it meets an animal, when it meets the level's ground, faces
//! or roof, when it leaves the map, or after the guard —
//! `thrown.rs`), and no arc.
//!
//! WHAT IT COSTS is not this module's to invent: the animals pay
//! their authored `energy` through the one blow law the machete and
//! the fruit throw already use (`Creature::hit_by_lion`, one hit per
//! gesture id); the level's bodies — its `blokady=` faces, its
//! ground, its `sufity=` roof — stop it.
//!
//! WHERE ITS LINE COMES FROM: the poses draw it, the owner angles it.
//! The forward pose levels its tool along the facing; the up pose
//! holds its tool up-forward at 45° — measured off the ask-row frames
//! at the muzzle reading of 2026-12-14, 43 px along and 42 up — and
//! the down pose draws a down-forward diagonal; the owner's words of
//! 2026-12-15 put each picture on its own line. His word of
//! 2026-12-16 first lowered the FLIGHT to 25° and the same sitting
//! put it back: the flight runs the picture's line again, the 45°
//! both pose arts and the kit's diagonals are drawn at, cited at
//! `TILT_ACROSS`. The law's full citation stands at
//! `lion::fire::ShotAxis` and `bullet_picture`.

use crate::assets::LevelAssets;
use crate::combat::boxes_hit;
use crate::creatures::{LionBlow, Phase};
use crate::lion::{BODY_HALF, BODY_TOP, Facing, Lion, Muzzle, PHYS_DT, ShotAxis};
use crate::tunables::Tunables;

/// The tilted shots' line, as a share of the speed on each axis.
/// THE ANGLE IS THE PICTURE'S, AT THE OWNER'S WORD: the flight runs
/// at 45° — the same line the pose art holds its tool at (43 along,
/// 42 up, measured 2026-12-13) and the kit's two diagonal frames are
/// drawn at. CITED, NOT KEPT: for one sitting on 2026-12-16 his word
/// lowered the flight to 25° (`harpoon::TILT_ACROSS` = cos 25°,
/// `harpoon::TILT_UP` = sin 25°), and the same sitting asked the
/// projectile's angle back to the picture's 45° (docs/JOURNAL.md).
/// BOTH tilts share the one line, up and down
/// alike (the owner's word of 2026-12-15: the down shot must not go
/// straight down either — an aim up is an aim down alike; the kit's
/// third picture walks forward as it walks down, re-measured at the
/// sheet that same day). cos and sin of 45° are unit shares, so the
/// bolt keeps [`HARPOON_SPEED`] along its line (`launch`,
/// `bullet_picture`).
const TILT_ACROSS: f32 = std::f32::consts::FRAC_1_SQRT_2;
const TILT_UP: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// How hard the shot goes, px/s. ENGINE LAW at a cited absence: no
/// record states the flight (the module header). The magnitude is set
/// to outrun every body in this level — his own 90 px/s gait, the
/// drifting boxes — at a pace a player can follow across a gap, and
/// raised by a fifth at the owner's word of 2026-12-15 that the shot
/// read too slow (docs/JOURNAL.md): 10.4 px a physics tick, which
/// cannot carry a level face past a bolt (swept asks aside,
/// `docs/engine-conventions.md`, the tunnelling law). A property
/// (`tunables`, `harpoon_speed`).
pub const HARPOON_SPEED: f32 = 624.0;

/// How far a bolt may fly when it meets nothing, px along its line.
/// ENGINE LAW on `thrown::FLIGHT_GUARD`'s grammar — a body whose
/// record states no end needs the engine's — and the owner's ruling of
/// 2026-12-15 asked the limit by name (docs/JOURNAL.md): the harpoon
/// must have a limited range; a thrown body that reaches the far edge of a screen
/// reads as a beam, not a weapon. The length is the same sizing the
/// old 1.5 s time-guard carried, stated in the units of the owner's
/// order — a level of narrow passages, moving hazards, and tight gaps
/// (the second reading of the order, 2026-12-12) — half the picture's
/// width, the range a player can see an aim land in. A property
/// (`tunables`, `harpoon_range_px`).
pub const HARPOON_RANGE_PX: f32 = 480.0;

/// The unclaimed picture this family's bolt draws, found at the load
/// by ROLE and not by a name baked here: the kit's own name names the
/// same thing the poses' sound row names. `pocisk` is this engine's
/// known class-word for a bullet (`thrown.rs`), and ENA's kit is
/// `pocisk_harpun` beside the level's `harpun.wav` — the art and the
/// sound share the record's word for the weapon. A level whose poses
/// name no sample, or carry no such kit, throws an unseen bolt; the
/// load that installed the family says so.
pub fn find_bullet_art(level: &LevelAssets, sound_sample: Option<u32>) -> Option<String> {
    let word = sound_sample
        .and_then(|sample| level.manifest.sounds.get(sample as usize))
        .map(|entry| entry.name.trim_end_matches(".wav").to_owned())?;
    let hit = level.manifest.unclaimed.iter().find(|sheet| {
        let name = sheet.name.to_ascii_lowercase();
        name.contains("pocisk") && name.contains(&word.to_lowercase())
    })?;
    Some(hit.name.clone())
}

/// What the bullet kit draws for a direction: (frame, mirror). The kit
/// is three pictures, and each names the line it flies: frame 0 the
/// 12×5 horizontal bar, frame 1 the 12×13 diagonal pointing up-forward,
/// frame 2 the 6×13 diagonal pointing DOWN-forward — its ink walks
/// forward as it walks down, re-measured at the sheet 2026-12-15; the
/// first reading called it a vertical bar and drew a straight-down
/// bolt, which is the picture the owner refused the same day (
/// docs/JOURNAL.md). THE ENGINE'S CHOICE, cited: the record says which
/// art and no clock or frame order — the bolt is one moment, not a
/// cycle. The first reading (measured 2026-12-13) mistook the up
/// diagonal for a vertical bar and drew one of two bars for every
/// ask; the owner's ruling of 2026-12-15 put each picture on its own
/// line — a shot draws the picture that points where the bolt goes.
/// The art is drawn right-facing, so the mirror follows the ask's
/// facing — up-left and down-left are those diagonals flipped. The
/// owner's earlier ask — that the projectile follow the direction the
/// lion's pose points — stands unchanged: `launch` flies each of these
/// lines at the 45° both pose arts hold their tools.
pub fn bullet_picture(axis: ShotAxis) -> (usize, bool) {
    match axis {
        ShotAxis::Across(side) => (0, side == Facing::Left),
        ShotAxis::Up(side) => (1, side == Facing::Left),
        ShotAxis::Down(side) => (2, side == Facing::Left),
    }
}

/// One bolt in the water: its place, the velocity the pose's name
/// said, the direction that pose was asked with (which frame the kit
/// draws — a straight-down velocity carries no side, so the ask is
/// kept, not read back), the id that keeps its hit one hit, and the
/// guard's clock.
#[derive(Clone, Copy, Debug)]
pub struct Bolt {
    centre: f32,
    line: f32,
    vx: f32,
    vy: f32,
    axis: ShotAxis,
    id: u32,
    flown: f32,
}

impl Bolt {
    /// Launch: the body leaves where the POSE'S OWN PICTURE puts its
    /// tool — the point the ask-row frame's ink reaches along the facing
    /// and above the foot line, whichever way that pose's name says the
    /// shot travels (`lion::fire::FireFamily::muzzles`, `the_tools_point`:
    /// the owner's law of 2026-12-13, asked which law the harpoon follows,
    /// "Leave the picture, not the body", read off his word of 2026-12-14
    /// that it must be the harpoon's own point and not the picture's
    /// middle: *"The harpoon projectile appears too high, it should shoot
    /// out of the harpoon tip"*). `muzzle` is what the load measured off
    /// that frame; the body's own numbers are the fallback only for a pose
    /// whose art this bundle does not carry, which no level of this
    /// repository does (the debug line at the load says so if one ever
    /// did). The point is drawn on the side he faces, so a shot going up
    /// or down leaves from the tool in his hands too — it is his hands, not
    /// the middle of his body, that throw it.
    pub fn launch(lion: &Lion, axis: ShotAxis, muzzle: Option<Muzzle>, id: u32, props: &Tunables) -> Self {
        let (across, up) = muzzle.map_or((BODY_HALF, None), |muzzle| (muzzle.across, muzzle.up));
        let up = up.unwrap_or(BODY_TOP / 2.0);
        let (side, vx, vy) = match axis {
            ShotAxis::Across(Facing::Right) => (Facing::Right, 1.0, 0.0),
            ShotAxis::Across(Facing::Left) => (Facing::Left, -1.0, 0.0),
            // The up pose tilts up-forward toward the side he holds
            // the tool (the axis carries his facing from `ask_shot`),
            // at the 45° the pose art and the kit's diagonals are
            // drawn at — the owner's ask of 2026-12-16 back to the
            // picture's line after one sitting at 25°, cited on
            // `TILT_ACROSS`. The down pose mirrors
            // it down-forward, the owner's word of 2026-12-15 (
            // docs/JOURNAL.md) — and its picture is the kit's
            // down-forward diagonal, which the first reading of that
            // kit had called a vertical bar (the re-measurement is
            // cited on `bullet_picture`).
            ShotAxis::Up(Facing::Right) => (Facing::Right, TILT_ACROSS, -TILT_UP),
            ShotAxis::Up(Facing::Left) => (Facing::Left, -TILT_ACROSS, -TILT_UP),
            ShotAxis::Down(Facing::Right) => (Facing::Right, TILT_ACROSS, TILT_UP),
            ShotAxis::Down(Facing::Left) => (Facing::Left, -TILT_ACROSS, TILT_UP),
        };
        let (vx, vy) = (vx * props.harpoon_speed, vy * props.harpoon_speed);
        let (across, line) = (
            match side {
                Facing::Right => across,
                Facing::Left => -across,
            },
            lion.foot_line - up,
        );
        Self { centre: lion.centre + across, line, vx, vy, axis, id, flown: 0.0 }
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    /// Where it is, for the draw: centre, line, and the direction it
    /// was asked with — which frame the kit draws (`bullet_picture`).
    /// The direction is the ask's own, carried from `launch`, because
    /// the drawn picture and the side it mirrors are the ask's
    /// answer, not something the velocity can be asked back.
    pub fn pose(&self) -> (f32, f32, ShotAxis) {
        (self.centre, self.line, self.axis)
    }

    /// The box it reaches with — the kit's own bar, a few px at
    /// most: the bolt meets what its picture touches, and on a tilted
    /// line it is the drawn bar that meets it, tilt carried by the
    /// path (`bullet_picture`).
    pub fn reach(&self) -> (f32, f32, f32, f32) {
        let (centre, line, axis) = self.pose();
        let (half_across, half_down) = match axis {
            ShotAxis::Across(_) => (6.0, 3.0),
            ShotAxis::Up(_) | ShotAxis::Down(_) => (3.0, 6.0),
        };
        (centre - half_across, line - half_down, centre + half_across, line + half_down)
    }

    /// Still flying: the guard not spent and no meeting had.
    fn flying(&self) -> bool {
        self.flown < f32::MAX
    }

    /// The meeting spends the body — the land throw's own law, "it
    /// ends when the body meets what it was thrown at".
    fn spent(&mut self) {
        self.flown = f32::MAX;
    }
}

/// What one physics tick does to the bolts in the water: move, ask
/// what they meet, end what met. The asks in the order `thrown.rs`
/// states its own ends — the animals first (the one blow law the
/// machete and the fruit use; the animal's authored `energy` is the
/// only number it costs), then the level's faces, ground and roof,
/// then the map's edges and the guard. Between the animals and the
/// faces stand the set pieces a bolt is AIMED at — ENA's wall and its
/// marked target (`gadgets::answer_shot`): they are asked first
/// because the wall's own face is among the faces below, and a face
/// that swallows a bolt can never be asked what the bolt was aimed
/// Mutable world entities a harpoon bolt can interact with during a physics tick.
pub(crate) struct BoltTargets<'a> {
    pub creatures: &'a mut [crate::creatures::Creature],
    pub gadgets: &'a mut [crate::gadgets::Gadget],
}

/// Immutable level/viewport environment consulted while stepping harpoon bolts.
pub(crate) struct BoltStepEnv<'a> {
    pub level: &'a LevelAssets,
    pub terrain: &'a crate::terrain::Terrain,
    pub roofs: &'a [(f32, f32, f32)],
    pub view_left: f32,
    pub props: &'a Tunables,
}

/// at. A machine that answers nothing does not stop the bolt either:
/// the target once its chain has run out is passed through, and what
/// stops the bolt there is the level's face behind it — which is the
/// record's own three-shot order (two met bolts walk the target's
/// keyed lines, the third meets the wall's gate).
pub(crate) fn step_bolts(bolts: &mut Vec<Bolt>, targets: &mut BoltTargets<'_>, env: &BoltStepEnv<'_>) {
    let BoltTargets { creatures, gadgets } = targets;
    let BoltStepEnv { level, terrain, roofs, view_left, props } = *env;
    let objects = &level.manifest.objects;
    for bolt in bolts.iter_mut() {
        if !bolt.flying() {
            continue;
        }
        bolt.flown += PHYS_DT;
        let (prev_x, prev_line) = (bolt.centre, bolt.line);
        bolt.centre += bolt.vx * PHYS_DT;
        bolt.line += bolt.vy * PHYS_DT;
        let reach = bolt.reach();
        // An animal in the picture, reached: one hit, the gesture's
        // id keeping it one (`hit_by_lion`'s own law), the force the
        // engine's throw law already carries (`lion_contact_damage`,
        // what the fruit throw pays).
        for creature in creatures.iter_mut() {
            if !creature.in_the_picture(view_left) || creature.phase() == Phase::Dying {
                continue;
            }
            if !boxes_hit(reach, creature.body_box()) {
                continue;
            }
            if creature.hit_by_lion(bolt.id, props.lion_contact_damage, LionBlow::Thrown) {
                log::info!(
                    "the bolt from ({prev_x:.0},{prev_line:.0}) reaches the {} at ({:.0},{:.0}){}",
                    crate::kind_of(objects, creature.src_index),
                    creature.centre,
                    creature.foot_line,
                    if creature.phase() == Phase::Dying { " and it goes down" } else { "" }
                );
                bolt.spent();
            }
        }
        if !bolt.flying() {
            continue;
        }
        // The set piece the bolt was aimed at, asked before any face —
        // the whole law is `ask_the_set_pieces` below.
        if ask_the_set_pieces(bolt, (prev_x, prev_line), gadgets, objects, level) {
            bolt.spent();
        }
        if !bolt.flying() {
            continue;
        }
        // The level's own surfaces — faces, ground, roof — in the
        // order `meets_the_levels_surface` states.
        if meets_the_levels_surface(bolt, (prev_x, prev_line), terrain, roofs) {
            bolt.spent();
            continue;
        }
        // The map's edges and the range guard — the throw's own ends.
        let (width, height) = crate::level_build::world_size(level);
        if bolt.centre < 0.0
            || bolt.centre > width
            || bolt.line < 0.0
            || bolt.line > height
            || props.harpoon_speed * bolt.flown > props.harpoon_range_px
        {
            bolt.spent();
        }
    }
    bolts.retain(|bolt| bolt.flying());
}

/// Where a bolt stood on the tick before this one: every meet question
/// here reads ONE sweep of the bolt, never two positions, so the pair
/// travels as one value (the parameter law of AGENTS.md — five at most,
/// cohesive arguments grouped).
type Previous = (f32, f32);

/// The level's surfaces a bolt can end at, asked in the order the
/// throw's own ends are stated: the level's FACES, asked of the swept
/// path — the same `wall_ahead` the walk and the swim ask, at the
/// bolt's band; then the level's ground going down and its
/// `sufity=` roof going up — the same records the swimmer is stopped
/// at. True is what the caller pays with: the meet spends the body.
fn meets_the_levels_surface(
    bolt: &Bolt,
    previous: Previous,
    terrain: &crate::terrain::Terrain,
    roofs: &[(f32, f32, f32)],
) -> bool {
    let (prev_x, prev_line) = previous;
    // Only ask the level's VERTICAL faces along travel that crosses
    // them: an `Across` bolt sweeps its faces and a tilt bolt sweeps
    // both axes at once — the `vx != 0` gate refuses only a body that
    // could meet no face at all.
    if bolt.vx != 0.0 && terrain.wall_ahead(prev_x, bolt.centre, 1.0, bolt.line - 3.0, bolt.line + 3.0).is_some() {
        return true;
    }
    // The level's ground going down and its `sufity=` roof going
    // up — the same records the swimmer is stopped at.
    if bolt.vy > 0.0 && terrain.surface_below(bolt.centre, prev_line, bolt.line).is_some() {
        return true;
    }
    bolt.vy < 0.0
        && roofs
            .iter()
            .any(|roof| crate::level::CeilingSpan::from_tuple(*roof).crossed_upward(bolt.centre, prev_line, bolt.line))
}

/// The set pieces a bolt is AIMED at, asked before the level's faces —
/// ENA.03's wall and its marked target (`gadgets::answer_shot`): they
/// stand before the faces because the wall's own face is among them,
/// and a face that swallows a bolt can never be asked what the bolt
/// was aimed at. The nearer meet first, and of two meets on one face —
/// the target's 94×69 rock drawn ON the wall's face, both west edges
/// measured at x=1807 — the smaller surface meets first, because the
/// picture says that surface is the one in front. At the marked place
/// a bolt asks EVERY machine of the set piece it meets, nearest first:
/// the target walks its keyed line and the wall behind it opens or
/// advances its crumble stage on the same press (the owner's ask of
/// 2026-12-15 that the first shot change the wall's state, against
/// the first reading's one-answer-per-bolt, cited here). A machine
/// that is asked nothing — the mark once its one line has run and it
/// is gone — lets the bolt go on. One met press, one answer each; the
/// answering meeting spends the body, as every meet does — true is
/// what the caller pays with.
///
/// THE WALL ANSWERS ONLY ITS MARK. The owner's ruling of 2026-12-15
/// (docs/JOURNAL.md, the follow-up at the same set piece): the wall is
/// destroyed only by shots at the round target — a bolt that meets the
/// rock anywhere outside that marked place asks the wall nothing, and
/// what spends it there is the face, silently. The zone is the mark's
/// own record, not its mood: the box the target's first state draws,
/// read whether the plate still stands or has already gone — the
/// bullseye stays painted on the wall after the plate is shot out
/// (his follow-up that only shots to the round target destroy it,
/// cited against the wall's own gate, which took a bolt anywhere it
/// met before this law). A wall no level marks keeps the old law and
/// answers its gate as written.
fn ask_the_set_pieces(
    bolt: &Bolt,
    previous: Previous,
    gadgets: &mut [crate::gadgets::Gadget],
    objects: &[ll_format::manifest::PlacedObject],
    level: &LevelAssets,
) -> bool {
    let (prev_x, prev_line) = previous;
    let reach = bolt.reach();
    let marks = wall_mark_zones(level, objects);
    let mut meets: Vec<((f32, f32), usize)> = Vec::new();
    for (index, gadget) in gadgets.iter().enumerate() {
        let Some(object) = objects.get(gadget.src_index) else {
            continue;
        };
        let Some(body) = aim_surface(level, &marks, gadget, object) else {
            continue;
        };
        if !boxes_hit(reach, body) {
            continue;
        }
        if !marks.is_empty()
            && crate::gadgets::is_wall_rock(&object.kind)
            && !marks.iter().any(|(_, zone)| boxes_hit(reach, *zone))
        {
            continue;
        }
        let near = if bolt.vx != 0.0 {
            (if bolt.vx > 0.0 { body.0 } else { body.2 }) - prev_x
        } else {
            (if bolt.vy > 0.0 { body.1 } else { body.3 }) - prev_line
        }
        .abs();
        meets.push(((near, (body.2 - body.0) * (body.3 - body.1)), index));
    }
    meets.sort_by(|((near_a, area_a), _), ((near_b, area_b), _)| {
        near_a.total_cmp(near_b).then(area_a.total_cmp(area_b))
    });
    let mut asked_any = false;
    for (_, index) in meets {
        let object = &objects[gadgets[index].src_index];
        if gadgets[index].answer_shot(object) {
            log::info!(
                "the bolt from ({prev_x:.0},{prev_line:.0}) meets the {} at its face and its state walks",
                crate::kind_of(objects, gadgets[index].src_index)
            );
            asked_any = true;
            // ONE TAP, ONE STATE CHANGE EACH: at the marked place the
            // bolt was aimed at the set piece as a whole — the owner's
            // ask of 2026-12-15 that the first shot change the wall's
            // state (docs/JOURNAL.md), against this function's first
            // reading where the mark alone answered and the wall
            // waited for its own next bolt. Nearest first still
            // holds — the target's line walks before the wall's —
            // but the wall behind an answered mark opens its gate on
            // the same press; what spends the bolt is the asking,
            // once.
        }
    }
    asked_any
}

/// A marked place: the placement that marks it and the zone its aim
/// answers to (`wall_mark_zones`, `aim_surface`).
type MarkZone = (usize, (f32, f32, f32, f32));

/// THE SURFACE EACH HALF OF THE SET PIECE IS MET AT — the aim is asked
/// of what the world STANDS, not of what the picture's box is. A wall
/// rock is met at its closed column: the same lines every body is stopped
/// by (`surfaces::wall_faces`, `close_the_column`, the stair the wall
/// stands in included). Asked of the picture box instead, a bolt thrown
/// at a wall whose column reaches further out than its art is spent at
/// the face a hundred-odd pixels short of the art and never reaches the
/// machine at all — the owner's three blocking lines of 2026-12-15 would
/// stand blocked and be unanswerable. The mark is met at the ZONE its
/// place marks: the bullseye is painted ON the wall's face, so the band
/// of face it marks is the surface in front (`wall_mark_zones`: its
/// picture box widened to the column). A family member with neither — a
/// wall no level closes a column on — keeps the record's picture box.
fn aim_surface(
    level: &LevelAssets,
    marks: &[MarkZone],
    gadget: &crate::gadgets::Gadget,
    object: &ll_format::manifest::PlacedObject,
) -> Option<(f32, f32, f32, f32)> {
    let picture = || crate::gadgets::state_box(level, object, gadget.state_index());
    match crate::level::ObjectRole::classify_kind(&object.kind) {
        crate::level::ObjectRole::WallRock => {
            drawn_column(level, gadget.src_index, object, gadget.state_index()).or_else(picture)
        }
        crate::level::ObjectRole::WallTarget => {
            marks.iter().find(|(mark, _)| *mark == gadget.src_index).map(|(_, zone)| *zone).or_else(picture)
        }
        _ => None,
    }
}

/// The zones a wall's round target marks, each with the placement that
/// marks it: every wall-target placement's FIRST-state picture box,
/// standing or gone alike — the bullseye the aim must land in. Empty
/// when the level marks no target, and with it the wall's own gate
/// stands uncited (`ask_the_set_pieces`).
///
/// THE ZONE IS THE TARGET'S PICTURE AND THE MARKED BAND OF THE WALL IT
/// ANIMATES ON. The owner's follow-up at the set piece (2026-12-15,
/// docs/JOURNAL.md) named the round target as the only thing that
/// destroys the wall — this function's first reading took that as the
/// mark's picture box and nothing else, at the post the record stands
/// it at; the same owner's next ask refused that narrowness, pointing
/// at the wall's lower band — wider than the plate, the slab band
/// under and beside it — and asking that a shot there change the
/// wall's state too (his words at docs/JOURNAL.md). So the zone is
/// the mark's first-state box WIDENED TO THE WALL'S OWN DRAWN COLUMN:
/// the mark's line its top, the column's foot its bottom, the two
/// outer edges its sides (`drawn_column`). In ENA.03 that is the
/// plate at x=1 807…1 901 carried out to the column's x=1 945 and
/// down to the foot at y=525 — the band his boxes marked. What is
/// refused stays refused: any line ABOVE the mark, over the whole rest
/// of the column. The mark's state boxes after an answer moved or
/// shrank them are still not asked (every placement's FIRST state,
/// standing or retired alike: the place a mark was painted is the
/// place the aim answers for the whole run).
///
/// THE ZONE REACHES A BODY'S OWN SHOT LINE: a body stood level with the
/// mark throws its bolt half a body ABOVE its own line — the muzzle the
/// tool's pose draws is 10.5 px over the line — so the zone's top is the
/// mark's line grown by a body half (`crate::lion::BODY_HALF`, the same
/// growth the mount's meet mark carries). Measured at ENA.03 on
/// 2026-12-15: a bolt thrown from foot line 450 meets the wall at 440,
/// 14 px over the plate's own 454, and the owner's scenario asked that
/// shot be answered. The high-line refusal of the same owner's list stays
/// refused — a bolt across the column at y=181 is 241 px over this line.
fn wall_mark_zones(level: &LevelAssets, objects: &[ll_format::manifest::PlacedObject]) -> Vec<MarkZone> {
    let walls: Vec<(f32, f32, f32, f32)> = objects
        .iter()
        .enumerate()
        .filter(|(_, object)| crate::gadgets::is_wall_rock(&object.kind))
        .filter_map(|(index, object)| drawn_column(level, index, object, 0))
        .collect();
    objects
        .iter()
        .enumerate()
        .filter(|(_, object)| crate::gadgets::is_wall_target(&object.kind))
        .filter_map(|(mark, object)| crate::gadgets::state_box(level, object, 0).map(|mark_box| (mark, mark_box)))
        .map(|(mark, mark_box)| match walls.iter().find(|wall_column| boxes_hit(mark_box, **wall_column)) {
            Some((left, _, right, bottom)) => (
                mark,
                (
                    mark_box.0.min(*left),
                    // The shot-line growth above, and why the bottom and
                    // sides are the column's: the wall's foot and its two
                    // outer faces.
                    mark_box.1 - crate::lion::BODY_HALF,
                    mark_box.2.max(*right),
                    mark_box.3.max(*bottom),
                ),
            ),
            None => (mark, mark_box),
        })
        .collect()
}

/// The standing wall's drawn column at the state it wears: the side faces
/// that state stands and the foot they reach — the same geometry every
/// body is blocked by (`surfaces::wall_faces`, `close_the_column`). Asked
/// of the faces and not the state's picture box because the faces are the
/// stone as the world stands it: ENA.03's plate picture is 94 px wide
/// and the column it is painted on is 138 — and the stair the level
/// stands in front of that column widens it to 382 (`stair_west_line`) —
/// so the band the owner marked at his window is that wider stone, not
/// the narrower plate.
fn drawn_column(
    level: &LevelAssets,
    index: usize,
    object: &ll_format::manifest::PlacedObject,
    state: usize,
) -> Option<(f32, f32, f32, f32)> {
    let faces = crate::gadgets::wall_faces(level, index, object, state);
    let left = faces.iter().map(|face| face.face).fold(f32::INFINITY, f32::min);
    let right = faces.iter().map(|face| face.face).fold(f32::NEG_INFINITY, f32::max);
    let bottom = faces.iter().map(|face| face.bottom).fold(f32::NEG_INFINITY, f32::max);
    (left.is_finite() && right.is_finite() && bottom.is_finite()).then_some((left, 0.0, right, bottom))
}

#[cfg(test)]
mod tests;
