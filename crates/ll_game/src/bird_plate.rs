//! The plate the level's own bird waits on — one law, read whole.
//!
//! A bird-boss stage is not free ground: the level's records state the
//! plate its bird waits on, the faces that bound the walk on it, and
//! the crown line the fight stands at; the engine reads that plate
//! from the level's own arena rows and answers it — the plate as
//! ground for the stage, the ground the plate's own face refuses to a
//! set-down, and the one word a bird that has flown out says. Every
//! caller in this crate reaches it through `crate::` (the root
//! re-exports below); the law it implements is the one cited across
//! `lion/ride.rs`, `entities.rs` and `level_build.rs`. It left
//! `lib.rs` with the root's size payment (2026-12-16,
//! docs/JOURNAL.md).

use crate::creatures::Creature;
use crate::kind_of;
use crate::level_build;
use crate::terrain::Terrain;
use crate::tunables::Tunables;
use crate::{entities, lion};
use lion::Lion;
/// HIS LEAVING ENDS AT THE EDGE OF THE PICTURE. A bird whose own record
/// writes a stage of its own leads its flight states to leaving states —
/// RAN.01's vulture writes `[A_ODLOT_L]`/`[A_ODLOT_R]`, each one row,
/// each one a body moving off under its own `G` of (±60,-20) capped at
/// (30,10) — and leads those to `[A_DEAD]` with `AC_TIME`. The record
/// gives that word no clock of its own: the only `time=` on his leaf is
/// 150 ms, shorter than his own 400 ms rows, and his flight states carry
/// none (the gap is cited with `creatures::BOSS_FIGHT_SECONDS`). A
/// leaving state IS a body leaving, and the one end this level can point
/// at without inventing a number is the edge of what the player is shown,
/// so that is where his `AC_TIME → A_DEAD` is answered and the caller
/// takes him out — the user's "vulture fly out" (2026-12-08), read off
/// the records and said here so the log carries which record was overruled
/// and how.
use ll_format::manifest::PlacedObject;

pub(crate) fn say_a_bird_that_has_flown_out(objects: &[PlacedObject], creature: &mut Creature) {
    creature.mark_fight_gone();
    log::info!(
        "the {} has flown out of the picture at ({:.0},{:.0}): its own leaving states carried it there, and \
         its record's AC_TIME → A_DEAD is answered — its stage is over",
        kind_of(objects, creature.src_index),
        creature.centre,
        creature.foot_line,
    );
}

/// What the level's own ground answers about the arena a lion is at — the
/// READING half of the law above, told to no one yet: which animal's
/// plate it is, where that plate begins, and whether the lion stands on it
/// or his ride flies over it. `None` is ONE answer, not three: this lion
/// is at no arena this frame. `answer_the_ground_the_levels_bird_waits_on`
/// is the other half, the SAYING, and one question per function is what
/// keeps each of them a question a reader can hold at once (the size
/// ratchet's CCN of 17 is what this split keeps, and it is the only reason
/// for it — the two halves are the same law in the same order).
pub(crate) struct ThePlateTheLevelsBirdWaitsOn {
    /// The animal whose plate this is, by his placement record's index —
    /// the one the stage word is raised on and the one the logs name.
    src_index: usize,
    bird_centre: f32,
    bird_foot_line: f32,
    /// The plate's own two ends and its line: its name, as the level drew
    /// it, and never a piece of other ground at the same height.
    plate_west: f32,
    plate_east: f32,
    plate_line: f32,
    /// Where a body may be set down on it: past the level's own walls,
    /// never past the bird the arena belongs to.
    begin: f32,
    /// Whether a ride carried the lion here, and whether his stage still
    /// waits for a lion.
    carried: bool,
    stage_waits: bool,
    /// The two questions a plate answers: the ride's own reach for the
    /// ground over it, and his feet on it.
    stands_on_his_plate: bool,
    ride_over_his_plate: bool,
    /// The line the level moors its OWN balloon at, when it moors one
    /// over this plate — the `y` that placement states. RAN.01: the
    /// `BAL_RAN` at (14 520, 210), inside `ran.blk`'s plate at
    /// x=14 450…14 950. Said to the lion as part of his arena
    /// (`lion::Arena::moor_line`), where it becomes the line his ride is
    /// set down AT (the forty-first word, 2026-12-09: "baloon should
    /// stay in air and ladder should reach ground").
    moor_line: Option<f32>,
}

