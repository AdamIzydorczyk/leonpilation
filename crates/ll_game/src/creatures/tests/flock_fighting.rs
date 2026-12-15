//! The flock in a fight: a beaten bird back through the stream and
//! ended by the next meet, the eagle back to its hunt, the call the
//! record carries asked at its own bite, each bird at its place in
//! one recording, and the air the ceilings cover.

use super::*;

/// THE ORZEL'S ANIMATION IS THE TWO PHASES ITS OWN SHEETS NAME: the
/// angled flight on the diagonal, the straight flight on the level
/// (the twenty-fifth word, 2026-12-08, pasting `gptak_ra_orzel2` and
/// `gptak_ra_orzel1`: "The animation should have two phases: first, a
/// flight at an angle, then a straight flight, eagle always starts
/// from the bottom of screen"). The cook bakes the orzel's `A_RUN`
/// onto `gptak_ra_orzel2` — the angled sheet — and its `A_RUN1` onto
/// `gptak_ra_orzel1` frames 0..3; the walk turns the bird from the
/// first to the second at the level-off, and no `A_ATAK` is asked
/// anywhere on a pass that starts at the picture's bottom. CITED, NOT
/// DROPPED: the twenty-first/twenty-third/twenty-fourth words'
/// `A_ATAK` dive cycle — its reading of `orzel1` cells 4…9 as the
/// orzel's ONLY tilted art was answered by the user's own sheets,
/// which show the angled flight is a sheet of its own, the record's
/// `A_RUN`.
#[test]
fn the_orzel_wears_its_angled_art_on_the_diagonal_and_its_straight_art_on_the_level() {
    let object = eagle_bird();
    let terrain = flat();
    let props = Tunables::default();
    let mut draw = creatures::FlockDraw::new(Some(11));
    let mut only = vec![Creature::from_placed(0, &object, FRAME, props, None, None).expect("…")];
    only[0].authored_bounds = None;
    // The pass is drawn THROUGH the flow — the wait parked out of the
    // picture, ended, then the flow asked once more: the entry.
    creatures::keep_the_flock_in_the_view(
        &mut only,
        (10_000.0, 11_700.0, 0.0, 960.0),
        28_880.0,
        PHYS_DT,
        &props,
        &mut draw,
    );
    assert!(only[0].centre > 11_700.0, "the drawn wait is parked out of the picture");
    only[0].flock_wait = 0.0001;
    creatures::keep_the_flock_in_the_view(
        &mut only,
        (10_000.0, 11_700.0, 0.0, 960.0),
        28_880.0,
        PHYS_DT,
        &props,
        &mut draw,
    );
    let mut bird = only.pop().expect("…");
    assert!(
        bird.eagle_swooping && !bird.attacking && !bird.eagle_levelled,
        "the entry arms the swoop and asks nothing else: levelled={} atk={}",
        bird.eagle_levelled,
        bird.attacking,
    );
    assert!(bird.foot_line == 920.0, "entered at the BOTTOM of the picture: {}", bird.foot_line);
    let balloon = (10_900.0, 500.0);
    let mut climbing = 0;
    for _ in 0..2_000 {
        let before = bird.foot_line;
        bird.step(PHYS_DT, &terrain, balloon, LionStance::Airborne, 1_000.0);
        if bird.eagle_swooping {
            climbing += 1;
            assert!(!bird.attacking, "the hunt asks no `A_ATAK` at all — its picture is its two locomotion states");
            assert_eq!(
                bird.active_anim(),
                bird.run_anim,
                "the diagonal wears `A_RUN`, the angled flight of `gptak_ra_orzel2` (its art is that sheet by the record's own baking)"
            );
            assert!(bird.foot_line < before, "up to the balloon's line — the hunt starts BELOW it, always");
        } else {
            assert_eq!(
                bird.active_anim(),
                bird.run1_anim.expect("the baked orzel writes `A_RUN1`"),
                "and the level wears `A_RUN1`, the straight flight of `gptak_ra_orzel1` — from the first levelled tick"
            );
        }
    }
    assert!(climbing as f32 * PHYS_DT > 2.0, "the climb is a leg of the pass, not a twitch: {climbing} ticks");
    assert!((bird.foot_line - balloon.1).abs() <= 12.0, "the climb reaches the balloon's line: {}", bird.foot_line);
    assert!(!bird.attacking, "and never once wore the beak-down rows");
    // The record's `attack_dist=150` must not open a gesture mid-pass:
    // walk the levelled bird at a lion right on it.
    for _ in 0..60 {
        bird.step(PHYS_DT, &terrain, (bird.centre + 20.0, bird.foot_line), LionStance::Airborne, 1_000.0);
        assert!(!bird.attacking, "a level-flying orzel does not pose in the air at a body it passes");
        assert_eq!(bird.active_anim(), bird.run1_anim.unwrap(), "and keeps drawing its straight flight");
    }
}
/// 2026-12-07: "after crown before stage with colorfoul lava birds
/// should stop appears"). The level had already written this and did not
/// need to say it twice: `PTAKI.DES` generates its two west birds under
/// a `GEN_RAN` block whose `x_start=0,x_end=12250` ends a little before
/// its first crown at 12 760, and its three east birds under blocks that
/// begin at 16 200, past the lava. The stream may re-time a flight
/// against the view; it may not carry a bird into a sky its record never
/// drew. The view still owns the west end — the bird leaves the picture
/// at the left edge — but the strip's east end is the furthest line it
/// comes back in behind, and where the two do not overlap the stream has
/// no bird to place at all.
#[test]
fn the_generators_bird_flys_the_view_inside_the_strip_its_record_authored() {
    let object = generator_bird(); // the record verbatim: bounds=(0,12250), push 20, stated cap 5
    assert_eq!(object.bounds, Some([0, 12_250]), "the strip the `GEN_RAN` block authored");
    let mut flock = (0..5)
        .map(|rank| {
            Creature::from_placed(rank, &object, FRAME, Tunables::default(), None, None)
                .expect("the generator bird is an actor")
        })
        .collect::<Vec<_>>();
    let terrain = flat();
    let mut draw = creatures::FlockDraw::new(Some(7));
    // The same view, and one long enough to drive clean past the line:
    // 1 000 → 23 500 at the level's own ride pace (0.75 px per tick).
    let mut view = (1_000.0f32, 2_700.0f32);
    let (mut furthest_east, mut in_the_view, mut past_the_line) = (0.0f32, 0, 0);
    let (mut off_own_line, mut re_entries) = (0.0f32, 0);
    let mut was = [flock[0].centre; 5];
    for _ in 0..30_000 {
        flow(&mut flock, view, &mut draw);
        for creature in &mut flock {
            creature.step(PHYS_DT, &terrain, (2_000.0, 200.0), LionStance::Standing, 700.0);
        }
        for (rank, bird) in flock.iter().enumerate() {
            furthest_east = furthest_east.max(bird.centre);
            if (bird.centre - was[rank]).abs() > 500.0 {
                // A placement into the stream is the big jump, and it
                // lands where the flow parks: normally behind the view's
                // right edge — its own body clear, capped by the strip's
                // east end, whichever of the two is WEST. But when the
                // strip's east end lies INSIDE this view there is no
                // invisible east edge here, and the flow parks its birds
                // off the left edge instead — never a bird standing
                // visibly at the end of its strip.
                re_entries += 1;
                let body = 2.0 * bird.half_width + 8.0;
                let east_line = (view.1 + body).min(12_250.0);
                let own_line = if east_line - bird.half_width >= view.1 { east_line } else { view.0 - body };
                off_own_line = off_own_line.max((bird.centre - own_line).abs());
            }
            was[rank] = bird.centre;
        }
        if view.0 > 13_000.0 {
            past_the_line += flock.iter().filter(|bird| bird.centre > view.0 && bird.centre < view.1).count();
        } else if view.0 > 2_000.0 {
            in_the_view += flock.iter().any(|bird| bird.centre > view.0 && bird.centre < view.1) as i32;
        }
        view = (view.0 + 0.75, view.1 + 0.75);
    }
    assert!(
        in_the_view > 5_000,
        "the flock streams the view while its strip is in it: {in_the_view} ticks with a bird on screen"
    );
    assert!(re_entries >= 3, "again and again, not one pass: {re_entries} placements into the stream");
    // The line is the park itself; the measurement is taken a physics
    // step later, at most one flight step west of it.
    let allowance = Tunables::default().flock_bird_speed * PHYS_DT + 0.1;
    assert!(
        off_own_line < allowance,
        "every one parks off an edge of the picture — the view's right edge or, where the strip ends inside the view, its left one: {off_own_line}"
    );
    assert!(
        furthest_east <= 12_250.0 + allowance,
        "no bird of that flock is ever east of the line its record drew its sky to: {furthest_east}"
    );
    assert_eq!(
        past_the_line, 0,
        "and east of it — the crown at 12 760 and the ground before the lava — this flock's sky is empty"
    );
}

