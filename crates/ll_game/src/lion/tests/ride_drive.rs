//! Riding: the chain his own states author, the keys and their caps,
//! the level's sky above and lava below, and handing the drive back.

use super::*;

/// The wait RAN.01's own flight writes, run by the game as the record
/// writes it, at the shipped bundle's own numbers and art. THE FIRST
/// THING THE RECORD SAID and this engine had not run: after nine seconds
/// of nothing at the controls the flight's `AC_TIME` edge opens
/// `[A_BORING]`, and the wait walks its states while the BODY keeps
/// flying — a ride the level drives stays driven through it. The first
/// wait a ride opens is the record's `K_GEN2` branch, `[A_BORING2]` on
/// `uj06`, the animation the word of 2026-12-11 named; a held direction
/// key ends it at that very tick into the state the record's key word
/// names. The second wait is the `K_GEN1` branch, and its states honour
/// keys exactly where they write them: `[A_BOR_1]` writes no word for
/// any key, so nothing interrupts it; `[A_BOR_HUS]` writes `|K_ANY`
/// into `[A_BOR_END]`, so a key there puts the wait away instead of
/// cutting it; and `[A_BOR_END]` runs its rows out back to the flight.
#[test]
fn the_ride_that_answers_no_keys_walks_its_levels_own_idle_chain() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let kit = load_balloon_ride(&manifest.animations).expect("RAN's chain is read from the shipped bundle");
    let bored = kit.bored.clone().expect("the wait read from the shipped bundle");
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let roof = [(20.0, 28820.0, 100.0)];
    let mut lion = Lion::new(40.0, 225.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &roof);
    let state_of = |lion: &Lion| -> Option<String> {
        match lion.ride_bored? {
            Bored::Entering { .. } => Some(bored.entry.state.clone()),
            Bored::Waiting { branch, at, .. } => Some(bored.branches[branch][at].state.clone()),
        }
    };
    let quiet = StepInput::default();
    // Nine seconds is the wait, to within a rounding of the fixed step:
    // `RIDE_IDLE_WAIT_SECONDS` at `PHYS_DT`, nothing more and nothing less.
    for _ in 0..((RIDE_IDLE_WAIT_SECONDS / PHYS_DT) as i64 - 1) {
        lion.step(&quiet, &ground, 29100.0);
        assert!(lion.ride_bored.is_none(), "the wait opens no earlier than the engine states");
    }
    let mut opened = false;
    for _ in 0..5 {
        lion.step(&quiet, &ground, 29100.0);
        if state_of(&lion).as_deref() == Some("A_BORING") {
            opened = true;
            break;
        }
    }
    assert!(opened, "the flight's AC_TIME edge opens at the wait the engine states");
    assert!(matches!(lion.action(), Action::BalloonFly), "the body is still flying while the wait runs");
    // A ride the LEVEL drove stays driven through it: the balloon keeps
    // going east while the picture idles.
    let at_open = lion.centre;
    for _ in 0..60 {
        lion.step(&quiet, &ground, 29100.0);
    }
    assert!(lion.centre > at_open, "the level's drive is kept: {} then {}", at_open, lion.centre);
    // The first wait is the record's `K_GEN2` branch — `uj06`.
    let mut seen = vec!["A_BORING".to_string()];
    for _ in 0..300 {
        lion.step(&quiet, &ground, 29100.0);
        if let Some(now) = state_of(&lion)
            && now != seen[seen.len() - 1]
        {
            seen.push(now);
            break;
        }
    }
    assert_eq!(seen, ["A_BORING", "A_BORING2"], "the first wait a ride opens is the `uj06` one the word named");
    assert_eq!(lion.running_sheet(), Some("uj06"), "and it is THAT state's art that draws");
    // A held direction key ends it at that tick, into the ride state the
    // record's key word names — `[A_BORING2]` writes `A_UP_WUL(1)=K_UP`.
    let up = StepInput { up: true, ..StepInput::default() };
    lion.step(&up, &ground, 29100.0);
    assert!(lion.ride_bored.is_none(), "the key answers where the state writes a key");
    assert_eq!(lion.running_sheet(), Some("uj01"), "and the very state its edge names runs");
    // The second wait, from a fresh nine seconds, is the other branch —
    // `uj07` — and its states honour keys only where they write them.
    for _ in 0..((RIDE_IDLE_WAIT_SECONDS / PHYS_DT) as i64 + 5) {
        lion.step(&quiet, &ground, 29100.0);
        if lion.ride_bored.is_some() {
            break;
        }
    }
    let mut seen2 = vec![state_of(&lion).expect("the second wait opens")];
    let advance = |lion: &mut Lion, seen: &mut Vec<String>, cap: i64| {
        for _ in 0..cap {
            lion.step(&quiet, &ground, 29100.0);
            if let Some(now) = state_of(lion)
                && now != seen[seen.len() - 1]
            {
                seen.push(now);
                return;
            }
        }
        panic!("the wait never moved on from {} in {cap} ticks", seen[seen.len() - 1]);
    };
    advance(&mut lion, &mut seen2, 100);
    assert_eq!(
        seen2,
        ["A_BORING", "A_BORING1"],
        "the second wait is the `uj07` one — the record offers two, the engine takes them in turn"
    );
    assert_eq!(lion.running_sheet(), Some("uj07"), "drawn on its own sheet");
    advance(&mut lion, &mut seen2, 2_000);
    assert_eq!(seen2, ["A_BORING", "A_BORING1", "A_BOR_1"], "`A_BORING1` hands on at its rows' end");
    // `[A_BOR_1]` writes no word for any key — its four and a half
    // seconds run on with a key held, and the record is cited saying so.
    for _ in 0..60 {
        lion.step(&up, &ground, 29100.0);
    }
    assert_eq!(state_of(&lion).as_deref(), Some("A_BOR_1"), "no key interrupts the state that writes no key");
    advance(&mut lion, &mut seen2, 2_000);
    assert_eq!(state_of(&lion).as_deref(), Some("A_BOR_HUS"), "and it hands on to the waving");
    // `A_BOR_HUS(1)=|K_ANY → A_BOR_END`: a key here puts the wait away
    // the way the record animates it, through the putting-away state.
    lion.step(&up, &ground, 29100.0);
    assert_eq!(state_of(&lion).as_deref(), Some("A_BOR_END"), "the key follows the edge as written");
    // `[A_BOR_END]` runs its rows out back to the flight — `AC_BREAK_-
    // NEXT` to `A_FLY_WUL`.
    for _ in 0..700 {
        lion.step(&quiet, &ground, 29100.0);
        if lion.ride_bored.is_none() {
            break;
        }
    }
    assert!(lion.ride_bored.is_none(), "the wait ends at the flight, as the chain ends");
    assert!(matches!(lion.action(), Action::BalloonFly), "and the ride goes on flying");
}

