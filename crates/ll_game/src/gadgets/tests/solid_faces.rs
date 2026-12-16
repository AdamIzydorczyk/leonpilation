//! ENA.03's named families: the wall and its marked target read
//! whole, the faces its states write and follow state by state, the
//! bolts that loosen one row at a time, and ground lines solid along
//! a slope.

use super::*;

/// With the backdrops off the ground IS the level, so its lines have
/// to be solid: every step of a slope covered, nothing drawn off the
/// line. One rectangle per endpoint pair — the old draw — turns a
/// slope into a filled block instead.
#[test]
fn ground_lines_are_solid_along_a_slope() {
    let pt = |across: i32, line: i32| ll_format::manifest::PointI32 { left: across, top: line };
    let rects = ground_line_rects(&[vec![pt(0, 100), pt(40, 120), pt(40, 150)]]);
    // Every column of the slope has a cell, and that cell sits on the
    // line it belongs to.
    for across in 0..=40 {
        let cell =
            rects.iter().find(|rect| rect[0] <= across as f32 && rect[0] + rect[2] > across as f32 && rect[3] == 1.0);
        let Some([_, line, ..]) = cell else {
            panic!("gap in the line at x={across}");
        };
        let want = 100.0 + 20.0 * (across as f32 / 40.0);
        assert!((line - want).abs() <= 1.0, "cell at x={across} sits at {line}, off the line ({want})");
    }
    // Same down a vertical run.
    for line in 120..150 {
        assert!(
            rects.iter().any(|rect| rect[2] == 1.0 && rect[1] <= line as f32 && rect[1] + rect[3] > line as f32),
            "gap in the vertical run at y={line}"
        );
    }
    // A flat run stays one rectangle — no need to walk it.
    let flat = ground_line_rects(&[vec![pt(0, 100), pt(300, 100)]]);
    assert_eq!(flat.len(), 1, "an axis-aligned run is one rectangle");
    assert_eq!(flat[0], [0.0, 100.0, 300.0, 1.0]);
}

// ————— THE WALL AND ITS MARKED TARGET (the v0.4 order's C2b) —————

/// THE SET PIECE IS NAMED BY KIND, AND NOTHING ELSE IS CLAIMED WITH IT:
/// the wall's claim is its own gate word, the target's is the family
/// name — its shape (a first state keyed to start) is the same one
/// ZARIA.02's plants write, and shape alone would claim animals and
/// props this engine drives elsewhere. Measured over the whole bundle,
/// exactly these two placements are machines: the `GLAZ` glass face
/// draws `SOLID2` but writes no gate and no keyed line, and the
/// painted `ANIBACK` rocks write nothing an ask answers — neither is
/// claimed, neither stands a face.
#[test]
fn the_wall_and_its_marked_target_are_named_families_the_glass_beside_them_is_not() {
    let level = ena03_records();
    let placed = |kind: &str| {
        level
            .manifest
            .objects
            .iter()
            .find(|object| object.kind == kind)
            .unwrap_or_else(|| panic!("ENA places its {kind} (the records name it)"))
    };
    assert!(
        is_gadget(placed("SKALA")),
        "the crumble-owning wall waits behind its own `K_GEN1` gate: a machine by its record"
    );
    assert!(
        is_gadget(placed("SKALA_A")),
        "the marked target's keyed chain is the second spelling, claimed by the family name"
    );
    assert!(!is_gadget(placed("GLAZ")), "the glass writes a `SOLID` word and no ask — it stays picture");
    assert!(!is_gadget(placed("ANIBACK")), "the painted rocks answer nothing and are nothing");
    // The engine's own machine list, not the shape alone: `KORONA`
    // reads as a machine by shape — its `A_IDLE` really is gated —
    // and `level_build::level_gadgets` already knows that one belongs
    // to `Crown`. What this level arms as machines is the wall, its
    // marked target, and the mount the reins answer (the C4 family).
    // Staying out of that list is not the same as standing nothing: the
    // glass and the painted things own no ask, and the `SOLID2` words
    // they do write stand faces all the same — the face law below owns
    // that half, and it asks the word, not the machine list.
    let air = crate::level_build::the_air_the_level_authors(&level.manifest);
    let owners = crate::level_build::ownership(
        &level.manifest.objects,
        air,
        crate::level_build::the_water_the_level_authors(&level.manifest),
    );
    let claimed = crate::level_build::level_gadgets(&level.manifest.objects, &owners, Tunables::default())
        .into_iter()
        .map(|gadget| level.manifest.objects[gadget.src_index].kind.to_lowercase())
        .collect::<Vec<_>>();
    assert_eq!(
        claimed,
        vec!["konik", "skala_a", "skala"],
        "the wall, its marked target and the mount are the level's whole machine list — the crown reads as a machine by shape but `level_gadgets` already gives it to `Crown`, and no glass, rock or painted thing appears at all"
    );
}

