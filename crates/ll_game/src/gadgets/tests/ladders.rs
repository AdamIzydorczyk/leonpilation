//! The ladder and the catapult: held until touch then unrolled and
//! parked, heard where its own drop asks it, asked from the ridge it
//! hangs from, and the catapult arc that unrolls it too.

use super::*;

#[test]
fn ladder_holds_until_touch_then_unrolls_and_parks_extended() {
    let object = ladder();
    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).unwrap();
    assert!(gadget.held());
    assert_eq!(gadget.current_frame(&object).0, 0, "stowed frame while gated");

    assert!(gadget.touch(&object), "the ladder starts unrolling on contact");
    assert!(!gadget.held(), "A_UP -> A_DROP on K_GEN1");

    // Unroll plays at the row-clock scale (9 x 400 units / 4).
    let total = rows::object_span_seconds(&object.anims[1], TIME_FEED_SCALE);
    gadget.step(&object, total * 0.5);
    assert!(gadget.current_frame(&object).0 > 0, "mid-unroll frames advance");
    gadget.step(&object, total);
    assert!(gadget.held(), "A_DOWN gate (K_NEVER) parks it");
    assert_eq!(gadget.current_frame(&object).0, 10, "holds the fully extended frame");
    // Parked forever: touching does nothing.
    for _ in 0..3 {
        assert!(!gadget.touch(&object), "K_NEVER parks forever");
    }
    assert_eq!(gadget.current_frame(&object).0, 10);
}

/// The ladder's drop is not a thing this engine could name its way to:
/// `drab.wav` is row 6 of the level's list and nothing is called
/// `drab`, so no name law reached it and the ladder fell silent. Its
/// own `[A_DROP]` says it, at its SECOND row — one row in is where the
/// ladder has actually started to move.
#[test]
fn the_ladder_is_heard_where_its_own_drop_asks_it() {
    const DT: f32 = 1.0 / 120.0;
    let mut object = ladder();
    object.anims[1].sound = Some((6, vec![1]));
    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).unwrap();
    assert!(gadget.touch(&object), "the ladder starts unrolling on contact");
    assert_eq!(gadget.state_index(), 1, "its `A_DROP` rows are what play");
    assert_eq!(gadget.just_asked(), None, "nothing is asked before its row comes");
    let mut asked = Vec::new();
    for tick in 0..200_u32 {
        gadget.step(&object, DT);
        if let Some(row) = gadget.just_asked() {
            asked.push((tick, row));
        }
    }
    assert_eq!(asked.len(), 1, "one drop, one ask — not one per tick");
    let (tick, row) = asked[0];
    assert_eq!(row, 6, "`drab.wav`, the row its `[A_DROP]` names");
    let at = f64::from(tick + 1) / 120.0; // the clock of the step that asked it
    // The word rides the picture, and this picture runs at the
    // engine's let-down feed (`LETDOWN_SPEEDUP`): the second row of
    // nine 400 ms rows is 0.1 s on the ÷4 clock, and on the
    // let-down's own clock it is half that.
    let row2 = 400.0 / 4_000.0 / f64::from(Tunables::default().letdown_speedup);
    assert!(
        (row2 - 0.01..row2 + 0.01).contains(&at),
        "at its second row of nine 400 ms rows, at the let-down's own feed: \
         tick {tick} is {at:.3} sheet in, its second row is at {row2:.3} sheet"
    );
}

/// THE LET-DOWN RUNS ON THE ENGINE'S CLOCK (the user, 2026-12-04:
/// "ladder near sep have little lag since ladder roll down"). The
/// record's `[A_DROP]` rows — nine of them here, as in `DRAB.MOV` —
/// are the picture of a ladder coming down to a lion; the wait they
/// impose before anything is climbable is the complaint. The engine
/// re-clocks that one state: same frames, same order, same sound
/// row, in `1 / letdown_speedup` of the record's time — and the
/// park still lands on the LAST row, because that is the extended
/// art the rung column is.
#[test]
fn the_let_down_parks_on_the_records_last_row_at_the_engines_feed() {
    const DT: f32 = 1.0 / 120.0;
    let object = ladder();
    let props = Tunables::default();
    let record = rows::object_span_seconds(&object.anims[1], TIME_FEED_SCALE);
    let mut gadget = Gadget::from_placed(0, &object, props).unwrap();
    assert!(gadget.touch(&object), "the ask starts the let-down");
    let mut drawn = Vec::new();
    let mut parked_at = None;
    for tick in 0..(record / DT) as u32 + 20 {
        gadget.step(&object, DT);
        drawn.push(gadget.current_frame(&object).0);
        if gadget.parked(&object) {
            parked_at = Some(f64::from(tick) * f64::from(DT));
            break;
        }
    }
    let at = parked_at.expect("the let-down ends at its park");
    let want = f64::from(record / props.letdown_speedup);
    assert!(
        (want - f64::from(DT)..=want + f64::from(DT)).contains(&at),
        "parked at {at:.3} s against the record's {want:.3} s"
    );
    let rows = object.anims[1].timeline.len();
    for frame in 1..=rows {
        assert!(drawn.contains(&frame), "row {frame} of the let-down was skipped: its picture is not the record's");
    }
    assert_eq!(gadget.current_frame(&object).0, rows + 1, "and it holds the fully extended frame it always held");
}