/// The other half of the stream: the bird the balloon ended comes back
/// through it. The meet is answered by the bird's own record (`AC_ENEMY →
/// A_DEAD`, `combat::answer_the_balloon_meet`), its death rows play out,
/// and the generator sends it in again — alive, at the life its record
/// wrote (no `energy=`, so the class's 20), at the line the stream
/// enters behind, on a freshly drawn pass — its own wait and its own
/// flight line, like any other pass — so a beaten bird is not instantly
/// replaced in front of the balloon, at the height it died at. The word
/// `GEN_RAN` is a generator's word: five individuals spent in one pass
/// is what a placement list would read as, not that (the user, 2026-12-07).
#[test]
fn a_beaten_sky_bird_comes_back_through_the_stream() {
    let object = generator_bird();
    let bird = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None)
        .expect("the generator bird is an actor");
    let mut flock = vec![bird];
    let terrain = flat();
    let view = (10_000.0f32, 11_700.0f32);
    let props = Tunables::default();
    let mut draw = creatures::FlockDraw::new(Some(3));
    let energy = flock[0].hp();
    assert!(flock[0].hit_by_lion(7, energy, LionBlow::Blade), "the meet spends its life");
    let died_at = flock[0].centre;
    let (mut back_at, mut back_tick) = (0.0f32, 0usize);
    for tick in 0..8_000 {
        flow(&mut flock, view, &mut draw);
        for creature in &mut flock {
            creature.step(PHYS_DT, &terrain, (10_500.0, 200.0), LionStance::Standing, 700.0);
        }
        if back_tick == 0 && flock[0].phase() == Phase::Alive {
            back_at = flock[0].centre;
            back_tick = tick;
        }
        if back_tick > 0 && flock[0].centre < view.1 {
            let waited = (tick - back_tick) as f32 * PHYS_DT;
            assert!(
                waited >= props.flock_return_seconds - 0.2
                    && waited <= props.flock_return_seconds + props.flock_return_rand_seconds + 0.2,
                "the beaten bird waited {waited} s behind the right edge before the next pass"
            );
            break;
        }
    }
    let back = &flock[0];
    assert!(back_tick > 0, "its death rows ran and the stream sent it in again");
    assert_eq!(back.hp(), energy, "with the life its record wrote, not the one it died on");
    assert!(back_at > view.1, "and it sat out of sight behind the view's right edge: {back_at}");
    // Its next pass is drawn like any other: NOT the height it died at,
    // and not necessarily the height it was placed at — a line drawn in
    // the air above that height, the ninth word's larger area as the
    // word of 2026-12-10 capped it at the record's own line.
    assert!(
        back.foot_line <= back.spawn.1 + 0.01 && back.foot_line >= back.spawn.1 - props.flock_line_spread - 0.01,
        "returned at a line drawn in the air above its authored height: {} vs {}",
        back.foot_line,
        back.spawn.1
    );
    assert!(back.centre > died_at, "east of where it was beaten, ready for the next pass");
}