/// THE WALL STANDS THE FACES ITS STATES WRITE, AND THE FACES FOLLOW
/// THE STATES (the C2b law): `SKALA` at (1896,704) rests on `A_RUN` —
/// a `SOLID2` state whose 138×488 picture hangs at source anchor
/// (89,667), so its box is x=1807..1945, y=37..525. While a wall rock
/// STANDS — any state before the last — its faces are the COLUMN the
/// art frames: two faces from the top of the map to the bottom of the
/// picture (`close_the_column`, the owner's blocking ruling of
/// 2026-12-15, docs/JOURNAL.md — the silhouette's stepped waist used
/// to let a body wrap around it and a 17 px gap to the roof let him
/// rise over it). The EAST line is the art's own outer edge, x=1945;
/// the WEST line is the west edge of the `RBLOK` stair the level stands
/// in front of the wall, x=1563 — the passage as the level draws it
/// closed, not the 138 px the one picture happens to be (`stair_west_-
/// line`, the owner's three blocking lines at this wall of the same
/// day, docs/JOURNAL.md; every stair NO wall stands in still holds
/// nothing). A met bolt answers its gate; the wall then LOOSENS one row
/// of its own standing cycle per bolt — parked at its `A_RUN` rows, the
/// base slab out a little further at every tap and the closed column
/// standing all the while — and only the fifth bolt takes the record's
/// hand-off to `A_DESTROY` (the wider 198×441 crumble, its box
/// x=1815..2013, y=83..524 — its `sample=` row asks `walisie.wav` at
/// its first row, the sound law this engine already runs), and that
/// fall runs with no cut in it (`WALL_CRUMBLE_SHOTS`, the law and its
/// measurement at this art of the same day — pinned by
/// `the_wall_loosens_one_row_per_bolt_until_the_fifth_brings_the_-
/// fall` beside this one). `A_IDLE` — the 324×183 rubble,
/// x=1716..2040, top y=519 — is the terminal picture: it is down, so
/// its own 17 faces stand at the pile's slope (x=1892 at its crown)
/// and at its buried base (x=1716 from y=610), and the passage is open
/// above them. Every boundary swaps exactly the faces of the state it
/// lands on, no face accumulating, none left behind. After the crumble
/// a body at the water's line swims through where the wall stood; at
/// the crown of the rubble pile the body is still stopped, as the
/// picture says it is.
#[test]
fn the_wall_stands_the_faces_its_states_write_and_they_follow_it_state_by_state() {
    let level = ena03_records();
    let rock = level.manifest.objects.iter().position(|object| object.kind == "SKALA").expect("ENA places its wall");
    let object = &level.manifest.objects[rock];
    let mut gadgets = vec![Gadget::from_placed(rock, object, Tunables::default()).expect("the wall is a machine")];
    let mut terrain =
        Terrain::from_polylines(&level.manifest.ground.polylines, level.manifest.level.world_size.height as f32);
    // Only the machine's half of the face law is under test here, so the
    // owner table says every picture is a machine's: the level's other
    // `SOLID2` pictures (the glass, the coral, the głaz at the wall's
    // foot) belong to no machine in that table and are armed nowhere, and
    // the faces below are the wall's alone. `the_solid_word_stands_faces_…`
    // below pins the whole level's table.
    let owners = vec![crate::level_build::Owner::Machine; level.manifest.objects.len()];
    arm_the_wall_faces(&mut gadgets, &owners, &level, &mut terrain);
    // The one reading of the swap law, asked at every boundary below: the
    // faces standing in the terrain are exactly the live state's, and no
    // others. Compared sorted, because the faces are built top-down down
    // each side of the picture.
    let stood = |terrain: &Terrain| {
        let mut faces = terrain.wall_faces().collect::<Vec<_>>();
        faces.sort_by(|left, right| left.total_cmp(right));
        faces
    };
    let of_state = |state: usize| {
        let mut faces = wall_faces(&level, rock, object, state).iter().map(|face| face.face).collect::<Vec<_>>();
        faces.sort_by(|left, right| left.total_cmp(right));
        faces
    };
    assert_eq!(
        stood(&terrain),
        of_state(0),
        "the rest state stands its closed column — two faces at the art's outer edges — and nothing else"
    );
    assert_eq!(
        (of_state(0).len(), of_state(0).first(), of_state(0).last()),
        (2, Some(&1_563.0), Some(&1_945.0)),
        "…the two lines the column law carries up: west x=1563, the west edge of the `RBLOK` stair the level stands in front of the wall (`stair_west_line`, the owner's blocking scenarios of 2026-12-15), and east x=1945, the row where the ink reaches the frame — the picture's own west edge x=1807, its 44 drawn silhouette edges (x=1866 at the middle of its height, x=1823..1830 at the stepped waist) and the stair steps drawn at x=1823..1997 on the far side all stand INSIDE these two, and the column meets a body at every line between them (measured 2026-12-14 for the drawing, 2026-12-15 for the blocking word and the same day for the width)"
    );
    assert_eq!(
        terrain.wall_ahead(1400.0, 1880.0, 20.0, 200.0, 250.0),
        Some(1_563.0),
        "at the middle of its height the water lane is stopped at the column's west line — the west edge of the stair the wall stands in, not the art's x=1807 and nowhere near the silhouette's x=1866 the lion used to wrap"
    );
    assert_eq!(
        terrain.wall_ahead(2050.0, 1900.0, 20.0, 200.0, 250.0),
        Some(1945.0),
        "…and the column's east line at the same height, the frame edge the ink is drawn to at y=356..412"
    );

    // The whole chain, asked one engine tick at a time — step, swap
    // faces, record — through both bolts: the first runs the crumble to
    // its stage hold, the next to the rubble. At every boundary the
    // faces standing must be exactly the live state's.
    let walk_to = |gadgets: &mut Vec<Gadget>, terrain: &mut Terrain, asked: &dyn Fn(&Gadget, &str) -> bool| {
        for _ in 0..6_000 {
            let was = object.anims[gadgets[0].state_index()].state.clone();
            gadgets[0].step(object, PHYS_DT);
            reface_wall(&mut gadgets[0], &was, object, &level, terrain);
            let standing = object.anims[gadgets[0].state_index()].state.clone();
            if standing != was {
                assert_eq!(
                    stood(terrain),
                    of_state(gadgets[0].state_index()),
                    "every boundary stands exactly {standing}'s own faces — none left behind, none doubled"
                );
            }
            if asked(&gadgets[0], standing.as_str()) {
                return;
            }
        }
    };
    assert!(gadgets[0].answer_shot(object), "a met bolt answers the gate");
    walk_to(&mut gadgets, &mut terrain, &|gadget: &Gadget, standing: &str| standing == "A_RUN" && gadget.wall_parked);
    assert_eq!(
        stood(&terrain),
        of_state(gadgets[0].state_index()),
        "a wall PARKED MID-LOOSENING stands its standing state's column — the faces follow the states, and a park inside a state changes nothing"
    );
    // The owner's count of 2026-12-15 (docs/JOURNAL.md): the way opens
    // after FIVE met bolts — the first four park the wall one row deeper
    // into its own loosening each, the fifth takes the record's
    // hand-off and the fall runs as the record wrote it.
    for tap in 2..=5 {
        assert!(gadgets[0].answer_shot(object), "tap {tap} asks the next row of the wall's own cycle");
    }
    walk_to(&mut gadgets, &mut terrain, &|_: &Gadget, standing: &str| standing == "A_IDLE");
    assert_eq!(
        face_count(&terrain),
        17,
        "…and the wall that came down owns nothing above the pile: the rubble's 17 drawn edges stand, the column's two are taken back"
    );
    assert_eq!(
        terrain.wall_ahead(1750.0, 1850.0, 20.0, 400.0, 470.0),
        None,
        "the passage at the wall's own line is open now"
    );
    assert_eq!(
        terrain.wall_ahead(1750.0, 1900.0, 20.0, 520.0, 545.0),
        Some(1892.0),
        "and the rubble still fences a body at the crown of its slope, where the pile is drawn — its wide x=1716 base stands from y=610, under the level's sand"
    );
}

