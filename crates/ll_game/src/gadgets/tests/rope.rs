//! The rope: the line its picture draws, the bump and the bend it
//! carries him along, what it asks where its picture is tied, and the
//! three deflections that answer three places.

use super::*;

/// The ask, up to the tick it lands: a body at `x` CROSSING the
/// rope's line with fall on him. `from_placed` at rest, one step
/// with his feet above the line (which asks nothing at any x), then
/// the crossing. `bend_middle` is where this fixture's picture
/// bends; x=500 and x=620 are its ties, where nothing bends.
fn crosses_the_line(object: &PlacedObject, across: f32, props: &Tunables) -> (Gadget, Lion) {
    let mut gadget = Gadget::from_placed(0, object, *props).expect("the rope is built");
    let mut lion = Lion::new(across, 210.0, *props);
    lion.speed_down = 400.0;
    spring_the_rope(&mut gadget, object, None, &mut lion, props);
    assert_eq!(gadget.state_index(), 0, "a body ABOVE the line is never the ask");
    lion.foot_line = 236.0;
    spring_the_rope(&mut gadget, object, None, &mut lion, props);
    (gadget, lion)
}

/// THE ROPED SPRING (the user, 2026-12-04: "line on the top should
/// work like trampoline, throw lion up sync with animation"). The
/// landing on the middle of the line asks `[A_IDLE] A_JUMP2(1)=
/// K_GEN2`; the rope keeps the lion on its line through the sag,
/// and the impulse arrives ON THE RECOIL ROW of its own gesture —
/// the row its art draws the head above the anchor — never before
/// it. Then the gesture re-arms on its own `AC_BREAK_NEXT`.
#[test]
fn the_rope_throws_the_lion_that_falls_on_the_middle_of_its_line() {
    let object = rope();
    assert!(is_gadget(&object), "the keyed `[A_IDLE] A_JUMP2(1)=K_GEN2` is the same winding-up");
    let props = Tunables::default();
    assert!(
        Gadget::from_placed(0, &object, props).is_some_and(|gadget| gadget.held()),
        "its rest frame holds behind the keyed starts"
    );

    // The ask is a body CROSSING the line with fall on him: above
    // the line nothing was asked, and the crossing reaches `A_JUMP2`.
    let across = bend_middle(&object, &props);
    let (mut gadget, mut lion) = crosses_the_line(&object, across, &props);
    assert_eq!(gadget.state_index(), 2, "the crossing asks `[A_IDLE] A_JUMP2(1)=K_GEN2`");
    assert!(gadget.winding(), "and the rope takes him: the throw waits for its own art");
    let surface_line = line_under(&object.collision, across, line_runs_to(&object.collision, props.spring_stop))
        .expect("the line is under him")
        .0;
    assert!(
        (lion.foot_line - surface_line).abs() < 0.01 && lion.speed_down == 0.0,
        "held on the line, not thrown on the landing tick"
    );

    // The rows play: through the bend nothing throws, and the
    // release lands on the record's own recoil row (row 5 of six).
    let sag: f32 = object.anims[2].timeline[..4].iter().map(|(_, delay, _)| row_seconds(*delay, TIME_FEED_SCALE)).sum();
    let recoil = row_seconds(200, TIME_FEED_SCALE);
    let cycle = rows::object_span_seconds(&object.anims[2], TIME_FEED_SCALE);
    let mut thrown_at = None;
    let mut clock = 0.0;
    while clock < cycle + PHYS_DT {
        gadget.step(&object, PHYS_DT);
        clock += PHYS_DT;
        if clock < sag {
            assert!(!gadget.take_fling(), "no throw while the line is still bending under him");
        }
        if gadget.take_fling() && thrown_at.is_none() {
            rope_throw(&gadget, &object, None, &mut lion, &props);
            thrown_at = Some(clock);
        }
    }
    let at = thrown_at.expect("the gesture throws once");
    assert!(
        (sag - PHYS_DT..sag + recoil + PHYS_DT).contains(&at),
        "let go on its recoil row, within the tick the clock steps at: {at:.3} s into a {cycle:.3} s cycle"
    );
    let lift = props.rope_bounce;
    assert_eq!(lion.speed_down, -lift, "and the throw is the rope's own bump at {lift} px/s");

    // The gesture ends back at the rest, so a rope that has thrown
    // is waiting for the next body — a trampoline re-arms.
    gadget.step(&object, cycle * 2.0);
    assert_eq!(gadget.state_index(), 0, "`A_JUMP2` → `A_IDLE` on its own `AC_BREAK_NEXT` row");
    assert!(gadget.held(), "and holds its rest frame for the next ask");
}