/// The plant asks its own row too — and this is the level replacing an
/// ENGINE READING: the fling used to be answered by name (`katapult`
/// for the class `KATAPULT`) at the impulse, while `[A_RUN]` asks row
/// 3 at its SEVENTH row of ten, on the whip, before the lion is let
/// go. The same row, at the level's second.
#[test]
fn the_catapult_asks_its_own_row_on_the_whip_not_at_the_impulse() {
    const DT: f32 = 1.0 / 120.0;
    let mut object = catapult();
    object.anims[0].sound = Some((3, vec![6]));
    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).unwrap();
    assert!(gadget.touch(&object), "the plant starts its gesture");
    let total = f64::from(rows::object_span_seconds(&object.anims[0], TIME_FEED_SCALE));
    let mut asked = None;
    let mut flung_at = None;
    for tick in 0..200_u32 {
        gadget.step(&object, DT);
        if let Some(row) = gadget.just_asked() {
            assert!(asked.is_none(), "one cycle, one ask");
            asked = Some((tick, row));
        }
        if gadget.take_fling() && flung_at.is_none() {
            flung_at = Some(tick);
        }
    }
    let (tick, row) = asked.expect("the plant asks for its own row");
    assert_eq!(row, 3, "`katapult.wav`, the row its `[A_RUN]` names");
    let at = f64::from(tick) / 120.0;
    assert!(
        (0.36..0.45).contains(&at),
        "at its seventh row, which is {:.2} of its 0.68 s of rows: \
         tick {tick} is {at:.3} sheet in",
        at / total
    );
    let fling = flung_at.expect("and it does throw");
    assert!(
        tick < fling,
        "the whip is heard before the impulse: ask tick {tick}, \
         fling tick {fling}"
    );
}

#[test]
fn catapult_cocks_full_gesture_and_throws_at_its_end() {
    let object = catapult();
    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).unwrap();
    assert!(gadget.held());
    assert!(gadget.touch(&object), "the cat fires on contact…");
    assert!(gadget.winding(), "…but cocks first: no impulse yet");
    assert!(!gadget.take_fling());
    let total = rows::object_span_seconds(&object.anims[0], TIME_FEED_SCALE);
    gadget.step(&object, total * 0.7);
    assert!(gadget.winding(), "still through the bend: hold");
    assert!(!gadget.take_fling(), "no launch during the bend");
    gadget.step(&object, total * 0.15);
    assert!(gadget.take_fling(), "the impulse rides the upswing, before the settle");
    assert!(!gadget.take_fling(), "once only");
    gadget.step(&object, total);
    assert!(gadget.held(), "no transitions: the one-shot re-arms at rest");
    assert_eq!(gadget.current_frame(&object).0, 0);
    assert!(gadget.touch(&object), "and fires again — it is a trampoline");
}

fn lion_on_ladder() -> Lion {
    Lion::new(210.0, 540.0, Tunables::default())
}
#[test]
fn a_body_that_never_meets_the_ladder_asks_nothing() {
    // Short of it from below, or level with it past the side: the
    // geometry is the whole rule, and no amount of movement turns a
    // miss into an ask.
    let under = Lion::new(210.0, 620.0, Tunables::default());
    assert!(!gadget_touches("DRABINKA", LADDER, &under, &no_ground()), "feet 60 px past its bottom: nothing");
    let past = Lion::new(330.0, 536.0, Tunables::default());
    assert!(!gadget_touches("DRABINKA", LADDER, &past, &no_ground()), "beside it, past the slack: nothing");

    // The SEP ladder from the platform under it: standing on that
    // ledge leaves him 89 px short of the stowed bundle, and the
    // engine does not reach for him.
    let mut standing = Lion::new(210.0, 384.0, Tunables::default());
    standing.set_temp_ground();
    assert!(!gadget_touches("DRABINKA", SEP_LADDER, &standing, &no_ground()));
}

