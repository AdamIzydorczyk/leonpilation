//! Polyline, rope, grown-plant, climb-zone, and wall-face surface geometry for
//! level gadgets.

use super::{
    Gadget, is_a_solid_plant, is_climbable, is_painted_atmosphere, is_plant, is_wall_family, is_wall_rock, wall_is_down,
};
use crate::assets::LevelAssets;
use crate::frame_box;
use crate::lion::{ClimbZone, Lion};
use crate::mechanics::solid_word;
use crate::present::sheet_frame;
use crate::terrain::Wall;
use crate::tunables::Tunables;
use ll_format::manifest::{PlacedObject, PointI32};

/// The authored line's surface under `across`: its height there, and where
/// on the line that stands as a fraction of the line's LENGTH — `0.0`
/// at the first authored point, `1.0` at the last. `None` past either
/// end, EXCEPT past the last one up to `runs_to`: see
/// [`line_runs_to`], which is where a rope's surface is read on past
/// the point the record stopped writing. The walk is the one
/// `feet_on_polyline` walks, so the surface a spring reads and the
/// surface the terrain laid are the same line.
pub(super) fn line_under(polyline: &[PointI32], across: f32, runs_to: f32) -> Option<(f32, f32)> {
    let total_length: f32 = polyline
        .windows(2)
        .map(|segment| ((segment[1].left - segment[0].left) as f32).hypot((segment[1].top - segment[0].top) as f32))
        .sum();
    if total_length <= 0.0 {
        return None;
    }
    let mut along = 0.0;
    for segment in polyline.windows(2) {
        let (from_across, from_line) = (segment[0].left as f32, segment[0].top as f32);
        let (to_across, to_line) = (segment[1].left as f32, segment[1].top as f32);
        if from_across != to_across && across >= from_across.min(to_across) && across <= from_across.max(to_across) {
            let fraction = (across - from_across) / (to_across - from_across);
            return Some((
                from_line + (to_line - from_line) * fraction,
                (along + fraction * (to_across - from_across).hypot(to_line - from_line)) / total_length,
            ));
        }
        along += (to_across - from_across).hypot(to_line - from_line);
    }
    // Past the authored end: the SAME line, read on along the direction
    // of its last authored point, to `runs_to`. The fraction keeps the
    // record's scale — `1.0` stays the last point the level wrote, and
    // what runs past it is above 1.0, which is exactly how `spring_stop`
    // names that part (see `SPRING_STOP`).
    let (previous_point, last_point) = (&polyline[polyline.len() - 2], &polyline[polyline.len() - 1]);
    let (from_across, from_line) = (previous_point.left as f32, previous_point.top as f32);
    let (to_across, to_line) = (last_point.left as f32, last_point.top as f32);
    let direction = (to_across - from_across).signum();
    if direction == 0.0 || (across - to_across) * direction <= 0.0 || (across - runs_to) * direction > 0.0 {
        return None;
    }
    let fraction = (across - from_across) / (to_across - from_across);
    let segment_length = (to_across - from_across).hypot(to_line - from_line);
    Some((to_line + (to_line - from_line) * (fraction - 1.0), 1.0 + (fraction - 1.0) * segment_length / total_length))
}

/// How far a spring's line runs, in world x: `runs_to` for
/// [`line_under`]. The record's own last point when `spring_stop` stops
/// at it (`1.0`), and past it, along the record's own direction, as far
/// as the picture draws the bend (`SPRING_STOP` above 1.0 — the law and
/// the record it overrides are on that constant).
pub(super) fn line_runs_to(polyline: &[PointI32], stop: f32) -> f32 {
    let (left_end, right_end) = (polyline[0].left as f32, polyline[polyline.len() - 1].left as f32);
    left_end + stop * (right_end - left_end)
}

