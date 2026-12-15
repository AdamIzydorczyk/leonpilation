//! The tools held out at the world: the stone gesture's plant, the
//! walkman, the can, the pickaxe and the one rock it climbs (§The
//! pickaxe and the one rock it climbs in docs/gameplay-mechanics.md).

use super::*;

#[test]
fn the_stone_gesture_is_planted_and_runs_its_own_length() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
    let stand = |dir: i32| StepInput {
        dir,
        push: dir,
        jump_pressed: false,
        jump_held: false,
        up: false,
        down: false,
        equip_pressed: false,
        use_pressed: false,
        throw_pressed: false,
        use_held: false,
    };
    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&stand(0), &ground, 2000.0);
    }
    assert!(lion.grounded());
    assert!(!lion.start_pry(0), "a gesture with no rows is not a gesture");
    assert!(lion.start_pry(20));
    assert!(matches!(lion.action(), Action::Pry), "the stone pose, not the walk");
    let planted = lion.centre;
    for _ in 0..10 {
        lion.step(&stand(1), &ground, 2000.0);
    }
    assert_eq!(lion.centre, planted, "the feet stay planted at the stone");
    assert_eq!(lion.pry_done(), 10, "and the gesture counts the rows it played");
    for _ in 0..10 {
        lion.step(&stand(0), &ground, 2000.0);
    }
    assert!(!lion.prying(), "it ends on its own, at its own length");
    // Losing the ground ends it too: nothing works on a stone in the air.
    assert!(lion.start_pry(20));
    lion.step(&stand(0), &Terrain::from_polylines(&[], 700.0), 2000.0);
    lion.step(&stand(0), &Terrain::from_polylines(&[], 700.0), 2000.0);
    assert!(!lion.prying(), "off the ground, the gesture is over");
}

/// The Walkman is his own three states in his own order: `[A_TO_BOR]`
/// sits him down, `[A_BORRING]` is the wait, `[A_BOR_END]` stands him
/// up. The two states around the wait run exactly the rows the caller
/// read from them; the wait has no length in the level's records, so
/// the player's key is the way out — and the stand-up, not the walk,
/// is what follows a key, because the frames he is on have him sitting.
#[test]
fn the_walkman_sits_him_down_holds_until_asked_and_stands_him_up() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
    let still = StepInput::default();
    let walking = StepInput { dir: 1, push: 1, ..StepInput::default() };
    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&still, &ground, 2000.0);
    }
    assert!(matches!(lion.action(), Action::Idle), "standing is the state this comes out of");
    assert!(!lion.start_walkman(0, 5), "a sitting state with no rows is no state");
    assert!(lion.start_walkman(4, 3), "a lion on his feet, doing nothing, may begin it");
    assert!(matches!(lion.action(), Action::Walkman), "the sitting, not the walk");
    for _ in 0..3 {
        lion.step(&still, &ground, 2000.0);
    }
    assert!(matches!(lion.action(), Action::Walkman), "three rows of it, and one to go");
    lion.step(&still, &ground, 2000.0);
    assert!(matches!(lion.action(), Action::Boring), "the wait, when the sitting is done");
    assert_eq!(lion.walkman_elapsed(), 0, "the wait starts at its first row");
    for _ in 0..50 {
        lion.step(&still, &ground, 2000.0);
    }
    assert!(matches!(lion.action(), Action::Boring), "its rows are a loop with no end written");
    assert_eq!(lion.walkman_elapsed(), 50, "and the caller asks its row at a tick of that count");
    let planted = lion.centre;
    lion.step(&walking, &ground, 2000.0);
    assert!(matches!(lion.action(), Action::BoringEnd), "a key stands him up: the pose he was in does not");
    for _ in 0..2 {
        lion.step(&walking, &ground, 2000.0);
    }
    assert!(matches!(lion.action(), Action::BoringEnd), "three rows of stand-up, his own");
    lion.step(&walking, &ground, 2000.0);
    for _ in 0..10 {
        lion.step(&walking, &ground, 2000.0);
    }
    assert!(!matches!(lion.action(), Action::Walkman | Action::Boring | Action::BoringEnd));
    assert!(lion.centre > planted, "and then he goes: the wait did not keep him parked");
}

