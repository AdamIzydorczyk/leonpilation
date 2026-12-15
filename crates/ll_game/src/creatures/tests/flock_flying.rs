//! ZARIA.01's flock of sky birds: the stream in after drawn waits,
//! each pass drawn over its line, the air's floor and ceiling, the
//! orzel's swoop and its aimed line, and the view kept inside the
//! strip the record authored.

use super::*;

/// The census found the engine's one missing animal shape (the ZARIA.02
/// census, docs/roadmap/v0.3-0.9.md): `is_actor` asked what a body can
/// WALK, and a sentry walks nothing — yet its record notices at 100 px,
/// arms a strike out of its own rows, answers being hit, and dies. The
/// invariants put what the game does at the controls above a literal
/// reading of a record's physics: an idle prop that cannot bite when
/// the lion steps into the window it armed is the contradiction, and
/// the sentry is what its record and the film both show (coiled, still,
/// striking only what comes to it).
#[test]
fn a_still_sentry_is_an_animal_and_keeps_its_post() {
    let object = sentry();
    assert!(is_actor(&object, None, None), "a record that arms a strike out of its own rows is an animal");
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the sentry is an actor");
    let terrain = flat();
    let (post, foot) = (animal.centre, animal.foot_line);
    for _ in 0..600 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
        assert_eq!(animal.centre, post, "the coil does not travel");
    }
    assert!((foot - 681.0).abs() < 0.01, "and it stands on the ground it was placed on");
}

/// The air answer, by shape: the body's OWN script speaks flight (a
/// state named in the flight word — the same script grammar the engine
/// already reads for running, striking and dying; no kind word is
/// asked). Without the level's sky it gets no bounds, because the
/// engine does not invent a medium a record never wrote.
#[test]
fn a_flying_body_without_a_box_belongs_to_the_air_the_level_authors() {
    let object = vulture();
    assert!(!is_actor(&object, None, None), "no box and no authored sky: still drawn at its post, as it was");
    let air = Some([20, 28820]);
    assert!(
        is_actor(&object, air, None),
        "the air the level's `sufity=` spans is its medium, as the pond is a swimmer's"
    );
    let animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), air, None).expect("the vulture is an animal");
    assert_eq!(animal.bounds, (20.0, 28820.0), "the patrol is the sky, not a strip of the engine's making");
    // A body whose script says nothing of flight is not handed the air:
    // the same placement, its flight state renamed back to a turning
    // state, stays a drawn prop.
    let mut walker = vulture();
    if let Some(fly) = walker.anims.iter_mut().find(|anim| anim.state == "A_FLY_L") {
        fly.state = "A_TURN".into();
    }
    assert!(!is_actor(&walker, air, None), "flight is the script's word, not the absence of a box");
    assert!(Creature::from_placed(0, &walker, FRAME, Tunables::default(), air, None).is_none());
}

#[test]
fn the_generators_bird_flys_west_and_holds_its_course_to_the_strips_end() {
    let object = generator_bird();
    let mut animal = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None)
        .expect("the generator bird is an actor");
    let terrain = flat();
    assert!(animal.centre <= 60.0, "born at the group's entry line");
    let start = animal.centre;
    // A second of the drive: WEST. Not at the stated 5 — that is the cap
    // this engine cites and overrides (`FLOCK_BIRD_SPEED`); the walk may
    // not pass the named speed.
    let (cap, mut furthest_west) = (Tunables::default().flock_bird_speed, start);
    for _ in 0..120 {
        animal.step(PHYS_DT, &terrain, (29_000.0, 680.0), LionStance::Standing, 20_000.0);
        assert!(animal.centre <= furthest_west + 0.001, "it never turns: {} after {}", animal.centre, furthest_west);
        furthest_west = furthest_west.min(animal.centre);
    }
    assert!(animal.centre < start - 2.0, "flies LEFT into the oncoming balloon: {} -> {}", start, animal.centre);
    assert!(start - animal.centre <= cap + 1.0, "never faster than the named {}: {}", cap, start - animal.centre);
    // The strip's west end is NOT a turn and not a re-arm: the walk holds
    // its course and stops there, and the next pass is the stream's to
    // place. (An earlier reading had the walk wind itself to the far end
    // — a placement looping on a beat, which the user's eighth word
    // refused: "all birds stay in place".)
    for _ in 0..2_000 {
        animal.step(PHYS_DT, &terrain, (29_000.0, 680.0), LionStance::Standing, 20_000.0);
    }
    assert!(animal.centre.abs() < 1.0, "held at the strip's west end, waiting for the stream: {}", animal.centre);
    // And it holds its authored height — the `G` it states is sideways.
    assert!((animal.foot_line - animal.spawn.1).abs() < 0.01, "a flying shape, not a falling one");
}