/// The surface a roped spring gives at `across` this tick: the line its
/// PICTURE is drawing under him, and where that stands on the authored
/// line as a fraction of it.
///
/// THE SURFACE IS THE PICTURE, NOT THE ARRAY (2026-12-04, the user at
/// this rope: "bumping surface shouldnt by flat it should follow the
/// line shape(be lower)"). WHAT THE RECORD SAYS: `collision` is two
/// points, `(490,235)…(695,230)` — a straight line, and the engine put
/// his feet on it. WHAT ITS ART DRAWS: at EVERY x of the span this
/// engine throws from the rope hangs 17-24 px BELOW that line, and by a
/// different amount at every x — its drawn upper edge stands at y≈250
/// at x=630, y≈253 at x=730, y≈252 at x=780, against the authored
/// line's y≈234, 229, 228. That is the report: a lion standing on a
/// line the level never drew, ~20 px above his rope, while the picture
/// bent under him.
///
/// So the height is read from the art — `rope_art` reads each frame the
/// machine can draw once, when the bundle loads — at the frame the
/// machine's own row clock is playing, which is the same frame the draw
/// path is drawing: the picture and the surface are one reading of one
/// sheet and cannot fall out of step. His feet go on the drawn UPPER
/// edge, because that is where feet rest and it is the edge every other
/// reading of this art takes (`SPRING_START`/`SPRING_STOP`, and the
/// straightness measurement that licensed reading the authored line on
/// to its second knot).
///
/// This is an override of that record's HEIGHT and nothing else: the
/// authored line still decides WHERE a rope's surface exists — its two
/// ends, `line_runs_to`, and what the span fractions mean, the knot law
/// above. And where the picture gives nothing to stand on — this
/// repository carries no art for the record, or the frame draws no rope
/// at this x — the authored line is the surface, exactly as before.
/// `the_ropes_surface_is_the_line_its_picture_draws` reads the cooked
/// sheet the other way round, by column, and refuses if the two
/// readings diverge or if this engine drifts back onto the array.
pub(super) fn rope_surface(
    gadget: &Gadget,
    object: &PlacedObject,
    art: Option<&crate::rope_art::RopeArt>,
    across: f32,
    props: &Tunables,
) -> Option<(f32, f32)> {
    let (authored, at) = line_under(&object.collision, across, line_runs_to(&object.collision, props.spring_stop))?;
    let frame = gadget.current_frame(object).0;
    let drawn = art.and_then(|art| art.surface(gadget.state_index(), frame, across));
    Some((drawn.unwrap_or(authored), at))
}

/// Whether `feet_line` stands on a point of this authored polyline —
/// the same one-way surface `Terrain::add_platforms` put down.
/// Feet on this polyline — his feet are at `across`, `feet_line`, and the surface at
/// that x is one his body stands ON. `tolerance` is how far BELOW that surface his
/// feet may be and still count, and the engine asks with its own standing
/// question, one step (`lion::STEP_TOL`) — the same band `Terrain::support`
/// walks a body across and the claim law already uses (`terrain::CLAIM_TOL`).
/// ABOVE the surface only `EXACT_PX` counts: the difference between a body a
/// surface holds and a body something else holds is which side of the surface
/// its feet are on.
///
/// - Walking west along the plant at (1308,575), his feet stood 5 px INTO its
///   picture at x=1214 — mid-step on a sloped surface, which the engine allows
///   him on every other surface. The exact reading called that a brush of the
///   leaves, asked `A_SHAKE`, and for the 0.9 s of its rows the branch refused
///   every jump made on it: "bouncable branches shoud make posible throw up not
///   only at part on end of branch close leafs, from middle of branch to end
///   should make bounce" (2026-12-05). A walk of a branch is a stand on it.
/// - Standing on the level's walkway at (1330,569), his feet are 5.5 px ABOVE
///   that plant's own line, held up by the level's floor. A plant under a floor
///   is not a trampoline under it: the floor's landing is not the branch's
///   landing (`a_grown_branch_under_the_levels_ground_is_the_ground_a_body_
///   stands_on` keeps that reading; the walking law of 2026-12-05, that the
///   plant claims the place it is laid in, still stands).
pub(super) const EXACT_PX: f32 = 2.0;

pub(super) fn feet_on_polyline(polyline: &[PointI32], across: f32, feet_line: f32, tolerance: f32) -> bool {
    polyline.windows(2).any(|segment| {
        let (from_across, from_line) = (segment[0].left as f32, segment[0].top as f32);
        let (to_across, to_line) = (segment[1].left as f32, segment[1].top as f32);
        from_across != to_across && across >= from_across.min(to_across) && across <= from_across.max(to_across) && {
            let fraction = (across - from_across) / (to_across - from_across);
            let surface = from_line + (to_line - from_line) * fraction;
            feet_line - surface <= tolerance && surface - feet_line <= EXACT_PX
        }
    })
}

/// Every grown plant in play, with the picture its bundle draws. The chain law
/// (`ends_the_flight`, `feet_on_a_plant`) has to ask about the plants TOGETHER:
/// standing on one branch is not the end of the flight to the branch below it.
pub(super) fn grown_plants<'a>(
    gadgets: &[Gadget],
    level: &'a LevelAssets,
) -> Vec<(&'a PlacedObject, Option<&'a crate::plant_art::PlantArt>)> {
    gadgets
        .iter()
        .filter_map(|gadget| {
            let object = level.manifest.objects.get(gadget.src_index)?;
            is_plant(&object.kind).then(|| (object, level.plant_pictures.get(&gadget.src_index)))
        })
        .collect()
}

