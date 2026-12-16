//! The one time a level becomes a world: everything the engine builds from the
//! cooked manifest before the first tick, and the single classification that
//! says who drives each placement (docs/archive/REFACTOR-PLAN.md P1:
//! `level_build`, absorbing the `machine_owns` scatter).

use std::collections::BTreeSet;

use ll_format::manifest::{Manifest, PlacedObject, Region, StateTimeline};

use crate::assets::{self, LevelAssets};
use crate::creatures::{self, Creature};
use crate::entities::is_surprise_box;
use crate::gadgets::{self, Gadget};
use crate::lion::CorridorCurrent;
use crate::lion::Facing;
use crate::lion::PHYS_DT;
use crate::lion::Water;
use crate::mechanics::{Boulder, Supply, Waterfall};
use crate::playback::Animator;
use crate::playback::find_timeline;
use crate::present;
use crate::rides_a_plane;
use crate::rows::{self, Tempo};
use crate::rows::{TIME_FEED_SCALE, row_tick};
use crate::terrain::Terrain;
use crate::terrain::Wall;
use crate::tunables::Tunables;

/// Who drives a placement — the ONE answer, computed once when the level is
/// built (docs/archive/REFACTOR-PLAN.md P1: this is what replaces the
/// `machine_owns` scatter). The actor pass, the machine pass and the animator
/// pass ask this same table, so a placement can never be driven twice or not at
/// all. (The lake, boulder and crown BODIES are still built from the raw
/// predicates beside them — routing those through the `Lake`/`Boulder`/`Crown`
/// arms is P2's work, and until then the equivalence below is what keeps the
/// two answers the same.) The arms are asked IN THE ORDER THEY ARE DECLARED,
/// and that order is behaviour: a crown is also a gated prop (`KORONA`) and a
/// boulder is a gated `KAMIEN`, so `Crown` and `Boulder` must precede `Machine`
/// or the machine would claim them. The two questions the fold answers are the
/// ones these docs state: Which of the level's machines owns a placement, if
/// any: the lake or one of its boulders. Those answer to `mechanics`, not to
/// the generic object playback. Whether the set-piece machine owns this
/// placement — the one answer to who drives it, asked both when the machines
/// are built and when the plain object animator is kept away from what they
/// drive. The lake, the boulders and the animals have bodies of their own, and
/// so does a crown: leaving it to the machine armed the machine (its `A_IDLE`
/// is gated) and then nothing moved it, so the crown's twist ran on an animator
/// the placement never had.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Owner {
    /// An animal: its `Creature` body drives it.
    Actor,
    /// The lake: `mechanics::Supply` drives it.
    Lake,
    /// A boulder of the cliff head: `mechanics::Boulder` drives it.
    Boulder,
    /// A crown: `Crown` is its owner, but it draws through the
    /// placement's own animator — its `A_TWIST` IS that list's rows.
    Crown,
    /// A set-piece machine: a `Gadget` — the answer `machine_owns`
    /// used to give, now stated once.
    Machine,
    /// Everything else: its baked idle loop, when it has one.
    Plain,
}

/// Whether this level's own records state an ending. The order an end
/// is asked in is stated once, in the RAN.01 census answer 7
/// (docs/roadmap/v0.3-0.9.md): a level's end is what its STATES, then
/// its REGIONS, then its EDGE write — so before the far face can answer,
/// the engine asks whether the records asked first. They do in three
/// shapes, all read off the records, never off a level name: the
/// lion's departure state (`A_ODLOT`, `seq=end` — ZARIA.01 carries it),
/// a placed object whose state writes the level's own word to
/// change the level (`GEN AC_XCHG_LEVEL` — ZARIA.02's crocodile
/// carries it), and the lion's OWN state table writing the change
/// state itself (`A_CHANGE_LEVEL`, reached from his `[A_FINISH_LEVEL]`
/// by its one `AC_BREAK_NEXT` exit — ENA.03's lion states his end in
/// his own rows, the v0.4 order's C6, 2026-12-12; measured over the
/// staged bundles that sitting and at the answer-7 census of 2026-12-06:
/// no other lion writes that word). The walk itself is read whole by
/// `lion::load_level_finish` and run by `Lion::step_finish` — this
/// reading only says the far face is not this level's door. Measured
/// over the bundles as accepted, dated 2026-12-06: RAN.01 carries none
/// of the three, and its `regions:` list is empty, which is exactly the
/// level the far face answers for. Read once per load: a physics tick
/// has no business re-deriving a fact about the records.
pub(crate) fn states_its_own_end(manifest: &Manifest) -> bool {
    find_timeline(&manifest.animations, "A_ODLOT", "end").is_some()
        || manifest.animations.iter().any(|state| state.state.eq_ignore_ascii_case("A_CHANGE_LEVEL"))
        || manifest
            .objects
            .iter()
            .any(|object| object.anims.iter().any(|anim| anim.signals.iter().any(|(_, word)| word == "AC_XCHG_LEVEL")))
}

/// The air the level authored for itself: the span its `sufity=`
/// ceiling records cover — the left edge of the leftmost span to the
/// right edge of the rightmost one. A level that wrote no ceiling
/// wrote no sky-line, and the engine does not invent one: such a
/// level's un-boxed flyer keeps no bounds and stays drawn at its post
/// (the RAN.01 census answer 4, 2026-12-06 — `ran.suf`'s single span
/// 20..28820 is the air its vulture is placed in). Read once per load,
/// asked by the actor pass.
pub(crate) fn the_air_the_level_authors(manifest: &Manifest) -> Option<[i32; 2]> {
    let left = manifest.ceilings.iter().map(|roof| roof.left).min()?;
    let right = manifest.ceilings.iter().map(|roof| roof.left.saturating_add(roof.width)).max()?;
    Some([left, right])
}

/// THE STRIP OF THE WATER THAT IS THE LEVEL — the sea between the
/// barriers the level authored for it (its `walls` records, the
/// `blokady=` word), read ONLY when the level's own lion rows speak
/// the medium: the whole-or-not reading `lion::load_swim_medium`
/// answers (the C1 law, `docs/engine-conventions.md` §The water that
/// IS the level). The pair with `the_air_the_level_authors` above —
/// the ceiling spans are the sky's edges, the barriers are the
/// water's — and it feeds the same arms of `creatures::is_actor` and
/// `Creature::from_placed`. ENA.03: `ena.blk` stands walls at x=0
/// and x=5 170 across the world's whole height, its lion rows speak
/// swimming, and the sea between those barriers is the strip its 46
/// unboxed `PILARYB` and 44 unboxed `RBLOK` move and strike on (the
/// v0.4 order's C5, 2026-12-12). A level that authored no swim
/// family authored no such water — of every staged bundle only
/// ENA.03's animations answer `load_swim_medium` (measured at C1 and
/// re-run at this sitting) — and no strip is invented for it.
pub(crate) fn the_water_the_level_authors(manifest: &Manifest) -> Option<[i32; 2]> {
    crate::lion::load_swim_medium(&manifest.animations)?;
    let left = manifest.walls.iter().map(|barrier| barrier.left).min()?;
    let right = manifest.walls.iter().map(|barrier| barrier.left).max()?;
    Some([left, right])
}

/// THE CEILING LINE THE LEVEL AUTHORS, over a span — read from the same
/// `sufity=` record the ride's roof is built from (this function, and
/// `lion::hold_his_ride_under_the_-
/// sky` is what obeys it), and the LOWEST of the spans covering that
/// strip, because a rider under two ceilings is under the lower one.
/// `None` is a level that wrote no line over that span — no line invented.
///
/// This is the line RAN.01 hangs its clouds AT: `ran.suf` writes one span
/// at y=100 from x=20 to 28 820, and its 184 cloud placements stand at
/// y=80…100 — an actor's art stands with the foot of its ink on its body
/// line (`present::art_anchor`), so the lowest cloud picture ends at
/// y=100, the level's own sky-line, to the pixel. WHAT IT BOUNDS IS ONLY
/// THE RIDE'S ROOF, AND NOT EVEN THERE WHEN THE LEVEL'S LINE STANDS BELOW
/// THE BIRD-FREE BAND: the twenty-eighth word refused a painted line
/// holding the rider below the sky the level's own birds fly, and the
/// word of 2026-12-10 that asked the top of the picture back for the
/// flock gave the birds the same air (see `FLOCK_EDGE_BUFFER_PX`; the
/// same day's earlier word, "birds are not spawn above clouds", is cited
/// there as the reading this replaced). Asked only by the load's own
/// census line, so that the number the level wrote is the number the
/// engine names.
pub(crate) fn the_skyline_over(manifest: &Manifest, strip: (f32, f32)) -> Option<f32> {
    manifest
        .ceilings
        .iter()
        .filter(|roof| (roof.left as f32) <= strip.1 && (roof.left.saturating_add(roof.width) as f32) >= strip.0)
        .map(|roof| roof.top)
        .max()
        .map(|top| top as f32)
}

/// The balloon the level's LION descriptor placed — the placement
/// whose `lions_own` word the cook wrote from the fourth `lew=` field,
/// of the balloon CLASS: the kind word is `BAL` or that level's
/// variant of it (`BAL_RAN`, RAN.01's own mount at (14520,210) —
/// the same class-with-suffix reading the census gives every other
/// kind, and KARA's `KBOMBA` is no balloon). His chain walks to THIS
/// one; a backdrop's still balloon answers the same shape and is not
/// his, which is why the cook marked the line and not the engine
/// (the RAN.01 census answer 5, 2026-12-06). A lion whose record
/// placed nothing has no mount.
pub(crate) fn the_mount_he_owns(manifest: &Manifest) -> Option<usize> {
    manifest.objects.iter().enumerate().find(|(_, object)| moors_his_own_balloon(object)).map(|(index, _)| index)
}

/// The line a level moors its OWN lion's balloon at BETWEEN two x — the
/// third thing an arena answers, after where its ground begins and ends
/// (`crate::bird_plate`, its plate reading, and `lion::Arena::moor_
/// line` where the answer is used). RAN.01 places `BAL_RAN` at
/// (14 520, 210), inside the plate its `ran.blk` lays at x=14 450…
/// 14 950, and that `y` is the placement's ANCHOR point, "the same point
/// a lion's own state art carries at his feet" (`the_line_the_levels_
/// balloons_hang_at`) — so it is the line the level itself stands its
/// balloon at, to the picture. A level that moors nothing over a plate
/// says nothing here, and the set-down there stays `[A_START_LAD1]`'s own
/// descent to the ground, as every level before RAN.01's boss keeps it.
pub(crate) fn the_mooring_between(objects: &[PlacedObject], west: f32, east: f32) -> Option<f32> {
    objects
        .iter()
        .filter(|object| moors_his_own_balloon(object))
        .filter(|object| (west..=east).contains(&(object.pos.left as f32)))
        .map(|object| object.pos.top as f32)
        .next()
}

/// The one reading of the `lions_own` word: this placement is the level's
/// OWN lion's balloon, the one his chain of states walks to.
fn moors_his_own_balloon(object: &PlacedObject) -> bool {
    object.lions_own && object.kind.to_uppercase().starts_with("BAL")
}

/// The line the level hangs its OWN balloons at, at the west end of the
/// stage: the west-most placement of the balloon class and the `y` it
/// was placed at. RAN.01: the `BAL` at (3424,252) — its balloons sit
/// at 252 there and go down to 270, 282 and 300 further east as its
/// ground falls away. That `y` is the placement's anchor point, the
/// same point a lion's own state art carries at his feet, so a ride
/// opened at it hangs its balloon where the level hangs its own. A
/// level that places no balloon states no line.
pub(crate) fn the_line_the_levels_balloons_hang_at(manifest: &Manifest) -> Option<f32> {
    manifest
        .objects
        .iter()
        .filter(|object| object.kind.to_uppercase().starts_with("BAL"))
        .min_by_key(|object| object.pos.left)
        .map(|object| object.pos.top as f32)
}

