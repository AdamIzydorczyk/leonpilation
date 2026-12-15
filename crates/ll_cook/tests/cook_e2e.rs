#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! End-to-end cook against the real shipped inputs. Where those inputs
//! come from is `common`'s one rule (§Input roots in
//! docs/testing-and-harness.md): this repository's own copies first, and
//! the tree named by `$LL_CD` only for what is not carried here. The
//! suite skips — with the reason, never quietly — only when the CD's
//! containers cannot be read from either place.

mod common;

use common::{carried, data_root, ll_cd, reference_root};
use std::path::PathBuf;

fn bake_laws() -> ll_cook::bake_laws::BakeLaws {
    ll_cook::bake_laws::BakeLaws::load(&carried("config/bake_laws.ron")).expect("the shipped law file loads")
}

/// What a cook run is given: the CD containers from wherever they can be
/// read, the text layer this repository carries, and the disc only when
/// one is named (an empty reference root means the disc's copies are not
/// candidates at all).
struct Inputs {
    data: PathBuf,
    originals: PathBuf,
    reference: PathBuf,
}

fn inputs() -> Option<Inputs> {
    Some(Inputs { data: data_root()?, originals: carried("data/original"), reference: reference_root() })
}

/// The cooked ZARIA.01 manifest, once per test binary. `None` when the
/// CD's containers are nowhere to be read, which is how this suite skips.
fn zaria() -> Option<&'static ll_cook::manifest::Manifest> {
    use std::sync::OnceLock;
    static CACHED: OnceLock<Option<ll_cook::manifest::Manifest>> = OnceLock::new();
    CACHED
        .get_or_init(|| {
            let index = inputs()?;
            let out = std::env::temp_dir().join("leo-cook-test-e2e-manifest");
            ll_cook::pipeline::run(&ll_cook::pipeline::CookOptions {
                data: &index.data,
                originals: &index.originals,
                reference: &index.reference,
                out: &out,
                level: "ZARIA.01",
                laws: &bake_laws(),
            })
            .ok()?;
            let text = std::fs::read_to_string(out.join("zaria-01").join("manifest.ron")).ok()?;
            ron::from_str(&text).ok()
        })
        .as_ref()
}