/// A GROWN PLANT BECOMES GROUND, AND ITS GROUND IS THE BRANCH IT DRAWS.
/// `[A_GROW]`'s rows END at the grown shape — and that shape IS the
/// platform the level raised the lion up to (the user, 2026-12-03:
/// "make the JBRANCH plants grow so the lion can jump on them"). The
/// boulder's `A_STAND` set this engine's precedent for a platform
/// that appears during play: `Terrain::add_platforms`, the palm
/// crown's own one-way surface. The hand-off out of `A_GROW` is the
/// one edge it happens at — laid once, not re-laid every tick.
///
/// WHICH line it lays is [`plant_surface`]: the record's `collide` line was
/// this engine's first answer, and ZARIA.02's three plants say it is the
/// wrong one — see [`crate::plant_art`] for the measurements and the three
/// reports that overrode it.
pub(super) fn lay_grown_plant(
    object: &PlacedObject,
    was_state: &str,
    state: usize,
    art: Option<&crate::plant_art::PlantArt>,
    terrain: &mut crate::terrain::Terrain,
) {
    let grown_up = is_plant(&object.kind)
        && was_state == "A_GROW"
        && object.anims[state].state != "A_GROW"
        && object.collision.len() >= 2;
    if grown_up {
        terrain.add_platforms(&[plant_surface(object, art)]);
        log::info!("the plant at ({},{}) stands: its grown picture is ground", object.pos.left, object.pos.top);
    }
}

/// THE SURFACE A GROWN PLANT LAYS: the top edge its grown picture draws,
/// read once when the bundle loaded (`crate::plant_art`); the `collide`
/// polyline its record carries is the fallback for any plant whose art
/// gives no edge — a test fixture, a sheet this repository does not carry.
/// One source, asked three ways: laying the platform, reading whether a
/// body stands on it (`spring_the_jump`), and reading whether a body is
/// merely brushing its leaves (`plant_body_asks`). A picture and a record
/// that disagree cannot be answered twice with two different answers.
pub(crate) fn plant_surface(object: &PlacedObject, art: Option<&crate::plant_art::PlantArt>) -> Vec<PointI32> {
    art.map(|art| art.surface()).unwrap_or_else(|| object.collision.clone())
}

/// WHICH PART OF A GROWN PLANT THROWS: the run its own throw picture bends
/// (`plant_art::PlantArt::spring_span`). `None` — ask the whole surface —
/// when its art draws no throw to measure: a test fixture, a sheet this
/// repository does not carry, a record with no `A_JUMP` rows. The same
/// fallback shape as `plant_surface`, for the same reason: a machine whose
/// art is not here still answers what the record says it answers.
pub(crate) fn plant_throw_span(art: Option<&crate::plant_art::PlantArt>) -> Option<(f32, f32)> {
    art.and_then(|art| art.spring_span())
}

/// ENDS THE FLIGHT WHERE HIS FEET FIND THE LEVEL'S OWN GROUND — the plants in
/// play asked as ONE question, because standing on one branch must not read as
/// "the flight is over" to the branch below it. This is the end of "branches
/// must be use in order… on fail lion must start on first" (2026-12-05): once
/// he stands on the level again his history holds no throw, so the only branch
/// that answers an arrival is the one with no branch before it, and the stair
/// starts over at its first step. Called once a tick by `tick_gadgets` before
/// any plant is asked; anything asking a plant by hand calls it too, and that
/// is the order the pins run.
pub(crate) fn ends_the_flight(lion: &mut Lion, plants: &[(&PlacedObject, Option<&crate::plant_art::PlantArt>)]) {
    if lion.grounded() && !feet_on_a_plant(lion, plants) {
        lion.thrown_from = None;
    }
}

/// Are his feet on ANY grown plant's surface — the surface that plant's throw
/// is asked on, the same line `spring_the_jump` reads.
pub(crate) fn feet_on_a_plant(lion: &Lion, plants: &[(&PlacedObject, Option<&crate::plant_art::PlantArt>)]) -> bool {
    plants.iter().any(|(object, art)| feet_on_this_plant(lion, object, *art))
}

