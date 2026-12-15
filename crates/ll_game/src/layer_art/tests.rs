use super::*;
use ll_format::manifest::{BakedLayer, Manifest, SizeU32};

/// A level of `width`×`height` with exactly these backdrop layers —
/// `(name, z, png width, png height, scroll x%, scroll y%)`, in the order
/// RAN.01's `tlo`/`speed=` lines author them.
fn manifest_with_layers(width: u32, height: u32, layers: &[(&str, i32, u32, u32, u32, u32)]) -> Manifest {
    let mut manifest = Manifest::new("TEST");
    manifest.level.world_size = SizeU32 { width, height };
    manifest.layers = layers
        .iter()
        .map(|(name, depth, w, h, sx, sy)| BakedLayer {
            name: (*name).into(),
            depth: *depth,
            png: format!("layers/{name}.png"),
            size: SizeU32 { width: *w, height: *h },
            scroll: [*sx, *sy],
        })
        .collect();
    manifest
}

/// RAN.01's three plans, as its descriptor writes them: two that drift
/// and one that stands still in the world. The one that stands still IS
/// the world's ground for a mover that flies, and it is the front-most
/// of them; a first layer that drifts is scenery and is read as nothing.
#[test]
fn the_layer_that_still_is_the_world_is_the_one_read_as_ground() {
    let plans = [("plan3", 0, 960, 400, 40, 80), ("plan2", 1, 1280, 400, 70, 70), ("plan1", 2, 3200, 400, 100, 100)];
    let level = manifest_with_layers(28_880, 400, &plans);
    assert_eq!(the_layer_that_is_the_world(&level).map(|layer| layer.name.as_str()), Some("plan1"));

    // A first layer that does not follow the world at the world's own
    // pace is scenery: the same plan at 100/99 is not the ground.
    let drifting = [("plan1", 2, 3200, 400, 100, 99)];
    assert_eq!(the_layer_that_is_the_world(&manifest_with_layers(28_880, 400, &drifting)), None);
    // And a picture that does not map onto its world one pixel per
    // pixel is placed by the renderer's cover rule, so its rows are not
    // the world's rows: reading its edge would name a surface the player
    // is not shown.
    let wrong_height = [("plan1", 2, 3200, 300, 100, 100)];
    assert_eq!(the_layer_that_is_the_world(&manifest_with_layers(28_880, 400, &wrong_height)), None);
}

/// The walls are the drawn top, tiled the way the renderer tiles the
/// picture: a plateau at row 300 with a 48-column cone standing to row
/// 250, repeated across a world two pictures wide. The cone is one wall
/// at its own height and its own width; the flat plate on either side of
/// it is a wall at 300; and the second tile carries the same shape at
/// the same offset, because the picture repeats sideways exactly as
/// `present::backdrop_tiles` draws it.
#[test]
fn the_walls_are_the_drawn_top_repeated_over_the_world() {
    let picture = 200usize;
    let edges: Vec<Option<i32>> = (0..picture)
        .map(|column| match column {
            100..148 => Some(250),
            _ => Some(300),
        })
        .collect();
    let walls = walls_from_edges(Some(&edges), 2 * picture, 400.0);
    let cone = walls.iter().filter(|wall| wall[1] == 250.0).collect::<Vec<_>>();
    assert_eq!(cone.len(), 2, "the same cone in both tiles: {walls:?}");
    for (tile, wall) in cone.iter().enumerate() {
        assert_eq!([wall[0], wall[2], wall[3]], [(100 + tile * picture) as f32, (148 + tile * picture) as f32, 400.0]);
    }
    // The plate either side of it stands at the row it is drawn at, and
    // every wall reaches the world's bottom: the picture's ground has no
    // underside.
    assert!(walls.iter().all(|wall| wall[3] == 400.0));
    assert!(
        walls.iter().filter(|wall| wall[1] == 300.0).map(|wall| wall[0]).collect::<Vec<_>>().starts_with(&[0.0, 148.0])
    );
}

