//! Coming down: the arena that takes the ride, the set-down and its
//! mooring, the walk that boards, and the chain broken and reopened.

use super::*;

#[test]
fn the_arena_takes_the_ride_to_the_beginning_of_its_own_ground() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(14_450, 339), pt(14_950, 339)]], 400.0);
    // RAN.01's arena as its records describe it: `ran.blk`'s plate at
    // 14 450…14 950, and its beginning the place the level's OWN crown
    // stands at, x=14 520 (`entities::stage_crown_across` — the
    // twenty-ninth word's "land exacly in place where is crown check
    // point", which supersedes the arithmetic of the plate's west end).
    let arena = Arena {
        begin: 14_520.0,
        west: 14_450.0,
        east: 14_950.0,
        ground_line: 339.0,
        under_him: false,
        moor_line: None,
    };

    let mut lion = Lion::new(14_200.0, 156.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    assert!(lion.ride_drive().is_some(), "the level drives this ride until an arena is told");
    for _ in 0..900 {
        // The caller's half of the law, asked as the frame loop asks it:
        // the arena is said every tick, and the flight's landing word is
        // raised at the line the arena begins at — nowhere earlier.
        lion.tell_of_the_arena(Some(arena));
        // …and this plate stands in the middle of the level's own lava band,
        // where the level's DRIVE of the sky is ended (the thirty-fifth
        // word). The arena's claim is what keeps him carried to the beginning
        // of its ground — not the balloon's own drift, which that same band
        // takes away (`the_ride_no_key_holds_in_its_levels_own_sky_stands_in
        // _the_sky`). Said every tick, because the frame loop says it that
        // way and the two asks must never disagree about whose hands a ride
        // is in.
        lion.tell_of_his_free_flight(Some(12_760.0), Some(16_100.0));
        // And the same told arena ends the level's DRIVE (the thirteenth
        // word's camera): from the tick the claim arms, the view has one
        // thing to follow — this balloon.
        assert!(lion.ride_drive().is_none(), "the arena's ride is not the level's drive any more");
        if lion.ride_at_the_arena_beginning() {
            lion.ask_to_be_set_down();
        }
        lion.step(&StepInput::default(), &ground, 29_100.0);
        assert!(lion.centre <= arena.begin + 0.001, "the ride never passes the line: {}", lion.centre);
    }
    assert!(lion.grounded(), "the level's own ground answered the flight's own word");
    assert!(
        (lion.centre - arena.begin).abs() < 0.001,
        "…and he was set down at the beginning of the plate, not in its middle: {}",
        lion.centre
    );

    // THE SAME CLAIM IS THE "NO GOING BACK". The ride's own backward state
    // runs — its keys are the player's — and ends at the west end of the
    // level's plate, because the arena's ground is the line the level's
    // own bird was placed on and nothing is carried off the back of it.
    let mut back = Lion::new(14_500.0, 156.0, Tunables::default());
    back.open_ride_in_air(&kit, None, &[]);
    let key = StepInput { dir: -1, push: -1, ..StepInput::default() };
    for _ in 0..600 {
        back.tell_of_the_arena(Some(arena));
        back.step(&key, &ground, 29_100.0);
        assert!(back.centre >= arena.west - 0.001, "…and never past the plate's west end: {}", back.centre);
    }
    assert!(back.riding(), "being held at the level's own line does not end the ride — only its own words do");
    assert!((back.centre - arena.west).abs() < 0.001, "…it is held there: {}", back.centre);
}

