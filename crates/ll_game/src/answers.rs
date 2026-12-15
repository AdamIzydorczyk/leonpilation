//! The ANSWERING of the menu and its screens: what the keys mean in
//! the state that owns the window (`menu_key`, the cursor's walk, the
//! confirmed ask), what a click answers — the same ask the pointer
//! holds — and what the options screen's rows are worth
//! (`option_values` is the ONE bundle the drawing, the row's ask and
//! the ANULUJ word all read, so a screen never shows a state it
//! would not put back). The groups the cursor walks are exactly the
//! ones the picture draws — `screens::screen_rows` and
//! `Game::map_standing` are the one answer both sides ask — so the
//! cursor can never walk past what is drawn. The map's MODEL of an
//! ask (`Ask`, `Corner`, `answer`, the cursor's arithmetic) is
//! `menu`'s; the chain that stands these screens up and takes them
//! down is `flow`'s. (Laws: the menu part of §Game flow of
//! docs/architecture.md.
//! Moved out of the chain on 2026-12-03, the menu-structure step of
//! docs/roadmap/v0.2.md, "Owed work, carried in on 2026-12-03"; the
//! answers and the asks quoted with them are unchanged, word for
//! word where they were written.)

use winit::event_loop::ActiveEventLoop;

use crate::levels;
use crate::menu;
use crate::state::{Game, Options, RunState};

impl Game {
    /// The list the keys are walking right now: the chapters standing
    /// on the map, the rows of an open screen, or the corner words
    /// while `corners` says the keys walk those.
    fn menu_group(&self, corners: bool) -> usize {
        if corners {
            return menu::CORNERS.len();
        }
        let RunState::Menu(menu_state) = &self.run else { return 0 };
        match menu_state.screen {
            Some(screen) => crate::screens::screen_rows(screen),
            None => self.map_standing().len(),
        }
    }

    /// Step the cursor WITHIN the group the keys are walking — the
    /// original map's left/right. The cursor's law is `menu`'s.
    /// The menu owns the window and its keys mean the selection —
    /// the shipped map read for this state (`menu`): LEFT/RIGHT step
    /// within the group the cursor stands in, UP/DOWN switch between
    /// the level arrows and the corner words, the jump key (Space, its
    /// only shipped binding) confirms, Escape quits. One key law, read
    /// by the state that owns the window — nothing unmapped is heard
    /// here. The mouse is the same ask: standing on an arrow or corner
    /// HOLDS it and a left click confirms it (`menu_click`), one
    /// selection read two ways. (Moved out of the dispatch here
    /// 2026-12-02, where every state's keys are named, so the dispatch
    /// stays the table and this law stays with the menu.)
    pub(crate) fn menu_key(
        &mut self,
        action: Option<crate::keymap::KeyAction>,
        down: bool,
        fresh: bool,
        event_loop: &ActiveEventLoop,
    ) {
        if down && fresh {
            match action {
                Some(crate::keymap::KeyAction::MoveLeft) => self.menu_cursor(false),
                Some(crate::keymap::KeyAction::MoveRight) => self.menu_cursor(true),
                Some(crate::keymap::KeyAction::MoveUp) | Some(crate::keymap::KeyAction::MoveDown) => self.menu_mode(),
                Some(crate::keymap::KeyAction::Jump) => self.menu_confirm(),
                Some(crate::keymap::KeyAction::Quit) => self.menu_quit(event_loop),
                _ => {}
            }
        }
    }

    pub(crate) fn menu_cursor(&mut self, forward: bool) {
        let corners = match &self.run {
            RunState::Menu(menu_state) => menu_state.corners,
            _ => return,
        };
        let count = self.menu_group(corners);
        if let RunState::Menu(menu_state) = &mut self.run {
            menu_state.asked = true;
            menu_state.cursor = menu::move_cursor(count, menu_state.cursor, !forward);
        }
    }

