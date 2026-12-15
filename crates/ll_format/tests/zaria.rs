#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! End-to-end parser tests against the REAL shipped assets: the CD's own
//! containers, the level's text records, and slices of the containers
//! committed here as fixtures. Which of those an input comes from is
//! `common`'s one rule (§Input roots in docs/testing-and-harness.md):
//! the text records are carried (`data/original/`), so their pins never
//! go quiet; a few records are carried as **fixture slices**
//! (`tests/fixtures/`, each one recorded with its container, offset,
//! length and SHA-256), so the format contracts they prove run
//! everywhere; and what is only provable against a whole container — the
//! index of `ETAPY`, a 2240×700 layer, the archive's 269 effects — asks
//! for the local copy or the disc and says out loud when neither is
//! here. The originals' provenance, with hashes, is docs/provenance.md.
//! These pins are the contract the cooker and engine rely on.

mod common;

use common::{carried, disc_file, fixture, input};
use ll_format::{des, llrs, mov, pcm, pcx, seq, wav};

/// The CD's containers, resolved by the harness's one order: this
/// repository's copy, the disc named by `$LL_CD`, then an announced
/// skip. They are large originals; when they are not here, the reason
/// is said and the pin is visibly not run.
fn load_container(name: &str) -> Option<llrs::Container<'static>> {
    let path = input(&format!("data/{name}"), &format!("LEO/{name}"))?;
    // Leak the bytes so the borrowed Container can outlive the loader.
    let bytes = std::fs::read(&path).unwrap().leak();
    Some(llrs::Container::parse(bytes).unwrap())
}

/// The HD install's text layer — the level's `.DES`, `.PLT`, `.PAL` and
/// `.MOV` records — from the copy this repository carries. No fallback:
/// those bytes are tracked, and `ll-cook extract` and the shipped
/// containers say where they came from.
fn hd_container(which: &str) -> llrs::Container<'static> {
    let bytes = std::fs::read(carried(&format!("data/original/hd/{which}"))).unwrap().leak();
    llrs::Container::parse(bytes).unwrap()
}

#[test]
fn etapy_container_lists_zaria01_stage_block() {
    let Some(container) = load_container("ETAPY") else { return };
    assert_eq!(container.actual(), 14);
    let zaria = container.find("ZARIA.01").expect("ZARIA.01 block");
    assert_eq!(zaria.id, 2);
    assert_eq!(zaria.size, 0x1450);
    let records = container.block(zaria).unwrap();
    let named: Vec<String> =
        records.iter().filter(|record| record.id == 1).filter_map(|record| record.name.clone()).collect();
    assert_eq!(named.len(), 33);
    assert!(named.iter().any(|name| name == "PLAN1.PCM"));
    assert!(named.iter().any(|name| name == "PLAN3.PCX"));
}

#[test]
fn zaria_plan1_pcm_layer_is_the_2240x700_world() {
    let Some(container) = load_container("ETAPY") else { return };
    let block = container.find("ZARIA.01").unwrap();
    let record = container.block_find(block, "PLAN1.PCM").unwrap().unwrap();
    let layer = pcm::PcmLayer::decode(container.payload(&record).unwrap()).unwrap();
    assert_eq!(layer.width, 2240);
    assert_eq!(layer.height, 700);
    assert_eq!(layer.tile_height, 16);
    let painted = layer.painted.iter().filter(|&&pixel| pixel != 0).count();
    assert!(painted > 100_000, "layer should carry substantial art, got {painted}");
}

#[test]
fn zaria_plan3_pcx_backdrop_decodes() {
    let Some(container) = load_container("ETAPY") else { return };
    let block = container.find("ZARIA.01").unwrap();
    let record = container.block_find(block, "PLAN3.PCX").unwrap().unwrap();
    let image = pcx::PcxImage::decode(container.payload(&record).unwrap()).unwrap();
    assert_eq!(image.width, 960);
    assert_eq!(image.height, 475);
    assert_eq!(image.indices.len(), 960 * 475);
}