/// HIS KEYS OUTRANK THE SETTLING ART (the user, 2026-12-08: "lion before
/// boss to slow going out of balloon so boss start to throw pocisk before
/// lion is on ground"). RAN.01's `[A_LADOW]` writes 46 rows of 400 ms —
/// 18.4 s, the same passage its own films measure (roadmap §Q4) — and the
/// bird's stage is raised by the lion's FEET on his plate, not by the end
/// of those rows (the thirteenth word,
/// `crate::bird_plate::answer_the_ground_the_levels_bird_waits_on`). Measured on the
/// accepted route: the first body left the bird about a second after the
/// ground answered and reached the lion two seconds later, while the
/// getting-off art still had some 15 s to run and his keys asked nothing.
/// The stage law is untouched; what answers now is the player — the first
/// verb he asks ends the set-down, the same end state the rows reach,
/// only sooner. CITED, NOT DROPPED: those rows still run their length for
/// a player who lets them, which is the first half of this test.
#[test]
fn his_own_keys_answer_the_set_down_the_bird_waits_for_his_feet_on() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(14_450, 339), pt(14_950, 339)]], 400.0);
    // RAN.01's arena as its records describe it: `ran.blk`'s plate at
    // 14 450…14 950, and its beginning the place the level's OWN crown
    // stands at, x=14 520 (`entities::stage_crown_across` — the
    // twenty-ninth word's "land exacly in place where is crown check
    // point", which supersedes the arithmetic of the plate's west end).
    let arena = Arena {
        begin: 14_520.0,
        west: 14_450.0,
        east: 14_950.0,
        ground_line: 339.0,
        under_him: false,
        moor_line: None,
    };
    let mut lion = Lion::new(14_200.0, 156.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    let mut stood_at = 0.0;
    while stood_at == 0.0 {
        lion.tell_of_the_arena(Some(arena));
        if lion.ride_at_the_arena_beginning() {
            lion.ask_to_be_set_down();
        }
        lion.step(&StepInput::default(), &ground, 29_100.0);
        if matches!(lion.action(), Action::BalloonSetDown) {
            stood_at = lion.centre;
        }
    }
    // The rows are still running and he is held where the ground
    // answered: the record's own art, for a player who waits.
    for _ in 0..10 {
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert!(lion.riding(), "the set-down's rows still run while nothing is asked");
    assert_eq!(lion.centre, stood_at, "…and they hold him on the plate, not drift him");

    // The first verb he asks ends it, and he is walking on the tick after.
    let walk = StepInput { dir: 1, push: 1, ..StepInput::default() };
    lion.step(&walk, &ground, 29_100.0);
    assert!(!lion.riding(), "his key ends the set-down at once");
    let before = lion.centre;
    for _ in 0..60 {
        lion.step(&walk, &ground, 29_100.0);
    }
    assert!(lion.centre > before, "…and he answers his keys, which is what the word asked: {}", lion.centre);
    assert!(lion.grounded(), "on the level's own plate: {}", lion.foot_line);
}

/// THE SET-DOWN AT HIS ARENA HOLDS HIS BALLOON AT THE LINE HIS LEVEL
/// MOORED IT AT (the user, 2026-12-09, at RAN.01's boss: "at begining of
/// boss fight animation of lion that leaving baloon jest to slow, and
/// currently baloon first land on groud and when lion throw ladder baloon
/// rises, baloon should stay in air and ladder should reach ground"). The
/// two lines are the level's own: `ran.blk`'s plate at y=339 and the
/// `BAL_RAN` it places over that same plate at y=210 — a placement whose
/// `y` is its anchor point, "the same point a lion's own state art carries
/// at his feet" (`level_build::the_line_the_levels_balloons_hang_at`).
/// Measured on the accepted sky route before this law, the ride was at
/// y=96 when its own word was raised at the plate; `[A_START_LAD1]`'s
/// `G=0,200` carried it to the ground, so his balloon's own art stood ON
/// the rock with its ladder rows drawn under the ground, and at the last
/// row the level's moored picture came back 129 px higher — the landing
/// and the rising, in that order, exactly as the word says. The second
/// half of the word is the clock: `[A_LADOW]` writes 46 rows of 400 ms and
/// this engine was running them at their face value, 18.4 s of the same
/// pose. Both are fixed here: the descent ends AT the mooring, the rows
/// run at `TIME_FEED_SCALE` like every other authored state whose length
/// the level's physics decide, and the chain's end puts his feet on the
/// plate its ladder reaches.
#[test]
fn the_set_down_at_his_arena_holds_the_balloon_at_its_levels_own_mooring() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(14_450, 339), pt(14_950, 339)]], 400.0);
    // RAN.01's arena and RAN.01's mooring, from its own records.
    let arena = Arena {
        begin: 14_520.0,
        west: 14_450.0,
        east: 14_950.0,
        ground_line: 339.0,
        under_him: false,
        moor_line: Some(210.0),
    };
    let mut lion = Lion::new(14_200.0, 96.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    // The ride is brought to its arena under a key that was already down
    // to fly it there (`ran-01-sky`'s own last legs), and the level's word
    // lands it at the beginning of its own ground.
    let mut asked_for = -1.0_f32;
    let mut ran = 0;
    for _ in 0..4_000 {
        lion.tell_of_the_arena(Some(arena));
        if asked_for < 0.0 && lion.ride_at_the_arena_beginning() {
            lion.ask_to_be_set_down();
        }
        lion.step(&StepInput::default(), &ground, 29_100.0);
        if asked_for < 0.0 {
            if matches!(lion.action(), Action::BalloonSetDown) {
                asked_for = lion.foot_line;
            }
            continue;
        }
        ran += 1;
        if !lion.riding() {
            break;
        }
        // `[A_LADOW]` writes `F=0,0 G=0,0`: the state carries no motion,
        // and its frames are the going-down — the anchor row every one of
        // them keeps while the ladder grows below it. So the balloon holds.
        assert!((lion.foot_line - 210.0).abs() < 0.001, "…and the balloon does not move: {}", lion.foot_line);
    }
    assert!((asked_for - 210.0).abs() < 0.5, "the descent ends AT the mooring, not on the plate: {}", asked_for);
    assert!(ran > 0, "the set-down runs at all");

    // CITED, NOT DROPPED: those rows still run to their end, in order,
    // once. The record's own numbers, read from the shipped bundle: `[A_
    // LADOW]` writes 46 rows of 400 ms — 18.4 s of one pose at their face
    // value, which is the picture the word calls slow — and this engine
    // counts them at `TIME_FEED_SCALE`, the ÷4 the row grammar is written
    // at, the same reading `look_tempo` gives the look gestures for the
    // same complaint about the same feel.
    let authored = ran_chain_as_the_bundle_writes_it();
    assert_eq!(authored.set_down.timeline.len(), 46, "46 rows, as the level wrote them");
    let face = crate::rows::row_clock_ticks(&authored.set_down);
    let feed = crate::rows::state_ticks(&authored.set_down, crate::rows::TIME_FEED_SCALE);
    assert_eq!(face, 2_208, "…is {} ticks of the same pose at their face value", face);
    assert_eq!(face, 4 * feed, "…and the ÷4 this engine states a row list at is {feed} ticks");
    // The chain run above is on this file's shape fixture, whose set-down
    // is one row of 400 ms: it ends on that row's feed clock, not its face
    // value, with nothing asked of it.
    let rows_here = crate::rows::state_ticks(&kit.set_down, crate::rows::TIME_FEED_SCALE);
    assert!(
        (rows_here..=rows_here + 3).contains(&ran),
        "…in {} ticks, of the {} its rows' face value would take",
        ran,
        crate::rows::row_clock_ticks(&kit.set_down)
    );
    // And the chain's last row stands him on the level's own ground, the
    // foot its ladder was drawn to.
    assert!(!lion.riding(), "the chain closes at the stand that opened it, on its own");
    assert!(lion.grounded(), "and he stands on the plate that ladder reached: {}", lion.foot_line);
    assert!((lion.foot_line - 339.0).abs() < 0.5, "…on its own line: {}", lion.foot_line);
}