/// THE BIRD THE STREAM SENDS IN AGAIN CAN BE ENDED AGAIN — AND PLAYS ITS
/// OWN DEATH AS IT WAS DRAWN (the user, 2026-12-08: "birds not die with
/// animation after hit", with `gptak_ra_uj03`, `gptak_ra_uj014` and
/// `gptak_ra_drugi04` attached — the sheets that answer it, which this
/// level does cook and this engine had stopped playing). What was wrong:
/// `combat::BALLOON_MEET` is ONE id for every meeting with the whole
/// balloon, and a struck creature remembers the id that last reached it.
/// A bird ended once therefore remembered it for the rest of the level:
/// the next meet paid its authored `damage=20` and the body flew straight
/// through the balloon, never asked its `AC_ENEMY → A_DEAD` again. On
/// `ran-01-sky` that read as ten birds ended in the first 1 200 px and 67
/// meets that ended nothing. The fix is the other half of a reset this
/// function already performs: `Creature::come_back_into_the_flock` gives
/// back the life the record wrote, its phase, its window — the memory of
/// a spent blow belongs to the life that was spent, so it goes with it.
#[test]
fn a_bird_that_comes_back_is_ended_by_the_next_meet_and_plays_its_death_again() {
    let object = generator_bird();
    let bird = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None)
        .expect("the generator bird is an actor");
    let mut flock = vec![bird];
    let terrain = flat();
    let view = (10_000.0f32, 11_700.0f32);
    let mut draw = creatures::FlockDraw::new(Some(3));
    let life = flock[0].hp();
    for round in 0..2 {
        assert!(
            flock[0].hit_by_lion(crate::combat::BALLOON_MEET, life, LionBlow::Blade),
            "round {round}: the meet the whole balloon makes ends this bird — its own record answers being met with its death"
        );
        assert_eq!(flock[0].phase(), Phase::Dying, "round {round}: what plays is its death");
        let playing = &object.anims[flock[0].active_anim()];
        assert_eq!(playing.state, "A_DEAD", "round {round}: the state its picture is drawn from");
        assert!(!flock[0].dying_finished(), "…and its rows run whole before anything else is asked of it");
        let mut back = false;
        for _ in 0..8_000 {
            flow(&mut flock, view, &mut draw);
            for creature in &mut flock {
                creature.step(PHYS_DT, &terrain, (10_500.0, 200.0), LionStance::Standing, 700.0);
            }
            if flock[0].phase() == Phase::Alive {
                back = true;
                break;
            }
        }
        assert!(back, "round {round}: its death rows ran and the stream sent it in again");
    }
}