/// The lion's walk cycle, from a fixture slice of `ANIMACJE` — the
/// record at the offset `tests/fixtures/FIXTURES.ron` names, re-checked
/// against the container by `ll_cook`'s `fixtures_are_slices` whenever a
/// copy of the game is on disk. So this contract is pinned on any
/// machine. What the fixture does NOT claim is the container's index:
/// that `ZARIA.01` holds a `LEW.ZAR` leaf of 27 records is a different
/// fact, and it stays a disc pin in
/// `every_seq_in_the_lion_leaf_parses_and_consumes_exactly`.
#[test]
fn animacje_zaria_lion_walk_frames() {
    let bytes = fixture("animacje/lew-zar/walk.seq");
    let blob = seq::SeqBlob::parse(&bytes).unwrap();
    assert_eq!(blob.frames().len(), 12);
    let first_frame = &blob.frames()[0];
    assert_eq!(first_frame.width, 66);
    assert_eq!(first_frame.anchor, Some([44, 31])); // anchor = feet, y constant across the cycle
    for frame in blob.frames() {
        assert_eq!(frame.anchor.map(|anchor| anchor[1]), Some(31), "walk anchors keep the foot line");
    }
    let raster = blob.render(first_frame).unwrap();
    let covered = raster.mask.iter().filter(|&&mask_value| mask_value != 0).count();
    assert!(covered > 500, "walk frame 0 rasterizes to {covered} px");
}

/// The player's `I.SEQ` selects the D9b8 row dialect — the alternate
/// codec — from its own frame headers. Fixture-backed, for the same
/// reason and with the same limits as the walk pin above.
#[test]
fn lion_idle_seq_uses_the_alternate_row_codec() {
    let bytes = fixture("animacje/lew-zar/i.seq");
    let blob = seq::SeqBlob::parse(&bytes).unwrap();
    assert!(
        blob.frames().iter().any(|frame| frame.codec == seq::RowCodec::D9b8),
        "player I.SEQ frames must select the D9b8 dialect"
    );
    // Every frame still rasterizes through that dialect.
    for frame in blob.frames() {
        blob.render(frame).unwrap();
    }
}

/// The other half of the same fact, from the leaf beside it: the idle
/// cycle is plain `Dc80` throughout, so the two dialects are a split
/// inside one leaf and not a property of "the lion's art". Pinned from a
/// fixture slice like the walk and `I.SEQ` pins, which is the point of
/// the fixtures: this is checked on any machine.
#[test]
fn lion_idle_seq_uses_the_plain_row_dialect() {
    let bytes = fixture("animacje/lew-zar/idle.seq");
    let blob = seq::SeqBlob::parse(&bytes).unwrap();
    let frames = blob.frames();
    assert_eq!(frames.len(), 9);
    assert_eq!((frames[0].width, frames[0].shape_rows), (40, 58));
    assert_eq!(frames[0].anchor, Some([23, 29]), "the idle anchor sits at the frame's middle");
    // And its foot line is NOT a constant, which is the opposite of the
    // walk cycle above (whose y stays at 31 for all 12 frames). Two
    // cycles of the same character disagree about this, so no renderer
    // may assume either: the anchor has to come from the record.
    let feet: Vec<i32> = frames.iter().filter_map(|frame| frame.anchor.map(|anchor| anchor[1])).collect();
    assert_eq!(feet.len(), 9, "every idle frame carries an anchor");
    assert!(feet.iter().collect::<std::collections::HashSet<_>>().len() > 1, "idle feet: {feet:?}");
    assert!(
        frames.iter().all(|frame| frame.codec == seq::RowCodec::Dc80),
        "IDLE.SEQ is the default dialect: {:?}",
        frames.iter().map(|frame| frame.codec).collect::<Vec<_>>()
    );
    for frame in frames {
        blob.render(frame).unwrap();
    }
}

