//! The core characterizations of one whole cook. The suite's subject
//! groups — the state rows, the media, the belt, the placed records,
//! the screens and the hub — stand in their own binaries beside this
//! one (the split this file's size asked for, 2026-12-16,
//! docs/JOURNAL.md); every one of them reads the same inputs and
//! asks for the same cooked bundles through `common::cook_runs`.

mod common;

use common::cook_runs::{bake_laws, inputs};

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