/// Are his feet on THIS plant's own surface? Its art lays the line and the
/// `Terrain` holds him on it, so this is the one question "is he standing
/// on it" asks — the water law (`the_water_lands_on`) and the chain law
/// (`ends_the_flight`) both ask it and must get the same answer.
pub(super) fn feet_on_this_plant(lion: &Lion, object: &PlacedObject, art: Option<&crate::plant_art::PlantArt>) -> bool {
    is_plant(&object.kind)
        && object.collision.len() >= 2
        && feet_on_polyline(&plant_surface(object, art), lion.centre, lion.foot_line, crate::lion::STEP_TOL)
}

/// WHICH OF ITS THREE DEFLECTIONS A LANDING ASKS (2026-12-04, the user,
/// at the same rope: "in cooked graphic there are 3 rope deflection
/// formats that should be different dependly of possition").
///
/// WHAT THE RECORD SAYS: `[A_IDLE]` keys three gestures — `A_JUMP1(1)=
/// K_GEN1`, `A_JUMP2(1)=K_GEN2`, `A_JUMP3(1)=K_GEN3` — on three sheets
/// (`jrope_bat3/2/1`), each six rows on the same clock, each ending
/// `AC_BREAK_NEXT` back to the rest. The record never says which of the
/// three a landing asks. This engine asked only `K_GEN2`, reading it as
/// the grown branch's landing key (`spring_the_jump`: the lion's own
/// jump is the level's second condition) — and that is why every landing
/// at every x drew one bend, which is the report.
///
/// WHAT ITS ART SAYS: the three formats are the SAME gesture drawn at
/// three places on the line. Read off the sheets, their deepest rows
/// hang 77 px (`jrope_bat1`, `A_JUMP3`), 76 px (`jrope_bat2`,
/// `A_JUMP2`) and 78 px (`jrope_bat3`, `A_JUMP1`) below their own rest
/// picture, with their centres of deflection at x≈703, 712 and 719 —
/// one format bending left of the sag's middle, one at it, one right of
/// it. So the engine asks the format whose art bends NEAREST the place
/// his feet met the line, reading `rope_art::RopeArt::bend`, which is
/// measured from the level's own sheets when the bundle loads: no table
/// of positions is written here, and `the_ropes_three_deflections_answer_
/// three_places` refuses it if the sheets stop disagreeing or the ask
/// stops following them. All three are gestures the level itself keyed
/// to its own condition and none has another client — the pour owns no
/// rope (`is_cans_machine` refuses `JROPE`) and a body asks this family
/// nothing by touch (`body_never_asks`) — so a landing is what all three
/// keys wait for, and the landing is the one question the engine asks.
///
/// With no picture to measure — a test fixture, or a record whose art
/// this repository does not carry — the engine asks the record's own
/// middle gesture, `K_GEN2`: the reading before the art was read, and
/// what keeps a rope with no sheet answerable at all.
pub(super) fn deflection_ask<'a>(
    object: &'a PlacedObject,
    art: Option<&crate::rope_art::RopeArt>,
    at_across: f32,
) -> &'a str {
    let nearest = art.zip(object.anims.first()).and_then(|(art, rest)| {
        rest.transitions
            .iter()
            .filter(|(_, cond)| cond.starts_with("K_GEN"))
            .filter_map(|(target, cond)| {
                let state = object.anims.iter().position(|anim| &anim.state == target)?;
                Some((art.bend(state)?, cond.as_str()))
            })
            .min_by(|(near_bend, _), (far_bend, _)| {
                (near_bend - at_across).abs().total_cmp(&(far_bend - at_across).abs())
            })
            .map(|(_, cond)| cond)
    });
    nearest.unwrap_or("K_GEN2")
}

/// The drawn art box of a gadget's current frame — the same geometry
/// the renderer uses, so a mirrored prop's physics sits on its art.
/// The drawn box of the art a machine's state names: the state's own
/// frame at the placement's anchor — `frame_box`, the engine's one
/// anchor-subtraction law, the same rectangle `present` draws with.
/// Physics and picture are asked of the same box here as everywhere
/// else (docs/engine-conventions.md, §Sprite anchors are subtracted).
pub(crate) fn state_box(level: &LevelAssets, object: &PlacedObject, state: usize) -> Option<(f32, f32, f32, f32)> {
    let anim = object.anims.get(state)?;
    let frame = sheet_frame(level, &anim.sheet, anim.frame as usize)?;
    Some(frame_box(object.pos, frame, anim.mirrored))
}

