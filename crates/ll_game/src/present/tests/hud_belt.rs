//! The authored interface: the belt draws its head, its lives
//! digits, and the corner slot at half the authored share; every
//! spelling draws the same numbers; the slot paints nothing before
//! its thing is carried; a won crown stands in the middle and
//! blinks; a launch hud scale scales the belt.

use super::*;

/// The belt's own placement math, for the tests that ask where a part
/// stands: the same hug to the screen's bottom corners `hud_sprites`
/// runs, at a launch's share of the 320×200 canvas. A test that
/// expects a part somewhere ELSE — the won crown stands in the
/// middle — says what the record's place was by this, and names the
/// ask that overrode it.
fn belt_place(camera: &FollowCam, hud_scale: f32) -> impl Fn(i32, i32) -> (f32, f32) {
    let share = camera.view_width / SCREEN_W * hud_scale;
    move |authored_left: i32, authored_top: i32| {
        let screen_left = if (authored_left as f32) < SCREEN_W / 2.0 {
            camera.left + authored_left as f32 * share
        } else {
            camera.left + camera.view_width - (SCREEN_W - authored_left as f32) * share
        };
        (screen_left, camera.top + camera.view_height - (SCREEN_H - authored_top as f32) * share)
    }
}

#[test]
fn the_belt_draws_head_lives_then_the_slot_at_half_the_authored_share() {
    let Some((_device, level)) = belt_bundle() else {
        eprintln!("skip: no GPU adapter for the belt art");
        return;
    };
    let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
    let scale = camera.view_width / 320.0 * 0.5;
    let inv = Inventory::starting();
    let sprites = hud_sprites(
        &inv,
        &level,
        &camera,
        &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
        config::DEFAULT_HUD_SCALE,
    );
    assert!(!sprites.is_empty(), "the belt draws from the real bundle");
    let right = |sprite: &Sprite| sprite.dst[0] >= camera.left + camera.view_width / 2.0;
    let flags: Vec<bool> = sprites.iter().map(right).collect();
    let cut = flags.iter().position(|held| *held).expect("the held tool draws in the right corner");
    assert!(
        flags[..cut].iter().all(|held| !*held) && flags[cut..].iter().all(|held| *held),
        "the right half of the belt is a suffix: head and lives first, slot last"
    );
    for sprite in &sprites {
        assert!(
            (sprite.dst[2] - sprite.src[2] as f32 * scale).abs() < 0.01
                && (sprite.dst[3] - sprite.src[3] as f32 * scale).abs() < 0.01,
            "every belt piece rides at the half-screen scale, whatever the view"
        );
    }
    let energia =
        level.manifest.sheets.iter().find(|sheet| sheet.name == "hud_energia").expect("the belt names its head sheet");
    assert_eq!(
        sprites[0].src,
        [energia.frames[0].left, energia.frames[0].top, energia.frames[0].width, energia.frames[0].height],
        "full energy is the sheet's first frame"
    );
    let drained = hud_sprites(&inv, &level, &camera, &a_belt_reading(0.0, 0.0, 5), config::DEFAULT_HUD_SCALE);
    let last = energia.frames.last().expect("the meter has frames");
    assert_eq!(
        drained[0].src,
        [last.left, last.top, last.width, last.height],
        "an empty lion is the meter's last frame"
    );
    let twelve = hud_sprites(
        &inv,
        &level,
        &camera,
        &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 12),
        config::DEFAULT_HUD_SCALE,
    );
    assert_eq!(
        twelve.iter().filter(|sprite| !right(sprite)).count(),
        1 + 2,
        "the head and two digits for a two-digit lives count"
    );
    let mut fruit = Inventory::starting();
    fruit.add(ItemKind::Coconut);
    for _ in 0..8 {
        if fruit.selected() == Some(ItemKind::Coconut) {
            break;
        }
        fruit.cycle_selected();
    }
    assert_eq!(fruit.selected(), Some(ItemKind::Coconut), "the bowl is one more entry of the cycle, never an override");
    let with_fruit = hud_sprites(
        &fruit,
        &level,
        &camera,
        &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
        config::DEFAULT_HUD_SCALE,
    );
    assert_eq!(
        with_fruit.iter().filter(|sprite| right(sprite)).count(),
        1 + 2,
        "the slot is the bowl plus its zero-padded count"
    );
}

