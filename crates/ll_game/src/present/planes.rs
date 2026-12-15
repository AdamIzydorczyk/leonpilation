//! Parallax plane geometry, paint ordering, and lion sheet selection.

use ll_format::manifest::{BakedLayer, PlacedObject, StateTimeline};

use crate::assets::LevelAssets;
use crate::follow::FollowCam;
use crate::gadgets::is_wall_target;
use crate::items::ItemKind;
use crate::lion::{Action, Lion};
use crate::playback::find_timeline;

/// Where one authored backdrop layer sits for this camera: the list of
/// destination rectangles, in world coordinates, to draw its art over.
///
/// The authored `speed` percent per axis (`BakedLayer::scroll`) is how
/// fast the layer follows the camera: 100 pins it to the world (the
/// main backdrop), 39 lets it crawl at 39% of the camera's pace. The
/// two axes have separate numbers in the data (`39,40;85,66;100,100`),
/// so the backdrop drifts on both — sideways AND up/down, in both
/// directions, not only as the level scrolls right.
///
/// Two rules keep the picture whole while it drifts:
///
/// - a layer narrower than the view repeats sideways, because the
///   authored plans are smaller than the 2240px level;
/// - a backdrop never uncovers the top of the view. The plans were
///   painted with their ground lines aligned (the far one is 475px of
///   a 700px world), so pure bottom alignment would leave the sky
///   missing up high: instead the layer is pulled up to cover, which
///   is what the reference shows — the far layer's own sky band sits
///   at the top of the frame at ground level, and no band of repeated
///   jungle ever appears
///   (`reference/video/zax37/ZARIA.01.mkv`, the high-branch shots).
pub(crate) fn backdrop_tiles(layer: &BakedLayer, camera: &FollowCam, world_height: f32) -> Vec<[f32; 2]> {
    let layer_width = layer.size.width as f32;
    let (left, top) = backdrop_anchor(layer, camera, world_height);
    let first = ((camera.left - left) / layer_width).floor() as i64;
    let last = ((camera.left + camera.view_width - left) / layer_width).floor() as i64;
    (first..=last).map(|tile_index| [left + tile_index as f32 * layer_width, top]).collect()
}

/// A layer's own top-left for this camera: the camera position scaled
/// by `1.0 - authored speed` on each axis, with the never-uncovers-the-
/// top rule on the vertical one — and the room rule below it, which
/// decides whether that vertical term may move this picture at all.
pub(crate) fn backdrop_anchor(layer: &BakedLayer, camera: &FollowCam, world_height: f32) -> (f32, f32) {
    let [authored_across, authored_down] = layer.scroll;
    let (fraction_across, fraction_down) = (authored_across as f32 / 100.0, authored_down as f32 / 100.0);
    let floor_line = world_height - layer.size.height as f32;
    (
        camera.left * (1.0 - fraction_across),
        if the_level_leaves_this_plan_no_vertical_room(layer, world_height) {
            // Pinned to the world's floor: this is where the level's own
            // picture paints its ground, and no camera position may lift it.
            floor_line
        } else {
            (floor_line + camera.top * (1.0 - fraction_down)).min(camera.top)
        },
    )
}

/// THE ROOM RULE (the owner, 2026-12-13: "seem be to high, looks like
/// that texture is above ground, is visible empty space below"). A plan
/// the level drew as tall as its own world or taller has nowhere to
/// drift: the room is the difference between the two, and it is none.
/// Such a plan keeps its bottom on the world's floor, where its own art
/// paints the ground, at every camera position; the authored vertical
/// percent is honoured wherever the level's own heights leave room for it
/// and nowhere they do not. CITED, NOT DROPPED:
/// ENA.03 writes `speed=59,59;100,100;130,130` for `plan3,plan2a,plan1a`,
/// and 130 is a real number the level authored — it is why its chain-hung
/// anchors drift at all (`combat::answer_the_chain_hung_anchors`). This
/// engine ran that percent on the vertical axis of a 700 px plan standing
/// in a 574 px world, which lifts the plan up to 64 px off the floor at
/// the lowest the default 1280x720 view goes (0.3 × the 214 px of camera
/// travel that view has): the level's painted seabed hung above its own
/// ground line with the mid plan bare underneath it. The authored number
/// keeps its horizontal half, and it keeps its vertical half for what the
/// level PLACED on that plan (`plane_shift`, where the alternative was
/// tried and measured); what it cannot buy a plan is room the level never
/// gave it, and that is only ever the plan's own picture.
pub(super) fn the_level_leaves_this_plan_no_vertical_room(layer: &BakedLayer, world_height: f32) -> bool {
    layer.size.height as f32 >= world_height
}