#[test]
// One end-to-end cook, one test: the scenario is the assertion — the
// whole summary, the counts, and the manifest that reads back
// (docs/testing-and-harness.md, "Where tests live"). Cutting it into
// setups would hide which count belongs to which pass.
#[allow(clippy::too_many_lines)]
fn cook_zaria01_end_to_end() {
    let Some(index) = inputs() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let out = std::env::temp_dir().join("leo-cook-test-e2e");
    let summary = ll_cook::pipeline::run(&ll_cook::pipeline::CookOptions {
        data: &index.data,
        originals: &index.originals,
        reference: &index.reference,
        out: &out,
        level: "ZARIA.01",
        laws: &bake_laws(),
    })
    .expect("cook fails");

    assert_eq!(summary.layers, 3);
    assert_eq!(summary.polylines, 45);
    assert!(summary.sheets >= 2, "hero needs at least walk/idle/stand");
    assert!(summary.animations >= 2);

    let dir = out.join("zaria-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).unwrap();
    let manifest: ll_cook::manifest::Manifest = ron::from_str(&text).unwrap();
    assert_eq!(manifest.level.world_size.width, 2240);
    assert_eq!(manifest.level.world_size.height, 700);
    assert_eq!(manifest.level.spawn, ll_cook::manifest::PointI32 { left: 50, top: 640 });

    // The interface: ZARIA's `belka.des` belt, baked verbatim —
    // energy head + lives digits bottom-left, the framed item slot
    // bottom-right (bowl panel, count digits, tool icons).
    assert_eq!(summary.hud, 5, "the belt describes five interface parts");
    for (sheet, left, top) in [
        ("hud_energia", 3, 158),
        ("hud_cyfryd", 40, 173),
        ("hud_tools", 285, 165),
        ("hud_cyfry_m", 289, 168),
        ("hud_ikoko", 285, 165),
    ] {
        let item = manifest.hud.iter().find(|item| item.sheet == sheet).expect("belt item cooked");
        assert_eq!((item.left, item.top), (left, top), "belt position verbatim");
        let sheet_art = manifest.sheets.iter().find(|candidate| candidate.name == sheet).expect("belt art baked");
        assert!(!sheet_art.frames.is_empty());
        assert!(dir.join(&sheet_art.png).exists(), "belt PNG on disk");
    }
    let face = manifest.sheets.iter().find(|sheet| sheet.name == "hud_energia").unwrap();
    assert_eq!(face.frames.len(), 10, "energy head: one frame per energy state");
    let digits = manifest.sheets.iter().find(|sheet| sheet.name == "hud_cyfry_m").unwrap();
    assert_eq!(digits.frames.len(), 10, "a digit frame per digit");
    let tools = manifest.sheets.iter().find(|sheet| sheet.name == "hud_tools").unwrap();
    assert_eq!(tools.frames.len(), 4, "framed icons for the tools");
    let bowl = manifest.sheets.iter().find(|sheet| sheet.name == "hud_ikoko").unwrap();
    assert_eq!(bowl.frames.len(), 1, "the slot panel is a single picture");

    // GRABG group headers expand into their members — the level's
    // pickables: the stick on the left canopy, the pickaxe at the
    // far cliff, and each group's GWIAZDKI sparkles. Every member's
    // art resolves in the leaf its KIND names: GWIAZDKI owns its own
    // ZARIA.SEQ under leaf GWIAZDKI, even though its script
    // zaria01.mov lives under leaf SURPRISE (the same script drives
    // both — taking the script's leaf painted balloons over the
    // tools, the bug this pins).
    for (kind, placed_left, placed_top, sheet) in
        [("GRABOBJ", 190, 210, "grabobj_kijek"), ("GRABOBJ", 2113, 350, "grabobj_kilof")]
    {
        let object = manifest
            .objects
            .iter()
            .find(|object| object.kind == kind && object.pos.left == placed_left && object.pos.top == placed_top)
            .expect("group member placed at the authored spot");
        assert_eq!(object.anims[0].sheet, sheet);
        // The whole set shares its header, so the game can remove it
        // as one (tool collected → its sparkles go too).
        let members = manifest
            .objects
            .iter()
            .filter(|object| object.group == Some(ll_cook::manifest::PointI32 { left: placed_left, top: placed_top }))
            .count();
        assert_eq!(members, 3, "tool + two sparkles per group");
    }
    let sparkles: Vec<&ll_cook::manifest::PlacedObject> =
        manifest.objects.iter().filter(|object| object.kind == "GWIAZDKI").collect();
    assert_eq!(sparkles.len(), 4, "two sparkles per group");
    assert!(
        sparkles.iter().all(|object| object.anims[0].sheet == "gwiazdki_zaria"),
        "class leaf wins over script leaf"
    );

    // Layer PNGs exist and match the geometry in the manifest. The same
    // check on sheets pins the class of bug where two leaves share a
    // stem (LICHA/SEP `move`) and the second bake overwrites the first
    // PNG while both frames still reference it.
    for layer in &manifest.layers {
        let img =
            image::ImageReader::open(dir.join(&layer.png)).unwrap().with_guessed_format().unwrap().decode().unwrap();
        assert_eq!((img.width(), img.height()), (layer.size.width, layer.size.height), "{}", layer.name);
    }
    let mut sheet_files = 0;
    for sheet in &manifest.sheets {
        let img = image::ImageReader::open(dir.join(&sheet.png))
            .unwrap_or_else(|cause| panic!("{}: {}", sheet.png, cause))
            .with_guessed_format()
            .unwrap()
            .decode()
            .unwrap();
        assert_eq!((img.width(), img.height()), (sheet.size.width, sheet.size.height), "{}", sheet.name);
        sheet_files += 1;
    }
    let uniq: std::collections::HashSet<&str> = manifest.sheets.iter().map(|sheet| sheet.png.as_str()).collect();
    assert_eq!(uniq.len(), sheet_files, "sheet PNG paths must be unique per sheet");
    assert!(manifest.layers.iter().any(|layer| layer.name == "plan1" && layer.size.width == 2240));

    // The backdrop's parallax is the level's own: LEVELDES says
    // `tlo=plan3.pcx,plan2.pcm,plan1.pcm` and `speed=39,40;85,66;100,100`,
    // so each plan must carry its percent — including the different
    // vertical one, which is what lets the background drift in all four
    // directions instead of only sideways.
    let scroll = |name: &str| {
        manifest.layers.iter().find(|layer| layer.name == name).unwrap_or_else(|| panic!("{} cooked", name)).scroll
    };
    assert_eq!(scroll("plan3"), [39, 40], "the far plan crawls");
    assert_eq!(scroll("plan2"), [85, 66], "the mid plan drifts");
    assert_eq!(scroll("plan1"), [100, 100], "the main backdrop is pinned to the world");

    // The walk sheet carries every frame with its anchor: source x kept,
    // y normalized to the foot line (art is packed to the bottom minus
    // 2px of padding, so foot line = h - 1).
    let walk = manifest.sheets.iter().find(|sheet| sheet.name == "walk").expect("walk sheet cooked");
    assert_eq!(walk.frames.len(), 12);
    assert!(walk.frames.iter().all(|frame| frame.anchor.left > 0 && frame.anchor.left < frame.width as i32));
    assert!(
        walk.frames.iter().all(|frame| frame.anchor.top == frame.height as i32 - 1),
        "anchors must land on the art foot line"
    );
    let walk_state = manifest.animations.iter().find(|anim| anim.state == "A_WALK").expect("A_WALK timeline");
    assert!(!walk_state.timeline.is_empty());
    assert!(walk_state.timeline.iter().all(|(index, _)| *index < walk.frames.len()));

    // Placed objects resolve the DOCUMENT-FIRST art state of the object's
    // script (the rest pose): the spawn worms run A_RUN/`move`, never the
    // alphabetically-first A_ATAK. Their authored positions subtract the
    // SOURCE anchor (a body mid-point ~31), which puts feet on the
    // terrain — the normalized foot anchor is for physics actors only.
    let worms: Vec<&ll_cook::manifest::PlacedObject> =
        manifest.objects.iter().filter(|object| object.kind == "LICHA" && object.pos.top == 650).collect();
    assert!(worms.iter().any(|object| object.pos.left == 120) && worms.iter().any(|object| object.pos.left == 250));
    let worm = &worms[0];
    // All art states of the worm script are baked, rest state first:
    // A_RUN/`licha_move` (its walk cycle), plus A_ATAK for combat.
    assert_eq!(worm.anims[0].state, "A_RUN");
    assert_eq!(worm.anims[0].sheet, "licha_move");
    assert!(worm.anims.iter().any(|anim| anim.state == "A_ATAK" && anim.sheet == "licha_attack"));
    assert!(worm.anims[0].timeline.len() >= 9); // the authored 9-step run cycle
    assert!(worm.anims[0].timeline.iter().all(|(_, _, mirrored)| *mirrored)); // all "-n" lines
    // BY_X walk states are DISTANCE-fed in the original (measured
    // obj_walk): their per-frame steps are px thresholds (2..10), not
    // ms. Time-fed combat states keep real ms (400). This flag is what
    // keeps playback pacing sane at runtime.
    assert!(worm.anims[0].by_x, "A_RUN is authored control=BY_X");
    assert_eq!(worm.anims[0].timeline[0].1, 4); // 4 px per frame, not 4 ms
    assert!(!worm.anims.iter().any(|anim| anim.state == "A_ATAK" && anim.by_x));
    assert!(worm.anims.iter().any(|anim| anim.state == "A_ATAK" && anim.timeline[0].1 == 400));
    // Authored behaviour data carried verbatim.
    assert_eq!(worm.bounds, Some([100, 180]));
    assert_eq!(worm.scope, vec![20]);
    assert_eq!(worm.damage, Some(15));
    let phys = worm.physics.expect("worm has authored walk physics");
    assert_eq!(phys.accel[0], 100.0);
    assert_eq!(phys.cap[0], 40.0);
    assert_eq!(phys.gravity[1], 100.0);
    let move_sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == "licha_move").expect("LICHA leaf move sheet cooked");
    let anchor = move_sheet.frames[worm.anims[0].frame as usize].source_anchor;
    // A real per-frame body anchor near its own centre — crucially the
    // LICHA leaf's art, not SEP's (the flat-scan bug).
    assert!(
        anchor.top > 0 && anchor.top < move_sheet.frames[worm.anims[0].frame as usize].height as i32,
        "bad anchor {anchor:?}"
    );
    assert!(manifest.objects.iter().any(|object| object.kind == "PICT" && object.anims[0].timeline.is_empty()));

    // Whether an object is a BODY at all is authored per state too, and
    // the word has to survive the cook for the game to follow it: the
    // reference build asks the CURRENT state (`ll_level.c::FUN_00053ae0`).
    // `KAMIEN1.MOV` writes `SOLID` on `[A_STAND]` alone, the spider,
    // rhinoceros and lizard scripts write `SEMI_SOLID` on their run,
    // bite and hurt states (not their `A_DEAD`), the fish writes no
    // such word anywhere.
    let words = |kind: &str| -> Vec<(&str, Option<&str>)> {
        manifest
            .objects
            .iter()
            .find(|object| object.kind == kind)
            .unwrap_or_else(|| panic!("{kind} placed"))
            .anims
            .iter()
            .map(|anim| (anim.state.as_str(), anim.solid.as_deref()))
            .collect()
    };
    let stone = words("KAMIEN");
    assert_eq!(
        stone.iter().find(|(sheet, _)| *sheet == "A_STAND").expect("the stone's A_STAND").1,
        Some("SOLID"),
        "the stone is a body while it is seated"
    );
    assert!(stone.iter().filter(|(sheet, _)| *sheet != "A_STAND").all(|(_, words_by_state)| words_by_state.is_none()));
    for kind in ["PAJAK", "NOSOROG", "LICHA"] {
        let words_by_state = words(kind);
        assert!(words_by_state.iter().any(|(sheet, word)| *sheet == "A_RUN" && *word == Some("SEMI_SOLID")));
        assert!(words_by_state.iter().any(|(sheet, word)| *sheet == "A_DEAD" && word.is_none()), "{kind} A_DEAD");
    }
    assert!(words("RYBA").iter().all(|(_, words_by_state)| words_by_state.is_none()), "the fish is never a body");

    // Gadget machines come through authored, not invented: the ladder
    // (DRABINKA) and ropes (LINA) hold their stowed frame on
    // `WAIT K_GEN1`, transition to A_DROP on contact, and park in
    // A_DOWN (`WAIT K_NEVER`) once extended; the catapult and palms
    // gate their one-shot the same way but carry no transitions.
    let ladder = manifest.objects.iter().find(|object| object.kind == "DRABINKA").expect("ladder placed");
    assert_eq!(ladder.pos, ll_cook::manifest::PointI32 { left: 180, top: 510 });
    assert_eq!(ladder.anims[0].state, "A_UP");
    assert_eq!(ladder.anims[0].gate.as_deref(), Some("K_GEN1"));
    assert!(ladder.anims[0].timeline.len() == 1); // stowed frame, duration 0
    assert!(ladder.anims.iter().any(|anim| anim.state == "A_DROP"
        && anim.transitions.iter().any(|(target, condition)| target == "A_DOWN" && condition == "AC_BREAK_NEXT")
        && anim.timeline.len() >= 9)); // the authored unroll frames
    assert!(ladder.anims.iter().any(|anim| anim.state == "A_DOWN" && anim.gate.as_deref() == Some("K_NEVER")));
    let cat = manifest.objects.iter().find(|object| object.kind == "KATAPULT").expect("catapult placed");
    assert_eq!(cat.anims[0].gate.as_deref(), Some("K_GEN1"));
    assert!(cat.anims[0].transitions.is_empty()); // the one-shot re-holds
    assert!(cat.anims[0].timeline.len() >= 10);
    assert!(manifest.objects.iter().any(|object| object.kind == "PALMA" && object.anims[0].gate.is_some()));
    // The authored crown platforms (the `1 x,y;x,y` line under each
    // placement, resolved to world) — the geometry the lion stands
    // on and climbs to, mirrored variants included.
    let crown = |across: i32, line: i32| -> Vec<(i32, i32)> {
        manifest
            .objects
            .iter()
            .find(|object| object.kind == "PALMA" && object.pos.left == across && object.pos.top == line)
            .map(|object| object.collision.iter().map(|point| (point.left, point.top)).collect())
            .unwrap_or_default()
    };
    assert_eq!(crown(820, 435), vec![(838, 475), (900, 475)]);
    assert_eq!(crown(965, 335), vec![(885, 380), (947, 380)]);
    assert_eq!(crown(1010, 275), vec![(930, 320), (992, 320)]);
    let cat_line: Vec<(i32, i32)> = manifest
        .objects
        .iter()
        .find(|object| object.kind == "KATAPULT")
        .map(|object| object.collision.iter().map(|point| (point.left, point.top)).collect())
        .unwrap_or_default();
    assert_eq!(cat_line, vec![(307, 633), (340, 633)]);

    // Fish (RYBA) are DANGER-flagged swimmers: physics comes from their
    // BY_TIME|DANGER state (not only BY_X), and their leap frames carry
    // the baked surface ring (`water_line`) the game pins to the pond —
    // the ring row sits near the frame bottom on ringed frames; the
    // fish-only mid-loop frames carry no ring (None).
    let fish = manifest.objects.iter().find(|object| object.kind == "RYBA").expect("fish placed");
    assert!(fish.bounds.is_none()); // the pond owns them, no authored patrol
    let phys = fish.physics.expect("fish physics from the DANGER state");
    assert_eq!(phys.cap[0], 100.0);
    assert_eq!(phys.gravity[1], 0.0);
    let fish_sheet = manifest.sheets.iter().find(|sheet| sheet.name == fish.anims[0].sheet).expect("fish sheet cooked");
    let rings: Vec<Option<i32>> = fish_sheet.frames.iter().map(|frame| frame.water_line).collect();
    assert_eq!(rings[0], Some(9), "rest-frame ring");
    assert_eq!(rings[5], Some(85), "leap-apex frame: ring far below the fish");
    assert!(rings[7..15].iter().all(Option::is_none), "mid-loop frames carry no ring");

    // The water. The level's own trigger is a region line, not an
    // object: `DRECT,988,645;1340,750` in ANI2.DES, the one DRECT in
    // the shipped set, and it covers the pool between its three falls.
    // Seven states of the lion's script name it as their entry
    // condition (`A_WPAD(1)=AC_ONAIR,AC_DRECT`), so the box has to
    // survive the cook for the dive to be the level's, not ours.
    assert_eq!(
        manifest.regions.iter().map(|region| (region.kind.as_str(), region.rect)).collect::<Vec<_>>(),
        vec![("DRECT", [988, 645, 1340, 750]), ("RECT", [1820, 380, 1970, 410]), ("KILOF_PL", [1760, 590, 1832, 620]),],
        "every region line, verbatim"
    );
    // A_WPAD is the plunge: the `wet` sheet, ten rows of 200 ms, and
    // the state declares no gravity (`G=0,0`) — the body holds, only
    // the art runs. A_WYJSCIE is the way out, and its commands say
    // where and which way: `pos 1020,692`, `ldir`.
    let dive = manifest.animations.iter().find(|anim| anim.state == "A_WPAD").expect("A_WPAD timeline");
    assert_eq!(dive.sheet, "wet");
    assert_eq!(dive.timeline.len(), 10);
    assert!(dive.timeline.iter().all(|(_, hold)| *hold == 200));
    let out = manifest.animations.iter().find(|anim| anim.state == "A_WYJSCIE").expect("A_WYJSCIE timeline");
    assert_eq!(out.sheet, "dry");
    assert_eq!(
        out.commands,
        ["lock", "ldir", "pos 1020,692", "wait AC_TIME"],
        "the state's commands, exactly as written"
    );
    // No other lion state writes a command, which is why the engine
    // can treat `pos` as this one state's authored teleport.
    assert_eq!(
        manifest.animations.iter().filter(|anim| !anim.commands.is_empty()).count(),
        1,
        "only A_WYJSCIE commands the body"
    );
    // Motion a row of art commands the body is a different thing again,
    // and the pickaxe climb is the one that needs it: `A_KILOF` draws the
    // `use` sheet and writes `m 9,-40` on two of its rows — an arm's
    // length up the rock per pass. `A_SCIAG` (the rope slide) writes
    // `m 0,1`; nothing else in the level does.
    let climb = manifest.animations.iter().find(|anim| anim.state == "A_KILOF").expect("A_KILOF timeline");
    assert_eq!(climb.sheet, "use");
    assert_eq!(climb.moves, [(10, 9, -40), (12, 9, -40)], "the authored climb rows");
    assert_eq!(climb.loops, [(11, 2)], "the row its own cycle jumps back to");
    // The attack windows — the original's ONLY way a hit lands. Every
    // fight state the lion owns arms one; the rows between ATC_ON and
    // ATC_OFF are where the machete or the swatter is actually out.
    for state in ["A_FIGHT", "A_FIGHT_DOWN", "A_FIGHT_UP", "A_FG_PACKA", "A_FG_PACKA_DN", "A_FG_PACKA_UP"] {
        let frame = manifest.animations.iter().find(|anim| anim.state == state).expect("fight state timeline");
        assert!(!frame.atc.is_empty(), "{state} arms its authored attack window");
        assert!(
            frame.atc.iter().all(|(open_row, close_row)| open_row <= close_row && *close_row < frame.timeline.len()),
            "{state} windows stay inside its own rows"
        );
    }
    assert_eq!(
        manifest.animations.iter().filter(|anim| !anim.moves.is_empty()).count(),
        2,
        "A_KILOF and A_SCIAG are the only states that move themselves"
    );

    // The level's OWN sound list. ZARIA1.DES says `sample=sample.des`,
    // and the level's ETAPY block carries that file: 27 rows of
    // `name.wav,rate`, in the order the authored `sample=N` on a
    // placement indexes into. This is the map the reference project
    // recorded as absent from the shipped data — it is not absent.
    assert_eq!(summary.sounds, 27, "ZARIA.01 names 27 sounds");
    assert_eq!(manifest.sounds.len(), 27);
    assert_eq!(
        manifest.sounds.iter().map(|sheet| sheet.index).collect::<Vec<_>>(),
        (0..27).collect::<Vec<_>>(),
        "row order IS the index: nothing re-sorts it"
    );
    let at = |index: u32| {
        manifest.sounds.iter().find(|sound| sound.index == index).unwrap_or_else(|| panic!("no sample {index}"))
    };
    // The indexes the level's OWN placements ask for. Every one of them
    // is a file named for the thing that makes the sound: the two tool
    // groups author it on their member lines (`leaf GRABG → KIJ.GRP`,
    // `KILOF.GRP`: `GRABOBJ,kijek.seq,0,0` then `sample=10`, `FKey=3`),
    // and row 10 is `przedm.wav` — `przedmiot`, "object"; the crown asks
    // 18 and its row is `korona.wav`; its two question-mark boxes ask
    // 19 and their row is `surprise.wav`.
    assert_eq!(at(10).name, "przedm.wav", "the level's word for picking a thing up");
    assert_eq!(at(18).name, "korona.wav", "the crown's sound, by the level's index");
    assert_eq!(at(19).name, "surprise.wav", "the question-mark box's sound");
    let mut asked: Vec<(String, (i32, i32), u32, &str)> = manifest
        .objects
        .iter()
        .filter_map(|object| {
            object
                .sound
                .map(|sheet| (object.kind.clone(), (object.pos.left, object.pos.top), sheet, at(sheet).name.as_str()))
        })
        .collect();
    asked.sort();
    assert_eq!(
        asked,
        vec![
            ("GRABOBJ".to_string(), (190, 210), 10, "przedm.wav"),
            ("GRABOBJ".to_string(), (2113, 350), 10, "przedm.wav"),
            ("KORONA".to_string(), (1510, 620), 18, "korona.wav"),
            ("SURPRISE".to_string(), (680, 450), 19, "surprise.wav"),
            ("SURPRISE".to_string(), (1720, 250), 19, "surprise.wav"),
        ],
        "five placements of this level name a sound, and every index lands"
    );
    // The names are the game's own verbs, and they are carried verbatim
    // — this is why the engine plays the level's sounds and invents none.
    for name in [
        "miecz.wav",
        "jump.wav",
        "metal.wav",
        "katapult.wav",
        "wpad.wav",
        "drab.wav",
        "rzut.wav",
        "kilof.wav",
        "kokos.wav",
        "au.wav",
        "balon.wav",
        "wodospad.wav",
    ] {
        assert!(manifest.sounds.iter().any(|sound| sound.name == name), "{name} is the level's own");
    }
    // The second number on the row is the rate to play AT, and it is not
    // the file's recorded rate — 26 rows ask 16 400 Hz, the lion-in-water
    // one asks 13 400, and every file behind them was recorded elsewhere.
    assert_eq!(at(0).play_rate, 16_400, "the sword plays at the authored rate");
    assert_eq!(at(25).name, "lewzwody.wav");
    assert_eq!(at(25).play_rate, 13_400, "the one rate the level changes");
    assert_ne!(at(25).format.rate, 13_400, "the file's own rate is not the asked one");
    for sound in &manifest.sounds {
        assert_eq!(sound.format.channels, 1, "{} is mono", sound.name);
        assert!([8, 16].contains(&sound.format.bits), "{}: {} bit", sound.name, sound.format.bits);
        assert!(sound.frames > 0 && (sound.frames as u64) < 1 << 20, "{}: {} frames", sound.name, sound.frames);
        let seconds = sound.duration_s;
        assert!((0.01..3.0).contains(&seconds), "{}: {seconds} s is not a game sound", sound.name);
        // The bytes are on disk, verbatim, and re-read as the same sound
        // the manifest describes (they are NOT re-encoded).
        let bytes = std::fs::read(dir.join(&sound.file)).unwrap_or_else(|cause| panic!("{}: {cause}", sound.file));
        let wave = ll_format::wav::Wave::parse(&bytes).unwrap_or_else(|cause| panic!("{}: {cause}", sound.name));
        assert_eq!(wave.frames(), sound.frames as usize, "{} frame count", sound.name);
        assert_eq!(wave.format.rate, sound.format.rate, "{} rate", sound.name);
        assert_eq!(wave.format.bits, sound.format.bits, "{} width", sound.name);
        assert!(wave.to_f32_samples().is_some(), "{} decodes for the mixer", sound.name);
    }
    // The music is the track the descriptor names, and its bytes are in
    // the bundle VERBATIM like every sound's — a `.MOD` is a program,
    // and the game's module player (`ll_format::modmusic`) runs it.
    let music = manifest.music.as_ref().expect("the level names its own track");
    assert_eq!(music.name, "zaria.mod");
    assert_eq!(music.file, "music/zaria.mod");
    let bytes = std::fs::read(dir.join(&music.file)).expect("the module is baked");
    let parsed = ll_format::modmusic::Module::parse(&bytes).expect("the baked module parses");
    assert_eq!((parsed.channels, parsed.positions.len(), parsed.patterns), (4, 43, 25));
    assert!(!manifest.sounds.iter().any(|sheet| sheet.name.ends_with(".mod")), "no .MOD is cooked as a sound effect");
}