#[test]
fn every_seq_in_the_lion_leaf_parses_and_consumes_exactly() {
    let Some(container) = load_container("ANIMACJE") else { return };
    let zaria = container.find("ZARIA.01").unwrap();
    let leaf = container.block_find(zaria, "LEW.ZAR").unwrap().unwrap();
    let leaf_records = container.block(&leaf).unwrap();
    assert_eq!(leaf_records.iter().filter(|record| record.id == 1).count(), 27);
    for record in container.block(&leaf).unwrap() {
        if record.id == 1 && record.name.as_deref().is_some_and(|name| name.ends_with(".SEQ")) {
            let blob = seq::SeqBlob::parse(container.payload(&record).unwrap())
                .unwrap_or_else(|error| panic!("{}: {error}", record.name.unwrap()));
            assert!(!blob.frames().is_empty());
        }
    }
}

// --- text grammars: embedded samples verified against the shipped form ----

#[test]
fn plt_ground_parses_and_answers_queries() {
    let text = "2\n1 -50,680!408,684;\n2 624,673!706,681!736,694;\n";
    let doc = ll_format::plt::parse(text).unwrap();
    assert_eq!(doc.polylines.len(), 2);
    assert_eq!(doc.polylines[0].points.len(), 2);
    // integer-interpolated surface: 680 + 4*150/458 = 681
    assert_eq!(ll_format::plt::surface_at(&doc, 100, 681, 10), Some(681));
    assert_eq!(ll_format::plt::first_below(&doc, 100, 400), Some(681));
    assert_eq!(ll_format::plt::surface_at(&doc, 500, 681, 10), None);
}

#[test]
fn mov_script_grammar() {
    let text = r#"
A_WALK
A_TURN

[A_WALK]
control=BY_X|FRAME_REV|CHECK_ALL|CH_DIR
F=100,0
T=20,5
G=30,350
A_DOSTAL(1)=AC_ENEMY_ATC
A_JUMP(1)=K_JUMP
seq=walk
1,300
2,100,F 0,350,smpauto
7,0,WAIT AC_DUP
s idle 1,300,GEN K_GEN1
"#;
    let script = mov::parse(text).unwrap();
    assert_eq!(script.declared, vec!["A_WALK", "A_TURN"]);
    let walk = &script.states["A_WALK"];
    assert_eq!(walk.seq.as_deref(), Some("walk"));
    assert_eq!(walk.f, Some([100, 0]));
    assert_eq!(walk.transitions.len(), 2);
    assert_eq!(walk.transitions[0], ("A_DOSTAL".into(), Some("1".into()), "AC_ENEMY_ATC".into()));
    assert_eq!(walk.frames.len(), 4);
    assert_eq!(walk.frames[0].frame_index_1based, 1);
    assert_eq!(walk.frames[0].duration_ms, 300);
    assert_eq!(walk.frames[1].directives, vec!["F 0", "350", "smpauto"]);
    assert_eq!(walk.frames[3].art_stem.as_deref(), Some("idle"));
    assert!(script.ignored.is_empty());
}

#[test]
fn negative_frame_numbers_mirror_and_state_order_is_document_order() {
    // PR-49/FUN_00051660: the frame number is 1-based; a negative sign
    // means the SAME frame drawn mirrored (|n|-1). States must also be
    // enumerable in document order — a creature's first state is its
    // rest pose (LICHA3.MOV lists A_RUN before A_ATAK), and picking the
    // alphabetically-first one shows creatures mid-attack instead.
    let text = "\
A_RUN

[A_RUN]
seq=move
-1,4
-2,4
0,10
";
    let script = mov::parse(text).unwrap();
    let run = &script.states["A_RUN"];
    assert_eq!(run.frames.len(), 3);
    assert_eq!(run.frames[0].frame_index_1based, 1);
    assert!(run.frames[0].mirrored);
    assert_eq!(run.frames[2].frame_index_1based, 0); // 0 = draw nothing
    assert!(!run.frames[2].mirrored);
    assert!(script.ignored.is_empty());
}

