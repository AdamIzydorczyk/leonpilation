//! The solid word that stands faces whatever the picture is, and
//! the walls of the corridor: closed at every reachable line, the
//! fallen wall's passage open above its foot stone, its columns only
//! its pile and the level's own stone.

use super::*;

/// THE `SOLID` WORD STANDS THE FACES, WHATEVER THE PICTURE IS (the law's
/// correction of 2026-12-12, at the owner's window: "walls doesnt works").
/// ENA.03 marks five of its pictures `SOLID2` — the wall it threads, the
/// głaz stone at that wall's foot, the oil film at the water's line, the
/// coral plant at (305,610) and the ship's art at (1 467,0). Three stand
/// faces from the picture their own state draws (`wall_art`) — and the
/// standing wall stands the COLUMN its art frames, top of the map to
/// bottom of the picture, at the outermost edges the drawing reaches
/// (the owner's blocking ruling of 2026-12-15, docs/JOURNAL.md; see
/// `close_the_column`); two are the level's painted atmosphere and stand
/// nothing.
/// The plant is the owner's correction of 2026-12-13 at his window: his
/// list refused it by name that same day ("the first one is not solid")
/// and his later word stood it — "here lion should be blocked, find best
/// way to do it, solid plant is option" (`is_a_solid_plant`). The foot
/// stone is the point: the rock's faces stop at y=525 and the sand
/// runs at y≈560, so on the rock's faces alone a body at the ground line
/// walks through a 35 px gap under a wall that is drawn whole; the głaz's
/// record — its picture's box is x=1734..1958, y=499..705 — is what the
/// level wrote to close it, and its own drawn edges (x=1734 at the sand,
/// x=1781 at y=499..555) are what a body meets.
/// The two that stay refused are named at the level's own records (each
/// at `is_painted_atmosphere`): the ship's art spans x=1288..1630 from
/// the surface to y=481 and would wall the mid corridor; the oil film is
/// the water's own line at x=1619..2241 and closes the only lane the
/// level's eight `RBLOK` staircases leave. The plant's own consequence,
/// read before the word stood and kept with it: its box holds the
/// level's TOOL (the reins at (330,500)) and starts its lion west of it,
/// and the way in is now over the top — the faces stop at y=206. The
/// faces follow the art, so the tool sits in open water beside the stem
/// and is reached from there (the owner's "too thick… i cant reach the
/// reins", 2026-12-14; see §A `SOLID` WORD STANDS ITS FACES). The
/// seated stone keeps its own law apart from all of them: its faces come
/// when it comes to rest (`Boulder::side_walls`), so the load stands none
/// of them here.
#[test]
#[allow(clippy::too_many_lines)]
// This pin IS the armed list: it reads every face the load stands at the
// bundle, kind by kind, and the edges of the bands a body meets at the
// opening lane. Shortening it would mean the pin no longer covers the whole
// reading the law makes.
fn the_solid_word_stands_faces_whatever_the_picture_is() {
    let level = ena03_records();
    let owners = ena03_owners(&level);
    let rock = level.manifest.objects.iter().position(|object| object.kind == "SKALA").expect("ENA places its wall");
    let object = &level.manifest.objects[rock];
    let mut gadgets = crate::level_build::level_gadgets(&level.manifest.objects, &owners, Tunables::default());
    let height = level.manifest.level.world_size.height as f32;
    let mut terrain = Terrain::from_polylines(&level.manifest.ground.polylines, height);
    arm_the_wall_faces(&mut gadgets, &owners, &level, &mut terrain);
    let mut stood = terrain.wall_faces().collect::<Vec<_>>();
    stood.sort_by(|a, b| a.total_cmp(b));
    assert_eq!(
        stood.len(),
        39,
        "the wall's picture closes its column — two faces, x=1563 west (the west edge of the `RBLOK` stair the level stands in front of the wall, `stair_west_line`) and x=1945 east (its art's outer edge), the whole height of the passage (the owner's blocking ruling of 2026-12-15 and the same day's scenarios at this wall) — its foot stone stands 10 and the coral the owner named 27, the edges each of those states draws — and nothing at all for the two that stay painted atmosphere: the ship at x=1288..1630, the oil film at x=1619..2241"
    );

    // THE SAME WORD, ASKED PICTURE BY PICTURE: the three the owner has
    // named stand their art's edges, the two he has not stand nothing.
    let stands = |kind: &str| {
        level
            .manifest
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| object.kind == kind)
            .map(|(index, object)| wall_faces(&level, index, object, 0).len())
            .sum::<usize>()
    };
    assert_eq!(
        stands("SKALA"),
        2,
        "the wall the level threads: a standing wall rock closes its whole column — two faces at the outer edges `skala_0001` draws anywhere on it, from the top of the map to the bottom of its art (`close_the_column`, his 2026-12-15 word that the wall must block)"
    );
    assert_eq!(stands("GLAZ"), 10, "the foot stone at its foot: `glaz_glaz` as it is drawn");
    assert_eq!(
        stands("OLEJ"),
        0,
        "the oil film at the water's line writes the word and stands nothing (`is_painted_atmosphere`)"
    );
    assert_eq!(
        stands("ANIBACK"),
        27,
        "…and of the level's `ANIBACK` pictures only the coral at (305,610) is raised out of that refusal (`is_a_solid_plant`): its 27 faces. The ship's art at (1 467,0) stays paint."
    );

    // THE WALL IS AS THICK AS THE PLANT AND AS TALL AS ITS PICTURE — the
    // owner's two conditions at his window, 2026-12-14: "the wall can be
    // as thin as possible, but it should be tall enough that the oysters
    // can't be easily bypassed", "and the wall should align with the
    // plant's stem". Read at the bands a body is asked at.
    let plant = level
        .manifest
        .objects
        .iter()
        .position(super::is_a_solid_plant)
        .expect("the coral at (305,610) is the one picture the owner named");
    let faces = wall_faces(&level, plant, &level.manifest.objects[plant], 0);
    assert_eq!(
        faces.len(),
        27,
        "one `A_RUN` state drawing `aniback_krzak`, a 166×406 picture, walked down both its sides: 13 faces west, 14 east (`wall_art`); the frame box stood two"
    );
    let tallest = (
        faces.iter().map(|face| face.top).fold(f32::MAX, f32::min),
        faces.iter().map(|face| face.bottom).fold(f32::MIN, f32::max),
    );
    assert_eq!(
        tallest,
        (206.0, 611.0),
        "…and the wall keeps the height the art draws, topmost ink at y=206 to the foot at y=611, past the level's sand at y≈560: the opening is still crossed over the top and still priced by the school the level hung there"
    );
    let at_line = |head: f32, feet: f32| {
        let mut edges =
            faces.iter().filter(|face| face.top < feet && face.bottom > head).map(|face| face.face).collect::<Vec<_>>();
        edges.sort_by(|left, right| left.total_cmp(right));
        edges
    };
    assert_eq!(
        at_line(444.0, 500.0),
        vec![252.0, 261.0, 270.0, 308.0, 314.0, 329.0],
        "at the tool's own line the wall is the stem the art draws: the edges live at that band are x=252..270 on the west and x=308..329 on the east, around 64 px of ink (measured 2026-12-14). The frame's box stood x=209 and x=375 there — 166 px of faces for one plant — and that is the thickness the owner was at when he said it was too thick"
    );
    assert_eq!(
        at_line(514.0, 570.0),
        vec![270.0, 279.0, 308.0, 325.0],
        "…and at the seabed it is 55 px of coral, x=270..325, which is the plant's drawn base"
    );

    // The wall is as thick as the level draws it closed. The column law
    // of 2026-12-15 stands the standing rock at its art's outermost
    // edges, x=1945 east, and since the same day's blocking scenarios
    // its WEST line is the west edge of the `RBLOK` stair the level
    // stands in front of the wall, x=1563 (`stair_west_line`) — at EVERY
    // line of its passage; the rock's faces still stop at y=524 and 35 px
    // of open water run to the sand, and the głaz the level set at its
    // foot stands faces from y=499 to 705 and 73 px west of its own
    // picture — that is what a body INSIDE the column meets at the sand.
    let mut rock_only = Terrain::from_polylines(&level.manifest.ground.polylines, height);
    rock_only.add_walls(&wall_faces(&level, rock, object, 0));
    assert_eq!(
        rock_only.wall_ahead(1_500.0, 1_800.0, 20.0, 500.0, 556.0),
        Some(1_563.0),
        "the rock alone stops a body at the sand line — its column's west line, the west edge of the stair the wall stands in, held at every height now"
    );
    assert_eq!(
        terrain.wall_ahead(1_600.0, 1_800.0, 20.0, 500.0, 556.0),
        Some(1_734.0),
        "…and inside that column the foot stone the level set there is met first: the wall holds at x=1734 at the sand, as its two pictures draw it (the głaz's ink reaches its frame's west edge only at the sand line — at y=499..555 the same probe is met at x=1781)"
    );
    assert_eq!(
        terrain.wall_ahead(1990.0, 1920.0, 20.0, 500.0, 556.0),
        Some(1945.0),
        "…and the same from the east, where the rubble of a crumbled wall will stand — the column's east line, met before the foot stone's drawn edge at x=1939 (the column law of 2026-12-15, asked at the sand line too)"
    );
    assert_eq!(
        terrain.wall_ahead(1_400.0, 1_900.0, 20.0, 60.0, 100.0),
        Some(1_563.0),
        "at the water's line it is the column that holds: the stair-line face, x=1563, at the surface too — before the column law the same probe was met at the silhouette's x=1861 and a swimming lion could wrap the stepped waist or rise past the picture's top (measured 2026-12-15; the owner's ruling that the wall must block, and the same day's word that the block stands where the level draws the passage closed, not at the art's edge)"
    );

    // TWO PAINTED PICTURES HOLD NOBODY, each at the measurement that
    // says why. The oil film is the water's own line —
    // its box begins 10 px ABOVE the level's roof record at y=20 — and
    // standing it would close the one lane the level's staircases leave:
    // a body at the surface line, top at y=20 and foot at 76, threads the
    // gap between the world's edge and the crown step at (2 600,50..81)
    // past the wall's column — east of its faces, where nothing else
    // stands either. With the oil stood it that lane stops at x=1 587,
    // 32 px short of the first of them. Measured 2026-12-12, same
    // reading in the run. (This test first probed from x=1 550, whose
    // forward edge already stood inside the wall column's west face —
    // a straddled face answered nothing under the sweep law alone; the
    // push-hold of 2026-12-16 answers it, so the probe now runs clear
    // of the column, which the assertion above already pins.)
    assert_eq!(
        terrain.wall_ahead(1_980.0, 2_300.0, 32.0, 20.0, 76.0),
        None,
        "the surface line runs through the oil the level drew at the same word: the level's own lane is open"
    );

    // THE PLANT STANDS, at the owner's word of 2026-12-13 — "here lion
    // should be blocked, find best way to do it, solid plant is option" —
    // and the lane it walls is the level's own opening: the lion starts at
    // x=105.9 and the tool the level hands him stands INSIDE the plant's
    // box at (330,500). Read off the shipped art — one `A_RUN` state
    // drawing `aniback_krzak`, a 166×406 picture hung from its (305,610)
    // ring — the faces follow that picture down both its sides, 13 west and
    // 14 east, and the way round is what the art's own top edge says:
    // above y=206 nothing holds anybody. The faces hugging the stem are also
    // what make the tool reachable: a body held against the stem's east face
    // at x=329 spans x=329..393, and the tool's box (x=323..343) lies
    // inside it — while the box faces held the same body at x=375..439, with
    // the tool buried inside a wall it could never cross (the owner's "too
    // thick… i cant reach the reins", 2026-12-14).
    assert_eq!(
        terrain.wall_ahead(120.0, 300.0, 32.0, 444.0, 500.0),
        Some(252.0),
        "the plant the owner named holds the opening lane at its drawn west face — a body pushed east from the spawn comes to rest at centre 220, where the box left it at 177"
    );
    assert_eq!(
        terrain.wall_ahead(420.0, 120.0, 32.0, 444.0, 500.0),
        Some(329.0),
        "…and at the stem's drawn east face, from the tool side out — x=329, not the frame's x=375; this is the face the accepted route stands against when it takes the tool"
    );
    assert_eq!(
        terrain.wall_ahead(120.0, 420.0, 32.0, 144.0, 200.0),
        None,
        "…and over the top of its faces the water is open: that is the way the opening goes now"
    );
    assert_eq!(
        terrain.wall_ahead(120.0, 300.0, 32.0, 528.0, 560.0),
        Some(270.0),
        "the same at the seabed line — held east at the sand the body comes to rest at centre 238 (270 − `lion::BODY_HALF`), against the drawn base of the stem; the box held it at 177 at every depth, which is what the routes of `scripts/recipes/ena-03.sh` measured before the picture was read"
    );
    // The ship drawn across the mid corridor keeps the same `SOLID2`
    // word and the same refusal — the owner has not named it, and
    // measured (2026-12-12) with it standing, a body pushing east at
    // y=300 stopped at x=1592 and the level's own ride never reached its
    // mount at x=4 996. The ask stops short of x=1 500: past that line
    // the wall's column answers first, since the owner's scenarios at
    // this wall of 2026-12-15 carry its west face to the stair the wall
    // stands in (`stair_west_line`, x=1 563).
    assert_eq!(
        terrain.wall_ahead(1200.0, 1500.0, 32.0, 268.0, 324.0),
        None,
        "the ship the level drew at the same word holds nobody: it is scenery in a swim corridor, and its name has not been asked"
    );
    assert_eq!(
        terrain.wall_ahead(1200.0, 1700.0, 32.0, 268.0, 324.0),
        Some(1_563.0),
        "…and the only face that does answer that wider ask is the wall's column, not the ship"
    );

    // The seated stone keeps its own law: ZARIA.01's three `KAMIEN`
    // write `SOLID` on `[A_STAND]`, and the load stands no face for a
    // picture the boulder law settles on its own.
    let zaria = zaria01_records();
    let zaria_owners = crate::level_build::ownership(
        &zaria.manifest.objects,
        crate::level_build::the_air_the_level_authors(&zaria.manifest),
        crate::level_build::the_water_the_level_authors(&zaria.manifest),
    );
    let mut zaria_gadgets =
        crate::level_build::level_gadgets(&zaria.manifest.objects, &zaria_owners, Tunables::default());
    let mut zaria_terrain =
        Terrain::from_polylines(&zaria.manifest.ground.polylines, zaria.manifest.level.world_size.height as f32);
    arm_the_wall_faces(&mut zaria_gadgets, &zaria_owners, &zaria, &mut zaria_terrain);
    assert_eq!(
        zaria_terrain.wall_faces().count(),
        0,
        "no face is stood at the load for a stone the boulder law settles on its own"
    );
}