pub(crate) fn owner_of(object: &PlacedObject, air: Option<[i32; 2]>, water: Option<[i32; 2]>) -> Owner {
    if creatures::is_actor(object, air, water) {
        Owner::Actor
    } else if Supply::is_water(object) {
        Owner::Lake
    } else if Boulder::is_boulder(object) {
        Owner::Boulder
    } else if is_crown(object) {
        Owner::Crown
    } else if gadgets::is_gadget(object) {
        Owner::Machine
    } else {
        Owner::Plain
    }
}

pub(crate) fn ownership(objects: &[PlacedObject], air: Option<[i32; 2]>, water: Option<[i32; 2]>) -> Vec<Owner> {
    objects.iter().map(|object| owner_of(object, air, water)).collect()
}

/// The animals, read off the placements at load — the one pass both
/// the window and the `--shot` view build through, and it answers
/// from the same table as everything else here.
pub(crate) fn actors(level: &assets::LevelAssets, owners: &[Owner], props: Tunables) -> Vec<Creature> {
    let air = the_air_the_level_authors(&level.manifest);
    let water = the_water_the_level_authors(&level.manifest);
    // HOW MANY BIRDS A GENERATOR'S STRIP RUNS, AND WHICH MODELS. `ptaki.des`
    // places five members under five `GEN_RAN` blocks — two on the strip
    // that ends at x=12 250, three on the one that begins at 16 200 — and
    // the tenth word asked a number the placement list cannot give
    // (2026-12-07: "density still is to low, avarage should be visible
    // 3+- birds on screen at once"). CITED, NOT DROPPED: that five-entry
    // list, superseded by `FLOCK_STREAM_SIZE` birds per strip on
    // playability's standing order; the strip is a generator's word (§C2
    // read it as saying WHERE birds appear and HOW OFTEN, not how many
    // exist), so the count over it is this engine's to write, and what
    // the copies carry is the member's own record — its art, states and
    // `damage=`. The twentieth word adds the other half of the same
    // share (2026-12-08: "that model of bird not appears" — read with
    // the nineteenth word's fix, the player finally SEES the flock and
    // found it one-model: each strip only ever ran the models its record
    // listed on it, and the three eastern models belong to a sky the
    // level's ride never reaches). Which models a strip carries is now
    // the engine's share too: every strip of a flock runs `FLOCK_STREAM_-
    // SIZE` birds shared out over the members that answer it. ANSWERING A
    // SKY IS THE RECORD'S, THOUGH — the user's word of 2026-12-10
    // ("orzel still appears on begining, shouldnt") read at `PTAKI.DES`
    // itself, which stands the orzel's member under the block whose strip
    // begins at x=16 200: a member whose own record authored a strip
    // belongs to that sky and its art is carried into no other's; only a
    // member that names no strip of its own is shared, which is the
    // half of the twentieth word that answered the records being silent.
    // The strip laws of 2026-12-07 are untouched — no
    // west bird crosses the crown line, no east bird comes before the
    // lava — only the skies are re-shared, never widened.
    let flock_of_kind = flock_membership(&level.manifest.objects);
    // The framed sky: a level's world, top to bottom. A drawn line never
    // puts a whole body outside it less the bird-free edge band
    // (`creatures::FLOCK_EDGE_BUFFER_PX`, the twentieth word: "there
    // should be some buffer on bottom and on top of level without birds
    // 40px"). BOTH of that frame's edges are the world's own; a line the
    // level authored below its top edge bounds the ride's roof and no
    // flight (`lion::hold_his_ride_under_the_sky`, the twenty-eighth
    // word, and the word of 2026-12-10 that asked the top of the air back
    // for the flock). `Creature::band_for_line` measures that band in at
    // whichever edge a line is asked near — the band AND a whole body at
    // the top, the band alone at the bottom, since a body stands above
    // its own foot line.
    let world = (0.0, level.manifest.level.world_size.height.max(1) as f32);
    // AND THE AIR IS NAMED IN THE LOG, at the load, for every flock this
    // level generates: where its members' own records stand them, the
    // lines a pass may be drawn between once that framing is measured in,
    // and which line the level authored that bounds no flight. Every word
    // about this flock since has begun by asking these numbers, and twice
    // they had to be measured with a temporary probe to answer one
    // (2026-12-10, roadmap Passes XV and XVI). A fact the level states,
    // in the record's own words.
    log_flock_summary(&flock_of_kind, &level.manifest, world, &props);
    seed_corridor_sawfish(
        level
            .manifest
            .objects
            .iter()
            .enumerate()
            .filter(|(object_index, _)| owners[*object_index] == Owner::Actor)
            .flat_map(|(object_index, object)| {
                let anim_index = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
                let Some(frame) =
                    present::sheet_frame(level, &object.anims[anim_index].sheet, creatures::rest_frame(object))
                else {
                    return Vec::new();
                };
                let Some(mut animal) =
                    Creature::from_placed(object_index, object, present::frame_body(frame), props, air, water)
                else {
                    return Vec::new();
                };
                // A placement the level rides on one of its drifting planes is
                // part of the picture, not of the melee: it is drawn at the
                // plane's pace and it takes nothing from anyone (`Creature::
                // sit_in_the_picture`, the user's law of 2026-12-07). Asked
                // here, at the read, because the planes are the level's.
                if rides_a_plane(&level.manifest.layers, object).is_some() {
                    animal.sit_in_the_picture();
                }
                let mut animals = vec![animal];
                if animals[0].is_a_generated_flock_bird() {
                    // THE FLOCK'S AIR IS THE LEVEL'S WHOLE FRAMED AIR: the
                    // world's own top and floor, the bird-free edge band of
                    // the twentieth word measured in from BOTH of them
                    // (`Creature::band_for_line`). CITED, NOT DROPPED: the
                    // same day's earlier word read the top as the level's
                    // `sufity=` line — `ran.suf` crowns RAN.01 at y=100 and
                    // its 184 cloud pictures stand at y=80…100 — "birds are
                    // not spawn above clouds" (2026-12-10, roadmap Pass XIII).
                    // The same user's next word refused that ceiling for the
                    // flock and asked for the top of the picture to be flown:
                    // its own marked-up window put the major spawn zone from
                    // the top edge down past the middle of the level and left
                    // the air below the birds' own line as a minor one (the
                    // user, 2026-12-10: "currently on top of level still birds
                    // not appears"). That is the twenty-eighth word's reading
                    // again, which this engine already gave the rider: a
                    // painted ceiling line above the edge band is moot, "no
                    // bird and no rider flies outside the band"
                    // (`lion::hold_his_ride_under_the_sky`). `ran.suf` stays
                    // in the records the ride is handed and stays paint; what
                    // it bounds here is nothing, and a rider who flies at the
                    // top of this sky is no longer flying above his own flock.
                    animals[0].fly_within_the_levels_sky(world.0, world.1);
                    let (members, strips) =
                        flock_of_kind.get(&object.kind).cloned().unwrap_or_else(|| (vec![object_index], Vec::new()));
                    // A copy carries its member's BODY, not the canvas that
                    // carries its art: `present::frame_body` is the reading the
                    // original was built with, and a stream bird sized from
                    // `frame.width`/`frame.height` would fight the lion out of a
                    // rectangle of empty canvas (§A body is its ink, not its
                    // canvas).
                    let body = present::frame_body(frame);
                    let read = FlockRead { objects: &level.manifest.objects, body, props, air, world };
                    animals.extend(flock_stream_copies(&read, &members, &strips, object_index, object));
                }
                animals
            })
            .collect(),
        &level.manifest.objects,
        water.is_some(),
        &props,
    )
}

type FlockLayout = std::collections::BTreeMap<String, (Vec<usize>, Vec<(f32, f32)>)>;

fn log_flock_summary(flock_of_kind: &FlockLayout, manifest: &Manifest, world: (f32, f32), props: &Tunables) {
    for (kind, (members, _)) in flock_of_kind {
        let mut posts = members.iter().map(|member| manifest.objects[*member].pos.top).collect::<Vec<_>>();
        posts.sort_unstable();
        posts.dedup();
        log::info!(
            "the level's flock of {} stands its {} members at {}; its passes are drawn in the level's own frame — \
             a foot line between y={:.0} and y={:.0}, the bird-free band of {} px measured in at both edges and \
             each member's own body measured in at the top",
            kind.to_ascii_lowercase(),
            members.len(),
            posts.iter().map(|top| format!("y={top}")).collect::<Vec<_>>().join(" and "),
            world.0 + props.flock_edge_buffer_px,
            world.1 - props.flock_edge_buffer_px,
            props.flock_edge_buffer_px as i32,
        );
        if let Some(line) = the_skyline_over(manifest, (world.0, manifest.level.world_size.width as f32)) {
            log::info!(
                "the level's own ceiling line stands at y={line:.0}: it is the roof the ride is handed, and it \
                 bounds no flight of the flock",
            );
        }
    }
}

/// Number of unpositioned corridor sawfish seeded across a water level's
/// lane-block corridor (`RBLOK` span). Eight members give the stream
/// enough draws that a screen crossing appears often without a 46-deep
/// wall of duplicates standing at `(0, 0)`; each one now spends most of
/// its time parked out of the picture, crossing at the word's own call.
const CORRIDOR_SAWFISH_COUNT: usize = 8;

/// Horizontal cruise speed (px/s) for corridor-seated sawfish, as they
/// cross the screen — the fast edge-to-edge crossing the owner asked
/// for on 2026-12-15 (docs/JOURNAL.md). The engine's number: no
/// record states a
/// sawfish speed. At 200 px/s a 960 px screen passes in under 5 s —
/// a dash the player has a beat to read and steer through.
pub(crate) const CORRIDOR_SAWFISH_SPEED_PX_S: f32 = 200.0;

/// The corridor stream's re-entry gap: drawn between this and the sum
/// of it with `CORRIDOR_SAWFISH_GAP_RAND_S`, as the flock's and the
/// storm's gaps are — random, as the owner asked on 2026-12-15, and
/// the same on a `--seed` run.
pub(crate) const CORRIDOR_SAWFISH_GAP_S: f32 = 1.5;
pub(crate) const CORRIDOR_SAWFISH_GAP_RAND_S: f32 = 3.5;

/// Horizontal and vertical extent of a level's lane-block corridor (`RBLOK`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CorridorBand {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

/// Measure the corridor formed by a level's lane-block placements (`RBLOK`).
/// Returns `None` for any level that does not author lane blocks. This is the
/// one reading of that corridor: the school is seated across it, the carried
/// stretch is measured along it, and the view that stops giving ground back
/// starts at its far wall.
pub(crate) fn corridor_band(objects: &[PlacedObject]) -> Option<CorridorBand> {
    let mut left = f32::INFINITY;
    let mut right = f32::NEG_INFINITY;
    let mut top = f32::INFINITY;
    let mut bottom = f32::NEG_INFINITY;
    for object in objects.iter().filter(|object| creatures::is_a_lane_block(object)) {
        left = left.min(object.pos.left as f32);
        right = right.max(object.pos.left as f32);
        top = top.min(object.pos.top as f32);
        bottom = bottom.max(object.pos.top as f32);
    }
    (left < right && top < bottom).then_some(CorridorBand { left, right, top, bottom })
}

/// Distribute unpositioned `(0, 0)` deathless sawfish templates across a water
/// level's `RBLOK` corridor, keeping `CORRIDOR_SAWFISH_COUNT` stream members
/// on spread lanes and dropping the surplus origin-stacked duplicates. Each
/// member is enrolled in the screen-crossing stream (`Creature::crosses_the_-
/// screen`), not left standing its lane.
fn seed_corridor_sawfish(
    mut creatures: Vec<Creature>,
    objects: &[PlacedObject],
    is_water: bool,
    props: &Tunables,
) -> Vec<Creature> {
    let Some(band) = is_water.then(|| corridor_band(objects)).flatten() else {
        return creatures;
    };
    let mut slot = 0usize;
    creatures.retain_mut(|animal| {
        let object = &objects[animal.src_index];
        if !creatures::is_a_corridor_sawfish(object) {
            return true;
        }
        if slot >= CORRIDOR_SAWFISH_COUNT {
            return false;
        }
        let body_height = animal.foot_line.max(1.0);
        seat_corridor_sawfish(animal, band, slot, body_height, props);
        slot += 1;
        true
    });
    creatures
}