/// THE WALL LOOSENS ONE ROW OF ITS OWN CYCLE PER BOLT, AND THE FOURTH
/// BRINGS THE FALL (the law at this wall of 2026-12-15 and its owner's
/// count, lowered by one on 2026-12-16: `WALL_CRUMBLE_SHOTS` counts the
/// bolts, and the sheet the level ships says what each of them may
/// show). The first met bolt PARKS the wall's
/// row clock at the first row of its STANDING cycle that moves the base:
/// the engine's own park flag stands, the picture answers the same frame
/// frame after frame, and the faces keep the closed column. Each later
/// bolt takes the NEXT row of that cycle, in order, and parks there, so
/// the three holds invoke rows 2, 3 and 4 of the record's seven — the
/// first, second and third frame of its own loosening (`loosen_row`,
/// the owner's reading of 2026-12-16) — the slab out a step further
/// every time, the tower standing. The fourth lets the rest of that
/// cycle RUN — rows 4, 5 and 6 walk their own holds, none skipped —
/// and the `AC_BREAK_NEXT` the record wrote
/// carries the wall through `A_DESTROY` to `A_IDLE` with no hold
/// anywhere; the pile's own faces come at that last boundary and the
/// column's two go with it.
#[test]
fn the_wall_loosens_one_row_per_bolt_until_the_fourth_brings_the_fall() {
    let level = ena03_records();
    let rock = level.manifest.objects.iter().position(|object| object.kind == "SKALA").expect("ENA places its wall");
    let object = &level.manifest.objects[rock];
    let mut gadgets = vec![Gadget::from_placed(rock, object, Tunables::default()).expect("the wall is a machine")];
    let mut terrain =
        Terrain::from_polylines(&level.manifest.ground.polylines, level.manifest.level.world_size.height as f32);
    let owners = vec![crate::level_build::Owner::Machine; level.manifest.objects.len()];
    arm_the_wall_faces(&mut gadgets, &owners, &level, &mut terrain);
    assert!(gadgets[0].answer_shot(object), "a met bolt answers the gate");
    // One walked clock, asked until a condition holds, recording the
    // face count at every state boundary it walks through.
    let mut face_counts = Vec::new();
    let walk = |walked: &mut Vec<Gadget>,
                faces: &mut Terrain,
                counts: &mut Vec<usize>,
                asked: &dyn Fn(&Gadget, &str) -> bool| {
        for _ in 0..6_000 {
            let was = object.anims[walked[0].state_index()].state.clone();
            walked[0].step(object, PHYS_DT);
            reface_wall(&mut walked[0], &was, object, &level, faces);
            let standing = object.anims[walked[0].state_index()].state.clone();
            if standing != was {
                counts.push(face_count(faces));
            }
            if asked(&walked[0], standing.as_str()) {
                return;
            }
        }
    };
    let park_is_asked = |gadget: &Gadget, standing: &str| standing == "A_RUN" && gadget.wall_parked;
    walk(&mut gadgets, &mut terrain, &mut face_counts, &park_is_asked);
    let held = gadgets[0].current_frame(object).0;
    // The frames the taps park the wall at, asked of the record's own
    // standing rows (`loosen_row` shares them out first..last).
    let standing_rows = object.anims[gadgets[0].state_index()].timeline.clone();
    let frame_at_row =
        |row: usize| ll_format::manifest::frame_at(&standing_rows, row).expect("the record writes its rows").0;
    assert_eq!(
        held,
        frame_at_row(2),
        "THE FIRST BOLT MOVES THE BASE STONE AND NOTHING ELSE: it parks the wall at the first row of its OWN cycle that differs from the standing picture — the rows before it draw the wall intact (measured over `skala_0001` on 2026-12-15: frame 1 differs from frame 0 by zero px), and the tower only breaks at the first row of `A_DESTROY`, which no tap before the last reaches (the owner's correction at this wall of the same day, docs/JOURNAL.md)"
    );
    assert_eq!(
        face_counts,
        Vec::<usize>::new(),
        "the wall never left its standing state — no boundary, nothing swapped, the column still closed"
    );
    for _ in 0..300 {
        gadgets[0].step(object, PHYS_DT);
        assert_eq!(
            gadgets[0].current_frame(object).0,
            held,
            "the same picture, frame after frame, until another bolt asks the next row"
        );
    }
    // The owner's count, lowered by one on 2026-12-16 (docs/JOURNAL.md):
    // the way opens after FOUR met bolts — the first three invoke the
    // next moving row of the wall's own loosening each, in order.
    let mut loosen_frames = vec![held];
    for tap in 2..=3 {
        assert!(gadgets[0].answer_shot(object), "tap {tap} asks the next row of the wall's own cycle");
        walk(&mut gadgets, &mut terrain, &mut face_counts, &park_is_asked);
        assert!(gadgets[0].wall_parked, "tap {tap} of the owner's four parks there, the column still closed");
        loosen_frames.push(gadgets[0].current_frame(object).0);
    }
    assert_eq!(
        loosen_frames,
        (0..3).map(|tap| frame_at_row(loosen_row(standing_rows.len(), tap))).collect::<Vec<_>>(),
        "THE THREE HOLDS INVOKE ROWS 2, 3 AND 4 OF THE RECORD'S {} — the rows of its own STANDING cycle, in order, one moving frame per tap (the owner's reading of 2026-12-16: the shots invoke the animation's first, second and third frame; skipping rows read as stones frozen in air, docs/JOURNAL.md)",
        standing_rows.len()
    );
    assert!(gadgets[0].answer_shot(object), "the fourth bolt asks the wall's own hand-off");
    assert!(!gadgets[0].wall_parked, "and nothing stands between it and the record's fall");
    let saw_the_fall = std::cell::Cell::new(false);
    let ran_the_rest = std::cell::RefCell::new(Vec::new());
    walk(&mut gadgets, &mut terrain, &mut face_counts, &|gadget: &Gadget, standing: &str| {
        saw_the_fall.set(saw_the_fall.get() || standing == "A_DESTROY");
        if standing == "A_RUN" {
            ran_the_rest.borrow_mut().push(gadget.current_frame(object).0);
        }
        standing == "A_IDLE"
    });
    assert!(
        saw_the_fall.get(),
        "the fourth bolt's hand-off is the record's own: its crumble rows run whole, with no engine hold cut into them"
    );
    let ran = ran_the_rest.into_inner();
    let closing_rows = [4, 5, 6].map(frame_at_row);
    assert!(
        closing_rows.iter().all(|frame| ran.contains(frame)),
        "the fourth bolt INVOKES THE REST OF THE CYCLE, CONTINUOUSLY, not its end: the parked row and the two after it draw at their own holds before the hand-off (`answer_the_wall`, the owner's reading of 2026-12-16) — saw {ran:?}"
    );
    assert_eq!(
        face_counts,
        vec![2, 17],
        "the closed column through the whole loosening, the pile's own 17 faces only once the fourth bolt has run the fall — the faces change at the record's two boundaries and nowhere else"
    );
}