/// The rope mid-throw: the fixture crossed, was taken, and was run
/// through its own gesture to the impulse — the lion leaves it at
/// his feet on the line, going up at the rope's bump.
fn rope_mid_throw(object: &PlacedObject, props: &Tunables) -> (Gadget, Lion) {
    let (mut gadget, mut lion) = crosses_the_line(object, bend_middle(object, props), props);
    let cycle = rows::object_span_seconds(&object.anims[2], TIME_FEED_SCALE);
    for _ in 0..(cycle / PHYS_DT) as u32 + 2 {
        gadget.step(object, PHYS_DT);
        if gadget.take_fling() {
            rope_throw(&gadget, object, None, &mut lion, props);
            break;
        }
    }
    (gadget, lion)
}

/// The middle of that part of the line — where a run on the rope
/// starts, and what the fixtures cross it at.
fn bend_middle(object: &PlacedObject, props: &Tunables) -> f32 {
    let bounce = bouncable(object, props);
    (bounce.start() + bounce.end()) * 0.5
}

/// What a run on the rope IS: the engine's own loop, `Lion::step`
/// with `input` held, the rope answering in the engine's own order,
/// over the ground the level wrote under it. Starts from the throw.
struct RopeRun {
    /// Where the line took him, in order — first the throw he starts
    /// from, then every further taking.
    caught: Vec<f32>,
    /// The highest point above the line any of it carried.
    apex: f32,
    /// Where the level's own ground caught him, `None` if the run
    /// never ended.
    floor: Option<f32>,
}

fn run_on_rope(
    object: &PlacedObject,
    art: Option<&crate::rope_art::RopeArt>,
    props: &Tunables,
    input: &StepInput,
) -> RopeRun {
    let (mut gadget, mut lion) = rope_mid_throw(object, props);
    let terrain = Terrain::from_polylines(&[floor_under_rope()], 600.0);
    let surface_line = line_under(&object.collision, lion.centre, line_runs_to(&object.collision, props.spring_stop))
        .expect("the line is under him")
        .0;
    let mut run = RopeRun { caught: vec![lion.centre], apex: 0.0, floor: None };
    for _ in 0..(12.0 / PHYS_DT) as u32 {
        if step_together(&mut lion, input, &terrain, &mut gadget, object, art, props) {
            run.caught.push(lion.centre);
        }
        run.apex = run.apex.max(surface_line - lion.foot_line);
        if lion.on_level_ground() {
            run.floor = Some(lion.foot_line);
            break;
        }
    }
    run
}