/// And run. One ask — a turned crown, in the real game `answer_the_
/// crowns` — opens the whole chain, and every number that moves him is
/// the state's own: the walk's `G=400,0 T=90`, the flight's `G=0,0`
/// (a balloon holds no fall), the climb's `F=0,1000` under `T=11,90`,
/// the roof at the level's `sufity=` line, the landing word from the
/// popped balloon's own row 6, and the descent's `G=0,200` to the
/// ground — ending, as the chain was read, back at the stand.
#[test]
fn the_ride_runs_the_chain_his_own_states_author() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
    let mut lion = Lion::new(100.0, 600.0, Tunables::default());
    for _ in 0..3 {
        lion.step(&StepInput::default(), &ground, 2000.0);
    }
    assert!(lion.grounded(), "standing on the level's own ground first");
    let mount = (500.0, 200.0, 550.0, 250.0);
    let roof = [(0.0, 2000.0, 100.0)];
    assert!(lion.call_balloon(&kit, mount, &roof), "the ground pose answers the meet signal");
    assert!(matches!(lion.action(), Action::BalloonWear), "the records wear state opens the chain");
    assert!(!lion.call_balloon(&kit, mount, &roof), "one chain at a time");
    // Walked toward the side the balloon is on, at the state's own
    // cap — a held direction key is not what walks him, `G` is.
    for _ in 0..60 {
        lion.step(&StepInput::default(), &ground, 2000.0);
    }
    assert!(matches!(lion.action(), Action::BalloonToBalloon), "the walk goes on");
    assert!(lion.speed_across > 0.0 && lion.speed_across <= 90.0 + 0.01, "his `G`, its `T`: {}", lion.speed_across);
    assert!(matches!(lion.facing, Facing::Right));
    // Arrival: standing in the balloon's column ends the walk — its
    // only named exit — and the still picture of his balloon goes
    // with the boarding word.
    let mut boarded = false;
    for _ in 0..700 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        if lion.take_ride_boarded() {
            boarded = true;
        }
        if matches!(lion.action(), Action::BalloonBoard) {
            break;
        }
    }
    assert!(boarded, "the still balloon is taken out of the world at the boarding");
    // The inflation's rows run out — the hitch first, the 46 rows
    // the record writes second — and he is in the balloon: the body
    // reaches the picture his own record placed there.
    for _ in 0..300 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        if matches!(lion.action(), Action::BalloonFly) {
            break;
        }
    }
    assert!(matches!(lion.action(), Action::BalloonFly), "the boarding chain ends at the one flight");
    assert!((lion.foot_line - 250.0).abs() < 0.01, "aboard at the mount: {}", lion.foot_line);
    // `A_FLY_WUL G=0,0`: no key, no fall, no drift.
    for _ in 0..120 {
        lion.step(&StepInput::default(), &ground, 2000.0);
    }
    assert!((lion.foot_line - 250.0).abs() < 0.01, "the ride holds what the record says it holds");
    // Up held: `A_UP_WUL` — the flight's OWN pairing, not the
    // engine's. Its `T=(·,90)` is the cap of the STATE; a key the player
    // holds rises above it by the named `RIDE_VERTICAL_BOOST_PX` (the
    // twenty-seventh word, below), and the top he can reach is the sky
    // the level frames for its own birds, not the painted roof: `ran.suf`
    // y=100 sits BELOW that edge, so it no longer holds the rider, and he
    // stops at the edge band's line — y=40 at his head, which is the
    // same line every drawn flight line of this level is clamped inside
    // (twenty-eighth word, 2026-12-08, and its own test below).
    let up = StepInput { up: true, ..StepInput::default() };
    for _ in 0..240 {
        lion.step(&up, &ground, 2000.0);
    }
    assert!(
        (lion.foot_line - (40.0 + BODY_TOP)).abs() < 0.01,
        "the sky's own edge is his top now, not the `sufity=` line at y=100: {}",
        lion.foot_line
    );
    // And the two horizontal steerings: the record writes `F=1000,0`
    // with NO sign, so which way he goes is decided by which state the
    // flight's OWN transitions name — `[A_LEFT_WUL]` under `K_BKWD`,
    // `[A_RIGHT_WUL]` under `K_FWD`. The `T=90,1` that state writes is
    // the ride's sideways pace — plus the named `RIDE_FORWARD_BOOST_PX`
    // when the forward key is the PLAYER's held key (2026-12-08: a key
    // that only re-runs the automatic state is worth 0 on screen).
    let left = StepInput { dir: -1, push: -1, ..StepInput::default() };
    let before = lion.centre;
    for _ in 0..60 {
        lion.step(&left, &ground, 2000.0);
    }
    assert!(lion.speed_across < 0.0 && lion.speed_across >= -90.0, "K_BKWD is `[A_LEFT_WUL]`: {}", lion.speed_across);
    assert!(lion.centre < before, "and it walks him back: {} then {}", before, lion.centre);
    let leftmost = lion.centre;
    let right = StepInput { dir: 1, push: 1, ..StepInput::default() };
    for _ in 0..120 {
        lion.step(&right, &ground, 2000.0);
    }
    assert!(
        lion.speed_across > 0.0 && lion.speed_across <= 180.0,
        "K_FWD is `[A_RIGHT_WUL]` under its `T` plus the named forward boost: {}",
        lion.speed_across
    );
    assert!(lion.centre > leftmost, "and it walks him forward: {} then {}", leftmost, lion.centre);
    // The way out is the popped balloon's word alone. A word the
    // flight names nothing for answers nothing; the word its
    // `K_GEN2` row names latches and lands him.
    lion.balloon_signal("K_GEN9");
    lion.step(&StepInput::default(), &ground, 2000.0);
    assert!(matches!(lion.action(), Action::BalloonFly), "a word the chain asks nothing for changes nothing");
    lion.balloon_signal("K_GEN2");
    lion.step(&StepInput::default(), &ground, 2000.0);
    assert!(matches!(lion.action(), Action::BalloonLand), "the word latches — `(1)=K_GEN2` re-asks it");
    let mut fell = 0;
    while !matches!(lion.action(), Action::BalloonSetDown) && fell < 2000 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        fell += 1;
    }
    assert!(matches!(lion.action(), Action::BalloonSetDown), "his `G=0,200` to the ground, then `[A_LADOW]`");
    assert!((lion.foot_line - 600.0).abs() < 0.01, "and the ground answers: {}", lion.foot_line);
    for _ in 0..60 {
        lion.step(&StepInput::default(), &ground, 2000.0);
    }
    assert!(!lion.riding(), "the chain ends at the stand that opened it");
    assert!(matches!(lion.action(), Action::Idle));
}