/// The tool key at nothing is not nothing: the level's script answers
/// the same press with the tool held out (`A_KAMIEN_PR` for the
/// stick, `A_KILOF_PR` for the pickaxe) and lets go of it when the
/// key or the tool goes.
#[test]
fn the_tool_key_at_nothing_holds_the_tool_out_until_the_key_is_let_go() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
    let let_go = StepInput::default();
    let held = StepInput { use_held: true, ..StepInput::default() };

    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&let_go, &ground, 2000.0);
    }
    assert!(lion.grounded(), "standing on the level's floor");
    assert!(
        !lion.start_wind(ItemKind::Machete, 0),
        "a weapon in hand answers with his attack: neither wind-up's \
         raiser carries K_F1 or K_F2"
    );
    assert!(lion.start_wind(ItemKind::Stick, 0), "`A_KAMIEN_PR(1)=K_FIRE,K_F3` — the stick");
    assert!(lion.wind_tool().is_some(), "the pose is running");
    assert!(matches!(lion.action(), Action::Wind), "the tool pose, not the idle");
    assert_eq!(
        lion.wind_tool(),
        Some(ItemKind::Stick),
        "and the state knows which tool it is drawn with (`seq=stone`)"
    );

    // Planted work, like the gesture it stands in for: the state's
    // record names no arrow key and no jump among its exits at all.
    let planted = lion.centre;
    let walking = StepInput { dir: 1, push: 1, use_held: true, ..StepInput::default() };
    for _ in 0..20 {
        lion.step(&walking, &ground, 2000.0);
    }
    assert!(
        lion.wind_tool().is_some() && lion.centre == planted,
        "the feet stay planted, however hard the arrow is held"
    );
    let jumping = StepInput { jump_pressed: true, jump_held: true, use_held: true, ..StepInput::default() };
    lion.step(&jumping, &ground, 2000.0);
    assert!(lion.grounded() && lion.wind_tool().is_some(), "and no jump comes out of a state that names none");

    // The key let go is the first exit its record writes, `!K_FIRE`.
    lion.step(&let_go, &ground, 2000.0);
    assert!(lion.wind_tool().is_none(), "the key up ends it, on that tick");
    assert!(matches!(lion.action(), Action::Idle), "and he is standing normally again");

    // The other exit, the tool out of his hand (`!K_F3`/`!K_F4`),
    // belongs to the kit, so it is the caller's to call.
    assert!(lion.start_wind(ItemKind::Pickaxe, 0), "`A_KILOF_PR(1)=K_FIRE,K_F4` — the pickaxe");
    assert_eq!(lion.wind_tool(), Some(ItemKind::Pickaxe), "drawn from `seq=use`");
    lion.end_wind();
    assert!(lion.wind_tool().is_none(), "the tool gone, the pose is over");

    // A blow ends it as well, and does not hand it back afterwards:
    // `[A_DOSTAL]` is raised out of EVERY state, and neither wind-up
    // names a way back into itself.
    assert!(lion.start_wind(ItemKind::Stick, 0));
    lion.hit_from(lion.centre + 40.0, 10.0, 20);
    lion.step(&held, &ground, 2000.0);
    assert!(lion.hit_ticks > 0, "the reaction is running");
    for _ in 0..30 {
        lion.step(&held, &ground, 2000.0);
    }
    assert!(lion.wind_tool().is_none(), "and the pose is not waiting when he stands back up");

    // Not off the ground, and not back from a fall: his script raises
    // both states out of `[A_DRAP]` — standing still — and writes no
    // air form of either.
    let mut lion = Lion::new(300.0, 400.0, Tunables::default());
    assert!(!lion.start_wind(ItemKind::Stick, 0), "not on air");
    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&let_go, &ground, 2000.0);
    }
    assert!(lion.start_wind(ItemKind::Stick, 0));
    lion.respawn(300.0, 599.0);
    assert!(lion.wind_tool().is_none(), "a pose cut short by a fall is over");
}