/// What the level says its sounds are FOR. A script state's header names
/// a row of the list with `sample=`, and one of its rows writes `smpauto`
/// to say when to ask — the same word the placement property the crown
/// and the boxes already use (PR-432 read the verb, PR-551 the property;
/// both reach the same routine). This is the only way most of the level's
/// rows are pointed at: `nosor.wav` does not follow from `NOSOROG`'s
/// name, and the louse is answered by `liszka.wav`, a lizard. Seven of
/// this level's 27 rows could not be heard at all before it was carried.
#[test]
fn every_state_that_makes_a_says_which_row_and_when() {
    let Some(manifest) = zaria() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let lion = |state: &str| -> Option<(u32, Vec<usize>)> {
        manifest.animations.iter().find(|anim| anim.state == state).and_then(|anim| anim.sound.clone())
    };
    for (state, row, asks) in [
        // The lion's own verbs: the machete twice because the state
        // swings twice, the pickaxe once at a row its own loop reaches
        // twice, the stone he lifts and the coconut he throws.
        ("A_FIGHT", 0u32, vec![7, 13]),
        ("A_KILOF", 8, vec![5, 17]),
        ("A_KAMIEN", 24, vec![4]),
        ("A_RZUT", 7, vec![4]),
        ("A_JUMP", 1, vec![1]),
        ("A_DOSTAL", 12, vec![0]),
        ("A_WYJSCIE", 25, vec![11]),
        // …and the rest he takes out of his bag: `metal.wav`, asked from
        // the second row of the state where he has the headphones on.
        ("A_BORRING", 2, vec![1]),
    ] {
        assert_eq!(lion(state), Some((row, asks)), "{state} names row {row}");
    }
    assert_eq!(lion("A_PRE_JUMP"), Some((1, vec![])), "the crouch names the jump's own sound and writes no row for it");

    let placed = |kind: &str, state: &str| -> Option<(u32, Vec<usize>)> {
        manifest
            .objects
            .iter()
            .find(|object| object.kind == kind)
            .and_then(|object| object.anims.iter().find(|anim| anim.state == state))
            .and_then(|anim| anim.sound.clone())
    };
    for (kind, state, row, asks) in [
        // The louse: its bite, and the SAME row for being hit and for
        // dying — that is what its record writes, not an engine shortcut.
        ("LICHA", "A_ATAK", 20, vec![3]),
        ("LICHA", "A_DOSTAL", 13, vec![1]),
        ("LICHA", "A_DEAD", 13, vec![1]),
        // The rhino bellows from the first row it is hit on, and answers
        // its death four rows in.
        ("NOSOROG", "A_DOSTAL", 11, vec![0]),
        ("NOSOROG", "A_DEAD", 23, vec![4]),
        // The vulture's pain, one row into being hit; its egg goes out
        // with its own row, four rows into the attack it arms itself.
        ("SEP", "A_DOSTAL", 5, vec![1]),
        ("SEP", "A_ATAK", 21, vec![4]),
        // The spider's death hiss is asked from its first row; the ladder
        // is the ratchet of itself going down, second row of its drop.
        ("PAJAK", "A_DEAD", 16, vec![0]),
        ("DRABINKA", "A_DROP", 6, vec![1]),
        // The water names its own fall, and so does the catapult.
        ("SPLYW", "A_RUN", 26, vec![0]),
        ("KATAPULT", "A_RUN", 3, vec![6]),
    ] {
        assert_eq!(placed(kind, state), Some((row, asks)), "{kind}'s {state} asks for row {row}");
    }
    let sep = manifest.objects.iter().find(|object| object.kind == "SEP").expect("the level places a vulture");
    assert!(
        sep.anims
            .iter()
            .filter(|anim| anim.sound.is_some())
            .all(|anim| anim.state == "A_ATAK" || anim.state == "A_DOSTAL"),
        "and the vulture names nothing else: no `sepde`, so it dies silent"
    );
    // The fruit is the one row of this level's list that NO state and no
    // placement points at — where it is heard is this engine's reading.
    let named: std::collections::BTreeSet<u32> = manifest
        .objects
        .iter()
        .flat_map(|object| {
            object.sound.into_iter().chain(
                object
                    .anims
                    .iter()
                    .filter_map(|anim| anim.sound.as_ref().map(|(sample, _)| *sample))
                    .collect::<Vec<_>>(),
            )
        })
        .chain(manifest.animations.iter().filter_map(|anim| anim.sound.as_ref().map(|(sample, _)| *sample)))
        .collect();
    assert!(!named.contains(&9), "nothing in the level points at `kokos`");
}