/// THE MARK FLASHES AT THE ROWS IT WRITES, UNTIL A BOLT ANSWERS ITS LINE
/// (his list of 2026-12-15, his wall element: *"Before the first shot, the
/// target should flash"*). Nothing of ours is timed: `SKALA_A`'s first state
/// IS the flash — four rows, `[(0,2400),(1,200),(0,2400),(2,200)]`, and the
/// two bright frames are bright in the sheet itself (measured 2026-12-15:
/// frame 1 recolours 116 px to (84,84,170) and frame 2 92 px to (112,74,101)
/// over the (22,37,71) they sit on). What this engine adds is only the
/// reading his word asks for: the mark writes NO gate word anywhere — its
/// wall parks behind `WAIT K_GEN1`, the mark does not — so the mark is not
/// held at the load, and the state it is waiting in RE-ARMS at the end of
/// its rows instead of parking, because its only way forward is a bolt on
/// its keyed line. CITED AS THE BOUNDARY, and the boundary is the family:
/// every other machine this engine runs keeps the opposite law — the sign's
/// answer number, the branch's shake, the catapult's cock and the wall's own
/// gated `A_RUN` all wait at a parked frame — and `SKALA_A` is placed by
/// ENA.03 alone (`the_wall_and_its_marked_target_are_named_families_the_glass_-
/// beside_them_is_not`).
#[test]
fn the_marked_target_flashes_at_the_rows_it_writes_until_a_bolt_answers() {
    let level = ena03_records();
    let owners = ena03_owners(&level);
    let mut gadgets = crate::level_build::level_gadgets(&level.manifest.objects, &owners, Tunables::default());
    let which = |kind: &str| {
        gadgets
            .iter()
            .position(|gadget| level.manifest.objects[gadget.src_index].kind.eq_ignore_ascii_case(kind))
            .expect("the level places it")
    };
    let (rock, mark) = (which("SKALA"), which("SKALA_A"));
    let object = &level.manifest.objects[gadgets[mark].src_index];
    let anim = &object.anims[0];
    assert_eq!(anim.state, "A_RUN1", "the state this level starts its mark in");
    assert!(anim.gate.is_none(), "…and the record writes no gate word to park it");
    assert_eq!(
        anim.timeline.iter().map(|(frame, ms, _)| (*frame, *ms)).collect::<Vec<_>>(),
        vec![(0, 2400), (1, 200), (0, 2400), (2, 200)],
        "the flash is its rows, at the level's row feed: 5 200 ms of record is 1.3 s of the row clock"
    );

    // NOT PARKED AT THE LOAD — and its wall still is.
    assert!(!gadgets[mark].held(), "the mark's rows run from the first frame of the run");
    assert!(gadgets[rock].held(), "…while the wall behind it waits behind its own `WAIT K_GEN1`");

    // EVERY ROW DRAWN AT ITS OWN SECOND, the row clock the row machine
    // already runs its sounds and hand-offs at — and then past the end of
    // the rows, where a mark whose next line has not been met starts again
    // instead of resting.
    let feed = TIME_FEED_SCALE;
    let span = rows::object_span_seconds(anim, feed);
    let the_seconds: Vec<f32> = (0..anim.timeline.len())
        .map(|row| rows::object_row_start_seconds(anim, row, feed) + 0.01)
        .chain(std::iter::once(span + 0.25))
        .collect();
    let mut clock = 0.0_f32;
    let mut drawn = Vec::new();
    for seconds in the_seconds {
        while clock < seconds {
            gadgets[mark].step(object, PHYS_DT);
            clock += PHYS_DT;
        }
        drawn.push(gadgets[mark].current_frame(object).0);
    }
    let past_the_end = drawn.pop();
    assert_eq!(drawn, vec![0, 1, 0, 2], "dark, bright, dark, bright — each row at the second its own rows state");
    assert_eq!(past_the_end, Some(0), "past the end of its rows the mark is on row 0 again, not parked at one");
    assert!(!gadgets[mark].held(), "…and it is still waiting for the ask, not resting");
    assert_eq!(
        object.anims[gadgets[mark].state_index()].state,
        "A_RUN1",
        "in the same state — the flash has no exit but the bolt's line"
    );

    // THE ASK IS ANSWERED AT ANY POINT OF THE FLASH.
    assert!(gadgets[mark].answer_shot(object), "a bolt that meets it mid-flash is answered");
    assert_eq!(
        object.anims[gadgets[mark].state_index()].state,
        "A_MOVE1",
        "…and walks the one line the record keyed to that ask"
    );
}