#[test]
fn level_des_and_placement_files() {
    let descriptor = des::LevelDes::parse("dir=zaria.01\npozycja=50,640\ntlo=plan3.pcx,plan2.pcm,plan1.pcm\n").unwrap();
    assert_eq!(descriptor.get("pozycja"), Some("50,640"));
    assert_eq!(descriptor.get("missing"), None);

    let placement = des::parse_placement(
        "3\nRYBA,dummy,ryba1.mov,1090,680\ndamage=20\nPICT,plan4.seq,70,480\n\
         POCISK,jajo.ani,jajo.mov,0,0\n",
    )
    .unwrap();
    assert_eq!(placement.entries.len(), 3);
    assert_eq!(placement.entries[0].class, "RYBA");
    assert_eq!(placement.entries[0].props, vec![("damage".into(), "20".into())]);
    assert_eq!(placement.entries[1].left, 70);
    assert!(placement.entries[2].is_child_of_previous);
}

// --- the level's text records: read from the copy this repository carries ---

/// One level descriptor, as `ll-cook extract` wrote it: the original
/// container's own record bytes, one file each, named by the record's
/// own key (which is also the chapter's film name).
fn descriptor(name: &str) -> des::LevelDes {
    let bytes = std::fs::read(carried(&format!("data/original/des/{name}"))).unwrap();
    des::LevelDes::parse(&String::from_utf8_lossy(&bytes)).unwrap()
}

#[test]
fn zaria1_level_descriptor_from_the_carried_record() {
    let descriptor = descriptor("ZARIA1.DES");
    // The record as authored, CRLF and all: `.gitattributes` keeps git
    // from normalizing these blobs, and a checkout that rewrote them
    // would be cooking different bytes (the same law `extract`'s
    // byte-for-byte write and the manifest's SHA-256s hold).
    let bytes = std::fs::read(carried("data/original/des/ZARIA1.DES")).unwrap();
    assert!(bytes.windows(2).any(|pair| pair == b"\r\n"), "the checkout rewrote the record's line endings");
    assert_eq!(descriptor.get("dir"), Some("zaria.01"));
    assert_eq!(descriptor.get("pozycja"), Some("50,640"));
    assert_eq!(descriptor.get("main_back"), Some("2"));
    assert_eq!(descriptor.get("platformy"), Some("zaria_a.plt"));
    assert_eq!(descriptor.get("paleta"), Some("zar.pal"));
    assert_eq!(descriptor.get("belka"), Some("belka.des"), "the interface belt is named");
    // The level's own sound wiring, both of it: the track it plays and
    // the event list its sounds are indexed by.
    assert_eq!(descriptor.get("muzyka"), Some("zaria.mod"), "the level's music");
    assert_eq!(descriptor.get("sample"), Some("sample.des"), "the level's sound list");
}

/// What `--reference` is for, as a test: the record this repository
/// carries is the record the original container holds, byte for byte —
/// provenance checked against real media, not asserted. Only a disc can
/// answer that, so its absence is said, never passed over.
#[test]
fn the_carried_descriptor_is_the_record_leveldes_holds() {
    let Some(leveldes) = disc_file("LEO/LEVELDES") else { return };
    let bytes = std::fs::read(&leveldes).unwrap();
    let container = llrs::Container::parse(&bytes).unwrap();
    let record = container.find("ZARIA1.DES").unwrap();
    let here = std::fs::read(carried("data/original/des/ZARIA1.DES")).unwrap();
    assert_eq!(
        container.payload(record).unwrap(),
        here.as_slice(),
        "the carried record is not a copy of the original's — it is its bytes"
    );
}