/// THE PLACE THE RIDE IS SET DOWN AT IS A PLACE THE LEVEL'S GROUND IS FREE
/// TO STAND A BODY ON. One rule, asked of any place the reading reaches for
/// — the beginning of a plate or a crown's own column: while one of the
/// level's own faces runs through the standing body (`lion::BODY_HALF` each
/// side of its anchor, `lion::BODY_TOP` tall), that face's own face with a
/// body's half added is the place, and the walk stops at the first place
/// that leaves nothing to stand in. It is asked never past the bird the
/// arena belongs to, so a level whose faces crowd its bird can never have
/// its lion set down beyond him.
///
/// WHY ASKED AT ALL: the forty-third word (2026-12-09, at RAN.01) named the
/// two columns its `ran.blk` writes as the lion's own ground path — "moving
/// area should be between vulcano on left and high rock on right, also lion
/// should be limited to that path on ground" — and those faces are that
/// arena's ends (`world::level_records::free_the_ground_of_his_arena`), so
/// they stand. RAN.01's crown sits at x=14 520, 20 px east of the volcano's
/// face at x=14 500: a lion set down at that exact column is set down INSIDE
/// the volcano, and measured walking west from there he walked out of the
/// arena through the very face the word names as its end, into the lava
/// channel at (14 459,281). CITED, NOT DROPPED: the twenty-ninth word's
/// "before boss fight lion should land exacly in place where is crown check
/// point" (2026-12-08) — the crown's own place, wherever the level's ground
/// is free to stand a body on it; where one of its faces runs through that
/// place, the first place that face leaves free is the same place, 12 px
/// along the same ground.
pub(crate) fn a_place_the_ground_is_free_to_stand_at(
    terrain: &Terrain,
    asked: f32,
    ground_line: f32,
    never_past: f32,
) -> f32 {
    let mut place = asked;
    loop {
        let Some(face) = terrain.first_wall_from(place - lion::BODY_HALF, ground_line - lion::BODY_TOP, ground_line)
        else {
            break place;
        };
        // Nothing of the body stands in that face, or moving clear of it
        // would pass the bird or stand us back where we were: asked and
        // answered.
        if face >= place + lion::BODY_HALF || face + lion::BODY_HALF >= never_past || face + lion::BODY_HALF <= place {
            break place;
        }
        place = face + lion::BODY_HALF;
    }
}