/// A BEATEN EAGLE COMES BACK TO ITS HUNT (the twenty-second word,
/// 2026-12-08 — the user watched a re-armed orzel crossing LEVEL at the
/// balloon's height, “animation is not synced with direction of moving”:
/// the stream's re-arm drew it an ordinary flock line, no corner and no
/// swoop, while a fresh pass drew the hunt). Same death, same stream —
/// what it draws next is a corner, and the entry arms the swoop on it.
#[test]
fn a_beaten_eagle_comes_back_to_its_hunt() {
    let object = eagle_bird();
    let mut flock =
        vec![Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the eagle is an actor")];
    let terrain = flat();
    let mut draw = creatures::FlockDraw::new(Some(5));
    let life = flock[0].hp();
    assert!(
        flock[0].hit_by_lion(crate::combat::BALLOON_MEET, life, LionBlow::Blade),
        "the meet ends the eagle like any bird of this sky"
    );
    let mut entered = false;
    for _ in 0..8_000 {
        creatures::keep_the_flock_in_the_view(
            &mut flock,
            (10_000.0, 11_700.0, 0.0, 960.0),
            28_880.0,
            PHYS_DT,
            &Tunables::default(),
            &mut draw,
        );
        if flock[0].phase() == Phase::Alive && flock[0].flock_wait <= 0.0 {
            entered = true;
            break;
        }
        for creature in &mut flock {
            creature.step(PHYS_DT, &terrain, (10_500.0, 200.0), LionStance::Standing, 700.0);
        }
    }
    assert!(entered, "the stream wound it back in and its wait ran out");
    let bird = &flock[0];
    assert!(
        bird.eagle_swooping && !bird.attacking,
        "what the stream re-arms it to is its hunt, armed at the corner — not a level pass"
    );
    assert!(bird.foot_line == 920.0, "at the picture's bottom corner, always: {}", bird.foot_line);
}

/// A bird the player can see never stands still inside the picture — the
/// second half of the user's word of 2026-12-10 ("sometimes
/// that bird is stucked on plane 1 texture"). The numbers are the shipped
/// level's own: the band's eastern sky `(16 200, 28 600)` and its final
/// stretch of camera, whose view `(27 960, 28 880)` holds that strip's
/// east end INSIDE the picture. Measured before the fix, the wait parked
/// the orzel at the right edge and the walk's clamp dragged it back to
/// the strip's east end and held it there — 186 frames running at x≈28
/// 595, foot-line frozen, wings cycling in place. The word's first half
/// is the same picture at the strip's other end: measured at the band's
/// held view `(15 472, 16 112)`, a view standing WEST of that sky was
/// streaming it anyway — a hunt placed at the corner and walked west
/// against the sky's own west end, 238 px of it, over the stage before
/// the sky begins. Both are the stream and the walk disagreeing about
/// where the invisible side is; this pins the two halves of the answer:
/// a view outside a sky streams nothing of it, and a wait is always sat
/// out on the invisible side of the view.
#[test]
fn a_bird_of_the_flock_never_stands_still_inside_the_picture() {
    let mut object = eagle_bird(); // the orzel's art: its sheets are what make this a hunt
    object.pos = PointI32 { left: 200, top: 200 }; // the authored post, the level verbatim
    object.bounds = Some([16_200, 28_600]); // the band's eastern sky, verbatim
    let terrain = flat();
    let mut draw = creatures::FlockDraw::new(Some(7));

    // The held view before the sky: the walk may hold the bird at the
    // sky's west end — it is off that picture — but the stream may not
    // know it there: no wait drawn, no hunt armed, not one frame of it
    // inside the view.
    let mut bird =
        Creature::from_placed(392, &object, FRAME, Tunables::default(), None, None).expect("the orzel is an actor");
    assert!(bird.eagle_hunt, "the orzel's sheets make this a hunt");
    for _ in 0..120 {
        flow(std::slice::from_mut(&mut bird), (15_472.0, 16_112.0), &mut draw);
        bird.step(PHYS_DT, &terrain, (15_800.0, 200.0), LionStance::Standing, 700.0);
        assert!(
            bird.flock_wait <= 0.0 && !bird.eagle_swooping && bird.unstreamed,
            "this view stands west of that sky: the stream has drawn nothing of this bird"
        );
        assert!(
            bird.centre < 15_472.0 || bird.centre > 16_112.0,
            "and nothing of it stands inside that picture: x={}",
            bird.centre
        );
    }

    // The level's final stretch, sliding east at the ride's own pace
    // (0.75 px per tick) to the world's edge: the strip ends inside
    // these views. Count every frame that shows a bird NOT moving —
    // the frozen, flapping statue of the word. Before the fix this
    // segment measured 186 of them; no passage of the flock, armed or
    // waiting, may add one.
    let mut view = (27_960.0f32, 28_880.0f32);
    let mut stood_still = 0;
    let mut was = bird.centre;
    for _ in 0..1_300 {
        flow(std::slice::from_mut(&mut bird), view, &mut draw);
        bird.step(PHYS_DT, &terrain, (28_400.0, 200.0), LionStance::Standing, 700.0);
        if (bird.centre - was).abs() < 0.5 && bird.centre > view.0 && bird.centre < view.1 {
            stood_still += 1;
        }
        was = bird.centre;
        view = (view.0 + 0.75, 28_880.0);
    }
    assert_eq!(stood_still, 0, "no frame holds a bird inside the picture and still");
}

/// The birds of the LAST STAGE, printed, not asserted — the measure for
/// the user's word of 2026-12-10 ("birds still can stuck, especialy in
/// last stage"). The eastern sky is wound as the load seats it — two of
/// `nowy01`, two of `drugi02`, one orzel, five birds over the record's
/// three eastern members — and a 640 px picture slides east across the
/// level's last stretch at the ride's own 90 px/s, the lion riding in
/// its middle as he does in play. Every span of 30+ frames in which a
/// bird stands inside that picture and does not move is printed, with
/// what the bird was doing at the time (a wait, a hunt, a struck body);
/// the run's per-bird activity over the last 30 seconds of the strip is
/// printed too. A probe answers — the pin beside it, `a_bird_of_the_-
/// flock_never_stands_still_inside_the_picture`, is what refuses.
///
/// ```text
/// cargo test -q -p ll_game --lib creatures::tests::the_last_stage_flock_prints -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn the_last_stage_flock_prints_every_frame_it_stands_in_the_picture() {
    let props = Tunables::default();
    let east = [16_200, 28_600];
    let nowa = {
        let mut o = generator_bird();
        o.bounds = Some(east);
        o
    };
    let drugi = {
        let mut o = generator_bird();
        o.bounds = Some(east);
        o
    };
    let orzel = {
        let mut o = eagle_bird();
        o.bounds = Some(east);
        o
    };
    let art = [&nowa, &nowa, &drugi, &drugi, &orzel];
    let mut flock = art
        .iter()
        .enumerate()
        .map(|(rank, object)| Creature::from_placed(rank, object, FRAME, props, None, None).expect("an eastern bird"))
        .collect::<Vec<_>>();
    let terrain = flat();
    let mut draw = creatures::FlockDraw::new(Some(7));
    let mut view = (16_000.0f32, 16_640.0);
    let mut was: Vec<f32> = flock.iter().map(|bird| bird.centre).collect();
    let mut run: Vec<Option<(usize, u32, f32)>> = vec![None; flock.len()];
    let say = |bird: &Creature| match (bird.flock_wait > 0.0, bird.eagle_swooping, bird.eagle_levelled) {
        (true, _, _) => "waiting",
        (false, true, _) => "swooping",
        (false, false, true) => "hunting level",
        _ => "walking",
    };
    let mut tick = 0u64;
    while view.1 < 28_880.0 && tick < 20_000 {
        view = (view.0 + 90.0 * PHYS_DT, view.1 + 90.0 * PHYS_DT);
        flow(&mut flock, view, &mut draw);
        for bird in &mut flock {
            // The lion rides the middle of the picture, at the balloon's
            // line — the player the word was speaking about.
            bird.step(PHYS_DT, &terrain, (view.0 + 320.0, 96.0), LionStance::Standing, 700.0);
        }
        tick += 1;
        for (me, bird) in flock.iter().enumerate() {
            let still = (bird.centre - was[me]).abs() < 0.5 && bird.centre > view.0 && bird.centre < view.1;
            if still {
                let entry = run[me].get_or_insert((me, 0, bird.centre));
                entry.1 += 1;
            } else if let Some((_, frames, at)) = run[me].take()
                && frames >= 30
            {
                let doing = say(bird);
                println!(
                    "STILL bird {me} at x≈{at:.0} for {frames} frames ({:.2} s), {doing}, \
                     view now ({:.0},{:.0})",
                    frames as f32 * PHYS_DT,
                    view.0,
                    view.1,
                );
            }
            was[me] = bird.centre;
        }
    }
    for (me, bird) in flock.iter().enumerate() {
        if let Some((_, frames, at)) = run[me] {
            println!("STILL-END bird {me} at x≈{at:.0} for {frames} frames, {}", say(bird));
        }
        println!(
            "bird {me} ends at x={:.0} state={} wait={:.2} swoop={} levelled={}",
            bird.centre,
            say(bird),
            bird.flock_wait,
            bird.eagle_swooping,
            bird.eagle_levelled,
        );
    }
    println!("run done t={:.0}s view=({:.0},{:.0})", tick as f32 * PHYS_DT, view.0, view.1);
}

