//! Debug tool: the art-switch census. Lists every `s <stem> <frame>,<dur>`
//! row the MOV scripts of one level block write, by leaf and state, and
//! counts the scripts that write none. That line names the art for its OWN
//! row, so the "one sheet per state" model of the cooked manifest does not
//! cover it — and the frame index it names counts frames of the OTHER
//! sheet. ZARIA.01 writes them in two states of its lion (`A_TO_BOR`,
//! `A_FALL_DOWN`) and in no object script; that is what decides which side
//! of the manifest carries them (`StateTimeline::art`).
//!
//! usage: art_switches <ANIMACJE> <LEVEL>

use ll_format::llrs::Container;
use ll_format::mov;

fn main() {
    let path = std::env::args().nth(1).expect("usage: art_switches <ANIMACJE> <LEVEL>");
    let level = std::env::args().nth(2).expect("level block, e.g. ZARIA.01");
    let bytes = std::fs::read(&path).unwrap();
    let c = Container::parse(&bytes).unwrap();
    let top = c.find(&level).expect("level block");
    let (mut scripts, mut rows) = (0, 0);
    for leaf in c.block(top).unwrap().iter().filter(|s| s.id == 2) {
        let leaf_name = leaf.name.clone().unwrap_or_default();
        for rec in c.block(leaf).unwrap().iter() {
            let name = rec.name.clone().unwrap_or_default();
            if !name.to_ascii_lowercase().ends_with(".mov") {
                continue;
            }
            scripts += 1;
            let text = String::from_utf8_lossy(c.payload(rec).unwrap()).to_string();
            let Ok(script) = mov::parse(&text) else {
                println!("{leaf_name}/{name}: not a script this parser reads");
                continue;
            };
            let here = script
                .order
                .iter()
                .flat_map(|state| script.states[state].frames.iter().map(move |f| (state, f)))
                .filter(|(_, f)| f.art_stem.is_some());
            let mut printed = 0;
            for (state, f) in here {
                rows += 1;
                printed += 1;
                let tail = if f.directives.is_empty() {
                    String::new()
                } else {
                    format!(",{}", f.directives.join(","))
                };
                println!(
                    "{leaf_name}/{name} [{}] s {} {},{}{tail}",
                    script.states[state].name,
                    f.art_stem.clone().unwrap_or_default(),
                    f.frame_index_1based,
                    f.duration_ms,
                );
            }
            if printed == 0 {
                println!("{leaf_name}/{name}: none");
            }
        }
    }
    println!("{rows} art-switch rows in {scripts} scripts of {level}");
}