/// How far west of the first lane block the tracked school already
/// crosses. NONE — the school is the corridor's own fauna (the owner's
/// word of 2026-12-15, docs/JOURNAL.md: the sawfish show too early at
/// the start of this stretch). CITED, NOT DROPPED: an earlier ruling
/// of the same day extended the school 700 px west of the mouth so no
/// approach stood dead; the same owner then refused the school
/// standing in the water BEFORE the corridor. The stream's own gate
/// (`creatures::flock::keep_the_flock_in_the_view`) parks it east of
/// a view that has not entered the corridor yet — so the school comes
/// as the lion crosses into the lane-block water, and tracks him
/// through all of it from there (`Creature::seat_in_corridor`).
const CORRIDOR_TRACK_APPROACH_PX: f32 = 0.0;

/// Seed the `slot`-th corridor sawfish onto a staggered `(x, y)` lane
/// within `band` and enrol it in the stream at the run's own crossing
/// speed. The `x` spread only fixes the seed and the draw order — the
/// stream re-arms every member around the lion's view (`Creature::
/// seat_in_corridor`, the tracked law); the lanes are the level's
/// water column and stay.
fn seat_corridor_sawfish(animal: &mut Creature, band: CorridorBand, slot: usize, body_height: f32, props: &Tunables) {
    // Cycle upper, mid, bottom, and upper-mid lanes so consecutive sawfish
    // cover the vertical water column while leaving a readable weaving line
    // through the `RBLOK` gaps.
    let depth_fractions: [f32; 4] = [0.16, 0.44, 0.28, 0.94];
    // Start patrol east of the first `RBLOK` wall so sawfish never camp the
    // `KORONA` checkpoint at `x = 1500` on respawn.
    let patrol_left = band.left + 120.0;
    let patrol_right = band.right.max(patrol_left);
    let inset_left = patrol_left + 100.0;
    let inset_right = (patrol_right - 120.0).max(inset_left);
    let step_x =
        if CORRIDOR_SAWFISH_COUNT > 1 { (inset_right - inset_left) / (CORRIDOR_SAWFISH_COUNT - 1) as f32 } else { 0.0 };
    let centre = inset_left + step_x * slot as f32;
    let min_foot = band.top + body_height;
    let max_foot = band.bottom.max(min_foot);
    let depth = depth_fractions[slot % depth_fractions.len()];
    let foot_line = min_foot + (max_foot - min_foot) * depth;
    let facing = if slot.is_multiple_of(2) { Facing::Left } else { Facing::Right };
    // The tracked sky: the school crosses whenever the lion's picture
    // stands at or past the corridor's approach (`CORRIDOR_TRACK_
    // APPROACH_PX` above) and its water ENDS AT THE CORRIDOR'S FAR
    // WALL — the last lane block's own column (the owner's word of
    // 2026-12-16, docs/JOURNAL.md: the school belongs to the corridor,
    // not to the water past it). CITED, NOT DROPPED: the tracked-school
    // law of 2026-12-15 ran this strip to the level's own end
    // (`f32::MAX`), because that word refused dead water past the last
    // block; the same owner's next word named the water east of the
    // corridor the ride's, and asked no sawfish there. The school is
    // still asked at the picture's edge and still flown edge to edge of
    // the picture (`creatures::flock`), so no member stands at this
    // line — the stream simply has no water to enter at once the
    // picture has left it. The opening water west of the approach stays
    // the level's own teaching, unreadied by this school.
    animal.seat_in_corridor(
        centre,
        foot_line,
        (band.left - CORRIDOR_TRACK_APPROACH_PX, band.right),
        facing,
        props.corridor_sawfish_speed_px_s,
    );
}

/// THE CORRIDOR'S OWN PACE: the eastward speed the corridor's water
/// carries a lion at, in this engine's px/s, and the property
/// corridor_current_px_s it lives under. No record states a current —
/// ENA.03's swim states author `T=10,10`, a cap on what the body asks
/// for itself, and the lane blocks it stands across the passage state
/// no water that moves (the module header and §The water that IS the
/// level) — so the magnitude is the engine's and is named, exactly as
/// `CORRIDOR_SAWFISH_SPEED_PX_S` is.
///
/// WHY IT STANDS ABOVE THE GAIT'S CAP AND THE RIDE'S PACE: the owner's
/// word at this stretch, 2026-12-16 (docs/JOURNAL.md), asked the second
/// stage to run of itself and to run faster than the first — and the
/// first stage IS the gait's own speed, `lion::SWIM_SPEED` (90 px/s),
/// with the seabed walk's `lion::RUN_SPEED` (100) under it. 150 px/s is
/// above both and above the mount's `lion::MOUNT_RIDE_SPEED` (120), and
/// it is measured against the passage, not tasted: the carried stretch
/// this level makes is 2 678 px of lane blocks, so the crossing takes
/// ~18 s — one lane block's 380 px per ~2.5 s, which is a beat to read
/// the gap and answer the animal crossing it. At the gait's own 90 the
/// same stretch takes half a minute, which is what the word called slow.
pub const CORRIDOR_CURRENT_PX_S: f32 = 150.0;

/// THE CORRIDOR THAT CARRIES HIM, measured from the level's own
/// placements (`Option` for every level that authors no lane-block
/// corridor, or none under water): east from the last hazard the level
/// hangs at the corridor's mouth — its dripping ceiling, the eastmost
/// `KROPLA` picture it stands — to the corridor's far wall, the last
/// lane block's own column. The level's dripping ceiling is the end of
/// its teaching water: ENA.03 stands its seven at x=1 655…2 202, past
/// the wall fight, and the owner's word of 2026-12-16 asked the carry
/// to begin after he is past that falling part. CITED, NOT DROPPED:
/// the first reading of this law started the carry at the corridor's
/// first lane block (x=1 600) — the same column the wall's own column
/// law closes (gadgets::surfaces::stair_west_line), so a lion brought
/// down that wall would have been carried before he had passed the
/// fight. A level that hangs no dripping ceiling is carried along its
/// whole lane-block corridor. Nothing here is a level name: the scope
/// is the lane blocks and the drips, and a level that places neither
/// is asked nothing.
pub(crate) fn corridor_current(objects: &[PlacedObject], is_water: bool) -> Option<CorridorCurrent> {
    let band = is_water.then(|| corridor_band(objects)).flatten()?;
    let drips = objects
        .iter()
        .filter(|object| is_a_ceiling_drip_generator(object))
        .map(|object| object.pos.left as f32)
        .fold(f32::NEG_INFINITY, f32::max);
    let west = if drips.is_finite() { drips.max(band.left) } else { band.left };
    (west < band.right).then(|| CorridorCurrent::between(west, band.right))
}

/// The level as the flock's copies are read from it: its placements, the
/// copy's body (§A body is its ink, not its canvas), the tuning, the air
/// the level authored, and the framed world every copy's sky is measured
/// in. One bundle so the stream of a member reads as one call.
struct FlockRead<'a> {
    objects: &'a [PlacedObject],
    body: (i32, i32),
    props: Tunables,
    air: Option<[i32; 2]>,
    world: (f32, f32),
}

/// THE STREAM OF ONE FLOCK MEMBER: the copies that fill out the skies
/// this member ANSWERS. WHICH MODELS A SKY RUNS — the record's, where
/// the record speaks. A member whose OWN record authored a strip belongs
/// to that sky, and its art is carried into no other member's: RAN.01's
/// `PTAKI.DES` puts the orzel's member under the block whose strip
/// begins at x=16 200 — the level's last stage — and the user's word of
/// 2026-12-10 ("orzel still appears on begining, shouldnt") is that
/// record read, not overridden: the corner-hunting model of the eastern
/// sky had no business over the level's opening, and the engine's own
/// re-share was putting it there. CITED, NOT DROPPED: the twentieth
/// word's share stands for what the records leave unsaid — a member
/// that names no strip of its own answers every sky of its flock, and
/// no model is invisible to a sky its own record draws — and the tenth
/// word's count stands entire: a strip still runs FLOCK_STREAM_SIZE
/// birds to the bird, the split now asked over the members that sky's
/// records placed (on RAN.01, two western records share the west strip
/// three and two, three eastern ones the east two, two and one). The
/// original stands for one of its own strip's slots; the strip is
/// filled out from there.
fn flock_stream_copies(
    read: &FlockRead,
    members: &[usize],
    strips: &[(f32, f32)],
    object_index: usize,
    object: &PlacedObject,
) -> Vec<Creature> {
    let FlockRead { objects, body, props, air, world } = *read;
    let own = object.bounds.map(|[from, to]| (from as f32, to as f32));
    let fly = |object_index, object: &_, body: (i32, i32), props, air, strip: (f32, f32)| {
        // A flock copy answers the air its record speaks, never a
        // water — the medium arm of `is_actor` is passed nothing.
        let mut copy = Creature::from_placed(object_index, object, body, props, air, None)?;
        // …and the same framed air, asked the same way: the
        // sky a copy is sent to fly is never a taller one and
        // never a shorter one than the level's own.
        copy.fly_within_the_levels_sky(world.0, world.1);
        if Some(strip) != own {
            // This copy carries its member over ANOTHER of the
            // flock's strips — a different sky, never a wider one.
            copy.fly_this_strip(strip);
        }
        Some(copy)
    };
    let mut copies = Vec::new();
    if strips.is_empty() {
        // No member of this flock names a strip: every member
        // answers the one unwritten sky, as the tenth word asked.
        let index = members.iter().position(|m| *m == object_index).unwrap_or(0);
        let want = slots_of_a_strip(index, members.len().max(1), props.flock_stream_size);
        for _ in 1..want.max(1) {
            if let Some(copy) = fly(object_index, object, body, props, air, (0.0, 0.0)) {
                copies.push(copy);
            }
        }
        return copies;
    }
    for &strip in strips {
        let allowed: Vec<usize> = members
            .iter()
            .copied()
            .filter(|m| objects[*m].bounds.is_none_or(|[f, t]| (f as f32, t as f32) == strip))
            .collect();
        let Some(rank) = allowed.iter().position(|m| *m == object_index) else {
            continue;
        };
        let want = slots_of_a_strip(rank, allowed.len(), props.flock_stream_size);
        let take = if Some(strip) == own { want.saturating_sub(1) } else { want };
        for _ in 0..take {
            if let Some(copy) = fly(object_index, object, body, props, air, strip) {
                copies.push(copy);
            }
        }
    }
    copies
}

/// The flock, read off the placements: every member of a `GPTAK…` kind
/// in manifest order, and the distinct strips the level authored those
/// members over (their `bounds=`, which the cook carries from the
/// `GEN_…` blocks that generated them). This is what re-shares the
/// models across the skies of one flock at `actors`.
type FlockMembership = std::collections::BTreeMap<String, (Vec<usize>, Vec<(f32, f32)>)>;

fn flock_membership(objects: &[PlacedObject]) -> FlockMembership {
    let mut flock = FlockMembership::new();
    for (object_index, object) in objects.iter().enumerate() {
        if !object.kind.to_ascii_uppercase().starts_with("GPTAK") {
            continue;
        }
        let entry = flock.entry(object.kind.clone()).or_default();
        entry.0.push(object_index);
        if let Some([from, to]) = object.bounds {
            let strip = (from as f32, to as f32);
            if !entry.1.contains(&strip) {
                entry.1.push(strip);
            }
        }
    }
    flock
}

