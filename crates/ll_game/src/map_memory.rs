//! The map's MEMORY: the run's progress written down and read back, and
//! the lives and kept scepters a chapter starts with because the chapter
//! before it left them at its ending (asked 2026-12-02: "when i exit game and
//! back to them if i choose zaria 2 i should start with 2 lives"; the
//! scepters joined the same rule on 2026-12-05, "bulawa should be passed to
//! next levels").
//! Only the game's own walk has a memory: a launch that opens with
//! the frame reads it where its walk begins and writes it where the
//! run's edges are; a `--script`/``--steps`/`--frames`/`--shot` run
//! is a measurement and never reads or writes the file — the
//! determinism law, said in full by `keep_map_memory`. The memory
//! itself — what it holds, its file, its carrying law — is
//! `menu::Progress`'s and `menu::carry_for`'s; the EDGES that write
//! it (a level's start, a corner's RESTART) stand in the code that
//! answers. (Moved out of the chain on 2026-12-03, the
//! menu-structure step of docs/roadmap/v0.2.md, "Owed work, carried
//! in on 2026-12-03"; the laws and the asks quoted with them are
//! unchanged, word for word where they were written.)

use std::path::PathBuf;

use crate::config::DEFAULT_SAVE;
use crate::state::Game;
use crate::{levels, menu, world};

impl Game {
    /// Where the map's memory stands: the path `--save` named, else
    /// `config::DEFAULT_SAVE`.
    fn map_memory_path(&self) -> PathBuf {
        self.app.args.save.clone().unwrap_or_else(|| PathBuf::from(DEFAULT_SAVE))
    }

    /// Write the map's memory down, so the next process stands where
    /// this one left off (asked 2026-12-02: "when i exit game and back
    /// to them if i choose zaria 2 i should start with 2 lives"). Only
    /// the game's own walk has a memory — a launch that opens with the
    /// frame. A `--script`/`--steps`/`--frames`/`--shot` run is a
    /// measurement and never reads or writes the file (the determinism
    /// law), and a Game stood up by `Game::empty` says the same. A
    /// memory that cannot be written is a word and not a stopped game,
    /// exactly as a level with no card keeps its row.
    pub(crate) fn keep_map_memory(&self) {
        if !self.framed_start {
            return;
        }
        if let Err(cause) = self.progress.write_to(&self.map_memory_path()) {
            log::warn!("the map's memory stays unwritten: {cause}");
        }
    }

    /// Read the map's memory back, at the one place the game's own walk
    /// begins. Nothing else asks for it: a measurement starts a level
    /// directly and never stands on the map.
    pub(crate) fn read_map_memory(&mut self) {
        self.progress = menu::Progress::read_from(&self.map_memory_path());
    }

