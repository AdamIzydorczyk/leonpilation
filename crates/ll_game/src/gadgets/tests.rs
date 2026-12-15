// The gadget law pins, by subject — the split this module's size asked
// for (docs/testing-and-harness.md §Where tests live): one child module
// per law group under gadgets/tests/ (the probe door, `probes`, was
// already one). The shared vocabulary — the machine and plant-picture
// builders, the branch-run probe, and the ZARIA.02/ENA.03 record
// fixtures more than one group asks — stays at this module root, which
// stays the same module: a child's `use super::*` sees them and the
// imports below. Test names are unchanged and stay citable; only the
// module path grew.
use super::*;
use crate::lion::ClimbZone;
use crate::lion::StepInput;
use crate::terrain::{Terrain, Wall};
use crate::tunables::Tunables;

// A box like the stowed ladder's art at (180, 510).
const LADDER: (f32, f32, f32, f32) = (190.0, 512.0, 232.0, 560.0);
use ll_format::manifest::{ObjectAnim, PointI32};

// How many wall faces the terrain is standing — the count half of the
// face-law questions, beside the question of which ones stand.
fn face_count(terrain: &Terrain) -> usize {
    terrain.wall_faces().count()
}

fn anim(state: &str, gate: Option<&str>, trans: &[(&str, &str)], tl: Vec<(usize, u32, bool)>) -> ObjectAnim {
    ObjectAnim {
        state: state.into(),
        sheet: "drab".into(),
        frame: tl.first().map_or(0, |(frame, _, _)| *frame as u32),
        mirrored: false,
        timeline: tl,
        atc: Vec::new(),
        contact: None,
        // The level's own word for what this state sounds like; these
        // fixtures are about the body, not the sound.
        sound: None,
        // The `time=` word is the box's own open-for; these fixtures are
        // about the body. (The schema fixture pins it below.)
        time: None,
        signals: Vec::new(),
        loops: Vec::new(),
        launch: Vec::new(),
        by_x: false,
        solid: None,
        gate: gate.map(str::to_string),
        transitions: trans.iter().map(|(state, condition)| (state.to_string(), condition.to_string())).collect(),
        physics: None,
    }
}

fn ladder() -> PlacedObject {
    PlacedObject {
        kind: "DRABINKA".into(),
        pos: PointI32 { left: 180, top: 510 },
        raw: false,
        collision: Vec::new(),
        anims: vec![
            anim("A_UP", Some("K_GEN1"), &[("A_DROP", "K_GEN1")], vec![(0, 0, false)]),
            anim("A_DROP", None, &[("A_DOWN", "AC_BREAK_NEXT")], (1..=9).map(|frame| (frame, 400, false)).collect()),
            anim("A_DOWN", Some("K_NEVER"), &[], vec![(10, 0, false)]),
        ],
        bounds: None,
        scope: vec![],
        damage: None,
        energy: None,
        power: None,
        sound: None,
        physics: None,
        group: None,
        attached_to: None,
        plane: None,
        params: vec![],
        lions_own: false,
    }
}

fn catapult() -> PlacedObject {
    PlacedObject {
        kind: "KATAPULT".into(),
        ..{
            let mut ladder = ladder();
            ladder.anims = vec![anim(
                "A_RUN",
                Some("K_GEN1"),
                &[],
                (0..10).map(|frame| (frame, if frame == 0 { 0 } else { 300 }, false)).collect(),
            )];
            ladder
        }
    }
}

/// A PALMA: one gated sway state (the real one is `A_RUN` with
/// gate `K_GEN1`, no transitions — a pure spring machine).
fn palm() -> PlacedObject {
    PlacedObject {
        kind: "PALMA".into(),
        ..{
            let mut ladder = ladder();
            ladder.anims = vec![anim("A_RUN", Some("K_GEN1"), &[], (0..14).map(|frame| (frame, 200, false)).collect())];
            ladder
        }
    }
}