/// STAGE ONE OF THE SKY (the user, 2026-12-07): the level opens ON the
/// balloon, and the balloon drives itself — no forward key is held.
/// Every number is still the record's: the drive is `[A_RIGHT_WUL]`'s
/// `F=1000,0` under its own `T=90`, the climb is `[A_UP_WUL]`'s, the
/// roof is the level's `sufity=` line; what the stage rule adds is WHO
/// raises the forward word (the engine). The left/right keys belong to
/// the player — same day, a later word, and the test below carries that
/// reading.
#[test]
fn the_level_opens_on_the_balloon_and_the_balloon_drives_itself() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let mut lion = Lion::new(40.0, 200.0, Tunables::default());
    let roof = [(20.0, 28820.0, 100.0)];
    lion.open_ride_in_air(&kit, None, &roof);
    assert!(lion.riding(), "the level begins on his own balloon, not on his feet");
    assert!(lion.take_ride_boarded(), "his balloon is HIS art from the first tick");
    // Nothing held: the drive gathers to `[A_RIGHT_WUL]`'s own cap.
    for _ in 0..120 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!((lion.speed_across - 90.0).abs() < 0.01, "the record's `T=90`, driven: {}", lion.speed_across);
    let before = lion.centre;
    for _ in 0..120 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(lion.centre > before + 80.0, "forward without a key: {} -> {}", before, lion.centre);
    // THE HORIZONTAL KEYS ARE THE PLAYER'S (the user, 2026-12-07:
    // "make possible to move baloon in all direction during camera
    // move"). CITED, NOT DROPPED: this test's first form held that no
    // key could brake the drive — the stage rule that gave the player
    // one axis and the level the other — and that is superseded: the
    // forward pace is the VIEW's to keep now (`follow::RIDE_CARRY_VIEW`
    // and `Lion::ride_drive`), so a backward key answers the record's
    // own `[A_LEFT_WUL]` under that state's own `T=90` and turns him.
    let back = StepInput { dir: -1, push: -1, ..StepInput::default() };
    for _ in 0..120 {
        lion.step(&back, &ground, 29100.0);
    }
    assert!(
        (lion.speed_across + 90.0).abs() < 0.01,
        "a backward key is `[A_LEFT_WUL]`'s own cap: {}",
        lion.speed_across
    );
    // Up is all the player has, and it is the record's up: the climb
    // runs `[A_UP_WUL]`. Its top is the sky the level frames for its own
    // birds, not the painted roof below it (twenty-eighth word,
    // 2026-12-08, and its own test below) — while the drive keeps its
    // line, one axis each.
    let up = StepInput { up: true, ..StepInput::default() };
    for _ in 0..240 {
        lion.step(&up, &ground, 29100.0);
    }
    assert!(lion.foot_line < 200.0, "held UP is `[A_UP_WUL]`: foot {}", lion.foot_line);
    assert!(
        (lion.foot_line - (40.0 + BODY_TOP)).abs() < 0.01,
        "the edge band's line is his top now: foot {}",
        lion.foot_line
    );
    assert!((lion.speed_across - 90.0).abs() < 0.01, "and the drive does not stall on a climb: {}", lion.speed_across);
}