    /// What this chapter begins with, from what the chapter the catalog
    /// lists BEFORE it left at its ending — the lives and the scepters
    /// together, one answer for the map's arrow, the chain and a later
    /// process alike (`menu::carry_for`, `menu::kept_for`). Both answers
    /// are the same shape: no carried lives for the first chapter, a
    /// predecessor never finished, an unlisted bundle, or ANY chapter
    /// while the unlock-all word stands; no carried scepter for those
    /// cases either.
    pub(crate) fn carried_into(&self, slug: &str) -> world::Carry {
        let Ok(catalog) = levels::Catalog::load() else {
            return world::Carry::default();
        };
        let slugs: Vec<String> = catalog.levels.iter().map(|level| level.slug.clone()).collect();
        world::Carry {
            lives: menu::carry_for(&slugs, &self.progress, slug, self.app.launch.unlock_all),
            berlo: menu::kept_for(&slugs, &self.progress, slug, self.app.launch.unlock_all),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::{Args, Launch};
    use crate::flow::tests::zaria_01;
    use crate::menu;
    use crate::state::Game;
    use crate::world::{self, World};
    use clap::Parser;
    use ll_render::Renderer;
    use std::path::Path;

    /// THE MAP'S MEMORY IS WRITTEN DOWN AND COMES BACK (asked
    /// 2026-12-02: "when i exit game and back to them if i choose
    /// zaria 2 i should start with 2 lives"). The ending edge writes
    /// what the interface counted at it; a new process reads that file
    /// at its start, so the chapter after the finished one starts on
    /// those lives. The corner RESTART sets the written memory down as
    /// well: "back to the first launch" answers empty the next time
    /// too. Only a launch that opens with the frame writes at all —
    /// the same law `keep_map_memory` states, and the reason this test
    /// says `framed_start` out loud.
    #[test]
    fn the_maps_memory_returns_to_the_next_process() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let dir = std::env::temp_dir().join("leo-map-memory-flow");
        let _ = std::fs::remove_dir_all(&dir);
        let save = dir.join("progress.ron");
        let asked = || Args::parse_from(["ll-game", "--mute", "--save", save.to_str().unwrap()]);
        let mut game = Game::empty(asked());
        game.app.renderer = Some(renderer);
        game.framed_start = true;
        assert!(game.start_level(&zaria_01()), "the run stands on a level first");
        game.world.lives = 2;
        game.world.berlo = 1;
        game.level_chain_on();
        let written = menu::Progress::read_from(&save);
        assert_eq!(written.wins(), &["zaria-01".to_string()], "the ending is the map's memory now");
        assert_eq!(written.left_at("zaria-01"), Some(2), "and the lives its ending left with it");
        assert_eq!(written.kept_at("zaria-01"), Some(1), "and the chance it was holding");
        // A new process reads that memory where its own walk begins.
        let mut next = Game::empty(asked());
        next.framed_start = true;
        next.read_map_memory();
        assert_eq!(next.progress.left_at("zaria-01"), Some(2), "what the last process saved stands again");
        assert_eq!(next.progress.kept_at("zaria-01"), Some(1), "the chance with it");
        let (nothing, both) = (world::Carry::default(), world::Carry { lives: Some(2), berlo: 1 });
        assert_eq!(next.carried_into("zaria-01"), nothing, "the FIRST chapter carries nothing, memory or no memory");
        assert_eq!(next.carried_into("zaria-02"), both, "the chapter after begins on both numbers the ending left");
        // The corner RESTART sets the written memory down as well.
        let mut back = Game::empty(asked());
        back.framed_start = true;
        back.read_map_memory();
        back.menu_corner_ask(menu::Corner::Restart, None);
        assert!(menu::Progress::read_from(&save).wins().is_empty(), "the file stands back at the beginning too");
        // A measured launch — no frame — never writes the memory: the
        // same ending on a `--script`-style run leaves no file behind.
        let mut measured = Game::empty(asked());
        measured.app.args.slug = Some("zaria-01".into());
        measured.world.lives = 2;
        measured.level_chain_on();
        assert!(menu::Progress::read_from(&save).wins().is_empty(), "a measurement writes nothing down");
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// THE LIVES A LEVEL STARTS ON, in the order the words rank
    /// (asked 2026-12-02: "if i finish zaria 1 with 2 lives zaria 2
    /// starts with 2 lives"): the command's own `--lives` first, the
    /// map's memory of the chapter before second, the level's shipped
    /// count last. `menu::carry_for` is what decides the number and
    /// when it applies; this pins that the number reaches the world.
    /// The chance the run held rides the same load (`Carry.berlo`, asked
    /// 2026-12-05: "bulawa should be passed to next levels") — with no
    /// word of its own to outrank it, since no level's records and no
    /// launch word name a starting scepter.
    #[test]
    fn a_level_starts_on_the_lives_the_map_remembers() {
        let Ok(mut renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        let bundle = dir.to_str().unwrap();
        let carried = World::load(
            &Args::parse_from(["ll-game", "--assets", bundle, "--mute"]),
            &Launch::default(),
            &mut renderer,
            world::Carry { lives: Some(2), berlo: 1 },
        )
        .expect("the level loads offscreen");
        assert_eq!(carried.lives, 2, "the lives the chapter before left are what this one stands on");
        assert_eq!(carried.berlo, 1, "and the chance it was holding is what this one holds");
        let asked = World::load(
            &Args::parse_from(["ll-game", "--assets", bundle, "--mute", "--lives", "1"]),
            &Launch::default(),
            &mut renderer,
            world::Carry { lives: Some(4), berlo: 2 },
        )
        .expect("the scenario loads offscreen");
        assert_eq!(asked.lives, 1, "a number the command asked for outranks the memory");
        assert_eq!(asked.berlo, 2, "and nothing outranks the chance, because no word names one");
        let plain = World::load(
            &Args::parse_from(["ll-game", "--assets", bundle, "--mute"]),
            &Launch::default(),
            &mut renderer,
            world::Carry::default(),
        )
        .expect("and with neither word the level's own count stands");
        assert_eq!(plain.lives, 5, "the shipped count is the level's own");
        assert_eq!(plain.berlo, 0, "and a level begun with nothing carried holds no chance");
    }
}