/// THE WALL CLOSES THE CORRIDOR AT EVERY LINE HE CAN REACH. The owner's
/// twelfth element (2026-12-15): this element must block the path ahead
/// and be impossible to bypass, from above or below (his words stand at
/// docs/JOURNAL.md). The first reading of this pin stopped the lion at
/// the wall's DRAWN silhouette and called the ceiling record the closer
/// of the top gap — and at the controls that year a lion wrapped the
/// stepped waist or rose past the picture's top, which is that ask
/// refusing. What closes the passage now is the column law of
/// 2026-12-15 (`close_the_column`, `wall_faces`):
///
/// - the wall, while it stands, holds two faces from the TOP OF THE MAP
///   to the bottom of its art (last drawn row y=524): x=1 945 east, the
///   outer edge its `A_RUN`/`A_DESTROY` pictures draw, and x=1 563 west,
///   the west edge of the `RBLOK` stair the level stands in front of
///   that column (`stair_west_line` — the same day's follow-up at this
///   wall: the passage the level draws closed is ~430 px wide and one
///   138 px picture is not the whole of it), so neither the 17 px of
///   water above the picture nor the silhouette's steps are a way round;
///   and
/// - the głaz the level set at its foot, 10 faces from y=499 to y=705 —
///   the wall's column and its foot stone together stand one wall from
///   the map top to below
///   the sand.
///
/// The level's own `ceilings` record — ENA.03 writes one line, `x=0
/// y=20 width=6720`, over the whole corridor the wall stands in — still
/// holds his HEAD at its line, so his feet can never come above y=76;
/// it stands behind the column now, and the column answers the two runs
/// that got across at foot lines 20 and 30 when `--spawn` put a body
/// above the ceiling's own line.
///
/// AT THE CONTROLS (every animal out of the way — `--no-creatures`, so
/// only the terrain the records stand answers him): held east from
/// x=1 350 for 6 s at foot lines 450 and 520 he is stopped at the
/// column's west face, centre x=1 531, both times (measured 2026-12-15,
/// the owner's three scenarios at this wall; his third line, y=100, is
/// the upper passage, whose own current carries a body west before any
/// face answers, so the sweep below is what stands that line). Held
/// west from x=2 000 at foot lines 100 and 300 he is stopped at the
/// column's east face, centre x=1 977, every time. The older sweep —
/// east from x=1 700 and west from x=2 150 at foot lines 30, 40, 60, 90,
/// 120, 150, 200, 250, 300, 350, 400, 450, 480, 500, 520, 540 and 556 —
/// is met every time too, inside the column at the foot stone's
/// 1 734/1 781 at the sand and at the column's 1 945 from the east;
/// the two lines the old reading let cross are closed. His own word for
/// why this is asked, from the same list's plant ruling one day earlier:
/// a wall may be as thin as its pictures make it, but it has to be tall
/// enough that what stands behind it cannot be walked round.
#[test]
fn the_wall_closes_the_corridor_at_every_line_he_can_reach() {
    let level = ena03_records();
    let owners = ena03_owners(&level);
    let mut gadgets = crate::level_build::level_gadgets(&level.manifest.objects, &owners, Tunables::default());
    let height = level.manifest.level.world_size.height as f32;
    let mut terrain = Terrain::from_polylines(&level.manifest.ground.polylines, height);
    arm_the_wall_faces(&mut gadgets, &owners, &level, &mut terrain);
    let (body_half, body_top) = (crate::lion::BODY_HALF, crate::lion::BODY_TOP);

    // THE TWO PICTURES THAT STAND IT, at their own edges.
    let drawn = |kind: &str| {
        let index = level.manifest.objects.iter().position(|object| object.kind == kind).expect("the level places it");
        let faces = wall_faces(&level, index, &level.manifest.objects[index], 0);
        (
            faces.iter().map(|face| face.top).fold(f32::MAX, f32::min),
            faces.iter().map(|face| face.bottom).fold(f32::MIN, f32::max),
            faces.len(),
        )
    };
    assert_eq!(
        drawn("SKALA"),
        (0.0, 524.0, 2),
        "the wall's standing `A_RUN` picture closes its column: two faces, the stair-line west edge and the art's east edge, from the top of the map (y=0) to its last drawn row at 524"
    );
    assert_eq!(
        drawn("GLAZ"),
        (499.0, 704.0, 10),
        "…and the foot stone the level set under it, 10 more, y=499 to below the sand"
    );

    // THE LEVEL'S OWN CEILING, read off its records: one line at y=20
    // across 6 720 px, which covers the wall's columns (x=1 807..1 945)
    // and is therefore the highest his head may stand where the wall is.
    let ceilings = level.manifest.ceilings.iter().map(|line| (line.left, line.top, line.width)).collect::<Vec<_>>();
    assert_eq!(ceilings, vec![(0, 20, 6_720)], "the one ceiling line this level writes");
    assert_eq!((body_top, body_half), (56.0, 32.0), "a body of this engine is 64 px wide and 56 px tall");
    let his_highest_feet = ceilings[0].1 as f32 + body_top;
    assert_eq!(
        his_highest_feet, 76.0,
        "the ceiling line plus his own height is where his feet stop: 39 px below the top of the wall's art"
    );

    // EVERY LINE HE CAN REACH, BOTH WAYS. `wall_ahead` is exactly the
    // question a body asks: a face answers only if it spans part of the
    // head-to-feet band, so `None` would be an open lane. The spans asked
    // reach past the set piece on both sides — 600 px of approach and
    // 350 px beyond, the column's 382 px and the foot stone's 224
    // covered — so an open lane anywhere in it is reported.
    let met_from_the_west = |feet: f32| terrain.wall_ahead(1_400.0, 2_000.0, body_half, feet - body_top, feet);
    let met_from_the_east = |feet: f32| terrain.wall_ahead(2_200.0, 1_850.0, body_half, feet - body_top, feet);
    // …and from INSIDE the column: what the foot stone the level set at
    // the wall's foot stands, with none of the column's own faces near.
    let met_inside_the_column = |feet: f32| terrain.wall_ahead(1_600.0, 1_800.0, body_half, feet - body_top, feet);
    let mut lanes = Vec::new();
    let mut feet = his_highest_feet;
    while feet <= 556.0 {
        let (west, east) = (met_from_the_west(feet), met_from_the_east(feet));
        if west.is_none() || east.is_none() {
            lanes.push((feet, west, east));
        }
        feet += 20.0;
    }
    assert!(
        lanes.is_empty(),
        "no open lane from the ceiling's own line to the seabed, and every line between: {lanes:?}"
    );

    // AND WHAT HOLDS HIM IS THIS SET PIECE AND THE STAIR IT STANDS IN,
    // at every one of those lines: the face that answers stands at a
    // drawn edge of the wall's column (x=1 563…1 945) or of the foot
    // stone under it (x=1 734…1 958) — no face this engine added around
    // them.
    let held_by_the_set_piece = |feet: f32| {
        [met_from_the_west(feet), met_from_the_east(feet)]
            .into_iter()
            .map(|met| met.expect("asked above: every line is met"))
            .filter(|face| (1_563.0..=1_958.0).contains(face))
            .count()
    };
    let mut feet = his_highest_feet;
    while feet <= 556.0 {
        assert_eq!(
            held_by_the_set_piece(feet),
            2,
            "foot line {feet}: both approaches are met by the wall's column or its foot stone, at their drawn edges"
        );
        feet += 20.0;
    }

    // THE FACES THAT ANSWER, at the two extremes — so the sweep above
    // cannot pass on some face that stopped existing.
    assert_eq!(
        met_from_the_west(76.0),
        Some(1_563.0),
        "at the highest line the ceiling leaves, the column holds him at its west line — the west edge of the stair the wall stands in"
    );
    assert_eq!(met_from_the_east(76.0), Some(1945.0), "…and at its outer east line from that side");
    assert_eq!(
        met_from_the_west(556.0),
        Some(1_563.0),
        "at the seabed the same column holds him first — its faces reach y=524, below the foot of the stair"
    );
    assert_eq!(
        met_inside_the_column(556.0),
        Some(1_734.0),
        "…and the foot stone the level set there holds a body that is already inside the column"
    );
    assert_eq!(
        met_from_the_east(556.0),
        Some(1_945.0),
        "…and the column's east line, met before the stone's 1 939 from that side"
    );

    // AND NO LANE AT ALL, not even the two the old reading let a
    // `--spawn`-placed body take: a body at foot y=34 — above the
    // picture's own top, above the ceiling line it can never swim to —
    // is met by the column too, because the column stands from the top
    // of the map, not from the top of the art. The owner's ruling was
    // that the wall is impossible to bypass, from above or from below
    // (2026-12-15, docs/JOURNAL.md); the 17 px
    // gap the 1996 records leave between picture and roof is exactly
    // what this cites and overrides.
    assert_eq!(
        met_from_the_west(34.0),
        Some(1_563.0),
        "a body whose feet stand at y=34, above every face the old face law drew, is met by the column"
    );
    assert_eq!(met_from_the_east(34.0), Some(1945.0), "…from either side");
    assert!(
        his_highest_feet > 37.0,
        "the level's own ceiling keeps his feet 39 px below the top of the art — and the column is what holds the 17 px above it"
    );
}