/// ZARIA.02's watering can is the other kind of tool state: `[A_DRAP]
/// A_KONEWKA(1)=K_FIRE,K_F3` with `AC_BREAK_NEXT` as its only exit —
/// 9 rows of its own `water` sheet, run once, and the state ends
/// where its rows do. Unlike the `_PR` pair, letting go of the key
/// does NOT end it mid-pour; the row count does. (The row count
/// itself is the level's, read by `entities::load_wind_ups` — tested
/// against the bundle in `entities::tests`.)
#[test]
fn the_watering_can_pours_once_and_ends_where_its_rows_do() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
    let let_go = StepInput::default();
    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&let_go, &ground, 2000.0);
    }
    let pour_ticks = 32; // the caller's read of the level's row list
    assert!(lion.start_wind(ItemKind::WateringCan, pour_ticks), "`A_KONEWKA(1)=K_FIRE,K_F3` — the can");
    assert!(matches!(lion.action(), Action::Wind), "his own `water` sheet, not the idle");

    // The key let go does not end a pour mid-pour: the state names no
    // key release among its exits, only `AC_BREAK_NEXT`.
    for _ in 0..16 {
        lion.step(&let_go, &ground, 2000.0);
    }
    assert!(lion.wind_tool().is_some(), "half the rows run, key long gone, still pouring");
    for _ in 0..pour_ticks {
        lion.step(&let_go, &ground, 2000.0);
    }
    assert!(lion.wind_tool().is_none(), "the rows are done, and with them the state");
    assert!(matches!(lion.action(), Action::Idle), "`AC_BREAK_NEXT` toward `A_DRAP`: standing normally again");

    // Not on air — its raiser is `[A_DRAP]`, standing still, like the
    // pair's — and off the ground mid-pour the pour ends too.
    let mut lion = Lion::new(300.0, 400.0, Tunables::default());
    assert!(!lion.start_wind(ItemKind::WateringCan, pour_ticks), "not on air");
    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&let_go, &ground, 2000.0);
    }
    assert!(lion.start_wind(ItemKind::WateringCan, pour_ticks));
    lion.respawn(300.0, 599.0);
    assert!(lion.wind_tool().is_none(), "a pour cut short by a fall is over");
}

/// The level's `KILOF_PL` place: the pickaxe into the rock, the
/// state's own rows up it, its own `RECT` band out of it.
#[test]
fn the_pickaxe_place_carries_him_up_the_rock_and_out() {
    // ZARIA.01's numbers, all three authored: the platform
    // `(1755,626)-(1814,619)` under the `KILOF_PL,1760,590;1832,620`
    // box, the ledge `(1838,371)-(1925,347)` at the top, and the
    // `RECT,1820,380;1970,410` band whose top the state reads. What a
    // pass is worth comes from its rows — the `m 9,-40` inside the
    // loop it writes — and is handed over as the caller hands it.
    let ground =
        Terrain::from_polylines(&[vec![pt(1755, 626), pt(1814, 619)], vec![pt(1838, 371), pt(1925, 347)]], 700.0);
    let zone = ChiselZone {
        left: 1760.0,
        top: 590.0,
        right: 1832.0,
        bottom: 620.0,
        end_line: 380.0,
        step: (9.0, -40.0),
        pass_ticks: 45,
        chop_ticks: 0,
    };
    let still = StepInput::default();
    let mut lion = Lion::new(1790.0, 620.0, Tunables::default());
    for _ in 0..20 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(lion.grounded() && lion.chisel_here(), "on the rock, in the box, facing it");
    assert!(lion.start_chisel(), "and the state takes him");

    let mut launched = None;
    for _ in 0..400 {
        lion.step(&still, &ground, 2240.0);
        if !lion.chiselling() {
            launched = Some(lion.speed_down);
            break;
        }
    }
    let vy = launched.expect("the climb ends at the level's own band");
    assert!(lion.foot_line <= 380.0 + 0.01, "up to the band the state reads: {:.0}", lion.foot_line);
    assert!(vy < 0.0, "and out through `A_JUMP_S`, his own jump: vy={vy:.0}");

    // The ledge the level draws there is the landing: the state's
    // exit hops straight up out of the cut, and the rock at the top
    // answers the fall. Nothing about the height, the place or the
    // exit is the engine's.
    for _ in 0..200 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
        if lion.grounded() {
            break;
        }
    }
    assert!(lion.grounded(), "he comes down on the rock at the top");
    assert!(
        (347.0..=371.0).contains(&lion.foot_line) && lion.centre > 1838.0 && lion.centre < 1925.0,
        "on the authored ledge: ({:.0},{:.0})",
        lion.centre,
        lion.foot_line
    );
}