/// The `SOUND` archive, end to end: 269 of its records are plain
/// RIFF/WAVE and every one of them parses. The census of what the
/// shipped sound bank actually IS lives here as a test, because the
/// engine's audio path is written against exactly those numbers —
/// mono, 8-bit unsigned, at a rate the level overrides.
#[test]
fn sound_archive_is_269_wavs_all_of_them_mono_pcm() {
    let Some(container) = load_container("SOUND") else { return };
    let wavs: Vec<&llrs::Slot> = container
        .slots()
        .iter()
        .filter(|slot| slot.id == 1 && slot.name.as_deref().is_some_and(|name| name.ends_with(".WAV")))
        .collect();
    assert_eq!(wavs.len(), 269, "the other 22 records are .MOD tracks");
    let mut rates = std::collections::BTreeMap::new();
    let mut widths = std::collections::BTreeMap::new();
    for slot in &wavs {
        let name = slot.name.clone().unwrap_or_default();
        let wave = wav::Wave::parse(container.payload(slot).unwrap()).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(wave.format.format, wav::PCM_INT, "{name} is not plain PCM");
        assert_eq!(wave.format.channels, 1, "{name} is not mono");
        assert!(!wave.data.is_empty(), "{name} has no samples");
        *rates.entry(wave.format.rate).or_insert(0) += 1;
        *widths.entry(wave.format.bits).or_insert(0) += 1;
    }
    assert_eq!(rates[&16_000], 114, "the most common rate");
    assert_eq!(rates[&11_025], 56);
    assert_eq!(rates[&16_726], 61);
    assert_eq!(widths[&8], 262, "8-bit unsigned is the shipped width");
    assert_eq!(widths[&16], 7);
    // Exactly one file in the bank is recorded at 16 400 Hz — and 16 400
    // is the rate EVERY level's sample list asks for. The bank was
    // recorded to match the list; the list is not a guess.
    assert_eq!(rates[&16_400], 1, "one file is at the authored playback rate");
    // TWO files write a trailing LIST chunk with a nonsense length (GB in
    // a kB file). Named here so the parser's clamping stays a known
    // decision about real data, not a quiet one.
    for bad in ["OGIEN1.WAV", "K2KROK1.WAV"] {
        let wave = wav::Wave::parse(container.payload(container.find(bad).unwrap()).unwrap())
            .unwrap_or_else(|error| panic!("{bad} must still read: {error}"));
        assert!(!wave.data.is_empty(), "{bad} loses its samples to its own trailer");
    }
    // The one thing about this format a reader gets wrong: 8-bit WAV is
    // UNSIGNED, so silence is 0x80, not 0. Measured over the whole bank:
    // every file's samples sit centred on 0x80, which is what unsigned
    // encoding looks like; a signed reading would hear a click on every
    // one of them.
    let (mut near_80, mut near_00) = (0usize, 0usize);
    for slot in &wavs {
        let wave = wav::Wave::parse(container.payload(slot).unwrap()).unwrap();
        if wave.format.bits != 8 {
            continue;
        }
        let mean = wave.data.iter().map(|&byte| byte as usize).sum::<usize>() / wave.data.len();
        if (mean as i64 - 128).abs() < mean as i64 {
            near_80 += 1;
        } else {
            near_00 += 1;
        }
    }
    assert_eq!((near_80, near_00), (262, 0), "the bank is unsigned 8-bit, centred on 0x80");
}