/// THE BUMP IS ALONG THE LINE, AND ITS HOLD IS A SURFACE, NOT A
/// PIN (the user, at this rope: "jumping on rope works only when
/// lion is in place, any move and fall down", and four reports later
/// the other half of it: "when im pressing button forward on rope
/// lion barerly moving forward" / "when lion is bumped up it should
/// works similar like during jump in air"). Both are about the same
/// mechanism and both are now true: the throw carries no sideways
/// speed — `A_JUMP2` is a line bending back up and has no sideways
/// half, so he leaves going straight up (`speed_across == 0` at the recoil
/// row) — and while its rows run his key answers, because what the
/// hold keeps under him is the authored LINE, not the x that took
/// him. Measured here at the engine's clock, from the middle of the
/// bend with a direction held the whole time: he walks 18 px along
/// the line through one hold and is let go at the x he reached
/// (659 → 641 here), with `speed_across == 0`; if he reaches the end of the
/// record's line first the cycle completes into nothing
/// (`rope_throw`'s own word) and the fall takes him.
#[test]
fn the_ropes_bump_is_vertical_and_its_hold_walks_with_him() {
    let object = rope();
    let props = Tunables::default();
    let (mut gadget, mut lion) = crosses_the_line(&object, bend_middle(&object, &props), &props);
    assert!(gadget.winding(), "the bend takes a body with a key on him the same as a still one");
    let caught_at = lion.centre;

    let terrain = Terrain::from_polylines(&[floor_under_rope()], 600.0);
    let walk = StepInput { dir: -1, push: -1, ..StepInput::default() };
    let cycle = rows::object_span_seconds(&object.anims[2], TIME_FEED_SCALE);
    let mut thrown = None;
    let mut walked: f32 = 0.0;
    for _ in 0..(cycle / PHYS_DT) as u32 + 2 {
        step_together(&mut lion, &walk, &terrain, &mut gadget, &object, None, &props);
        walked = walked.max(caught_at - lion.centre);
        if lion.speed_down < 0.0 {
            thrown = Some((lion.centre, lion.speed_across));
            break;
        }
    }
    assert!(walked >= 10.0, "a held key answered through the hold and moved him {:.0} px along the line", walked);
    let (at, vx) = thrown.expect("the gesture reaches its recoil row while he is still on the line");
    assert!(
        at < caught_at - 10.0,
        "he is let go where he has walked to, not where the line took him: {caught_at:.1} → {at:.1}"
    );
    assert_eq!(vx, 0.0, "the bump carries no sideways speed");
}

/// A LION WALKING ON A ROPE IS CARRIED ALONG IT, AND THE ENDS LET
/// HIM THROUGH (the user, 2026-12-04, several reports at one rope:
/// "jumping on rope works only when lion is in place, any move and
/// fall down", then "as long as index keeps bouncing around middle it
/// shouldnt fall", then "before first knot and after last knot line
/// should be penetrable and lion shouldnt bounce", and last "when im
/// pressing button forward on rope lion barerly moving forward"). At
/// the engine's own clock, over the level's own platform: the bend
/// takes him, his key answers through the hold, the line he was taken
/// on carries him to its end, and there the picture lets him through
/// and the level's ground takes him — the cycle completing into
/// nothing rather than throwing him off. Measured at these numbers:
/// taken at x≈659, thrown up 23 px, and down on the platform the
/// level wrote at y≈435. The tie end is the same law in the other
/// direction; `the_ropes_line_asks_nothing_where_its_picture_is_tied`
/// is that half.
#[test]
fn a_running_lion_bounces_along_the_bend_and_its_tie_lets_him_go() {
    let object = rope();
    let props = Tunables::default();
    let walk = StepInput { dir: -1, push: -1, ..StepInput::default() };
    let run = run_on_rope(&object, None, &props, &walk);
    let first = *run.caught.first().expect("the bend takes a falling body");
    let (_, at) = line_under(&object.collision, first, line_runs_to(&object.collision, props.spring_stop))
        .expect("the rope's line runs under its own taking");
    assert!(
        (props.spring_start..=props.spring_stop).contains(&at),
        "the taking at x={first:.0} is not on the part of the line that bends"
    );
    assert!(run.apex > 5.0, "the rope threw him: {:.0} px up", run.apex);
    let floor = run.floor.expect("the line ends and the level's own platform is under it — the walk ends on ground");
    assert!(floor > 400.0, "he came down at y={floor:.0}, not on the ground the level wrote under the rope");
}