    /// Switch WHICH group the keys walk — the chapters or the rows of
    /// an open screen on one side, the corner words on the other, the
    /// original map's up/down. The cursor re-stands inside the new
    /// group by the same one law.
    pub(crate) fn menu_mode(&mut self) {
        let (corners, asked_over) = match &mut self.run {
            RunState::Menu(menu_state) => {
                menu_state.asked = true;
                menu_state.corners = !menu_state.corners;
                (menu_state.corners, menu_state.screen.is_some())
            }
            _ => return,
        };
        let count = self.menu_group(corners).max(1);
        if let RunState::Menu(menu_state) = &mut self.run {
            menu_state.cursor %= count;
        }
        log::info!(
            "the menu asks the {} instead",
            if corners {
                "corners"
            } else if asked_over {
                "rows"
            } else {
                "arrows"
            }
        );
    }

    /// The confirmed ask, in whichever group the cursor stands. On the
    /// map: an arrow ANSWERS per `menu::answer` — a reached, compiled
    /// chapter STARTS (the same two calls the P3 exit test pinned as
    /// the level switch), a chapter the run has not won its way to and
    /// a chapter this engine has not compiled say so and keep the map
    /// (asked 2026-12-02: the arrows stand for every chapter, even an
    /// unimplemented one); a corner ACTS or OPENS its screen —
    /// `wyjscie` lets go of the window as the run's own end law does,
    /// `restart` sets the run's memory down and stands the game back
    /// at its first launch, `opcje` and `autorzy` put their screens
    /// over the map. Over a screen: a row TOGGLES its switch (only
    /// the OPCJE screen has switches; the credits screen reads, and
    /// its one row is the way back) or goes back to the map; a corner
    /// word's ask answers as it does on the map, and the screen's own
    /// word closes what it opened. A level that will not load keeps
    /// the map standing and says why: the arrows came from the
    /// catalog, so the failure is the bundle, not the ask.
    pub(crate) fn menu_confirm(&mut self) {
        let RunState::Menu(menu_state) = &self.run else { return };
        let (screen, corners, cursor) = (menu_state.screen, menu_state.corners, menu_state.cursor);
        if corners {
            let corner = menu::CORNERS[cursor % menu::CORNERS.len()];
            self.menu_corner_ask(corner, screen);
        } else if let Some(screen) = screen {
            self.menu_screen_ask(screen, cursor);
        } else {
            self.menu_chapter_ask(cursor);
        }
    }

    /// The corner group's answer.
    pub(crate) fn menu_corner_ask(&mut self, corner: menu::Corner, open: Option<menu::Screen>) {
        match corner {
            menu::Corner::Wyjscie => {
                log::info!("the map's wyjscie: the game lets go of the window");
                self.run = RunState::Ended;
            }
            menu::Corner::Restart => {
                // Restart returns the game to its FIRST-LAUNCH
                // state: the run's progress is set down, every
                // level un-started and unwon again, and the map
                // stands with its one START invitation again
                // (asked 2026-12-02) — and any screen a corner
                // had open goes down with it.
                self.progress = menu::Progress::default();
                // The memory set down is written down: since the map's
                // memory returns to a new process, "back to the first
                // launch" means the file stands empty too, or the
                // finished chapters would walk back onto the map at
                // the next start.
                self.keep_map_memory();
                self.close_screen();
                log::info!("the map's restart: the run stands back at its beginning");
            }
            corner => {
                let want = corner.screen();
                if open.is_some() && open == want {
                    // The same word twice is one ask in and one
                    // ask out: the word that opened the screen
                    // closes it.
                    self.close_screen();
                    log::info!("the {} screen goes back to the map", want.map_or("", |screen| screen.word()));
                } else if want == Some(menu::Screen::Autorzy) && self.open_credits_film() {
                    // The credits play as the game's own film; the map
                    // stands again when it ends.
                } else {
                    let was = Some(self.option_values());
                    if let RunState::Menu(menu_state) = &mut self.run {
                        menu_state.screen = want;
                        menu_state.corners = false;
                        menu_state.cursor = 0;
                        menu_state.held_ask = None;
                        menu_state.screen_was = was;
                    }
                    log::info!(
                        "the map's {} opens the {} screen",
                        corner.word(),
                        want.map_or("", |screen| screen.word())
                    );
                }
            }
        }
    }