/// A ROW can name a DIFFERENT sheet than the state: `s <stem> <frame>,
/// <dur>`. Two of ZARIA.01's 33 scripts write one and both are the lion's,
/// both of them things no single sheet can show — `[A_TO_BOR]` sits down on
/// `seq=idle` and takes up his radio over its last five rows on `borring`,
/// `[A_FALL_DOWN]` starts on his standing art before the falling art. The
/// frame number in such a line counts frames of the sheet it NAMES: here
/// both ranges happen to fit inside both sheets, so what was wrong was not
/// a dropped row but an undrawable one — `borring`'s fifth frame asked of
/// `idle`, which has nine.
#[test]
fn a_row_can_name_another_sheet_s_art() {
    let Some(manifest) = zaria() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let state = |name: &str| {
        manifest.animations.iter().find(|anim| anim.state == name).unwrap_or_else(|| panic!("{name} timeline"))
    };
    let mut written: Vec<&str> =
        manifest.animations.iter().filter(|anim| !anim.art.is_empty()).map(|anim| anim.state.as_str()).collect();
    written.sort_unstable();
    assert_eq!(written, ["A_FALL_DOWN", "A_TO_BOR"], "these two states and no others");

    let sit = state("A_TO_BOR");
    assert_eq!(sit.sheet, "idle", "he sits down on his standing art");
    // Rows 0…5 are six plain rows of `idle` (frames 7 down to 2: getting
    // down); then five rows that each name `borring` — the same rows that
    // walk VOL_MUSIC from 170 to 40 as he settles and puts the headphones
    // on. Their frames 1…5 are 0-based 0…4 here, and that is a legal index
    // into `idle` too, which is exactly how the level went on drawing the
    // wrong sheet for them.
    assert_eq!(
        sit.art,
        (6..=10).map(|row| (row, "borring".to_string())).collect::<Vec<_>>(),
        "the radio is taken up over the last five rows"
    );
    let borring = manifest.sheets.iter().find(|sheet| sheet.name == "borring").expect("the radio art");
    assert_eq!(
        sit.timeline[6..],
        [(0, 400), (1, 400), (2, 400), (3, 400), (4, 400)],
        "and those rows are `borring` frames 1…5, not idle's"
    );
    assert!(
        sit.art.iter().all(|(row, _)| *row < sit.timeline.len())
            && sit.timeline[6..].iter().all(|(frame, _)| *frame < borring.frames.len()),
        "every switched row and every switched frame stays inside its own art"
    );
    // And what each row actually DRAWS — the reason the word is carried.
    // This is the state the game sits him down with (`A_TO_BOR`), so the
    // reading of a row is not a detail: the first six rows are his standing
    // art, and the last five are the radio, each from the sheet its own
    // line names.
    let drawn = |anim: &ll_cook::manifest::StateTimeline| -> Vec<(String, usize)> {
        (0..anim.timeline.len())
            .map(|row| anim.row_art(row).unwrap_or_else(|| panic!("{} row {row} is the state's own art", anim.state)))
            .map(|(sheet, frame)| (sheet.to_string(), frame))
            .collect()
    };
    assert_eq!(
        drawn(sit),
        (0..sit.timeline.len())
            .map(|row| (if row < 6 { "idle" } else { "borring" }.to_string(), sit.timeline[row].0))
            .collect::<Vec<_>>(),
        "the rows before the switch draw `seq=idle` and the rows that name \
         another sheet draw that one, at the frame each row writes"
    );

    let fall = state("A_FALL_DOWN");
    assert_eq!(
        fall.art,
        vec![(0, "idle".to_string())],
        "the fall OPENS on his standing art (`s idle 1,300,GEN K_GEN1`) and its \
         own rows are `fall_dn` again — which is why the line is read as its \
         row'sheet, not as 'from here on, always'"
    );
    assert_eq!(
        drawn(fall),
        vec![("idle".to_string(), 0), ("fall_dn".to_string(), 6), ("fall_dn".to_string(), 7),],
        "and `row_art` keeps that scope: one row of standing art, then the \
         sheet the state'sheet own `seq=` names — the art the state exists to draw"
    );
    assert_eq!(sit.row_art(sit.timeline.len()), None, "past the last row is not this state's art at all");

    for anim in manifest.animations.iter().filter(|anim| !anim.art.is_empty()) {
        for (row, other_art) in &anim.art {
            assert_ne!(*other_art, anim.sheet, "{} row {row} names other art", anim.state);
            assert!(
                manifest.sheets.iter().any(|sheet| sheet.name == *other_art),
                "{} row {row} names `{other_art}`, which this level does not carry",
                anim.state
            );
        }
    }
}

/// A state's art is not always one sheet. A row written `s <stem> <frame>,
/// <dur>` names the art for ITS OWN row, and the frame number in it counts
/// frames of THAT sheet, not of the one the state opened with. ZARIA.01
/// writes these in exactly two states of its lion, and both are things he
/// does that a single sheet cannot show: `[A_TO_BOR]` sits down on `idle`
/// and takes the radio up over its last five rows on `borring`, and
/// `[A_FALL_DOWN]` leaves the ground in his standing pose before the
/// falling art begins. No object script of this level writes one.
#[test]
fn a_row_can_name_another_sheets_art() {
    let Some(manifest) = zaria() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let mut with_art: Vec<&str> =
        manifest.animations.iter().filter(|anim| !anim.art.is_empty()).map(|anim| anim.state.as_str()).collect();
    with_art.sort_unstable();
    assert_eq!(with_art, ["A_FALL_DOWN", "A_TO_BOR"], "the level switches art in these two states and nowhere else");

    let sit = manifest.animations.iter().find(|anim| anim.state == "A_TO_BOR").expect("A_TO_BOR timeline");
    assert_eq!(sit.sheet, "idle", "he sits down on his standing art");
    // Rows 0..5 are plain rows of `idle` (frames 6 down to 1: the sit
    // down); the last five rows each write `s borring 1,400` …
    // `s borring 5,400` — the same five rows that walk VOL_MUSIC from
    // 170 down to 40 as he settles and puts the headphones on.
    assert_eq!(sit.art, (6..=10).map(|row| (row, "borring".to_string())).collect::<Vec<_>>());
    assert!(sit.art.iter().all(|(row, _)| *row < sit.timeline.len()), "and they stay inside the state's own rows");

    let fall = manifest.animations.iter().find(|anim| anim.state == "A_FALL_DOWN").expect("A_FALL_DOWN timeline");
    assert_eq!(
        fall.art,
        vec![(0, "idle".to_string())],
        "the first row of the fall is his standing art (`s idle 1,300,GEN K_GEN1`), \
         and the rows after it are `fall_dn` again"
    );

    // The sheet a switch names is a real sheet of this level, and it is
    // NOT the one the state opened with — which is the whole point.
    for anim in manifest.animations.iter().filter(|anim| !anim.art.is_empty()) {
        for (row, other_art) in &anim.art {
            assert_ne!(*other_art, anim.sheet, "{} row {row} names other art", anim.state);
            assert!(
                manifest.sheets.iter().any(|sheet| sheet.name == *other_art),
                "{} row {row} names `{other_art}`, which this level does not carry",
                anim.state
            );
        }
    }
}