/// A cone is a wall, and a hole is not: the columns an artist left clear
/// end a wall, so the sky between two cones stays sky.
#[test]
fn a_column_left_clear_by_the_artist_is_not_ground() {
    let edges: Vec<Option<i32>> =
        (0..100).map(|column| if !(40..60).contains(&column) { Some(300) } else { None }).collect();
    let walls = walls_from_edges(Some(&edges), 100, 400.0);
    assert_eq!(
        walls.iter().map(|wall| [wall[0], wall[1], wall[2]]).collect::<Vec<_>>(),
        [[0.0, 300.0, 40.0], [60.0, 300.0, 100.0]]
    );
    // A layer with no ink at all says nothing about the ground.
    let blank: Vec<Option<i32>> = vec![None; 100];
    assert!(walls_from_edges(Some(&blank), 100, 400.0).is_empty());
    assert!(walls_from_edges(None, 100, 400.0).is_empty());
}

/// THE SHIPPED PICTURE, MEASURED (2026-12-07). RAN.01's `plan1.png` is
/// one 3200×400 mountain range tiled nine times across its 28 880 px.
/// Read as the user asked — the whole first layer is ground — it stands
/// 3 983 walls. The tallest tops out at y=187 where the picture's own
/// highest ink row is y=182: a wall never stands above the art and never
/// buries more than `FLATTEN` px of it, so nothing here invents a metre
/// of rock. Every wall reaches the world's bottom, which is what makes it
/// a face and never a shelf: `separate_from_body` answers a shallower
/// side on the horizontal axis ONLY, so the ride is stopped by a cone and
/// cannot come to rest on one (the user's next word the same day —
/// "baloon shoudnt can land … it can not say on the top of terrain").
/// His half of the picture is the walkway below.
#[test]
fn the_levels_painted_first_layer_stands_at_the_size_it_draws() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let manifest = {
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("the cooked RAN.01 bundle");
        ron::from_str::<Manifest>(&text).expect("parse manifest.ron")
    };
    let painted = painted_ground(&manifest, &dir);
    let walls = &painted.for_a_ride;
    assert_eq!(walls.len(), 3_983, "the cone field, as the picture draws it");
    assert_eq!(walls[0][1], 187.0, "sorted by their tops: the tallest stands 5 px under the drawn cone's top");
    assert!(
        walls.windows(2).all(|pair| pair[0][1] <= pair[1][1]),
        "sorted by top, so the ride's question stops at the first face below its feet"
    );
    assert!(walls.iter().all(|wall| wall[3] == 400.0), "and the picture's ground has no underside to stand on");
    // The plate the records already author as ground stays where it is:
    // the walls the picture adds are the cones above it, and they are
    // short faces with wide gaps between them — a field to fly through,
    // not one wall across the level.
    let above_the_walk_line = walls.iter().filter(|wall| wall[1] < 252.0).count();
    assert!(
        (100..walls.len()).contains(&above_the_walk_line),
        "the cone field, not a sealed map: {above_the_walk_line} faces of {}",
        walls.len()
    );
    assert!(walls.iter().filter(|wall| wall[2] - wall[0] <= 56.0).count() > walls.len() / 2, "short faces, wide gaps");
    // The tiling is the renderer's own: one picture, nine worlds' worth of
    // ground, the same face at the same offset in every repetition.
    let at = |x: usize| walls.iter().find(|w| w[0] <= x as f32 && (x as f32) < w[2]).map(|w| w[1]);
    assert_eq!(at(120), at(120 + 3_200), "the same cone in the next tile");
    assert_eq!(at(3_199), at(6_399));
}