/// The same belt law on the level that SPELLS its digit strips
/// differently: ZARIA.02's `belka.des` names `LIT`T/`LIT`M where
/// ZARIA.01 names `CYFRYD`/`CYFRY_M` (both "digits", the same
/// ten-glyph strips). The roles are the level-constant law, so the
/// lives number and the fruit count draw here exactly as they do
/// there — one digit per frame at the authored place. Since 2026-12-06
/// the glyphs are the same too: the cook bakes the canonical big
/// digits for every level (`ll_cook::pipeline::INTERFACE_DIGITS`,
/// "zaria 2 should have like zaria 1"), and this test reads whatever
/// frames the bundle carries, so it pins the drawing law either way.
/// The belt's crown part — the one part this
/// level alone places — is another law and another test,
/// `the_crown_a_level_word_wins_stands_in_the_middle_and_blinks`.
#[test]
fn the_belt_of_the_level_that_names_its_digits_differently_draws_the_same_numbers() {
    let Some((_device, level)) = belt_bundle_at("zaria-02") else {
        eprintln!("skip: no GPU adapter for the belt art");
        return;
    };
    let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
    let placed = |name: &str| level.manifest.hud.iter().find(|part| part.sheet == name);
    let lives_sheet = placed("hud_litt").expect("this belt names its lives digits `litt`");
    assert!(placed("hud_cyfryd").is_none(), "this bundle carries no `cyfryd` at all");
    let inv = Inventory::starting();
    let sprites = hud_sprites(
        &inv,
        &level,
        &camera,
        &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
        config::DEFAULT_HUD_SCALE,
    );
    let head = placed("hud_energia").expect("this belt names its head");
    let share = camera.view_width / 320.0 * config::DEFAULT_HUD_SCALE;
    let at = |authored_left: i32, authored_top: i32| {
        let screen_left = if (authored_left as f32) < 160.0 {
            camera.left + authored_left as f32 * share
        } else {
            camera.left + camera.view_width - (320.0 - authored_left as f32) * share
        };
        (screen_left, camera.top + camera.view_height - (200.0 - authored_top as f32) * share)
    };
    let (_, lives_line) = at(lives_sheet.left, lives_sheet.top);
    let lives: Vec<&Sprite> = sprites.iter().filter(|sprite| (sprite.dst[1] - lives_line).abs() < 0.01).collect();
    assert_eq!(lives.len(), 1, "five lives is one digit of this level's own `litt` strip");
    assert_eq!(lives[0].dst[0], at(lives_sheet.left, lives_sheet.top).0, "at the authored place");
    let strip = level.manifest.sheets.iter().find(|sheet| sheet.name == "hud_litt").expect("the strip is cooked");
    let digit_five = &strip.frames[5];
    assert_eq!(
        lives[0].src,
        [digit_five.left, digit_five.top, digit_five.width, digit_five.height],
        "the digit is the fifth frame of the strip"
    );
    let (_, head_line) = at(head.left, head.top);
    assert!(
        sprites.iter().any(|sprite| (sprite.dst[1] - head_line).abs() < 0.01),
        "the head draws at this belt's own y"
    );
    let mut fruit = Inventory::starting();
    fruit.add(ItemKind::Coconut);
    for _ in 0..8 {
        if fruit.selected() == Some(ItemKind::Coconut) {
            break;
        }
        fruit.cycle_selected();
    }
    assert_eq!(fruit.selected(), Some(ItemKind::Coconut), "the bowl is one entry of the cycle here too");
    let with_fruit = hud_sprites(
        &fruit,
        &level,
        &camera,
        &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
        config::DEFAULT_HUD_SCALE,
    );
    let count = placed("hud_litm").expect("this belt names its fruit digits `litm`");
    let (_, cy) = at(count.left, count.top);
    assert_eq!(
        with_fruit.iter().filter(|sprite| (sprite.dst[1] - cy).abs() < 0.01).count(),
        2,
        "the count is the zero-padded pair over the bowl, as on zaria-01"
    );
}