/// The films the level is framed with: its own ending flight, named
/// exactly as the shipped game names it (after the chapter descriptor),
/// and the game's one end film — carried VERBATIM, in play order.
#[test]
fn the_level_carries_its_end_films_verbatim() {
    let Some(manifest) = zaria() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    // The films are the one input this repository does not carry as an
    // INPUT (they ride bundles verbatim), so a cook with no disc has no
    // films to compare — and that is said, not asserted away.
    let Some(disc) = ll_cd() else {
        eprintln!("skip: the chapter films come off the disc and $LL_CD names no tree");
        return;
    };
    // A level's OWN named film is its ENDING (the SEP flight), and
    // `KONIEC` the GAME's — never this level's.
    let roles: Vec<(&str, &str)> =
        manifest.films.iter().map(|frame| (frame.name.as_str(), frame.role.as_str())).collect();
    assert_eq!(roles, [("zaria1", "level_end"), ("koniec", "game_end")]);
    let dir = std::env::temp_dir().join("leo-cook-test-e2e-manifest").join("zaria-01");
    for (stem, source) in [("zaria1", disc.join("LEO/ZARIA1.IS")), ("koniec", disc.join("LEO/KONIEC.IS"))] {
        let carried = std::fs::read(dir.join(format!("films/{stem}.is"))).unwrap();
        let shipped = std::fs::read(source).unwrap();
        assert_eq!(carried, shipped, "{stem} must ride the bundle byte for byte");
    }
}

/// The green title card the level opens with: its own `ZARIA1.PCX`
/// cooked to the authored 320×200 picture, present in the bundle and
/// named in the manifest so the game can open the level with it. This
/// is a STILL, not a film, and it comes from the level's own `ETAPY`
/// block — so unlike the films, it needs no disc to pin.
#[test]
fn the_level_opens_with_its_own_authored_title_card() {
    let Some(manifest) = zaria() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let dir = std::env::temp_dir().join("leo-cook-test-e2e-manifest").join("zaria-01");
    let title = manifest.title.as_ref().expect("ZARIA.01 carries ZARIA1.PCX: the title card");
    assert_eq!(title.name, "zaria1");
    assert_eq!(title.png, "title/title.png");
    let img = image::open(dir.join(&title.png)).expect("title card PNG cooked").into_rgba8();
    assert_eq!((img.width(), img.height()), (320, 200), "the authored card's picture");
    // And BLACK behind the green name, not the blue the file's entry 0
    // claims: the user's eye at the original (2026-11-30) is the law —
    // index 0 is the game's screen black, the greens are entries 1..22.
    assert_eq!(img.get_pixel(5, 5).0[..3], [0, 0, 0], "the card's background is black");
    assert!(
        img.pixels().any(|pixel| pixel.0[1] > 150 && pixel.0[0] < 60 && pixel.0[2] < 60),
        "the level's name shows in the authored greens"
    );
}

/// The tune a LOST LIFE plays, which is in no level's list of sounds and
/// no state's rows: the lion's `A_DEAD` names no `sample=` in any shipped
/// level, while every animal's `A_DEAD` does. What carries it is the
/// archive's own gap — one end tune per chapter that no level names — and
/// ZARIA has none of its own, in neither of its levels, so the bundle
/// carries the archive's chapter-less tune, whose header title is the
/// author's word `deatd`, under the role the game asks it by.
#[test]
fn the_bundle_carries_the_tune_a_lost_life_plays() {
    let Some(manifest) = zaria() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let death = manifest.death_music.as_ref().expect("the bundle has no tune for a lost life");
    assert_eq!(death.file, "music/death.mod", "carried by its role, not its archive name");
    assert_ne!(
        death.file,
        manifest.music.as_ref().expect("ZARIA.01 names zaria.mod").file,
        "and it is not the level's own tune"
    );
    let dir = std::env::temp_dir().join("leo-cook-test-e2e-manifest").join("zaria-01");
    let bytes = std::fs::read(dir.join(&death.file)).unwrap();
    let module = ll_format::modmusic::Module::parse(&bytes).expect("the death tune is a module");
    assert_eq!(module.title.trim(), "deatd", "the shipped author's own word for it");
    // ZARIA has no end tune of its own, which is why the SAME tune
    // answers both its levels — the user heard exactly this in the
    // original (2026-11-30: it "is shared for zaria 1 and zaria 2
    // death"). The chapter table that decides it is tested in
    // `pipeline::tests::a_lost_life_plays_its_chapter_s_own_tune_or_the_common_one`.
}

/// THE SOUND ARCHIVE CARRIES NO TUNE WITHOUT A ROLE. Every `.MOD` in it
/// is named by a level's own `muzyka=` line, or is one of the two screen
/// tunes (`screens::TUNES`, the map and the loser screen), or is a
/// chapter's tune for a lost life, or is the chapter-less common tune.
/// That is the census `screens.rs` wrote on 2026-12-03 and `bake_laws.rs`
/// relies on — and it was one record short: `RAN1.MOD` was carried by
/// nothing, which is how RAN.01 came to play ZARIA's jingle until the
/// user refused it (2026-12-10: "its playng sound like in zaria 1 and
/// 2"). What that record is was measured, not guessed — 2 positions, 3
/// pattern slots, one play of 7 s, looping at frame 0: the shape of every
/// lost-life tune these bundles carry (the loader reads them at 1–5
/// pattern slots and 7–42 s) and of no level tune (14–34 slots, 117–253
/// s) — and its name carries the chapter. This test refuses the gap
/// opening again: a module the archive holds that no level, no screen and
/// no chapter claims; and, the other way, a tune any of them names that
/// the archive does not hold, which at cook time is a warn and a bundle
/// with no music.
#[test]
fn every_module_the_sound_archive_carries_has_a_role() {
    let Some(data) = data_root() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let bytes = std::fs::read(data.join("SOUND")).expect("the SOUND archive is readable");
    let archive = ll_format::llrs::Container::parse(&bytes).expect("the SOUND archive parses");
    let modules: std::collections::BTreeSet<String> = archive
        .slots()
        .iter()
        .filter_map(|slot| slot.name.clone())
        .map(|name| name.to_ascii_uppercase())
        .filter(|name| name.ends_with(".MOD"))
        .collect();
    assert!(modules.len() > 10, "the archive holds its tunes: {} modules", modules.len());

    // What the levels themselves name…
    let mut claimed: std::collections::BTreeSet<String> =
        named_modules(&carried("data/original/des")).into_iter().collect();
    assert_eq!(
        claimed.len(),
        11,
        "thirteen descriptors name eleven tunes: TUNGA.11, TUNGA2.12 and JUNCTION share `tunga.mod`"
    );
    // …what the screens name…
    claimed.extend(ll_cook::screens::TUNES.iter().map(|tune| (*tune).to_string()));
    // …and what the chapter law names.
    let laws = bake_laws();
    claimed.insert(laws.default.clone());
    claimed.extend(laws.owned.iter().map(|(_, tune)| tune.clone()));

    let ownerless: Vec<&String> = modules.iter().filter(|module| !claimed.contains(*module)).collect();
    assert!(ownerless.is_empty(), "the archive carries {ownerless:?}, which no level, screen or chapter claims");
    for tune in &claimed {
        assert!(modules.contains(tune), "{tune} is named as a role but the SOUND archive has no such record");
    }
}

/// The `.MOD` names a directory of records spells out — today the level
/// descriptors, each of which names its own tune with `muzyka=`.
fn named_modules(dir: &std::path::Path) -> Vec<String> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).expect("the level records are carried here") {
        let path = entry.expect("a directory entry").path();
        let text = String::from_utf8_lossy(&std::fs::read(&path).expect("the record's bytes")).to_ascii_lowercase();
        let bytes = text.as_bytes();
        let mut from = 0;
        while let Some(found) = text[from..].find(".mod") {
            let end = from + found + 4;
            let mut start = from + found;
            while start > 0 && matches!(bytes[start - 1], b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_') {
                start -= 1;
            }
            if start < end - 4 {
                out.push(text[start..end].to_ascii_uppercase());
            }
            from = end;
        }
    }
    out.sort();
    out
}

/// Cook one named level and read its manifest back — the same run, the
/// same inputs, the same law file, for any level. `None` is this suite's
/// one skip: the CD's containers are readable from neither place. Each
/// caller cooks into a tree of its OWN: the harness runs the tests of one
/// binary concurrently, and two tests that cooked the same level into one
/// shared tree raced — one deleted it while the other read its sheets
/// (measured 2026-12-06: `the_level_carries_the_interface_art_its_own_block_repeats`
/// failed about one run in five, in the full suite and in this binary
/// alone). A test thread's name IS its test path, so it names the tree.
fn cooked(level: &str) -> Option<(ll_cook::manifest::Manifest, PathBuf)> {
    let index = inputs()?;
    let slug = level.to_lowercase().replace('.', "-");
    let who = std::thread::current().name().unwrap_or("anon").replace("::", "-");
    let out = std::env::temp_dir().join(format!("leo-cook-test-{slug}-{who}"));
    let _ = std::fs::remove_dir_all(&out);
    ll_cook::pipeline::run(&ll_cook::pipeline::CookOptions {
        data: &index.data,
        originals: &index.originals,
        reference: &index.reference,
        out: &out,
        level,
        laws: &bake_laws(),
    })
    .ok()?;
    let dir = out.join(&slug);
    let text = std::fs::read_to_string(dir.join("manifest.ron")).ok()?;
    Some((ron::from_str(&text).ok()?, dir))
}