/// ONLY THE BOLT ASKS THEM: the engine's `K_GEN1` is usually the
/// lion's meet — the `KONIK`'s `K_GEN1` IS the ride's ask, and that
/// law stands untouched — but this family's ask is the shot (the
/// owner: "the marked target, SHOT until one block crumbles"). The
/// body against the rock opens nothing; one met bolt, one answer.
#[test]
fn the_wall_answers_the_bolt_and_never_the_lions_body() {
    let level = ena03_records();
    let object = level.manifest.objects.iter().find(|object| object.kind == "SKALA").expect("ENA places its wall");
    let mut gadget = Gadget::from_placed(1, object, Tunables::default()).expect("the wall is a machine");
    assert!(gadget.held(), "it waits behind its own gate word");
    assert!(!gadget.touch(object), "the body's `K_GEN1` ask is replaced HERE: the rock does not answer a brush");
    assert!(gadget.held(), "…and it stays waiting");
    assert!(gadget.answer_shot(object), "a bolt that meets it answers the gate");
    assert!(!gadget.held(), "the wall's own cycle answers from this press");
    assert!(gadget.wall_parked, "…and stands parked at the first row of its own loosening");
    // EVERY met bolt is answered, one row of that cycle at a time, until
    // the fifth takes the fall (the owner's count and his correction at
    // this wall, 2026-12-15, docs/JOURNAL.md). CITED AS REPLACED: this
    // asked for one met bolt and one answer, which was the parked-machine
    // refusal — it still stands for every other family, and `answer_shot`
    // sends a wall to its own law first.
    for tap in 2..=5 {
        assert!(gadget.answer_shot(object), "tap {tap} is the same met ask, answered");
    }
    assert!(!gadget.wall_parked, "the fifth leaves nothing between the wall and its fall");
}