/// The level's `sample.des`: the event list every authored `sample=N`
/// indexes into, and the file behind each entry. ZARIA.01's 27 names
/// are the game's own verbs — sword, jump, metal (the boulder), the
/// catapult, landing, the SEP, ladder, throw, pickaxe, coconut, wind,
/// hurt, the lizard, the balloon, the spider, the crown, the box, the
/// waterfall — which is why this list, not a guess, decides what the
/// engine plays.
#[test]
fn zaria01_names_its_own_sound_list_and_every_file_in_it_exists() {
    let container = hd_container("ETAPY");
    let zaria = container.find("ZARIA.01").unwrap();
    let record = container.block_find(zaria, "SAMPLE.DES").unwrap().unwrap();
    let text = std::str::from_utf8(container.payload(&record).unwrap()).unwrap();
    let rows: Vec<Vec<String>> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.split(',').map(str::to_owned).collect())
        .collect();
    assert_eq!(rows.len(), 27);
    assert_eq!(rows[0][0], "miecz.wav", "index 0 is the sword");
    assert_eq!((rows[1][0].as_str(), rows[1][1].as_str()), ("jump.wav", "16400"));
    assert_eq!(rows[18][0], "korona.wav", "the crown's authored sample=18");
    assert_eq!(rows[19][0], "surprise.wav", "the question-mark box's sample=19");
    assert_eq!(
        (rows[25][0].as_str(), rows[25][1].as_str()),
        ("lewzwody.wav", "13400"),
        "the one rate the level changes"
    );
    let Some(sounds) = load_container("SOUND") else { return };
    // Measured over all 27 rows (2026-12-01), not assumed: the rate the
    // level asks and the rate the file was recorded at are different
    // numbers in 26 of 27 cases and the same number in exactly one — the
    // pickaxe. That is the shape of the law: the list's number is what
    // the engine plays AT, whether or not the file happens to agree.
    let mut as_recorded = Vec::new();
    for row in &rows {
        let slot = sounds
            .find(&row[0].to_uppercase())
            .unwrap_or_else(|| panic!("{} is named by the level and missing from SOUND", row[0]));
        let wave = wav::Wave::parse(sounds.payload(slot).unwrap()).unwrap();
        let asked = row[1].parse::<u32>().unwrap();
        assert_eq!(asked, if row[0] == "lewzwody.wav" { 13_400 } else { 16_400 });
        if wave.format.rate == asked {
            as_recorded.push(row[0].clone());
        }
    }
    assert_eq!(
        as_recorded,
        vec!["kilof.wav".to_string()],
        "26 of the 27 were recorded at another rate than the level asks; the pickaxe was not"
    );
}

#[test]
fn belka_belt_describes_the_original_interface() {
    let container = hd_container("ETAPY");
    let zaria = container.find("ZARIA.01").unwrap();
    let record = container.block_find(zaria, "BELKA.DES").unwrap().unwrap();
    let text = std::str::from_utf8(container.payload(&record).unwrap()).unwrap();
    let belt = des::parse_hud(text).unwrap();
    assert!(belt.switches.is_empty(), "ZARIA.01's belt lays out, it asks for nothing");
    assert_eq!(belt.items.len(), 5, "face, lives digits, slot, count digits, fruit bowl");
    let at = |name: &str| belt.items.iter().find(|item| item.name == name).unwrap();
    assert_eq!((at("energia.seq").left, at("energia.seq").top), (3, 158));
    assert_eq!(at("energia.seq").frames_hint, Some(10), "the one count line in the belt");
    assert_eq!((at("cyfryd.seq").left, at("cyfryd.seq").top), (40, 173));
    assert_eq!((at("tools.seq").left, at("tools.seq").top), (285, 165));
    assert_eq!((at("cyfry_m.seq").left, at("cyfry_m.seq").top), (289, 168));
    assert_eq!((at("ikoko.seq").left, at("ikoko.seq").top), (285, 165));
}

