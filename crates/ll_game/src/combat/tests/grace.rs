//! The grace a lion keeps: a blow his grace takes is spent and does
//! not come back, and the bird the owner called permeable walks
//! through.

use super::*;

/// A blow his grace takes is spent on the grace. Asked on the
/// level's bird mid-strike, with his window armed by another blow:
/// the bite reaches a body that is not there to take it, takes
/// nothing, and the gesture is gone with it — the same attack has no
/// second bite when the window closes ("hitling lion during
/// blinking(iframe) still invoke animation of getting hit and lion
/// is pushable", the user, 2026-12-02).
#[test]
fn a_blow_his_grace_takes_is_spent_and_does_not_come_back() {
    let manifest = zaria();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (object_index, bird) =
        manifest.objects.iter().enumerate().find(|(_, object)| object.kind == "SEP").expect("ZARIA.01 places a bird");
    let run = bird.anims.iter().position(|anim| anim.state == "A_RUN").unwrap();
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == bird.anims[run].sheet).expect("its walk sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(bird)];
    let mut creature = Creature::from_placed(
        object_index,
        bird,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the bird is placed");
    let mut lion = Lion::new(creature.centre + 30.0, creature.foot_line, Tunables::default());
    for _ in 0..300 {
        creature.step(PHYS_DT, &terrain, (lion.centre, lion.foot_line), LionStance::Standing, world_height);
        if creature.striking() {
            break;
        }
    }
    assert!(creature.attacking && creature.striking(), "the bird is mid-strike, its blow out");
    assert!(!creature.lion_bitten(), "and its gesture has not been spent yet");

    // His window is running — another blow armed it, which is not
    // this loop's business.
    assert!(lion.hit_from(lion.centre - 40.0, 1.0, 40), "some other blow took its energy and armed the grace");
    let energy = lion.energy();
    assert!(lion.in_hit_window(), "and the grace is what the blink shows");
    assert!(!answer_blow(&mut creature, &mut lion, 10.0, 8), "the bite reaches a body that is not there to take it");
    assert_eq!(lion.energy(), energy, "and takes nothing");
    assert!(creature.striking(), "the bird's own strike window is still open");
    assert!(creature.lion_bitten(), "and the gesture is spent WITH the grace, not kept for later");

    // Out of the window the same attack still cannot reach him: what
    // keeps him clear is the spent gesture, which is exactly the
    // gate `step_fight` reads before it asks for the blow.
    let mut steps = 0;
    while lion.in_hit_window() {
        lion.step(&crate::lion::StepInput::default(), &terrain, 2240.0);
        steps += 1;
        assert!(steps < 200, "the grace ends");
    }
    assert!(creature.lion_bitten(), "and out of it, the attack he already answered is still answered");

    // A NEW attack is a new gesture, and it reaches him again.
    for _ in 0..600 {
        creature.step(PHYS_DT, &terrain, (lion.centre, lion.foot_line), LionStance::Standing, world_height);
        if !creature.lion_bitten() && creature.striking() {
            break;
        }
    }
    assert!(!creature.lion_bitten(), "its next attack asks again, as the window law has always meant");
    assert!(answer_blow(&mut creature, &mut lion, 10.0, 8), "and this one lands");
    assert_eq!(lion.energy(), energy - 10.0, "for the first time from this bird");
}
/// THE BIRD THE OWNER CALLED PERMEABLE IS PERMEABLE (**ENGINE LAW** of
/// 2026-12-13, which is his own word of 2026-12-02 read back to him:
/// "SEP and SEP2 models are permeable" — and, asked what his list of that
/// later day means for an animal's body, "hurts, doesn't hold"). ZARIA.01's
/// `SEP` writes no SOLID-family word in any state, so the meeting asks
/// nothing: its body moves him not one pixel and 120 steps of walking walk
/// THROUGH the bird. What the bird keeps is its blow, asked in the picture
/// it stands in (`every_blow_is_asked_in_the_picture_it_stands_in`) — this
/// test asks the holding half and nothing else. CITED, NOT DROPPED: the
/// reading this test carried until this law — the lion walks UP to the
/// bird, never through it — was 2026-12-02's default of a giving-way
/// body whatever its record wrote, so that a lion could not walk through a
/// bird that was pecking at him. That default is retired at
/// `combat::push_lion_off_bodies`; what it measured — the walk stopping at
/// the bird — is kept here as the thing taken back.
#[test]
fn a_lion_walks_through_the_bird_the_owner_called_permeable() {
    let manifest = zaria();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (object_index, bird) =
        manifest.objects.iter().enumerate().find(|(_, object)| object.kind == "SEP").expect("ZARIA.01 places a bird");
    let run = bird.anims.iter().position(|anim| anim.state == "A_RUN").expect("and it walks");
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == bird.anims[run].sheet).expect("its walk sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(bird)];
    let mut creature = Creature::from_placed(
        object_index,
        bird,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the bird is placed");
    for _ in 0..120 {
        creature.step(
            PHYS_DT,
            &terrain,
            (creature.centre + 30.0, creature.foot_line),
            LionStance::Standing,
            world_height,
        );
    }
    assert_eq!(creature.phase(), Phase::Alive, "it stands there, alive");
    // The record's own answer first, so what runs below is known to
    // be the engine's: no word, and `solid_word` has nothing to say.
    let authored = bird.anims.get(creature.active_anim()).and_then(|anim| solid_word(anim.solid.as_deref()));
    assert_eq!(authored, None, "the state it shows writes no SOLID-family word at all");

    // Stand him inside that body, exactly as the rhino case does.
    let body = creature.body_box();
    let edge = body.2;
    let (across, line) = (body.2 - 4.0, body.3);
    let his_box = |lion: &Lion| Some((lion.centre - 10.0, lion.foot_line - 30.0, lion.centre + 10.0, lion.foot_line));
    let mut lion = Lion::new(across, line, Tunables::default());
    push_lion_off_bodies(
        &mut lion,
        std::slice::from_mut(&mut creature),
        &manifest.objects,
        THE_WHOLE_PICTURE,
        &his_box,
    );
    let moved = lion.centre - across;
    assert_eq!(
        moved, 0.0,
        "the bird's body answers the meeting with nothing at all: {} is exactly where he was put \
         — its record writes no word, and no word is no body",
        lion.centre,
    );

    // And a walk into it is a walk THROUGH it: the same 120 steps that
    // stopped at the bird under the retired default now carry him clean
    // past it. Asked on a flat floor at the bird's foot line, because
    // what is under test is the meeting, not the level's terrace.
    let floor = creature.foot_line as i32;
    let flat = Terrain::from_polylines(
        &[vec![PointI32 { left: 0, top: floor }, PointI32 { left: 2240, top: floor }]],
        world_height,
    );
    let still = crate::lion::StepInput::default();
    let mut walking = Lion::new(edge + 8.0, floor as f32 - 2.0, Tunables::default());
    for _ in 0..8 {
        walking.step(&still, &flat, 2240.0);
    }
    assert!((walking.foot_line - floor as f32).abs() < 2.0, "he is standing on the floor at {floor}");
    let walking_left = crate::lion::StepInput { dir: -1, push: -1, ..Default::default() };
    for _ in 0..120 {
        walking.step(&walking_left, &flat, 2240.0);
        push_lion_off_bodies(
            &mut walking,
            std::slice::from_mut(&mut creature),
            &manifest.objects,
            THE_WHOLE_PICTURE,
            &his_box,
        );
    }
    assert!(
        walking.centre < body.0,
        "120 steps of walking at a bird walk through it and out past its far side: he came to \
         {}, west of the body's whole box at ({:.0}) — no face stands there, because no word does",
        walking.centre,
        body.0,
    );
}