/// THE OTHER HALF OF THE CYCLE, AT HIS OWN BALLOON: the walk back after
/// his stage is fought, and the boarding, run at the level's numbers (the
/// forty-second word, 2026-12-09: "animation of back to ballon after fight
/// is too slow" and "baloon not parked in air during animation"). Two
/// claims, both the level's own. ONE: `[A_GO_BALON]` writes the SAME row
/// list as `[A_LADOW]` — 46 rows of 400 ms, 2 208 ticks of the lion
/// standing at his balloon at their face value — and a balloon cycle
/// cannot run one half at the state feed and the other at face value: both
/// are stated at `rows::TIME_FEED_SCALE`, 552 ticks, and its picture plays
/// at the same one. TWO: he is taken aboard AT THE LINE THE LEVEL MOORS
/// THAT BALLOON AT — the placement's own `y`, y=210, the same line the
/// set-down holds the balloon at — and not at the foot of its 206-row
/// picture at y=314. With no mooring told the picture's foot still answers,
/// which is what `the_ride_runs_the_chain_his_own_states_author` holds.
#[test]
fn the_walk_back_to_his_balloon_boards_it_at_its_mooring_at_its_levels_feed_clock() {
    let kit = ran_chain_as_the_bundle_writes_it();
    let ground = Terrain::from_polylines(&[vec![pt(14_450, 339), pt(14_950, 339)]], 400.0);
    let arena = Arena {
        begin: 14_520.0,
        west: 14_450.0,
        east: 14_950.0,
        ground_line: 339.0,
        under_him: true,
        moor_line: Some(210.0),
    };
    let mut lion = Lion::new(14_570.0, 339.0, Tunables::default());
    for _ in 0..3 {
        lion.tell_of_the_arena(Some(arena));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert!(lion.grounded(), "his stage is fought on foot, on the level's own plate");
    // The balloon's own picture box, as the load hands it (`object_picture_-
    // box`): the whole frame, ladder and all — the parked DRAWING is
    // present's, not a re-reading of the record.
    let balloon = (14_489.0, 108.0, 14_551.0, 314.0);
    assert!(lion.call_balloon(&kit, balloon, &[]), "the stand answers the crown the stage paid");
    let mut boarding = 0;
    let mut aboard_at = -1.0;
    let mut held_at_the_mooring = true;
    for _ in 0..4_000 {
        lion.tell_of_the_arena(Some(arena));
        lion.step(&StepInput::default(), &ground, 29_100.0);
        if matches!(lion.action(), Action::BalloonBoard) {
            boarding += 1;
            // HIS OWN ART DRAWS THE BALLOON WITH HIS BODY (`uj11`'s rows
            // are the same 62 × 107…206 balloon hung below him), so a body
            // left on the plate for those rows brings the level's balloon
            // down to its bushes and hands it back 129 px higher when the
            // state ends. The mooring is one line for the whole cycle.
            held_at_the_mooring &= (lion.foot_line - 210.0).abs() < 0.01;
        }
        if matches!(lion.action(), Action::BalloonFly) {
            aboard_at = lion.foot_line;
            break;
        }
    }
    // CITED, NOT DROPPED: the row list is the shipped bundle's own, and the
    // two clocks it could be counted at are named, not assumed.
    let inflation = kit.board_from_left.last().expect("the left walk's inflation state");
    assert_eq!(inflation.state, "A_GO_BALON", "the boarding chain ends at the inflation, as the record writes it");
    assert_eq!(inflation.timeline.len(), 46);
    let face = crate::rows::row_clock_ticks(inflation);
    let feed = crate::rows::feed_clock_ticks(inflation);
    assert_eq!(face, 2_208, "46 rows of 400 ms are {} ticks of standing at a balloon", face);
    assert_eq!(face, 4 * feed, "…and the state feed this engine states a row list at is {feed} ticks");
    assert!(
        (feed..=feed + 12).contains(&boarding),
        "the boarding closes in {boarding} ticks, of the {face} their face value would take"
    );
    assert!(held_at_the_mooring, "and he stands at that line for EVERY row of it, not only at its end");
    assert!(aboard_at > 0.0, "the chain ends with him aboard");
    assert!((aboard_at - 210.0).abs() < 0.5, "…at the line his level moors that balloon at: {aboard_at}");
    assert!(!lion.grounded(), "and in the air, not on the plate");
}

/// THE RIDE IS FLOORED — BY THE GROUND ITS LEVEL PUT UNDER IT, AND BY THE
/// FRAME IT IS DRAWN INSIDE (the user, 2026-12-10: "it is possible to fly
/// below map"). Asked on the shipped level at the line its own ride opens
/// at, over every x that drive reaches. The probe below printed what this
/// refuses: y=1 094 after ten seconds of a held DOWN key — the frame's own
/// bottom at y=400 passed at 2.2 s, this level's ground at y=339…399 met
/// as if it were paint, the level's death line at y=900 answering far
/// below the picture. CITED, NOT DROPPED: the ride is not clamped
/// whole-body the way the flock's birds are — the level places its own
/// balloon with its ladder drawn through the ground it moors it over, so
/// the line the player steers is what stays inside, and the set-down, the
/// descent and the mooring keep their own lines (the second half below
/// asks that a held ride is never ended by its floor).
#[test]
fn the_ride_is_floored_by_the_ground_its_level_put_under_it() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let (width, height) = (manifest.level.world_size.width as f32, manifest.level.world_size.height as f32);
    let props = Tunables::default();
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, height);
    let kit = ran_chain_as_the_bundle_writes_it();
    // The framed sky, the same bottom every drawn flight line of this
    // level is held inside (`Creature::band_for_line`).
    let frame = terrain.world_bottom() - props.flock_edge_buffer_px;
    // The same column query the engine asks: the highest ground of the
    // column, from the top of the sky the ride is let into.
    let ground_at = |x: f32| terrain.surface_below(x, props.flock_edge_buffer_px, f32::MAX).map(|(_, line)| line);
    let down = StepInput { down: true, ..StepInput::default() };

    let mut lion = Lion::new(4_000.0, 210.0, props);
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..1_800 {
        lion.step(&down, &terrain, width);
        // THE LAW, every frame of a flight that runs 30 s and 2 700 px
        // east: the balloon stands at or above both of the level's lines.
        if let Some(under) = ground_at(lion.centre) {
            assert!(
                lion.foot_line <= under + 0.01,
                "the balloon stands under the level's own ground at x={}: y={} of its {under}",
                lion.centre,
                lion.foot_line
            );
        }
        assert!(
            lion.foot_line <= frame + 0.01,
            "the balloon has left the picture the level frames at x={}: y={} of the frame's {frame}",
            lion.centre,
            lion.foot_line
        );
    }
    let floor = frame.min(ground_at(lion.centre).expect("this level's ground stands under its own sky"));
    assert!(
        (lion.foot_line - floor).abs() < 0.01,
        "a held DOWN key stands the balloon ON its floor: y={} of the level's {floor}",
        lion.foot_line
    );
    assert!(lion.speed_down <= 0.0, "…and the sink is answered, not carried under it");
    assert!(lion.riding(), "the ride is held, not ended: the set-down stays the landing's own law");

    // THE GAP: the column at the level's far face, and the step in its
    // plates near x=4 530 where the ground runs out for a few dozen px —
    // the probe prints both. Nothing stands under such a ride, and the
    // frame is what holds it: the pit law is not what answers a ride of
    // this engine's sky.
    let gap = 28_800.0;
    assert!(ground_at(gap).is_none(), "the level's ground does not answer at its far face");
    let mut lion = Lion::new(gap, 210.0, props);
    lion.open_ride_in_air(&kit, None, &[]);
    let death = manifest.level.death_line as f32;
    for _ in 0..1_800 {
        lion.step(&down, &terrain, width);
        assert!(!lion.fell_out_of_the_world(death), "a ride of this sky never falls out of the world");
        assert!(lion.foot_line <= frame + 0.01, "…it is held at the frame's own bottom: y={}", lion.foot_line);
    }
    assert!((lion.foot_line - frame).abs() < 0.01, "held at the frame's bottom, y={} of {frame}", lion.foot_line);
}