/// THE OPENING LINE, MEASURED (2026-12-07). The level states the height a
/// ride opens at — the line it hangs its own balloons at, the `BAL` at
/// (3424,252) — and its own painted first layer is clear of that line at
/// the opening itself (the face across his body there tops at y=299, 47 px
/// below it) and stands above it 40 px east: half a second of the ride's
/// own drive. The law that makes that layer a wall for a ride holds the
/// balloon there — measured, it stopped at x=81 and the stage could not be
/// begun. `world::level_records::raise_the_opening_line_above_the_painted_
/// ground` asks the layer instead: the lowest line that meets no face across
/// the screen the ride opens on is y=225 here, and 225 is inside the
/// level's own corridor — its clouds' lowest box edge is y=116 and the
/// balloon's flying box is 100 px, so a ride at 216 or below is in the
/// clouds and one at 225 is not.
#[test]
fn the_ride_opens_above_the_ground_its_levels_picture_draws() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let manifest = {
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("the cooked RAN.01 bundle");
        ron::from_str::<Manifest>(&text).expect("parse manifest.ron")
    };
    let painted = painted_ground(&manifest, &dir);
    let opened = 40.0; // the descriptor's own spot, the same the load opens him at
    let screen = crate::view::view_size(1.0).0;
    assert_eq!(painted.the_highest_face_across(opened, opened + screen), Some(225.0));
    assert_eq!(
        painted.the_highest_face_across(opened - 22.0, opened + 26.0),
        Some(299.0),
        "at his own body at the opening the picture is clear of the record's line — 47 px below it"
    );
    let stated =
        crate::level_build::the_line_the_levels_balloons_hang_at(&manifest).expect("RAN.01 hangs its balloons");
    assert_eq!(stated, 252.0, "the west-most `BAL` placement's own `y`");
    let first_cone = painted.the_highest_face_across(opened + 18.0, opened + 66.0).expect("the level's first cone");
    assert!(
        first_cone < stated,
        "and 40 px east — half a second of its own drive — the same picture stands above it: y={first_cone}"
    );
    // What the raised line buys: the corridor the level's own two edges
    // leave, measured at the ride's own size.
    let ceiling = painted.the_highest_face_across(opened, opened + screen).expect("the corridor's own ceiling");
    assert!(ceiling - 100.0 > 116.0, "a ride at 225 is under every cloud the level has");
    assert!(
        painted.for_a_ride.iter().any(|wall| wall[1] < 216.0),
        "and clouds aside, the cones still reach up to y=187"
    );
}

/// THE ROCK UNDER THE LEVEL'S OWN BIRD IS HIS OWN POST (2026-12-07, the
/// user at the picture: "siting sep model is to low should sit on rock not
/// below"). `PTAKI.DES` writes `SEP_RAN,dummy,sep_old.mov,14800,230`, and
/// this level's first-layer picture — the same picture the ride is stopped
/// by — is a ROCK TOP at that world x: `plan1.png` column 2 000 (the
/// picture is 3 200 px wide and its world is 28 880, so the record's 14
/// 800 is its 2 000) first inks at row 229 and the face this engine
/// builds from it, at the module's own `INK` threshold, stands at y=237.
/// The record placed him ON his stone. Measured here so the claim is a
/// number and not an impression. What this refuses is the other reading
/// the same sitting tried, which asked the level's WALKING ground and
/// found the floor of the volcano band 109 px under the line the record
/// writes (`ran.blk` 14 450…14 950 at y=339) and stood the boss at the
/// foot of his own rock.
#[test]
fn the_rock_under_the_levels_own_bird_is_its_own_post() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let manifest = {
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("the cooked RAN.01 bundle");
        ron::from_str::<Manifest>(&text).expect("parse manifest.ron")
    };
    let placed =
        manifest.objects.iter().find(|object| object.kind == "SEP_RAN").expect("RAN.01 places its own bird once");
    assert_eq!((placed.pos.left, placed.pos.top), (14_800, 230), "the record's own post");
    let painted = painted_ground(&manifest, &dir);
    let rock = painted
        .the_highest_face_across(placed.pos.left as f32, placed.pos.left as f32 + 1.0)
        .expect("the level's picture stands at the column it placed him at");
    assert_eq!(rock, 237.0, "the face the shipped picture builds at his post, measured");
    assert!(
        (rock - placed.pos.top as f32).abs() <= 8.0,
        "the record's post is not on the rock it drew: post y={}, the face at that column stands at y={rock}",
        placed.pos.top
    );
    let floor = 339.0;
    assert!(
        rock < floor - 100.0,
        "and the walking ground of the band, the floor the first reading sat him on, is far below the rock: \
         floor {floor}, rock {rock}"
    );
}