/// The place answers on the level's terms and the lion's: inside the
/// box, facing the rock, feet on something.
#[test]
fn only_the_rock_he_faces_answers_the_pickaxe() {
    let ground = Terrain::from_polylines(&[vec![pt(1755, 626), pt(1814, 619)]], 700.0);
    let zone = ChiselZone {
        left: 1760.0,
        top: 590.0,
        right: 1832.0,
        bottom: 620.0,
        end_line: 380.0,
        step: (9.0, -40.0),
        pass_ticks: 45,
        chop_ticks: 0,
    };
    let still = StepInput::default();
    let settle = |lion: &mut Lion| {
        for _ in 0..20 {
            lion.set_chisel(Some(zone));
            lion.step(&still, &ground, 2240.0);
        }
    };

    let mut lion = Lion::new(1790.0, 620.0, Tunables::default());
    settle(&mut lion);
    lion.facing = Facing::Left;
    assert!(!lion.chisel_here() && !lion.start_chisel(), "the rock is the other way");

    let mut lion = Lion::new(1700.0, 620.0, Tunables::default());
    settle(&mut lion);
    assert!(!lion.chisel_here(), "no authored box reaches him here");
    assert!(!lion.start_chisel(), "so nothing answers");

    // The box the level authors sits on a platform: it is the level's
    // own ground that answers him there, so nothing is asked of a body
    // in the air.
    let mut lion = Lion::new(1790.0, 500.0, Tunables::default());
    for _ in 0..5 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(!lion.grounded(), "in the air at the box");
    assert!(!lion.chisel_here(), "and the state is not raised on air");
}

/// The level's `kilof` row is one chip of 0.1 s and `A_KILOF`'s rows
/// loop: a climb is MANY pulls at the rock, so the sound is asked once
/// per pass of those rows. Playing it at the press and nowhere else made
/// a six-pull climb sound like one tap. And it is asked at the pass's
/// BLOW — `chop_ticks` in, where the state's `m` word commands the
/// lift and its art is fully extended into the rock — not at the pass
/// opening: the ear heard the chip before the picture hit the wall
/// (2026-11-30).
#[test]
fn every_pull_at_the_rock_is_heard() {
    let ground =
        Terrain::from_polylines(&[vec![pt(1755, 626), pt(1814, 619)], vec![pt(1838, 371), pt(1925, 347)]], 700.0);
    let zone = ChiselZone {
        left: 1760.0,
        top: 590.0,
        right: 1832.0,
        bottom: 620.0,
        end_line: 380.0,
        step: (9.0, -40.0),
        pass_ticks: 45,
        // The authored figure for ZARIA.01 is 96 of 120 — the ninth row
        // of the ten its loop keeps — but this fixture is the generic
        // zone, so any offset must be honored the same way.
        chop_ticks: 18,
    };
    let still = StepInput::default();
    let mut lion = Lion::new(1790.0, 620.0, Tunables::default());
    for _ in 0..20 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(lion.start_chisel(), "the cut begins");
    let mut at: Vec<i64> = Vec::new();
    for tick in 0..400_i64 {
        lion.step(&still, &ground, 2240.0);
        if lion.just_chopped() {
            at.push(tick);
        }
        if !lion.chiselling() {
            break;
        }
    }
    assert!(at.len() >= 5, "this climb is {} pulls at the rock", at.len());
    // Not the press: the press arms nothing. The first chip is the
    // first pass's blow, 18 ticks into it, and every pass after it
    // asks at the same place in itself — exact, not approximate,
    // because the arming is one piece of arithmetic per pass.
    assert_eq!(at[0], zone.chop_ticks, "asked at the blow of the first pull");
    let gaps: Vec<i64> = at.windows(2).map(|pair| pair[1] - pair[0]).collect();
    assert!(gaps.iter().all(|gap| *gap == zone.pass_ticks), "one sound per pass of its rows, at its blow: {gaps:?}");
}