/// The air is the level's record, once: the span its ceilings cover.
/// A level that wrote no ceiling wrote no sky-line, and the engine
/// says so by giving none (`the_air_the_level_authors`).
#[test]
fn the_air_is_the_span_the_levels_ceilings_cover() {
    let air = level_build::the_air_the_level_authors(&manifest_with_ceilings(&[[20, 100, 28800]]));
    assert_eq!(air, Some([20, 28820]), "one span: left edge to left edge plus width");
    let two = level_build::the_air_the_level_authors(&manifest_with_ceilings(&[[10, 0, 100], [400, 300, 50]]));
    assert_eq!(two, Some([10, 450]), "the whole sky the records cover, edge to edge");
    assert_eq!(level_build::the_air_the_level_authors(&manifest_with_ceilings(&[])), None, "no ceiling, no air");
}

/// A manifest carrying exactly these `sufity=` records (`x, y, width`).
fn manifest_with_ceilings(spans: &[[i32; 3]]) -> Manifest {
    let mut manifest = Manifest::new("TEST");
    manifest.ceilings =
        spans.iter().map(|[left, top, width]| Ceiling { left: *left, top: *top, width: *width }).collect();
    manifest
}

/// THE FLOCK'S CALL IS READ FROM ITS OWN RECORD AND ASKED AT ITS OWN ATTACK, FOR
/// AS LONG AS THAT ATTACK AND THE RE-ARM AFTER IT (the user, 2026-12-10: "mayby
/// better sync sounds with animation of attack"; "currently sounds like long loop
/// after first attack and long silence event when apperas new attacks"; "seems
/// that only it works on hit not on attack animation"; and "bird sound starts at
/// attack and is continued bit longer after that").
/// RAN.01's `GPTAK_RA` is the class: `[A_RUN]` row 1 asks row 1 of the level's
/// list (`ptactwo.wav`) on a cycle of pure flight, and `[A_ATAK]` — 14 rows,
/// its blow armed at `ATC_ON`, its `contact` set — writes no word at all. So
/// the WORD stays the record's and the MOMENT and the LENGTH move to the animal's
/// own attack state: its FIRST row, and its rows plus the `attack_cooldown` its
/// own body waits on before it may strike again — measured on this record's four
/// variants, the `ATC_ON…ATC_OFF` window is 1.14 s of a 1.23 s attack in one and
/// 0.19 s of a 0.50 s one in another, which is why the window is not the
/// animation the player sees. Asking at the state's first row names the override
/// of the ear's 2026-11-30 desync ruling, and that ruling still stands for every
/// attack word a record writes itself. Each animal sits at its own place in the
/// row, drawn once from the run's stream, so a flock is not one bird four times.
/// What the record gives no attack to ride keeps asking at the row it wrote — the
/// same fallback that law states. And an animal whose record DOES say what its
/// bite sounds like — ZARIA.02's crocodile, `[A_ATAK]` row 30, one of only two
/// in the shipped data — gets no call on top: one blow, one sound. The law and
/// its measurement: `docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS
/// OWN VOICE.
#[test]
// One census probe of one shipped record — the record read, the call
// asked at its bite, the tail measured. Splitting it would move the
// ask away from the record it cites.
#[allow(clippy::too_many_lines)]
fn the_flocks_call_is_read_from_its_record_and_asked_at_its_own_bite() {
    let manifest = ran();
    let object = manifest.objects.iter().find(|object| object.kind == "GPTAK_RA").expect("RAN.01 generates birds");
    let index = manifest.objects.iter().position(|other| std::ptr::eq(other, object)).expect("the level placed it");
    let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("they fly");
    let atk = object.anims.iter().position(|anim| anim.state == "A_ATAK").expect("they bite");
    assert_eq!(
        object.anims[run].sound.as_ref().map(|(sample, rows)| (*sample, rows.clone())),
        Some((1, vec![1])),
        "the call is the record's: row 1 of `[A_RUN]` names row 1 of the level's list"
    );
    assert_eq!(object.anims[atk].sound, None, "and its own attack names nothing");
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
    let rest = &sheet.frames[rest_frame(object)];
    let air = object.bounds;
    let body = (rest.width as i32, rest.height as i32);
    let mut bird = Creature::from_placed(index, object, body, Tunables::default(), air, None)
        .expect("the generator's bird is an actor");

    // WHAT THE READ CARRIES: the WORD is the record's, and the MOMENT AND THE
    // LENGTH are the animal's own attack, first row to last — the animation the
    // player sees, not the window the record arms its blow on. That is the user's
    // word of 2026-12-10 ("seems that only it works on hit not on attack
    // animation", and at the options the whole attack animation), and the
    // measurement behind it, read off this one record's four variants the same
    // day: `ATC_ON…ATC_OFF` is 1.14 s of a 1.23 s attack in one variant and
    // 0.19 s of a 0.50 s one in another, so the armed window is not the
    // animation, and the short birds' calls read as a chirp at the hit. Asking at
    // the state's FIRST row is a named override of the ear's ruling of 2026-11-30
    // that a sound leading an animation reads as a desync — cited at
    // `the_call_it_carries`, and that ruling stands for every attack word a record
    // writes itself, which is the crocodile at the end of this test.
    assert_eq!(bird.call_word, Some(1), "the animal carries the word its record gives its flight state");
    let at = bird.call_at.expect("its record arms an attack, so there is an attack to ride");
    let the_blow = anim_seconds(&object.anims[atk], 0.0);
    let (opens, closes) = strike_rows(&object.anims[atk]).expect("…and this record does arm a blow");
    assert_eq!(at, 0.0, "the call is asked at the row its own `[A_ATAK]` opens on");
    assert!(
        the_blow > 0.4,
        "…a real animation, not a moment: {the_blow} s of rows, this variant arming its blow at {opens}…{closes} s. Measured on the shipped records the same day, this one record's four attack variants arm their blows 0.09, 0.06, 0.44 and 0.31 s into 1.23, 0.88, 0.70 and 0.50 s of animation — one rule, the animation, is what makes four birds of one flock behave alike"
    );
    let span = bird.call_span.expect("the same read that gives the moment gives the length");
    assert_eq!(span, the_blow, "and the call is the length of that attack — first row to last, not the armed rows");

    // THE WINDOW THE MIXER IS ASKED FOR is that animation PLUS the animal's own
    // re-arm interval — the sound starts with the animation and goes on past it
    // for exactly as long as this bird could strike again (the user, 2026-12-10:
    // "bird sound starts at attack and is continued bit longer after that"). No
    // invented number: `attack_cooldown` is the shipped clock the animal's own
    // body waits on (`run_attack_gesture`), and the row of the level's list is
    // what it is read from — measured on the shipped bundle, `ptactwo.wav` is
    // 10.75 s of continuous chorus with no silence inside it while the level's
    // whole flock encounter runs 13.0 s, so the window is what keeps that row a
    // call rather than a bed.
    let row_seconds = 10.75_f32;
    let mut draw = CallDraw::new(Some(0));
    let (from, until) =
        bird.call_window(row_seconds, &mut draw).expect("this record arms an attack, so its call has a window");
    let the_tail = Tunables::default().attack_cooldown;
    assert!(
        (until - from - (span + the_tail)).abs() < 1e-4,
        "the call is the attack and its re-arm, and no more: {from}..{until}"
    );
    assert!(until <= row_seconds, "…and never past the row it is read from");
    assert!(
        span * 8.0 < row_seconds,
        "…which is a moment of the row this engine was handed, not the row: {} s of {} s",
        until - from,
        row_seconds
    );

    // THE SEQUENCE, on the clock its own attack runs: the ask belongs to the
    // ANIMATION and it is asked once for it.
    let len = bird.attack_len;
    bird.attacking = true;
    bird.attack_timer = len;
    assert_eq!(
        bird.call_to_ask(),
        Some(1),
        "the attack's first row asks the bird's own call — the sound and the animation open together"
    );
    assert_eq!(bird.call_to_ask(), None, "asked once for that blow, never once a tick");
    bird.attack_timer = len * 0.5;
    assert_eq!(bird.call_to_ask(), None, "and nothing for the rest of it, however long its rows run");
    // A NEW BLOW, opened the way an animal opens one — through its own step at
    // a body it can reach — asks again: the once-per-blow latch is cleared when
    // the attack OPENS, not when the last one's clock runs out.
    bird.attacking = false;
    let height = manifest.level.world_size.height as f32;
    let ground = Terrain::from_polylines(&manifest.ground.polylines, height);
    for _ in 0..(6.0 / f64::from(PHYS_DT)).round() as u32 {
        bird.step(PHYS_DT, &ground, (bird.centre + 40.0, bird.foot_line), LionStance::Standing, height);
        if bird.attacking {
            break;
        }
    }
    assert!(bird.attacking, "the bird aims a new blow at a body standing in its reach");
    assert_eq!(
        bird.call_to_ask(),
        Some(1),
        "…and that blow asks its call again, at its own first row — every bite asks"
    );
    bird.attacking = false;
    assert_eq!(bird.call_to_ask(), None, "and a bird that is not biting asks nothing, however long its rows run");

    // THE ANIMAL WHOSE RECORD SAYS WHAT ITS BITE SOUNDS LIKE gets no call on
    // top of its own word. ZARIA.02's crocodile is that record: `[A_ATAK]`
    // names row 30 of its level's list and `[A_RUN]` names row 29.
    let zaria02 = zaria02();
    let croc = zaria02.objects.iter().find(|object| object.kind == "CROCODIL").expect("ZARIA.02 places its crocodile");
    let croc_index = zaria02.objects.iter().position(|other| std::ptr::eq(other, croc)).expect("the level placed it");
    let croc_atk = croc.anims.iter().position(|anim| anim.state == "A_ATAK").expect("it bites");
    let croc_run = croc.anims.iter().position(|anim| anim.state == "A_RUN").expect("it walks");
    assert_eq!(croc.anims[croc_atk].sound.as_ref().map(|(sample, _)| *sample), Some(30), "its bite names its own word");
    assert_eq!(
        croc.anims[croc_run].sound.as_ref().map(|(sample, _)| *sample),
        Some(29),
        "…and its flight state names its call"
    );
    let sheet = zaria02.sheets.iter().find(|sheet| sheet.name == croc.anims[croc_run].sheet).expect("its art is baked");
    let rest = &sheet.frames[rest_frame(croc)];
    let ground = None;
    let croc = Creature::from_placed(
        croc_index,
        croc,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        ground,
        None,
    )
    .expect("the crocodile is an actor");
    assert_eq!(
        croc.ask_attack.map(|(sample, _)| sample),
        Some(30),
        "its bite is asked at its own strike, as that record writes it"
    );
    assert_eq!(croc.call_word, None, "…and nothing else is asked for that one blow");
}