/// THE FLOCK IS AN OBSTACLE STREAM (the user, 2026-12-07, at the level's
/// end: "all birds stay in place, should be as obstacles along the way
/// randomly appears from right edge of screen and fly to left edge").
/// Asked against a STATIONARY view — the case the earlier reading could
/// not answer: at the members' stated 5 px/s a bird only moved because
/// the camera was carrying the meeting, and what the user watched was a
/// sky of birds that stayed in place. Here the view never moves, and
/// still every bird: waits out of sight behind the right edge for a
/// drawn time (`FLOCK_RETURN_SECONDS` + a random span, each bird's own
/// draw from the run's seeded chance), flies IN from behind that edge,
/// crosses the whole picture west, and leaves past the left edge for its
/// next draw.
///
/// THIS IS THE BIRD WITH NO STRIP OF ITS OWN. A bird whose generator
/// authored a strip streams inside it and no further — the same day's
/// other word ("after crown before stage with colorfoul lava birds
/// should stop appears"), which is RAN.01's own `x_start`/`x_end`
/// written down: `the_generators_bird_flys_the_view_inside_the_strip_its_record_authored`.
#[test]
fn the_flock_streams_in_from_the_right_edge_after_drawn_waits() {
    let object = generator_bird();
    // NO STRIP OF ITS OWN: the same record with its `GEN_RAN` block's
    // `x_start`/`x_end` taken back out, which is what a level that
    // generated birds without them hands the engine. The view owns both
    // ends of that flight, and the stream's chance owns when.
    let mut flock = (0..5)
        .map(|rank| {
            Creature::from_placed(rank, &object, FRAME, Tunables::default(), None, None)
                .expect("the generator bird is an actor")
        })
        .collect::<Vec<_>>();
    for bird in &mut flock {
        bird.authored_bounds = None;
    }
    let terrain = flat();
    // A still view: nothing is carrying the meeting, so every bit of the
    // flight is the bird's own.
    let view = (10_000.0f32, 11_700.0f32);
    let props = Tunables::default();
    let mut draw = creatures::FlockDraw::new(Some(0));
    flow(&mut flock, view, &mut draw);
    // THE WAIT IS DRAWN, NOT SCHEDULED: every bird's first wait is a
    // different number in the authored range. (The birds sit at one
    // shared authored post — (200,200) at RAN.01 — and nothing else
    // about them differs by rank; the draws are what make five birds a
    // stream instead of one flock arriving on a beat.)
    let waits: Vec<f32> = flock.iter().map(|bird| bird.flock_wait).collect();
    for wait in &waits {
        assert!(
            (props.flock_return_seconds - PHYS_DT..=props.flock_return_seconds + props.flock_return_rand_seconds)
                .contains(wait),
            "a wait in the authored range: {wait}"
        );
    }
    let mut distinct = waits.clone();
    distinct.sort_by(|a, b| a.partial_cmp(b).unwrap());
    for pair in distinct.windows(2) {
        assert!(pair[1] - pair[0] > 0.1, "no shared rhythm: every bird drew its own wait: {waits:?}");
    }
    // Out of sight while it waits: a waiting bird sits behind the right
    // edge, never trailing past the left one.
    let body = 2.0 * flock[0].half_width + 8.0;
    assert!(flock.iter().all(|bird| (bird.centre - (view.1 + body)).abs() < 0.01), "parked behind the right edge");
    // And the stream runs: watch the birds cross. Each pass leaves the
    // picture at the left edge and comes in behind the right one no
    // sooner than the shortest wait and no later than the longest.
    let (mut crossings, mut min_gap, mut max_gap) = (0, f32::MAX, 0.0f32);
    let mut in_view = [false; 5];
    let mut left_at = [None; 5];
    for tick in 0..8_000 {
        flow(&mut flock, view, &mut draw);
        for bird in &mut flock {
            bird.step(PHYS_DT, &terrain, (10_000.0, 200.0), LionStance::Standing, 700.0);
        }
        for (rank, bird) in flock.iter().enumerate() {
            let now = (tick as f32) * PHYS_DT;
            let there = bird.centre > view.0 && bird.centre < view.1;
            if there {
                // A drawn line is FLOWN, not jumped: through a pass the
                // bird holds the line drawn for it — the walk of a
                // flying shape never moves its height by itself.
                assert!(
                    (bird.foot_line - bird.flock_line).abs() < 0.01,
                    "bird {rank} left its drawn line mid-pass: {} vs {}",
                    bird.foot_line,
                    bird.flock_line
                );
            }
            if there && !in_view[rank] {
                if let Some(left) = left_at[rank] {
                    let gap = now - left;
                    assert!(
                        gap >= props.flock_return_seconds - 0.2
                            && gap
                                <= props.flock_return_seconds
                                    + props.flock_return_rand_seconds
                                    + body / props.flock_bird_speed
                                    + 0.2,
                        "bird {rank} flew in {gap} s after leaving the left edge — outside the drawn range"
                    );
                    min_gap = min_gap.min(gap);
                    max_gap = max_gap.max(gap);
                    crossings += 1;
                }
                in_view[rank] = true;
            }
            if in_view[rank] && bird.centre <= view.0 {
                left_at[rank] = Some(now);
                in_view[rank] = false;
            }
            assert!(
                bird.centre >= view.0 - body - 0.01,
                "a bird never sits west of the picture's edge: {}",
                bird.centre
            );
        }
    }
    assert!(crossings >= 3, "the stream runs again and again, it is not one pass: {crossings} crossings");
    assert!(max_gap - min_gap > 1.0, "the gaps differ — a drawn stream, not a beat: {min_gap} .. {max_gap}");
    // And a crossing is a FLIGHT: "fly to left edge". A bird in the
    // picture, at the state the stream hands it, covers the named speed
    // in a second — not the stated 5 px/s, which is what "stays in
    // place" meant.
    let bird = &mut flock[0];
    bird.centre = view.1 - 50.0;
    bird.speed_across = -props.flock_bird_speed;
    bird.flock_wait = 0.0;
    let was = bird.centre;
    for _ in 0..120 {
        bird.step(PHYS_DT, &terrain, (10_000.0, 200.0), LionStance::Standing, 700.0);
    }
    assert!(
        was - bird.centre > props.flock_bird_speed * 0.9,
        "a crossing is a flight, not a crawl: {}",
        was - bird.centre
    );
}