/// PROBE — a probe answers, a pin refuses. The word of 2026-12-10 ("it is
/// possible to fly below map") is a picture question, and the picture
/// answers in two parts: where the level's own ground stands under the
/// ride's line, every 100 px of the level, and how far a held DOWN key
/// carries the balloon when nothing stops it. Printed, not asserted; the
/// pin beside it refuses what this prints.
#[test]
#[ignore]
fn the_floor_under_a_ride_and_the_distance_a_held_down_key_gives_it() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let (width, height) = (manifest.level.world_size.width as f32, manifest.level.world_size.height as f32);
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, height);
    let mut no_ground = 0;
    let mut lowest = f32::MIN;
    let mut x = 0.0;
    while x < width {
        match terrain.surface_below(x, 210.0, f32::MAX) {
            Some((_, line)) => {
                let topmost = terrain.surface_below(x, 0.0, f32::MAX).map(|(_, l)| l);
                if topmost.is_some_and(|l| l < 210.0) {
                    eprintln!("PROBE ground above the ride's own line at x={x}: y={:?}", topmost);
                }
                lowest = lowest.max(line);
                if line > height {
                    eprintln!("PROBE ground below the frame at x={x}: y={line}");
                }
            }
            None => {
                no_ground += 1;
                eprintln!("PROBE no ground under x={x}");
            }
        }
        x += 100.0;
    }
    eprintln!(
        "PROBE the frame ends at y={height}; the level's ground under y=210 answers at every x but {no_ground} \
         sampled columns, its lowest answer is y={lowest}"
    );
    let kit = load_balloon_ride(&manifest.animations).expect("RAN's chain is read from the shipped bundle");
    let mut lion = Lion::new(4_000.0, 210.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    let down = StepInput { down: true, ..StepInput::default() };
    for second in 1..=20 {
        for i in 0..60 {
            lion.step(&down, &terrain, width);
            if i % 20 == 0 {
                let under = terrain.surface_below(lion.centre, lion.foot_line - 2.0, f32::MAX);
                eprintln!("PROBE at x={:.0} y={:.2} surface_below={:?}", lion.centre, lion.foot_line, under);
            }
        }
        eprintln!("PROBE {} s of a held DOWN key: the balloon stands at y={}", second, lion.foot_line);
    }
    eprintln!("PROBE the level's own death line is y={}", manifest.level.death_line);
}