/// THE WALL STANDS THE FACES ITS STATES WRITE (the v0.4 order's C2b):
/// a machine whose LIVE state writes a `SOLID` word presents the side
/// faces of that state's picture — the seated stone's `Boulder::side_walls`
/// grammar, asked of the record's state art instead of a settled body, and
/// answered through `Terrain::wall_ahead` by every body that walks or
/// swims, the lion included. Measured over
/// every cooked bundle (2026-12-12): `SKALA` is the only claimed
/// machine whose states write those words, so this is the whole of the
/// wall law and nothing moves elsewhere. The target beside it
/// (`SKALA_A`) writes no `SOLID` word in any state and stands NO face:
/// it is aimed at, not met — a bolt is spent on it, a body swims
/// through it, and the wall's own faces stop the body. The `GLAZ`
/// glass writes the word but is no machine at all (`is_wall_target`'s
/// doc names why): the picture is scenery, the ask answers it alone.
///
/// WHERE THE FACES STAND (corrected at the owner's window, 2026-12-14):
/// at the edges the picture DRAWS, not at the frame box around it. The
/// box was the first reading and the owner's complaint is its thickness —
/// ENA.03's coral "too thick": 166 px of faces around a plant 44-79 px
/// wide, so he was held 57-68 px of open water short of the tool the
/// level hangs inside it. The face is the state's own art, walked row by
/// row by `wall_art`; the plant keeps the height the art draws, which is
/// what still puts the opening above the school. THE ONE EXCEPTION: a
/// wall rock while it stands closes its whole column to the top of the
/// map, the owner's blocking ruling of 2026-12-15 (docs/JOURNAL.md)
/// at `close_the_column`. Where there is no art to
/// read — a fixture, a sheet this bundle does not carry — the box stands,
/// as it did: `assets::read_walls` says which pictures were read.
pub(crate) fn wall_faces(level: &LevelAssets, index: usize, object: &PlacedObject, state: usize) -> Vec<Wall> {
    let Some(anim) = object.anims.get(state) else {
        return Vec::new();
    };
    if solid_word(anim.solid.as_deref()) != Some(true) {
        return Vec::new();
    }
    // THE ONE EXCEPTION, CITED — and the one picture the owner has raised
    // out of it. The level's painted atmosphere — its backdrop and its
    // surface film — stands no face whatever word it carries
    // (`is_painted_atmosphere` names the records and says which two stay
    // refused); the plant at its opening stands, because the owner stood
    // it at his window (2026-12-13: "here lion should be blocked, find
    // best way to do it, solid plant is option") — `is_a_solid_plant`.
    if is_painted_atmosphere(&object.kind) && !is_a_solid_plant(object) {
        return Vec::new();
    }
    // THE FACE STANDS WHERE THE PICTURE DOES — the state's own art, read
    // once at the load (`wall_art`), asked here by the state's name
    // because a state boundary is where the picture changes.
    // THE WALL WHILE IT STANDS CLOSES ITS WHOLE COLUMN. The drawn
    // silhouette is the face for everything else, but the owner's
    // blocking ruling at the wall (2026-12-15, docs/JOURNAL.md): the
    // standing rock's faces reach from the top of
    // the map to the bottom of its art, at the outermost edges the art
    // draws anywhere on it — a 17 px gap between the picture's top and
    // the `sufity=` ceiling let him swim over a wall the level paints
    // closing the passage, and the silhouette's steps let him wrap
    // around its end. The drawn faces stay exactly as read BELOW the
    // art's own top; what is added is the band above it. Once the wall
    // is down (`wall_is_down`) the rubble keeps its own low faces and
    // the passage is open above them, as every accepted route runs it.
    if is_wall_rock(&object.kind) && !wall_is_down(object, state) {
        let drawn = state_box(level, object, state);
        let stair = drawn.and_then(|wall_box| stair_west_line(level, wall_box));
        return close_the_column(faces_or_box(level, index, object, state), drawn, stair);
    }
    if let Some(faces) = level.wall_pictures.get(&index).and_then(|art| art.faces_for(&anim.state)) {
        return faces.to_vec();
    }
    // …and the box, where the art gives nothing to read: a fixture, or a
    // sheet this bundle does not carry. That is what every test fixture
    // here runs on, and it is what the law stood before the picture was
    // read; the faces are the same two lines, at the frame's sides.
    let Some((left, top, right, bottom)) = state_box(level, object, state) else {
        return Vec::new();
    };
    vec![Wall { face: left, top, bottom }, Wall { face: right, top, bottom }]
}

/// The faces this state would stand from its art, or the box where the
/// art gives nothing to read — the input of the column law above, and
/// nothing else.
fn faces_or_box(level: &LevelAssets, index: usize, object: &PlacedObject, state: usize) -> Vec<Wall> {
    if let Some(faces) = level.wall_pictures.get(&index).and_then(|art| art.faces_for(&object.anims[state].state)) {
        return faces.to_vec();
    }
    let Some((left, top, right, bottom)) = state_box(level, object, state) else {
        return Vec::new();
    };
    vec![Wall { face: left, top, bottom }, Wall { face: right, top, bottom }]
}