/// ZARIA.02's other shape of a wound machine, verbatim from its own
/// records (`JBRANCHL.MOV`, block ZARIA.02): no `WAIT` row — the
/// rest state's only start is keyed on the transition itself
/// (`[A_IDLE] A_GROW(1)=K_GEN1`), and the grown shape carries the
/// authored platform (`collide=0,0;45,-1;105,30;`).
fn plant() -> PlacedObject {
    PlacedObject {
        kind: "JBRANCH".into(),
        ..{
            let mut object = ladder();
            object.pos = PointI32 { left: 1308, top: 575 };
            object.collision = vec![
                PointI32 { left: 1308, top: 575 },
                PointI32 { left: 1353, top: 574 },
                PointI32 { left: 1413, top: 605 },
            ];
            object.anims = vec![
                anim("A_IDLE", None, &[("A_GROW", "K_GEN1")], vec![(0, 100, false)]),
                anim(
                    "A_GROW",
                    None,
                    &[("A_WAIT", "AC_BREAK_NEXT")],
                    (1..=5).map(|frame| (frame, 500, false)).collect(),
                ),
                anim("A_WAIT", None, &[("A_SHAKE", "K_GEN1"), ("A_JUMP", "K_GEN2")], vec![(5, 100, false)]),
                anim(
                    "A_JUMP",
                    None,
                    &[("A_WAIT", "AC_BREAK_NEXT")],
                    (6..=13).map(|frame| (frame, 100, false)).collect(),
                ),
                anim(
                    "A_SHAKE",
                    None,
                    &[("A_WAIT", "K_GEN1"), ("A_WAIT", "AC_BREAK_NEXT")],
                    ([(6, 500), (7, 500), (8, 500), (7, 500), (6, 500), (7, 500), (6, 500)])
                        .map(|(frame, ms)| (frame, ms, false))
                        .to_vec(),
                ),
            ];
            object
        }
    }
}

/// ZARIA.02's rope at (490,230), as its record reads: no `WAIT`
/// line, three gestures keyed to the level's three conditions on
/// the rest state, each six rows ending `AC_BREAK_NEXT` back to the
/// rest, and the drawn line carried in `collision`.
fn rope() -> PlacedObject {
    PlacedObject {
        kind: "JROPE".into(),
        ..{
            let mut object = ladder();
            object.pos = PointI32 { left: 490, top: 230 };
            object.collision = vec![PointI32 { left: 490, top: 235 }, PointI32 { left: 695, top: 230 }];
            let rows = || (1..=6).map(|frame| (frame, if frame <= 3 { 150 } else { 200 }, false)).collect();
            object.anims = vec![
                anim(
                    "A_IDLE",
                    None,
                    &[("A_JUMP1", "K_GEN1"), ("A_JUMP2", "K_GEN2"), ("A_JUMP3", "K_GEN3")],
                    vec![(0, 100, false), (0, 100, false)],
                ),
                anim("A_JUMP1", None, &[("A_IDLE", "AC_BREAK_NEXT")], rows()),
                anim("A_JUMP2", None, &[("A_IDLE", "AC_BREAK_NEXT")], rows()),
                anim("A_JUMP3", None, &[("A_IDLE", "AC_BREAK_NEXT")], rows()),
            ];
            object
        }
    }
}

/// ZARIA.02's OWN surface under its rope — what a body the line lets
/// go falls onto. The level wrote it: `(520,433)…(682,446)`.
fn floor_under_rope() -> Vec<PointI32> {
    vec![
        PointI32 { left: 520, top: 433 },
        PointI32 { left: 545, top: 430 },
        PointI32 { left: 566, top: 434 },
        PointI32 { left: 596, top: 444 },
        PointI32 { left: 682, top: 446 },
    ]
}

/// The part of the fixture rope's line that answers, in world x:
/// what `spring_start`..`spring_stop` covers of it. This is derived,
/// never typed: `the_ropes_spring_span_is_what_its_art_draws` below
/// is what ties it to the picture.
fn bouncable(object: &PlacedObject, props: &Tunables) -> std::ops::RangeInclusive<f32> {
    let (left_edge, right_edge) = (object.collision[0].left as f32, object.collision[1].left as f32);
    (left_edge + props.spring_start * (right_edge - left_edge))
        ..=(left_edge + props.spring_stop * (right_edge - left_edge))
}

/// One physics tick in the order the engine runs it (`Game::frame`):
/// the body first, then the machines it stands among. Answers whether
/// the rope took him on this tick.
fn step_together(
    lion: &mut Lion,
    input: &StepInput,
    terrain: &Terrain,
    gadget: &mut Gadget,
    object: &PlacedObject,
    art: Option<&crate::rope_art::RopeArt>,
    props: &Tunables,
) -> bool {
    lion.step(input, terrain, 2240.0);
    let was = gadget.winding();
    gadget.step(object, PHYS_DT);
    if gadget.take_fling() {
        rope_throw(gadget, object, art, lion, props);
    } else if gadget.winding() {
        carry_on_rope(gadget, object, art, lion, props);
    } else {
        spring_the_rope(gadget, object, art, lion, props);
    }
    gadget.winding() && !was
}