/// RAN.01's chain exactly as the shipped bundle writes it, for the test
/// that needs the record's own row counts and not this file's shape
/// fixture. The same reading the picture test above makes of the same file.
fn ran_chain_as_the_bundle_writes_it() -> BalloonRide {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    load_balloon_ride(&manifest.animations).expect("RAN's chain is read from the shipped bundle")
}

/// NO HOP ON THE LEVEL'S OWN PLATE (the user, 2026-12-08, at the volcano
/// stage: "lion shouldnt jump on the ground"). Asked where it was said:
/// the arena of the level's own bird is fought on foot — walk, strike,
/// throw — and the jump window is not opened at all there. CITED, NOT
/// DROPPED: his own script authors the jump out of the walk
/// (`A_PRE_JUMP(1)=K_JUMP`) and every other place in every other level
/// keeps it, which the second half of this test is for.
#[test]
fn the_arena_of_the_levels_own_bird_refuses_him_a_hop() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2_000, 600)]], 700.0);
    let press = StepInput { jump_pressed: true, jump_held: true, ..StepInput::default() };

    // On the plate: the press is taken and nothing comes of it, tick after
    // tick — the coyote and buffer windows are not spent on a jump that is
    // not asked.
    let arena = Arena { begin: 0.0, west: 0.0, east: 2_000.0, ground_line: 600.0, under_him: true, moor_line: None };
    let mut on_the_plate = Lion::new(300.0, 600.0, Tunables::default());
    for _ in 0..10 {
        on_the_plate.tell_of_the_arena(Some(arena));
        on_the_plate.step(&press, &ground, 2_000.0);
    }
    assert!(on_the_plate.grounded(), "he stands on the level's plate");
    assert!(!on_the_plate.in_jump(), "and no jump is asked there");

    // Anywhere else the same press is the jump his own script writes.
    let mut off_the_plate = Lion::new(300.0, 600.0, Tunables::default());
    for _ in 0..10 {
        off_the_plate.tell_of_the_arena(None);
        off_the_plate.step(&press, &ground, 2_000.0);
    }
    assert!(off_the_plate.in_jump(), "…the plate is the one place it is closed");
}

/// THE SAME ARENA TAKES THE LOOK KEYS WITH THE HOP (the user, 2026-12-10,
/// at the same stage: "lion during boss fight shouldnt have possibility of
/// jump and looking up and down"). Asked standing still on the plate, walking
/// is not the point; up and down on the plate draw no look pose, and the
/// same keys off the plate still do — the pose is the record's (`A_LOOKUP`),
/// the arena is the one place the player closed it.
#[test]
fn the_arena_of_the_levels_own_bird_takes_his_look_keys_too() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2_000, 600)]], 700.0);
    let arena = Arena { begin: 0.0, west: 0.0, east: 2_000.0, ground_line: 600.0, under_him: true, moor_line: None };
    let look = |up: bool, down: bool| StepInput { up, down, ..StepInput::default() };

    for (pressed_up, pressed_down, name) in [(true, false, "up"), (false, true, "down")] {
        let mut on_the_plate = Lion::new(300.0, 600.0, Tunables::default());
        for _ in 0..10 {
            on_the_plate.tell_of_the_arena(Some(arena));
            on_the_plate.step(&look(pressed_up, pressed_down), &ground, 2_000.0);
        }
        assert!(on_the_plate.grounded(), "he stands on the level's plate looking {name}");
        assert!(
            !matches!(on_the_plate.action(), Action::LookUp | Action::LookDown),
            "and the plate refuses the {name} look: {:?}",
            on_the_plate.action()
        );

        // Anywhere else the same key is his own `A_LOOKUP` pose.
        let mut off_the_plate = Lion::new(300.0, 600.0, Tunables::default());
        for _ in 0..10 {
            off_the_plate.tell_of_the_arena(None);
            off_the_plate.step(&look(pressed_up, pressed_down), &ground, 2_000.0);
        }
        assert!(
            matches!(off_the_plate.action(), Action::LookUp | Action::LookDown),
            "…the plate is the one place it is closed, got {:?}",
            off_the_plate.action()
        );
    }
}