/// How many birds of ONE MODEL a strip runs: the stream's size shared
/// out over the members that ANSWER the strip, exactly — `total/members`
/// for each and
/// the remainder carried by the lowest-placed members, so the strip runs
/// the stream's number to the bird and no member carries more than one
/// more than an even split. Which members answer a strip is the
/// record's: RAN.01's five members each name their own sky, so the
/// west strip is shared by its two western records (three and two) and
/// the east by its three eastern ones (two, two and one) — five birds
/// where the level placed five, in the skies their records drew (cited
/// at `actors`; the sky those birds keep is measured at
/// `creatures::tests::a_strip_of_the_flock_keeps_the_picture_it_crosses_-
/// busy`). This replaces birds_of_a_strip, which shared the stream only
/// over the members a record listed on that one strip — the split the
/// twentieth word re-shared so no model is invisible to the sky the
/// player actually flies; the word of 2026-12-10 narrowed that share
/// back to what the records leave unsaid.
pub(crate) fn slots_of_a_strip(member_index: usize, members: usize, stream_size: f32) -> usize {
    let members = members.max(1);
    let total = stream_size.max(0.0) as usize;
    total / members + usize::from(member_index < total % members)
}

/// THE LEVEL'S OWN BIRD, as distinct from its flocks: a bird of the
/// `SEP` class — the class the engine already knows as the level's last
/// bird — that NO GENERATOR authored a strip for. RAN.01's `PTAKI.DES`
/// generates all five of its flock birds under `GEN_RAN` blocks whose
/// `x_start`/`x_end` the cook carries as `bounds=`, and then places its
/// yellow bird once, itself: `SEP_RAN,dummy,sep_old.mov,14800,230`,
/// `damage=20`, with its own egg (`POCISK,jajo.ani,jajo.mov`) and no
/// strip anywhere. Measured over every staged bundle, this is one
/// placement: the `SEP`/`SEP2` birds of ZARIA.01, ZARIA.02 and
/// TUNGA2.12 all carry an authored `bounds=` strip.
pub(crate) fn the_levels_own_bird(object: &ll_format::manifest::PlacedObject) -> bool {
    object.kind.to_ascii_uppercase().starts_with("SEP") && object.bounds.is_none()
}

/// THE LEVEL'S OWN BIRD SITS THE ROCK HIS LEVEL DREW — asked once, after
/// its ground is built. The bird the level placed itself, at its own post
/// in the middle of the level's volcanoes, has its feet set on the top the
/// level's OWN PICTURE draws at that column: the face of the front-most
/// layer, the same face a ride is stopped by (`layer_art::painted_ground`).
/// Measured on the shipped RAN.01: `plan1.png` column 2 000 — the world's
/// x=14 800, which is where `PTAKI.DES` places him — is a rock top: its
/// first inked row is 229 and the face this engine builds from it stands
/// at y=237 (`layer_art::tests::the_rock_under_the_levels_own_bird_is_
/// its_own_post` pins the number). The record's line
/// `SEP_RAN,dummy,sep_old.mov,14800,230` builds feet at 295 — a record's
/// `y` is his picture's top line, see `spawn_pos` — so the record itself
/// sat him 58 px INTO his own rock; and the
/// first reading of this function asked the level's WALKING ground, found
/// the floor of the band 44 px under his feet (`ran.blk` 14 450…14 950 at
/// y=339), and stood him at the foot of the rock he is drawn on top of —
/// which the user refused the next day (2026-12-07: "siting sep model is
/// to low should sit on rock not below"). The tenth word's two words
/// stand: the model sits on stone, and the fight is in the middle of the
/// volcanoes; what moved is which surface is his stone. CITED, NOT
/// DROPPED: this sitting's sixth word, which held the same bird out of
/// its picture until the level's end stage and flew it the arena — the
/// record's own post is its stage.
///
/// The seat is taken only where a surface the level itself recorded stands
/// at his post — within two of his own heights, above or below. A bird no
/// record carries is left at the line its record wrote and the load says
/// so at `warn`, because that is a record this engine cannot honour.
pub(crate) fn seat_the_levels_own_bird(
    animals: &mut [Creature],
    manifest: &ll_format::manifest::Manifest,
    painted: &crate::layer_art::PaintedGround,
    terrain: &Terrain,
) {
    for animal in animals.iter_mut().filter(|animal| the_levels_own_bird(&manifest.objects[animal.src_index])) {
        let post = (animal.centre, animal.foot_line);
        // The rock first, asked as the ride is asked — what face of the
        // level's own picture stands at this world column — and only if
        // the picture carries nothing at that column, the level's walking
        // ground under the post. Both are bounded by his own reach
        // (`Creature::surface_search_reach`, two of his heights): a surface further away
        // than that is the level's floor, not his stone. Measured on the
        // shipped record: his post reads y=230 as his PICTURE'S TOP LINE
        // (`spawn_pos` adds the rest frame's 65 px, so the built feet
        // come to 295) and the rock at his column stands at 237 — 58 px
        // above his feet, well inside two bodies; the band's floor is at
        // 339, 44 px below them and inside the same reach, which is why
        // the picture is asked first and the ground only as a fallback.
        let reach = animal.surface_search_reach();
        let drawn = painted.the_highest_face_across(post.0, post.0 + 1.0);
        let (seat, stood_on) = match drawn {
            Some(line) if (line - post.1).abs() <= reach => (line, "the rock its own picture draws at that column"),
            None => match terrain.surface_below(post.0, post.1, post.1 + reach) {
                Some((_, line)) => (line, "the ground its own records lay under that post"),
                None => (post.1, "nothing its records carry"),
            },
            _ => (post.1, "nothing its picture carries at his post"),
        };
        animal.sit_his_stone(post.0, seat);
        // HIS STAGE IS FOUGHT OVER THE GROUND HIS LEVEL LAID UNDER HIM.
        // The walking ground under his stone — asked at the same reach this
        // function asks his stone at, and named by that polyline's own two
        // ends — is the line his circle does not cross. What he holds in
        // the air is measured from that ground's own line, which is the
        // third thing this says him (`creatures::fight::BOSS_FLIGHT_LIFT_
        // PX`). It is the same
        // record the arena law reads when it brings the level's ride down
        // onto it (`crate::bird_plate::answer_the_ground_the_levels_bird_waits_on`):
        // RAN.01's `ran.blk` plate at x=14 450…14 950, the ground its
        // volcano band and its crown stand on. Without it the circle walks
        // him off his own stage: measured the day the flight line was
        // raised, the circle's own legs carried him 690 px west of the rock
        // he was placed on and his bodies fell on ground no part of his
        // arena is. His LEAVING states are not bounded by it — the way off
        // the arena is his record's own and ends out of the picture — and a
        // bird whose level lays no ground under his post keeps no bound.
        if let Some((west, east, line)) =
            terrain.ground_extent_below(animal.centre, animal.foot_line, animal.foot_line + reach)
        {
            animal.tell_of_his_stage_ground((west, line, east));
        }
        // Said by name and post, because a level's boss has to say where
        // it is and what it waits for.
        if stood_on.starts_with("nothing") {
            log::warn!(
                "the level's own {} sits at ({:.0},{:.0}) on {stood_on} — it keeps the line its record wrote",
                manifest.objects[animal.src_index].kind.to_ascii_lowercase(),
                animal.centre,
                animal.foot_line,
            );
        } else {
            log::info!(
                "the level's own {} sits his stone at ({:.0},{:.0}): {stood_on}, in the middle of its level's \
                 volcanoes",
                manifest.objects[animal.src_index].kind.to_ascii_lowercase(),
                animal.centre,
                animal.foot_line,
            );
        }
    }
}

/// The level's set-piece machines, read off its placements: everything
/// whose REST state waits behind a gate (`gadgets::is_gadget`) and
/// that no other body of this engine already owns — the lake and the
/// boulders answer to `mechanics`, an animal's gated death row
/// belongs to its own `Creature` body (see `is_gadget` for why that
/// one is not a machine), and a crown is driven by `Crown` below.
pub(crate) fn level_gadgets(objects: &[PlacedObject], owners: &[Owner], props: Tunables) -> Vec<Gadget> {
    objects
        .iter()
        .enumerate()
        .filter(|(object_index, _)| owners[*object_index] == Owner::Machine)
        .filter_map(|(object_index, object)| Gadget::from_placed(object_index, object, props))
        .collect()
}

/// The level's crown placements (`KORONA`). A crown's `A_IDLE` really
/// IS gated — `K_NEVER`, held until the engine says — so the data
/// alone reads it as a wound machine, and the machine is exactly what
/// kept it from moving: it draws the rest frame and waits for a
/// contact its families have no handler for, while `Crown` below ran
/// the twist on the placement's own animator. One owner per placement:
/// the crown's is `Crown`, which is what its record describes —
/// `A_IDLE`'s only transition is `A_TWIST` raised by `K_GEN1`.
pub(crate) fn is_crown(object: &PlacedObject) -> bool {
    object.kind.eq_ignore_ascii_case("KORONA")
}

/// THE LEVEL'S VOLCANOES, and what the same class draws that is not one
/// (the user, 2026-12-07, at RAN.01: "volcanos should be solid", and of
/// the three ways to answer it he chose the wall: solid, picture-sized,
/// costing no damage — then the same day, flying the level's second stage,
/// the second half: "now its blocking at the end on lava from volcanno,
/// but shouldn't, lava should be penetrable, but eruptions should be with
/// some interval to not give demage every time and give oportunity to move
/// without hurt". What stands is the machine; what it throws is lava.)
///
/// What the class is, the level says: `RAN.DES` writes
/// `animacje=none,wulkany.des,dymy.des` — its animation lists are the
/// volcanoes and the smokes — and the placements those lists write are the
/// class `DNGANI`. The class carries more than volcanoes, and the element
/// each placement's own states name says which it is: the sheet is the
/// class and the element (`dngani_gejzer`), the element being the member
/// `hd/ANIMACJE` names. `VOLCANO_ELEMENTS` are the eruption's three — the
/// geyser, the lava, and the rock it throws. What the class draws and is
/// NOT asked here: `dym`, "smoke", 102 of RAN.01's 133 — gas is not a
/// thing to fly into — and `niet1`/`niet2`, the 17 bats the v0.3 census
/// answered as animated decor (docs/roadmap/v0.3-0.9.md, the RAN.01 census
/// answer 4, re-looked at on 2026-12-07 against the art: `dngani_niet1`
/// frame 0 is a 302×211 black block and its later rows are a 76×69 bat, so
/// reading those placements as volcano cones was a mistake of mine, not a
/// reading of the records). Measured over every bundle the same day, those
/// three spellings are the only volcano elements any of them carries.
///
/// CITED, NOT DROPPED: no `DNGANI` placement of any shipped bundle writes
/// a `SOLID` word in any state, and none carries a `collision=` line — on
/// the literal reading of the records nothing here is a body at all (all
/// 133 of RAN.01's, and the 14 volcanoes among them, measured 2026-12-07).
/// The volcano class is named anyway, by its own kind words
/// (`is_a_volcano`), because the owner asked for that class by name on
/// 2026-12-07 ("volcanos should be solid") and asks it again through the
/// elements he names. It is NOT the old animal default: that one — any
/// animal with rows to bite with is a body whatever its record wrote — was
/// retired on 2026-12-13 (see `combat::push_lion_off_bodies`), and this
/// class stands on a name the owner gave, not on a missing word. The picture
/// decides the size: the volcano's box is the frame its own animator is
/// drawing, which is what the player steers by, and it grows and shrinks
/// with the eruption the record cycles — and since the same day's second
/// word on it, what the cycle is DRAWING decides which half of the law
/// answers: at rest the machine stands, erupting it is lava, penetrable,
/// and paid for once per eruption (`combat::answer_the_volcanoes`).
///
/// Returns the placements and the count of the class left out — the load
/// line says both, so a run of this level can see what it is asking of the
/// level and what it is not.
pub(crate) struct VolcanoClass {
    /// The placements whose machine STANDS — the geyser's cone and the rock
    /// the volcano throws — while they are at rest, asked of every body
    /// (`combat::answer_the_volcanoes`). While they are erupting they are
    /// lava like any other's and nothing stands them.
    pub solid: Vec<Volcano>,
    /// The placements that BURN — the `lawa` element, colourful lava running
    /// in a channel. It never stands: the user's word of 2026-12-07 on the
    /// level's second stage, "colorfoul lava should be penetrable but give
    /// demage to lion in baloon", and the same day's second word on the
    /// whole class — "now its blocking at the end on lava from volcanno,
    /// but shouldn't, lava should be penetrable, but eruptions should be
    /// with some interval to not give demage every time and give oportunity
    /// to move without hurt". The picture's own box is what the meet is
    /// asked against, and the cost is the class's authored `damage=`, paid
    /// like any other blow — once per eruption, which is the interval.
    pub burning: Vec<Volcano>,
    /// How many placements of the class stay nothing at all — the smoke
    /// and the bats, which are the level's picture. Their count is said
    /// at the load, and their element decides one more thing, a render
    /// matter: `smoke` below.
    pub not_volcanoes: usize,
    /// The placements whose element is `dym` — smoke, in the class's own
    /// word. Gas is not a body and it is not behind the player either: it
    /// is drawn OVER the figure, so a balloon that flies into a plume is
    /// seen inside it (the user, 2026-12-07: "balloon with lion should
    /// fly in back of smog/dym from volcanno not foreground"). RAN.01's
    /// `dymy.des` writes 102 of them; no other bundle this cook carries
    /// holds the element at all, so no other level's picture moves.
    pub smoke: Vec<usize>,
}