/// …AND A LION WHO IS NOT WALKING IS NEVER DROPPED (the same second
/// report: "as long as i keeps bouncing around middle it shouldnt
/// fall"). Same loop, no key: the rope takes him, throws him, and
/// its own records re-arm it — the next fall asks it again, at the
/// same place, as long as the run goes on. His air is free now (the
/// 2026-12-04 law, `rope_throw`), and this is what says the free air
/// costs nothing when he asks nothing: standing, he is never dropped.
#[test]
fn a_lion_at_rest_bounces_on_the_rope_for_as_long_as_he_stays_on_it() {
    let object = rope();
    let props = Tunables::default();
    let run = run_on_rope(&object, None, &props, &StepInput::default());
    assert!(
        run.caught.len() >= 10,
        "standing on the bend he was taken {} times in twelve seconds — the rope should never let him go",
        run.caught.len()
    );
    assert!(run.floor.is_none(), "the level's ground never took him: y={:?}", run.floor);
}

/// …AND THE BUMP IS UNDER HIS OWN JUMP (the same report: "rope
/// trampoline throw lion to high"). A spring that out-throws a jump
/// is a launch: the player leaves the line instead of staying on it.
#[test]
fn the_ropes_bump_stays_under_his_own_jump() {
    let object = rope();
    let props = Tunables::default();
    let run = run_on_rope(&object, None, &props, &StepInput::default());
    assert!(run.apex > 5.0, "a bump, not a stand: {:.0} px up", run.apex);
    let jump_high = props.jump_velocity * props.jump_velocity / (2.0 * props.gravity_rise);
    assert!(
        run.apex < jump_high,
        "the rope carried him {:.0} px above its line, past the {jump_high:.0} px his own jump reaches",
        run.apex
    );
}

/// THE TIES ARE SILENT (the user, 2026-12-04: "in context o line
/// only middle part of them shoud throw lion, in place when it is
/// scraped, rest of line should not invoke animation and throwing",
/// and in play at the same rope: "before first knot and after last
/// knot line should be penetrable and lion shouldnt bounce"). Where
/// the picture is tied to its anchor, the same fall asks nothing at
/// all: no gesture, no hold, no throw. Where it BENDS it asks — the
/// same line, the same fixture.
#[test]
fn the_ropes_line_asks_nothing_where_its_picture_is_tied() {
    let object = rope();
    let props = Tunables::default();
    let cycle = rows::object_span_seconds(&object.anims[2], TIME_FEED_SCALE);
    let bend = bouncable(&object, &props);
    for across in [500.0, *bend.start() - 3.0] {
        let (mut gadget, mut lion) = crosses_the_line(&object, across, &props);
        for _ in 0..(cycle / PHYS_DT) as u32 + 4 {
            gadget.step(&object, PHYS_DT);
            spring_the_rope(&mut gadget, &object, None, &mut lion, &props);
            if gadget.take_fling() {
                rope_throw(&gadget, &object, None, &mut lion, &props);
            }
        }
        assert_eq!(gadget.state_index(), 0, "the fall at x={across} never asked its `A_JUMP2`");
        assert!(!gadget.winding(), "the fall at x={across} was never caught");
        assert!(lion.speed_down > 0.0, "the fall at x={across} is still falling — the picture let it through");
    }
    // And the bend of the same line does ask it: the ties are a part
    // of the line, not a different rule.
    let (gadget, _) = crosses_the_line(&object, bend_middle(&object, &props), &props);
    assert_eq!(gadget.state_index(), 2, "the bend of the same line asks");
}