/// The level itself, not a hand-written fixture: ZARIA.02's OWN rope
/// and its OWN ground. The bundle is the same cooked input
/// `the_ropes_spring_span_is_what_its_art_draws` already reads, and
/// the same one the accept recipe runs (`assets_cooked/zaria-02`).
fn zaria02() -> ll_format::manifest::Manifest {
    crate::level::cached_manifest("zaria-02")
}

/// The three sheets ZARIA.02's rope draws — decoded, the same bytes
/// `assets::load` hands the renderer. Decoded here by path because a
/// unit test has no window to upload into; the reading they are given
/// to is the load's own, and `the_ropes_surface_is_the_line_its_-
/// picture_draws` is what refuses the two drifting apart.
fn zaria02_sheets(level: &ll_format::manifest::Manifest) -> std::collections::BTreeMap<String, image::RgbaImage> {
    let direction = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02");
    let rope = zaria02_rope(level);
    let mut out = std::collections::BTreeMap::new();
    for anim in &rope.anims {
        if out.contains_key(&anim.sheet) {
            continue;
        }
        let Some(sheet) = level.sheets.iter().find(|sheet| sheet.name == anim.sheet) else {
            continue;
        };
        out.insert(
            sheet.name.clone(),
            image::open(direction.join(&sheet.png))
                .expect("the cooked rope sheet is an input this repository carries")
                .to_rgba8(),
        );
    }
    out
}

/// Read the level's OWN rope pictures the way the load does.
fn zaria02_rope_art(
    level: &ll_format::manifest::Manifest,
    pixels: &std::collections::BTreeMap<String, image::RgbaImage>,
) -> crate::rope_art::RopeArt {
    crate::rope_art::RopeArt::measure(level, zaria02_rope(level), pixels)
        .expect("ZARIA.02's rope draws a line this engine can stand on")
}

fn zaria02_rope(level: &ll_format::manifest::Manifest) -> &PlacedObject {
    level.objects.iter().find(|object| object.kind == "JROPE").expect("ZARIA.02 places its one JROPE")
}

/// One plant's own grown picture, measured: the sheets its states draw,
/// decoded by path — the same bytes `assets::load` hands the renderer, and
/// `PlantArt::measure` reading them is what `assets::read_plants` does at
/// load. `None` says the load's `warn`: this plant draws no surface this
/// engine can stand on, and its record's line is its ground.
fn plant_picture(level: &ll_format::manifest::Manifest, object: &PlacedObject) -> Option<crate::plant_art::PlantArt> {
    let direction = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02");
    let mut pixels = std::collections::BTreeMap::new();
    for anim in &object.anims {
        if pixels.contains_key(&anim.sheet) {
            continue;
        }
        if let Some(sheet) = level.sheets.iter().find(|sheet| sheet.name == anim.sheet) {
            pixels.insert(
                sheet.name.clone(),
                image::open(direction.join(&sheet.png))
                    .expect("the cooked plant sheet is an input this repository carries")
                    .to_rgba8(),
            );
        }
    }
    crate::plant_art::PlantArt::measure(level, object, &pixels)
}

/// ZARIA.02's three `JBRANCH` plants and the surfaces read from their own
/// grown pictures — what the load builds, for the plants this level's routes
/// stand on.
fn zaria02_plants(level: &ll_format::manifest::Manifest) -> Vec<(usize, &PlacedObject, crate::plant_art::PlantArt)> {
    level
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| object.kind == "JBRANCH")
        .filter_map(|(object_index, object)| plant_picture(level, object).map(|art| (object_index, object, art)))
        .collect()
}

/// The height a polyline stands at, at one x — `None` past either end.
fn edge_at(polyline: &[PointI32], across: f32) -> Option<f32> {
    polyline.windows(2).find_map(|edge| {
        let (from_point, to_point) = (edge[0], edge[1]);
        if from_point.left == to_point.left
            || across < from_point.left.min(to_point.left) as f32
            || across > from_point.left.max(to_point.left) as f32
        {
            return None;
        }
        let fraction = (across - from_point.left as f32) / (to_point.left as f32 - from_point.left as f32);
        Some(from_point.top as f32 + (to_point.top as f32 - from_point.top as f32) * fraction)
    })
}

