//! The arena the level's own bird writes holds while the lion is in
//! the air.

use super::*;

/// THE ARENA OF THE LEVEL'S OWN BIRD HOLDS WHILE HE IS IN THE AIR
/// (the user, 2026-12-10, at the volcano stage, a third word on its
/// keys: "jumping, and looking up still works during boss fight").
/// Measured that day at the shipped level: seconds into his 30 s stage
/// his own take-off rows carry him above the reach his ground is asked
/// at, and the whole arena went quiet — 1 902 of 3 000 steps of the
/// on-foot scenario at his own plate ran with no arena told at all,
/// and 580 of those frames showed the lion's hop or look on that
/// plate. The plate is the ground under HIS POST — the same ask this
/// function made while he sat there, made at that same place — and the
/// record's post is his stage (`sit_his_stone`); a stage does not end
/// because the bird left the ground it names.
#[test]
fn the_arena_of_the_levels_own_bird_holds_while_he_is_in_the_air() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let (world_width, world_height) = (manifest.level.world_size.width as f32, manifest.level.world_size.height as f32);
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let props = Tunables::default();

    // RAN.01's own bird, built as the level builds him, and told his
    // stage bounds as the load tells them: the two faces its records
    // stand on that ground (`world::level_records`, the forty-third
    // word's reading).
    let object = manifest.objects.iter().find(|object| object.kind == "SEP_RAN").expect("RAN.01 places its own bird");
    let index = manifest.objects.iter().position(|other| std::ptr::eq(other, object)).expect("the level placed it");
    let run_index = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run_index].sheet).expect("its art is baked");
    let rest = &sheet.frames[crate::creatures::rest_frame(object)];
    let air = crate::level_build::the_air_the_level_authors(&manifest);
    let mut bird = Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), props, air, None)
        .expect("the bird is an actor");
    bird.tell_of_his_stage_ground((14_500.0, 339.0, 14_742.0));
    assert!(bird.start_his_fight(), "the engine opens his stage the way the ride's landing word does");

    // The lion stands on the plate itself first, as the level's ride
    // sets him down there — he is the body the bird's machine answers.
    let mut lion = Lion::new(14_700.0, 339.0, props);
    for _ in 0..10 {
        lion.step(&StepInput::default(), &terrain, world_width);
    }

    // His own machine walks — the take-off, then the circle, one body
    // let go per state — for six seconds. Then ask the thing that used
    // to end the stage: is his ground still findable at him? It is not,
    // and that must not be the end of the arena.
    let lion_at = (14_700.0, 339.0);
    let steps = |seconds: f32| (f64::from(seconds) / f64::from(PHYS_DT)).round() as u64;
    let mut creatures = vec![bird];
    for tick in 0..steps(6.0) {
        if tick % steps(props.boss_bomb_seconds) == 0 {
            creatures[0].fight_signal("K_GEN2");
        }
        creatures[0].step(PHYS_DT, &terrain, lion_at, lion_stance(&lion), world_height);
    }
    assert!(creatures[0].fighting(), "his stage still runs");
    assert!(
        creatures[0].foot_line + creatures[0].surface_search_reach() < 339.0,
        "he stands past the reach the plate used to be found at: feet={:.0}, reach={:.0}",
        creatures[0].foot_line,
        creatures[0].surface_search_reach()
    );

    // He was on his plate the whole while, and still is.
    assert!(lion.grounded(), "he stands on his plate");

    // The arena is asked, and it answers: the stage still holds the
    // keys of the foot-fight — `stands_on_the_levels_arena` is the one
    // condition the hop and the look refuse on (`step_jump`, `step_
    // climb`). Before this reading, the same ask returned no plate at
    // all from the second his bird rose, and both refusals lapsed.
    answer_the_ground_the_levels_bird_waits_on(&mut lion, &mut creatures, &terrain, &manifest.objects, props);
    assert!(
        lion.stands_on_the_levels_arena(),
        "the bird's own machine has him in the air and the lion on the plate is no longer in his own arena: \
         bird feet={:.0}, lion=({:.0},{:.0})",
        creatures[0].foot_line,
        lion.centre,
        lion.foot_line
    );
}