/// WHERE THE PICTURE BENDS IS WHAT THE ART DRAWS (2026-12-04, the
/// user at this rope: "before first knot and after last knot line
/// should be penetrable"). `SPRING_START` is not a typed number: it
/// is what ZARIA.02's own rope art says, so this reads the cooked
/// sheet back. `jrope_bat1` frame 0 is the line AT REST: the record
/// places it at pos (490,230) with `source_anchor` (14,·), so its
/// first column stands at world x=476. The thick blobs in it —
/// columns of ink far deeper than the drawn line's own 5-6 px — are
/// where it is tied and where its segments meet: x≈491-501,
/// 613-623, 799-805, 904-922. The level authored its surface as
/// x=490..695, so the FIRST of those knots stands inside the
/// record's own line, and everything left of it is the tie into the
/// ground polyline that ends at x=495. The part this engine throws
/// from therefore begins at that knot's far edge — and this refuses
/// the constant if either the art or the constant moves.
#[test]
fn the_ropes_spring_span_is_what_its_art_draws() {
    let sheet =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02/sheets/jrope_bat1.png");
    use image::GenericImageView as _;
    let img = image::open(&sheet).expect("the cooked rope sheet is an input this repository carries");
    let frame = image::imageops::crop_imm(&img, 0, 0, 460, 63);
    let deep = |across: u32| (0..63).filter(|line| frame.get_pixel(across, *line).0[3] > 40).count() >= 16;
    let mut blobs: Vec<(u32, u32)> = Vec::new();
    for across in 0..460 {
        if !deep(across) {
            continue;
        }
        match blobs.last_mut() {
            // A knot is read THROUGH the 1-2 px of line between the
            // rows of its wrapping, not as several knots.
            Some(blob) if across <= blob.1 + 4 => blob.1 = across,
            _ => blobs.push((across, across)),
        }
    }
    let knots: Vec<(u32, u32)> = blobs.iter().filter(|blob| blob.1 - blob.0 >= 4).copied().collect();
    assert!(knots.len() >= 3, "the drawn rope's knots are not there to measure: {blobs:?} in {}", sheet.display());
    // The frame's own `source_anchor` is (14,·) at pos (490,230), so
    // column 0 of the picture stands at world x=476.
    let world: Vec<(f32, f32)> =
        knots.iter().map(|(start, end)| (476.0 + *start as f32, 476.0 + *end as f32)).collect();

    // The blob standing ON the record's own first point is not a
    // knot: it is the line tied to the level's ground, whose polyline
    // ends at x=495. The first knot clear of that tie is the
    // boundary of what bends.
    let object = rope();
    let props = Tunables::default();
    let (left_edge, right_edge) = (object.collision[0].left as f32, object.collision[1].left as f32);
    let first_knot =
        world.iter().find(|(start, _)| *start > left_edge + 20.0 && *start < right_edge).copied().unwrap_or_else(
            || {
                panic!(
                    "no knot stands inside the line this level wrote ({left_edge}..{right_edge}): the picture reads {blobs:?} in {}",
                    sheet.display()
                )
            },
        );
    let asked_from = left_edge + props.spring_start * (right_edge - left_edge);
    assert!(
        (asked_from - first_knot.1).abs() <= 3.0,
        "the ask begins at x={asked_from:.1}, but the picture bends only past x={:.1} — its knots moved, or the constant did",
        first_knot.1
    );
    // …and the ask ENDS at the picture's next knot, which stands past the
    // point the record stopped writing (2026-12-04, the user's drawing of
    // this same picture with a red line at each free knot; the law is on
    // `SPRING_STOP` and the reading on `line_under`).
    let asked_to = left_edge + props.spring_stop * (right_edge - left_edge);
    let next_knot = world.iter().find(|(start, _)| *start > right_edge).copied().unwrap_or_else(|| {
        panic!(
            "no knot stands past this level's line end ({right_edge}): the picture reads {blobs:?} in {}",
            sheet.display()
        )
    });
    assert!(
        props.spring_stop > 1.0,
        "the record's line ends INSIDE the drawn sag, so its own far point cannot be the last thing the rope throws from"
    );
    assert!(
        (asked_to - next_knot.0).abs() <= 3.0,
        "the ask ends at x={asked_to:.1}, but the picture stops bending at x={:.1} — its knots moved, or the constant did",
        next_knot.0
    );
}