/// Where a placement that RIDES one of the level's parallax planes
/// stands for this camera: `(dx, dy)` to add to the position the level
/// wrote. The level says which plane a placement belongs to in
/// `plany=` and how fast that plane drifts in `speed=`, and the two
/// combine into the original's own law: an object placed at x on a
/// plane scrolling at 85% shows at `x - 0.85·camera`, which is what
/// the reference build measures for the background snake in ZARIA.01.
/// A plane that moves at the world's own pace is the world: nothing is
/// added, and a placement the level never put on a plane stays exactly
/// where it was placed.
///
/// This is the plane's drift ONLY, and the two rules above that place a
/// plan's PICTURE — the bottom-alignment and the room rule — do NOT reach
/// here: where a plan's picture stands is one question, where the level
/// PLACED something on that plan another. So the authored percent runs
/// here on both axes, at every plan and every camera, and a body meets the
/// anchor, the snake or the web AT THE STANDING THIS FUNCTION GIVES IT,
/// which is where the draw puts that same picture: an object's picture
/// always moves with its own box, whatever the plan under it does. CITED,
/// NOT DROPPED, the asymmetry the room rule of 2026-12-13 leaves: on
/// ENA.03 its plan's art stands still while the chain-hung anchors that
/// ride it still drift at the authored 130%. Pinning the two together was
/// tried and measured, and it puts that anchor's metal into the lane every
/// accepted route of this level swims — no route of this level reaches its
/// mount any more. No record asks for that and the word was about a
/// texture, so the drift stands; if his own play at the window says those
/// anchors hang wrong over a still seabed, that word moves them.
pub(crate) fn plane_shift(layer: &BakedLayer, camera: &FollowCam) -> (f32, f32) {
    let (fraction_across, fraction_down) = (layer.scroll[0] as f32 / 100.0, layer.scroll[1] as f32 / 100.0);
    (camera.left * (1.0 - fraction_across), camera.top * (1.0 - fraction_down))
}

/// THE NEAR PLANE, AS THE LEVEL SAYS IT (**ENGINE LAW** of 2026-12-15,
/// docs/rendering-and-camera.md §THE NEAR PLAN IS THE FOREGROUND PLANE).
/// `speed=` is a share of the camera, and this engine already reads it
/// both ways: under 100 the plan slides slower than the world and stands
/// behind what the world holds, at 100 it moves with the world and is the
/// world (`rides_a_plane`). OVER 100 is the third case, and it has a
/// plain meaning — the plan slides past the world FASTER than the world
/// does, which in a parallax picture is what nearer than the world is.
/// So the answer is the record's own number and nothing else: no level
/// name, no plane name, no artist's taste. Measured across the staged
/// bundles the day this law was written: ENA.03 writes
/// `speed=59,59;100,100;130,130`, and `plan1a` is its one plane over 100;
/// RAN.01 writes 40/80, 70/70, 100/100, ZARIA.01 39/40, 85/66, 100/100
/// and ZARIA.02 39/40, 70/66, 100/100 — nine planes, none over 100, so
/// their pictures cannot move under this law. The other way of scoping
/// it — the LAST plane in the `tlo=` list is the front plane — was
/// measured too and rejected: every staged bundle lists a last plane, and
/// three of them list it AT the world's pace, so that scope would paint
/// ZARIA.01's and RAN.01's main backdrop over their own actors and move
/// their accepted pictures for a word ENA.03 alone spoke.
pub(crate) fn is_the_foreground_plane(layer: &BakedLayer) -> bool {
    layer.scroll.iter().any(|&pace| pace > 100)
}

/// Which half of the level's planes one paint pass answers for: the ones
/// behind the actors, or the near plane the level's own `speed=` puts in
/// front of them (`is_the_foreground_plane`). Asked by the window
/// (`Game::paint_planes`) and by the windowless still
/// (`harness::shot_sprites`), so the two pictures order their planes the
/// same way.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Planes {
    BehindTheActors,
    InFrontOfTheActors,
}

/// Which of the level's planes a pass paints, in the order the `tlo=`
/// list names them. Asked of the records alone, so the answer can be read
/// at a manifest — and so that the window and the windowless still cannot
/// order a level's planes differently.
pub(crate) fn planes_of(layers: &[BakedLayer], which: Planes) -> Vec<usize> {
    let in_front = which == Planes::InFrontOfTheActors;
    layers
        .iter()
        .enumerate()
        .filter(|(_, layer)| is_the_foreground_plane(layer) == in_front)
        .map(|(position, _)| position)
        .collect()
}