#[test]
fn the_jump_from_the_platform_below_rolls_down_the_ladder_under_the_sep() {
    let level = zaria02();
    let ground = zaria02_terrain(&level);
    // The user's route, and the level's geometry agrees (2026-12-04:
    // "ladder should roll down by jump from platform below in case of
    // ladder below sep"): the held jump from the ledge at 384 carries
    // his feet to 271 — the apex this build measures, 113 px — inside
    // the bundle at (190,247)-(295). That is the ask; and once the
    // ladder has come down to 339 the same platform is inside its
    // rungs.
    let mut reaching = Lion::new(210.0, 271.0, Tunables::default());
    reaching.speed_down = -20.0;
    assert!(gadget_touches("DRABINKA", SEP_LADDER, &reaching, &ground));
    let grip = Lion::new(210.0, 384.0, Tunables::default());
    let zone = ClimbZone {
        left: SEP_LADDER_DOWN.0,
        right: SEP_LADDER_DOWN.2,
        top: SEP_LADDER_DOWN.1,
        bottom: SEP_LADDER_DOWN.3,
        rope: false,
    };
    assert!(in_reach(&grip, &zone), "and the ladder that came down is grippable from the platform that asked it");
}

#[test]
fn a_lion_standing_at_its_foot_pulls_it_down() {
    let level = zaria02();
    let ground = zaria02_terrain(&level);
    // The same test at the height the ladder hangs: ZARIA.02's one at
    // (1350,505) is stowed across the walkway at 569, so standing on
    // that walkway is the ask (the first report of this, the same
    // day: "ladder near sep still not roll down on touch"). The across is on
    // the level's own line: the walkway runs to 1361, and the ground a
    // body stands on is what the ask reads (`the_ladder_across_the_
    // walkway_is_not_asked_from_the_valley_floor_under_it`).
    let mut lion = Lion::new(1350.0, 569.0, Tunables::default());
    lion.set_temp_ground();
    assert!(lion.grounded());
    assert!(gadget_touches("DRABINKA", TERRACE_LADDER, &lion, &ground));

    // And the plain body contact at a ladder hung to walking height.
    let mut at_foot = lion_on_ladder();
    at_foot.set_temp_ground();
    assert!(gadget_touches("DRABINKA", LADDER, &at_foot, &no_ground()));
}

// ZARIA.02's ladder under the SEP's ledge, at the placement the level
// writes (180,245): the rest frame of `drabinka_drabk` (42x48,
// `source_anchor (-10,-2)`) is the bundle its stowed art draws, and
// its parked frame — `A_DOWN`, frame 10, 42x92 — the column it hangs.
// The ground the level puts under it is the line (117,384)…(456,399).
const SEP_LADDER: (f32, f32, f32, f32) = (190.0, 247.0, 232.0, 295.0);
const SEP_LADDER_DOWN: (f32, f32, f32, f32) = (192.0, 247.0, 234.0, 339.0);
// The other one, (1350,505), hung from the edge of the upper terrace:
// stowed (1360,507)-(1402,555), and to 675 once down — across the
// walkway the level puts at (1294,569)-(1361,569).
const TERRACE_LADDER: (f32, f32, f32, f32) = (1360.0, 507.0, 1402.0, 555.0);