/// THE ARENA HOLDS HIS WALK TO ITS TWO ENDS (the user, 2026-12-08, at
/// the volcano stage: "movement area left and right should be limited
/// during boss fight"). The sixteenth word of the same scene already took
/// the level's inner faces out of the plate and named its ends as the
/// limit — "problem is only during boss fight, bush blocking lion, mayby
/// during fight disable solid foregraund, and only limiting moving area" —
/// but what it reached was the level's ground, not the lion's body: the
/// balloon has held itself to those ends since the thirteenth word, and a
/// lion on foot still walked over the edge the picture had stopped at.
/// One line answers both halves: while his feet are on a plate that is
/// some bird's arena, the plate's two ends are faces to his body, a
/// standing body's half inside each. Not the level's wall records: no
/// `AC_BLOK` pose is asked, and the faces the level wrote there stay
/// unbuilt.
#[test]
fn the_arena_holds_his_walk_to_the_two_ends_of_its_own_plate() {
    let plate = vec![pt(14_450, 339), pt(14_950, 339)];
    let ground = Terrain::from_polylines(std::slice::from_ref(&plate), 400.0);
    let arena =
        Arena { begin: 14_520.0, west: 14_450.0, east: 14_950.0, ground_line: 339.0, under_him: true, moor_line: None };
    let east = StepInput { dir: 1, push: 1, ..StepInput::default() };
    let west = StepInput { dir: -1, push: -1, ..StepInput::default() };

    // East, from where the ride sets him down: past the bird's own post
    // at x=14 800 and no further than the plate's end, his whole body on
    // the ground the level drew.
    let mut lion = Lion::new(14_520.0, 339.0, Tunables::default());
    for _ in 0..3_000 {
        lion.tell_of_the_arena(Some(arena));
        lion.step(&east, &ground, 28_900.0);
    }
    assert!((lion.centre - (14_950.0 - BODY_HALF)).abs() < 0.01, "held at the plate's east end: {}", lion.centre);
    assert!(lion.grounded(), "…standing on it, not off it: {}", lion.foot_line);

    // The same line asked from the other end.
    let mut lion = Lion::new(14_900.0, 339.0, Tunables::default());
    for _ in 0..3_000 {
        lion.tell_of_the_arena(Some(arena));
        lion.step(&west, &ground, 28_900.0);
    }
    assert!((lion.centre - (14_450.0 + BODY_HALF)).abs() < 0.01, "held at the plate's west end: {}", lion.centre);

    // Not told an arena — the stage over, the bird gone from the run, the
    // same ground and the same keys: the walk goes over the plate's end,
    // which is the level's own ground doing what it does everywhere else.
    let mut lion = Lion::new(14_900.0, 339.0, Tunables::default());
    for _ in 0..120 {
        lion.tell_of_the_arena(None);
        lion.step(&east, &ground, 28_900.0);
    }
    assert!(lion.centre > 14_950.0 - BODY_HALF + 50.0, "no arena, no limit: {}", lion.centre);
}

/// A BLOW A RIDE PAYS IS BLINKED LIKE ANY OTHER BLOW (the user,
/// 2026-12-08, flying RAN.01: "lion in baloon blinking for some reason in
/// intervals i should only when get demage" and, one word later,
/// "blinking on hit not works"). The first sentence complained about a
/// blow he could not see AS a blow; what was written then took the blink
/// off every blow a ride paid, and that is the second. One law answers
/// both, and it is the order `hit_in_the_air` keeps for the window and the
/// sound: a meet the window keeps off pays nothing and writes nothing at
/// all, and a meet that pays writes the blink for the window it armed —
/// the same length, the same phase, as a blow he pays standing on his own
/// feet (§the one window, 2026-11-30), and out of the same number
/// (`Lion::pay_a_blow`). The picture it hides is the whole ride, because
/// `present::lion_sheet` draws the balloon and the lion in it as one
/// frame; that IS the body his body is in.
#[test]
fn a_blow_the_balloon_pays_is_blinked_like_any_other_blow() {
    let kit = ran_chain_running();
    let mut lion = Lion::new(2_000.0, 200.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    assert!(lion.hit_in_the_air(lion.centre + 30.0, 33.0, 24), "the volcano's authored 33 lands on the balloon");
    assert!(lion.energy() < lion.props.energy_at_start, "the one health paid it");
    assert!(
        (lion.energy() - (lion.props.energy_at_start - 33.0)).abs() < 0.01,
        "at the record's own price, not a scaled one"
    );
    assert!(lion.blinking(), "…and the blow he paid is shown");

    // A body that takes nothing is not a blow at all: the window is not
    // spent either, so the next real meet lands — and nothing lights a
    // blink in between. That is the "for some reason in intervals" of the
    // first sentence: no line in the log, no blink on the screen.
    let mut again = Lion::new(2_000.0, 200.0, Tunables::default());
    again.open_ride_in_air(&kit, None, &[]);
    assert!(!again.hit_in_the_air(again.centre + 30.0, 0.0, 24), "nothing to pay is not a blow");
    assert!(!again.blinking(), "and a meet that paid nothing is not blinked");
    assert!(again.hit_in_the_air(again.centre + 30.0, 33.0, 24), "…and the window was not spent on it");
    assert!(again.blinking(), "this one is");

    // The blink and the immunity are one length, on the ride as on foot:
    // the window is what keeps the next meet off, and the blink is the
    // player seeing that window run.
    let mut same = Lion::new(2_000.0, 200.0, Tunables::default());
    same.open_ride_in_air(&kit, None, &[]);
    assert!(same.hit_in_the_air(same.centre + 30.0, 20.0, 24), "a bird's authored 20 lands");
    let flat = Terrain::from_polylines(&[vec![pt(0, 400), pt(4_000, 400)]], 500.0);
    let mut ticks = 0;
    while same.blinking() {
        same.step(&StepInput::default(), &flat, 4_000.0);
        ticks += 1;
    }
    assert!(ticks >= same.props.hit_grace_ticks as usize - 2, "the blink runs the whole grace it armed: {ticks} ticks");
    assert!(!same.in_hit_window(), "and the immunity ends with the blink, not before");

    // On foot, where he pays himself, nothing about the blink changes.
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2_000, 600)]], 700.0);
    let mut on_foot = Lion::new(300.0, 600.0, Tunables::default());
    for _ in 0..5 {
        on_foot.step(&StepInput::default(), &ground, 2_000.0);
    }
    assert!(on_foot.hit_from(340.0, 10.0, 24), "a blow he pays himself");
    assert!(on_foot.blinking(), "…blinks");
}