/// THE COLUMN LAW: take the faces the state stands and carry their
/// outermost lines up to the top of the map, so a standing wall meets
/// any body at any height of its passage — the top of the map, not the
/// top of the `sufity=` roof, because a body pressed to the roof holds
/// its whole picture ABOVE a roof line and would still slip over a
/// face that stops at the art. With no faces to carry, the state's own
/// box closes the column. `stair_west` (below) carries the WEST line
/// further out still, to the stair the wall stands in.
fn close_the_column(faces: Vec<Wall>, state_box: Option<(f32, f32, f32, f32)>, stair_west: Option<f32>) -> Vec<Wall> {
    let Some((face, bottom)) = column_edges(&faces, state_box) else {
        return faces;
    };
    let (left, right) = face;
    let left = stair_west.unwrap_or(left).min(left);
    vec![Wall { face: left, top: 0.0, bottom }, Wall { face: right, top: 0.0, bottom }]
}

/// How far west of a wall's own picture the level may stand a stair and
/// have it read as THE SAME wall. Measured at ENA.03 (2026-12-15): the
/// wall's picture begins at x=1 807 and the `RBLOK` stair the level
/// places in front of it draws from x=1 563 — 244 px apart, while that
/// level's next stair stands 1 000 px further east, so this line keeps
/// the one it is asked about and refuses the rest.
const WALL_BAND_REACH_PX: f32 = 320.0;

/// THE WALL CLOSES THE STAIR IT STANDS IN (the owner's blocking
/// scenarios at the wall, 2026-12-15, docs/JOURNAL.md): a wall rock
/// standing inside one of the level's `RBLOK` stairs closes the stair's
/// whole width, not only its own picture. THE MEASUREMENT THAT MAKES THE
/// ASK: the wall's own art is 138 px wide at x=1 807…1 945, while the
/// level draws that passage closed across ~430 px — its stair steps
/// stand at x=1 563…1 697 on the near side and x=1 823…1 997 on the far
/// — so a body met the picture's west edge at 1 807 while standing
/// INSIDE the wall the level paints, which is the owner's word that
/// nothing blocks between the level's first and second stage. CITED, NOT
/// DROPPED: the face law of 2026-12-14 stands faces at the edges a
/// state's own picture draws ("too thick" was that day's word), and a
/// stair's own records write no `SOLID` word — a stair prices a body and
/// holds nothing, which stays exactly true of every stair no wall stands
/// in. What is added is one wall's width, read from the stair's own
/// pictures: the west edge of the drawn boxes that stand within
/// `WALL_BAND_REACH_PX` of the wall's west line and cross its height.
fn stair_west_line(level: &LevelAssets, wall_box: (f32, f32, f32, f32)) -> Option<f32> {
    let (wall_left, wall_top, _, wall_bottom) = wall_box;
    level
        .manifest
        .objects
        .iter()
        .filter(|step| crate::level::ObjectRole::classify_kind(&step.kind) == crate::level::ObjectRole::WallStair)
        .filter_map(|step| drawn_box(level, step))
        .filter(|(_step_left, step_top, step_right, step_bottom)| {
            *step_right <= wall_left
                && *step_right >= wall_left - WALL_BAND_REACH_PX
                && *step_bottom > wall_top
                && *step_top < wall_bottom
        })
        .map(|(step_left, _, _, _)| step_left)
        .reduce(f32::min)
}

/// The one picture a placement wears at rest: its first state's frame at
/// its placement — the same `frame_box` the renderer and every other
/// physics question of this engine use.
fn drawn_box(level: &LevelAssets, object: &PlacedObject) -> Option<(f32, f32, f32, f32)> {
    let anim = object.anims.first()?;
    let frame = sheet_frame(level, &anim.sheet, anim.frame as usize)?;
    Some(frame_box(object.pos, frame, anim.mirrored))
}

/// The outermost face lines and the lowest reach of what the state
/// stands: what the art read, and the box only where the art gave
/// nothing; `None` only when there is nothing to stand at all.
fn column_edges(faces: &[Wall], state_box: Option<(f32, f32, f32, f32)>) -> Option<((f32, f32), f32)> {
    let (left, right, bottom) = match state_box {
        Some((left, _, right, bottom)) if faces.is_empty() => (left, right, bottom),
        _ if faces.is_empty() => return None,
        _ => (
            faces.iter().map(|face| face.face).fold(f32::INFINITY, f32::min),
            faces.iter().map(|face| face.face).fold(f32::NEG_INFINITY, f32::max),
            faces.iter().map(|face| face.bottom).fold(f32::NEG_INFINITY, f32::max),
        ),
    };
    (left.is_finite() && right.is_finite() && bottom.is_finite()).then_some(((left, right), bottom))
}