/// THE MARKED TARGET WALKS ITS ONE KEYED LINE AND THEN IS GONE: every
/// start of `SKALA_A`'s chain is keyed `K_GEN1` — the claim's second
/// spelling — so a met bolt walks one line, a chain mid-move answers
/// nothing, and the `AC_BREAK_NEXT` edge that would carry the chain to a
/// second flash ends the picture instead: the mark is out of the level,
/// never drawn, never asked, standing no face (the owner's ruling at
/// the wall, 2026-12-15: a marked plate disappears after its first
/// shot, docs/JOURNAL.md). CITED,
/// NOT DROPPED: the record's chain continues — `[A_RUN2] A_MOVE2(1)=
/// K_GEN1 → [A_RUN3]` is a second line for a second bolt — and this
/// engine runs one line and retires the machine; a mark no bolt ever met
/// keeps flashing, since the retirement edge stands only at a line a bolt
/// walked. It writes no `SOLID` word in any state, so it never stands a
/// face: it is aimed at, never met.
///
/// CITED AS CHANGED, not dropped: this pin first read the mark as a
/// PARKED machine — `assert!(gadget.held(), "a first state keyed to start
/// is the same waiting")` — because the record keys its chain and this
/// engine read a keyed first line as a wait. The flash law of 2026-12-15
/// (docs/JOURNAL.md — the target must flash before the first shot) is the
/// correction, and it is a reading of the same records: the mark writes
/// no `WAIT` gate word anywhere and its waiting states' rows loop, so
/// neither the load nor a waiting state is held. What this pin owns and
/// keeps untouched is the rest: the keyed line, nothing answered
/// mid-move, and nothing answered after the mark is gone.
#[test]
fn the_marked_target_walks_its_keyed_lines_and_then_answers_nothing() {
    let level = ena03_records();
    let index =
        level.manifest.objects.iter().position(|object| object.kind == "SKALA_A").expect("ENA places its target");
    let object = &level.manifest.objects[index];
    let mut gadget =
        Gadget::from_placed(index, object, Tunables::default()).expect("the target is claimed by the family name");
    let state = |gadget: &Gadget| object.anims[gadget.state_index()].state.clone();
    assert!(
        !gadget.held(),
        "a first state keyed to start is NOT a wait: the mark writes no gate word, and its rows run (the flash law above)"
    );

    assert!(gadget.answer_shot(object), "the first met bolt: `[A_RUN1] A_MOVE1(1)=K_GEN1`");
    assert_eq!(state(&gadget), "A_MOVE1");
    assert!(!gadget.answer_shot(object), "a rock mid-move answers nothing");

    for _ in 0..2_000 {
        gadget.step(object, PHYS_DT);
        if gadget.gone() {
            break;
        }
    }
    assert!(
        gadget.gone(),
        "the `AC_BREAK_NEXT` edge that would carry the chain to `[A_RUN2]` retires the mark instead — its one line ran, and the owner's word says that part disappears after the first shot"
    );
    assert_eq!(state(&gadget), "A_MOVE1", "…and it ends AT the line it ran, not at the next flash");
    for _ in 0..2_000 {
        gadget.step(object, PHYS_DT);
    }
    assert_eq!(
        state(&gadget),
        "A_MOVE1",
        "a gone machine is stepped no more: no rows run, nothing is asked by anything"
    );
    assert!(!gadget.answer_shot(object), "…and no second bolt meets it: it is out of the level");
    assert!(!gadget.answer_shot(object), "asked again, still nothing");

    assert!(
        wall_faces(&level, index, object, gadget.state_index()).is_empty(),
        "no state of the target writes a `SOLID` word: it stands no face"
    );
    let mut armed = vec![gadget];
    let mut terrain = Terrain::from_polylines(&[], 574.0);
    let owners = vec![crate::level_build::Owner::Machine; level.manifest.objects.len()];
    arm_the_wall_faces(&mut armed, &owners, &level, &mut terrain);
    assert_eq!(terrain.wall_faces().count(), 0, "and the load stands nothing for it");
}

// The measurements this module's laws are argued from are in
// `tests/probes.rs` — they print, they do not assert, and they are run
// by hand (`-- --ignored --nocapture`); a pin is a refusal, a probe is
// a number.