/// A HELD UP OR DOWN KEY IS WORTH MORE THAN THE STATE IT RE-RUNS (the
/// user, 2026-12-08, at the same sky: "should be possible to faster move
/// up and down"). The steer states read `F=(0,1000)` under `T=(·,90)`,
/// which their own push reaches in a tenth of a second — so on that axis
/// the key owned nothing but the 90 px/s wall, and the word refused it.
/// The answer is this engine's own forward-boost law, mirrored, and asked
/// the same way: the named `lion::RIDE_VERTICAL_BOOST_PX` is what a PLAYER-held
/// key pays, and the state's `T` stays the cap of the state — which is
/// what the first half of this test asks, with the property at 0.
#[test]
fn a_held_up_or_down_key_rises_above_the_cap_of_the_state_it_re_runs() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let up = StepInput { up: true, ..StepInput::default() };
    let down = StepInput { down: true, ..StepInput::default() };

    // The record's number, with the property turned off: `[A_UP_WUL]`'s
    // own `T=(·,90)`, and the same state's other half downward.
    let plain = Tunables { ride_vertical_boost_px: 0.0, ..Tunables::default() };
    let mut lion = Lion::new(2_000.0, 200.0, plain);
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..60 {
        lion.step(&up, &ground, 29_100.0);
    }
    assert!((lion.speed_down + 90.0).abs() < 0.01, "the state's own cap, unboosted: {}", lion.speed_down);
    for _ in 0..120 {
        lion.step(&down, &ground, 29_100.0);
    }
    assert!((lion.speed_down - 90.0).abs() < 0.01, "…and its other half: {}", lion.speed_down);

    // The shipped number, the same key held: 90 plus the named boost on
    // both halves, and nothing else about the ride moved.
    let props = Tunables::default();
    let mut lion = Lion::new(2_000.0, 200.0, props);
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..60 {
        lion.step(&up, &ground, 29_100.0);
    }
    assert!(
        (lion.speed_down + 90.0 + props.ride_vertical_boost_px).abs() < 0.01,
        "a held UP is the state's cap and the boost it is given: {}",
        lion.speed_down
    );
    for _ in 0..120 {
        lion.step(&down, &ground, 29_100.0);
    }
    assert!(
        (lion.speed_down - 90.0 - props.ride_vertical_boost_px).abs() < 0.01,
        "…and a held DOWN: {}",
        lion.speed_down
    );
    // Nothing held: the ride keeps the record's other laws — its drive at
    // `[A_RIGHT_WUL]`'s own cap and no vertical word at all, boosted or
    // not. (`A_FLY_WUL G=0,0`.)
    let mut lion = Lion::new(2_000.0, 200.0, props);
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..120 {
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert!((lion.speed_down - 0.0).abs() < 0.01, "no key, no rise: {}", lion.speed_down);
    assert!((lion.speed_across - 90.0).abs() < 0.01, "the drive is its own: {}", lion.speed_across);
}

/// THE RIDER IS HELD TO THE SKY THE LEVEL FRAMES FOR ITS OWN BIRDS (the
/// same day, the twenty-eighth word: "mayby it is possible to fly higher
/// and extend up spawn area of birds?"). The height the answer names is
/// not invented: every drawn flight line of every level is already clamped
/// inside the picture less `creatures::FLOCK_EDGE_BUFFER_PX` (`Creature::band_for_-
/// line`), so the flock's spawn area always reached this sky and only the
/// rider could not. CITED, NOT DROPPED: RAN.01's `ran.suf` writes
/// `20,100,28800` — a ceiling at y=100, BELOW that edge. It stands as
/// paint, and it stands as a ceiling wherever it is the HIGHER of the two
/// lines, which the second half of this test asks with a roof the level
/// wrote above the edge.
#[test]
fn the_ride_is_ceiled_by_the_sky_edge_when_the_levels_roof_sits_below_it() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let props = Tunables::default();
    let sky = props.flock_edge_buffer_px;
    let up = StepInput { up: true, ..StepInput::default() };

    // The authored roof, exactly as the census reads it, and the rider
    // climbs through it to the edge band: y=100 at the painted line, y=40
    // at the sky's own, and his body's top is what either one holds.
    let roof = [(20.0, 28_820.0, 100.0)];
    let mut lion = Lion::new(2_000.0, 200.0, props);
    lion.open_ride_in_air(&kit, None, &roof);
    for _ in 0..240 {
        lion.step(&up, &ground, 29_100.0);
    }
    assert!(
        (lion.foot_line - (sky + BODY_TOP)).abs() < 0.01,
        "the edge band's line, not the painted roof below it: {}",
        lion.foot_line
    );
    assert!(lion.speed_down >= 0.0, "…and the ceiling ends the climb, it does not store it: {}", lion.speed_down);

    // And a roof the level wrote ABOVE that edge is moot, not respected:
    // nothing this game frames flies outside the edge band — every drawn
    // flight line of the level is clamped inside it (`Creature::band_for_-
    // line`), and the rider shares that sky. So the edge holds him here
    // too, and the level's line is never asked.
    let high_roof = [(20.0, 28_820.0, sky - 20.0)];
    let mut lion = Lion::new(2_000.0, 200.0, props);
    lion.open_ride_in_air(&kit, None, &high_roof);
    for _ in 0..240 {
        lion.step(&up, &ground, 29_100.0);
    }
    assert!(
        (lion.foot_line - (sky + BODY_TOP)).abs() < 0.01,
        "the edge band holds him against a line above it too: {}",
        lion.foot_line
    );
}