/// WITH THE WALL DOWN THE PASSAGE IS OPEN, AND WHERE IT IS STILL SHUT IS
/// THE LEVEL'S OWN NUMBER (his list of 2026-12-15, his wall element:
/// *"…eventually the entire structure should collapse, unlocking the
/// passage"*). THE DECISION, STATED: a fallen wall DOES still stand faces —
/// its `A_IDLE` writes `SOLID2` like every other state of this machine, and
/// the face law of 2026-12-14 takes a machine's faces from its states' own
/// words, so refusing this one word would be an engine choice about a record
/// that was never contradicted (`the_wall_stands_the_faces_its_states_write_-
/// and_they_follow_it_state_by_state` keeps that law, and the walls a body
/// meets are the same in every case that meets it). What the owner's word
/// asks is answered by what the records stand, and it is measurable: the
/// rubble the wall's own picture draws tops out at y=519 and the `GLAZ` the
/// level set at its foot at y=499, so everything above the foot stone is
/// open water — 423 px of it, from the ceiling's own line down — and the
/// last band at the sand stays shut, shut by the level's stone and not by
/// the fallen wall (the owner's same-day word that the way the fall opens
/// is the water above that stone, docs/JOURNAL.md). AT THE CONTROLS, the
/// passage opens: with
/// every animal out of the way and the wall standing, the climb-and-run
/// route `--spawn 1500,500 --script u3.0,w25.0` rises to foot line 223 and
/// is held at centre 1 531 at every line it tries — the column's west face
/// at the west edge of the `RBLOK` stair the wall stands in
/// (`stair_west_line`, measured 2026-12-15) — and
/// never gets past the set piece. The SAME KEYS after four bolts at the
/// mark walk the wall to its rubble (`w3.0,x0.5,i1.5,x0.5,i1.5,x0.5,`
/// `i1.5,x0.5,i3.0,`
/// in front of them): the only stop in the whole run is the foot stone at
/// x=1 781 before the climb, and the body runs east through the lane its
/// fall opened — 2 250 px of it in the 25 s the script holds the key, from
/// the very line the standing wall held him at. No anchor holds that
/// route, so it is measured
/// here and in the log, not re-recorded; the picture anchors this engine
/// keeps were checked and not one line or picture moved.
#[test]
fn a_fallen_wall_leaves_the_passage_open_above_the_foot_stone_the_level_set() {
    let level = ena03_records();
    let owners = ena03_owners(&level);
    let mut gadgets = crate::level_build::level_gadgets(&level.manifest.objects, &owners, Tunables::default());
    let height = level.manifest.level.world_size.height as f32;
    let mut terrain = Terrain::from_polylines(&level.manifest.ground.polylines, height);
    arm_the_wall_faces(&mut gadgets, &owners, &level, &mut terrain);
    let (body_half, body_top) = (crate::lion::BODY_HALF, crate::lion::BODY_TOP);
    // The highest foot line he may stand is the level's own ceiling line
    // plus his own height — the same read `the_wall_closes_the_corridor_-
    // at_every_line_he_can_reach` makes, and the lowest line this level's
    // ground lets him stand at is the sand at y≈560.
    let ceilings_top = level.manifest.ceilings.iter().map(|line| line.top as f32).fold(f32::MAX, f32::min);
    assert_eq!(ceilings_top, 20.0, "the one ceiling line this level writes, over the wall's own columns");
    let rock = gadgets
        .iter()
        .position(|gadget| level.manifest.objects[gadget.src_index].kind == "SKALA")
        .expect("the level places its wall");

    // BREAK IT: a met bolt answers the gate, and the wall's own cycle
    // loosens one row per bolt until the last one takes the hand-off
    // that runs the crumble to the rubble, the faces swapping state by
    // state. One walked clock, asked once: run to a stop.
    let object = &level.manifest.objects[gadgets[rock].src_index];
    assert!(gadgets[rock].answer_shot(object), "one met bolt is the wall's whole ask");
    let state = |gadgets: &[Gadget]| {
        level.manifest.objects[gadgets[rock].src_index].anims[gadgets[rock].state_index()].state.clone()
    };
    let mut walk = |gadgets: &mut Vec<Gadget>, stop: &dyn Fn(&str) -> bool| {
        for _ in 0..6_000 {
            let was = object.anims[gadgets[rock].state_index()].state.clone();
            gadgets[rock].step(object, PHYS_DT);
            crate::gadgets::reface_wall(&mut gadgets[rock], &was, object, &level, &mut terrain);
            if stop(state(&*gadgets).as_str()) {
                break;
            }
        }
    };
    assert_eq!(
        state(&gadgets),
        "A_RUN",
        "one bolt loosens the BASE AND HOLDS THERE: the wall stands one row deeper in its own cycle and the way stays shut (`WALL_CRUMBLE_SHOTS`, the owner's count and his correction at this wall of 2026-12-15)"
    );
    assert!(gadgets[rock].wall_parked, "…parked at that row, the park itself the ask of the next bolt");
    // …and the owner's count — lowered by one on 2026-12-16 — is FOUR
    // met bolts: the first three park one row deeper into that
    // loosening each, the last takes the hand-off the record wrote and
    // the way opens (docs/JOURNAL.md).
    for tap in 2..=4 {
        assert!(gadgets[rock].answer_shot(object), "tap {tap} asks the wall's next row");
    }
    walk(&mut gadgets, &|standing: &str| standing == "A_IDLE");
    assert_eq!(
        state(&gadgets),
        "A_IDLE",
        "loosen, loosen, loosen, then the record's own fall to the rubble — the states its records wrote, one row per bolt"
    );

    // EVERY LINE HE CAN REACH, BOTH WAYS — and the line where the answer
    // changes is the top of the foot stone the level set, y=499. The spans
    // asked are the corridor pin's own: 300 px of travel from the west and
    // 350 from the east, covering the set piece's 151 px of wall and the
    // 224 px the foot stone spans, so an open lane anywhere in it is reported.
    let met_from_the_west = |feet: f32| terrain.wall_ahead(1_700.0, 2_000.0, body_half, feet - body_top, feet);
    let met_from_the_east = |feet: f32| terrain.wall_ahead(2_200.0, 1_850.0, body_half, feet - body_top, feet);
    assert_eq!(
        (met_from_the_west(499.0), met_from_the_east(499.0)),
        (None, None),
        "at the foot stone's own top edge nothing holds him: his feet may stand there, and no face spans his band"
    );
    assert_eq!(
        (met_from_the_west(500.0), met_from_the_east(500.0)),
        (Some(1_781.0), Some(1_902.0)),
        "one px lower and what holds him is the stone the level set under the wall — the wall's own faces are gone from that answer"
    );

    // 22 OF THE 25 LINES HE CAN REACH ARE OPEN WATER, from the ceiling's
    // own line (the highest foot he may stand, 20 + 56) down to the foot
    // stone's top edge; the last three are shut by the level's stone.
    let mut open_lines = 0;
    let mut feet = ceilings_top + body_top;
    while feet <= 556.0 {
        let met = (met_from_the_west(feet), met_from_the_east(feet));
        if feet <= 499.0 {
            assert_eq!(
                met,
                (None, None),
                "foot line {feet}: the passage is open — the fallen wall stands nothing that spans it"
            );
            open_lines += 1;
        } else {
            let (west, east) = met;
            assert!(
                west.is_some() && east.is_some(),
                "foot line {feet}: the last band at the sand is still shut, and by the level's own stone: {met:?}"
            );
        }
        feet += 20.0;
    }
    assert_eq!(open_lines, 22, "22 of the 25 lines he can reach are open water once the wall is down");
    assert_eq!(
        (met_from_the_west(520.0), met_from_the_west(556.0)),
        (Some(1_781.0), Some(1_734.0)),
        "the three shut lines hold him at the foot stone's drawn edges, x=1 734..1 959 — exactly where the corridor pin measured the same stone before the wall fell"
    );
}