/// Which state of a rope a key of its rest state leads to — the record
/// writes the key on the rest state's side of the hand-back, so a
/// state never names the key that asks for it.
fn rope_state_for_key(object: &PlacedObject, key: &str) -> usize {
    let target = object.anims[0]
        .transitions
        .iter()
        .find(|(_, written_key)| written_key == key)
        .map(|(props, _)| props.clone())
        .unwrap_or_else(|| panic!("the record writes no key {key}"));
    object
        .anims
        .iter()
        .position(|anim| anim.state == target)
        .unwrap_or_else(|| panic!("the key {key} leads to `{target}`, which this record does not draw"))
}

/// THE SURFACE A ROPE GIVES IS THE LINE ITS OWN PICTURE DRAWS, not the
/// two-point array its record writes (2026-12-04, the user at this rope:
/// "bumping surface shouldnt by flat it should follow the line
/// shape(be lower)"). Measured off ZARIA.02's OWN sheets, at its OWN
/// record: the rest row hangs BELOW the authored line at every x of the
/// bend, and what the engine stands a body on is that drawn line, not
/// the straight one. The numbers are the picture's, asserted as this
/// repository's pin (cross-checked the same day): at across=711 the line the
/// record wrote is y=230 and the rope's art draws its upper edge at
/// y=253, so a lion let fall there must be caught at the picture, ~23 px
/// under the record. `rope_art::surface` is the only reading of it and
/// this pin is what refuses the two drifting apart.
#[test]
fn the_ropes_surface_is_the_line_its_picture_draws() {
    let level = zaria02();
    let object = zaria02_rope(&level);
    let sheets = zaria02_sheets(&level);
    let art = zaria02_rope_art(&level, &sheets);
    let props = Tunables::default();

    // The picture's own numbers first: what its rest row and its deepest
    // row are, against the line the record wrote.
    let (record_line, rest_line, bed_line) = the_pictures_line_hangs_below_the_records(object, &art);

    // The bed gives further still: the deepest row of the format that
    // answers there hangs below the rest line. That row, not a typed
    // sag, is how far a body may be carried down.
    let asked_state = rope_state_for_key(object, deflection_ask(object, Some(&art), 711.0));
    let bed_frame = (0..8usize)
        .max_by_key(|frame| art.row(asked_state, *frame).map_or(0.0, |row| row.at(711.0).unwrap_or(0.0)) as i32)
        .unwrap();
    let deepest_row =
        art.row(asked_state, bed_frame).and_then(|row| row.at(711.0)).expect("the format's deepest row reaches this x");
    assert!(
        (deepest_row - bed_line).abs() <= 0.01,
        "the format `{}` answering x=711 draws its deepest row at y={deepest_row:.0}; the bed read there was line={bed_line:.0}",
        object.anims[asked_state].state
    );

    // And the engine stands a body on THAT line and carries him along
    // it. A lion let fall at the middle of the bend with no key on him:
    // his feet start above the record's line, so only a surface below
    // the picture's rest line can catch him — and where he is caught,
    // and how far he is carried, is that surface, not the record's.
    let mut lion = Lion::new(711.0, rest_line - 3.0, props);
    let mut gadget = Gadget::from_placed(0, object, props).expect("the rope is built");
    spring_the_rope(&mut gadget, object, Some(&art), &mut lion, &props);
    assert!(!gadget.winding(), "a body above the line with no fall on him is never the ask");
    lion.speed_down = 60.0;
    lion.foot_line += 6.0; // six rows of fall, and his feet are through the picture's line
    spring_the_rope(&mut gadget, object, Some(&art), &mut lion, &props);
    assert!(
        gadget.winding(),
        "a body at y={:.0}, above the picture's rest line (y={rest_line:.0}), was not caught by it — the surface is not the picture's",
        lion.foot_line
    );
    assert!(
        (lion.foot_line - rest_line).abs() <= 1.0,
        "the rope caught him at y={:.0}; the picture draws its rest line at y={rest_line:.0} and the record's line is y={record_line:.0}",
        lion.foot_line
    );
    let mut deepest = lion.foot_line;
    for _ in 0..40 {
        carry_on_rope(&mut gadget, object, Some(&art), &mut lion, &props);
        deepest = deepest.max(lion.foot_line);
        gadget.step(object, PHYS_DT);
    }
    assert!(
        (deepest - bed_line).abs() <= 2.0,
        "the hold carried him to y={deepest:.0}; the row this cycle draws is y={bed_line:.0} — the hold is not following the picture"
    );
}