// The third one, (1590,490), hung from the ridge `(1368,513)…
// (1656,509)` behind the snake at (2050,450): the same rest frame of
// `drabinka_drabk` at that `pos` is the stowed bundle it draws, and
// the level's valley floor under it is `(1596,687)…(2289,691)`.
const SNAKE_LADDER: (f32, f32, f32, f32) = (1600.0, 492.0, 1642.0, 540.0);
#[test]
fn the_ladder_behind_the_snake_is_asked_from_the_ridge_it_hangs_from() {
    // 2026-12-05, the user: "ladder behind snake still fallen on jump
    // from ground". Read off the level's OWN ground: the ridge this
    // ladder hangs onto runs THROUGH its art (y≈494 at its own x),
    // while the nearest surface below its bundle is the valley floor
    // at 687 — 147 px, past the one held jump (`lion::JUMP_APEX_PX`,
    // the measured 113 px, pinned by the jump law's own test) that
    // could reach it. It hangs over a fall: a body under it asks
    // nothing, and only a body at the level it hangs from is answered.
    // ZARIA.02's other two ladders stand 93 px and 14 px above the
    // platforms the level puts under them and answer as the 2026-12-04
    // reports asked ("ladder should roll down by jump from platform
    // below in case of ladder below sep"). Which body may ask with that
    // ground — its own, not any ground under the ladder — is the next
    // test, from the same day's next report.
    let props = Tunables::default();
    let ground = zaria02_terrain(&zaria02());
    // The ground each of the three hangs over, at a body standing on it.
    assert!(
        !stands_on_the_platform_it_hangs_over(SNAKE_LADDER, &Lion::new(1621.0, 687.0, props), &ground),
        "the valley floor stands within one jump under this bundle — the law's reading of the level changed",
    );
    assert!(
        stands_on_the_platform_it_hangs_over(SEP_LADDER, &Lion::new(210.0, 388.0, props), &ground),
        "the level puts its platform 93 px under this one"
    );
    assert!(
        stands_on_the_platform_it_hangs_over(TERRACE_LADDER, &Lion::new(1330.0, 569.0, props), &ground),
        "and the walkway 14 px under that one"
    );

    // The two levels of the level, at this ladder's own x.
    let (_, valley) = ground.surface_below(1621.0, 600.0, 900.0).expect("the level's valley floor");
    let (_, ridge) = ground.surface_below(1621.0, 0.0, 600.0).expect("the ridge it hangs from");
    assert!(valley - SNAKE_LADDER.3 > 113.0, "the valley is {valley:.0} — more than one jump under its bottom");
    for line in [valley, valley - 60.0, valley - 113.0] {
        let mut under = Lion::new(1621.0, line, props);
        under.speed_down = if line > valley - 10.0 { -props.jump_velocity } else { -20.0 };
        assert!(
            !gadget_touches("DRABINKA", SNAKE_LADDER, &under, &ground),
            "a body at ({:.0},{line:.0}) — its own jump off the valley floor — rolled this ladder down",
            under.centre,
        );
    }
    // Met AT the ridge it hangs from, it answers: standing on it, and
    // in its art just off it.
    let standing = Lion::new(1621.0, ridge, props);
    assert!(
        gadget_touches("DRABINKA", SNAKE_LADDER, &standing, &ground),
        "a lion on the ridge at {ridge:.0} is met by it"
    );
    let hop = Lion::new(1621.0, ridge - 40.0, props);
    assert!(gadget_touches("DRABINKA", SNAKE_LADDER, &hop, &ground), "and a body in its art off that ridge");
    // The two routes of 2026-12-04, on the level's own ground: the
    // apex of a jump off the SEP's platform is inside its ladder's
    // art, and standing on the walkway asks the ladder the level
    // hangs across it.
    let (_, plat) = ground.surface_below(210.0, 300.0, 500.0).expect("the platform under the SEP's ladder");
    let sep = Lion::new(210.0, plat - 113.0, props);
    assert!(gadget_touches("DRABINKA", SEP_LADDER, &sep, &ground), "its platform's jump still rolls it down");
    let walk = Lion::new(1350.0, 569.0, props);
    assert!(
        gadget_touches("DRABINKA", TERRACE_LADDER, &walk, &ground),
        "standing on the walkway still pulls its ladder down"
    );
}

