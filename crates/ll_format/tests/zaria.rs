//! End-to-end parser tests against the REAL shipped assets in `../../data`
//! (and, for the HD-install text records, the reference tree under
//! `LL_CD`, skipped when that tree is not present). These pins are the
//! contract the cooker and engine rely on.

use ll_format::{des, llrs, mov, pcx, pcm, seq};

fn data_dir() -> std::path::PathBuf {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    assert!(p.exists(), "game data dir missing: {p:?}");
    p.canonicalize().unwrap()
}

fn load_container(name: &str) -> llrs::Container<'static> {
    // Leak the bytes so the borrowed Container can outlive the loader.
    let bytes = std::fs::read(data_dir().join(name)).unwrap().leak();
    llrs::Container::parse(bytes).unwrap()
}

#[test]
fn etapy_container_lists_zaria01_stage_block() {
    let c = load_container("ETAPY");
    assert_eq!(c.actual(), 14);
    let zaria = c.find("ZARIA.01").expect("ZARIA.01 block");
    assert_eq!(zaria.id, 2);
    assert_eq!(zaria.size, 0x1450);
    let recs = c.block(zaria).unwrap();
    let named: Vec<String> = recs
        .iter()
        .filter(|r| r.id == 1)
        .filter_map(|r| r.name.clone())
        .collect();
    assert_eq!(named.len(), 33);
    assert!(named.iter().any(|n| n == "PLAN1.PCM"));
    assert!(named.iter().any(|n| n == "PLAN3.PCX"));
}

#[test]
fn zaria_plan1_pcm_layer_is_the_2240x700_world() {
    let c = load_container("ETAPY");
    let block = c.find("ZARIA.01").unwrap();
    let rec = c.block_find(block, "PLAN1.PCM").unwrap().unwrap();
    let layer = pcm::PcmLayer::decode(c.payload(&rec).unwrap()).unwrap();
    assert_eq!(layer.width, 2240);
    assert_eq!(layer.height, 700);
    assert_eq!(layer.tile_height, 16);
    let painted = layer.painted.iter().filter(|&&p| p != 0).count();
    assert!(painted > 100_000, "layer should carry substantial art, got {painted}");
}

#[test]
fn zaria_plan3_pcx_backdrop_decodes() {
    let c = load_container("ETAPY");
    let block = c.find("ZARIA.01").unwrap();
    let rec = c.block_find(block, "PLAN3.PCX").unwrap().unwrap();
    let img = pcx::PcxImage::decode(c.payload(&rec).unwrap()).unwrap();
    assert_eq!(img.width, 960);
    assert_eq!(img.height, 475);
    assert_eq!(img.indices.len(), 960 * 475);
}

#[test]
fn animacje_zaria_lion_walk_frames() {
    let c = load_container("ANIMACJE");
    let zaria = c.find("ZARIA.01").unwrap();
    let leaf = c.block_find(zaria, "LEW.ZAR").unwrap().unwrap();
    let leaf_recs = c.block(&leaf).unwrap();
    assert_eq!(leaf_recs.iter().filter(|r| r.id == 1).count(), 27);

    let walk = c.block_find(&leaf, "WALK.SEQ").unwrap().unwrap();
    let blob = seq::SeqBlob::parse(c.payload(&walk).unwrap()).unwrap();
    assert_eq!(blob.frames().len(), 12);
    let f0 = &blob.frames()[0];
    assert_eq!(f0.width, 66);
    assert_eq!(f0.anchor, Some([44, 31])); // anchor = feet, y constant across the cycle
    for f in blob.frames() {
        assert_eq!(f.anchor.map(|a| a[1]), Some(31), "walk anchors keep the foot line");
    }
    let raster = blob.render(f0).unwrap();
    let covered = raster.mask.iter().filter(|&&m| m != 0).count();
    assert!(covered > 500, "walk frame 0 rasterizes to {covered} px");
}

#[test]
fn lion_idle_seq_uses_the_alternate_row_codec() {
    let c = load_container("ANIMACJE");
    let zaria = c.find("ZARIA.01").unwrap();
    let leaf = c.block_find(zaria, "LEW.ZAR").unwrap().unwrap();
    let istate = c.block_find(&leaf, "I.SEQ").unwrap().unwrap();
    let blob = seq::SeqBlob::parse(c.payload(&istate).unwrap()).unwrap();
    assert!(
        blob.frames().iter().any(|f| f.codec == seq::RowCodec::D9b8),
        "player I.SEQ frames must select the D9b8 dialect"
    );
    // Every frame still rasterizes through that dialect.
    for f in blob.frames() {
        blob.render(f).unwrap();
    }
}