/// THE BELT'S ROLES SURVIVE EVERY SPELLING THIS REPOSITORY COOKS —
/// the pin for the role rules in `hud_sprites`. Three bundles, three
/// spellings of the same two parts: ZARIA.01 `energia`/`cyfryd`,
/// ZARIA.02 `energia`/`litt`, RAN.01 `gotowe`/`lit`. RAN.01 is the
/// case the game's own recordings made visible: both of them draw a
/// lion's head and a red lives digit at the bottom-left of RAN.01, at
/// the places its own `belka1.des` gives those parts — (3,165) and
/// (40,175), the same places and roles ZARIA.02's belt gives its
/// `energia` and `litt` (the film reading, docs/roadmap/v0.3-0.9.md
/// §ON FILM, RAN.01, Q7, 2026-12-07). On the tree before the role
/// rules RAN.01 drew neither, because the asks were the two ZARIA
/// names; the head it does draw is its own `GOTOWE.SEQ` art, which is
/// the meter's own law — only the digit GLYPHS are the game's one font.
#[test]
fn every_belt_spelling_draws_its_head_and_its_lives_number() {
    for (slug, head_sheet, lives_sheet) in [
        ("zaria-01", "hud_energia", "hud_cyfryd"),
        ("zaria-02", "hud_energia", "hud_litt"),
        ("ran-01", "hud_gotowe", "hud_lit"),
    ] {
        let Some((_device, level)) = belt_bundle_at(slug) else {
            eprintln!("skip: no GPU adapter for the belt art");
            return;
        };
        let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
        let placed = |name: &str| level.manifest.hud.iter().find(|part| part.sheet == name);
        let head = placed(head_sheet).expect("this belt places its head");
        let lives = placed(lives_sheet).expect("this belt places its lives digits");
        let at = belt_place(&camera, config::DEFAULT_HUD_SCALE);
        let sprites = hud_sprites(
            &Inventory::starting(),
            &level,
            &camera,
            &HudReading {
                energy: ENERGY_AT_START,
                full: ENERGY_AT_START,
                lives: 5,
                crown_parts: 0,
                crown_won_at: None,
                phys_steps: 0,
            },
            config::DEFAULT_HUD_SCALE,
        );
        let (_, head_line) = at(head.left, head.top);
        assert!(
            sprites.iter().any(|sprite| (sprite.dst[1] - head_line).abs() < 0.01),
            "{slug}: the energy head draws at this belt's own line"
        );
        let (lives_left, lives_line) = at(lives.left, lives.top);
        let digits: Vec<&Sprite> = sprites.iter().filter(|sprite| (sprite.dst[1] - lives_line).abs() < 0.01).collect();
        assert_eq!(digits.len(), 1, "{slug}: five lives is one digit of this level's own strip");
        assert_eq!(digits[0].dst[0], lives_left, "{slug}: the lives digit stands at the authored place");
    }
}

