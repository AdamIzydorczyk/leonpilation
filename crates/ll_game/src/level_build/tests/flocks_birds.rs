//! The flocks and birds the level's records stream: the crown
//! line their sky hangs at, the bodies its art paints, the eggs
//! its birds carry, and the models streamed over the skies the
//! records author.

use super::*;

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