/// The hit surface of the ride is the whole balloon with the lion under
/// it, and the price of a blow on it is the one health: the same energy
/// `hit_from` spends, at the flock's authored 20 (the user, 2026-12-07,
/// for the hit surface; 2026-12-11 for the ledger — "balloon shell and
/// lion shouldnt have separated hp"). The window is unchanged: the same
/// grace floor, one law, one number.
#[test]
fn a_blow_on_the_ride_spends_the_one_health_like_a_blow_on_foot() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let mut lion = Lion::new(40.0, 200.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    let energy = lion.energy();
    assert!((lion.energy() - lion.props.energy_at_start).abs() < 0.01, "the run starts at its full");
    for graze in 1..=5 {
        assert!(lion.hit_in_the_air(lion.centre + 30.0, 20.0, 24), "graze {graze} lands");
        assert!(!lion.hit_in_the_air(lion.centre + 30.0, 20.0, 24), "the grace window takes the next");
        for _ in 0..100 {
            lion.step(&StepInput::default(), &ground, 29100.0);
        }
    }
    assert_eq!(lion.energy(), energy - 100.0, "five of the flock's authored 20s came out of his own number");
    assert!(lion.out_of_energy(), "five authored 20s spent the authored 100");
    // And the drive does not stop at a graze: the ride carries him
    // through the hit (no hit pose interrupts the ride — `step_ride`).
    assert!(lion.riding(), "a run spent out is answered by the life law, not by a fall");
}