/// THE ORDER ONE PLAN'S PICTURES ARE PUSHED IN — the level's own manifest
/// order, with ONE exception. A wall set piece's marked target is the mark
/// drawn ON its wall's own picture: measured 2026-12-15 over the two cooked
/// sheets, they carry the same colour at every one of the 3 119 px where
/// their ink overlaps, and at the 80 px where they disagree the accepted
/// picture carried the WALL's colour at all 80 — the mark was there and
/// painted under, which is the owner's "currently the object is transparent"
/// (his list of 2026-12-15, item 12). So the mark is pushed after the wall
/// it is drawn on. `sort_by_key` is stable, so nothing else moves and no
/// other order on the plan changes; and the scope is the family, not the
/// level — `is_wall_target` is `SKALA_A`, which no staged level but ENA.03
/// places (`gadgets::tests::the_wall_answers_the_bolt_and_never_the_lions_-
/// body`), so the picture of every other plan in this repository is the
/// manifest's own order, pinned below.
pub(crate) fn plane_paint_order(objects: &[PlacedObject], hidden: &[usize], position: usize) -> Vec<usize> {
    let mut riders: Vec<usize> = objects
        .iter()
        .enumerate()
        .filter(|(index, object)| object.plane == Some(position) && !object.raw && !hidden.contains(index))
        .map(|(index, _)| index)
        .collect();
    riders.sort_by_key(|index| usize::from(is_wall_target(&objects[*index].kind)));
    riders
}

/// The sheet the lion's current state draws from. Every name here is
/// the one that state's record names: `seq=fight` for the machete and
/// `seq=fight2` for the packa, `seq=hit` for the reaction, and
/// `A_FIGHT_END`'s own `seq=fight` — which is also the packa's exit,
/// as its chain says.
pub(crate) fn lion_sheet_name(action: Action, rope: bool, held: Option<ItemKind>) -> &'static str {
    let packa = matches!(held, Some(ItemKind::Packa));
    match action {
        Action::Walk => "walk",
        Action::Idle => "idle",
        Action::Air => "jump",
        Action::Climb => {
            if rope {
                "climb_r"
            } else {
                "climb"
            }
        }
        Action::LookUp => "look_up",
        Action::LookDown => "look_dn",
        // The wind-ups are not their own art: `A_KAMIEN_PR` is `seq=stone`
        // and `A_KILOF_PR` is `seq=use` — the real gesture's sheet, wound
        // up and back down — so which of the two to draw is decided by
        // the tool the state was started with. ZARIA.02's `A_KONEWKA`
        // names `seq=water`, its own sheet of the can at the shoulder.
        Action::Wind if matches!(held, Some(ItemKind::Pickaxe)) => "use",
        Action::Wind if matches!(held, Some(ItemKind::WateringCan)) => "water",
        Action::Wind => "stone",
        Action::Pry => "stone",
        Action::Throw => "throw",
        // The air throw is the `i` sheet — his record's `seq=i`, the
        // `i.png` the level carries (the user, 2026-12-03: "throwing
        // animation is in i.png").
        Action::ThrowUp => "i",
        Action::Chisel => "use",
        Action::Dive => "wet",
        Action::DiveOut => "dry",
        Action::Departure => "end",
        Action::Death => "death",
        Action::Hit => "hit",
        // The Walkman. `[A_TO_BOR]`'s own word is `seq=idle` — he is
        // still standing when its rows begin — and `[A_BORRING]`/
        // `[A_BOR_END]` both say `seq=borring`, the sheet the wait lives
        // in. The sit's LAST five rows are the exception: they name
        // `borring` themselves, and `lion_sheet` draws the row he is on.
        Action::Walkman => "idle",
        Action::Boring | Action::BoringEnd => "borring",
        Action::FightEnd => "fight",
        Action::Fight if packa => "fight2",
        Action::Fight => "fight",
        Action::FightDown if packa => "fight2_dn",
        Action::FightDown => "fight_dn",
        Action::FightUp if packa => "fight2_up",
        Action::FightUp => "fight_up",
        // A ride state names its OWN art word in its own record — RAN
        // spells them `uj01`, `uj11`, `uj02a` — so there is no second
        // name to ask here: the word the running state carries is what
        // `lion_sheet` falls back to (`Lion::running_sheet`).
        Action::BalloonWear
        | Action::BalloonToBalloon
        | Action::BalloonBoard
        | Action::BalloonFly
        | Action::BalloonLand
        | Action::BalloonSetDown => "",
        // The swim family names its OWN sheets by number (ENA spells
        // `0001` for the gait, `1001` for the other cycle) and writes
        // no `seq=` word for any of them: the state the gait runs IS
        // the picture, by the same `Lion::running_sheet` law.
        Action::ToSwim | Action::Swim | Action::SwimTurnBack | Action::SwimUp | Action::SwimDown => "",
        // The weapon poses likewise name their OWN sheets — ENA spells
        // them on the walk and aim sheets of `0013`–`0015`/`0023` —
        // and write no `seq=` word: the pose that runs IS the
        // picture, by the same `Lion::running_sheet` law.
        Action::FireFwd | Action::FireUp | Action::FireDown | Action::FireWalk | Action::FireStand => "",
        // The ending walk names its OWN sheets the same way — its
        // states carry their art on their rows, no `seq=` word — by
        // the same `Lion::running_sheet` law.
        Action::FinishLevel | Action::ChangeLevel => "",
    }
}