/// ONE INTERFACE, ONE FONT, end to end: ZARIA.02's belt line writes the
/// small spellings — `litt.seq`, `litm.seq` — and its bundle now carries
/// the SAME digit sheets ZARIA.01's does, byte for byte, because the digits
/// are one interface and one font (`pipeline::INTERFACE_DIGITS`) and these
/// two levels share a palette; where a level's palette differs its sheet is
/// the reference's geometry in its own colours, which is what
/// `every_belt_draws_the_one_digit_font` pins. What stays ZARIA.02's own is
/// everything the level authored: where each part stands, which parts it has
/// at all (its `crown.seq`), and the name each sheet is asked by. (The
/// user, 2026-12-06: "hud in zaria 1 have other font of lives and coconut
/// counter that zaria 2, zaria 2 should have like zaria 1".)
#[test]
fn zaria_02_belt_digits_are_zaria_01s_picture_and_keeps_its_own_layout() {
    let Some((z1, dir1)) = cooked("ZARIA.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let Some((z2, dir2)) = cooked("ZARIA.02") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    for (small, canonical) in [("hud_litt", "hud_cyfryd"), ("hud_litm", "hud_cyfry_m")] {
        let mine =
            z2.sheets.iter().find(|sheet| sheet.name == small).expect("ZARIA.02's belt names its digits `litt`/`litm`");
        let reference =
            z1.sheets.iter().find(|sheet| sheet.name == canonical).expect("ZARIA.01 carries the canonical digits");
        let (reference_png, mine_png) = (dir1.join(&reference.png), dir2.join(&mine.png));
        assert_eq!(
            std::fs::read(&reference_png).expect("the reference sheet is in the bundle"),
            std::fs::read(&mine_png).expect("the level's digit sheet is in the bundle"),
            "{small} draws {canonical}'s glyphs, not the small strip its own block carries"
        );
        assert_eq!(mine.frames, reference.frames, "and the glyph boxes are the reference's, row for row");
    }
    // The level's own layout, untouched: every part stands where its
    // `belka.des` line put it, and the parts only it names are still its own.
    let at = |manifest: &ll_cook::manifest::Manifest, sheet: &str| {
        manifest.hud.iter().find(|item| item.sheet == sheet).map(|item| (item.left, item.top))
    };
    for (sheet, want) in
        [("hud_energia", (3, 165)), ("hud_litt", (40, 175)), ("hud_litm", (291, 169)), ("hud_crown", (85, 55))]
    {
        assert_eq!(at(&z2, sheet), Some(want), "ZARIA.02's belt still lays {sheet} at its own place");
    }
    assert!(at(&z1, "hud_crown").is_none(), "the crown is ZARIA.02's own belt line, not a borrowed part");
    for sheet in ["hud_energia", "hud_ikoko"] {
        assert_eq!(
            std::fs::read(dir1.join(format!("hud/{}.png", sheet.trim_start_matches("hud_")))).ok(),
            std::fs::read(dir2.join(format!("hud/{}.png", sheet.trim_start_matches("hud_")))).ok(),
            "{sheet} is the records' own shared art — the digit law changes nothing that is not a digit"
        );
    }
    assert_ne!(
        std::fs::read(dir1.join("hud/tools.png")).unwrap(),
        std::fs::read(dir2.join("hud/tools.png")).unwrap(),
        "`tools.png` is each level's own belt art and stays so: the third slot is the level's"
    );
}

/// ONE INTERFACE, ONE FONT, over the belts the records carry. Each of
/// these levels spells its digits with its own word — `cyfryd`/`cyfry_m`
/// (ZARIA.01), `litt`/`litm` (ZARIA.02), `cyfry-d`/`litm` (ENA.03),
/// `litm`/`litmm` (KADMAR.07, whose LIVES strip is the word another level
/// uses for its fruit), `lit`/`litm` (RAN.01), `cyfry_d`/`cyfry_m`
/// (KADMAR2, TUNGA.11) — and the records are not even one picture per
/// name: the CD carries two renderings of `CYFRY_M.SEQ`, ZARIA.01's and
/// another seven blocks'. Every one of those sheets is now the reference
/// block's record, glyph box for glyph box, standing where the level
/// authored it; nothing else in the bundle moves
/// (`ll_cook::pipeline::{INTERFACE_DIGITS, digit_kind, CANONICAL_BELT_FONT}`).
/// The PIXELS stay the level's own, and that is a different law: every
/// sheet is baked through the level's own palette, so ENA.03 draws
/// ZARIA.01's shapes in ENA.03's colours. The pin is the geometry — the
/// sheet size and its ten glyph boxes — which is what a font is. The
/// byte-for-byte case, where two levels' palettes agree, is
/// `zaria_02_belt_digits_are_zaria_01s_picture_and_keeps_its_own_layout`.
#[test]
fn every_belt_draws_the_one_digit_font() {
    let skip = || eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
    let Some((z1, _dir1)) = cooked("ZARIA.01") else {
        skip();
        return;
    };
    let lives = z1.sheets.iter().find(|sheet| sheet.name == "hud_cyfryd").expect("ZARIA.01 carries the lives digits");
    let fruit = z1.sheets.iter().find(|sheet| sheet.name == "hud_cyfry_m").expect("ZARIA.01 carries the fruit digits");
    for level in ["ZARIA.02", "ENA.03", "KADMAR.07", "RAN.01", "KADMAR2", "TUNGA.11"] {
        let Some((manifest, _dir)) = cooked(level) else {
            skip();
            return;
        };
        let mut digits = 0;
        for item in &manifest.hud {
            // The cook's own rule, read here from the shipped manifest:
            // the digit FAMILY by name, the COUNTER by the belt half the
            // part stands in (`pipeline::digit_kind`, `BELT_HALF_X`).
            let stem = item.sheet.trim_start_matches("hud_");
            if !(stem.starts_with("cyfr") || stem.starts_with("lit")) {
                continue;
            }
            digits += 1;
            let want = if item.left >= 160 { fruit } else { lives };
            let mine = manifest
                .sheets
                .iter()
                .find(|sheet| sheet.name == item.sheet)
                .expect("the part names a sheet the bundle carries");
            assert_eq!(mine.size, want.size, "{level}'s {stem} at x={} is the reference sheet", item.left);
            assert_eq!(mine.frames, want.frames, "and its glyph boxes are the reference's, row for row");
        }
        assert!(digits >= 1, "{level}'s belt names its digits and this test would prove nothing");
    }
}