/// Whether this picture is one whose faces the load should read its art
/// for: any of its states writes the `SOLID` word, and it is not the
/// level's painted atmosphere. `assets::read_walls` reads the art of
/// exactly these placements, and `wall_faces` above answers the per-state
/// half of the same law — one reading, asked in two places.
pub(crate) fn ever_stands_a_face(object: &PlacedObject) -> bool {
    object.anims.iter().any(|state| solid_word(state.solid.as_deref()) == Some(true))
        && !(is_painted_atmosphere(&object.kind) && !is_a_solid_plant(object))
}

/// THE LOAD'S HALF OF THE FACE LAW: A `SOLID` WORD STANDS THE FACES,
/// WHATEVER PICTURE CARRIES IT (corrected at the owner's window,
/// 2026-12-12 — his word was "walls doesnt works"). Every picture whose
/// live state writes the word stands that state's two side faces, read at
/// the one `wall_faces` below, and who KEEPS them follows who owns the
/// picture — never the kind's letters, except the one exception named at
/// `is_painted_atmosphere` and the one picture the owner has raised out
/// of it at `is_a_solid_plant`:
///
/// - A set-piece machine stands its LIVE state's faces and keeps them on
///   itself, so every later state boundary takes exactly those records
///   back out and stands the new state's (`reface_wall`). ENA.03's wall
///   at its passage is the one machine this reaches today.
/// - A picture no body of this engine owns (`Owner::Plain`) stands the
///   faces of the one state its record carries, and they stay: a boundary
///   the level's records wrote, no different in kind from a `blokady=`
///   line. The one that stands at ENA.03 is the głaz at the wall's foot
///   — x=1734..1958, y=499..705, the 206 px that close the last gap
///   under the crumble and make the wall the whole height its two
///   pictures draw instead of the rock's 488 px with open water under it.
///   The rock's own faces stop at y=525 and the sand runs at y≈560: on
///   them alone a body at the ground line walks through a 35 px gap under
///   a wall the level draws whole. That is the bug this law fixes.
/// - What another owner drives answers its own law instead, so it stands
///   no face here: an animal's SOLID word is read from its MOVING body
///   (`combat::push_lion_off_bodies`, through `mechanics::solid_word`),
///   and a seated stone's faces come when it comes to rest
///   (`Boulder::side_walls`) — standing either here would put a second,
///   stationary face on a body that moves.
///
/// WHAT CHANGED, CITED NOT DROPPED: the first shape of this law asked
/// `is_wall_family` — a NAME — and refused the foot stone with the words
/// "no machine at all". The word is the law; the kind is not. The full
/// reading, with every record and measurement this stands on, is
/// docs/engine-conventions.md §A `SOLID` WORD STANDS ITS FACES.
pub(crate) fn arm_the_wall_faces(
    gadgets: &mut [Gadget],
    owners: &[crate::level_build::Owner],
    level: &LevelAssets,
    terrain: &mut crate::terrain::Terrain,
) {
    let mut stood = 0;
    for gadget in gadgets.iter_mut() {
        let Some(object) = level.manifest.objects.get(gadget.src_index) else {
            continue;
        };
        let faces = wall_faces(level, gadget.src_index, object, gadget.state);
        if faces.is_empty() {
            continue;
        }
        stood += faces.len();
        terrain.add_walls(&faces);
        log_the_faces(object, &faces);
        gadget.wall_faces = faces;
    }
    for (index, (object, owner)) in level.manifest.objects.iter().zip(owners).enumerate() {
        if !matches!(owner, crate::level_build::Owner::Plain) {
            continue;
        }
        let faces = wall_faces(level, index, object, 0);
        if faces.is_empty() {
            continue;
        }
        stood += faces.len();
        terrain.add_walls(&faces);
        log_the_faces(object, &faces);
    }
    if stood > 0 {
        log::info!("the faces this level's SOLID words stand are armed: {stood} from their states' own art");
    }
}

/// The faces a picture stands, named in the log the load writes: the
/// level's boundaries are its records, so the record's own kind word is
/// what the log says.
pub(super) fn log_the_faces(object: &PlacedObject, faces: &[crate::terrain::Wall]) {
    if !log::log_enabled!(log::Level::Debug) {
        return;
    }
    for face in faces {
        log::debug!("{} stands x={:.0} y={:.0}..{:.0}", object.kind.to_lowercase(), face.face, face.top, face.bottom);
    }
}

