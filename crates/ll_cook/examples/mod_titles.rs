#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Debug tool: the TITLES of the tunes in a `SOUND` container.
//!
//! Every `.MOD` in the shipped archive carries a 20-byte title in its
//! header, and 11 of the 22 are named by NO level's `.DES` — they belong
//! to the engine (a lost life, the map, the loser screen, a chapter's
//! end). The title is the shipped author's own word for what the tune is,
//! which is the only reading of those 11 that is not a guess. It also
//! prints each tune's length, because the event it frames has one.
//!
//! usage: mod_titles <SOUND container> [filter]

use ll_format::llrs::Container;
use ll_format::modmusic;

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("usage: mod_titles <SOUND> [filter]");
    let filter = args.next().unwrap_or_default();
    let bytes = std::fs::read(&path).unwrap();
    let container = Container::parse(&bytes).unwrap();
    let mut rows = Vec::new();
    for slot in container.slots() {
        let name = slot.name.clone().unwrap_or_default();
        if !name.to_ascii_lowercase().ends_with(".mod") {
            continue;
        }
        if !filter.is_empty() && !name.to_ascii_lowercase().contains(&filter.to_lowercase()) {
            continue;
        }
        let raw = container.payload(slot).unwrap();
        match modmusic::Module::parse(raw) {
            Ok(module) => rows.push((name, module.title.trim().to_string(), module.channels, module.positions.len())),
            Err(cause) => rows.push((name, format!("<not a module this player reads: {cause}>"), 0, 0)),
        }
    }
    rows.sort();
    println!("name             channels  song rows  title as written in the file");
    for (name, title, channels, song_rows) in rows {
        println!("{name:<16} {channels:<9} {song_rows:<10} {title}");
    }
}