/// A belt names its interface parts one by one, and the CD is not whole:
/// RAN.01's `belka1.des` lays out six parts while its `ETAPY` block
/// carries three of them — `LITM.SEQ`, `IKOKO.SEQ` and `CROWN.SEQ` are in
/// other levels' blocks, never in its own. Before 2026-12-03 that hole
/// ended the cook with an error, and RAN.01 could not be cooked at all;
/// from 2026-12-03 it was said at `warn` and passed over, as a film the
/// data does not hold still is. Neither answer stands for the interface:
/// a belt's parts are the game's one interface, so a level that cannot
/// carry one of them is answered by the block that does — the digits by
/// the one font (`pipeline::INTERFACE_DIGITS`,
/// `every_belt_draws_the_one_digit_font`) and the two icons on the same
/// shape with the level's own record asked FIRST, so a borrow only ever
/// fills a hole (`pipeline::icon_art`; the RAN.01 census answer 3,
/// docs/roadmap/v0.3-0.9.md).
///
/// Which record is which is in the bytes, measured over `data/ETAPY` on
/// 2026-12-06 and read back here as geometry: `IKOKO.SEQ` is ONE record
/// five blocks carry byte for byte (ZARIA.01, ZARIA.02, ENA.03, KADMAR2,
/// TUNGA.11 — 0x159, drawn 28×31) and a DIFFERENT one in KADMAR.07
/// (0x181, drawn 28×30), which is why its own block still answers it;
/// `CROWN.SEQ` is three different records (ZARIA.02 292×90, ENA2 292×91,
/// KARA.07 296×93), so the container's own slot order decides which one
/// answers a level that carries none, and ENA2 stands first in that order
/// (`pipeline::belt_record`). RAN.01's own crown art (`KORONA.SEQ`,
/// 296×93) keeps its own slot: the belt line places the two crowns at two
/// places under two words, and no record is drawn at an unauthored place.
#[test]
fn the_belt_borrows_the_interface_parts_a_levels_block_does_not_carry() {
    let Some((manifest, _dir)) = cooked("RAN.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let mut held: Vec<&str> = manifest.hud.iter().map(|item| item.sheet.as_str()).collect();
    held.sort_unstable();
    assert_eq!(
        held,
        ["hud_crown", "hud_gotowe", "hud_ikoko", "hud_korona", "hud_lit", "hud_litm"],
        "all six authored parts answer: three are RAN.01's own, the digits are one font, and the two icons are borrowed"
    );
    assert!(
        manifest.hud.iter().all(|item| manifest.sheets.iter().any(|sheet| sheet.name == item.sheet)),
        "every part of a shipped belt names a sheet the bundle carries"
    );
    assert!(
        !manifest.objects.is_empty(),
        "and the level it frames is still placed: {} objects",
        manifest.objects.len()
    );

    let borrows = belt_geometry("RAN.01");
    // One record, one icon: what RAN.01 borrows is what the blocks that
    // carry the record draw, and KADMAR.07's variant stays its own.
    assert_eq!(
        borrows["hud_ikoko"],
        belt_geometry("ZARIA.01")["hud_ikoko"],
        "RAN.01's coconut icon is the one record, not a drawing of it"
    );
    assert_ne!(
        belt_geometry("KADMAR.07")["hud_ikoko"],
        belt_geometry("ZARIA.01")["hud_ikoko"],
        "KADMAR.07's IKOKO.SEQ is a different record and its own block answers it first"
    );
    // And where no two blocks agree, the container's order is the answer.
    assert_eq!(
        borrows["hud_crown"],
        belt_geometry("ENA2")["hud_crown"],
        "ENA2 stands first in the container's order, so its CROWN.SEQ answers the hole"
    );
    assert_ne!(
        borrows["hud_crown"],
        belt_geometry("ZARIA.02")["hud_crown"],
        "which is not ZARIA.02's record: three blocks, three crowns"
    );
    assert_ne!(
        borrows["hud_crown"], borrows["hud_korona"],
        "the level's own crown keeps its own slot; the borrow fills the other"
    );
}

/// The belt geometry a bundle draws — sheet name to size. A sheet's
/// colours are the level's own palette and its geometry is the record's,
/// which is what says which record a borrowed part was drawn from.
fn belt_geometry(level: &str) -> std::collections::BTreeMap<String, (u32, u32)> {
    let (bundle, _dir) = cooked(level).expect("the CD carries this level");
    bundle
        .sheets
        .iter()
        .filter(|part| part.name.starts_with("hud_"))
        .map(|part| (part.name.clone(), (part.size.width, part.size.height)))
        .collect()
}

/// The level's sky arrives as its own records describe it. RAN.01's
/// `chmury.des` writes 184 animals — kind `ZWIERZ`, `damage=100`,
/// `bounds=40,6550`, `scope=0,0`, `energy=150`, walking `chmura1.mov`'s
/// `[A_RUN] BY_TIME F=-10,0 T=5,5` — and every one of them reached the
/// bundle with no physics, because only the `BY_X` control word and the
/// `DANGER` flag drove that field. The patrol box, the damage and the
/// energy are an animal's own words; what was missing was the gait
/// (`pipeline::owns_a_movers_gait`, the RAN.01 census answer 4).
#[test]
fn the_levels_clouds_arrive_with_their_own_patrol_and_gait() {
    let Some((manifest, _dir)) = cooked("RAN.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let clouds: Vec<_> = manifest.objects.iter().filter(|placed| placed.kind.eq_ignore_ascii_case("ZWIERZ")).collect();
    assert_eq!(clouds.len(), 184, "chmury.des writes the count line 184 and 184 placements");
    for cloud in &clouds {
        assert!(
            cloud.physics.is_some(),
            "a body whose own rows command 5 px/s carries that gait: ({},{})",
            cloud.pos.left,
            cloud.pos.top
        );
        assert!(
            cloud.bounds.is_some(),
            "with the patrol box its record authored, which is what the load already asked for"
        );
    }
}

/// The birds of RAN.01's `ptaki.des` sit under generated `GEN_RAN`
/// group blocks; each block authors one patrol strip (`x_start=`/
/// `x_end=`) before its entry line, and that strip IS the member's
/// bounds (the RAN.01 census answer 4, `objects::parse_placements`).
/// Measured from the record: two blocks run 0..12250, three run
/// 16200..28600; the vulture below the last block authored no box and
/// gets none from this reading.
#[test]
fn a_generated_group_s_patrol_arrives_with_its_member() {
    let Some((manifest, _dir)) = cooked("RAN.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let birds: Vec<_> = manifest.objects.iter().filter(|placed| placed.kind.eq_ignore_ascii_case("GPTAK_RA")).collect();
    assert_eq!(birds.len(), 5, "ptaki.des: five entries under five GEN_RAN blocks");
    let mut strips: Vec<[i32; 2]> =
        birds.iter().map(|bird| bird.bounds.expect("the strip its own group authored")).collect();
    strips.sort_unstable();
    assert_eq!(
        strips,
        [[0, 12250], [0, 12250], [16200, 28600], [16200, 28600], [16200, 28600]],
        "each member carries its own block's numbers, none carries another's"
    );
    let vulture = manifest
        .objects
        .iter()
        .find(|placed| placed.kind.eq_ignore_ascii_case("SEP_RAN"))
        .expect("the vulture is placed");
    assert!(vulture.physics.is_some(), "its DANGER word answers its physics, as it always did");
    assert_eq!(vulture.bounds, None, "and it is the level's one animal whose record authors no box");
}

/// A level's `sufity=` file is its ceiling record, and the bundle
/// carries it like the `blokady=` walls (the RAN.01 census answers 4
/// and 5): `ran.suf` is `1` then `20,100,28800` — one span at y=100
/// over almost the whole world, the ride's roof. Six levels name
/// `none.des`, which is the record `0` — no ceiling — and carries no
/// warn.
#[test]
fn the_levels_ceiling_records_arrive_in_the_bundle() {
    let Some((manifest, _dir)) = cooked("RAN.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    assert_eq!(
        manifest.ceilings,
        vec![ll_cook::manifest::Ceiling { left: 20, top: 100, width: 28800 }],
        "ran.suf verbatim"
    );
    let Some((zaria, _dir)) = cooked("ZARIA.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    assert!(zaria.ceilings.is_empty(), "ZARIA.01 names none.des, and none.des is the record 0");
}

/// The fourth `lew=` field is the lion's own placement record (the RAN.01
/// census, answer 5): `lewran.des`, carried by the level's own `LEW.RAN`
/// leaf table, is `BAL_RAN,dummy,balon.mov,14520,210` — the balloon that
/// hangs there until he calls it, and his chain walks to it. ZARIA's
/// fourth fields carry only class definitions — `POCISK,kokos.ani,
/// kokos.mov,0,0` says what his throw IS — and those stay out of the
/// world, the same empty-slot reading the (0,0) law already gives a bird
/// record's unclaimed line.
#[test]
fn the_lions_own_record_places_his_balloon() {
    let Some((manifest, _dir)) = cooked("RAN.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let mount =
        manifest.objects.iter().find(|object| object.kind == "BAL_RAN").expect("the lion's own balloon is placed");
    assert!(mount.lions_own, "and the bundle says HIS record placed it — the engine asks who, not what shape");
    assert_eq!((mount.pos.left, mount.pos.top), (14520, 210), "lewran.des verbatim");
    assert_eq!(mount.plane, Some(2), "it rides the plane the level gives its own balloons");
    assert!(!mount.anims.is_empty(), "and it is baked like any other placement — `balon.mov` is a still balloon");
    // …and the ride's OWN states carry the `F`/`T`/`G` their headers
    // command: the ride will run by the record, not by an invented gait
    // (`FORMAT_VERSION` 43, the RAN.01 census answer 5).
    let ride = |state: &str| manifest.animations.iter().find(|tl| tl.state == state).expect("the ride state is baked");
    let up = ride("A_UP_WUL");
    assert_eq!(
        up.physics.map(|p| (p.accel, p.cap)),
        Some(([0.0, 1000.0], [11.0, 90.0])),
        "`F=0,1000 T=11,90` verbatim"
    );
    let fly = ride("A_FLY_WUL");
    assert_eq!(fly.physics.map(|p| (p.cap, p.gravity)), Some(([90.0, 90.0], [0.0, 0.0])), "`T=90,90 G=0,0` verbatim");
    let Some((zaria, _dir)) = cooked("ZARIA.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    assert!(
        !zaria.objects.iter().any(|object| object.pos.left == 0 && object.pos.top == 0),
        "ZARIA's lion record places nothing: its lines are his equipment's classes, not world objects"
    );
}

/// `JUNCTION` — the hub between levels, which is not a level — is the
/// record that writes `belka=none` and `sample=none`: the authored word
/// for "this level draws no belt" and "this level has no sounds", the
/// `animacje=`/`zwierzaki=` cells. Reading either as a record name had
/// the cook say a not-found warn about a thing the record says the hub
/// does not have — "none: belt not found in either ETAPY tree", and,
/// until 2026-12-03, "sample list none not found for JUNCTION". The
/// hub's records are carried here, so this pin needs no disc.
#[test]
fn the_hub_writes_no_belt_no_sounds_and_cooks_without_them() {
    let Some((manifest, _dir)) = cooked("JUNCTION") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    assert!(manifest.hud.is_empty(), "a level that says it has no belt gets no belt");
    assert!(manifest.sounds.is_empty(), "a level that says it has no sounds gets none");
    assert_eq!(manifest.level.name, "JUNCTION", "and the hub cooks under its own authored name");
}

/// The CD also carries animation cells that declare no shape at all: the
/// `ANIBACK` cells named by the `dymy.des`/`wulkany.des` lists of
/// SADES.06 and RAN.01 are `EDGE####.SEQ` elements with zero shape
/// rows. Such a cell has no canvas to bake, so it is an art hole and the
/// state naming it is passed over the way every other art hole is — it
/// is NOT a reason to stop cooking, which is what it was until
/// 2026-12-03: the foot-line search of a zero-height frame subtracted
/// and panicked. What every sheet that DOES reach the manifest owes is
/// pinned here too: it decodes, at the size the manifest states.
#[test]
fn an_animation_cell_that_declares_no_shape_is_an_art_hole() {
    let Some((manifest, dir)) = cooked("SADES.06") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    assert!(!manifest.sheets.is_empty(), "SADES.06 has real art to bake");
    assert!(
        manifest.sheets.iter().all(|sheet| sheet.size.width > 0 && sheet.size.height > 0 && !sheet.frames.is_empty()),
        "no canvas of no shape reaches a manifest"
    );
    for sheet in &manifest.sheets {
        let img = image::open(dir.join(&sheet.png))
            .unwrap_or_else(|cause| panic!("{}: the sheet the manifest names decodes: {cause}", sheet.name));
        assert_eq!(
            (img.width(), img.height()),
            (sheet.size.width, sheet.size.height),
            "{}: the size the manifest states is the picture's size",
            sheet.name
        );
    }
}

/// Every level's own block carries the game's interface art — `PAUZA` (the
/// pause word, thirty frames of it), `TAK`/`NIE`, `POWROT`, `NEXT`/`PREV`,
/// `MOUSE`, the `POMOC##` help words, the `ANIM0x` frames and the
/// `BACK.PCX` island — and no descriptor, script or placement list ever
/// asks for one of them by name. The original keeps a copy inside every
/// level rather than in a shared archive, so a level's bundle carries its
/// own. The user asked for exactly this on 2026-12-03 ("cook EVERY asset
/// in game, used and non used"); the level's own `.MNU` records then
/// claimed the lot, so the split says where each picture stands (asked
/// 2026-12-03: "unclaimed now seems be misleading name for dir"): the
/// screen-named art under `screens/`, and `unclaimed` holds only the
/// art NO record names. What the pass owes is pinned here: the art is
/// carried, the art a record DOES reach by is never doubled under a
/// second name, and every picture a manifest names decodes at the size
/// it states.
#[test]
fn the_level_carries_the_interface_art_its_own_block_repeats() {
    let Some((manifest, dir)) = cooked("ZARIA.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let screen_named: std::collections::BTreeSet<&str> =
        manifest.screens_art.iter().map(|sheet| sheet.name.as_str()).collect();
    for asked in ["pauza", "tak", "nie", "powrot", "next", "prev", "mouse", "back", "anim00", "pomoc00"] {
        assert!(
            screen_named.contains(asked),
            "the level's screens name {asked}, so the bundle carries it under screens_art"
        );
        assert!(
            manifest.unclaimed.iter().all(|sheet| sheet.name != asked),
            "{asked} is claimed by the screens — it stands in screens/, not in unclaimed/"
        );
    }
    let named: std::collections::BTreeSet<&str> = manifest
        .sheets
        .iter()
        .map(|sheet| sheet.name.as_str())
        .chain(manifest.layers.iter().map(|layer| layer.name.as_str()))
        .collect();
    for sheet in manifest.screens_art.iter().chain(&manifest.unclaimed) {
        assert!(!named.contains(sheet.name.as_str()), "{} stands once in the bundle, not twice", sheet.name);
        let img = image::open(dir.join(&sheet.png))
            .unwrap_or_else(|cause| panic!("{}: the sheet the manifest names decodes: {cause}", sheet.name));
        assert_eq!(
            (img.width(), img.height()),
            (sheet.size.width, sheet.size.height),
            "{}: the size the manifest states is the picture's size",
            sheet.name
        );
    }
}

/// Every level block also carries the game's interface *screens* — not
/// pictures: `.MNU` records, which say what a screen shows and which key
/// answers it (`PAUZA.MNU` is `anime=0,0,pauza.seq,2`; `DOMENU.MNU` is a
/// `powrot.seq` plate with `tak`/`nie` buttons on `T`/`N`/Esc; `POMOC1…3`
/// are the level's own help pages, naming the `POMOC##` words, the
/// `ANIM0x` frames and the `NEXT`/`PREV` arrows). Nothing here reads the
/// screen yet — `ll_game`'s menu layout was measured from the pictures
/// instead (docs/provenance.md §The game's own screens) — but the picture
/// half of that debt is exact and belongs pinned: a level's bundle carries
/// every picture its own screens name, whoever named it. Measured the same
/// way over all thirteen blocks on 2026-12-03: every one of them holds;
/// the pin stands for the shipped level.
#[test]
fn the_level_carries_every_picture_its_own_screens_name() {
    let Some((manifest, _)) = cooked("ZARIA.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let bytes = std::fs::read(carried("data/original/hd/ETAPY")).expect("the HD twin is carried here");
    let hd = ll_format::llrs::Container::parse(&bytes).expect("the HD twin parses");
    let block = hd.find("ZARIA.01").and_then(|slot| hd.block(slot).ok()).expect("the level's block");
    let screens: Vec<String> = block
        .iter()
        .filter(|listed| {
            listed.id != 2
                && listed.name.as_deref().is_some_and(|record_name| record_name.to_ascii_lowercase().ends_with(".mnu"))
        })
        .map(|listed| String::from_utf8_lossy(hd.payload(listed).expect("the record's bytes")).into_owned())
        .collect();
    assert!(!screens.is_empty(), "the level's own block carries its interface screens");
    let has: std::collections::BTreeSet<&str> = manifest
        .screens_art
        .iter()
        .map(|sheet| sheet.name.as_str())
        .chain(manifest.unclaimed.iter().map(|sheet| sheet.name.as_str()))
        .chain(manifest.sheets.iter().map(|sheet| sheet.name.as_str()))
        .chain(manifest.layers.iter().map(|layer| layer.name.as_str()))
        .collect();
    let mut asked = 0;
    for screen in &screens {
        for line in screen.lines() {
            let Some(fields) = line.split_once('=').map(|(_, value)| value) else { continue };
            for field in fields.split(',') {
                let field = field.trim().to_ascii_lowercase();
                let Some(stem) = ["pcx", "pcm", "seq"]
                    .iter()
                    .find(|ext| field.ends_with(&format!(".{ext}")))
                    .and_then(|_| field.rsplit_once('.'))
                    .map(|(stem, _)| stem)
                else {
                    continue;
                };
                asked += 1;
                assert!(has.contains(stem), "the screen {line:?} names {stem}; the bundle carries it");
                assert!(
                    manifest.unclaimed.iter().all(|sheet| sheet.name != stem),
                    "the screen {line:?} CLAIMS {stem} — the cook sorts it into screens/, not unclaimed/"
                );
            }
        }
    }
    assert!(asked >= 20, "the screens ask for their art by name ({asked} asks seen)");
}

/// And the record half of the same debt: the `.MNU` screens ride the
/// bundle's manifest line for line, in the container's own order
/// (`screens_def::bake`, `ll_format::mnu`). ZARIA.01's block writes four —
/// two help pages, the pause plate, the back-to-menu ask — and the pause
/// plate is worth pinning whole: its `anime` names `pauza.seq` at a pace
/// of 2 and `key=0,1` is the engine's own "any key continues" answer.
/// Nothing reads the section yet (step 4 of the roadmap does); carrying
/// it is what the cook does with everything the records hold.
#[test]
fn the_screens_the_level_defines_ride_its_manifest() {
    let Some(manifest) = zaria() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let names: Vec<&str> = manifest.screens.iter().map(|sheet| sheet.name.as_str()).collect();
    assert_eq!(names, ["pomoc1", "pomoc2", "pauza", "domenu"], "the block's own four screens, in its own order");
    let pauza = manifest.screens.iter().find(|sheet| sheet.name == "pauza").expect("the pause plate is one of them");
    use ll_cook::manifest::ScreenEntry;
    assert_eq!(
        pauza.entries,
        [
            ScreenEntry {
                kind: "anime".into(),
                value: None,
                left: 0,
                top: 0,
                file: Some("pauza.seq".into()),
                arg: Some(2)
            },
            ScreenEntry { kind: "key".into(), value: None, left: 0, top: 1, file: None, arg: None },
        ],
        "the pause plate, exactly as PAUZA.MNU writes it"
    );
    let ask =
        manifest.screens.iter().find(|sheet| sheet.name == "domenu").expect("the back-to-menu ask is one of them");
    let plate = ask.entries.iter().find(|cause| cause.kind == "static").expect("a plate stands behind the ask");
    assert_eq!(plate.file.as_deref(), Some("powrot.seq"), "and it is the record's own plate");
}
/// THE BAKE SAYS WHERE THE ART IS INSIDE THE CANVAS IT WAS GIVEN. A
/// `.SEQ` element declares a canvas and draws on part of it, and the
/// two are not the same thing: RAN.01's flock carries the same red bird
/// two ways — `gptak_ra_uj01` baked cell-by-cell around the creature,
/// `gptak_ra_nowy01` baked as 25 full 200×151 element canvases with a
/// 45×30 bird painted inside each — and nothing in the manifest said so.
/// The game stands its actors on the picture it is told is there, so it
/// gave the second member a body four times the size of the bird and
/// hung that bird off the body: the break the user pointed at
/// ("animation of red bird is broken ([gptak_ra_nowy01.png] probably
/// that", 2026-12-10). The mask exists only in the bake, so the bake is
/// the one place this can be written down (`FrameInk`; the law the game
/// reads it under: `docs/engine-conventions.md`, "A body is its ink, not
/// its canvas"). The PNG this test's sheet is drawn into is byte-for-byte
/// what it was: the ink is a reading, never a re-crop.
#[test]
fn the_bake_carries_the_art_inside_a_frame_s_canvas() {
    let Some((manifest, _)) = cooked("RAN.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let sheet = |name: &str| {
        manifest
            .sheets
            .iter()
            .find(|listed| listed.name == name)
            .unwrap_or_else(|| panic!("{name} is baked"))
            .frames
            .clone()
    };
    let canvas = sheet("gptak_ra_nowy01");
    let rest = canvas.get(3).expect("the flight state's rest frame");
    assert_eq!((rest.width, rest.height), (200, 151), "the element's whole canvas");
    let ink = rest.ink.expect("the bake walked its own pixels");
    assert_eq!(
        (ink.left, ink.top, ink.width, ink.height),
        (144, 48, 45, 30),
        "and the bird it paints, where the artist put it"
    );
    assert!(
        canvas.iter().all(|frame| frame.ink.is_some()),
        "every frame that paints answers its ink — a per-frame reading, not a per-sheet guess"
    );

    // A frame baked around its creature answers its own cell, to the
    // pixel: nothing about the animals this game has always stood on
    // their art moves.
    let tight = sheet("gptak_ra_uj01");
    for frame in tight.iter().take(6) {
        let ink = frame.ink.expect("a frame that paints answers its ink");
        assert!(
            ink.left <= 1
                && ink.top <= 1
                && ink.width.abs_diff(frame.width) <= 2
                && ink.height.abs_diff(frame.height) <= 2,
            "{}×{} painted {}×{} at ({},{})",
            frame.width,
            frame.height,
            ink.width,
            ink.height,
            ink.left,
            ink.top
        );
    }

    // A frame that declares a canvas and paints NOTHING keeps no ink: its
    // geometry is real and nothing may claim a smaller one — the same
    // reading the bake already refuses for the ropes of ENA2 and the light
    // holders of KADMAR2. RAN.01 carries such frames in its own art: the
    // plume's first frame and its lightning's.
    for name in ["dngani_niet1", "pior_ran_piorun1"] {
        let frames = sheet(name);
        let blank = frames.iter().filter(|frame| frame.width > 0 && frame.height > 0 && frame.ink.is_none()).count();
        assert!(blank >= 1, "{name} paints nothing on at least one of its frames and says so");
    }
}