/// Walks a body along whatever his feet are on until he reaches `to_x`, and
/// answers whether he got there without his feet leaving. 1200 ticks is two
/// seconds — further than any of these runs.
fn walk_along(lion: &mut Lion, terrain: &mut Terrain, world_width: f32, dir: i32, to_centre: f32) -> bool {
    for _ in 0..1200 {
        if (dir > 0 && lion.centre >= to_centre) || (dir < 0 && lion.centre <= to_centre) {
            return true;
        }
        let input = StepInput { dir, push: dir, ..StepInput::default() };
        lion.step(&input, terrain, world_width);
        if !lion.grounded() {
            return false;
        }
    }
    false
}

/// Every surface the level wrote — the rope's ties, the platform under
/// the line, the top path on the far side, the slope under it, the
/// valley floor. All of them, because the question is where the run
/// ENDS and that is a question about the whole level, not about one
/// hand-copied platform (`floor_under_rope`, which is that fixture).
fn zaria02_terrain(level: &ll_format::manifest::Manifest) -> Terrain {
    let (world_width, world_height) = (level.level.world_size.width as f32, level.level.world_size.height as f32);
    let ground = level.ground.polylines.clone();
    let walls = [
        Wall { face: 0.0, top: 0.0, bottom: world_height },
        Wall { face: world_width, top: 0.0, bottom: world_height },
    ];
    let mut terrain = Terrain::from_polylines(&ground, world_height);
    terrain.add_walls(&walls);
    terrain
}

/// A chain run on the level's OWN ground: drive `lion` with the
/// script in `script`, step the rope with him, and report where he
/// ends and every x the rope took him.
fn chain_run(
    object: &PlacedObject,
    level: &ll_format::manifest::Manifest,
    art: Option<&crate::rope_art::RopeArt>,
    props: &Tunables,
    script: &[(f32, i32, bool)],
) -> (Vec<f32>, f32, f32, bool) {
    let terrain = zaria02_terrain(level);
    let middle = {
        let (left_edge, right_edge) = (object.collision[0].left as f32, object.collision[1].left as f32);
        left_edge + (props.spring_start + props.spring_stop) * 0.5 * (right_edge - left_edge)
    };
    // He starts in the air above the middle of the bend, as the user
    // described it — standing before the rope, jumping onto its
    // middle — and falls the last metres himself.
    let mut gadget = Gadget::from_placed(0, object, *props).expect("the rope is built");
    let mut lion = Lion::new(middle, 150.0, *props);
    let mut caught = Vec::new();
    for &(seconds, dir, jump_now) in script {
        for index in 0..(seconds / PHYS_DT) as u32 {
            let input = StepInput {
                dir,
                push: dir,
                jump_pressed: jump_now && index == 0,
                jump_held: jump_now,
                ..StepInput::default()
            };
            if step_together(&mut lion, &input, &terrain, &mut gadget, object, art, props) {
                caught.push(lion.centre);
            }
        }
    }
    (caught, lion.centre, lion.foot_line, lion.on_level_ground())
}