/// A state boundary moves the wall: take the old state's faces back
/// out of the terrain and stand the new state's — the state boundary
/// is where the record changes the picture, so it is where the faces
/// change with it (crack → crumble → rubble: `A_RUN`'s 138×488 box,
/// `A_DESTROY`'s wider one, then `A_IDLE`'s 324×183 rubble whose top
/// stands at y=519 and leaves the water passage open above it). The
/// `was_state` grammar is `lay_grown_plant`'s; a machine that changes
/// nothing keeps every face standing exactly as it was, and a machine
/// that writes no `SOLID` word (the target) never stands any. This
/// half is asked of EVERY machine, not of the wall family by name —
/// the same correction as `arm_the_wall_faces` above: the word stands
/// the faces, so a machine that ever stood a face keeps its faces
/// moving with its states whatever its kind letters are.
pub(crate) fn reface_wall(
    gadget: &mut Gadget,
    was_state: &str,
    object: &PlacedObject,
    level: &LevelAssets,
    terrain: &mut crate::terrain::Terrain,
) {
    if gadget.wall_faces.is_empty() && !is_wall_family(&object.kind) {
        // A machine that never stood a face stands none now either: its
        // states write no `SOLID` word (the wall's target is one), and
        // nothing is being asked of it. The wall family is walked anyway,
        // because taking its records back is the other half of the law
        // and its log names the state change either way.
        return;
    }
    let now = object.anims[gadget.state].state.as_str();
    if now == was_state {
        return;
    }
    let old = std::mem::take(&mut gadget.wall_faces);
    let taken = terrain.remove_walls(&old);
    let faces = wall_faces(level, gadget.src_index, object, gadget.state);
    let stated = faces.clone();
    gadget.wall_faces = faces;
    terrain.add_walls(&stated);
    let said = || {
        format!(
            "{}'s faces follow its state {was_state} → {now}: {} taken back, {} stood ({})",
            object.kind.to_lowercase(),
            taken,
            stated.len(),
            stated
                .iter()
                .map(|face| format!("x={:.0} y={:.0}..{:.0}", face.face, face.top, face.bottom))
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    if taken > 0 || !stated.is_empty() {
        log::info!("{}", said());
    } else {
        log::debug!("{}", said());
    }
}

/// The box a machine's drawn frame makes — the trigger geometry every
/// family ask is measured against (one placement draws on one state
/// sheet, so the sheet is read from the first).
pub(crate) fn gadget_box(
    level: &LevelAssets,
    object: &ll_format::manifest::PlacedObject,
    frame_index: usize,
    mirrored: bool,
) -> Option<(f32, f32, f32, f32)> {
    let frame = sheet_frame(level, &object.anims[0].sheet, frame_index)?;
    Some(frame_box(object.pos, frame, mirrored))
}

/// The climbable the lion can grip right now, if any: a ladder/rope
/// that has REACHED its extended (parked) state, whose rung column
/// the body is inside. (Palms are NOT climbables — the authored data
/// makes their crowns plain one-way platforms, jumped onto.) Feeds
/// `Lion::set_climb` each tick.
pub(crate) fn climb_zone(gadgets: &[Gadget], level: &LevelAssets, lion: &Lion) -> Option<ClimbZone> {
    gadgets.iter().find_map(|gadget| {
        let object = level.manifest.objects.get(gadget.src_index)?;
        if !is_climbable(&object.kind) {
            return None; // palms, plants, props: no rung column
        }
        let rope = object.kind.eq_ignore_ascii_case("LINA");
        if !gadget.parked(object) {
            return None; // still stowed or mid-unroll
        }
        let (frame, mirrored) = gadget.current_frame(object);
        let (left, top, right, bottom) = gadget_box(level, object, frame, mirrored)?;
        let zone = ClimbZone { left, right, top, bottom, rope };
        in_reach(lion, &zone).then_some(zone)
    })
}

/// Offer window for every climbable — deliberately identical to the
/// grip window inside `Lion::step` (the lesson of the ladder parity
/// bug: a narrower offer silently eats grips).
pub(crate) fn in_reach(lion: &Lion, zone: &ClimbZone) -> bool {
    lion.centre > zone.left - 18.0
        && lion.centre < zone.right + 18.0
        && lion.foot_line > zone.top - 6.0
        && lion.foot_line - 56.0 < zone.bottom + 6.0
}