/// THE BALLOON TAKES ITS HORIZONTAL KEYS, AND THE LEVEL KEEPS THE PACE
/// (the user, 2026-12-07: "change make possible to move baloon in all
/// direction during camera move, other words camera should move forward
/// in own pace and meantime should be possible move baloon independly,
/// and ballon moving shouldnt have influence on camera moving"). Two
/// owners, one law each: the ride answers `K_BKWD` with its record's own
/// `[A_LEFT_WUL]` under that state's own `T=90` — nothing held is still
/// `[A_RIGHT_WUL]`, exactly as the stage's first word asked — and the
/// pace the VIEW runs at is the ride record's own cap, with whether the
/// level is holding the ride. CITED, NOT DROPPED: the first word's
/// "only possible is controlling up and down", which closed these two
/// gates and answered a backward key by having the drive push back.
#[test]
fn the_balloon_takes_its_horizontal_keys_and_the_level_keeps_the_pace() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let run = |back: i32| -> (f32, f32) {
        let mut lion = Lion::new(2_000.0, 200.0, Tunables::default());
        lion.open_ride_in_air(&kit, None, &[]);
        let input = StepInput { dir: back, push: back, ..StepInput::default() };
        for _ in 0..60 {
            lion.step(&input, &ground, 29100.0);
        }
        (lion.centre, lion.speed_across)
    };
    let (flew_on, on_pace) = run(0);
    let (came_back, back_pace) = run(-1);
    let (went_on, forward_pace) = run(1);
    assert!(on_pace > 80.0, "nothing held is still the record's own drive: {on_pace}");
    assert!(back_pace < -80.0, "a backward key is the record's own `[A_LEFT_WUL]`: {back_pace}");
    assert!(came_back < flew_on - 40.0, "and the key moves him for real: {came_back} against {flew_on}");
    // A HELD FORWARD KEY IS WORTH MORE THAN THE DRIVE. The record caps
    // its forward state at the same pace the view runs at, so the key
    // alone would gain 0 px — the balloon only "pushed by the moving edge
    // of screen" (the user, 2026-12-08). The named `RIDE_FORWARD_BOOST_PX`
    // is what answers the key: capped at the record's 90 plus its 90.
    assert!((forward_pace - 180.0).abs() < 1.0, "the forward key rides the drive plus the named boost: {forward_pace}");
    assert!(went_on > flew_on + 30.0, "and it moves him for real: {went_on} against {flew_on}");

    // The pace the level's view runs at, and who is holding the ride.
    let mut lion = Lion::new(2_000.0, 200.0, Tunables::default());
    assert_eq!(lion.ride_drive(), None, "on foot the view has no pace of its own");
    lion.open_ride_in_air(&kit, None, &[]);
    assert_eq!(
        lion.ride_drive(),
        Some((90.0, Some(lion.props.ride_carry_view))),
        "the record's own `T=90`, and the drive has not moved him yet — the level holds the ride, at the balloon's carry share of the picture"
    );
    let forward = StepInput { dir: 1, push: 1, ..StepInput::default() };
    for _ in 0..60 {
        lion.step(&forward, &ground, 29100.0);
    }
    // A forward key is the player moving against the view, not the view
    // changing pace: the drive stays the record's own `T=90`.
    assert_eq!(
        lion.ride_drive(),
        Some((90.0, None)),
        "the drive runs: the view keeps that pace whatever he does, and stands him nowhere"
    );
    // A ride a CROWN called is the player's, start to finish: the view
    // follows him and has no pace of its own.
    let mut called = Lion::new(2_000.0, 600.0, Tunables::default());
    for _ in 0..5 {
        called.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(called.grounded(), "he stands on the level's ground to be asked");
    let walked = called.call_balloon(&kit, (2_060.0, 480.0, 2_100.0, 590.0), &[]);
    assert!(walked, "the turned crown calls his balloon");
    for _ in 0..300 {
        called.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(called.riding(), "and he is in the chain: {}", called.ride.is_some());
    assert!(!called.ride_driven(), "a crown's ride is not the level's drive");
    assert_eq!(called.ride_drive(), None, "…and the view keeps no pace for it");
}

/// THE ARENA TAKES THE RIDE TO THE BEGINNING OF ITS OWN GROUND, AND THE
/// SET-DOWN STAYS THERE (the user, 2026-12-08, at RAN.01: "before boss
/// fight when lion go out from baloon it doing it in wrong place should
/// at begining of platfrom", and "with no possibility of go back"). The
/// numbers are the level's: `ran.blk` lays the walking ground its own
/// bird waits on as one polyline from x=14 450 to x=14 950 at y=339, and
/// its two barrier records stand ON that plate at x=14 500 and x=14 742 —
/// which is what the sixteenth word refused ("bushes should be
/// penetrable"), and those two faces are therefore not built at all
/// (`Terrain::take_walls_inside_arenas`). So the beginning of the plate is
/// the plate: its west end with a standing body's half, x=14 482, which
/// is the same reading `step_move` uses when it stops a body at a face.
/// The arena's claim is asked of EVERY phase of the ride the
/// level drove, and that is what this test is really about: `[A_RIGHT_WUL]`
/// leaves `T=90` in the balloon's speed when `[A_START_LAD1]` begins, and
/// a body let down at 90 px/s walks 178 px forward before the ground
/// answers — the lion coming out in the middle of the platform, which is
/// the thing the word refused.
/// THE LEVEL HANDS ITS OWN RIDE TO THE PLAYER AT ITS OWN LAVA (the user,
/// 2026-12-08: "before volcanos with lava segment autoscroll level should
/// stop", and after a first reading that stopped only the VIEW's pace and
/// left the balloon driven: "camera still autoscroll on vulcanos with lava
/// segment", and of the same sitting's next words, "should earlier, before
/// checkpoint crown"). RAN.01 hangs its own `KORONA` at x=12 760, 170 px
/// before its first volcano machine and 1 690 px before the arena plate this
/// same level holds the ride at — the west line of the band its burning
/// element fills — and from that crown
/// nothing-held no longer asks the record's forward state: the picture has
/// one thing to follow, the balloon the player is steering. CITED, NOT
/// DROPPED: `[A_RIGHT_WUL]` and its `T=90` are the level's record and run
/// unchanged under a held key, which is worth the drive again
/// (`RIDE_FORWARD_BOOST_PX`), so the band is still crossed at the record's
/// own pace — by the player.
#[test]
fn the_levels_own_lava_hands_its_ride_to_the_player() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 399), pt(28_880, 399)]], 400.0);
    let line = 12_760.0;
    let mut lion = Lion::new(12_500.0, 156.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    let mut driven_past = 0;
    for tick in 0..900 {
        // The caller's half of the law as the frame loop asks it: the line
        // is said every tick, and the level drives the ride up to it —
        // which is why this loop holds nothing at first.
        lion.tell_of_his_free_flight(Some(line), None);
        let was_driven = lion.ride_driven();
        lion.step(&StepInput::default(), &ground, 29_100.0);
        if was_driven && lion.centre >= line {
            // The hand-off is asked at the top of the ride's own state, so
            // it is complete by the NEXT tick: the state's rows carry him
            // the last few px of the level's drive.
            driven_past = tick;
            break;
        }
    }
    assert!(driven_past > 0, "the driven ride reaches the crown the level hung at its band");
    for _ in 0..2 {
        lion.tell_of_his_free_flight(Some(line), None);
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert!(
        !lion.ride_driven() && lion.ride_drive().is_none(),
        "past that crown the ride is the player's and the view keeps no pace of the level's"
    );
    // The record's own key still flies it, at the record's own pace: 2 s of
    // `T=90` is ~180 px.
    let held = StepInput { push: 1, dir: 1, ..StepInput::default() };
    let before = lion.centre;
    for _ in 0..240 {
        lion.step(&held, &ground, 29_100.0);
    }
    assert!(
        lion.centre - before > 150.0,
        "a held forward key is still worth the drive across the band: {} px in 2 s",
        lion.centre - before
    );
}

/// THE LEVEL TAKES ITS DRIVE BACK AT THE CROWN IT HANGS PAST ITS LAVA
/// (the user, 2026-12-08: "next auto camera move should back after end of
/// vulcanos with lava (vulcanos after boss fight)", then at the picture of
/// that band's last volcano still on the screen: "in that point camera
/// sould stop moving automaticly", then its landmark: "precisly after
/// first crown checkpoint after vulcans auto scroll should back"). The two
/// lines are RAN.01's own crowns, one at each end of the ground its volcano
/// class stands on — x=12 760, 170 px before its first machine, and
/// x=16 100, 165 px past its last — and the ride is the player's only BETWEEN
/// them (`world::level_records::the_lava_bands_two_lines` reads both, and
/// `world::level_records::tests::the_volcano_band_is_fenced_by_the_crowns_at_its_ends`
/// pins those two numbers off the shipped bundle). CITED,
/// NOT DROPPED: this engine first read the FIRST of those three words as
/// the band's own last column, x=15 575, which left the view running the
/// level's pace with a volcano still on the screen — the same ask, now
/// answered at the landmark the level itself placed past the volcanoes.
/// The two words that ENDED the drive ("before volcanos with lava segment
/// autoscroll level should stop", "since achive stage with volcanos
/// throving lava auto camera move should be stopped and camera should
/// follow controled baloon") both stand unchanged, and the test above is
/// that band's near end.
#[test]
fn the_level_takes_its_drive_back_at_the_crown_past_its_own_lava() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 399), pt(28_880, 399)]], 400.0);
    let (from, until) = (12_760.0, 16_100.0);
    let mut lion = Lion::new(15_400.0, 156.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..10 {
        // The caller's half, as the frame loop asks it: both ends, every tick.
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert!(lion.centre < until, "…and he is still inside the level's own band: {}", lion.centre);
    assert!(
        !lion.ride_driven() && lion.ride_drive().is_none(),
        "between the two ends of its lava the level keeps no pace: the ride is the player's"
    );
    // Past the last column: the same ride, driven by its own record again.
    let held = StepInput { push: 1, dir: 1, ..StepInput::default() };
    for _ in 0..600 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&held, &ground, 29_100.0);
        if lion.centre >= until {
            break;
        }
    }
    assert!(lion.centre >= until, "the player's own key carries him past the level's last lava column");
    for _ in 0..2 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert!(lion.ride_driven(), "past its own lava the level drives this ride again");
    assert_eq!(
        lion.ride_drive().map(|(pace, _)| pace),
        Some(90.0),
        "…at `[A_RIGHT_WUL]`'s own cap, which is the pace the view runs at"
    );
}