/// THE PLATFORM A LADDER HANGS ACROSS IS THE ONE UNDER THE BODY THAT ASKS
/// IT (2026-12-05, the user at the same level: "ladder behind snake still
/// fall down when lion jump to it direction"). Behind the snake at
/// (1190,650) — the snake the level puts beside its watering can, the
/// `GRABOBJ` at (1250,670) — stands the ladder at (1350,505), hung across
/// the walkway `(1294,569)-(1361,569)`. The walkway lies 14 px under the
/// stowed bundle, so 2026-12-04's law answers a lion standing on IT; what
/// that law never said is that a lion anywhere near the ladder answers it.
/// The valley floor under that walkway is 121 px lower again, and a lion
/// jumping off the valley floor is not at the level the ladder hangs
/// across: the level put its route one storey above him. The reading this
/// narrows is the same 2026-12-04 sentence: "the platform below, where the
/// level put one within a jump" is the platform UNDER THE BODY, not any
/// platform under the ladder.
#[test]
fn the_ladder_across_the_walkway_is_not_asked_from_the_valley_floor_under_it() {
    let level = zaria02();
    let ground = zaria02_terrain(&level);
    let props = Tunables::default();
    // The two levels at this ladder's own column: the walkway it hangs
    // across, and the valley floor 121 px under that.
    let (_, walk) = ground.surface_below(1330.0, 500.0, 600.0).expect("the walkway it hangs across");
    let (_, valley) = ground.surface_below(1330.0, 600.0, 800.0).expect("the valley floor under it");
    assert!(valley - walk > 100.0, "the level's two levels here are {:.0} px apart", valley - walk);

    // His held jump off the valley floor carries his feet INTO this ladder's
    // art — the geometry meets him at the apex — and that is what rolled it
    // down. The ground he stands on is what refuses.
    for line in [valley - 80.0, valley - 95.0, valley - 113.0] {
        let mut lion = Lion::new(1380.0, line, props);
        lion.speed_down = -20.0;
        assert!(
            !stands_on_the_platform_it_hangs_over(TERRACE_LADDER, &lion, &ground),
            "the ground under a body at ({:.0},{line:.0}) is its own valley floor, not the walkway",
            lion.centre,
        );
        assert!(
            !gadget_touches("DRABINKA", TERRACE_LADDER, &lion, &ground),
            "a body at ({:.0},{line:.0}) — its own jump off the valley floor — rolled this ladder down",
            lion.centre,
        );
    }
    // The walkway IS the platform it hangs across: standing on it asks, and
    // so does the jump off it — 2026-12-04's route, unchanged. (The x is
    // ON the walkway: the level's line ends at 1361, and a body past its
    // edge stands on nothing.)
    let walk_lion = Lion::new(1350.0, walk, props);
    assert!(stands_on_the_platform_it_hangs_over(TERRACE_LADDER, &walk_lion, &ground));
    assert!(gadget_touches("DRABINKA", TERRACE_LADDER, &walk_lion, &ground));
    let mut hop = Lion::new(1330.0, walk - 60.0, props);
    hop.speed_down = -20.0;
    assert!(gadget_touches("DRABINKA", TERRACE_LADDER, &hop, &ground), "and the jump off that walkway");
}

#[test]
fn a_jump_tap_asks_the_rope_and_the_ladder_alike() {
    // Both hang over a route and both are asked by tapping them on the
    // way up — one rule for the two climbables. (The ladder's
    // arc-only reading is what this replaces; `gadget_touches` carries
    // the records it overrode.)
    let mut at_rope = Lion::new(550.0, 590.0, Tunables::default());
    at_rope.speed_down = -300.0;
    assert!(!at_rope.launched);
    assert!(gadget_touches("LINA", ROPE, &at_rope, &no_ground()));
    let mut at_ladder = lion_on_ladder();
    at_ladder.speed_down = -300.0;
    assert!(gadget_touches("DRABINKA", LADDER, &at_ladder, &no_ground()));
}
#[test]
fn the_catapult_launch_arc_unrolls_the_ladder_too() {
    let mut lion = lion_on_ladder();
    let props = Tunables::default();
    lion.launch(props.fling_velocity, props.fling_drift_across);
    assert!(lion.launched, "the fling marks the arc");
    assert!(gadget_touches("DRABINKA", LADDER, &lion, &no_ground()));
}
#[test]
fn the_catapult_needs_a_landing_from_above() {
    let cat = (293.0, 566.0, 329.0, 642.0);
    let mut falling = Lion::new(310.0, 580.0, Tunables::default()); // feet just past the top edge
    falling.speed_down = 300.0;
    assert!(gadget_touches("KATAPULT", cat, &falling, &no_ground()));
    let rising = Lion::new(310.0, 580.0, Tunables::default());
    assert!(
        !gadget_touches("KATAPULT", cat, &rising, &no_ground()),
        "running into the plant from the side does nothing"
    );
}

// The mid-map PALMA at (820,435): its unmirrored rest-frame art
// box — the same geometry `gadget_box` yields and the renderer
// draws. (The other two palms are the MIRRORED `palml` variant;
// their boxes live on the other side of `pos`, see the
// mirror test below.)
const PALMA_BOX: (f32, f32, f32, f32) = (826.0, 447.0, 920.0, 551.0);
#[test]
fn the_palm_sway_starts_on_real_contact_not_near_it() {
    // Feet still above the crown: the old 58 px halo would have
    // rustled it already — now nothing happens until he touches.
    let above = Lion::new(873.0, 400.0, Tunables::default());
    assert!(!gadget_touches("PALMA", PALMA_BOX, &above, &no_ground()));
    // Just short of the crown's side: the old 25 px slack would
    // have answered too.
    let beside = Lion::new(960.0, 500.0, Tunables::default());
    assert!(!gadget_touches("PALMA", PALMA_BOX, &beside, &no_ground()));
    // A real brush starts it.
    let brushing = Lion::new(873.0, 460.0, Tunables::default());
    assert!(gadget_touches("PALMA", PALMA_BOX, &brushing, &no_ground()));
}