/// WHAT STANDS IN THE SET PIECE'S COLUMNS AFTER THE FALL IS WHAT THE
/// LEVEL DREW UNDER THE WALL: the rubble its `A_IDLE` picture draws (17
/// faces, x=1 716..2 040 y=519..701, pinned state by state elsewhere)
/// and the głaz it placed (10 faces, y=499..704) — 27 faces, and none
/// of the standing wall's closed-column faces left in the answer. The
/// companion of `a_fallen_wall_leaves_the_passage_open_above_the_foot_-
/// stone_the_level_set`, split at the claim: that one asks what a body
/// meets after the fall, this one what the terrain stands.
#[test]
fn the_fallen_wall_stands_only_its_pile_and_the_levels_own_stone_in_its_columns() {
    let level = ena03_records();
    let owners = ena03_owners(&level);
    let mut gadgets = crate::level_build::level_gadgets(&level.manifest.objects, &owners, Tunables::default());
    let height = level.manifest.level.world_size.height as f32;
    let mut terrain = Terrain::from_polylines(&level.manifest.ground.polylines, height);
    arm_the_wall_faces(&mut gadgets, &owners, &level, &mut terrain);
    let rock = gadgets
        .iter()
        .position(|gadget| level.manifest.objects[gadget.src_index].kind == "SKALA")
        .expect("the level places its wall");
    let object = &level.manifest.objects[gadgets[rock].src_index];
    // Walk engine ticks until the asked condition holds: the wall PARKED
    // mid-loosening in its own standing cycle (the park is what the next
    // bolt asks), then the rubble.
    let walk_until = |gadgets: &mut Vec<Gadget>, terrain: &mut Terrain, asked: &dyn Fn(&Gadget, &str) -> bool| {
        for _ in 0..6_000 {
            let was = object.anims[gadgets[rock].state_index()].state.clone();
            gadgets[rock].step(object, PHYS_DT);
            crate::gadgets::reface_wall(&mut gadgets[rock], &was, object, &level, terrain);
            let standing = object.anims[gadgets[rock].state_index()].state.clone();
            if asked(&gadgets[rock], standing.as_str()) {
                return;
            }
        }
    };
    assert!(gadgets[rock].answer_shot(object), "one met bolt is the wall's whole ask");
    walk_until(&mut gadgets, &mut terrain, &|gadget: &Gadget, standing: &str| {
        standing == "A_RUN" && gadget.wall_parked
    });
    // Five met bolts to the ground (the owner's count of 2026-12-15,
    // docs/JOURNAL.md): the first four park one row deeper into the
    // wall's own loosening each, the fifth takes its hand-off to the fall.
    for tap in 2..=5 {
        assert!(gadgets[rock].answer_shot(object), "tap {tap} asks the wall's next row");
    }
    walk_until(&mut gadgets, &mut terrain, &|_: &Gadget, standing: &str| standing == "A_IDLE");
    let place = gadgets[rock].src_index;
    let stone =
        level.manifest.objects.iter().position(|object| object.kind == "GLAZ").expect("the level sets its foot stone");
    let edges = |index: usize, state: usize| {
        let mut faces = wall_faces(&level, index, &level.manifest.objects[index], state)
            .iter()
            .map(|wall| wall.face)
            .collect::<Vec<_>>();
        faces.sort_by(|left, right| left.total_cmp(right));
        faces
    };
    assert_eq!(edges(place, 3).len(), 17, "the rubble its rest state draws");
    assert_eq!(edges(stone, 0).len(), 10, "the foot stone the level set");
    let mut should_stand = edges(place, 3);
    should_stand.extend(edges(stone, 0));
    should_stand.sort_by(|left, right| left.total_cmp(right));
    let mut in_his_columns =
        terrain.wall_faces().filter(|face| *face >= 1_700.0 && *face <= 2_100.0).collect::<Vec<_>>();
    in_his_columns.sort_by(|left, right| left.total_cmp(right));
    assert_eq!(
        in_his_columns, should_stand,
        "the faces in the set piece's columns after the fall are the rubble's and the level's stone, exactly — the standing wall's closed column is taken back at its last boundary and none of it outlives the state"
    );
    assert_eq!(
        edges(place, 0).len(),
        2,
        "…and the state that stood them is the wall's `A_RUN` picture, still the same record — read through the column law, its two lines at the art's outer edges"
    );
    let the_rubble = edges(place, 3);
    assert!(
        the_rubble.iter().all(|face| *face >= 1_716.0 && *face <= 2_040.0),
        "every face the fallen wall keeps is inside the picture it draws: {the_rubble:?}"
    );
}