    /// The credits as the game's OWN film. `AUTORZY.IS` is the CD's
    /// authored scroll of names — asked 2026-12-02: "click authors
    /// should appears movie with list of authors scrolled down", and
    /// the records carry exactly that (the file `docs/provenance.md`
    /// names by its SHA-256). The screens bundle lists it under the
    /// role `credits` (`ll_cook::screens`, `manifest::FILM_CREDITS`);
    /// without that bundle the raw `--data` copy is asked, as before.
    /// When a copy of it is there and a
    /// picture can stand, it plays as every authored cut here plays —
    /// spoken through to its last block, or taken down by the three
    /// asking words (`keymap::ends_film`: Space, Enter, Escape — asked
    /// the same day: "movies should stop esc, space or enter, rest of
    /// keys not") — and when it ends the
    /// map stands again, the same way the boot chain hands over.
    /// Where the film is not, this answers false and the caller opens
    /// the credits as words instead.
    fn open_credits_film(&mut self) -> bool {
        let film = menu::film_for_role(&self.app.args.screens, ll_format::manifest::FILM_CREDITS)
            .unwrap_or_else(|| self.app.args.data.join("AUTORZY.IS"));
        if !film.is_file() || self.app.renderer.is_none() {
            return false;
        }
        log::info!("the map's autorzy: the credits play as the game's own film");
        // The cut speaks with the sound inside its own file, so the
        // screen mixers stands up again for it — `show_menu` let the
        // boot chain's go when the menu took the window.
        self.boot_sound = crate::sound::Sound::open_screen(self.app.args.mute, &self.app.launch.audio);
        self.run = RunState::BootScreens { queue: vec![film], film: None };
        self.next_boot();
        true
    }

    /// The open screen's row answer. The OPCJE screen answers with the
    /// two words its own form carries: OK keeps what the screen set and
    /// puts the map back, ANULUJ first puts back what the switches were
    /// when the screen opened — the difference the original's two words
    /// exist for (asked 2026-12-02: "options not looks like orginal
    /// game options"). Any other row toggles its switch. The credits
    /// screen has no switches: its one row is the way back.
    fn menu_screen_ask(&mut self, screen: menu::Screen, cursor: usize) {
        let rows = crate::screens::screen_rows(screen);
        let row = cursor % rows;
        match screen {
            // The credits keep their one row: the way back.
            menu::Screen::Autorzy => {}
            menu::Screen::Opcje => match row {
                row if row < menu::OPTION_ITEMS.len() => {
                    self.toggle_option(row);
                    return;
                }
                // ANULUJ, the second of the form's two words.
                row if row == rows - 1 => {
                    self.cancel_screen();
                    log::info!("the opcje screen's anuluj: the switches stand back as they were");
                }
                // OK: what the screen set stands.
                _ => {}
            },
        }
        self.close_screen();
        log::info!("the {} screen goes back to the map", screen.word());
    }

    /// The chapter group's answer, per `menu::answer`. The cursor
    /// indexes the STANDING chapters, which are a prefix of the map's
    /// order — so that index is also the chapter's number.
    fn menu_chapter_ask(&mut self, cursor: usize) {
        if cursor >= self.map_standing().len() {
            return;
        }
        let RunState::Menu(menu_state) = &self.run else { return };
        let slugs: Vec<String> = menu_state.entries.iter().map(|entry| entry.slug.clone()).collect();
        match menu::answer(cursor, &slugs, &self.progress, self.app.launch.unlock_all) {
            menu::Answer::Play(at) => {
                let Some(entry) = menu_state.entries.get(at).cloned() else { return };
                // A standing arrow the run may answer IS a catalog
                // entry — its three fields are the entry's, because
                // the menu is the catalog — so starting it is the same
                // call the chain makes, with the level named.
                let level = levels::Level { slug: entry.slug, name: entry.name, path: entry.bundle };
                if self.start_level(&level) {
                    log::info!("the menu starts: {}", level.name);
                }
            }
            menu::Answer::Locked => {
                log::info!("the map's chapter {} waits for the run's way to it: the map stays", cursor + 1);
            }
            menu::Answer::Unbuilt => {
                log::info!("the map's chapter {} is not built in this engine yet: the map stays", cursor + 1);
            }
        }
    }

    /// Take any open screen down, leaving the map and the run's memory
    /// exactly as they were.
    fn close_screen(&mut self) {
        if let RunState::Menu(menu_state) = &mut self.run {
            menu_state.screen = None;
            menu_state.held_ask = None;
        }
    }