/// NOTHING HELD IN A SKY THE LEVEL IS NOT DRIVING STANDS THE BALLOON (the
/// user, 2026-12-08, at the picture of RAN.01's volcano band — after this
/// engine had ended the level's drive there: "still camera auto scrolling
/// after reach vulcanos with lava"). Ending the drive was not enough: the
/// flight state `[A_FLY_WUL]` carries `cap=(90,90)` under `F=(0,0)` and
/// `G=0,0`, so the balloon kept the drift the drive had given it and sailed
/// east at the level's own 90 px/s, and the view that follows the balloon
/// ran at that pace with nothing touched at the controls — the picture did
/// not change at the line at all. Playability outranks the record's letter
/// here (AGENTS.md, Invariants): no key, no motion. CITED, NOT DROPPED:
/// `G=0,0` still carries every ride the LEVEL drives — west of the band
/// below, and an arena bringing its ride to the ground its own bird waits
/// on, `the_arena_takes_the_ride_to_the_beginning_of_its_own_ground` — and
/// it stands in the sense the record writes it, on every sky: nothing in this
/// engine makes an unheld balloon fall or sink. What is taken is the SPEED a
/// released key left behind, which is the next word of the same ask (the
/// user, 2026-12-09: "i meaning when i stop pressing key baloon moves up and
/// down after press") — that too is the flight state's `cap=(90,90)` under
/// `F=(0,0)` `G=0,0` keeping what a state was once given, and the answer is
/// asked AXIS BY AXIS, of that axis's own keys, because a held forward key
/// that leaves a vertical speed behind is the same hole as a held UP that
/// leaves a forward one.
#[test]
fn the_ride_no_key_holds_in_its_levels_own_sky_stands_in_the_sky() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 399), pt(28_880, 399)]], 400.0);
    let (from, until) = (12_760.0, 16_100.0);
    let mut lion = Lion::new(12_400.0, 156.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    // West of the band the level drives, and the balloon carries its pace.
    for _ in 0..120 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    let driven = lion.speed_across;
    assert!(driven > 89.0, "at `[A_RIGHT_WUL]`'s own cap: {driven}");
    assert!(lion.centre < from, "…and it has not reached the level's own line yet: {}", lion.centre);
    // Into the band: the drive ends at its west line and the drift with it.
    for _ in 0..900 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
        if lion.centre >= from {
            break;
        }
    }
    assert!(lion.centre >= from, "the driven ride reaches the line the drive ends at: {}", lion.centre);
    for _ in 0..60 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert_eq!(lion.speed_across, 0.0, "a ride no key holds in that sky stands still");
    let stood = lion.centre;
    assert!(stood > from && stood < until, "…standing inside the band, at x={stood}");
    for _ in 0..120 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert_eq!(lion.centre, stood, "…and it stays standing: nothing left in that sky runs the picture");
    // His own key starts it again, and runs it at his own cap — the state's
    // plus the named boost, not the level's pace (`RIDE_FORWARD_BOOST_PX`).
    let held = StepInput { push: 1, dir: 1, ..StepInput::default() };
    for _ in 0..180 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&held, &ground, 29_100.0);
    }
    assert!(lion.centre > stood + 150.0, "the player's own forward key runs this ride: {}", lion.centre);
    assert!(lion.centre < until, "…still inside the band, at x={}", lion.centre);
    // THE SAME LAW ON THE OTHER AXIS, AND AXIS BY AXIS (the word quoted
    // above). A press of his UP key is worth its state's cap plus the named
    // `RIDE_VERTICAL_BOOST_PX` while it is held; letting go stands the
    // balloon vertically while the forward key he never released keeps
    // running him east.
    let at_his_height = lion.foot_line;
    let rising = StepInput { up: true, push: 1, dir: 1, ..StepInput::default() };
    for _ in 0..30 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&rising, &ground, 29_100.0);
    }
    assert!(lion.speed_down < -10.0, "a held UP key rises at its own cap: {}", lion.speed_down);
    let rose = lion.foot_line;
    for _ in 0..30 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&held, &ground, 29_100.0);
    }
    assert_eq!(lion.speed_down, 0.0, "the axis he let go of stands; the axis he holds does not");
    assert!(lion.speed_across > 100.0, "…and his forward key is still worth its pace: {}", lion.speed_across);
    let stood_at = lion.foot_line;
    assert!(rose < at_his_height, "…and the held key did raise him, {at_his_height} to {rose}");
    assert_eq!(stood_at, rose, "…and what he rose with, he keeps: the height, not the climb");
    for _ in 0..120 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&held, &ground, 29_100.0);
    }
    assert_eq!(lion.foot_line, stood_at, "…standing at that height while the other axis runs");
}

