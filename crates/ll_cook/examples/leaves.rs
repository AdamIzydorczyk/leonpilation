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
    let c = Container::parse(&bytes).unwrap();
    let top = c.find(&level).expect("level block");
    for leaf in c.block(top).unwrap().iter().filter(|s| s.id == 2) {
        let name = leaf.name.clone().unwrap_or_default();
        let recs = c.block(leaf).unwrap();
        let arts: Vec<String> = recs
            .iter()
            .filter(|r| r.name.as_deref().is_some_and(|n| n.ends_with(".MOV")))
            .flat_map(|r| {
                let text = String::from_utf8_lossy(c.payload(r).unwrap()).to_string();
                let script = mov::parse(&text).unwrap();
                script
                    .order
                    .iter()
                    .map(|st| {
                        let s = &script.states[st];
                        format!("{st}:{}", s.seq.as_deref().unwrap_or("-"))
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let seqs: Vec<String> = recs
            .iter()
            .filter_map(|r| r.name.clone())
            .filter(|n| n.ends_with(".SEQ"))
            .collect();
        println!("LEAF {name}\n  movs: {}\n  seqs: {}", arts.join(", "), seqs.join(", "));
    }
}