/// ZARIA.02's belt carries a dialect ZARIA.01's never shows: a
/// `key=value` line before the layout — `crown=on`, a switch the
/// authored game asks its interface to hold (the belt places a
/// `crown.seq` at its own spot right after). The grammar reads
/// such lines as switches, said plainly, never as art and never
/// guessed past; the placements keep their law.
#[test]
fn a_belt_can_carry_the_authored_switches() {
    let container = hd_container("ETAPY");
    let zaria = container.find("ZARIA.02").unwrap();
    let record = container.block_find(zaria, "BELKA.DES").unwrap().unwrap();
    let text = std::str::from_utf8(container.payload(&record).unwrap()).unwrap();
    let belt = des::parse_hud(text).unwrap();
    assert_eq!(
        belt.switches,
        vec![("crown".to_string(), "on".to_string())],
        "the switch the authored belt names, kept as what it is"
    );
    assert_eq!(belt.items.len(), 6, "the same layout plus a crown counter at its own spot");
    let at = |name: &str| belt.items.iter().find(|item| item.name == name).unwrap();
    assert_eq!((at("energia.seq").left, at("energia.seq").top), (3, 165));
    assert_eq!(at("energia.seq").frames_hint, Some(10));
    assert_eq!((at("crown.seq").left, at("crown.seq").top), (85, 55));
}

#[test]
fn hd_animacje_holds_the_lion_mov_script() {
    let container = hd_container("ANIMACJE");
    let zaria = container.find("ZARIA.01").unwrap();
    let leaf = container.block_find(zaria, "LEW.ZAR").unwrap().unwrap();
    let record = container.block_find(&leaf, "LEW.MOV").unwrap().unwrap();
    let script = mov::parse(std::str::from_utf8(container.payload(&record).unwrap()).unwrap()).unwrap();
    let walk = &script.states["A_WALK"];
    assert_eq!(walk.seq.as_deref(), Some("walk"));
    assert!(!walk.frames.is_empty());
    assert!(script.states.contains_key("A_JUMP"));
}

/// The level's `muzyka=zaria.mod` is a real module, and the sample
/// count and FNV below are this repository's own pins for it. They
/// were cross-checked once — on 2026-11-30 — against an independent
/// player of the same format: a module reader reverse-engineered from
/// the original engine, whose own byte-exactness had been established
/// on a different song. The two agreed over the first 175 s of the
/// same render. The song is read from a fixture — the whole 177,836-byte
/// `ZARIA.MOD` record at offset 190370 of `SOUND`, recorded in
/// `tests/fixtures/FIXTURES.ron` — which makes this an unconditional pin:
/// the same bytes, the same bit-exact claim, on a machine with no copy of
/// the game. The frame count is one whole pass of the position table,
/// which is the loop: the renderer stops exactly where the song re-enters
/// a row it has already started.
#[test]
fn zaria_module_plays_bit_for_bit_like_the_shipped_player() {
    let bytes = fixture("sound/zaria.mod");
    let module = ll_format::modmusic::Module::parse(&bytes).unwrap();
    assert_eq!((module.channels, module.positions.len(), module.patterns), (4, 43, 25));
    assert_eq!(module.samples.iter().filter(|sample| !sample.data.is_empty()).count(), 18);

    let song = ll_format::modmusic::render(&module);
    let out = song.samples;
    assert_eq!(out.len() / 2, 8_016_498, "one pass of the table, to the frame");
    // ZARIA.MOD's table walks its 43 positions and wraps — its 29 `D`
    // breaks only move FORWARD between positions — so the whole pass
    // is the loop. (A song that returns mid-table with `B` gets its
    // intro kept out of the loop; pinned in the unit tests.)
    assert_eq!(song.loop_frame, 0, "the tune has no intro to skip on a repeat");

    // FNV-1a-64 over the interleaved sample words — the oracle's own,
    // including the exact seed its code carries (decimal, one digit
    // short of the textbook basis — that is what its numbers were made
    // with, and matching that number is the whole point here).
    let mut hash = 1_469_598_103_934_665_603u64;
    for sample_value in out.iter().take(175 * 44_100 * 2).map(|mixed| *mixed as u16) {
        hash ^= u64::from(sample_value);
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    assert_eq!(hash, 0x3217_dd91_8229_6463);
}