/// THE BELT IS SHOWN THE HEALTH THE RUN IS ACTUALLY LOSING (the user,
/// 2026-12-07, flying RAN.01: "taking damage seems not works or hud lion
/// head to show health not works" — measured then, the head read his own
/// energy while the run was spending a balloon's, and never moved). What
/// closed that gap is not a second reading: since the word of 2026-12-11
/// ("balloon shell and lion shouldnt have separated hp") there is one
/// health, so the belt and the run cannot disagree, in the sky or on the
/// ground. `Lion::health_at_stake` is still the one place the interface
/// is given its numbers, and it is still a PAIR with its full, because
/// the meter is a share of a full and the full is a tunable a scenario
/// may move (`--energy`). What the pair used to choose between — the
/// shell's 1 357 at this level, nine steps of 11.1% on a ten-frame head,
/// one bird's 20 at 1.47% of it — is cited at `config/levels.ron` and
/// docs/JOURNAL.md, not kept.
#[test]
fn the_meter_is_shown_the_health_the_run_is_actually_losing() {
    let kit = ran_chain_running();
    let props = Tunables::default();
    let mut lion = Lion::new(40.0, 200.0, props);
    assert_eq!(
        lion.health_at_stake(),
        (props.energy_at_start, props.energy_at_start),
        "on foot it is his own energy, against the full its own level states"
    );
    lion.open_ride_in_air(&kit, None, &[]);
    assert_eq!(
        lion.health_at_stake(),
        (props.energy_at_start, props.energy_at_start),
        "on a ride it is the same number, against the same full — there is no other"
    );
    assert!(lion.hit_in_the_air(lion.centre + 30.0, 33.0, 24), "a volcano class's authored 33 lands on the balloon");
    let (shown, full) = lion.health_at_stake();
    assert!(
        (shown - (props.energy_at_start - 33.0)).abs() < 0.01,
        "and the number the belt is given moved with the blow: {shown}"
    );
    assert_eq!(full, props.energy_at_start, "…measured against its own full, and it is one full");
}

/// A run spent out in the sky is a spent life, and the level's driven ride
/// RE-OPENS at the spot he marked when the deflation's rows run out (the
/// user, 2026-12-07; what the recordings show of this level — §Q2). The
/// body half: `respawn` keeps the ride's records for exactly that; the
/// `combat`/`lose_a_life` half runs the same path at the game level.
#[test]
fn the_driven_ride_reopens_at_the_spot_he_marked() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let mut lion = Lion::new(40.0, 200.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..60 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(lion.hit_in_the_air(lion.centre + 30.0, 100.0, 24), "one cloud's authored 100 empties it");
    assert!(lion.out_of_energy());
    lion.respawn(40.0, 200.0);
    lion.restore_energy();
    assert!(!lion.riding(), "the deflation runs on the ground first");
    lion.start_deflating(60);
    for _ in 0..70 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(lion.riding() && matches!(lion.action(), Action::BalloonFly), "the sky takes him again");
    assert!(
        (lion.energy() - lion.props.energy_at_start).abs() < 0.01,
        "and the next life starts at its full: {}",
        lion.energy()
    );
    for _ in 0..120 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!((lion.speed_across - 90.0).abs() < 0.01, "driven again");
}

/// THE SKY IS OWED BACK AT THE OTHER END OF THE CUT TOO (the user,
/// 2026-12-07, at stage one of the sky: "after death lion is not in
/// baloon"). `A_DEAD(33)=|K_ANY` is the state's own second way out, and a
/// player who is still holding up or down when the screen goes black
/// answers it without meaning to. Measured on the level, 2026-12-07: every
/// scripted route — which touches no key while the cut runs — re-opened the
/// ride, and the one played run that did re-opened nothing; the law held
/// only for the runs that never answered the record's own exit.
#[test]
fn a_cut_skipped_with_a_key_still_ends_in_the_sky() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let mut lion = Lion::new(40.0, 200.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..60 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(lion.hit_in_the_air(lion.centre + 30.0, 100.0, 24), "the run is spent");
    lion.respawn(40.0, 200.0);
    lion.restore_energy();
    assert!(!lion.riding(), "the cut runs on the ground first");
    lion.start_deflating(60);
    lion.skip_deflation();
    for _ in 0..10 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(
        lion.riding() && matches!(lion.action(), Action::BalloonFly),
        "the key is the record's own way out of the cut, not a way out of the sky"
    );
    assert!(
        (lion.energy() - lion.props.energy_at_start).abs() < 0.01,
        "and the next life starts at its full: {}",
        lion.energy()
    );
}

/// The third exit of the same cut: a level whose records carry no death
/// rows at all (`start_deflating` asked with no ticks) spends the life and
/// asks the next one to run at once — the driven ride included, for the
/// same reason as the other two ends.
#[test]
fn a_life_with_no_rows_to_deflate_gives_the_sky_back_at_once() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let mut lion = Lion::new(40.0, 200.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..60 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(lion.hit_in_the_air(lion.centre + 30.0, 100.0, 24), "the run is spent");
    lion.respawn(40.0, 200.0);
    lion.restore_energy();
    lion.start_deflating(0);
    for _ in 0..10 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(lion.riding(), "no rows to run is not a life spent on foot");
}