/// THE AREA IS DRAWN TOO (the user, 2026-12-07, ninth word on the same
/// sky: birds should appear "over a larger area"). The generator put all
/// five members at ONE post, (200,200) at RAN.01, and the group's own
/// separator words — `offset=`/`time_rand=` — are read by nothing
/// downstream of the cook, so unspread the stream crosses the sky at
/// exactly one height. Each pass therefore draws its FLIGHT LINE as it
/// draws its wait: within `flock_line_spread` of the height the record
/// placed the bird at — a band that reaches a balloon at every line the
/// level lets it fly (the level's own playable sky, foot lines 156 to
/// 416) — and no two birds of one placement draw the same line, any more
/// than they draw the same wait.
///
/// AND THE AREA IS THE LEVEL'S AIR, WITH THE RECORD'S LINE AS ITS BEND
/// (the same user, 2026-12-10, on this sky: "birds shouldnt spawn on the
/// bottom of level, and should spawn at the top… spawn less amount of them
/// on the bottom", and its next word, marking the level's own picture: a
/// major zone from the top edge of the view down past its middle and a
/// minor one below, "where also should appears birds but rare"). The
/// framed air is the level's world with the bird-free band measured in
/// from either edge; the line's low part is asked twice for the higher of
/// the two answers, so the air above the record's line takes the majority
/// of the passes and the air below it a real minority. Over the draws
/// below: no line leaves the frame, none sits further above the record's
/// line than the spread, the lines still cover the air, the bottom third
/// of the frame takes far fewer of them than the top third, and the top
/// of the level is reached.
#[test]
fn the_flock_draws_each_pass_a_line_over_a_larger_area() {
    let object = generator_bird();
    let mut flock = (0..5)
        .map(|rank| {
            Creature::from_placed(rank, &object, FRAME, Tunables::default(), None, None)
                .expect("the generator bird is an actor")
        })
        .collect::<Vec<_>>();
    for bird in &mut flock {
        bird.authored_bounds = None;
        // A level's frame: RAN.01's own world, 400 px tall.
        bird.fly_within_the_levels_sky(0.0, 400.0);
    }
    let props = Tunables::default();
    let mut draw = creatures::FlockDraw::new(Some(0));
    creatures::keep_the_flock_in_the_view(
        &mut flock,
        (10_000.0, 11_700.0, 0.0, 960.0),
        28_880.0,
        PHYS_DT,
        &props,
        &mut draw,
    );
    // EVERY line inside the air the level frames — and no further above
    // the record's own height than the spread the ninth word named. At
    // these records the frame is the bound, not the spread: 160 px of air
    // above the line, 129 below it.
    let framed = flock[0].band_for_line(props.flock_edge_buffer_px);
    let (area_top, area_floor) = framed;
    for bird in &flock {
        assert!(
            (area_top..=area_floor).contains(&bird.foot_line),
            "a flight line drawn outside the air the level frames: {} vs {area_top}..{area_floor}",
            bird.foot_line,
        );
        assert!(
            bird.foot_line >= bird.spawn.1 - props.flock_line_spread,
            "a flight line drawn further above its record than the ninth word's spread: {}",
            bird.foot_line,
        );
    }
    // NO SHARED LINE: the five birds of one placement each drew their
    // own, and the stream is spread over the sky the level plays in —
    // not the one line the shared post draws.
    let mut lines: Vec<f32> = flock.iter().map(|bird| bird.foot_line).collect();
    lines.sort_by(|a, b| a.partial_cmp(b).unwrap());
    for pair in lines.windows(2) {
        assert!(pair[1] - pair[0] > 0.1, "two birds drew the same line: {lines:?}");
    }
    let spread = lines[4] - lines[0];
    assert!(spread > 100.0, "the placement crosses more than a line: {spread} px of sky");

    // AND THE SHAPE OF THE DRAW: asked over two hundred passes, the low
    // third of the framed air is flown far less than its high third, the
    // air below the record's line is a real minority of the passes and
    // not a closed-off one, and nothing is ever flown out of the frame.
    // (The numbers are measured here, not stated in the code: this is the
    // whole of what those words asked for and the whole of what they
    // forbade.)
    let mut low = 0;
    let mut high = 0;
    let mut below_the_record = 0;
    let mut worst = f32::MIN;
    let mut best = f32::MAX;
    let mut bird = Creature::from_placed(0, &object, FRAME, props, None, None).expect("the generator bird is an actor");
    bird.authored_bounds = None;
    bird.fly_within_the_levels_sky(0.0, 400.0);
    for _ in 0..200 {
        creatures::draw_the_next_pass(&mut bird, &props, &mut draw);
        let line = bird.flock_line;
        worst = worst.max(line);
        best = best.min(line);
        if line > area_floor - (area_floor - area_top) / 3.0 {
            low += 1;
        }
        if line < area_top + (area_floor - area_top) / 3.0 {
            high += 1;
        }
        if line >= bird.spawn.1 {
            below_the_record += 1;
        }
    }
    assert!(worst <= area_floor && best >= area_top, "a line flown out of the level's frame: {best}..{worst}");
    assert!(
        low * 3 < high,
        "the bottom of the air is not thinned: {low} lines in its low third against {high} in its high third",
    );
    assert!(below_the_record > 0, "the minor zone, the air below the record's line, was closed off");
    assert!(
        below_the_record * 3 < 200 - below_the_record,
        "the air below the record's line is not a minority: {below_the_record} of 200 passes",
    );
}