/// One placement of the class, as the physics asks it — INCLUDING its own
/// animation, which the load takes over from the draw: a volcano is not a
/// looping strip, it is a state chain, and the physics is what runs it so
/// that the picture and the body are one clock (`combat::answer_the_
/// volcanoes` advances it and `present::volcano_sprite` draws the row it
/// reached).
#[derive(Clone)]
pub(crate) struct Volcano {
    /// The placement, by index in `manifest.objects`.
    pub object: usize,
    /// For each of the placement's art states, the height of the TALLEST
    /// picture that state draws — in the level's own words, `A_RUN` is
    /// 45..49 px of cone and `A_HIGH` is 185..213 px of column.
    pub state_heights: Vec<u32>,
    /// The CONE: the shortest of those. Whichever state a placement runs,
    /// the one the level authored at the size of its machine is its vent,
    /// and the line it draws is what separates the machine from what it
    /// throws — the user, 2026-12-07: "volcanos should be solid" for the
    /// machine, "lava should be penetrable" for what it throws. Measured on
    /// RAN.01's fourteen volcanoes: 49 px for a geyser, 14 px for a lava
    /// channel, 14 px for the rock.
    pub cone: u32,
    /// Where its own state chain has reached: which state, which row of it,
    /// and how far into that row. The chain is the placement's own
    /// `transitions` (`combat::answer_the_volcanoes` follows them); this is
    /// the only clock it has, and the draw reads it.
    pub state: usize,
    pub row: usize,
    pub clock: f32,
    /// Whether THIS eruption has burned the lion already. An eruption burns
    /// once, not once a tick and not once a touch: the user's second word
    /// of 2026-12-07 — "eruptions should be with some interval to not give
    /// demage every time and give oportunity to move without hurt" — and
    /// the interval is the record's own chain: this is cleared when the
    /// placement is back at its vent, and for the class whose chain names
    /// `K_GEN1` — contact with the lion — the eruption itself ends at the
    /// touch that paid it.
    pub burned: bool,
}

impl Volcano {
    /// Whether the state it is running is an eruption rather than its vent:
    /// the state draws taller than the machine's own cone.
    pub(crate) fn erupting(&self) -> bool {
        self.state_heights.get(self.state).copied().unwrap_or(0) > self.cone
    }

    /// The picture it is showing: `(state, frame, mirrored)` — the row of
    /// the state its chain has reached. ONE answer for the body and for the
    /// draw, so the box is always the picture the player steers by.
    pub(crate) fn shown_picture(&self, object: &PlacedObject) -> Option<(usize, usize, bool)> {
        let anim = object.anims.get(self.state)?;
        let (frame, _, mirrored) = *anim.timeline.get(self.row).or_else(|| anim.timeline.first())?;
        Some((self.state, frame, mirrored))
    }
}

/// Read the `DNGANI` class by the ELEMENT its own states name (see
/// [`volcano_element`]) and split it three ways: the machines that stand
/// while they are quiet, the lava that never stands, and the rest that is a
/// picture. The smoke's placements are still counted as pictures — being
/// drawn in front of the player is not being a body.
pub(crate) fn the_volcanoes(manifest: &Manifest) -> VolcanoClass {
    let mut read = VolcanoClass::default();
    for (index, object) in manifest.objects.iter().enumerate() {
        if !object.kind.eq_ignore_ascii_case("DNGANI") {
            continue;
        }
        match object.anims.iter().map(|anim| volcano_element(&anim.sheet)).max() {
            Some(element) if SOLID_VOLCANO_ELEMENTS.contains(&element) => {
                read.solid.push(the_volcano(manifest, object, index));
            }
            Some(element) if BURNING_VOLCANO_ELEMENTS.contains(&element) => {
                read.burning.push(the_volcano(manifest, object, index));
            }
            Some(element) => {
                if element == SMOKE_ELEMENT {
                    read.smoke.push(index);
                }
                read.not_volcanoes += 1;
            }
            None => read.not_volcanoes += 1,
        }
    }
    read
}

/// The placement as the physics asks it: itself, and what each of its art
/// states draws — the height of the tallest picture a state names, which is
/// how the cone (the shortest of the states) and the eruption (any state
/// above it) are told apart. A placement with no art of its own has no cone
/// and asks nothing of anybody.
fn the_volcano(manifest: &Manifest, object: &PlacedObject, index: usize) -> Volcano {
    let state_heights: Vec<u32> = object
        .anims
        .iter()
        .map(|anim| {
            // One entry per state, in the order `Volcano::state` counts: a
            // state whose art is not in the bundle draws nothing, which is
            // a height of none, not a state that disappears from the chain.
            let Some(sheet) = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet) else {
                return 0;
            };
            let rows = || anim.timeline.iter().map(|&(frame, _, _)| frame).chain(std::iter::once(anim.frame as usize));
            rows().filter_map(|frame| sheet.frames.get(frame)).map(|picture| picture.height).max().unwrap_or(0)
        })
        .collect();
    Volcano {
        object: index,
        cone: state_heights.iter().copied().min().unwrap_or(0),
        state_heights,
        state: 0,
        row: 0,
        clock: 0.0,
        burned: false,
    }
}

impl Default for VolcanoClass {
    /// A level with no `DNGANI` placement: nothing stands, nothing burns,
    /// nothing drifts in front.
    fn default() -> Self {
        Self { solid: Vec::new(), burning: Vec::new(), not_volcanoes: 0, smoke: Vec::new() }
    }
}

/// The element a placement's art names itself by: the class and the
/// element, as the cook wrote them (`dngani_gejzer`). `""` for a sheet
/// that is not the class's at all.
fn volcano_element(sheet: &str) -> &str {
    sheet.strip_prefix("dngani_").unwrap_or("")
}

/// The elements the level's own container names its eruption with, and
/// which of them are walls. The geyser and the rock it throws stand; the
/// lava is penetrable and costs a blow (the user, 2026-12-07, in two
/// orders: "volcanos should be solid" for the stage the balloon starts
/// in, and "colorfoul lava should be penetrable but give demage to lion
/// in baloon" for the stage past its first crown — the colourful lava is
/// what the `lawa` pictures draw, and it begins east of that crown).
const SOLID_VOLCANO_ELEMENTS: [&str; 2] = ["gejzer", "kamole"];
const BURNING_VOLCANO_ELEMENTS: [&str; 1] = ["lawa"];

/// The element that is gas: the class's own word `dym`, "smoke".
const SMOKE_ELEMENT: &str = "dym";

/// THE LEVEL'S OWN LIGHTNING — a picture the level drew BLANK at the start of
/// its own chain, which flashes on that chain's clock and asks its thunder at
/// the flash.
///
/// The class is the record's SHAPE, not a kind word: a placement that names no
/// physics and no collision box, whose every state hands off to another of its
/// own states and by no edge but `AC_TIME` — its clock run out, no meeting, no
/// key, no distance — and whose first state opens on a row whose frame the bake
/// found NO ink in. A picture the level drew empty at the opening of its own
/// chain is a thing that is NOT there between its appearances; what follows on
/// the clock is what it shows.
///
/// Measured over every bundle this cook carries (2026-12-10): 52 placements in
/// RAN.01 — 33 with two states, 19 with four — and none in any other level.
/// They are the game's own `PIOR_RAN` (`piorun1/2/3.ani`), placed at the top
/// of the world, y=0, every 600 px along its 28 800; `RAN.DES` names no list
/// for them, so nothing but this reading reaches them. The two-state chain,
/// verbatim from the shipped bundle: `[A_RUN]` one blank row of 100 ms,
/// `AC_TIME` → `[A_RUN1]` the bolt for 100 ms then blank for 300 ms, `AC_TIME`
/// back. `[A_RUN1]` also writes `sample=0`, and row 0 of this level's
/// `sound.des` is `grzmot.wav` — THUNDER. The flash and its sound are one
/// record.
///
/// WHY IT NEVER FLASHED: the generic playback of a placement runs its FIRST
/// state's rows and loops them (`object_animator`), and frame 0 of these is
/// empty — so the level's lightning drew nothing, forever, and the thunder its
/// second state asks was never asked. A state chain whose edges are all its own
/// clock is not a strip to loop; that is the same reading the volcano class
/// already carries (`Volcano`'s own comment, `combat::step_the_volcano_cycle`),
/// and this uses the same clock.
pub(crate) struct Lightning {
    /// The placement, by index in `manifest.objects`.
    pub object: usize,
    /// Where its own chain has reached — the only clock it has, and the draw
    /// and the sound both read it (`combat::answer_the_lightning`).
    pub state: usize,
    pub row: usize,
    pub clock: f32,
    /// Whether this placement is in the middle of a strike — the only time its
    /// chain moves, and the reason a level with 52 of them shows one bolt
    /// instead of a strobe (`Storm`).
    pub striking: bool,
}

impl Lightning {
    /// The picture its chain has reached: `(state, frame, mirrored)`. A row of
    /// a frame the level drew with no ink in it is NO picture: the answer is
    /// `None` and the draw draws nothing, which is what the level drew there.
    /// A placement that is not striking stands on the blank row its chain
    /// opens on, which is the same answer — this is what "not there between its
    /// flashes" costs at the draw.
    pub(crate) fn shown_picture(&self, object: &PlacedObject, manifest: &Manifest) -> Option<(usize, usize, bool)> {
        let anim = object.anims.get(self.state)?;
        let (frame, _, mirrored) = *anim.timeline.get(self.row).or_else(|| anim.timeline.first())?;
        draws_any_ink(manifest, &anim.sheet, frame).then_some((self.state, frame, mirrored))
    }

    /// How long ONE of this placement's strikes is, in seconds of this engine's
    /// clock: the states of its chain that draw ink anywhere, at the row
    /// durations their own records write. RAN.01's `[A_RUN1]` writes 100 ms of
    /// bolt and a 300 ms row the bake found no ink in before handing back, and
    /// its `[A_RUN]` draws no ink at all and counts for nothing — so a strike
    /// is that record's 400 ms, and the no-ink row inside it is the record's
    /// own way of ending a flash. That is why the light over the picture fades
    /// across the whole 400 ms and not only across the 100 ms of ink.
    pub(crate) fn the_strikes_length_seconds(object: &PlacedObject, manifest: &Manifest) -> f32 {
        object
            .anims
            .iter()
            .filter(|anim| anim.timeline.iter().any(|(frame, _, _)| draws_any_ink(manifest, &anim.sheet, *frame)))
            .map(|anim| anim.timeline.iter().map(|(_, ms, _)| *ms as f32).sum::<f32>())
            .sum::<f32>()
            / 1_000.0
    }
}

/// How long the sky may stand between its bolts, at the shortest: the user's
/// own number, 2026-12-10 ("lighting should appears randomly, between 10-20s").
/// The record's own hold word (`time=100,150` on every `[A_RUN]` of this class)
/// is cited and overridden in [`Storm`]'s comment, and the measurement that made
/// it necessary is in `docs/engine-conventions.md`.
pub(crate) const STORM_GAP_SECONDS: f32 = 10.0;