/// THE CORNER SLOT PAINTS NOTHING WHERE THE PICTURE BELONGS TO A THING
/// THIS LEVEL PLACES AND THE RUN HAS NOT PICKED UP — the drawing half of
/// "reins shouldnt be in equip on start, should be collectible"
/// (2026-12-14, his picture: ENA.03's belt at the level's first moment).
/// Asked what the empty slot should show instead — the swatter's icon
/// borrowed from ZARIA.01's sheet, or nothing — the owner answered
/// NOTHING, and this is that answer at the drawing: ENA.03's own
/// `hud/tools.png` paints two frames, a red-tipped shaft and a looped
/// strap, and the strap is the shape of its one `grabobj_lejce` at
/// (330,500); before that pickup the starting swatter was showing a pair of
/// reins. Measured at the two bundles that place a framed slot: at ENA.03
/// the slot holds the machete's frame and nothing else, while at ZARIA.01
/// the swatter's frame IS its own art's frame 1 and still draws — the law
/// is about the picture the level places, not about the level. ZARIA.02
/// places only its watering can, and that frame pictures the can; RAN.01's
/// belt names no framed slot at all, so neither is reached. The record-side
/// statement of the same boundary, with its full table, is at
/// `items::tests::the_belt_slot_pictures_only_the_thing_a_levels_records_-
/// place_at_that_frame`.
#[test]
fn the_belt_slot_paints_nothing_before_the_thing_it_places_is_carried() {
    let Some((_device, level)) = belt_bundle_at("ena-03") else {
        eprintln!("skip: no GPU adapter for the belt art");
        return;
    };
    let camera = FollowCam::new(1500.0, 500.0, 640.0, 360.0, 7500.0, 1000.0, Tunables::default());
    // What the corner of the belt paints, stated as the source rectangles
    // this level's own `hud/tools.png` table carries. Nothing else draws
    // in the right half of the view at a level's first moment: the bowl
    // and its count wait for the fruit, the crown waits for the win.
    let corner = |level: &LevelAssets, inventory: &Inventory| -> Vec<[u32; 4]> {
        let right = |sprite: &Sprite| sprite.dst[0] >= camera.left + camera.view_width / 2.0;
        hud_sprites(
            inventory,
            level,
            &camera,
            &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
            config::DEFAULT_HUD_SCALE,
        )
        .iter()
        .filter(|sprite| right(sprite))
        .map(|sprite| sprite.src)
        .collect()
    };
    let frame_at = |level: &LevelAssets, index: usize| -> [u32; 4] {
        let frame = sheet_frame(level, "hud_tools", index).expect("this belt paints its own frames");
        [frame.left, frame.top, frame.width, frame.height]
    };
    // THE LEVEL'S FIRST MOMENT: the machete keeps its own picture…
    assert_eq!(
        corner(&level, &Inventory::starting()),
        [frame_at(&level, 0)],
        "the corner shows the machete and nothing else"
    );
    // …and the swatter, whose frame this level gave to the reins, is
    // shown NOTHING: the equipment key still reaches it, the slot waits.
    let mut swatter = Inventory::starting();
    swatter.cycle_selected();
    assert_eq!(swatter.selected(), Some(ItemKind::Packa), "the key reaches the swatter as it always did");
    assert!(corner(&level, &swatter).is_empty(), "and this level gives it no picture: the slot waits");
    // AFTER THE PICKUP the cycle is the level's own — the strap, not the
    // swatter — and the frame that was empty draws the thing it is.
    let mut carried = Inventory::starting();
    carried.add(ItemKind::Reins);
    assert_eq!(carried.selected(), Some(ItemKind::Machete), "a pickup never moves the slot");
    carried.cycle_selected();
    assert_eq!(carried.selected(), Some(ItemKind::Reins), "the reins are in the cycle once carried");
    assert_eq!(corner(&level, &carried), [frame_at(&level, 1)], "and their own frame is what stands there");

    // THE OTHER SIDE, AT THE LEVEL THE OWNER NAMED AS THE MODEL: here the
    // swatter's frame is this level's own art and its records place
    // nothing at that frame, so the slot keeps drawing it exactly as it did.
    let Some((_device, zaria)) = belt_bundle_at("zaria-01") else {
        eprintln!("skip: no GPU adapter for the belt art");
        return;
    };
    let mut holding = Inventory::starting();
    holding.cycle_selected();
    assert_eq!(holding.selected(), Some(ItemKind::Packa), "this level's cycle still holds the swatter");
    assert_eq!(
        corner(&zaria, &holding),
        [frame_at(&zaria, 1)],
        "ZARIA.01 draws its own swatter — its records place nothing there"
    );
}