/// THE SKY IS FRAMED WHERE THE LEVEL'S WORLD IS. RAN.01 writes a frame
/// and a line inside it: its world is 400 px tall, and `ran.suf` writes a
/// ceiling at y=100 across it — the level's 184 cloud pictures stand at
/// y=80…100, an actor's art hanging with the foot of its ink on its body
/// line (`present::art_anchor`), so that line is where its clouds hang.
/// The word of 2026-12-10 that pointed at those clouds read the line as
/// the top of the flock's air ("birds are not spawn above clouds", roadmap
/// Pass XIII); the same user's NEXT word refused it for the flock and
/// asked the top of the level back, marking its own picture with a major
/// spawn zone running from the top edge of the view down past the middle
/// of the world (the user, 2026-12-10: "currently on top of level still
/// birds not appears"). What bounds a flight is therefore the frame, with
/// the twentieth word's bird-free band measured in from either edge — and
/// the authored ceiling stays the roof the ride is handed
/// (`lion::hold_his_ride_under_the_sky`), where it bounds nothing below
/// that band either. Over sixty passes: no part of any bird above the
/// framed top of the air, nothing below the framed floor, the top of the
/// level actually flown — and no line clamped to one height.
#[test]
fn no_bird_of_the_flock_is_drawn_above_the_line_the_levels_air_ends_at() {
    let (world_top, world_floor) = (0.0f32, 400.0f32); // RAN.01's own frame
    let clouds = 100.0; // `ran.suf`'s line, which is also the level's lowest cloud
    let object = generator_bird();
    let props = Tunables::default();
    let mut flock = (0..5)
        .map(|rank| {
            let mut bird =
                Creature::from_placed(rank, &object, FRAME, props, None, None).expect("the generator bird is an actor");
            bird.authored_bounds = None;
            bird.fly_within_the_levels_sky(world_top, world_floor);
            bird
        })
        .collect::<Vec<_>>();
    let mut draw = creatures::FlockDraw::new(Some(7));
    let mut lines: Vec<f32> = Vec::new();
    let mut above_the_clouds = 0;
    for _ in 0..60 {
        for bird in &mut flock {
            creatures::draw_the_next_pass(bird, &props, &mut draw);
            lines.push(bird.flock_line);
            // WHOLE-BODY at both edges of the frame: the bird's top edge,
            // not only its feet, inside the band — the same reading of a
            // framed sky that `Creature::band_for_line` gives the level's
            // own edges.
            assert!(
                bird.flock_line - bird.top_off >= world_top + props.flock_edge_buffer_px,
                "a bird drawn past the top of the level's air: top at {:.0}, the frame is {}",
                bird.flock_line - bird.top_off,
                world_top + props.flock_edge_buffer_px,
            );
            assert!(
                bird.flock_line <= world_floor - props.flock_edge_buffer_px,
                "a bird drawn past the bottom of the level's air: feet at {:.0}, the frame is {}",
                bird.flock_line,
                world_floor - props.flock_edge_buffer_px,
            );
            if bird.flock_line - bird.top_off < clouds {
                above_the_clouds += 1;
            }
        }
    }
    // AND THE TOP OF THE LEVEL IS FLOWN, which is what the word asked
    // for: over these passes some part of some bird stands above the line
    // the level hangs its clouds at. The earlier word's ceiling is gone;
    // the frame it was confused with is not.
    assert!(above_the_clouds > 0, "no bird is ever drawn above the clouds the level hangs");
    let lowest = lines.iter().copied().fold(f32::MIN, f32::max);
    let highest = lines.iter().copied().fold(f32::MAX, f32::min);
    // Between the framed top of the air and the line the record placed
    // its bird at there is this level's own air: 160 px at these records.
    // What the pin asks is not a number — it is that the two lines are
    // not the same line, that the sky has not been taken away to one
    // clamped height.
    assert!(
        lowest - highest >= FRAME.1 as f32,
        "a sky the frame has taken away: {} px between its lines",
        lowest - highest,
    );
    // AND THE RECORD'S OWN LINE IS WHERE THE SHAPE BENDS: the air above
    // it is the major zone the word marked, the air below it the minor
    // one, so the passes above the line are the majority and those below
    // it are few but real (the user, 2026-12-10: "less amount of them on
    // the bottom" and, of the lower zone, "where also should appears
    // birds but rare").
    let record = flock[0].spawn.1;
    let above = lines.iter().filter(|line| **line < record).count();
    let below = lines.iter().filter(|line| **line >= record).count();
    assert!(below > 0, "the air below the record's line was closed off: {}", record);
    assert!(
        below * 3 < above,
        "{below} of {} passes fly the air below the record's line: the minor zone is not a minority",
        lines.len()
    );
}