/// BACKING WEST OF THAT CROWN HANDS HIS SKY BACK TO NO ONE (the user,
/// 2026-12-09, at the same balloon inside RAN.01's band: "when baloon touch
/// left edge of screen autoscrolling seems be enabled as long as long it
/// touching it"). The view that band arms never gives ground back
/// (`follow::FollowCam::keep_his_ground`), so a player CAN back up to the
/// picture's left edge — and the west line stands EAST of where that edge is
/// when the drive ends, so backing there crosses it. Read as a plain x
/// window, that handed the ride back to the level: its `[A_RIGHT_WUL]`
/// started running the picture at 90 px/s with the balloon pinned at the
/// edge, an auto-scroll that came back the moment he let go of the forward
/// key. THE LINES ARE THEREFORE ONE-WAY: the west crown puts the ride in his
/// hands and only the east crown takes it back
/// (`Lion::stands_in_his_levels_lava`). CITED, NOT DROPPED: the west line
/// still ends the drive where the level hangs it, and a sky west of it that
/// was never crossed is the level's own — the test above is exactly that;
/// what is one-way is the handing BACK, because the picture of that stretch
/// is one-way ("camera that following character shouldnt allow move camera
/// back", 2026-12-08).
#[test]
fn backing_west_of_the_crown_hands_his_sky_back_to_no_one() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 399), pt(28_880, 399)]], 400.0);
    let (from, until) = (12_760.0, 16_100.0);
    let mut lion = Lion::new(13_000.0, 156.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..10 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert_eq!(lion.stands_in_his_levels_lava(), Some(true), "a ride opened inside the band is the player's");
    // Back west, over the very line where the level let go of this ride.
    let back = StepInput { push: -1, dir: -1, ..StepInput::default() };
    for _ in 0..600 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&back, &ground, 29_100.0);
    }
    assert!(lion.centre < from, "he has backed west of the crown the drive ends at: {}", lion.centre);
    assert_eq!(lion.stands_in_his_levels_lava(), Some(true), "and that sky is still his");
    assert!(lion.ride_drive().is_none(), "the level keeps no pace of its own there — no auto-scroll at the edge");
    // His own key carries him east again, and the east crown is the one line
    // that hands the ride back.
    let held = StepInput { push: 1, dir: 1, ..StepInput::default() };
    for _ in 0..3_000 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&held, &ground, 29_100.0);
        if lion.centre >= until {
            break;
        }
    }
    assert!(lion.centre >= until, "…to the crown the level hangs past its volcanoes: {}", lion.centre);
    for _ in 0..2 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert_eq!(lion.stands_in_his_levels_lava(), Some(false), "that crown, and only that one, takes the sky back");
    assert_eq!(
        lion.ride_drive().map(|(pace, _)| pace),
        Some(90.0),
        "…and the level drives this ride again, at its record's own cap"
    );
}

/// THE RIDE'S ANSWER TO ITS KEYS, MEASURED FROM ITS RECORDS (2026-12-07).
/// The numbers are the ride states' own: `[A_UP_WUL]` and `[A_DOWN_WUL]`
/// write `F=1000` under `T=11,90` and `[A_FLY_WUL]` `T=90,90`, while the
/// state a driven ride is left at when nothing is held — `[A_RIGHT_WUL]`,
/// the level's own drive — writes `T=90,1`. So a held key gathers to 90 px
/// per second in 0.09 s and a released one is clamped to 1: the balloon
/// stops almost dead and drifts at a px per second, with no gravity to bring
/// it back. Nothing here is an invented drag, and the whole stage-one
/// flight plan (the accept recipe `ran-01-sky`, and the note in
/// docs/engine-conventions.md) is built on these four numbers.
///
/// ASKED WITH THE BOOST AT 0 (2026-12-08, the twenty-seventh word: "should
/// be possible to faster move up and down"). What that word added is a
/// named property on top of a key the PLAYER holds — `ride_vertical_boost_-
/// px` — and these are the records' numbers underneath it, cited at
/// `Lion::ride_fly` and pinned with the property at its shipped value by
/// `a_held_up_or_down_key_rises_above_the_cap_of_the_state_it_re_runs`.
#[test]
fn the_rides_keys_answer_with_the_records_own_thrust_and_caps() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let props = Tunables { ride_vertical_boost_px: 0.0, ..Tunables::default() };
    let mut lion = Lion::new(40.0, 225.0, props);
    lion.open_ride_in_air(&kit, None, &[]);
    let up = StepInput { up: true, ..StepInput::default() };
    let down = StepInput { down: true, ..StepInput::default() };
    let none = StepInput::default();
    let at = |lion: &mut Lion, steps: usize, input: &StepInput| {
        for _ in 0..steps {
            lion.step(input, &ground, 29100.0);
        }
    };
    at(&mut lion, 10, &up);
    assert!(
        (lion.speed_down + 1000.0 * 10.0 / 120.0).abs() < 0.01,
        "the thrust is the record's `F=1000`: {}",
        lion.speed_down
    );
    at(&mut lion, 1, &up);
    assert_eq!(lion.speed_down, -90.0, "`T=90` is the cap and it is reached at the eleventh step");
    at(&mut lion, 19, &up);
    assert!((lion.foot_line - 206.18).abs() < 0.01, "a quarter second of a held key is 18.8 px: {}", lion.foot_line);
    at(&mut lion, 1, &none);
    assert_eq!(lion.speed_down, -1.0, "nothing held is `[A_RIGHT_WUL]`, whose own vertical cap is 1");
    let before = lion.foot_line;
    at(&mut lion, 120, &none);
    assert!((before - lion.foot_line - 1.0).abs() < 0.01, "and it holds the line it was left at, at 1 px per second");
    at(&mut lion, 11, &down);
    assert_eq!(lion.speed_down, 90.0, "the dive is the same record, downward");
    at(&mut lion, 1, &none);
    assert_eq!(lion.speed_down, 1.0, "and released, the same 1 px per second");
}