/// THE EXCEPTION TO THE REFUSED FAMILY REACHES EXACTLY ONE PLACEMENT IN
/// THIS REPOSITORY. Measured over every bundle this repository carries
/// (2026-12-13): `is_a_solid_plant` answers to one placement, ENA.03's
/// coral at (305,610). The other worded `ANIBACK` pictures — three of
/// SADES.06's, five of TUNGA.11's, and ENA.03's own ship — draw other
/// art and stay paint. The owner names his elements one at a time ("i
/// will tell what should be solid step by step", 2026-12-13); this says
/// the law does not run ahead of the naming.
#[test]
fn only_the_plant_the_owner_named_is_raised_out_of_the_refused_family() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked");
    let mut named = Vec::new();
    for entry in std::fs::read_dir(&root).expect("the cooked tree is carried here") {
        let dir = entry.expect("a bundle directory").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let manifest: ll_format::manifest::Manifest = ron::from_str(&text).expect("manifest.ron parses");
        for object in &manifest.objects {
            if super::is_a_solid_plant(object) {
                named.push(format!(
                    "{} ({},{})",
                    dir.file_name().expect("a bundle name").to_string_lossy(),
                    object.pos.left,
                    object.pos.top
                ));
            }
        }
    }
    assert_eq!(named, vec!["ena-03 (305,610)".to_string()], "one element has been named, and the law stands that one");
}

/// ZARIA.01's bundle, for the exception beside the law above.
fn zaria01_records() -> crate::assets::LevelAssets {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01/manifest.ron");
    let manifest: ll_format::manifest::Manifest = ron::from_str(
        &std::fs::read_to_string(&path).expect("the cooked ZARIA.01 bundle is an input this repository carries"),
    )
    .expect("the cooked manifest reads");
    crate::assets::LevelAssets {
        manifest,
        light_px: ll_render::TexId::zero(),
        layers: Default::default(),
        sheets: Default::default(),
        screens_art: Default::default(),
        unclaimed: Default::default(),
        rope_pictures: Default::default(),
        plant_pictures: Default::default(),
        wall_pictures: Default::default(),
        weapon_pictures: Default::default(),
        plant_throws: Default::default(),
        painted_ground: Default::default(),
    }
}