/// THE AIR A SHIPPED LEVEL LEAVES ITS FLOCK (the user, 2026-12-10,
/// on this sky: "birds shouldnt spawn on the bottom of level, and
/// should spawn at the top… i suggest to spawn less amount of them on the
/// bottom", and its next word, marking this level's own picture: "currently
/// on top of level still birds not appears"). Asked on RAN.01's shipped
/// bundle, because BOTH edges of the area and the line inside it are that
/// level's own numbers: its world is 400 px tall; `ptaki.des` stands all
/// five of its `GPTAK_RA` members at the post y=200, and seated the way
/// `level_build::actors` seats them — the rest frame's INK body
/// (`present::frame_body`) and `creatures::spawn_pos` — their foot lines
/// land at y=228…230; and `ran.suf` writes its ceiling at y=100 INSIDE
/// that air, which is what the earlier word of the same day mistook for
/// its top (roadmap Pass XIII). The frame is the world's, with the
/// twentieth word's bird-free band measured in from either edge; the
/// record's own line is where the SHAPE of the draw bends — the air above
/// it is the major zone, the air below it the minor one. What is pinned
/// is that every drawn line of the shipped flock stands inside the frame
/// and no further above its own record than the ninth word's spread, that
/// the air between the frame's top and the record's line is a real air —
/// at least a whole body of it, so no law can close the sky to one
/// clamped line — and that the top of the level is flown.
#[test]
fn the_shipped_flock_is_floored_by_its_own_record_and_crowned_by_its_levels_air() {
    let level = ran();
    let props = Tunables::default();
    let world_floor = level.level.world_size.height as f32;
    let mut seated = 0;
    for object in level.objects.iter().filter(|object| object.kind == "GPTAK_RA") {
        assert_eq!(object.pos.top, 200, "the post `ptaki.des` wrote this member, unchanged");
        let anim = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
        let sheet = level
            .sheets
            .iter()
            .find(|sheet| sheet.name == object.anims[anim].sheet)
            .expect("the member's sheet is baked");
        let body = crate::present::frame_body(&sheet.frames[rest_frame(object)]);
        let mut bird =
            Creature::from_placed(0, object, body, props, None, None).expect("the shipped member seats as an actor");
        assert_eq!(bird.spawn.1, object.pos.top as f32 + body.1 as f32, "its own art, seated as the load seats it");
        let strip = object.bounds.map(|[from, to]| (from as f32, to as f32)).expect("its block's own strip");
        let ceiling = level_build::the_skyline_over(&level, strip).expect("`ran.suf` writes a ceiling here");
        assert_eq!(ceiling, 100.0, "the line the level authors, unchanged — and it is not the frame's top");
        // The air is the level's world; the authored line inside it bounds
        // the ride's roof and no flight.
        bird.fly_within_the_levels_sky(0.0, world_floor);
        // The framed top of this bird's air and the frame's floor: the two
        // edges the stream draws between.
        let top = bird.flock_band.0 + props.flock_edge_buffer_px + bird.top_off;
        let floor = world_floor - props.flock_edge_buffer_px;
        assert!(
            bird.spawn.1 - top >= body.1 as f32,
            "the frame's top band and this bird's own line leave {} px of air, less than its own body",
            bird.spawn.1 - top,
        );
        let mut above = 0;
        let mut below = 0;
        let mut over_the_clouds = 0;
        let mut draw = creatures::FlockDraw::new(Some(3));
        for _ in 0..60 {
            creatures::draw_the_next_pass(&mut bird, &props, &mut draw);
            assert!(
                (top..=floor).contains(&bird.flock_line) && bird.flock_line >= bird.spawn.1 - props.flock_line_spread,
                "a shipped flock line drawn outside the air this level frames: {} vs {top}..{floor}",
                bird.flock_line,
            );
            if bird.flock_line < bird.spawn.1 {
                above += 1;
            } else {
                below += 1;
            }
            if bird.flock_line - bird.top_off < ceiling {
                over_the_clouds += 1;
            }
        }
        assert!(over_the_clouds > 0, "no bird of the shipped flock reaches the top of its level's air");
        assert!(below > 0, "the air below the record's line was closed off: {}", bird.spawn.1);
        assert!(
            below * 3 < above,
            "{below} of 60 passes fly the air below the record's line: the minor zone is not a minority"
        );
        seated += 1;
    }
    assert_eq!(seated, 5, "the shipped flock, all five members of it");
}

