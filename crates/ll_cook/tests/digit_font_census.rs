//! The census behind "the interface digits are one font" (docs/asset-pipeline.md,
//! §The interface digits are one font, and one record). This file does not
//! test the cook: it pins the FACT the law was made from, so the numbers the
//! law and the journal quote can be re-measured instead of trusted. Measured
//! over `data/ETAPY` on 2026-12-06 with the same reader the cook uses.

use ll_format::llrs::Container;
use std::collections::BTreeMap;

/// Every digit-family record in `ETAPY`, by name and by block, and how many
/// different payloads a name carries. Seven names, twenty-two records, twelve
/// blocks — and the names carry no meaning: one name holds different bytes in
/// every block that uses it (two blocks share `LITM`, nothing else is shared),
/// and the same name is drawn at different sizes — `LITM.SEQ` is an 80×11
/// strip in ZARIA.02's and ENA.03's blocks and a 140×23 one in KADMAR.07's.
/// That is why the cook takes the digits from one record instead of asking
/// each level for its own.
#[test]
fn the_records_spelling_the_digit_font_are_counted() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/ETAPY");
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skip: data/ETAPY is not there, and `data/` is a local copy of the originals");
        return;
    };
    let container = Container::parse(&bytes).expect("the CD's ETAPY parses");
    let mut by_name: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut payloads: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    for block in container.slots().iter().filter(|listed| listed.id == 2) {
        let records = container.block(block).expect("an index block reads");
        for record in records.iter().filter(|listed| is_digit_record(listed.name.as_deref().unwrap_or_default())) {
            let name = record.name.clone().unwrap().to_ascii_uppercase();
            let block = block.name.clone().unwrap();
            by_name.entry(name.clone()).or_default().push(block);
            let payload = container.payload(record).expect("a listed record has its bytes");
            payloads.entry(name).or_default().push(hash(payload));
        }
    }
    // The names, and which blocks spell the interface that way.
    for (name, blocks) in [
        ("CYFRYD.SEQ", vec!["ZARIA.01"]),
        ("CYFRY_D.SEQ", vec!["ENA.03", "ENA2", "KADMAR2", "KARA.07", "LONA.05", "SADES.06", "TUNGA.11", "TUNGA2.12"]),
        ("CYFRY_M.SEQ", vec!["KADMAR2", "KARA.07", "LONA.05", "SADES.06", "TUNGA.11", "TUNGA2.12", "ZARIA.01"]),
        ("LIT.SEQ", vec!["RAN.01"]),
        ("LITM.SEQ", vec!["ENA.03", "KADMAR.07", "ZARIA.02"]),
        ("LITMM.SEQ", vec!["KADMAR.07"]),
        ("LITT.SEQ", vec!["ZARIA.02"]),
    ] {
        let mut got = by_name.remove(name).unwrap_or_default();
        got.sort();
        let want: Vec<String> = blocks.into_iter().map(str::to_string).collect();
        assert_eq!(got, want, "{name} is carried by exactly those blocks");
    }
    // The one-record names, then the names that carry many: under one name the
    // CD holds no two alike. `CYFRY_M` is seven records and seven different
    // payloads; `CYFRY_D` eight and eight; `LITM` three records, two payloads.
    for name in ["CYFRYD.SEQ", "LIT.SEQ", "LITMM.SEQ", "LITT.SEQ"] {
        let distinct = payloads[name].iter().collect::<std::collections::BTreeSet<_>>().len();
        assert_eq!(distinct, 1, "{name} appears in one block only");
    }
    assert_eq!(payloads["CYFRY_M.SEQ"].len(), 7, "seven blocks name the fruit digits `CYFRY_M`");
    let distinct = payloads["CYFRY_M.SEQ"].iter().collect::<std::collections::BTreeSet<_>>().len();
    assert_eq!(distinct, 7, "and no two of those records are the same bytes");
    assert_eq!(payloads["CYFRY_D.SEQ"].len(), 8, "eight name the lives digits `CYFRY_D`");
    let distinct = payloads["CYFRY_D.SEQ"].iter().collect::<std::collections::BTreeSet<_>>().len();
    assert_eq!(distinct, 8, "and again no two are the same bytes");
    // The little spelling the user pointed at: ZARIA.02's and ENA.03's fruit
    // strip are the same bytes; KADMAR.07's is another, and measured on the
    // baked sheets it is not even the same size — 140×23 where the other two
    // are 80×11. The name says nothing.
    assert_eq!(payloads["LITM.SEQ"].len(), 3);
    let distinct = payloads["LITM.SEQ"].iter().collect::<std::collections::BTreeSet<_>>().len();
    assert_eq!(distinct, 2, "three blocks name it, two payloads answer");
}

/// The digit family, as `ll_cook::pipeline::digit_kind` reads it: `CYFR*` or
/// `LIT*`, and no other belt word.
fn is_digit_record(name: &str) -> bool {
    let word = name.to_ascii_uppercase();
    (word.starts_with("CYFR") || word.starts_with("LIT")) && word.ends_with(".SEQ")
}

/// FNV-1a of the payload — enough to say "same bytes" without printing them.
fn hash(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0xcbf2_9ce4_8422_2325u64, |folded, byte| (folded ^ u64::from(*byte)).wrapping_mul(0x1000_0000_01b3))
}