/// THE CROWN A LEVEL WORD WINS — where it stands and how it
/// flashes. ZARIA.02's crocodile writes `GEN AC_SHOW_CROWN` on the
/// FIRST row of its `[A_DEAD]` and its `belka.des` lays `crown.seq`
/// out beside the `crown=on` switch, so the part, the moment and the
/// art are the level's (asked 2026-12-05: "after defeat crocodile
/// should appears crown on the screen with first recovered part").
/// THE PLACE IS NOT THAT PLACE. A belt is a strip hugged to the
/// screen's bottom corners, so the record's (85,55) is a lower-left
/// spot, and the same hour's ask — "crown should sow in center part
/// of screen", then at the picture: "crown after kill crocodile
/// should appears in the center of screen not in the left down
/// corner" — is what moves it to the middle of the view, at the
/// canvas' own scale. The record's place is read back below and
/// asserted to be somewhere else: an override is named, not hidden.
#[test]
fn the_crown_a_level_word_wins_stands_in_the_middle_and_blinks() {
    let Some((_device, level)) = belt_bundle_at("zaria-02") else {
        eprintln!("skip: no GPU adapter for the belt art");
        return;
    };
    let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
    let placed = |name: &str| level.manifest.hud.iter().find(|drawn_height| drawn_height.sheet == name);
    let at = belt_place(&camera, config::DEFAULT_HUD_SCALE);
    let inv = Inventory::starting();
    let crown =
        level.manifest.sheets.iter().find(|sheet| sheet.name == "hud_crown").expect("this belt lays its crown out");
    let (bare, part) = (&crown.frames[0], &crown.frames[1]);
    let (bare_src, part_src) =
        ([bare.left, bare.top, bare.width, bare.height], [part.left, part.top, part.width, part.height]);
    let reads = |parts: u32, won_at: Option<u64>, steps: u64| {
        hud_sprites(
            &inv,
            &level,
            &camera,
            &HudReading {
                energy: ENERGY_AT_START,
                full: ENERGY_AT_START,
                lives: 5,
                crown_parts: parts,
                crown_won_at: won_at,
                phys_steps: steps,
            },
            config::DEFAULT_HUD_SCALE,
        )
    };
    // NOTHING WON, NOTHING DRAWN: with no level word spent the crown
    // is not part of the belt at all.
    let none = reads(0, None, 0);
    assert!(
        none.iter().all(|sprite| sprite.src != bare_src),
        "no part won: the crown draws under no name and at no place"
    );
    // ONE PART WON — the crown appears WITH that part set in it: the
    // second frame of `crown.seq` is the crown with a jewel, the
    // first is the crown with nothing in it, and the first is what no
    // code draws on its own.
    let won = reads(1, Some(0), 0);
    let drawn: Vec<&Sprite> = won.iter().filter(|sprite| sprite.src == part_src).collect();
    assert_eq!(drawn.len(), 1, "the crown draws exactly once, with its first part");
    // AND IT STANDS IN THE MIDDLE OF THE SCREEN: the centre of the
    // view, at the size the art holds in the 320x200 canvas the
    // records write in — not at the belt's share of it.
    let view_scale = camera.view_width / SCREEN_W;
    let (drawn_width, drawn_height) = (part.width as f32 * view_scale, part.height as f32 * view_scale);
    let (drawn_left, drawn_top) = (drawn[0].dst[0], drawn[0].dst[1]);
    assert!(
        (drawn_left - (camera.left + (camera.view_width - drawn_width) / 2.0)).abs() < 0.01
            && (drawn_top - (camera.top + (camera.view_height - drawn_height) / 2.0)).abs() < 0.01,
        "the crown's centre is the view's centre: drawn at ({drawn_left},{drawn_top}) size {drawn_width}x{drawn_height} in a {}x{} view",
        camera.view_width,
        camera.view_height
    );
    let belt = placed("hud_crown").expect("this belt lays its crown out");
    let (bx, by) = at(belt.left, belt.top);
    assert!(
        drawn_left != bx || drawn_top != by,
        "the belt's own place ({bx},{by}) is not where it stands — the ask overrode it, and that is said here, not hidden"
    );
    // AND THE PART THAT WAS JUST WON FLASHES: half of the blink cycle
    // on, the same crown draws the frame without it — the two
    // pictures the art holds, alternating, never both at once.
    // ("restored crown part should blinking", same hour.)
    let flashed = reads(1, Some(0), CROWN_BLINK_TICKS);
    let now: Vec<&Sprite> = flashed.iter().filter(|sprite| sprite.src == bare_src).collect();
    assert_eq!(now.len(), 1, "half a cycle on: the crown draws without the part");
    assert_eq!(now[0].dst, drawn[0].dst, "in the same place, the same size");
    assert!(flashed.iter().all(|sprite| sprite.src != part_src), "never both frames at once");
    // AND THE SHOW ENDS. It is the picture of a part JUST won, not a
    // banner the run carries: it stands for `CROWN_SHOW_TICKS` from the
    // step that part was won at, and then nothing draws it — under
    // either frame, at either place ("should dissapear after while, now
    // not disapearing", at the cooked `hud/korona.png` itself,
    // 2026-12-08). The step is the one the win itself records
    // (`World::crown_won_at`), so no reader has to be told twice.
    let last = reads(1, Some(0), CROWN_SHOW_TICKS - 1);
    assert!(
        last.iter().any(|sprite| sprite.src == part_src || sprite.src == bare_src),
        "the show stands to its last step"
    );
    let gone = reads(1, Some(0), CROWN_SHOW_TICKS);
    assert!(
        gone.iter().all(|sprite| sprite.src != part_src && sprite.src != bare_src),
        "a while later the crown is gone; the belt keeps no counter of its own and this adds none"
    );
    // A LATER PART WON ARMS THE SAME SHOW — one rule for every ask, a
    // level's own `AC_SHOW_CROWN` word or a stage's end alike.
    let again = reads(2, Some(CROWN_SHOW_TICKS + 40), CROWN_SHOW_TICKS + 40);
    assert!(
        again.iter().any(|sprite| sprite.src == part_src || sprite.src == bare_src),
        "the second part stands, from its own step"
    );
    let over = reads(2, Some(CROWN_SHOW_TICKS + 40), CROWN_SHOW_TICKS + 40 + CROWN_SHOW_TICKS);
    assert!(
        over.iter().all(|sprite| sprite.src != part_src && sprite.src != bare_src),
        "and ends the same length later"
    );
}

/// The launch's `hud_scale` IS the belt's share of the screen:
/// at double the share every piece measures twice as wide —
/// its distance from its corner doubles with it, because the
/// whole placement math runs through one scale.
#[test]
fn a_launch_hud_scale_scales_the_belt() {
    let Some((_device, level)) = belt_bundle() else {
        eprintln!("skip: no GPU adapter for the belt art");
        return;
    };
    let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
    let inv = Inventory::starting();
    let base = hud_sprites(
        &inv,
        &level,
        &camera,
        &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
        config::DEFAULT_HUD_SCALE,
    );
    let big = hud_sprites(
        &inv,
        &level,
        &camera,
        &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
        config::DEFAULT_HUD_SCALE * 2.0,
    );
    assert_eq!(base.len(), big.len(), "the same belt, only bigger");
    for (base_piece, big_piece) in base.iter().zip(&big) {
        assert_eq!(base_piece.src, big_piece.src, "every piece stays itself");
        assert!(
            (big_piece.dst[2] - base_piece.dst[2] * 2.0).abs() < 0.01
                && (big_piece.dst[3] - base_piece.dst[3] * 2.0).abs() < 0.01,
            "measure and corner-distance both double"
        );
    }
}