/// THE PICTURE IS NEITHER EMPTY NOR A SWARM — NEITHER ONE STANDING NOR
/// CARRIED. The tenth word asked the density by a number (2026-12-07:
/// "density still is to low, avarage should be visible 3+- birds on
/// screen at once"); the sixteenth said a sky that read as empty was too
/// thin (2026-12-08: "density of birds still seems be too low"); and the
/// twentieth said the number that answered it is now too MANY, once the
/// birds are actually drawn (2026-12-08: "now there is to many birds
/// after fix"). The number settles back on the tenth word's own target:
/// three on a picture, plus or minus one, both ways, and never empty
/// for long. Measured on RAN.01's own west strip (x=0..12 250, the sky
/// its first stage is flown across) and a 1 700 px picture:
///
///  * **the picture that waits** is the tenth word's own question;
///  * **the picture that is carried** is the one the player is looking
///    through, at the pace the level's own ride record states
///    (`T=(90,1)`, `lion::ride_drive`) — the half the sixteenth word
///    named, and the reason the count is asked both ways.
///
/// The count of birds a strip runs is the level build's
/// (`level_build::actors` shares `FLOCK_STREAM_SIZE` birds a strip over
/// the flock's members, citing the five-entry list it supersedes); what
/// that count has to reach is what the player SEES, and that is the
/// stream's arithmetic: each bird sits out a drawn wait out of sight and
/// then crosses the picture, entering only when the entry is clear
/// (`FLOCK_ENTRY_CLEAR_PX`). A fixed seed, so the numbers this test
/// prints are the ones it re-pays.
#[test]
fn a_strip_of_the_flock_keeps_the_picture_it_crosses_busy() {
    let object = generator_bird();
    let props = Tunables::default();
    let measure = |props: Tunables, carried: bool| -> (f32, usize, f32) {
        // The strip's own members and their copies, as the load seats them.
        let mut flock = (0..props.flock_stream_size as usize)
            .map(|rank| {
                Creature::from_placed(rank, &object, FRAME, props, None, None).expect("the generator bird is an actor")
            })
            .collect::<Vec<_>>();
        let terrain = flat();
        let mut draw = creatures::FlockDraw::new(Some(7));
        let mut view = if carried { (0.0f32, 1_700.0) } else { (10_000.0, 11_700.0) };
        // The level's drive, px per second, asked of the picture the way
        // `follow::FollowCam::set_levels_drive` asks it of the view.
        let drive = if carried { 90.0 } else { 0.0 };
        let mut seen = 0.0f32;
        let mut worst = 0usize;
        let mut empty = 0.0f32;
        let mut ticks = 0u64;
        while ticks < 14_400 && (!carried || view.1 < 12_250.0) {
            view = (view.0 + drive * PHYS_DT, view.1 + drive * PHYS_DT);
            let (left, right) = view;
            creatures::keep_the_flock_in_the_view(
                &mut flock,
                (left, right, 0.0, 960.0),
                28_880.0,
                PHYS_DT,
                &props,
                &mut draw,
            );
            for bird in &mut flock {
                // No lion anywhere near: this counts the STREAM, and a
                // bird wound up to strike is not the question here.
                bird.step(PHYS_DT, &terrain, (29_000.0, 680.0), LionStance::Standing, 40_000.0);
            }
            let on_picture = flock.iter().filter(|bird| bird.centre > view.0 && bird.centre < view.1).count();
            seen += on_picture as f32;
            worst = worst.max(on_picture);
            if on_picture == 0 {
                empty += 1.0;
            }
            ticks += 1;
        }
        (seen / ticks as f32, worst, empty / ticks as f32 * 100.0)
    };

    for (which, (average, worst, empty)) in
        [("standing", measure(props, false)), ("carried at the level's drive", measure(props, true))]
    {
        // The tenth word's own number is the target: three on a picture,
        // plus or minus one. The twentieth word's swarm (nine a strip,
        // drawn at a tenth) sat at 5.5 carried; the sixteenth word's
        // empty sky sat at 2.7.
        assert!(
            (2.0..=4.0).contains(&average),
            "3+- birds on a picture, standing or carried — the {which} picture averaged {average:.2}"
        );
        assert!(worst >= 2, "the {which} picture does hold more than one at a time: {worst}");
        // And it is a STREAM, not a parade: the birds are not all in or
        // all out together — the picture is empty for only a small part of
        // the ride.
        assert!(empty < 10.0, "the {which} picture was empty for {empty:.1}% of the run");
    }
}