pub(crate) fn the_plate_the_levels_bird_waits_on(
    lion: &Lion,
    creatures: &[Creature],
    terrain: &Terrain,
    objects: &[PlacedObject],
    props: Tunables,
) -> Option<ThePlateTheLevelsBirdWaitsOn> {
    // Two ways a lion comes to his arena: carried, and on foot. Either one
    // is asked at the same place; only the carried one costs a flight its
    // landing, and only the lion standing on the ground raises the bird.
    // Carried means the RIDE is still carrying him, not the flight phase:
    // the descent (`A_START_LAD1`) and the set-down are inside the arena,
    // and the arena's claim on the balloon's x runs through them — see
    // `Lion::hold_his_ride_at_the_arena`.
    let carried = lion.riding();
    if !carried && !lion.grounded() {
        return None;
    }
    // How near is "at his arena": the carried balloon is asked while the
    // bird is ahead of it inside `BOSS_STOP_PX` (the line at which a ride
    // is over the ground that plate is — stated there); on foot the lion
    // is asked inside `BOSS_ARENA_PX`, the same line the level's crown is
    // staged by. Both are only the *question*: what is answered below is
    // asked of the plate itself.
    let near_px = if carried { props.boss_stop_px } else { props.boss_arena_px };
    let bird = creatures.iter().position(|creature| {
        // His arena is his while his stage has not ended: waiting for the
        // lion, or running. The one question that asks his WAITING state
        // is the start below (`start_his_fight` answers `false` once his
        // machine runs, so nothing else has to).
        (creature.fight_waits() || creature.fighting())
            && (!carried || creature.centre >= lion.centre)
            && (creature.centre - lion.centre).abs() <= near_px
    })?;
    // His plate: the level's own ground under HIS POST — the place its
    // records seated him at — asked at the SAME reach the load seated him
    // and named his stage ground at (`Creature::surface_search_reach`):
    // the two readers of his post find the same polyline, because this IS
    // that same ask, made at that same place. It is asked at the post and
    // not wherever he stands this tick, because his own machine raises him
    // out of reach of his own ground while his stage runs — and a stage
    // does not end because the bird left the ground it names (the user,
    // 2026-12-10, at the volcano stage: "jumping, and looking up still
    // works during boss fight"; measured that day, from the moment his
    // bird rose above that reach the whole arena went quiet mid-stage and
    // the lion standing on his own plate had his hop and his look back).
    // The post is the record's, and the record wins (`sit_his_stone`); a
    // level that lays no ground under his post answers none here either —
    // the same ask, the same nothing found.
    let stage_waits = creatures[bird].fight_waits();
    let (bird_centre, bird_foot_line, src_index) =
        (creatures[bird].centre, creatures[bird].foot_line, creatures[bird].src_index);
    let (post_centre, post_line) = creatures[bird].his_post();
    let (plate_west, plate_east, plate_line) =
        terrain.ground_extent_below(post_centre, post_line, post_line + creatures[bird].surface_search_reach())?;
    // The beginning of that plate — its own west end, with a standing body's
    // half so no body is set down hanging off the ground the level drew —
    // asked at the one rule above. The faces that stand STRICTLY INSIDE such
    // a plate are not built at all (`Terrain::take_walls_inside_arenas`);
    // the ones at its ends are its ENDS and stand
    // (`world::level_records::free_the_ground_of_his_arena`), so on RAN.01
    // this is the volcano's own face with a body's half added, x=14 532 —
    // the first place the level's ground is walkable, which is what the
    // thirteenth word asked for.
    let mut begin =
        a_place_the_ground_is_free_to_stand_at(terrain, plate_west + lion::BODY_HALF, plate_line, bird_centre);
    // …AND WHEN THE LEVEL STOOD A CROWN ON ITS OWN PLATE, THE PLACE THE
    // RIDE IS SET DOWN AT IS THAT CROWN'S OWN PLACE, EXACTLY (the user,
    // 2026-12-08, at RAN.01: "before boss fight lion should land exacly
    // in place where is crown check point"). The level's placement IS the
    // checkpoint, so the checkpoint's place is the set-down's place, and
    // the pairing and the guard are `entities::stage_crown_across` — a
    // crown in THIS bird's arena, never past the bird the arena belongs
    // to. CITED, NOT DROPPED: the thirteenth word's "should at begining
    // of platfrom" — the level's own crown stands 70 px inside that same
    // beginning, at the place that word was reaching for; its reading
    // stands, and the placement now names it.
    if let Some(at_crown) = entities::stage_crown_across(objects, src_index, plate_west, bird_centre, &props) {
        // …AND THAT PLACE IS ASKED AT THE SAME RULE, so a crown standing
        // where one of the level's own faces runs through a standing body is
        // met at the first place that face leaves free (the forty-third
        // word, 2026-12-09: "also lion should be limited to that path on
        // ground" — RAN.01's crown stands 20 px east of its volcano's face,
        // and a lion set down at that exact column was set down inside it).
        begin = a_place_the_ground_is_free_to_stand_at(terrain, at_crown, plate_line, bird_centre);
    }
    // THE TWO QUESTIONS THE ARENA ASKS, both answered off the same
    // polyline, because a level's plate is itself and not another piece of
    // ground at the same height: its two ends are its name.
    //
    //  * over his plate — the ground the ride flies over, asked with the
    //    ride's own reach (`RIDE_GROUND_REACH_PX`), the same question that
    //    ends a ride at level ground anywhere else in this game;
    //  * stands on his plate — the plate at HIS FEET, within a body's own
    //    settling band, and his feet are on the ground. This is the one
    //    the bird's stage waits for: the thirteenth word's "boss should
    //    fly into air after lion will be on platform". It is asked while a
    //    ride still holds him as well, because `[A_LADOW]`'s own chain
    //    runs 46 rows of 400 ms — 18 s of getting-off art — and the lion
    //    is on the level's platform from the moment the ground answers,
    //    not 18 s later.
    let stands_on_his_plate = lion.grounded()
        && terrain
            .ground_extent_below(lion.centre, lion.foot_line, lion.foot_line + 1.0)
            .is_some_and(|(west, east, _)| (west, east) == (plate_west, plate_east));
    let ride_over_his_plate = terrain
        .ground_extent_below(lion.centre, lion.foot_line, lion.foot_line + props.ride_ground_reach_px)
        .is_some_and(|(west, east, _)| (west, east) == (plate_west, plate_east));
    // …and the third thing this plate answers when the level moored its
    // own balloon over it: the LINE that balloon stands at. The level
    // places it, hides it while he rides (`answer_the_mounts_picture`)
    // and takes it back at the end of his chain, so that `y` is where
    // his own balloon belongs too — the set-down's ladder goes down from
    // there and the balloon never lands (the forty-first word). A level
    // that moors nothing over this plate — a bird on ground no balloon
    // was placed over — says nothing, and his set-down stays what it was.
    let moor_line = level_build::the_mooring_between(objects, plate_west, plate_east);
    Some(ThePlateTheLevelsBirdWaitsOn {
        src_index,
        bird_centre,
        bird_foot_line,
        plate_west,
        plate_east,
        plate_line,
        begin,
        carried,
        stage_waits,
        stands_on_his_plate,
        ride_over_his_plate,
        moor_line,
    })
}