/// How much wider than `STORM_GAP_SECONDS` the drawn gap may be: 10 s of room,
/// so a strike lands somewhere between 10 and 20 s after the last one. Random
/// per strike, from the run's own stream — a storm that came every 15 s on the
/// nose would be a machine again, which is what the word refused.
pub(crate) const STORM_GAP_RAND_SECONDS: f32 = 10.0;

/// WHEN THE LEVEL'S LIGHTNING MAY APPEAR: the storm, as distinct from the
/// lightnings themselves. One strike at a time, drawn at an interval, and the
/// strike itself is the placement's own record — its chain, its rows, its
/// thunder, unchanged.
///
/// WHY A CLOCK AT ALL, measured off the shipped records on 2026-12-10: each of
/// RAN.01's 52 lightnings opens its chain with one blank row of 100 ms and
/// `AC_TIME` hands it back to that row for ever, so left to the clock its own
/// record names the level shows a bolt twice a second at every one of the 52,
/// in phase, from one end of the level to the other. That is what the word
/// refused ("lightings appears much to often"). CITED, NOT DROPPED: the same
/// records write a hold — every `[A_RUN]` of `pior_run`/`pior_seq` carries
/// `time=100,150` — but that word's unit is readable from nothing in the
/// shipped data (its own reading lives in `ll_format::mov`, which carries a
/// single value and cannot read a pair at all), and taken at the clock these
/// rows run on it is 62…94 ms: no hold at all, and every one of the 52 flashing
/// twice a second in phase with its neighbours. So
/// the hold is this engine's, at the user's own numbers (2026-12-10: "lighting
/// should appears randomly, between 10-20s"), stated as the two properties
/// `storm_gap_seconds` plus `tunables.storm_gap_rand_seconds` of room; the law
/// and the measurement are `docs/engine-conventions.md`.
pub(crate) struct Storm {
    /// Seconds until the next strike is asked for, counted on the fixed step
    /// like every other machine these records run. `unarmed` keeps the first
    /// gap from being drawn before the run's properties are in hand.
    until_the_next_strike: f32,
    unarmed: bool,
    /// The run's own chance: `--seed` fixes the storm, a played run does not
    /// get the same sky twice. This stream is kept apart from
    /// `powerups::Draw` and `creatures::FlockDraw` on purpose — one shared
    /// stream would move the question boxes' grants and the sky's flocks every
    /// time a bolt was drawn.
    draw: StormDraw,
    /// The light this engine puts over the whole picture when a bolt appears:
    /// how much of it is left, and the length it was asked for. `0.0` left is
    /// no light at all, which is every moment except a strike.
    pub light_left: f32,
    pub light_length: f32,
}

impl Storm {
    /// The storm of one run, seeded as the run's other chances are
    /// (`World::flock_draw`, `World::draw`). Its first gap is drawn at the
    /// first step, once the run's properties are in hand — so the opening
    /// picture of a level, which is what the windowless `--shot` measures, is
    /// never lit, and a level's own section of `config/levels.ron` is what
    /// bounds the first gap like every other one.
    pub(crate) fn new(seed: Option<u64>) -> Self {
        Self {
            until_the_next_strike: 0.0,
            unarmed: true,
            draw: StormDraw::new(seed),
            light_left: 0.0,
            light_length: 0.0,
        }
    }

    /// One step of the fixed clock: the countdown, and the light running out.
    /// Answers true on the one step a strike is asked for; who answers it is
    /// the level's business (`combat::answer_the_lightning`).
    pub(crate) fn step(&mut self, dt: f32, props: &Tunables) -> bool {
        self.light_left = (self.light_left - dt).max(0.0);
        if self.unarmed {
            self.unarmed = false;
            self.draw_the_gap(props);
            return false;
        }
        self.until_the_next_strike -= dt;
        if self.until_the_next_strike > 0.0 {
            return false;
        }
        self.draw_the_gap(props);
        true
    }

    /// The next gap, drawn between the two numbers the user gave: never under
    /// the first, never over the sum.
    fn draw_the_gap(&mut self, props: &Tunables) {
        self.until_the_next_strike = props.storm_gap_seconds + self.draw.unit() * props.storm_gap_rand_seconds;
    }

    /// A bolt stands: the picture is lit for exactly as long as the record's
    /// own flash (`Lightning::the_strikes_length_seconds`).
    pub(crate) fn light_the_screen(&mut self, seconds: f32) {
        self.light_left = seconds;
        self.light_length = seconds;
    }

    /// How lit the picture is, 0.0…1.0: full at the strike, and out by the end
    /// of the record's flash. The record's rows say the same thing about the
    /// bolt itself — its ink stands for one row and its next row draws no ink
    /// — so the light goes the way the picture's own art goes.
    pub(crate) fn how_lit(&self) -> f32 {
        if self.light_length <= 0.0 || self.light_left <= 0.0 {
            return 0.0;
        }
        (self.light_left / self.light_length).clamp(0.0, 1.0)
    }
}

/// THE STORM'S OWN CHANCE — the same xorshift64 stream as `powerups::Draw` and
/// `creatures::FlockDraw`, seeded the same way: `--seed` fixes it, a windowed
/// run takes the clock, and every acceptance anchor that names a seed gets the
/// same storm twice.
#[derive(Clone, Debug)]
pub(crate) struct StormDraw {
    state: u64,
}

impl StormDraw {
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

/// The placements of this class, read off the shipped records — see
/// [`Lightning`] for the reading and its measured extent. A level that places
/// none of them has no lightning, and nothing here moves its picture.
pub(crate) fn the_levels_lightning(manifest: &Manifest) -> Vec<usize> {
    manifest
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| opens_its_own_chain_blank(object, manifest))
        .map(|(index, _)| index)
        .collect()
}

/// The class test, in the order the records can be asked: no body of any kind,
/// a chain of its own clock only, and an opening row that draws nothing.
fn opens_its_own_chain_blank(object: &PlacedObject, manifest: &Manifest) -> bool {
    if object.raw
        || object.physics.is_some()
        || !object.collision.is_empty()
        || object.anims.len() < 2
        || !object
            .anims
            .iter()
            .all(|anim| !anim.transitions.is_empty() && anim.transitions.iter().all(|(_, word)| word == "AC_TIME"))
    {
        return false;
    }
    let first = &object.anims[0];
    let opened_on = first.timeline.first().map_or(first.frame as usize, |(frame, _, _)| *frame);
    !draws_any_ink(manifest, &first.sheet, opened_on)
}

/// Whether the frame this sheet carries at `index` puts any ink on the screen
/// at all — the question the cook answered when it wrote the frame's `ink` box
/// (`ink_box` finds none for a frame with no untransparent pixel). A sheet or
/// frame the bundle does not carry draws nothing, so it is answered `false`.
fn draws_any_ink(manifest: &Manifest, sheet: &str, index: usize) -> bool {
    manifest
        .sheets
        .iter()
        .find(|baked| baked.name == sheet)
        .and_then(|baked| baked.frames.get(index))
        .is_some_and(|frame| frame.ink.is_some())
}

/// THE METAL'S OWN SIZE — the side of the square the anchor's blow is asked
/// in. The metal is one rigid object and its own pictures say how big it is:
/// measured off the shipped frames of both swings (36 rows, 2026-12-16), the
/// part of the picture a 9×9 block of ink fits inside — the anchor's body, its
/// stock and its flukes, against the 4…8 px line of its chain — never spans
/// more than 61 px across or 71 px down, and at almost every row it measures
/// 50…60. The box is that size. CITED, NOT DROPPED: what stood here until this
/// reading was the square of the cell's narrow side (2026-12-13), and a cell
/// whose chain lies out along its own width — `kotwica_0001`'s first row, a
/// 254×111 cell — answers that as an 111×111 box over a 58×52 piece of metal:
/// the reach the owner reported on 2026-12-16 was that box, not the anchor.
/// Playability outranks the literal canvas (§Playability and consistency in
/// AGENTS.md), the record it overrides is named here, and the law with the
/// measurement stands in docs/gameplay-mechanics.md §TWO PICTURES HANG ON A
/// CHAIN.
pub(crate) const ANCHOR_METAL_SIDE_PX: f32 = 60.0;

/// THE CHAIN-HUNG ANCHORS — ENA.03's two `KOTWICA` pictures, let down on
/// their chains from the top of its opening at (1580,50) and (1400,50).
///
/// The element is the owner's, in his words (2026-12-13): "the chain and
/// anchor are moving and he takes dmg for hit but only for the hit in the
/// anchor part… they moving and hurt but only by touch anchor part not
/// chain". The records themselves say nothing that would name it: one
/// `A_RUN` state, 31 rows for `kotwica_0001` (frames 0..15 and back to 0,
/// 260…410 ms each — one swing 10.31 s) and 39 for `kotwica_1001` (0..19 and
/// back, 13.75 s), with no `physics=`, no `SOLID` word, no ATC window and no
/// `damage=`. So the family is named by its kind word, as every element
/// here is, and what the owner did not ask stays unwritten: an anchor's
/// picture answers no face and no hold, and no blow ends it.
///
/// The swing IS that state: its frames run the anchor from lying along its
/// chain to hanging under it. One clock answers for that picture and for
/// the metal's box, as it does for the level's volcanoes and its lightning
/// (`combat::step_the_volcano_cycle`, `combat::answer_the_lightning`); the
/// generic placed-object animator this load built for them is taken away for
/// the same reason, at `world/level_records::read_the_levels_animals`.
#[derive(Clone)]
pub(crate) struct Anchor {
    /// The placement, by index in `manifest.objects`.
    pub object: usize,
    /// Where its own chain has reached — the only clock it has, and the draw
    /// and the body both read it (`combat::answer_the_chain_hung_anchors`).
    pub state: usize,
    pub row: usize,
    pub clock: f32,
    /// Whether the metal is on him right now. The only re-arming this family
    /// has, and the same law as `Creature::open_touch_window`: a body that
    /// stays against a swing that keeps touching pays once per touch, not
    /// once per blink.
    pub met: bool,
}

impl Anchor {
    /// The picture its chain has reached: `(state, frame, mirrored)`. A row
    /// of a frame the level drew with no ink in it draws nothing, and the
    /// metal is not there either.
    pub(crate) fn shown_picture(&self, object: &PlacedObject) -> Option<(usize, usize, bool)> {
        let anim = object.anims.get(self.state)?;
        anim.timeline
            .get(self.row)
            .or_else(|| anim.timeline.first())
            .map(|(frame, _, mirrored)| (self.state, *frame, *mirrored))
    }

    /// THE ANCHOR PART OF THE PICTURE — the box the metal stands in, which
    /// is the only part of these pictures that costs a body a blow. The
    /// chain's ring is the point the picture is drawn by: the frame's
    /// `source_anchor`, which `placed_picture_box` and `present::picture_at`
    /// both stand at the placement's own point. The chain leaves the cell
    /// through the edge the ring stands on, and the metal is at the opposite
    /// corner — so the box is `ANCHOR_METAL_SIDE_PX`, the metal's own measured
    /// size, stood at that corner: 60×60 for `kotwica_0001`'s first frame (a
    /// 254×111 cell whose ring stands at (253,4)) and 57×57 for
    /// `kotwica_1001`'s (a 180×57 cell, ring (178,24)) — that second picture
    /// is no taller than the metal, so its box was already its own size and
    /// stays. CITED, NOT DROPPED: the box belongs to the row the chain has
    /// reached, not to one frame — the swing is the level's own picture of the
    /// element, and a box that stood still through it would price air where
    /// the metal is not.
    pub(crate) fn the_anchors_part_of_the_picture(
        &self,
        object: &PlacedObject,
        manifest: &Manifest,
    ) -> Option<(f32, f32, f32, f32)> {
        let (state, frame_index, _) = self.shown_picture(object)?;
        let sheet = object.anims.get(state).map(|anim| anim.sheet.as_str())?;
        let picture =
            manifest.sheets.iter().find(|baked| baked.name == sheet).and_then(|baked| baked.frames.get(frame_index))?;
        // A frame the level drew with no ink in it has no metal in it either.
        picture.ink?;
        let whole = crate::placed_picture_box(manifest, object, state, frame_index)?;
        let (wide, high) = (picture.width as f32, picture.height as f32);
        let (ring_x, ring_y) = (picture.source_anchor.left as f32, picture.source_anchor.top as f32);
        // Never bigger than the metal, and never bigger than the picture that
        // row draws. Where a cell is narrower and shorter than the metal the
        // box is the picture — which is honest: a cell that small is the metal
        // and nothing else.
        let side = wide.min(high).min(ANCHOR_METAL_SIDE_PX);

        // The corner diagonally opposite the ring, in each axis at a time.
        // Where a cell is square the corner question has no far side and the
        // box is the picture — which is honest: a square picture of this
        // element has no chain end to leave out.
        let (left, top) = (
            if ring_x >= wide - ring_x { whole.0 } else { whole.2 - side },
            if ring_y >= high - ring_y { whole.1 } else { whole.3 - side },
        );
        Some((left, top, left + side, top + side))
    }
}