/// THE CHAIN THE USER ASKED FOR, END TO END (2026-12-04: "lion
/// standing before jump to rope, it jumping to the midle, its bump 3
/// times and on end it is on next side of rope on branch"), and the
/// picture he drew of it a moment later — this rope's own
/// `jrope_bat1` art with a red line at each of its two free knots:
/// "it shows when should be in the middle arrea when lion should jump
/// on rope, it is similar to implemented". So the run is: fall on the
/// middle of the drawn bend, be bumped, hold toward the far side, be
/// bumped along the bend, and leave it at its last knot. Measured at
/// the engine's clock on ZARIA.02's OWN records: the fall asks at
/// x=711, the rope takes him there twice more, and the held direction
/// carries the takings right — 711, 711, 735, 795, the last one just
/// before the second knot where its picture stops sagging; one jump
/// from there and the level's own ground on the far side takes him at
/// x≈1138, y≈270 — the top path it writes as (859,283)…(1145,269),
/// which is the x its `JBRANCH` at (1138,275) stands at. The rope
/// therefore points at that branch: the chain from its middle to the
/// ground under its art is one held direction and one jump. What the
/// run must NOT do is come down on the rope's own tie, or past the
/// second knot while still ON the line — the pins for those are
/// `the_ropes_line_asks_nothing_where_its_picture_is_tied` and
/// `a_running_lion_bounces_along_the_bend_and_its_tie_lets_him_go`.
#[test]
fn the_ropes_bend_carries_him_across_to_the_ground_its_branch_stands_on() {
    let level = zaria02();
    let object = zaria02_rope(&level);
    let props = Tunables::default();
    let sheets = zaria02_sheets(&level);
    let art = zaria02_rope_art(&level, &sheets);
    let (caught, across, line, grounded) = chain_run(
        object,
        &level,
        Some(&art),
        &props,
        &[
            (1.2, 0, false), // stand: the bend takes him, again and again
            (1.6, 1, false), // hold toward the far side: the hold walks with him
            (0.4, 0, true),  // and one jump from the last knot, no key on him
            (2.4, 1, false), // …onto the ground past it, where its branch stands
        ],
    );
    assert!(grounded, "the run ends standing, not in the air: ({across:.1},{line:.1})");
    let took: Vec<String> = caught.iter().map(|value| format!("{value:.0}")).collect();
    assert!(
        caught.len() >= 3,
        "the rope took him {} times at [{}] — the chain asked for three bumps",
        caught.len(),
        took.join(", ")
    );
    let (from, to) =
        (line_runs_to(&object.collision, props.spring_start), line_runs_to(&object.collision, props.spring_stop));
    let span = from..=to;
    for taking in &caught {
        assert!(
            span.contains(taking),
            "a taking at x={taking:.0} is outside the part of the rope its picture bends ({from:.0}..{to:.0})"
        );
    }
    assert!(
        caught.last().unwrap() > &caught[0],
        "the bend did not carry him toward the far side: [{}]",
        took.join(", ")
    );
    // The far side, and the branch's own ground: the top path the level
    // wrote — and at this place, since 2026-12-05, the line its own
    // `JBRANCH` at (1138,275) laid during play (`Terrain::support`
    // §claims_at), which is what the branch is standing on. Not the
    // slope under it and not the valley floor.
    let third = level
        .objects
        .iter()
        .find(|object| object.kind == "JBRANCH" && object.pos.left == 1138)
        .expect("its third branch");
    let on_branch_ground =
        feet_exactly_on(top_path(&level), across, line) || feet_exactly_on(&third.collision, across, line);
    assert!(
        on_branch_ground,
        "he came down at ({across:.1},{line:.1}): not on the top path (859..1145) or its plant's line, where the \
         level'sheet `JBRANCH` stands",
    );
    assert!(
        across > 1100.0,
        "he was carried to across={across:.1} — the chain asked for the far side of its second knot",
    );
}

/// The ground ZARIA.02's `JBRANCH` at (1138,275) stands on: the top
/// path its records write from (859,283) to (1145,269).
fn top_path(level: &ll_format::manifest::Manifest) -> &[ll_format::manifest::PointI32] {
    level
        .ground
        .polylines
        .iter()
        .find(|polyline| polyline.first().is_some_and(|first| first.left == 859))
        .expect("ZARIA.02 writes its top path from (859,283)")
}

/// Reading the rope's OWN picture against the line its record wrote, at
/// the middle of the bend, and refusing if the picture stopped hanging:
/// returns the record's line, the picture's rest line and the lowest
/// row any of its deflections draws there — all y, at across=711. These are
/// the numbers `the_ropes_surface_is_the_line_its_picture_draws` then
/// asks the engine to stand a body on.
fn the_pictures_line_hangs_below_the_records(object: &PlacedObject, art: &crate::rope_art::RopeArt) -> (f32, f32, f32) {
    let rest = art.row(0, 0).expect("the rope's rest pose is the row its states bend from");
    // Every x the bend answers hangs under the authored line, by the
    // picture's own margin (never less than the 8 px the picture's
    // line-width noise is worth: MIN_BEND).
    let mut lowest = 0.0f32;
    for across in (624..=798).step_by(6) {
        let (authored, _) = line_under(&object.collision, across as f32, f32::INFINITY).expect("inside the line");
        let drawn = rest.at(across as f32).expect("inside the bend");
        assert!(
            drawn > authored + crate::rope_art::MIN_BEND,
            "at x={across} the picture hangs {drawn:.0} and the record's line {authored:.0}: the surface is the record's, not the picture's"
        );
        lowest = lowest.max(drawn - authored);
    }
    let record_line = line_under(&object.collision, 711.0, f32::INFINITY).unwrap().0;
    let rest_line = rest.at(711.0).unwrap();
    let bed_line = (0..object.anims.len())
        .flat_map(|state| (0..8usize).map(move |frame| (state, frame)))
        .filter_map(|(state, frame)| art.row(state, frame).and_then(|row| row.at(711.0)))
        .fold(rest_line, f32::max);
    // The pin's numbers, at the middle of the bend (2026-12-04, off the
    // cooked sheet): the record's line is y=230 there and the rope's own
    // art draws its upper edge at y=253.
    assert!(
        (record_line - 229.6).abs() <= 0.5 && (rest_line - 253.0).abs() <= 1.0,
        "the picture's rest line at across=711 read y={rest_line:.0} (the record's line: y={record_line:.0}) — the sheet or the reading moved"
    );
    assert!(lowest >= 20.0, "the deepest margin off the line is only {lowest:.0} px — the picture stopped hanging");
    assert!(
        bed_line - rest_line >= 20.0,
        "the deepest row this rope draws at across=711 is y={bed_line:.0}, its rest line y={rest_line:.0}: no bed to give"
    );
    (record_line, rest_line, bed_line)
}