#[test]
fn every_seq_in_the_lion_leaf_parses_and_consumes_exactly() {
    let c = load_container("ANIMACJE");
    let zaria = c.find("ZARIA.01").unwrap();
    let leaf = c.block_find(zaria, "LEW.ZAR").unwrap().unwrap();
    for rec in c.block(&leaf).unwrap() {
        if rec.id == 1 && rec.name.as_deref().is_some_and(|n| n.ends_with(".SEQ")) {
            let blob = seq::SeqBlob::parse(c.payload(&rec).unwrap())
                .unwrap_or_else(|e| panic!("{}: {e}", rec.name.unwrap()));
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
    let m = mov::parse(text).unwrap();
    assert_eq!(m.declared, vec!["A_WALK", "A_TURN"]);
    let walk = &m.states["A_WALK"];
    assert_eq!(walk.seq.as_deref(), Some("walk"));
    assert_eq!(walk.f, Some([100, 0]));
    assert_eq!(walk.transitions.len(), 2);
    assert_eq!(walk.transitions[0], ("A_DOSTAL".into(), Some("1".into()), "AC_ENEMY_ATC".into()));
    assert_eq!(walk.frames.len(), 4);
    assert_eq!(walk.frames[0].frame_index_1based, 1);
    assert_eq!(walk.frames[0].duration_ms, 300);
    assert_eq!(walk.frames[1].directives, vec!["F 0", "350", "smpauto"]);
    assert_eq!(walk.frames[3].art_stem.as_deref(), Some("idle"));
    assert!(m.ignored.is_empty());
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
    let m = mov::parse(text).unwrap();
    let run = &m.states["A_RUN"];
    assert_eq!(run.frames.len(), 3);
    assert_eq!(run.frames[0].frame_index_1based, 1);
    assert!(run.frames[0].mirrored);
    assert_eq!(run.frames[2].frame_index_1based, 0); // 0 = draw nothing
    assert!(!run.frames[2].mirrored);
    assert!(m.ignored.is_empty());
}

#[test]
fn level_des_and_placement_files() {
    let d = des::LevelDes::parse("dir=zaria.01\npozycja=50,640\ntlo=plan3.pcx,plan2.pcm,plan1.pcm\n")
        .unwrap();
    assert_eq!(d.get("pozycja"), Some("50,640"));
    assert_eq!(d.get("missing"), None);

    let p = des::parse_placement(
        "3\nRYBA,dummy,ryba1.mov,1090,680\ndamage=20\nPICT,plan4.seq,70,480\n\
         POCISK,jajo.ani,jajo.mov,0,0\n",
    )
    .unwrap();
    assert_eq!(p.entries.len(), 3);
    assert_eq!(p.entries[0].class, "RYBA");
    assert_eq!(p.entries[0].props, vec![("damage".into(), "20".into())]);
    assert_eq!(p.entries[1].x, 70);
    assert!(p.entries[2].is_child_of_previous);
}

// --- reference-tree records (HD install / LEVELDES), skipped when absent ---

fn ref_tree() -> Option<std::path::PathBuf> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../LL_RECOMPILE/LL_CD");
    p.exists().then(|| p.canonicalize().unwrap())
}

#[test]
fn zaria1_level_descriptor_from_leveldes() {
    let Some(tree) = ref_tree() else { eprintln!("skip: reference tree absent"); return };
    let bytes = std::fs::read(tree.join("LEO/LEVELDES")).unwrap();
    let c = llrs::Container::parse(&bytes).unwrap();
    let rec = c.find("ZARIA1.DES").unwrap();
    let d = des::LevelDes::parse(std::str::from_utf8(c.payload(rec).unwrap()).unwrap()).unwrap();
    assert_eq!(d.get("dir"), Some("zaria.01"));
    assert_eq!(d.get("pozycja"), Some("50,640"));
    assert_eq!(d.get("main_back"), Some("2"));
    assert_eq!(d.get("platformy"), Some("zaria_a.plt"));
    assert_eq!(d.get("paleta"), Some("zar.pal"));
    assert_eq!(d.get("belka"), Some("belka.des"), "the interface belt is named");
}

#[test]
fn belka_belt_describes_the_original_interface() {
    let Some(tree) = ref_tree() else { eprintln!("skip: reference tree absent"); return };
    let bytes = std::fs::read(tree.join("LEO_HDD/ETAPY")).unwrap();
    let c = llrs::Container::parse(&bytes).unwrap();
    let zaria = c.find("ZARIA.01").unwrap();
    let rec = c.block_find(zaria, "BELKA.DES").unwrap().unwrap();
    let text = std::str::from_utf8(c.payload(&rec).unwrap()).unwrap();
    let items = des::parse_hud(text).unwrap();
    assert_eq!(items.len(), 5, "face, lives digits, slot, count digits, fruit bowl");
    let at = |name: &str| items.iter().find(|i| i.name == name).unwrap();
    assert_eq!((at("energia.seq").x, at("energia.seq").y), (3, 158));
    assert_eq!(at("energia.seq").frames_hint, Some(10), "the one count line in the belt");
    assert_eq!((at("cyfryd.seq").x, at("cyfryd.seq").y), (40, 173));
    assert_eq!((at("tools.seq").x, at("tools.seq").y), (285, 165));
    assert_eq!((at("cyfry_m.seq").x, at("cyfry_m.seq").y), (289, 168));
    assert_eq!((at("ikoko.seq").x, at("ikoko.seq").y), (285, 165));
}

#[test]
fn hd_animacje_holds_the_lion_mov_script() {
    let Some(tree) = ref_tree() else { eprintln!("skip: reference tree absent"); return };
    let bytes = std::fs::read(tree.join("LEO_HDD/ANIMACJE")).unwrap();
    let c = llrs::Container::parse(&bytes).unwrap();
    let zaria = c.find("ZARIA.01").unwrap();
    let leaf = c.block_find(zaria, "LEW.ZAR").unwrap().unwrap();
    let rec = c.block_find(&leaf, "LEW.MOV").unwrap().unwrap();
    let m = mov::parse(std::str::from_utf8(c.payload(&rec).unwrap()).unwrap()).unwrap();
    let walk = &m.states["A_WALK"];
    assert_eq!(walk.seq.as_deref(), Some("walk"));
    assert!(!walk.frames.is_empty());
    assert!(m.states.contains_key("A_JUMP"));
}