/// The lion's state whose ROWS are its art rather than its own `seq=`. On
/// this level exactly one: `[A_TO_BOR]`, which sits him down over the
/// `idle` sheet and takes the radio out over `borring` (census: `cargo run
/// -p ll_cook --example art_switches` — no other state of his writes such
/// a row, and no object script of this level writes one either).
pub(crate) fn row_art_state(level: &LevelAssets, action: Action) -> Option<&StateTimeline> {
    match action {
        Action::Walkman => find_timeline(&level.manifest.animations, "A_TO_BOR", "idle"),
        _ => None,
    }
}

pub(crate) fn lion_sheet<'a>(
    level: &'a LevelAssets,
    lion: &Lion,
    held: Option<ItemKind>,
) -> Option<&'a ll_format::manifest::SpriteSheet> {
    let find = |name: &str| level.manifest.sheets.iter().find(|sheet| sheet.name == name);
    // A state whose rows name their own art draws the ROW he is on: that
    // row list IS its picture, and its `seq=` only says where it starts.
    if let Some(tl) = row_art_state(level, lion.action())
        && let Some((name, _)) = tl.row_art(lion.anim_row())
        && let Some(sheet) = find(name)
    {
        return Some(sheet);
    }
    let name = lion_sheet_name(lion.action(), lion.climbing_rope(), held);
    // Before the old `walk` reach: the sheet the state RUNNING names. The
    // load already said which of his records is the walk and which the
    // stand (RAN.01: both spell themselves `uj09`), the ride states carry
    // their own words every tick, and a level that answers the `seq=`
    // words of this engine — every accepted one — never gets here, which
    // its goldens keep proven unchanged.
    find(name).or_else(|| lion.running_sheet().and_then(find)).or_else(|| find("walk"))
}

/// The lion's body as the world meets it: the frame his state draws,
/// put where his position puts it, inset so a thrown-out arm or a
/// machete is not a shoulder. His BODY, always: while his balloon's
/// picture is running the drawn frame carries the envelope, the rope and
/// the ladder too, and none of those are anything the world can hit —
/// the same line `parked_balloon_sprite` draws scenery at and the body
/// does not take (the forty-third word, 2026-12-09). ENGINE READING: the original measures
/// shape boxes and never writes their numbers (its law is only "the
/// enemy's shape box against the player's" — reference PR-139); the
/// drawn frame is the only box the level actually states.
/// The range of bodies one placement stands for. The animals list is
/// built placement by placement in manifest order and a generator's
/// copies are appended right behind their member, so one `src_index`
/// owns a contiguous run and a pair of partition points finds all of
/// them — every bird the flock streams over that strip, not one of
/// them. The draw asks it at `placement_sprites`; the meets already
/// ask every body.
pub(crate) fn body_slots<T>(bodies: &[T], object_index: usize, src_of: impl Fn(&T) -> usize) -> std::ops::Range<usize> {
    bodies.partition_point(|body| src_of(body) < object_index)
        ..bodies.partition_point(|body| src_of(body) <= object_index)
}

pub(crate) fn lion_body(level: &LevelAssets, lion: &Lion, held: Option<ItemKind>) -> Option<(f32, f32, f32, f32)> {
    // THE GAIT'S BODY IS THE GAIT'S OWN, IN BOTH OF ITS ART CYCLES: the
    // pair is one state's picture and the cycle that draws half the
    // time is a cell 31 px taller than his body, so the world asks the
    // gait's own cell while the gait runs
    // (`Lion::gait_body_sheet` carries the records, the numbers and the
    // balloon's precedent). Every other state of his — the way in, the
    // steers, the ground poses, the ride — is a state of its own and is
    // met as the frame it draws.
    let find = |name: &str| level.manifest.sheets.iter().find(|sheet| sheet.name == name);
    let sheet = lion.gait_body_sheet().and_then(find).or_else(|| lion_sheet(level, lion, held))?;
    let frame = sheet.frames.first()?;
    let (left, top) = (lion.centre - frame.anchor.left as f32, lion.foot_line - frame.anchor.top as f32);
    Some((left + 8.0, top + 6.0, left + frame.width as f32 - 8.0, top + frame.height as f32 - 2.0))
}