/// One whole ride, walked and not argued with: the ask, the walk, the
/// boarding, the flight, the popped balloon's word, the set-down, back to
/// the stand. Every phase's own numbers are pinned by
/// `the_ride_runs_the_chain_his_own_states_author`; these two pins need to
/// be STANDING where a chain ends, so this only walks one.
fn run_one_ride(
    lion: &mut Lion,
    kit: &BalloonRide,
    ground: &Terrain,
    mount: (f32, f32, f32, f32),
    roof: &[(f32, f32, f32)],
) {
    assert!(lion.call_balloon(kit, mount, roof), "the stand answers the meet signal");
    let mut flown = false;
    for _ in 0..9000 {
        lion.step(&StepInput::default(), ground, 2000.0);
        if flown && !lion.riding() {
            return;
        }
        if matches!(lion.action(), Action::BalloonFly) && !flown {
            // What a popped balloon's `A_DEAD` row asks the chain.
            lion.balloon_signal("K_GEN2");
            flown = true;
        }
    }
    panic!("the chain never came back to the stand");
}

/// THE RIDE IS A CYCLE, NOT A RUN. `[A_STAY]` answers `A_MA_KORONE(1)=K_GEN1`
/// with no gate and no counter, `[A_LADOW]`'s ONE transition is
/// `A_STAY(1)=AC_BREAK_NEXT` — the set-down hands him back to the stand that
/// opened the chain — and `combat::answer_the_crowns` asks that meet on every
/// tick the boxes meet. Nothing in `LEW.RAN` spends a balloon or a chain:
/// looked for on the raw text on 2026-12-07 (the film reading,
/// docs/roadmap/v0.3-0.9.md §ON FILM, RAN.01, Q2), no word
/// in his thirty states does; the transition the first reading of this plan
/// hoped for, `[A_LADOW] → A_GO_BALON(1)=K_GEN3`, is not in the record
/// either, and is cited rather than kept. So the same mount, the one
/// placement the level wrote, is walked to and boarded a second time, and the
/// picture of it comes back into the world at the set-down.
#[test]
fn the_stand_the_set_down_hands_back_opens_the_chain_again() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
    let mut lion = Lion::new(100.0, 600.0, Tunables::default());
    for _ in 0..3 {
        lion.step(&StepInput::default(), &ground, 2000.0);
    }
    let mount = (500.0, 200.0, 550.0, 250.0);
    let roof = [(0.0, 2000.0, 100.0)];
    run_one_ride(&mut lion, &kit, &ground, mount, &roof);
    assert!(!lion.riding(), "a ride ended");
    assert!(lion.take_ride_ended(), "its last row puts his balloon back in the world's picture");
    assert!(lion.call_balloon(&kit, mount, &roof), "and the same stand answers the meet again");
    assert!(matches!(lion.action(), Action::BalloonWear), "the same chain runs a second time");
    for _ in 0..700 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        if matches!(lion.action(), Action::BalloonBoard) {
            break;
        }
    }
    assert!(matches!(lion.action(), Action::BalloonBoard), "the same balloon is walked to again");
    for _ in 0..300 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        if matches!(lion.action(), Action::BalloonFly) {
            break;
        }
    }
    assert!(matches!(lion.action(), Action::BalloonFly), "and the cycle flies again");
}

/// A ride that ends in the fall, not on the ground, still gives the
/// level its balloon back: the spawn raises the same word the set-down
/// does, so a level with one mount is not left without one.
#[test]
fn a_ride_broken_by_a_fall_gives_the_balloon_back_to_the_world() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
    let mut lion = Lion::new(100.0, 600.0, Tunables::default());
    for _ in 0..3 {
        lion.step(&StepInput::default(), &ground, 2000.0);
    }
    let mount = (500.0, 200.0, 550.0, 250.0);
    let roof = [(0.0, 2000.0, 100.0)];
    assert!(lion.call_balloon(&kit, mount, &roof));
    // Walked to it and aboard: the ride carries him, no key asked.
    for _ in 0..1000 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        if matches!(lion.action(), Action::BalloonFly) {
            break;
        }
    }
    assert!(matches!(lion.action(), Action::BalloonFly), "aboard");
    assert!(!lion.grounded(), "the ride, not the ground, holds him");
    lion.respawn(100.0, 600.0);
    assert!(lion.take_ride_ended(), "the spawn puts his balloon back");
    assert!(!lion.riding(), "and the ride went with the fall");
    let mut settled = 0;
    while !lion.grounded() && settled < 300 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        settled += 1;
    }
    assert!(lion.grounded(), "the spawn stands him up");
    assert!(lion.call_balloon(&kit, mount, &roof), "the chain is open to him again");
}

/// The walk has no air form: losing the ground un-authorizes the chain.
/// Nothing is spent by it — the chain has no spent-state in the records —
/// so the same mount is walked to again.
#[test]
fn a_walk_to_the_balloon_that_loses_the_ground_gives_the_chain_back() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(300, 600)], vec![pt(0, 650), pt(2000, 650)]], 700.0);
    let mut lion = Lion::new(100.0, 600.0, Tunables::default());
    for _ in 0..3 {
        lion.step(&StepInput::default(), &ground, 2000.0);
    }
    let mount = (900.0, 200.0, 950.0, 250.0);
    let roof = [(0.0, 2000.0, 100.0)];
    assert!(lion.call_balloon(&kit, mount, &roof));
    for _ in 0..400 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        if !lion.riding() {
            break;
        }
    }
    assert!(!lion.riding(), "the walk walked off the shelf and the chain ended with it");
    let mut settled = 0;
    while !lion.grounded() && settled < 300 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        settled += 1;
    }
    assert!(lion.grounded(), "the lower shelf catches him");
    assert!(lion.call_balloon(&kit, mount, &roof), "the stand answers the ask again");
}