    /// Escape on the menu: a screen a corner opened goes back down to
    /// the map first — the map is what the screen stands over, and
    /// Escape is the way out of it (asked 2026-12-02: the corners
    /// open screens now). With no screen standing, the key is the
    /// corner `wyjscie` always was: the game lets go of the window.
    pub(crate) fn menu_quit(&mut self, event_loop: &ActiveEventLoop) {
        if let RunState::Menu(menu_state) = &mut self.run
            && menu_state.screen.take().is_some()
        {
            menu_state.held_ask = None;
            log::info!("the screen goes back to the map");
            return;
        }
        event_loop.exit();
    }

    /// One row of the OPCJE screen, toggled: the tune the `M` key
    /// owns, the level's sound (the launch's `--mute` word, honoured
    /// by every screen the run opens after this one), the easy
    /// word (honoured by the next level the run starts), and the
    /// temporary unlock-all word (`config::Launch::unlock_all` — the
    /// screen's toggle is the very word `--unlock-all` asks, held for
    /// this run and stored nowhere). The switches
    /// are live words, not a file: asking the screen again puts the
    /// word back.
    /// The screen's switches as one value bundle, in the order
    /// `menu::OPTION_ITEMS` lists them. One function answers the drawing,
    /// the row's ask and the `ANULUJ` word, so a screen can never show a
    /// state it would not put back.
    pub(crate) fn option_values(&self) -> Options {
        Options {
            difficulty: self.app.args.easy == Some(true),
            music: self.music_volume,
            effects: self.effects_volume,
            joystick: self.joystick_on,
            all_levels: self.app.launch.unlock_all,
        }
    }

    /// Putting the screen's state down, every row at once. Each of these
    /// IS state this engine keeps: the launch's easy word, the two
    /// volumes the mix plays at, the pads' ear, and the run's temporary
    /// unlock-all word (stored nowhere, asked 2026-12-02).
    fn set_options(&mut self, values: Options) {
        self.app.args.easy = Some(values.difficulty);
        self.music_volume = values.music;
        self.effects_volume = values.effects;
        self.joystick_on = values.joystick;
        self.app.launch.unlock_all = values.all_levels;
        self.sync_audio();
    }
    /// `ANULUJ`: put the switches back as they were when the screen
    /// opened, then let the caller put the map back. A screen that took
    /// no record (an older `MenuFrame`) restores nothing — the switches
    /// simply stand where the player left them.
    fn cancel_screen(&mut self) {
        let was = match &self.run {
            RunState::Menu(menu_state) => menu_state.screen_was,
            _ => return,
        };
        let Some(was) = was else { return };
        self.set_options(was);
    }

    /// A row's ask takes its next value: a switch flips, a slider steps
    /// up and comes back to silence after its top step — the only order a
    /// row with one key has. The log says which row moved, in the form's
    /// own words.
    fn toggle_option(&mut self, row: usize) {
        let mut values = self.option_values();
        let next = values.value(row).asked();
        values.set(row, next);
        match row {
            0 => log::info!(
                "the options screen sets poziom trudnosci: {}",
                if next.is_on() { "latwy" } else { "trudny" }
            ),
            1 => log::info!("the options screen sets muzyka: {next:?}"),
            2 => log::info!("the options screen sets efekty dzwiekowe: {next:?}"),
            3 => log::info!(
                "the options screen sets joystick: {}",
                if next.is_on() { menu::OPTION_ON } else { menu::OPTION_OFF }
            ),
            _ => log::info!(
                "the options screen sets wszystkie poziomy: {}",
                if next.is_on() { menu::OPTION_ON } else { menu::OPTION_OFF }
            ),
        }
        self.set_options(values);
    }