/// WHERE THE LEVEL'S END STAGE BEGINS (the user, 2026-12-07, at his
/// level's end: "lion should be on foot only on last stage with boss
/// fight, it shouldnt have access to rest of map after that" — and, of its
/// yellow bird, "should appears at the end and it is boss shouldnt appears
/// before"). The line the engine asks that of is the level's own last
/// whole picture: RAN.01 draws nine 3 200 px tiles across its 28 880 px,
/// so the last whole one starts at 25 600. A picture that is placed once
/// has no last repetition, and that is ZARIA.01, ZARIA.02 and TUNGA.11 —
/// one picture, one world — so they have no end stage at all and none of
/// this law reaches them or their accepted ground.
#[test]
fn the_last_repetition_is_the_levels_own_last_tile_of_picture() {
    let world = |width: u32, picture: u32| manifest_with_layers(width, 400, &[("plan1", 2, picture, 400, 100, 100)]);
    assert_eq!(the_last_repetition(&world(28_880, 3_200)), Some(25_600));
    // Two and a half pictures: the last WHOLE one is the middle tile.
    assert_eq!(the_last_repetition(&world(500, 200)), Some(200));
    assert_eq!(the_last_repetition(&world(2_240, 2_240)), None, "one picture, one world: no end stage to stand apart");
    assert_eq!(the_last_repetition(&world(100, 200)), None);
    // A layer that drifts is parallax, not the world: no end stage, and
    // RAN.01's own three plans answer that at their own level below.
    let drifting = manifest_with_layers(28_880, 400, &[("plan2", 1, 3_200, 400, 70, 70)]);
    assert_eq!(the_last_repetition(&drifting), None, "a drifting layer is not the world");
}

/// THE PAINTED LAYER LAAYS NO GROUND, AND THE END STAGE IS NOT WHERE IT
/// STARTS TO (the user's correction of the same day, 2026-12-07: "lion
/// should be on foot only on last stage with boss fight, it shouldnt have
/// access to rest of map after that, if he leave boss fight platform
/// should fall down"). Reading the picture as walking ground at the level's
/// end laid 1 926 fragments of cone flank over the last 3 280 px — a stroll
/// across the whole of the level's own art, which is not a boss arena and
/// not the level's ground. So the layer is asked as walls for a ride and
/// for nothing else; the walking ground there is the level's own `ran.plt`
/// records, which answer 17 lines east of x=25 600.
#[test]
fn the_painted_layer_lays_no_ground_for_a_lion_anywhere() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let manifest = {
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("the cooked RAN.01 bundle");
        ron::from_str::<Manifest>(&text).expect("parse manifest.ron")
    };
    let painted = painted_ground(&manifest, &dir);
    assert_eq!(
        painted.end_stage,
        Some(25_600.0),
        "the level's end stage is named, for its end guard and its log, and for nothing else"
    );
    // The level's own ground at that line, for the record of what IS there:
    // its authored polylines, and nothing added by this reading.
    let own = manifest.ground.polylines.iter().filter(|line| line[0].left >= 25_600).count();
    assert_eq!(own, 17, "the end stage's walking ground is the level's own record: 17 lines of `ran.plt`");
    assert!(
        manifest
            .ground
            .polylines
            .iter()
            .filter(|line| line[0].left >= 25_600)
            .any(|line| line[1].left - line[0].left >= 500),
        "and its widest arena is 500 px of authored plate, not a fragment of the picture"
    );
}

/// THE ARENA'S ENDS ARE ITS FACES, ITS MIDDLE IS SCENERY (the user,
/// 2026-12-09, at RAN.01: "moving area should be between vulcano on left
/// and high rock on right"). The same law as
/// `Terrain::take_walls_inside_arenas`, of the painted faces: a face
/// belongs to the arena by the middle of its span, so the faces the level
/// stands at an arena's ends keep their claim on the world outside it and
/// only what is drawn inside them goes.
#[test]
fn a_faces_middle_tells_which_arena_it_stands_on() {
    let painted = PaintedGround {
        for_a_ride: vec![
            [14_420.0, 300.0, 14_480.0, 540.0],
            [14_520.0, 300.0, 14_600.0, 540.0],
            [14_900.0, 300.0, 14_990.0, 540.0],
        ],
        end_stage: None,
    };
    let (stands, inside) = painted.faces_outside_arenas(&[(14_500.0, 14_742.0)]);
    assert_eq!(
        inside.iter().map(|face| face[0]).collect::<Vec<_>>(),
        [14_520.0],
        "the face drawn on that ground is scenery there"
    );
    assert_eq!(stands.len(), 2, "the faces outside the arena's ground keep their claim on the ride");
    // A face drawn ACROSS the arena's west end belongs to the world
    // outside it: its middle, not its edge, is what is asked.
    let straddling = PaintedGround { for_a_ride: vec![[14_450.0, 300.0, 14_540.0, 540.0]], end_stage: None };
    let (stands, inside) = straddling.faces_outside_arenas(&[(14_500.0, 14_742.0)]);
    assert!(inside.is_empty(), "its middle is west of the arena's own limit");
    assert_eq!(stands.len(), 1);
}