/// FOUR BIRDS OF ONE RECORDING ARE FOUR BIRDS (`Creature::call_window`,
/// `Sound::hold_row_word_window`; the words, 2026-12-10: "currently sounds like
/// long loop after first attack", then "bird sound starts at attack and is
/// continued bit longer after that … dead bird, end of sound or continue if
/// meantime appears attack"). The row RAN.01 hands its whole flock is one
/// 10.75 s chorus — measured on the shipped file that day, continuous, with no
/// silence inside it — so four birds asking the whole of it is one bird four
/// times over. Each animal sits at a place of its own in that recording, drawn
/// ONCE from the run's seeded `CallDraw` and kept: the same bird's next blow is
/// the same voice, and because a `--seed` run is a measurement the places are the
/// same places twice. The second section is the hold the fourth word asked for:
/// one animal holds a row's call, a carry moves the hold, and only the holder's
/// death ends the sound. The last section is the other class: a record with no
/// attack to ride gets no window at all, and keeps the ask its own rows wrote.
#[test]
fn each_bird_of_one_recording_sits_at_its_own_place_in_it() {
    let manifest = ran();
    let object = manifest.objects.iter().find(|object| object.kind == "GPTAK_RA").expect("RAN.01 generates birds");
    let index = manifest.objects.iter().position(|other| std::ptr::eq(other, object)).expect("the level placed it");
    let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("they fly");
    let atk = object.anims.iter().position(|anim| anim.state == "A_ATAK").expect("they bite");
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
    let rest = &sheet.frames[rest_frame(object)];
    let air = object.bounds;
    let a_bird = || {
        Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), Tunables::default(), air, None)
            .expect("the generator's bird is an actor")
    };
    // The row's own length, measured on the shipped `ptactwo.wav` 2026-12-10;
    // the window this record asks is its attack and the re-arm after it.
    let row_seconds = 10.75_f32;
    let the_window = a_bird().call_span.expect("this record arms an attack, so its call has a length")
        + Tunables::default().attack_cooldown;

    let the_places = |seed: Option<u64>| {
        let mut draw = CallDraw::new(seed);
        (0..4)
            .map(|_| a_bird().call_window(row_seconds, &mut draw).expect("this record arms an attack").0)
            .collect::<Vec<f32>>()
    };
    let places = the_places(Some(0));
    assert!(
        places.iter().all(|from| (0.0..=row_seconds - the_window).contains(from)),
        "no window runs past the row: {places:?}"
    );
    let mut distinct = places.clone();
    distinct.sort_by(f32::total_cmp);
    distinct.dedup();
    assert!(distinct.len() >= 3, "four birds of one recording do not start at one place: {places:?}");
    assert_eq!(places, the_places(Some(0)), "the same seed is the same flock — a `--seed` run is a measurement");
    assert_ne!(places, the_places(Some(11)), "a different seed is a different flock");

    // The place is the bird's OWN: the same animal asking its next blow is the
    // same voice, not a fresh draw, and every ask of it is its attack plus its
    // re-arm — the sound starts with the animation and is continued past it (the
    // user, 2026-12-10: "bird sound starts at attack and is continued bit longer
    // after that"). A carry by another bird moves that END, never this place.
    let mut one_bird = a_bird();
    let mut draw = CallDraw::new(Some(0));
    let first = one_bird.call_window(row_seconds, &mut draw).expect("its record arms an attack");
    let again = one_bird.call_window(row_seconds, &mut draw).expect("its next attack");
    assert_eq!(first, again, "one bird keeps its own place in the recording");
    assert!((first.1 - first.0 - the_window).abs() < 1e-4, "and every ask of it is its attack and its re-arm");

    // A row SHORTER than the window is taken whole — nothing is stretched and
    // nothing invented, the row is what the level's list carries.
    let short = one_bird.call_window(0.5, &mut draw).expect("its next attack at a shorter row");
    assert_eq!(short, (0.0, 0.5), "a row shorter than the call is the whole row");

    // THE CALL IS HELD BY ONE ANIMAL, AND A DYING ONE TAKES ITS OWN HELD CALL
    // WITH IT (the same word, point 3: "dead bird, end of sound or continue if
    // meantime appears attack"). The fight moves the sound; what is pinned here is
    // the state it moves the hold on — the hand-off the drain does after every
    // carry (`combat::answer_the_animals_rows`) and the one question it asks of
    // each animal every tick.
    let mut opened_the_call = a_bird();
    let mut carried_it_on = a_bird();
    opened_the_call.take_the_call(1);
    assert_eq!(
        opened_the_call.the_call_a_dying_animal_takes_with_it(),
        None,
        "a standing animal takes nothing with it"
    );
    carried_it_on.take_the_call(1);
    opened_the_call.drop_the_call_of(1);
    opened_the_call.hit_by_lion(1, 1_000.0, LionBlow::Blade);
    assert_eq!(opened_the_call.phase(), Phase::Dying, "the animal that OPENED the call is beaten");
    assert_eq!(
        opened_the_call.the_call_a_dying_animal_takes_with_it(),
        None,
        "…and its death is silent: another animal's bite carries that call"
    );
    carried_it_on.hit_by_lion(2, 1_000.0, LionBlow::Blade);
    assert_eq!(carried_it_on.phase(), Phase::Dying, "the animal that LAST carried the call is beaten");
    assert_eq!(
        carried_it_on.the_call_a_dying_animal_takes_with_it(),
        Some(1),
        "…and its death takes the sound with it"
    );
    assert_eq!(
        carried_it_on.the_call_a_dying_animal_takes_with_it(),
        None,
        "once, not on every tick of its dying rows"
    );

    // THE CLASS WITH NO BLOW TO CATCH asks the whole row, as its record wrote it:
    // no window and no length, which is what leaves the row's own cycle and the
    // per-animal gap in charge for it (`combat::answer_the_animals_rows`).
    let (word, window) = the_call_it_carries(object, run, Some(atk), None);
    assert_eq!(
        (word, window),
        (Some(1), None),
        "a record with no rows to arm its blow keeps its ask where it wrote it"
    );
}

// ————— The water that IS the level (the v0.4 order's C5) —————
