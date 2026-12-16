// The level-build law pins — the same module, moved out at the
// spelling docs/testing-and-harness.md §Where tests live gives on
// size (2026-12-16, the level_build.rs size payment,
// docs/JOURNAL.md): the build and its pins together stood over the
// 1 000-code-line law; the build alone does not, so the build stays
// whole and the pins move. `use super::*` still sees the private
// items; names, counts and output are unchanged.
use super::*;
use crate::tunables::Tunables;

use crate::entities::{Crown, level_crowns};
use crate::thrown::ThrowRecord;
use ll_format::manifest::Manifest;
use std::path::Path;
/// The cooked level, read the way the game reads it: a crown's
/// contract is its own record, not this engine's invention, so the
/// test reads that record off the shipped bundle.
fn zaria() -> Manifest {
    crate::level::cached_manifest("zaria-01")
}
/// RAN.01, the sky level: the one bundle that writes a ceiling record
/// and hangs clouds, and the one whose flock this reading frames.
fn ran_01() -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    ron::from_str(&text).expect("parse manifest.ron")
}
/// THE SKY-LINE IS THE LINE THE LEVEL HANGS ITS CLOUDS AT — a number
/// the level wrote, whatever it is asked of. Read off the shipped
/// bundle: `ran.suf` is one span at y=100 from x=20 to 28 820, and the
/// 184 cloud placements of `chmury.des` stand at y=80…100. An actor's
/// art hangs with the foot of its ink on its body line
/// (`present::art_anchor` is the ink's foot-centre), so the lowest
/// cloud picture the level draws ends at its own placement line —
/// y=100 — and the level's sky-line and its cloud wall are one number.
/// This name is the reading of 2026-12-10 ("birds are not spawn above
/// clouds", roadmap Pass XIII), which crowned the flock's band there.
/// The same user's next word refused that ceiling for the flock —
/// "currently on top of level still birds not appears" — and the band
/// is now framed by the world, not by this line (`FLOCK_EDGE_BUFFER_PX`
/// cites both words and the twenty-eighth word's reading this agrees
/// with). What stays pinned here is the record: the line the level
/// authors, that it is the same number as its clouds' own foot line,
/// that the ride is the flight it is handed to, and that a level which
/// wrote no line gets none invented.
#[test]
fn the_line_the_flocks_sky_is_crowned_at_is_the_line_the_levels_clouds_hang_at() {
    let manifest = ran_01();
    assert_eq!(the_air_the_level_authors(&manifest), Some([20, 28_820]), "the one span `ran.suf` writes, unchanged");
    for strip in [(0.0, 28_880.0), (0.0, 12_250.0), (16_200.0, 28_880.0), (200.0, 200.0)] {
        assert_eq!(the_skyline_over(&manifest, strip), Some(100.0), "the air over {strip:?} is crowned at");
    }
    // The other half of the same record: where the level's clouds stand.
    let clouds: Vec<&_> = manifest
        .objects
        .iter()
        .filter(|object| object.anims.iter().any(|anim| anim.sheet.to_lowercase().contains("chmura")))
        .collect();
    assert_eq!(clouds.len(), 184, "the whole of `chmury.des`");
    let lowest = clouds.iter().map(|object| object.pos.top).max().expect("the level hangs clouds");
    assert_eq!(lowest, 100, "the lowest cloud the level hangs stands at its sky-line");
    // And the two strips the flock's members were placed over are under it.
    let strips: Vec<[i32; 2]> = manifest
        .objects
        .iter()
        .filter(|object| object.kind.to_uppercase().starts_with("GPTAK"))
        .map(|object| object.bounds.expect("the generator placed its strip"))
        .collect();
    assert_eq!(strips.len(), 5, "the five members of `ptaki.des`");
    for strip in strips {
        assert_eq!(the_skyline_over(&manifest, (strip[0] as f32, strip[1] as f32)), Some(100.0));
    }
    // A level that wrote no line over a span gets no line invented.
    assert_eq!(the_skyline_over(&zaria(), (0.0, 30_000.0)), None, "ZARIA.01 writes no ceiling at all");
}
/// THE STREAM BIRDS OF A FLOCK CARRY THE BODIES THEIR ART PAINTS, not
/// the canvases that art is painted in (the user, 2026-12-10, asking
/// for "veryfication of sync birds attack animation, and hiting, with
/// including hitbox analysis"). The load built a placement's animal from
/// `present::frame_body` and the copies of its stream from the frame's
/// CELL — four birds of every five, since the nineteenth word shares a
/// strip's slots over the flock. On the shipped records that gave the
/// `nowy` member's stream body 184×147 (its 200×151 element canvas)
/// where its art paints 45×30, and the balloon's meet — asked of the
/// body boxes, §STAGE ONE OF THE SKY — paid the shell and ended a bird
/// whose picture was still 78 px away from the balloon. Windowed like
/// the present module's belt tests: no adapter, nothing to say.
#[test]
fn the_flock_the_level_streams_carries_the_bodies_its_art_paints() {
    use ll_render::Renderer;
    let Ok(mut renderer) = pollster::block_on(Renderer::new()) else {
        return; // no adapter: offscreen tests skip, as in `present::belt_bundle`
    };
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let level = assets::load(&mut renderer, &dir).expect("the cooked RAN.01 bundle loads");
    let owners = ownership(
        &level.manifest.objects,
        the_air_the_level_authors(&level.manifest),
        the_water_the_level_authors(&level.manifest),
    );
    let flock: Vec<Creature> =
        actors(&level, &owners, Tunables::default()).into_iter().filter(|animal| animal.flies_the_screen()).collect();
    assert!(
        flock.len() >= 10,
        "RAN.01's five members stream a flock over its two strips ({} built, five a strip)",
        flock.len()
    );
    let mut painted_in_a_canvas = 0;
    for animal in &flock {
        let object = &level.manifest.objects[animal.src_index];
        let anim_index = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
        let sheet = &object.anims[anim_index].sheet;
        let frame =
            present::sheet_frame(&level, sheet, creatures::rest_frame(object)).expect("the member's rest frame");
        let (wide, high) = present::frame_body(frame);
        let (left, top, right, bottom) = animal.body_box();
        assert!(
            right - left <= wide as f32 && bottom - top <= high as f32,
            "{}'s stream body is wider than the art it paints: a {}×{} box for a {}×{} bird",
            sheet,
            right - left,
            bottom - top,
            wide,
            high
        );
        if frame.width as i32 > wide + 32 {
            // A canvas wider than the art by more than a margin: this
            // member is spelled the `.SEQ` element way, not baked
            // around its creature — the case the ask is about.
            painted_in_a_canvas += 1;
            assert!(
                right - left <= wide as f32 && (frame.width - 16) as f32 > wide as f32,
                "{sheet} paints a {}×{} bird in a {}×{} canvas and the body stood on the canvas",
                wide,
                high,
                frame.width,
                frame.height
            );
        }
    }
    assert!(
        painted_in_a_canvas > 0,
        "and the ask is not vacuous: these members ARE painted inside a canvas wider than the bird ({painted_in_a_canvas} of them)"
    );
}
/// The level writes ammunition: both its birds end their own records
/// with `POCISK,jajo.ani,jajo.mov,0,0`, and the cook keeps such a
/// line AT the animal that wrote it, with `attached_to` naming that
/// animal. The class is the fruit's — same three states, same `F
/// 1200,-300` flight word — but the art and the script are the
/// egg's own, and the free-placed fruit the trees hang stays what
/// the lion's throw reads.
#[test]
fn the_level_s_birds_carry_their_own_eggs() {
    let manifest = zaria();
    for kind in ["SEP", "SEP2"] {
        let bird = manifest
            .objects
            .iter()
            .find(|candidate| candidate.kind == kind)
            .unwrap_or_else(|| panic!("ZARIA.01 places a {kind}"));
        let egg = ThrowRecord::carried_by(&manifest.objects, "POCISK", bird.pos, &Tunables::default())
            .unwrap_or_else(|| panic!("{kind}'s own record carries a POCISK line"));
        let object = &manifest.objects[egg.src_index];
        assert_eq!(object.attached_to, Some(bird.pos), "it belongs to that bird");
        assert_eq!((object.pos.left, object.pos.top), (bird.pos.left, bird.pos.top), "…and stands with it");
        assert!(
            object.anims.iter().any(|anim| anim.sheet == "pocisk_jajo"),
            "drawn from the egg art its own line names, not the coconut's"
        );
        assert_eq!(egg.launch, (1200.0, -300.0), "the flight word of the class");
        assert!(egg.smoke_seconds > 0.0, "and its own smoke: this JAJO.MOV writes it");
    }
    let fruit = ThrowRecord::find(&manifest.objects, "POCISK", &Tunables::default()).expect("the trees hang fruit");
    assert!(
        manifest.objects[fruit.src_index].anims.iter().any(|anim| anim.sheet == "pocisk_kokos"),
        "the lion's throw still reads the free-placed record"
    );
    assert_eq!(
        manifest
            .objects
            .iter()
            .filter(|candidate| candidate.attached_to.is_some() && candidate.kind == "POCISK")
            .count(),
        2,
        "and only the two ammunition lines of the animals' records were re-parented"
    );
}
/// …and no machine may run the crown. Its rest state really IS
/// gated, so the data reads it as a wound set piece — but the
/// machine draws the rest frame and waits, so the twist `entities::Crown`
/// had started on the placement's own animator was never drawn:
/// the crown marked its spot, said so in the log, and stood there
/// still for the whole six seconds. One owner per placement, and
/// its own record says the crown's is the body that raises
/// `A_TWIST` on `K_GEN1`.
#[test]
fn the_crown_belongs_to_its_own_body_and_never_to_the_machine() {
    let manifest = zaria();
    let crown = &level_crowns(&manifest.objects, &Tunables::default())[0];
    let object = &manifest.objects[crown.src_index];
    assert_eq!(
        object.anims[crown.showing(object)].gate.as_deref(),
        Some("K_NEVER"),
        "its standing state IS gated — that is why the machine claimed it"
    );
    assert!(
        level_gadgets(
            &manifest.objects,
            &ownership(
                &manifest.objects,
                the_air_the_level_authors(&manifest),
                the_water_the_level_authors(&manifest),
            ),
            Tunables::default()
        )
        .iter()
        .all(|machine| machine.src_index != crown.src_index),
        "and the machine does not have it"
    );

    // And nothing takes the crown back: the turning state is the
    // last state this placement has.
    let reached = Crown { turned: true, ..crown.clone() };
    assert_eq!(object.anims[reached.showing(object)].state, "A_TWIST", "reached, it is turning — and stays turning");
}
/// What drives a placement is decided by its record. The level's
/// last vulture is the case that shows the difference: `SEP2`
/// gates ONE row — its `A_DEAD`, behind `K_NEVER`, the death that
/// holds — and the earlier reading, "any gated state makes a
/// machine", claimed it for the set-piece machine. The draw path
/// then asked the machine for a frame instead of the animal: the
/// vulture stood on one still picture all through its own fight
/// while its body went on hitting the lion. A machine is a
/// placement whose REST state is gated, which is every real
/// machine of this level and none of its animals.
#[test]
fn the_level_s_last_animal_is_never_run_as_a_machine() {
    let manifest = zaria();
    let machines = level_gadgets(
        &manifest.objects,
        &ownership(&manifest.objects, the_air_the_level_authors(&manifest), the_water_the_level_authors(&manifest)),
        Tunables::default(),
    );
    let armed = |kind: &str| {
        manifest.objects.iter().enumerate().any(|(object_index, object)| {
            object.kind == kind && machines.iter().any(|machine| machine.src_index == object_index)
        })
    };
    for kind in ["PALMA", "KATAPULT", "DRABINKA", "LINA", "POCISK"] {
        assert!(armed(kind), "{kind} rests behind a gate: a machine");
    }
    for kind in ["SEP", "SEP2", "NOSOROG", "RYBA", "PAJAK", "LICHA"] {
        assert!(!armed(kind), "{kind} answers through its own animal body");
    }
    let sep2 = manifest.objects.iter().find(|object| object.kind == "SEP2").expect("the level's last animal");
    assert!(creatures::is_actor(sep2, None, None), "and it is an animal the level placed");
    assert_eq!(
        sep2.anims.iter().find(|anim| anim.state == "A_ATAK").map(|anim| anim.timeline.len()),
        Some(12),
        "whose attack art exists and must be the thing drawn"
    );
}
fn palm_at(trunk_left: i32, crown: [(i32, i32); 2]) -> ll_format::manifest::PlacedObject {
    let to_point = |point: (i32, i32)| ll_format::manifest::PointI32 { left: point.0, top: point.1 };
    ll_format::manifest::PlacedObject {
        kind: "PALMA".into(),
        pos: ll_format::manifest::PointI32 { left: trunk_left, top: 0 },
        raw: false,
        collision: crown.map(to_point).to_vec(),
        anims: Vec::new(),
        bounds: None,
        scope: Vec::new(),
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
#[test]
fn the_branch_by_the_parrots_lays_its_own_record_line() {
    // The `ANIPL2` dummy the level writes as `BRANCH,dummy,branch.mov,
    // 1532,279` with the collision `1 0,-10;80,-10;` — the cook
    // resolves that to the world line below, and it is the ground the
    // user asked for ("near parrots is branch without leafs it should
    // be solid", 2026-12-05). `gadgets::tend_branch` owns the other
    // half of that record: the break, and the regrowth that lays it back.
    let mut branch = palm_at(1_532, [(1_532, 269), (1_612, 269)]);
    branch.kind = "BRANCH".into();
    assert_eq!(
        branch_lines(std::slice::from_ref(&branch)),
        vec![vec![
            ll_format::manifest::PointI32 { left: 1_532, top: 269 },
            ll_format::manifest::PointI32 { left: 1_612, top: 269 },
        ]],
        "the line the record wrote, at the place the cook resolved it to"
    );
    // The family is named, not the shape: a palm's crown has its own
    // path, and a branch with no authored line lays nothing.
    assert!(branch_lines(std::slice::from_ref(&palm_at(1_532, [(1_532, 269), (1_612, 269)]))).is_empty());
    let mut bare = branch;
    bare.collision = Vec::new();
    assert!(branch_lines(std::slice::from_ref(&bare)).is_empty(), "no line, no ground");
}

/// THE ORDER AN END IS ASKED IN, read off the records: a level's end
/// is what its STATES, then its REGIONS, then its EDGE write
/// (docs/roadmap/v0.3-0.9.md, the RAN.01 census answer 7). This is
/// the first half of that sentence — the states' half — measured over
/// the bundles as they are accepted, dated 2026-12-06. ZARIA.01 ends
/// through its lion's `A_ODLOT` (`seq=end`, the vulture taking him);
/// ZARIA.02 through the word its crocodile's death rows write, `GEN
/// AC_XCHG_LEVEL`. RAN.01 writes NEITHER — no ending state, no
/// `AC_XCHG_LEVEL` in any placement — and names no region, which is
/// exactly the level its own far face answers for. Nothing here names
/// a level: the answer comes from the records.
#[test]
fn which_levels_state_an_end_of_their_own_is_what_their_records_write() {
    assert!(states_its_own_end(&zaria()), "ZARIA.01 states its end through its lion's departure rows");
    let zaria_02 = {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ZARIA.02 manifest (test needs it)");
        ron::from_str::<Manifest>(&text).expect("parse manifest.ron")
    };
    assert!(states_its_own_end(&zaria_02), "ZARIA.02 states its end through its crocodile's death rows");

    // ENA.03 states its end the third way — the lion's OWN state
    // table writing the change (`A_CHANGE_LEVEL`, walked to from
    // his `[A_FINISH_LEVEL]`): the v0.4 order's C6, 2026-12-12.
    // Measured at the bundle this sitting; it is exactly why the
    // far face must NOT end this level.
    let ena = {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
        ron::from_str::<Manifest>(&text).expect("parse manifest.ron")
    };
    assert!(
        states_its_own_end(&ena),
        "ENA.03 states its end through its lion's own finish rows — the change state is in his table"
    );
    assert!(
        ena.animations.iter().any(|state| state.state == "A_CHANGE_LEVEL" || state.state == "A_FINISH_LEVEL"),
        "…and it is his state table that says so: the change state and the walk to it, \
         no `A_ODLOT` and no placed object's word anywhere in the bundle"
    );
    assert!(
        !ena.animations.iter().any(|state| state.state == "A_ODLOT")
            && !ena.objects.iter().any(|object| object
                .anims
                .iter()
                .any(|anim| anim.signals.iter().any(|(_, word)| word == "AC_XCHG_LEVEL"))),
        "…the other two shapes are absent at ENA.03: this is the third shape alone"
    );

    let ran = {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
        ron::from_str::<Manifest>(&text).expect("parse manifest.ron")
    };
    assert!(!states_its_own_end(&ran), "RAN.01 states no end at all: no ending state and no word to change the level");
    assert!(ran.regions.is_empty(), "…and no region asks one either, so its edge is what ends it");
    assert_eq!(
        ran.walls.iter().map(|blockade| blockade.left).max(),
        Some(ran.level.world_size.width as i32),
        "and the face the level ends at IS its world's width — the edge and the wall are one record"
    );
}

#[test]
fn every_authored_palm_crown_is_ground() {
    // All THREE ZARIA.01 palms carry authored crown lines, and
    // all three hold the lion — the crowns ARE the pond route
    // (549 rock -> 475 -> 380 -> 320).
    let objects = [
        palm_at(820, [(838, 475), (900, 475)]),
        palm_at(965, [(885, 380), (947, 380)]),
        palm_at(1010, [(930, 320), (992, 320)]),
    ];
    let crowns = palm_crowns(&objects);
    assert_eq!(crowns.len(), 3, "every authored crown becomes terrain");
    assert_eq!(
        crowns[1],
        vec![
            ll_format::manifest::PointI32 { left: 885, top: 380 },
            ll_format::manifest::PointI32 { left: 947, top: 380 },
        ]
    );
    // A palm without an authored line contributes no platform.
    let mut bare = palm_at(700, [(1, 2), (3, 4)]);
    bare.collision = Vec::new();
    assert!(palm_crowns(std::slice::from_ref(&bare)).is_empty(), "no crown line, no platform");
}

/// WHICH MODELS AND HOW MANY BIRDS A GENERATOR'S STRIP RUNS (the
/// user's tenth word, 2026-12-07: "density still is to low, avarage
/// should be visible 3+- birds on screen at once", and the twentieth,
/// 2026-12-08: "that model of bird not appears, and now there to
/// many birds after fix"). Asked on the shipped records, because the
/// numbers are measured against what they place: `PTAKI.DES` writes
/// five `GPTAK_RA` members — two under blocks whose strip ends at
/// x=12 250, three under blocks whose strip begins at 16 200. CITED,
/// NOT DROPPED: that five-entry list — the count over a strip is the
/// engine's (`flock_stream_size`) and which of the flock's models
/// carry it is the engine's too WHERE THE RECORDS ARE SILENT, so a
/// model that names no strip answers every sky of its flock (the
/// twentieth word, unchanged for that half); where a record DOES name
/// one, that member belongs to that sky and its art is carried into
/// no other member's — the user's word of 2026-12-10, "orzel still
/// appears on begining, shouldnt", read at the block that stands the
/// orzel's member at x=16 200, the level's last stage. The strips
/// themselves stay the record's, and no bird of one crosses into the
/// other's sky (the 2026-12-07 strip law, untouched).
#[test]
fn the_flock_streams_its_models_over_the_skies_their_records_author() {
    let ran = {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
        ron::from_str::<Manifest>(&text).expect("parse manifest.ron")
    };
    let birds: Vec<&PlacedObject> = ran.objects.iter().filter(|object| object.kind == "GPTAK_RA").collect();
    assert_eq!(birds.len(), 5, "the placement list, as the level wrote it");
    let mut strips: Vec<[i32; 2]> = birds.iter().map(|bird| bird.bounds.expect("its own block's strip")).collect();
    strips.sort_unstable();
    strips.dedup();
    assert_eq!(strips, [[0, 12_250], [16_200, 28_600]], "two strips, disjoint");
    let props = Tunables::default();
    // A member answers exactly the strip its own record authored (and
    // every sky of its flock, if it names none); each strip runs its
    // stream size to the bird over exactly those members, the
    // remainder carried by the lowest-placed of them.
    for strip in strips {
        let answers: Vec<usize> = birds
            .iter()
            .enumerate()
            .filter(|(_, bird)| bird.bounds.is_none_or(|[f, t]| [f, t] == strip))
            .map(|(i, _)| i)
            .collect();
        let slots: Vec<usize> =
            (0..answers.len()).map(|rank| slots_of_a_strip(rank, answers.len(), props.flock_stream_size)).collect();
        assert!(slots.iter().all(|each| *each >= 1), "every model answering that sky flies it: {strip:?} {slots:?}");
        let per_strip: usize = slots.iter().sum();
        assert_eq!(per_strip, props.flock_stream_size as usize, "the strip runs its stream size exactly: {strip:?}");
        assert!(
            slots.windows(2).all(|pair| pair[1] <= pair[0] && pair[0] - pair[1] <= 1),
            "no member carries more than one more than an even split: {strip:?} {slots:?}"
        );
    }
    // And the orzel of the record answers ONLY its own sky: the
    // member whose art is `gptak_ra_orzel1`/`_orzel2` names the
    // eastern strip, so the western strip answers to the two members
    // its own blocks drew and the orzel carries no bird there — no
    // corner-hunting model over the level's opening.
    let orzel = birds
        .iter()
        .position(|bird| bird.anims.iter().any(|anim| anim.sheet.contains("orzel")))
        .expect("the orzel member, named by its own art");
    assert_eq!(birds[orzel].bounds.expect("the orzel's authored sky"), [16_200, 28_600]);
    let west_answers: Vec<usize> = (0..birds.len()).filter(|i| birds[*i].bounds == Some([0, 12_250])).collect();
    assert_eq!(west_answers, [0, 1], "the west strip answers to the two members its own records drew");
    assert!(!west_answers.contains(&orzel), "the orzel's record draws no bird for the west sky");
}

/// THE CHAIN-HUNG ANCHORS: what part of their picture a body is asked
/// against (the owner, 2026-12-13: "he takes dmg for hit but only for the
/// hit in the anchor part… they moving and hurt but only by touch anchor
/// part not chain"). Read off ENA.03's shipped bundle, the only level that
/// hangs any: the boxes are the metal at the end of the picture away from
/// the ring the picture is drawn by, at every row of the swing the level
/// wrote — and the ring, which is where the chain hangs from, is never
/// inside one.
#[test]
fn the_anchors_part_of_the_picture_is_the_metal_at_the_end_away_from_its_chain() {
    let manifest = ena_03();
    let anchors = the_chain_hung_anchors(&manifest);
    assert_eq!(anchors.len(), 2, "the two `KOTWICA` placements, and no other kind");
    let ring_inside = |box_: (f32, f32, f32, f32), ring: (f32, f32)| {
        ring.0 >= box_.0 && ring.0 <= box_.2 && ring.1 >= box_.1 && ring.1 <= box_.3
    };
    for anchor in &anchors {
        let object = &manifest.objects[anchor.object];
        let ring = (object.pos.left as f32, object.pos.top as f32);
        let rows = object.anims[0].timeline.len();
        assert!(rows > 30, "the swing is the level's own state, not a still picture");
        for row in 0..rows {
            let asked = Anchor { row, ..anchor.clone() };
            let metal =
                asked.the_anchors_part_of_the_picture(object, &manifest).expect("every row of the swing draws ink");
            let picture = crate::placed_picture_box(&manifest, object, 0, object.anims[0].timeline[row].0)
                .expect("the row's own picture, placed as the draw places it");
            assert!(
                metal.0 >= picture.0 && metal.1 >= picture.1 && metal.2 <= picture.2 && metal.3 <= picture.3,
                "row {row}'s metal box is not inside the picture that row draws"
            );
            assert!(
                (metal.2 - metal.0) * (metal.3 - metal.1) < (picture.2 - picture.0) * (picture.3 - picture.1),
                "row {row} prices the whole picture, chain and all"
            );
            assert!(!ring_inside(metal, ring), "row {row} prices the ring the chain hangs at");
        }
    }
    // The exact numbers, measured on the shipped frames: the (1580,50)
    // anchor's first frame is a 254×111 cell drawn by its (253,4) ring, so
    // its metal is the 111×111 square at the far end; the (1400,50) one is
    // a 180×57 cell drawn by its (178,24) ring, so 57×57 at its far end.
    let at = |post: (i32, i32)| {
        anchors
            .iter()
            .find(|anchor| {
                let pos = manifest.objects[anchor.object].pos;
                (pos.left, pos.top) == post
            })
            .expect("the level hangs an anchor there")
    };
    let high = at((1580, 50));
    assert_eq!(
        high.the_anchors_part_of_the_picture(&manifest.objects[high.object], &manifest),
        Some((1327.0, 46.0, 1438.0, 157.0)),
        "the metal of the first swing, at its opening row"
    );
    let low = at((1400, 50));
    assert_eq!(
        low.the_anchors_part_of_the_picture(&manifest.objects[low.object], &manifest),
        Some((1222.0, 26.0, 1279.0, 83.0)),
        "the metal of the second swing, at its opening row"
    );
    // And the box belongs to the row: the first anchor's sixth row is a
    // 128×247 cell hung from its (123,1) ring, so its metal has moved to
    // the bottom of the picture — a box that stood still through the swing
    // would price the air where the metal is not.
    let swung = Anchor { row: 5, ..high.clone() };
    let moved = swung.the_anchors_part_of_the_picture(&manifest.objects[high.object], &manifest).expect("its metal");
    assert!(moved.3 > 250.0, "row 5 hangs the metal below where row 0 stood it: {moved:?}");
}

/// ENA.03, the open-water level: the one bundle that hangs its anchors.
fn ena_03() -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    ron::from_str(&text).expect("parse manifest.ron")
}