#[test]
fn the_pickaxe_climb_goes_on_while_the_rhino_takes_its_bite() {
    // The reference build measured the original doing exactly this:
    // "damage 10 -> lion energy 90" mid-climb, the climb unbroken.
    // `[A_KILOF]` is the one lion state that writes no `A_DOSTAL`
    // exit, and this engine reads that as the climb not stopping.
    let ground =
        Terrain::from_polylines(&[vec![pt(1755, 626), pt(1814, 619)], vec![pt(1838, 371), pt(1925, 347)]], 700.0);
    let zone = ChiselZone {
        left: 1760.0,
        top: 590.0,
        right: 1832.0,
        bottom: 620.0,
        end_line: 380.0,
        step: (9.0, -40.0),
        pass_ticks: 45,
        chop_ticks: 0,
    };
    let still = StepInput::default();
    let mut lion = Lion::new(1790.0, 620.0, Tunables::default());
    for _ in 0..20 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(lion.start_chisel(), "the cut begins");
    for _ in 0..10 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    let (started_foot_line, energy_before) = (lion.foot_line, lion.energy());
    assert!(lion.chiselling() && started_foot_line < 620.0, "and he is up the rock");
    assert!(lion.hit_from(1790.0, 10.0, 24), "the rhino's bite lands");
    assert_eq!(lion.energy(), energy_before - 10.0, "the number moves as the original's line says");
    assert!(lion.chiselling() && !lion.hurting(), "the climb does not stop");
    // …and there is NO blink at the rock: his climb pose is the only
    // thing on screen and the player asked for that pose and nothing
    // over it (the user, 2026-12-01: "in case of using kilof on wall
    // blink should dissapeard"). What the bite leaves him instead is
    // the invisible half — the immunity, for the whole of the
    // animation that hid the reaction ("for whole animation
    // character should have i-frame(be immortal)").
    let left = lion.chisel_ticks;
    assert!(left > 24, "this test needs a climb outlasting the reaction: {left} ticks left");
    let mut rows = 0;
    while lion.chiselling() && rows < left + 3 * zone.pass_ticks {
        assert!(!lion.blinking(), "row {rows} of the climb, and blinking");
        assert!(lion.in_hit_window(), "row {rows}: the climb is the i-frame window");
        assert!(!lion.hit_from(1790.0, 10.0, 24), "row {rows}: and no second bite reaches him up the rock");
        rows += 1;
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(
        rows > left + zone.pass_ticks,
        "the window held past the pass it was armed in: {rows} of {} rows",
        left + 3 * zone.pass_ticks
    );
    assert!(lion.chiselling(), "and the climb outlasted the reaction it was paid for");
    for _ in 0..6 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(!lion.blinking(), "no blink at the rock, at all");
    for _ in 0..20 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(lion.foot_line < started_foot_line, "still climbing: y={} was {}", lion.foot_line, started_foot_line);
}

/// The stick's gesture at a boulder answers a blow the way the
/// pickaxe's climb at the rock does — the work goes on, the pose is
/// shown without a blink over it, and the rest of the gesture is the
/// i-frame window (the user, 2026-12-01: "same behaviour like with
/// kilof should be with stick"). `[A_KAMIEN]` does name an
/// `A_DOSTAL` exit at its first row; the player's eye over the two
/// tools outranks that record here.
#[test]
fn the_stick_gesture_at_a_boulder_answers_a_blow_like_the_pickaxe() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
    let still = StepInput::default();
    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&still, &ground, 2000.0);
    }
    let gesture = 100;
    assert!(lion.start_pry(gesture), "the stick is in the stone");
    let energy0 = lion.energy();
    assert!(lion.hit_from(340.0, 10.0, 24), "the blow lands");
    assert_eq!(lion.energy(), energy0 - 10.0, "and is paid for");
    for row in 0..lion.pry_ticks {
        assert!(lion.prying(), "row {row}: the work on the boulder goes on");
        assert!(!lion.blinking(), "row {row} of the work, and blinking");
        assert!(lion.in_hit_window(), "row {row}: the gesture is the i-frame window");
        assert!(!lion.hit_from(340.0, 10.0, 24), "row {row}: no second blow reaches him at the stone");
        lion.step(&still, &ground, 2000.0);
    }
    // Out of the gesture he answers a blow as anywhere else — the
    // window went with the gesture it was measured on, so a few more
    // ticks and the next one lands.
    assert!(!lion.prying(), "the gesture ended at its own length");
    assert!(!lion.blinking(), "and no blink was seen at the stone");
    for _ in 0..6 {
        lion.step(&still, &ground, 2000.0);
    }
    assert!(!lion.in_hit_window(), "and the window ended with the gesture");
    assert!(lion.hit_from(340.0, 10.0, 24), "the next one lands");
    assert_eq!(lion.action(), Action::Hit, "the reaction, as on open ground");
    assert!(lion.blinking(), "and its blink");
}