/// THE ARENA IS ONE PLATE OF THE LEVEL'S OWN GROUND, NOT A DISTANCE THIS
/// ENGINE KEEPS. The level's own bird — the animal whose leaf writes a
/// fight of its own — was placed by its level ON a piece of ground the
/// level's own ground records lay. That polyline is his arena: where a
/// ride the level drove is brought to and set down, where the fight is
/// fought, the line no balloon crosses back over, and the ground his
/// stage is fought on foot. Read at the thirteenth word (the user,
/// 2026-12-08, on RAN.01): "since achive stage with volcanos throving
/// lava auto camera move should be stopped and camera should follow
/// controled baloon (with no possibility of go back)", "before boss fight
/// when lion go out from baloon it doing it in wrong place should at
/// begining of platfrom", "boss should fly into air after lion will be on
/// platform", "lion shouldnt jump on the ground". Every one of those is
/// answered off the same record — RAN.01's `ran.blk` puts the plate at
/// x=14 450…14 950 at y=339, 500 px wide, its own bird at its middle —
/// and none of them is a number this engine had to invent. The place he is
/// let out at is a place the level's ground is FREE to stand a body on —
/// moved clear of any of its own faces that would stand through that body,
/// flush at the face (`a_place_the_ground_is_free_to_stand_at`, the same
/// faces `step_move` stops a body at): a body is never set down behind a
/// wall it could not walk through, and a crown's own column is met at the
/// first place the faces leave free. The wall records the level wrote
/// STRICTLY INSIDE such a plate are not built at all — its two faces are its
/// ends, which is what the sixteenth word asked of the bushes in it and the
/// forty-third word made the lion's own ground path
/// (`Terrain::take_walls_inside_arenas`,
/// `world::level_records::free_the_ground_of_his_arena`,
/// docs/engine-conventions.md).
///
/// What happens at that place is two records' own words, and this engine
/// only asks them there: the flight's own landing word
/// (`Lion::ask_to_be_set_down`) and the bird's own rest state raising
/// `K_GEN1 → A_START_FLY` (`Creature::start_his_fight`). Asked of the
/// whole cast because only one animal in it can be the arena: the ones
/// whose leaf writes no such machine are never asked (the user,
/// 2026-12-07, at RAN.01: "The camera should also stop before the boss
/// fight; in the middle of the lava volcanoes, the character should get
/// out of the balloon").
pub(crate) fn answer_the_ground_the_levels_bird_waits_on(
    lion: &mut Lion,
    creatures: &mut [Creature],
    terrain: &Terrain,
    objects: &[PlacedObject],
    props: Tunables,
) {
    let Some(plate) = the_plate_the_levels_bird_waits_on(lion, creatures, terrain, objects, props) else {
        lion.tell_of_the_arena(None);
        return;
    };
    let ThePlateTheLevelsBirdWaitsOn {
        src_index,
        bird_centre,
        bird_foot_line,
        plate_west,
        plate_east,
        plate_line,
        begin,
        carried,
        stage_waits,
        stands_on_his_plate,
        ride_over_his_plate,
        moor_line,
    } = plate;
    lion.tell_of_the_arena((ride_over_his_plate || stands_on_his_plate).then_some(lion::Arena {
        begin,
        west: plate_west,
        east: plate_east,
        ground_line: plate_line,
        under_him: stands_on_his_plate,
        moor_line,
    }));
    // THE RIDE IS BROUGHT TO THE BEGINNING OF HIS PLATFORM — the line
    // above is where the flight holds him (`lion::hold_his_ride_at_the_arena`)
    // and where the picture stops running on its own pace and takes the
    // balloon instead (`lion::ride_drive`) — and the engine asks the
    // flight's OWN landing word there. CITED, NOT DROPPED: the same word
    // used to raise the bird in the same breath, the twelfth word's
    // reading of "the character should get out of the balloon"; the
    // thirteenth asks the bird to rise only once the lion stands on the
    // platform, so the reach is answered on the ground, below, and nothing
    // else.
    if carried && ride_over_his_plate && stage_waits && lion.ride_at_the_arena_beginning() && lion.ask_to_be_set_down()
    {
        log::info!(
            "the level's own ground begins at ({plate_west:.0},{plate_line:.0}) and its own {kind} waits on \
             that plate at ({bird_at:.0},{bird_feet:.0}): the ride is held at the beginning of that ground \
             ({begin:.0}) and its own word lands him there",
            kind = kind_of(objects, src_index),
            bird_at = bird_centre,
            bird_feet = bird_foot_line,
        );
    }
    // ON HIS PLATFORM: the bird's stage begins. Asked whether a ride still
    // carries the lion or not — the ground under his feet is the answer,
    // and no flight is asked here, only his rest state's word.
    if !stands_on_his_plate {
        return;
    }
    for creature in creatures.iter_mut() {
        if creature.src_index != src_index || !creature.start_his_fight() {
            continue;
        }
        log::info!(
            "the lion stands on the level's own platform at ({lion_centre:.0},{lion_feet:.0}) — the ground its own \
             {kind} waits on at ({bird_now:.0},{bird_line:.0}), from x={plate_west:.0} to x={plate_east:.0}: its \
             rest state's own K_GEN1 rises — his fight begins",
            lion_centre = lion.centre,
            lion_feet = lion.foot_line,
            kind = kind_of(objects, src_index),
            bird_now = creature.centre,
            bird_line = creature.foot_line,
        );
    }
}