fn tree() -> PlacedObject {
    PlacedObject {
        kind: "TREE".into(),
        ..{
            let mut object = ladder();
            object.pos = PointI32 { left: 750, top: 660 };
            object.collision = vec![PointI32 { left: 750, top: 660 }, PointI32 { left: 810, top: 660 }];
            object.anims = vec![
                anim("A_TO_GROW", None, &[("A_GROW", "K_GEN2")], vec![(0, 500, false)]),
                anim(
                    "A_GROW",
                    None,
                    &[("A_WAIT", "AC_BREAK_NEXT")],
                    (1..=8).map(|frame| (frame, 500, false)).collect(),
                ),
                anim("A_WAIT", None, &[("A_SHAKE", "AC_START")], vec![(9, 500, false)]),
                anim(
                    "A_SHAKE",
                    None,
                    &[("A_WAIT", "AC_TIME")],
                    vec![(10, 500, false), (11, 500, false), (12, 500, false), (9, 500, false)],
                ),
            ];
            object
        }
    }
}

/// The exact-geometry reading — 2 px — the pins ask a fixture's line with.
/// The engine asks its two plant questions with the walking question, one
/// step (`crate::lion::STEP_TOL`); a pin that says "his feet are AT this
/// line" says it exactly.
fn feet_exactly_on(poly: &[PointI32], across: f32, line: f32) -> bool {
    feet_on_polyline(poly, across, line, 2.0)
}

/// A sky with no level in it: nothing under anything. The family tests
/// that are only about a body and an art box ask against this; the
/// ladder's own pins ask against the ground the level really puts
/// under it, because that ground is what the law reads.
fn no_ground() -> Terrain {
    Terrain::from_polylines(&[], 700.0)
}

// A rope box like the stowed LINA's art at (525, 525).
const ROPE: (f32, f32, f32, f32) = (541.0, 532.0, 565.0, 600.0);

/// ENA.03's bundle: the set piece's faces are its records' art boxes
/// to the pixel, so the pins read the real cooked records, the same
/// input the load takes.
fn ena03_records() -> crate::assets::LevelAssets {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let manifest: ll_format::manifest::Manifest = ron::from_str(
        &std::fs::read_to_string(dir.join("manifest.ron"))
            .expect("the cooked ENA.03 bundle is an input this repository carries"),
    )
    .expect("the cooked manifest reads");
    // The faces this level stands are read from its own sheets, exactly as
    // `assets::load` reads them — the pictures are the law being pinned, so
    // the fixture carries them.
    let wall_pictures = crate::assets::read_walls(&manifest, &dir);
    crate::assets::LevelAssets {
        manifest,
        light_px: ll_render::TexId::zero(),
        layers: Default::default(),
        sheets: Default::default(),
        screens_art: Default::default(),
        unclaimed: Default::default(),
        rope_pictures: Default::default(),
        plant_pictures: Default::default(),
        wall_pictures,
        weapon_pictures: Default::default(),
        plant_throws: Default::default(),
        painted_ground: Default::default(),
    }
}

/// Who owns each of ENA.03's pictures — the face law asks the owner to
/// know which body answers a picture, so the tests ask the same reading
/// the load does.
fn ena03_owners(level: &crate::assets::LevelAssets) -> Vec<crate::level_build::Owner> {
    crate::level_build::ownership(
        &level.manifest.objects,
        crate::level_build::the_air_the_level_authors(&level.manifest),
        crate::level_build::the_water_the_level_authors(&level.manifest),
    )
}

mod probes;

// ————— THE MOUNT AND ITS ARRIVAL (the v0.4 order's C4) —————

mod branches;
mod fallen_wall;
mod ladders;
mod machines;
mod mount;
mod pour;
mod rope;
mod solid_faces;
mod stairs;