/// THE THREE FORMATS ARE NOT ONE FORMAT — which of them answers is
/// decided by where he landed (2026-12-04, the same words: "in cooked
/// graphic there are 3 rope deflection formats that should be different
/// dependly of possition"). ZARIA.02 draws the same gesture at three
/// places in the bend and its record gives the three states three keys
/// with identical row timelines, so this choice cannot change any cycle
/// timing — it only chooses which picture the cycle draws. What the
/// engine asks for is the format whose drawn bend stands nearest the
/// landing, never a left-to-right order the art does not have.
#[test]
fn the_ropes_three_deflections_answer_three_places() {
    let level = zaria02();
    let object = zaria02_rope(&level);
    let sheets = zaria02_sheets(&level);
    let art = zaria02_rope_art(&level, &sheets);

    // The three states of this level's rope, found by their keys, not
    // by index: index 1 of `anims` is `A_DEAD` here.

    let asked_by = |key: &str| (rope_state_for_key(object, key), key.to_string());
    let left = asked_by("K_GEN3");
    let middle = asked_by("K_GEN2");
    let right = asked_by("K_GEN1");
    assert_ne!(left.0, middle.0);
    assert_ne!(middle.0, right.0);

    // Each is the answer where its own bend stands, and nowhere else:
    // its sheet's deepest row bends at `bend(...)`, and that x is what
    // asks for it.
    for (across, state) in [(640.0f32, left.0), (712.0, middle.0), (770.0, right.0)] {
        let asked = deflection_ask(object, Some(&art), across);
        assert_eq!(
            Some(asked),
            Some(
                object.anims[0]
                    .transitions
                    .iter()
                    .find(|(props, _)| *props == object.anims[state].state)
                    .map(|(_, written_key)| written_key.as_str())
                    .unwrap()
            ),
            "at x={across} the engine asks {asked} — the format whose bend stands there draws state {state} (`{}`), bend {:?}",
            object.anims[state].state,
            art.bend(state)
        );
    }
    assert_ne!(deflection_ask(object, Some(&art), 640.0), deflection_ask(object, Some(&art), 770.0));
    assert_ne!(deflection_ask(object, Some(&art), 712.0), deflection_ask(object, Some(&art), 770.0));

    // The choice cannot move a cycle: the three rows are one timeline
    // and all three hands.
    let timeline = |index: usize| object.anims[index].timeline.clone();
    assert_eq!(timeline(left.0), timeline(middle.0));
    assert_eq!(timeline(middle.0), timeline(right.0));
    for index in [left.0, middle.0, right.0] {
        assert_eq!(
            object.anims[index].transitions.len(),
            1,
            "state {} hands back more than one way",
            object.anims[index].state
        );
        assert_eq!(
            object.anims[index].transitions[0].0, "A_IDLE",
            "state {} does not hand back to the rest state",
            object.anims[index].state
        );
    }

    // No art, no choice: the one key the level's second state answers.
    assert_eq!(deflection_ask(object, None, 712.0), "K_GEN2");
}