/// THE FLOCK BIRD ACTS AT THE DISTANCE ITS OWN RECORD STATES, and its
/// fight is its `A_ATAK`, not its body. `ptaki.des` writes
/// `attack_dist=150` on every member — the generator's word for how far
/// off a bird acts (roadmap §C2) — and the tenth word asked the
/// mechanic to match the animation (2026-12-07: "that bird should have
/// separated mechanic adjusted to animation of attacking"). The word is
/// carried as `FLOCK_NOTICE_PX`, cited there: a word the cook drops
/// cannot reach the engine, and this engine states the record's number
/// rather than widen the cook for it. It becomes the animal's notice
/// range, which is the range the gesture's ask already uses — so a bird
/// winds up at 150 px, in its own clawed art, and the player can fly
/// out of the wind-up. The payment stays the balloon's one law
/// (`combat::answer_the_balloon_meet`), which is what keeps one meet to
/// one price.
#[test]
fn a_flock_bird_fights_with_its_own_attack_at_the_distance_its_record_states() {
    let object = generator_bird();
    assert_eq!(object.scope, Vec::new(), "the members write no `scope=` of their own");
    assert_eq!(
        Tunables::default().flock_notice_px,
        150.0,
        "the distance is the record's own: every member of `ptaki.des` writes `attack_dist=150`"
    );
    let terrain = flat();

    let mut animal = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None)
        .expect("the generator bird is an actor");
    assert_eq!((animal.scope.0, animal.scope.1), (150.0, 150.0), "the word is this animal's notice range");
    assert!(animal.atk_anim.is_some(), "and its record has the attack state to spend it in");

    // AT ITS OWN DISTANCE, ON THE SAME LINE: the wind-up is on before
    // any body is touched, and the state that runs is the bird's own.
    let near = (animal.centre + 140.0, animal.foot_line);
    animal.step(PHYS_DT, &terrain, near, LionStance::Airborne, 760.0);
    assert!(animal.attacking, "140 px off is inside the distance its record states");
    assert_eq!(animal.active_anim(), animal.atk_anim.expect("the attack state"), "…in its own `A_ATAK` art");

    // AND NOT BEFORE IT. A balloon 400 px away, or 300 px above, is
    // nothing to it: the range is the record's, not this engine's, and
    // the band stays the body's, so a bird is not drawn at the sky.
    let mut far = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("…");
    let mut high = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("…");
    for _ in 0..60 {
        far.step(PHYS_DT, &terrain, (far.centre + 400.0, far.foot_line), LionStance::Airborne, 760.0);
        high.step(PHYS_DT, &terrain, (high.centre, high.foot_line + 300.0), LionStance::Airborne, 760.0);
    }
    assert!(!far.attacking, "out of the distance its record states");
    assert!(!high.attacking, "and out of the height its body reaches");
}

/// THE ORZEL OF THE FLOCK HUNTS ON A DIAGONAL. `ptaki.des` gives one of
/// its five members `orzel.mov`, and its art arrives named
/// `gptak_ra_orzel1`/`_orzel2` — the level itself wrote that one apart
/// ("orzel" is eagle), and the tenth word asked what it does
/// (2026-12-07: "this orzel should attack from right corner both down
/// and up, should attack at an angle and then fly horizontally to the
/// left"). The flow draws the corner — top-right or bottom-right, per
/// pass — and opens the hunt as its `A_ATAK` gesture right there (the
/// twenty-first word, 2026-12-08: "that bird behaves strange, try to
/// adapt movement to animation"); the walk flies the slope on those
/// rows and levels out at the balloon's line, which is where the
/// orzel's own `A_ATAK` frames sit on that slope.
#[test]
fn the_orzel_of_the_flock_swoops_in_from_a_picture_corner_and_levels_at_the_balloon() {
    let object = eagle_bird();
    let terrain = flat();
    let eagle =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the eagle is an actor");
    assert!(eagle.eagle_hunt, "the member whose art the level named `orzel` is the eagle");
    let mate = Creature::from_placed(1, &generator_bird(), FRAME, Tunables::default(), None, None).expect("…");
    assert!(!mate.eagle_hunt, "the other members keep the straight pass");

    // THE CORNER, drawn with the wait, and the ENTRY at its end — the
    // BOTTOM one, always (the twenty-fifth word, 2026-12-08: "eagle
    // always starts from the bottom of screen"). Asked at a view of the
    // picture's width: the entry line is 40 px inside its BOTTOM edge
    // and its x is 40 px inside its right edge, so the first frame of
    // the hunt is inside the picture the player is looking at. The
    // WAIT itself is parked out of the picture's right edge — never
    // the bird standing visibly at its corner (the twenty-second word:
    // "its appears for moment animation is executed in place").
    let (top, bottom) = (0.0_f32, 960.0_f32);
    let mut draw = creatures::FlockDraw::new(Some(7));
    for rank in 0..6 {
        let mut bird = Creature::from_placed(rank, &object, FRAME, Tunables::default(), None, None).expect("…");
        bird.authored_bounds = None;
        let mut only = vec![bird];
        let mut entered = false;
        for _ in 0..800 {
            creatures::keep_the_flock_in_the_view(
                &mut only,
                (10_000.0, 11_700.0, top, bottom),
                28_880.0,
                PHYS_DT,
                &Tunables::default(),
                &mut draw,
            );
            if only[0].flock_wait <= 0.0 {
                entered = true;
                break;
            }
            if only[0].centre <= 11_700.0 {
                panic!("a waiting eagle stands in the picture: {}", only[0].centre);
            }
        }
        let bird = &only[0];
        assert!(entered, "every drawn wait ends");
        assert!(bird.eagle_swooping, "the entry at the corner arms the swoop");
        assert!(
            !bird.attacking && !bird.eagle_levelled,
            "and asks nothing else — the two art phases are the walk's \
             (the twenty-fifth word): atk={} levelled={}",
            bird.attacking,
            bird.eagle_levelled,
        );
        assert!(
            bird.foot_line == bottom - 40.0,
            "the picture's BOTTOM edge, every pass — the top corner is \
             superseded, cited, never drawn again: {}",
            bird.foot_line
        );
        assert_eq!(bird.centre, 11_700.0 - 40.0, "40 px inside the view's right edge");
    }

    // THE SLOPE UP, then the level-off. Entered at the bottom corner
    // below a balloon above it, the pass closes on both axes at its own
    // capped drive, and the moment it REACHES the balloon's line it is
    // level — one angle and one exit per pass, never a chase.
    let mut bird = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("…");
    let props = Tunables::default();
    bird.authored_bounds = None;
    bird.centre = 11_660.0;
    bird.foot_line = bottom - 40.0;
    bird.eagle_swooping = true;
    // …flying, as every bird of this sky is: the flow puts a bird in at
    // the stream's speed, so a test that drops one in by hand must.
    bird.speed_across = -props.flock_bird_speed;
    let balloon = (10_900.0, 500.0);
    let mut levels = None;
    for tick in 0..1_000 {
        let before = (bird.centre, bird.foot_line);
        bird.step(PHYS_DT, &terrain, balloon, LionStance::Airborne, 1_000.0);
        assert!(bird.centre < before.0, "the orzel comes west, at the oncoming balloon");
        if bird.eagle_swooping {
            assert!(bird.foot_line < before.1, "up, at an angle — the hunt starts below the balloon's line");
        } else {
            assert_eq!(bird.foot_line, before.1, "level from there: it flies horizontally to the left");
            levels.get_or_insert(tick);
        }
    }
    let levels = levels.expect("the pass levels out");
    assert!((bird.foot_line - balloon.1).abs() <= 12.0, "it levels AT the balloon's line: {}", bird.foot_line);
    assert!(bird.centre < balloon.0, "and its pass carries it past him, west: {}", bird.centre);
    assert!((levels as f32 * PHYS_DT) > 0.5, "the swoop is a leg of the pass, not a twitch: {levels} ticks");
}

