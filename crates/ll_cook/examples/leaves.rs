#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Debug tool: map an ANIMACJE level block's leaf tables, their records,
//! and the art each MOV state names (`seq=`). Used to verify that object
//! art resolves inside the leaf named by the placement (the original's
//! LEAF → SCRIPT → ART join), not by first name match across the level.

use ll_format::llrs::Container;
use ll_format::mov;

fn main() {
    let path = std::env::args().nth(1).expect("usage: leaves <ANIMACJE> <LEVEL>");
    let level = std::env::args().nth(2).expect("level block, e.g. ZARIA.01");
    let bytes = std::fs::read(&path).unwrap();
    let container = Container::parse(&bytes).unwrap();
    let top = container.find(&level).expect("level block");
    for leaf in container.block(top).unwrap().iter().filter(|listed| listed.id == 2) {
        let name = leaf.name.clone().unwrap_or_default();
        let records = container.block(leaf).unwrap();
        let arts: Vec<String> = records
            .iter()
            .filter(|listed| listed.name.as_deref().is_some_and(|file| file.ends_with(".MOV")))
            .flat_map(|listed| {
                let text = String::from_utf8_lossy(container.payload(listed).unwrap()).to_string();
                let script = mov::parse(&text).unwrap();
                script
                    .order
                    .iter()
                    .map(|state_name| {
                        let state = &script.states[state_name];
                        format!("{state_name}:{}", state.seq.as_deref().unwrap_or("-"))
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let seqs: Vec<String> =
            records.iter().filter_map(|listed| listed.name.clone()).filter(|file| file.ends_with(".SEQ")).collect();
        println!("LEAF {name}\n  movs: {}\n  seqs: {}", arts.join(", "), seqs.join(", "));
    }
}