/// The family word: `KOTWICA`, the Polish for the anchor these pictures
/// draw. Named by family, not by the shape of the record — one `A_RUN`
/// state of swing frames looks like the level's other scenery — and the
/// owner's word is the record that names it ([`Anchor`]'s comment).
pub(crate) fn is_a_chain_hung_anchor(object: &PlacedObject) -> bool {
    object.kind.eq_ignore_ascii_case("KOTWICA")
}

/// The level's chain-hung anchors. Measured over every bundle this cook
/// carries (2026-12-13): ENA.03's two, and none in any other level.
pub(crate) fn the_chain_hung_anchors(manifest: &Manifest) -> Vec<Anchor> {
    manifest
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| is_a_chain_hung_anchor(object))
        .map(|(index, _)| Anchor { object: index, state: 0, row: 0, clock: 0.0, met: false })
        .collect()
}

/// THE DRIPPING CEILING — ENA.03's seven `KROPLA` generators, stood at its roof
/// at (1655,30) (1734,38) (1882,45) (2037,45) (2112,40) (2137,40) and (2202,42),
/// every one on the level's nearest drifting plan (`plane: 2` = `plan1a`).
///
/// The owner's word (2026-12-14, his second ENA.03 list): *"should be implemented
/// droped drops — dripping at designated points, dealing damage on contact"*.
/// CITED, NOT DROPPED: this narrows this repository's own written answer — "KROPLA's
/// bubbles are painted ambience" (`docs/engine-conventions.md`, and this journal's
/// 2026-12-12 entry: "the KROPLA bubbles were already inert"). The look is not what
/// moved: the same rows at the same 500 ms gait on the same plane pass; what moved
/// is that the family now **answers** him.
///
/// THE RECORDS, VERBATIM. `[A_IDLE]` is 26 rows × 500 ms with the swell frames
/// `0→10`, `=AC_TIME→ [A_GEN]` — one row of 100 ms the bake found NO ink in, its
/// `sample=` asking row 17 of the level's list, `plum.wav` — `=AC_BREAK_NEXT→
/// [A_IDLE]`. So: swell, release with its sound, start again; 13.1 s, the rows' own
/// milliseconds, and no synchronisation added between the seven points. Seven
/// `KROPLAS` sit at (0,0) with `attached_to: None` and no group: the record does
/// not place them, it hands them to the generators — and CITED as its own bug, the
/// plane pass drew all seven of them stacked at the world corner (0,0), frozen at
/// their one still frame, until this machine took the family over. Their state is
/// the falling drop: frame 5, `physics: F=0,0 T=0,20 G=0,100` — its OWN numbers,
/// cap and all, since this engine adds no motion of its own — and its own `A_DEAD`,
/// one blank row of 1000 ms that no record line leads to: the end condition is what
/// the records left for this engine to ask.
///
/// WHERE A DROP ENDS, MEASURED AT THE SHIPPED BUNDLE (2026-12-15, the geometry of
/// those seven columns): the level's `ground` is ONE polyline, y=560→570 across its
/// whole width — the sea floor stands more than 500 px below every release point;
/// the `walls` file is the sea's two barriers, x=0 and x=5170, not under any of
/// them; and the `skala`/`skala_a` pictures of that stretch measure faces at
/// x=1807…1945 spanning y=37…524 — vertical, and a vertical face is not a surface
/// (`terrain::Segment::y_at` refuses it, as it does for every walker). So a drop
/// falls to the level's own ground, at the column the plan stands it in when it
/// gets there: its x drifts with `plan1a`'s 130% (the anchors' standing law,
/// `plane_shift`), the sea floor does not, and `Terrain::surface_below` is the same
/// swept landing query the animals' bodies use. There is no water surface to stop
/// one: this level is wholly water. Reaching it takes its own ~26 s at its own cap,
/// longer than the 13.1 s the generator needs to swell again — so the release is
/// the record's, uninterrupted: a generator that releases does not wait, and the
/// drops in the air are the record's own overlap, answered like the flock's stream
/// (copies of the family's record, `level_build::flock_stream_copies` being the
/// same pattern of members the record hands to a machine).
///
/// WHAT THE DROP IS NOT: solid. Its states write no `SOLID` word, so it holds
/// nothing and faces nothing — on land by the standing word-law, and in the water
/// of the 2026-12-14 body law too: that law reaches the level's ANIMALS through
/// `world.creatures`, and this body never joins that list. It prices, and holds
/// nothing. And it is not alive to the level's other asks: no bolt and no blow ends
/// it — the records name no life in it, and no `damage=` on it either; what it costs
/// him is the level's own price for a hazard it left unpriced
/// (`creatures::UNPRICED_HAZARD_PRICE`, the same constant the `RBLOK` lanes and the
/// chain-hung anchors pay — not a new number), asked at the drop's picture at the
/// same row it is drawn at, one price per touch, re-armed when the touch ends.
#[derive(Clone)]
pub(crate) struct CeilingDrip {
    /// The generator placement, by index in `manifest.objects`.
    pub object: usize,
    /// The family member this generator's record was handed — it supplies the
    /// drop's art, box and physics. `None` only where the level wrote more
    /// generators than members; such a generator keeps its swell and asks.
    pub member: Option<usize>,
    /// Where the generator's own chain has reached — the only clock it has, and
    /// the draw and the release both read it (`combat::answer_the_dripping_ceiling`).
    pub state: usize,
    pub row: usize,
    pub clock: f32,
    /// The drops this generator has released and whose `A_DEAD` has not run out.
    /// Their `fallen` is measured from the generator's own point — the record
    /// posts the member at (0,0) precisely because the generator owns the place.
    pub released: Vec<ReleasedDrop>,
}

/// One released drop: how far its post has fallen, how fast, where its `A_DEAD`
/// row has reached if that end has been asked, and whether its box is on him
/// right now — the only re-arming this family has, and the same law as
/// `Creature::open_touch_window` and `Anchor::met`.
#[derive(Clone)]
pub(crate) struct ReleasedDrop {
    pub fallen: f32,
    pub speed: f32,
    /// Seconds of the record's blank `A_DEAD` row this drop has run. `Some` is
    /// the end: it draws nothing and meets nobody from here on, and when the
    /// row's own 1000 ms are spent this body is gone.
    pub ended: Option<f32>,
    pub met: bool,
}

/// The family words. Named by family, as every element here is: a swell strip
/// and a falling drop look like the level's other scenery.
pub(crate) fn is_a_ceiling_drip_generator(object: &PlacedObject) -> bool {
    object.kind.eq_ignore_ascii_case("KROPLA")
}

pub(crate) fn is_a_ceiling_drip(object: &PlacedObject) -> bool {
    object.kind.eq_ignore_ascii_case("KROPLAS")
}

/// The level's dripping ceilings, each paired with the family member its record
/// was handed — generators and members in manifest order, first to first. Measured
/// over every bundle this cook carries (2026-12-15): ENA.03's seven and seven, and
/// no other level writes either kind.
pub(crate) fn the_dripping_ceilings(manifest: &Manifest) -> Vec<CeilingDrip> {
    let members: Vec<usize> = manifest
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| is_a_ceiling_drip(object))
        .map(|(index, _)| index)
        .collect();
    manifest
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| is_a_ceiling_drip_generator(object))
        .enumerate()
        .map(|(at, (index, _))| CeilingDrip {
            object: index,
            member: members.get(at).copied(),
            state: 0,
            row: 0,
            clock: 0.0,
            released: Vec::new(),
        })
        .collect()
}

/// Which of a drop's states is its fall, and which its end. The end is named by
/// no line of the record — asking it is this engine's question, so asking it by
/// name is this engine's code.
pub(crate) fn the_drops_falling_state(member: &PlacedObject) -> Option<usize> {
    member.anims.iter().position(|anim| anim.state == "A_IDLE")
}

pub(crate) fn the_drops_end_state(member: &PlacedObject) -> Option<usize> {
    member.anims.iter().position(|anim| anim.state == "A_DEAD")
}

impl CeilingDrip {
    /// The generator's picture its chain has reached: `(state, frame, mirrored)`.
    /// A row of a frame the level drew with no ink in it is NO picture — the
    /// release row is exactly that, and at that moment the ceiling is empty
    /// because the drop is what its record says is out there (`draws_any_ink`,
    /// the lightning's same reading of a blank row).
    pub(crate) fn shown_picture(&self, object: &PlacedObject, manifest: &Manifest) -> Option<(usize, usize, bool)> {
        let anim = object.anims.get(self.state)?;
        let (frame, _, mirrored) = *anim.timeline.get(self.row).or_else(|| anim.timeline.first())?;
        draws_any_ink(manifest, &anim.sheet, frame).then_some((self.state, frame, mirrored))
    }

    /// The fall's numbers, verbatim from the member's `physics=`: the acceleration
    /// toward the level's ground and the cap the fall may not pass. This engine
    /// adds nothing to them.
    pub(crate) fn fall_numbers(member: &PlacedObject) -> (f32, f32) {
        member.physics.map_or((0.0, 0.0), |physics| (physics.gravity[1], physics.cap[1]))
    }

    /// The seconds of the record's `A_DEAD` row — the time the ended drop spends
    /// drawing nothing before it is gone, at the duration its own row names.
    pub(crate) fn the_end_rows_length(member: &PlacedObject) -> f32 {
        the_drops_end_state(member)
            .and_then(|end| member.anims.get(end))
            .and_then(|anim| anim.timeline.first())
            .map_or(0.0, |(_, ms, _)| *ms as f32 / 1_000.0)
    }

    /// The picture a released drop shows, if it shows one: its state, the frame
    /// its single row holds, and whether it mirrors. A drop whose `A_DEAD` has
    /// been asked draws nothing — the record left that row with no art in it.
    pub(crate) fn shown_drop_picture(
        &self,
        drop: &ReleasedDrop,
        member: &PlacedObject,
        manifest: &Manifest,
    ) -> Option<(usize, usize, bool)> {
        if drop.ended.is_some() {
            return None;
        }
        let state = the_drops_falling_state(member)?;
        let anim = member.anims.get(state)?;
        let (frame, _, mirrored) = *anim.timeline.first()?;
        draws_any_ink(manifest, &anim.sheet, frame).then_some((state, frame, mirrored))
    }

    /// The drop's box where it stands: `placed_picture_box` of the member's own
    /// state and frame — its authored post is (0,0), so shifted by the generator's
    /// standing and this drop's fall it is the picture and the ask at once. The
    /// box floors of `the_boxes_the_art_sizes` are asked of the member's art like
    /// every other placement's; that helper cites this family's 6×3 raindrop as
    /// one of the bodies the floors exist for, and nothing here "fixes" that.
    pub(crate) fn the_drops_box(
        &self,
        member: &PlacedObject,
        manifest: &Manifest,
        at: (f32, f32),
    ) -> Option<(f32, f32, f32, f32)> {
        let state = the_drops_falling_state(member)?;
        let frame = member.anims.get(state)?.timeline.first()?.0;
        let unplaced = crate::placed_picture_box(manifest, member, state, frame)?;
        Some((unplaced.0 + at.0, unplaced.1 + at.1, unplaced.2 + at.0, unplaced.3 + at.1))
    }
}