    /// A mouse click answers exactly what the pointer stands on — the
    /// same confirmation the jump key gives. If the pointer stands on
    /// nothing, the click asks nothing and the map stays. The held ask
    /// was set the last frame the mouse moved; a click between frames
    /// answers that same ask, so no pointer position is lost.
    pub(crate) fn menu_click(&mut self) {
        let RunState::Menu(menu_state) = &mut self.run else { return };
        let Some(ask) = menu_state.held_ask else { return };
        match ask {
            menu::Ask::Arrow(arrow) => {
                menu_state.corners = false;
                menu_state.cursor = arrow;
            }
            menu::Ask::Corner(corner) => {
                menu_state.corners = true;
                menu_state.cursor = corner;
            }
            menu::Ask::Item(item) => {
                menu_state.corners = false;
                menu_state.cursor = item;
            }
        }
        self.menu_confirm();
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Args;
    use crate::flow::tests::zaria_01;
    use crate::menu;
    use crate::state::{Game, RunState};
    use clap::Parser;
    use ll_render::Renderer;

    /// P5 task 1's promise end to end (offscreen, real renderer):
    /// the menu's answer to its confirm key is a PLAYING level —
    /// `World::load` through the standing window side, and the run
    /// put on it, exactly the two calls `a_level_comes_and_goes…`
    /// pinned as the level switch.
    #[test]
    fn a_menu_confirmation_starts_a_playing_level() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        game.show_menu();
        assert!(matches!(game.run, RunState::Menu(_)), "no level yet");
        game.menu_confirm();
        assert!(
            matches!(game.run, RunState::TitleCard(_) | RunState::Playing),
            "the asked level stands, framed by its own card"
        );
        assert!(game.world.level.is_some() && game.world.lion.is_some(), "the level is the run's now");
    }
    /// The corner law at the flow edge: the keys' up/down walks to
    /// the corners, and the first corner — `wyjscie` — is answered
    /// the way this engine's end law answers an end: the window lets
    /// go.
    #[test]
    fn a_corner_of_wyjscie_lets_go_of_the_window() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.show_menu();
        game.menu_mode();
        game.menu_confirm();
        assert!(matches!(game.run, RunState::Ended), "the map's wyjscie is the run's own let-go");
    }
    /// The other corner: `restart` sets the run's memory down and
    /// stands the game back at its first launch — the map kept, its
    /// one invitation up again, nothing begun (asked 2026-12-02:
    /// "clickin restart back game to first lauch state").
    #[test]
    fn a_corner_of_restart_returns_the_game_to_its_first_launch() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        assert!(game.start_level(&zaria_01()), "the run stands on a level first");
        game.show_menu();
        game.menu_mode();
        game.menu_cursor(true); // to RESTART
        game.menu_confirm();
        assert!(matches!(game.run, RunState::Menu(_)), "the map's restart keeps the map and starts no level");
        assert!(!game.progress.ever_started(), "the run stands back at its beginning: nothing begun");
        if let RunState::Menu(menu_state) = &game.run {
            let slugs: Vec<String> = menu_state.entries.iter().map(|entry| entry.slug.clone()).collect();
            assert_eq!(
                menu::invitation(&slugs, &game.progress, game.app.launch.unlock_all),
                Some(0),
                "the map raises its one START invitation again"
            );
        }
    }
    /// Opens the OPCJE screen the way the keys do: the corner group, the
    /// fourth corner's word, and its confirm. Shared by the two screens'
    /// tests, so neither one drifts from how the map actually asks.
    fn open_opcje(game: &mut Game) {
        game.menu_mode();
        // The walk starts from the corner group's first word, wherever
        // the rows left the cursor.
        if let RunState::Menu(menu_state) = &mut game.run {
            menu_state.cursor = 0;
        }
        for _ in 0..3 {
            game.menu_cursor(true); // wyjscie → restart → autorzy → opcje
        }
        game.menu_confirm();
        if let RunState::Menu(menu_state) = &game.run {
            assert_eq!(menu_state.screen, Some(menu::Screen::Opcje), "opcje opens its screen");
            assert!(!menu_state.corners, "the keys walk the rows now");
            assert_eq!(menu_state.cursor, 0, "the screen opens standing on its first row");
        } else {
            panic!("a screen stands over the map, not instead of it");
        }
    }
    /// What a row of the OPCJE screen answers with is either a switch
    /// or a volume bar — the form's own shape: the difficulty word, the
    /// two sound sliders (asked 2026-12-02: "audio isnt on/off there
    /// are sliders to change volume"), the gamepad, the run's temporary
    /// unlock word. The ask moves live state, and asking the same row
    /// again returns it (a switch flips; a bar steps up and comes back
    /// to silence after its top, the only order one key keeps).
    ///
    /// The screen ends with the form's OWN two words, and they are two
    /// different answers — the reason the original drew both: `OK` keeps
    /// what the screen set, `ANULUJ` puts the rows back as they were
    /// when the screen opened ("options not looks like orginal game
    /// options", asked 2026-12-02).
    #[test]
    fn an_options_row_toggles_its_switch_and_the_forms_words_keep_or_put_back() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.show_menu();
        open_opcje(&mut game);
        // Row one at a time, in the order the form writes them.
        assert_eq!(game.app.args.easy, None, "no difficulty word was ever asked");
        game.menu_confirm(); // POZIOM TRUDNOSCI
        assert_eq!(game.app.args.easy, Some(true), "the row answers with the launch's own easy word");
        game.menu_confirm();
        assert_eq!(game.app.args.easy, Some(false), "asking the row again puts the word back");
        game.menu_cursor(true); // MUZYKA — one of the form's two bars
        assert_eq!(game.music_volume, 0, "a run asked silent stands its bars at silence");
        game.menu_confirm();
        assert_eq!(game.music_volume, 1, "the bar steps up one level");
        game.menu_cursor(true); // EFEKTY DZWIEKOWE — the other bar
        game.menu_confirm();
        assert_eq!(game.effects_volume, 1, "and this one steps the same way");
        assert!(!game.app.args.mute, "a bar above silence is not a silent run: the launch's word follows");
        for _ in 1..menu::SLIDER_STEPS {
            game.menu_confirm();
        }
        assert_eq!(game.effects_volume, menu::SLIDER_STEPS, "the ask walks the bar to its top step");
        game.menu_confirm();
        assert_eq!(game.effects_volume, 0, "and comes back to silence after the top");
        assert!(!game.app.args.mute, "one bar down is not a silent run — the word reads both bars, not one");
        game.menu_confirm();
        game.menu_cursor(true); // JOYSTICK
        assert!(game.joystick_on, "the pads are heard at first");
        game.menu_confirm();
        assert!(!game.joystick_on, "the fourth row shuts that ear");
        game.menu_cursor(true); // WSZYSTKIE POZIOMY
        game.menu_confirm();
        assert!(game.app.launch.unlock_all, "the fifth row is the run's temporary unlock word");
        // The form's first word: keeps what the screen set.
        game.menu_cursor(true);
        game.menu_confirm();
        if let RunState::Menu(menu_state) = &game.run {
            assert_eq!(menu_state.screen, None, "OK puts the map back");
        }
        assert!(matches!(game.run, RunState::Menu(_)), "the map stands on");
        assert!(
            game.music_volume == 1 && game.effects_volume == 1 && !game.joystick_on && game.app.launch.unlock_all,
            "and every row stands where the screen left it"
        );
        // Its second word, from the other side: change a row and let
        // ANULUJ put it back.
        open_opcje(&mut game);
        game.menu_confirm(); // POZIOM TRUDNOSCI again
        assert_eq!(game.app.args.easy, Some(true), "asked, it stands up again");
        game.menu_cursor(true); // …down to MUZYKA
        game.menu_confirm();
        assert_eq!(game.music_volume, 2, "the bar stands a step higher");
        for _ in 0..5 {
            game.menu_cursor(true); // …to ANULUJ, the last row
        }
        game.menu_confirm();
        if let RunState::Menu(menu_state) = &game.run {
            assert_eq!(menu_state.screen, None, "ANULUJ puts the map back too");
        }
        assert_eq!(game.app.args.easy, Some(false), "ANULUJ puts the rows back as they were");
        assert_eq!(game.music_volume, 1, "every one of them — bars and words alike");
        assert!(!game.joystick_on && game.app.launch.unlock_all, "the pad's ear and the run's word unchanged");
    }
    /// The cursor's walk, pinned ahead of the split (docs/roadmap/v0.2.md,
    /// "Owed work, carried in on 2026-12-03" step 1): `menu_cursor` steps only WITHIN
    /// the group the keys stand on, `menu_mode` switches which group is
    /// walked and re-stands the cursor inside the new one, and both
    /// wrap at either end — over the standing chapters, the corner
    /// words, and the rows of an open screen. The cursor's own
    /// arithmetic is `menu`'s law (`the_cursor_stays_on_the_list_and_wraps`);
    /// what this pins is that the flow asks it of the RIGHT list — the
    /// one answer `menu_group` gives the picture and the keys — so the
    /// cursor can never walk past what is drawn. No adapter, no
    /// records: the groups come from the catalog, the corners and the
    /// form alone.
    #[test]
    fn the_cursor_walks_whichever_group_the_map_stands_on() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.show_menu();
        let RunState::Menu(menu_state) = &game.run else { panic!("a bare launch stands on the menu") };
        assert!(
            !menu_state.corners && menu_state.cursor == 0,
            "the map opens on the chapter group, at its first arrow"
        );
        let chapters = game.map_standing().len();
        assert!(chapters >= 1, "the first chapter always stands");
        for _ in 0..chapters * 2 + 1 {
            game.menu_cursor(true);
            let RunState::Menu(menu_state) = &game.run else { panic!("still the menu") };
            assert!(
                !menu_state.corners && menu_state.cursor < chapters,
                "the chapter group wraps inside itself, never past what stands"
            );
        }
        // Up/down switches to the corner group; the cursor re-stands
        // inside it and the walk cycles every word.
        game.menu_mode();
        let RunState::Menu(menu_state) = &game.run else { panic!("still the menu") };
        assert!(menu_state.corners, "up/down puts the keys on the corner group");
        assert!(menu_state.cursor < menu::CORNERS.len(), "the cursor re-stands inside the new group");
        for steps in 1..=menu::CORNERS.len() {
            game.menu_cursor(true);
            if let RunState::Menu(menu_state) = &game.run {
                assert_eq!(menu_state.cursor, steps % menu::CORNERS.len(), "the corner walk cycles every word");
            }
        }
        // The form's own corner word opens its screen, and the group
        // becomes the switches plus the form's two bottom words.
        for _ in 0..3 {
            game.menu_cursor(true); // wyjscie → restart → autorzy → opcje
        }
        game.menu_confirm();
        let RunState::Menu(menu_state) = &game.run else { panic!("a screen stands over the map") };
        assert_eq!(menu_state.screen, Some(menu::Screen::Opcje), "the corner's word opens the screen it answers with");
        assert!(!menu_state.corners && menu_state.cursor == 0, "the screen puts the keys on its rows, at the first");
        let rows = menu::OPTION_ITEMS.len() + menu::SCREEN_BUTTONS;
        for steps in 1..=rows {
            game.menu_cursor(true);
            if let RunState::Menu(menu_state) = &game.run {
                assert_eq!(menu_state.cursor, steps % rows, "the row walk steps through every row and wraps");
                assert_eq!(menu_state.screen, Some(menu::Screen::Opcje), "walking the rows never closes the screen");
            }
        }
        // The switch works over an open screen too: corners out, rows
        // back — the cursor re-stands inside each group, never past it.
        game.menu_mode();
        if let RunState::Menu(menu_state) = &game.run {
            assert!(menu_state.corners, "the keys can leave the rows for the corners again");
        }
        game.menu_cursor(true);
        if let RunState::Menu(menu_state) = &game.run {
            assert_eq!(menu_state.cursor, 1, "and the corner walk still walks the corners");
        }
        game.menu_mode();
        let RunState::Menu(menu_state) = &game.run else { panic!("still the menu") };
        assert!(
            !menu_state.corners && menu_state.cursor < rows,
            "back over the screen, the cursor re-stands inside its rows"
        );
        assert_eq!(menu_state.screen, Some(menu::Screen::Opcje), "the screen stands through all of it");
    }
    /// The state-not-cursor law, headless (asked 2026-12-02: "when i
    /// touch cursor in joystick option it change state to oposite, it
    /// should change state only after click, same sliders"). 77b37d6
    /// settled it and verified it at the shipped screen; nothing here
    /// held it. Walking the OPCJE rows — through the whole group, the
    /// corners and back — moves NO value; the only edge that moves one
    /// is the ask, and it moves exactly one row.
    #[test]
    fn walking_an_opcje_row_never_moves_its_value() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.show_menu();
        open_opcje(&mut game);
        let was = game.option_values();
        // The whole set of things the cursor can do without asking:
        // walk the rows past their end, switch to the corners, step,
        // switch back.
        for _ in 0..menu::OPTION_ITEMS.len() + menu::SCREEN_BUTTONS + 1 {
            game.menu_cursor(true);
        }
        game.menu_mode();
        game.menu_cursor(true);
        game.menu_mode();
        assert_eq!(
            game.option_values(),
            was,
            "walking the rows stands every value where it was — the cursor moves nothing"
        );
        // Only the ask moves it, and exactly its own row: from the
        // first row, walk to the gamepad row and ask.
        if let RunState::Menu(menu_state) = &mut game.run {
            menu_state.cursor = 0;
        }
        for _ in 0..3 {
            game.menu_cursor(true); // POZIOM → MUZYKA → EFEKTY → JOYSTICK
        }
        game.menu_confirm();
        let now = game.option_values();
        assert_eq!(now.joystick, !was.joystick, "the ask takes the row's next value");
        assert!(
            now.difficulty == was.difficulty
                && now.music == was.music
                && now.effects == was.effects
                && now.all_levels == was.all_levels,
            "and no other row moved"
        );
    }
    /// A chapter that stands with no level to start — the records'
    /// chapters beyond the catalog's — answers that it is not built
    /// and keeps the map (asked 2026-12-02: the arrows stand "even
    /// for now not implemented"; no ask starts what has no bundle).
    /// The ask walks to the FIRST chapter past the catalog, not to a
    /// fixed place: when this was written the map's second chapter was
    /// still unbuilt, and a day later the second zaria was (the
    /// catalog grows; the test must not).
    #[test]
    fn a_chapter_that_is_not_built_keeps_the_map() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let Ok(have_it) = root.join("data/ANIMACJE").try_exists() else { return };
        if !have_it {
            eprintln!(
                "skip: the map's chapters past the first are the records' own (docs/testing-and-harness.md §Input roots)"
            );
            return;
        }
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        // The word is asked the way the OPCJE row asks it: a `Game::empty`
        // run carries `Launch::default()`, and only a real launch's
        // `App::new` copies the command's words into it.
        game.app.launch.unlock_all = true;
        game.show_menu();
        let listed = match &game.run {
            RunState::Menu(menu_state) => menu_state.entries.len(),
            _ => panic!("show_menu leaves the map"),
        };
        assert!(
            game.map_standing().len() > listed,
            "with the word up the records give the map chapters the catalog does not list"
        );
        for _ in 0..listed {
            game.menu_cursor(true); // to the first chapter the catalog does not carry
        }
        game.menu_confirm();
        assert!(matches!(game.run, RunState::Menu(_)), "an unbuilt chapter starts no level: the map stays");
    }
    /// The corner that once waited answers now: `autorzy` and `opcje`
    /// put their screens over the map and keep the map itself standing
    /// (asked 2026-12-02: "add rest of positions in options autors
    /// and options"), and the screen's own back row — the only row the
    /// credits have — puts the map back.
    #[test]
    fn a_corner_of_a_screen_opens_it_and_keeps_the_map() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.show_menu();
        game.menu_mode();
        game.menu_cursor(true); // to restart…
        game.menu_cursor(true); // …on to autorzy
        game.menu_confirm();
        if let RunState::Menu(menu_state) = &game.run {
            assert_eq!(menu_state.screen, Some(menu::Screen::Autorzy), "the corner opens its screen and keeps the map");
        } else {
            panic!("a screen stands over the map, not instead of it");
        }
        game.menu_confirm(); // the credits have one row: the way back
        assert!(matches!(game.run, RunState::Menu(_)), "the map stands on after its screen");
        if let RunState::Menu(menu_state) = &game.run {
            assert_eq!(menu_state.screen, None, "the back row puts the map back");
        }
    }
    /// The mouse path at the flow edge: the click answers exactly the
    /// ask the pointer holds — the same confirmation the jump key
    /// gives, through the same cursor the keys walk; and standing on
    /// nothing asks nothing.
    #[test]
    fn a_click_answers_only_the_ask_the_pointer_holds() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.show_menu();
        game.menu_click(); // nowhere held: the map stands
        assert!(matches!(game.run, RunState::Menu(_)), "a click on nothing asks nothing");
        if let RunState::Menu(menu_state) = &mut game.run {
            menu_state.held_ask = Some(menu::Ask::Corner(0)); // the pointer stands on wyjscie
        }
        game.menu_click();
        assert!(matches!(game.run, RunState::Ended), "the click answers the held corner as the key would");
    }
}