/// A tool held out at NOTHING is not an act on anything, so it buys
/// no i-frames and its pose does not hide the hit reaction: the blow
/// is answered as on open ground, with the reaction and its blink,
/// and the window is the reaction's rows and no longer (the user,
/// 2026-12-01: "this behavious should only touch case when item is
/// used in proper places, using it in air not giving effect of
/// immortality nor cancel blinking").
#[test]
fn a_tool_held_out_at_nothing_is_hit_like_anything_else() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
    let still = StepInput::default();
    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&still, &ground, 2000.0);
    }
    // The pose is held by the key — `A_KILOF_PR(1)=!K_FIRE` is its
    // first way out, so the caller's held key is what keeps it up.
    let hold = StepInput { use_held: true, ..StepInput::default() };
    assert!(lion.start_wind(ItemKind::Pickaxe, 0), "the pickaxe out at nothing");
    for _ in 0..10 {
        lion.step(&hold, &ground, 2000.0);
    }
    assert!(lion.wind_tool().is_some(), "the pose is still running");
    let energy0 = lion.energy();
    assert!(lion.hit_from(340.0, 10.0, 24), "the blow lands");
    assert_eq!(lion.energy(), energy0 - 10.0);
    assert_eq!(lion.action(), Action::Hit, "and his answer is the reaction");
    assert!(lion.blinking(), "the blink, as anywhere else");
    let mut steps = 0;
    while !lion.hit_from(340.0, 10.0, 24) {
        lion.step(&hold, &ground, 2000.0);
        steps += 1;
        assert!(steps < 200, "the window is the reaction's rows with the grace floor");
    }
    // The gesture's own length (40 ticks here) is not the window: the
    // second blow lands at the reaction's rows floored at the grace,
    // which is neither the pose's 40 steps nor the pose running out.
    let grace = Tunables::default().hit_grace_ticks;
    assert!(
        (steps as i64 - grace).abs() <= 2,
        "the tool at nothing bought him nothing beyond what any other \
         blow gives: {steps} ticks, the grace is {grace}"
    );
    assert_ne!(steps as i64, 40, "the pose's own length is not a window");
    assert!(lion.wind_tool().is_none(), "and a blow ends the tool held out");
}