/// The walls this level's physics asks of every mover: the records of the
/// file its own `blokady=` entry names (`zar.blk` for ZARIA.01 — the
/// world's two faces, one wall inside the third waterfall's column from
/// y=341 to 459, and three at the cliff top behind the boulders). What
/// each covers is the record's own arithmetic: its face, its top line and
/// how far down it runs (the record's three columns are `x,y,len`; the
/// parsed record carries the words). The engine has no walls of its own; a level that
/// names no file has none.
pub(crate) fn level_walls(level: &LevelAssets) -> Vec<Wall> {
    level
        .manifest
        .walls
        .iter()
        .map(|blockade| {
            let (face, top, bottom) = ll_format::blk::face(&ll_format::blk::Blockade {
                face: blockade.left,
                top: blockade.top,
                length: blockade.length,
            });
            Wall { face: face as f32, top: top as f32, bottom: bottom as f32 }
        })
        .collect()
}

/// The authored crown lines of every PALMA placement. Split out so
/// the selection rule is testable without loaded assets.
pub(crate) fn palm_crowns(objects: &[PlacedObject]) -> Vec<Vec<ll_format::manifest::PointI32>> {
    objects
        .iter()
        .filter(|object| object.kind.eq_ignore_ascii_case("PALMA") && object.collision.len() >= 2)
        .map(|object| object.collision.clone())
        .collect()
}

/// Palms are platforms in the original — literally: each placement
/// carries an authored `1 x,y;x,y` collision line (the crown surface),
/// resolved to world coordinates by the cook. Every PALMA here has
/// one, so its crown is exactly what the lion stands on — plain
/// one-way surfaces, jumped onto like every other terrace here. The
/// authored crowns chain the pond (549 rock → 475 → 380 → 320):
/// all of them hold the lion; the jump is tuned to clear those
/// authored 95 px rises (see `lion` module docs).
pub(crate) fn palm_platforms(level: &LevelAssets) -> Vec<Vec<ll_format::manifest::PointI32>> {
    palm_crowns(&level.manifest.objects)
}

/// The ground line of every `BRANCH` placement — ZARIA.02's bare branch at
/// (1532,279), the one the parrots' hill ends on. The user asked for it to
/// be solid (2026-12-05: "near parrots is branch without leafs it should be
/// solid and after while of touching it should fall down with animation
/// branch_branch.png"), and its record is the level's own word for both
/// halves: `anipl2.des` writes the placement `BRANCH,dummy,branch.mov,
/// 1532,279` with the collision `1 0,-10;80,-10;`, which the cook resolves
/// to `(1532,269)-(1612,269)` — 80 px of branch continuing the hill line
/// `(1412,318)…(1538,268)` east. `PALMA` crowns are this engine's precedent
/// for a prop whose authored line is ground from the load; `gadgets::
/// tend_branch` takes that ground away while the branch is breaking and puts
/// it back when its own regrowth reaches its rest state.
///
/// The line, not a measured picture: measured off `branch_branch.png` the
/// settled `A_WAIT` frame draws its top edge at y≈265 along x 1531..1592 —
/// under 4 px from the record's 269, one picture and one record naming one
/// place. Where they disagree the picture rules (`crate::plant_art`).
pub(crate) fn branch_ground(level: &LevelAssets) -> Vec<Vec<ll_format::manifest::PointI32>> {
    branch_lines(&level.manifest.objects)
}

/// The selection rule, split out so it is testable without loaded assets —
/// the same shape as [`palm_crowns`].
pub(crate) fn branch_lines(objects: &[PlacedObject]) -> Vec<Vec<ll_format::manifest::PointI32>> {
    objects
        .iter()
        .filter(|object| gadgets::is_branch(&object.kind) && object.collision.len() >= 2)
        .map(|object| object.collision.clone())
        .collect()
}

/// The animator a placement draws itself with while nothing else owns it
/// — an animal, a machine or a piece of the level's machinery has its own
/// state machine (the `Owner` arms: `Actor`, `Machine`, `Lake`, `Boulder`).
/// Its first state is its rest state and its row list is its picture.
///
/// ONE EXCEPTION, and it is a shared clock. A question-mark box TURNS:
/// its `A_IDLE` is 31 rows of 200 at the row clock — row for row what
/// the level's crown writes for the turn it makes once the lion reaches
/// it (`A_TWIST`, `Crown`) — and a crown's turn is run at the state-feed
/// clock (`crown_twist_seconds`, `creatures::anim_seconds`) while a prop's
/// rest loop plays the milliseconds exactly as written. Read that way the
/// box turned four times slower than the crown whose picture it is (the
/// user, 2026-11-30: "increasing rotation of question mark suprise box,
/// to pace like activated checkpoint crown"). One turn clock for both: the
/// box cycles its own rows in exactly the seconds the crown's twist comes
/// to, and neither number is invented — both are sums of the rows the
/// level wrote.
pub(crate) fn object_animator(object: &PlacedObject, owner: Owner, fallback: f32) -> Option<Animator> {
    if !matches!(owner, Owner::Crown | Owner::Plain) {
        return None; // their own state machines drive them (`Owner`)
    }
    let anim = object.anims.first()?;
    if anim.timeline.is_empty() {
        return None;
    }
    let tl = StateTimeline {
        state: anim.state.clone(),
        sheet: anim.sheet.clone(),
        timeline: anim.timeline.iter().map(|(frame_number, duration, _)| (*frame_number, *duration)).collect(),
        art: Vec::new(),
        commands: Vec::new(),
        moves: Vec::new(),
        loops: Vec::new(),
        transitions: Vec::new(),
        atc: Vec::new(),
        sound: anim.sound.clone(),
        time: anim.time,
        physics: None,
        pull: Vec::new(),
    };
    let tempo =
        if is_surprise_box(object) { Tempo::Cycle(creatures::anim_seconds(anim, fallback)) } else { Tempo::LegacyLoop };
    let mut animator = Animator::new();
    animator.set_timeline(&tl, tempo);
    Some(animator)
}

/// The level's waterfalls, gathered the way the level placed them: every
/// `ZWODOSPD,…,wodospad.grp` header's members are one authored set — the
/// column, the flow over its head, the splash at its foot — and their
/// column is where that set's art is drawn, so the boulder that lies
/// across it is the one that closes it. `init` builds the level's falls
/// with this; the test asks the same question of the same manifest.
pub(crate) fn level_falls(manifest: &Manifest) -> Vec<Waterfall> {
    let placed = &manifest.objects;
    let heads: BTreeSet<(i32, i32)> = placed
        .iter()
        .filter(|object| Waterfall::is_member(object))
        .filter_map(|object| object.group.map(|group| (group.left, group.top)))
        .collect();
    heads
        .iter()
        .filter_map(|(head_left, head_top)| {
            let members: Vec<usize> = placed
                .iter()
                .enumerate()
                .filter(|(_, object)| {
                    object.group.is_some_and(|group| (group.left, group.top) == (*head_left, *head_top))
                })
                .map(|(object_index, _)| object_index)
                .collect();
            Waterfall::from_members(&members, placed, |object_index| {
                let object = placed.get(object_index)?;
                let anim = object.anims.first()?;
                let sheet = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet)?;
                // The same clamp `sheet_frame` applies: a frame index past
                // the end of the sheet draws its last frame.
                let frame = sheet.frames.get(anim.frame as usize).or_else(|| sheet.frames.last())?;
                Some((
                    object.pos.left as f32 - frame.source_anchor.left as f32,
                    object.pos.top as f32 - frame.source_anchor.top as f32,
                    frame.width as f32,
                    frame.height as f32,
                ))
            })
        })
        .collect()
}

pub(crate) fn level_water(anims: &[StateTimeline], regions: &[Region]) -> Option<Water> {
    let region = regions.iter().find(|candidate| candidate.kind == "DRECT")?;
    let dive = find_timeline(anims, "A_WPAD", "wet")?;
    let out = find_timeline(anims, "A_WYJSCIE", "dry")?;
    let ticks =
        |state: &StateTimeline| state.timeline.iter().map(|(_, duration)| row_tick(*duration, TIME_FEED_SCALE)).sum();
    let mut water = Water::from_rect(region.rect, ticks(dive), ticks(out));
    // The exit state's commands, read as written. `pos` is absolute — the
    // same world coordinates the placements and ground lines use — and
    // `ldir` is the way out's own turn: `A_WYJSCIE` always leaves him
    // facing left, while `A_WPAD`, which writes no direction, keeps the
    // direction of the fall.
    for cmd in &out.commands {
        if let Some(rest) = cmd.strip_prefix("pos ")
            && let Some((exit_across, exit_line)) = rest.split_once(',')
            && let (Ok(exit_across), Ok(exit_line)) =
                (exit_across.trim().parse::<f32>(), exit_line.trim().parse::<f32>())
        {
            water.exit_pos = Some((exit_across, exit_line));
        } else if cmd == "ldir" {
            water.exit_left = true;
        }
    }
    Some(water)
}

pub(crate) fn world_size(level: &LevelAssets) -> (f32, f32) {
    (level.manifest.level.world_size.width as f32, level.manifest.level.world_size.height as f32)
}

/// The line a body has to fall past to be out of this level. The level's
/// own number, cooked from its own descriptor: ZARIA.01's `main_back=2` is
/// `plan1.pcm` at 2 240×700, and the line is 500 px below that picture —
/// y = 1 200, the value the reference's per-level census prints for it.
/// The engine adds nothing of its own here and, unlike the picture's
/// bottom edge, does not answer a body that is merely out of sight.
pub(crate) fn death_line(level: &LevelAssets) -> f32 {
    level.manifest.level.death_line as f32
}

/// The length of the throw in physics ticks, and the tick its LAST row
/// begins at. The .MOV rows are milliseconds at four times the state's
/// own clock (the same reading every other state here uses), and the
/// window plays the row list evenly across the ticks the lion's state
/// lasts — so the release tick is asked of the very animator the draw
/// path uses, and the physics and the picture cannot drift apart: the
/// fruit is let go at the first tick that draws the last frame, and not
/// one tick before it.
pub(crate) fn throw_state_ticks(timeline: &StateTimeline) -> (i64, i64) {
    let feed_rows = |duration: u32| rows::row_tick(duration, rows::TIME_FEED_SCALE);
    let rows: i64 = timeline.timeline.iter().map(|(_, duration)| feed_rows(*duration)).sum();
    let last = match timeline.timeline.len() {
        0..=1 => return (rows, 0),
        row_count => row_count - 1,
    };
    if rows <= 0 {
        return (0, 0);
    }
    let mut animator = Animator::new();
    animator.set_timeline(timeline, Tempo::Cycle(rows as f32 * PHYS_DT));
    let release = (1..=rows).find(|_| animator.advance_entry(PHYS_DT) == last).unwrap_or(rows);
    (rows, release)
}

/// Splits things the level PLACED at a position into what stands and what
/// its own water hides while the supply runs. `Supply::lives_in_the_water`
/// is the one predicate for that — the level's region, or the column of
/// one of its falls — and it is the same question for a creature the level
/// set on a rock under a fall and for a balloon hanging in the middle of
/// its lake. The hidden placements go to `hidden`, which is how the object
/// pipeline stops drawing them; `src_index` says which placement each one
/// is.
pub(crate) fn split_in_the_water<T>(
    placed: Vec<T>,
    src_index: impl Fn(&T) -> usize,
    objects: &[PlacedObject],
    water: &Supply,
    falls: &[Waterfall],
    hidden: &mut Vec<usize>,
) -> (Vec<T>, Vec<T>) {
    let (mut dry, mut wet) = (Vec::new(), Vec::new());
    for item in placed {
        let placement_index = src_index(&item);
        let in_water = objects
            .get(placement_index)
            .is_some_and(|placed_object| water.lives_in_the_water(&placed_object.pos, falls));
        if in_water {
            hidden.push(placement_index);
            wet.push(item);
        } else {
            dry.push(item);
        }
    }
    (dry, wet)
}

#[cfg(test)]
mod tests;