/// THE ORZEL FLIES AT THE LINE IT WAS SHOWN, NOT AT THE ONE IT COULD CHASE
/// (the user, 2026-12-08: "eagle/orzel should targeting lion when appears on
/// screen and not following him whole time"). The aim is taken ONCE, at the
/// first step of a pass whose swoop was armed at the picture's corner — the
/// frame the bird appears — and held for the rest of the pass: a balloon that
/// climbs away while the hunt is on is not followed up. CITED, NOT DROPPED:
/// the tenth word's "should attack at an angle and then fly horizontally to
/// the left" is the shape and stands unchanged — the test above asks it of a
/// balloon that holds its line and still passes; what this word moves is
/// WHEN the line is read, which is what `Creature::eagle_target_line` is for.
#[test]
fn the_orzel_aims_at_the_line_it_was_shown_not_at_the_one_beyond_it() {
    let object = eagle_bird();
    let terrain = flat();
    let props = Tunables::default();
    let (top, bottom) = (0.0_f32, 960.0_f32);
    let mut bird =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the eagle is an actor");
    bird.authored_bounds = None;
    // The pass as the flow draws it: at the picture's bottom corner.
    let mut only = vec![bird];
    let mut draw = creatures::FlockDraw::new(Some(7));
    let mut armed = false;
    for _ in 0..800 {
        creatures::keep_the_flock_in_the_view(
            &mut only,
            (10_000.0, 11_700.0, top, bottom),
            28_880.0,
            PHYS_DT,
            &props,
            &mut draw,
        );
        if only[0].eagle_swooping {
            armed = true;
            break;
        }
    }
    assert!(armed, "the flow draws the hunt and the bird stands at its corner");
    let mut bird = only.remove(0);
    // THE AIM IS THE BALLOON AS IT STANDS THE FRAME HE APPEARS. Then the
    // player climbs away — 200 px of sky over the seconds the pass takes —
    // and the pass does not follow him.
    let (shown, away) = (500.0_f32, 300.0_f32);
    bird.eagle_target_line = None;
    let mut levels = None;
    for tick in 0..600 {
        let balloon = if tick < 100 { (10_900.0, shown) } else { (10_900.0, away) };
        bird.step(PHYS_DT, &terrain, balloon, LionStance::Airborne, 1_000.0);
        if !bird.eagle_swooping {
            levels.get_or_insert(tick);
        }
    }
    let levels = levels.expect("the pass levels out while the balloon is elsewhere");
    assert_eq!(bird.eagle_target_line, Some(shown), "the aim was taken at the frame it appeared, once");
    assert!((bird.foot_line - shown).abs() <= 12.0, "the pass closes at the line it was shown: {}", bird.foot_line);
    assert!(levels > 100, "…and it closed AFTER the balloon had left that line, at tick {levels}");
    assert!(
        (bird.foot_line - away).abs() > 100.0,
        "…and the balloon that climbed 200 px away is not chased: the bird stands at {}",
        bird.foot_line
    );
}
