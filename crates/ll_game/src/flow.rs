//! One module per screen of the run: what it takes to bring a
//! screen up, what a frame of it does, and what takes it down.
//! `init` builds the first frame and its level; the boot-chain,
//! title-card, menu and film methods are the whole of each state
//! `RunState` names — `start_*`/`show_*` bring it, `frame_*` live
//! in it, `finish_*`/`skip_*` hand the window on. `start_level`
//! and the level chain (`level_chain_on`) switch one level for
//! the next; `plays_films` and `ending_level` are the two questions
//! the flow asks the launch and the lion before it moves. The
//! dispatch that chooses between them (`frame`, `on_key`) stays at
//! the engine root, where the state owns the window; the flow
//! laws themselves are `docs/gameplay-mechanics.md`.
//! (This block was the flow middle of the binary root's `impl Game`
//! until 2026-12-01. On 2026-12-03 the menu's picture — its paint
//! preparation, all screen drawing and the hit-tests — moved to the
//! `screens` module, the menu's answering law to the `answers`
//! module, and the map's memory to the `map_memory` module — the moves
//! of the menu-structure step of docs/roadmap/v0.2.md, "Owed work,
//! carried in on 2026-12-03". What stands here is what that step named
//! the chain: boot, title, film, the level switch, and the thin routes
//! from events to the module that owns each answer.)

use std::time::Instant;

use anyhow::Result;
use ll_format::is;
use ll_render::{Camera, FrameUnavailable, Sprite, SpriteMode};
use winit::event_loop::ActiveEventLoop;

use crate::config::Launch;
use crate::inputs::Script;
use crate::state::{Game, MenuFrame, RunState, TitleShow};
use crate::view::{frame_for, whole_level};
use crate::world::{Carry, World};
use crate::{App, films, levels, menu};

impl Game {
    pub(crate) fn init(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        // Two halves now, in the order that builds them: the frame first, then
        // the level it shows (docs/archive/REFACTOR-PLAN.md P3). Built as
        // locals and committed together at the end: a failed load leaves no
        // half-built window standing behind the error, exactly as the
        // single-body `init` this replaced never committed anything until
        // everything had been built. Everything the run runs by, resolved ONCE
        // in one order — code default, then the `--config` file, then the
        // command line (`config::Launch`). A file that cannot be honoured stops
        // the launch here, before a window exists.
        let args = self.app.args.clone();
        // A launch that starts the GAME itself — `framed_start`,
        // recorded by `main` — opens on the frame: the menu stands
        // before any level exists, and the level comes from a key
        // there (docs/roadmap/v0.2.md: "from process start, through
        // intro/menu, into a level"). `--shot` and every measured
        // run are NOT this, and keep today's chain.
        let framed = self.framed_start;
        // (the resolve names its own failures — config path or file
        // position — so no second prefix here)
        let launch = Launch::resolve(&args).map_err(|cause| anyhow::anyhow!("{cause}"))?;
        let mut app = App::new(event_loop, args, &launch)?;
        let script = app
            .args
            .script
            .as_deref()
            .map(Script::parse)
            .transpose()
            .map_err(|cause| anyhow::anyhow!("--script: {cause}"))?;
        // The launch's rebindings replace the keys of the actions
        // they name, whole; every action they never mention keeps
        // the shipped binding (`keymap`).
        if !launch.rebindings.is_empty() {
            app.keys.rebind(launch.rebindings.clone()).map_err(|cause| anyhow::anyhow!("config: {cause}"))?;
        }
        let renderer = app.renderer.as_mut().ok_or_else(|| anyhow::anyhow!("init: App::new first"))?;
        if framed {
            self.app = app;
            self.script = script;
            self.last = Instant::now();
            // The map's memory comes back before the map is ever
            // drawn (asked 2026-12-02: "when i exit game and back to
            // them if i choose zaria 2 i should start with 2 lives").
            // It belongs to the game's own walk, and this is the one
            // place that walk begins.
            self.read_map_memory();
            // The v0.2 chain: process start → the GAME's own boot
            // screens → the menu. No chain (a `--data` with none)
            // opens on the menu directly. The chain speaks through the
            // launch's mix, like a level's mixer would.
            self.start_boot_screens(&launch.audio);
            return Ok(());
        }
        let args = &app.args;
        let world = World::load(args, &launch, renderer, Carry::default())?;
        if let (Some(window), Some(level)) = (&app.window, &world.level) {
            window.set_title(&format!("Lew Leon — {}", level.manifest.level.name));
        }
        self.app = app;
        self.script = script;
        self.world = world;
        // The level's tune starts with the level — and the level
        // starts when its title card comes down: a launch that will
        // open with the card holds the tune back until the card is
        // gone (it comes up as the card does). `--mute` left
        // `self.world.sound` with no tune to start, and the M key can
        // bring it back after.
        if self.music_on && !self.plays_films() {
            self.world.sound.play_music();
        }
        self.last = Instant::now();
        // The level exists: the run is standing on it. The title
        // gate below may raise the card over it.
        self.run = RunState::Playing;
        // A player who starts this game for real sees the level's OWN
        // green title card first — "ZARIA I pierwsze kroki", authored
        // in the level's own block and cooked into the bundle — and
        // the level waits for it: the simulation never runs a tick
        // while the card stands (see `frame`). A run carrying a
        // `--script` or a `--steps` count is a measurement of the
        // level, not a start of the game: those never frame themselves,
        // and every pinned scenario stays exactly the picture it was.
        if self.plays_films() {
            self.show_title();
        }
        Ok(())
    }

    /// The level is over and its ending has been seen — and a game
    /// that frames its levels keeps its chain (docs/roadmap/v0.2.md,
    /// the user's shape of 2026-11-30): the NEXT level the catalog
    /// lists after this one starts, and where the catalog lists
    /// none, the MAIN MENU takes the run. Both halves stand on real
    /// levels since ZARIA.02's acceptance, 2026-12-03 — the chain is
    /// pinned by `the_win_chain_starts_the_next_listed_level_on_its_
    /// own_card`, the menu edge at the last listed chapter.
    pub(crate) fn level_chain_on(&mut self) {
        log::info!("the level's end has played: the game asks the catalog for the next");
        self.world.sound.stop_music();
        // The run stands on a level BY ITS SLUG — `Args::slug`, stamped
        // once at launch and restamped by every `start_level` — and the
        // chain follows that identity, never the spelling of the path
        // the bundle was opened with. A run with no slug is a raw
        // `--assets` bundle the catalog does not list: no place in the
        // order, so no next.
        if let Some(slug) = self.app.args.slug.clone() {
            // The ending HAS been seen — this is the one edge that
            // knows it — so the level counts as finished for the map:
            // its arrow stays, and the next level's unlocks (the
            // user's shape, 2026-12-02: "finishing levels unlock new
            // arrows to next levels"). And the lives the interface
            // counted here are what the NEXT chapter starts with
            // (asked the same day: "if i finish zaria 1 with 2 lives
            // zaria 2 starts with 2 lives"), as are the scepters the
            // run held at this ending (asked 2026-12-05: "bulawa
            // should be passed to next levels") — except while the
            // unlock-all word stands, which asks every chapter to
            // start at the shipped count and writes no carry, so what
            // the run saved before the word stands untouched.
            let (left, kept) = (
                if self.app.launch.unlock_all { None } else { Some(self.world.lives) },
                if self.app.launch.unlock_all { None } else { Some(self.world.berlo) },
            );
            self.progress.win(&slug, left, kept);
            self.keep_map_memory();
        }
        let next =
            self.app.args.slug.as_deref().and_then(|slug| {
                levels::Catalog::load().ok().and_then(|catalog| levels::next(&catalog, slug).cloned())
            });
        match next {
            Some(level) if self.start_level(&level) => {}
            // No next, or a next that would not load: the menu,
            // which lists what CAN be played and says so.
            _ => self.show_menu(),
        }
    }

    /// Whether the run is standing on its level's ending: a departure
    /// running, the level's own change-word raised, or either done and
    /// not yet let go. Every mode
    /// honours it — the level's own last animation plays out even
    /// under a step target — and no pinned scenario reaches it,
    /// because none of them beats the level's last animal.
    pub(crate) fn ending_level(&self) -> bool {
        matches!(self.run, RunState::LevelEnd { .. })
    }

    /// Whether this launch may frame the game with films: only a
    /// start of the game itself. A `--script` or `--steps` run is a
    /// measurement of the level — its pinned pictures must not move
    /// — unless the hidden `--films-always` asks for the chain.
    pub(crate) fn plays_films(&self) -> bool {
        self.app.args.films_always || (self.app.args.script.is_none() && self.app.args.steps.is_none())
    }

    /// Stand the GAME's boot screens in front of the window: the
    /// chain's first file (the `.IS` the pinned reader decodes
    /// byte-exactly — carried by the screens bundle, raw `--data` only
    /// without it), presented by its OWN audio clock like every
    /// film here — and spoken by it too: the sound of these films is
    /// INSIDE their own files (the codec's `ESC` regions carry the
    /// PCM), and the chain stands on its own mixer to say them
    /// (`sound::Sound::open_screen`). This law was set straight on
    /// 2026-12-02 ("logo and intro are not silent be construction" —
    /// an earlier claim of silence here, retracted, was read off no
    /// record at all; the pinned reader and the shipped game's own
    /// cutscene path both carry the audio). A file that will not parse
    /// is passed over with a word, and an empty chain opens on the
    /// menu.
    pub(crate) fn start_boot_screens(&mut self, audio: &crate::config::Audio) {
        self.boot_sound = crate::sound::Sound::open_screen(self.app.args.mute, audio);
        let queue = menu::chain(self.app.args.screens.as_path(), self.app.args.data.as_path());
        if queue.is_empty() {
            self.show_menu();
            return;
        }
        self.run = RunState::BootScreens { queue, film: None };
        self.next_boot();
    }

    /// Ask for the next boot screen: the first queue entry that
    /// decodes stands; when none remain, the menu takes the window.
    pub(crate) fn next_boot(&mut self) {
        let RunState::BootScreens { queue, film } = &mut self.run else {
            return;
        };
        film.take();
        while let Some(path) = queue.first().cloned() {
            queue.remove(0);
            let bytes = match std::fs::read(&path) {
                Ok(bytes) => bytes,
                Err(cause) => {
                    log::warn!("the boot screen {} is not there: {cause}", path.display());
                    continue;
                }
            };
            let name = path.file_stem().map(|stem| stem.to_string_lossy().to_lowercase()).unwrap_or_default();
            let Ok(stream) = is::Stream::parse(&bytes) else {
                log::warn!("the boot screen {} does not parse: passing", path.display());
                continue;
            };
            let (width, height) = (stream.width, stream.height);
            let Ok(movie) = stream.decode() else {
                log::warn!("the boot screen {} does not decode: passing", path.display());
                continue;
            };
            // The movie speaks with the sound inside its own file. It is
            // asked before the first frame stands, like every film here,
            // so picture and PCM start on one beat.
            let movie = std::sync::Arc::new(movie);
            let mut player = films::FilmPlayer::new(&name, width, height, std::sync::Arc::clone(&movie));
            let Some(first) = player.first_rgba() else {
                log::warn!("the boot screen {} has no frames: passing", path.display());
                continue;
            };
            self.boot_sound.play_film(&name, &movie.audio, movie.channels);
            let Some(renderer) = &mut self.app.renderer else {
                return;
            };
            let tex = match self.app.film_tex {
                Some((tex, tex_width, tex_height)) if tex_width == width && tex_height == height => {
                    renderer.update_rgba(tex, first);
                    tex
                }
                _ => renderer.upload_rgba(&name, width as u32, height as u32, first),
            };
            self.app.film_tex = Some((tex, width, height));
            log::info!("the film {name} starts: the game's own boot screen");
            *film = Some(player);
            return;
        }
        self.show_menu();
    }

    /// One frame of a boot screen: re-present as its clock turns,
    /// draw it into the whole window on black, and when its blocks
    /// are done ask for the next.
    pub(crate) fn frame_boot(&mut self) {
        if let RunState::BootScreens { film, .. } = &mut self.run
            && let Some(player) = film.as_mut()
            && let Some(rgba) = player.next_rgba()
            && let (Some(renderer), Some((tex, _, _))) = (self.app.renderer.as_mut(), self.app.film_tex)
        {
            renderer.update_rgba(tex, rgba);
        }
        let over = match &self.run {
            RunState::BootScreens { film, .. } => film.as_ref().is_some_and(|player| player.finished()),
            _ => false,
        };
        let (Some(window), Some(surface), Some((tex, film_width, film_height))) =
            (self.app.window.clone(), &self.app.surface, self.app.film_tex)
        else {
            return;
        };
        let size = window.inner_size();
        let (rect, (surface_width, surface_height)) = frame_for(None, self.app.zoom, size.width, size.height);
        let camera = Camera::new(0.0, 0.0, surface_width, surface_height);
        let [dst_left, dst_top, dst_width, dst_height] =
            films::fit(film_width as f32, film_height as f32, surface_width, surface_height);
        let mut sprites: Vec<Sprite> = Vec::new();
        if let Some(black) = self.app.black_tex {
            sprites.push(Sprite {
                tex: black,
                src: [0, 0, 1, 1],
                dst: [0.0, 0.0, surface_width, surface_height],
                mode: SpriteMode::Normal,
            });
        }
        sprites.push(Sprite {
            tex,
            src: [0, 0, film_width as u32, film_height as u32],
            dst: [dst_left, dst_top, dst_width, dst_height],
            mode: SpriteMode::Normal,
        });
        if let Some(renderer) = self.app.renderer.as_mut() {
            match renderer.begin_frame(surface) {
                Ok(frame) => {
                    renderer.draw_to_window(&frame, &rect, &camera, &sprites);
                    renderer.end_frame(frame);
                }
                Err(FrameUnavailable::Outdated | FrameUnavailable::Lost | FrameUnavailable::Skipped) => {}
            }
        }
        if over {
            self.skip_boot("ended");
        }
    }

    /// A boot screen is down — its blocks ran out, or a key took it.
    /// The next asks; the chain's end is the menu. Taking the screen
    /// down stops its voice too: a skipped film does not finish its
    /// sound over the next picture.
    pub(crate) fn skip_boot(&mut self, how: &str) {
        let RunState::BootScreens { film, .. } = &mut self.run else {
            return;
        };
        if let Some(player) = film.take() {
            self.boot_sound.stop_film(&player.name);
            log::info!("the boot screen {} {how}", player.name);
        }
        self.next_boot();
    }

    /// Put the GAME's own map in front of the window: the level list
    /// is read from the catalog at that moment — what is playable
    /// right now, no more and no less (`menu`) — and the map wears
    /// its own pictures, read once from the game's `ANIMACJE` records
    /// (`paint_menu`; the map is the game's, not a level's, so no
    /// bundle carries it and no reopening re-reads it). An empty or
    /// unreadable catalog is impossible at this point (`main` already
    /// answered from it); a level whose arrow art will not read keeps
    /// its arrow, drawn plain with its name, because a listed level
    /// is playable whatever picture it carries.
    pub(crate) fn show_menu(&mut self) {
        // The boot chain's speakers are let go here: the menu plays no
        // sound of its own, and the next mixer to be asked belongs to a
        // level.
        self.boot_sound = crate::sound::Sound::default();
        // And the level's speakers stand down with it. A menu plays no
        // sound of its own, so EVERYTHING the level asked to stand — its
        // tune, the nearest waterfall, and a walkman still running when
        // its ask screen answered yes (the user, 2026-12-03: "walkman
        // music keeps playing in the main menu after leaving play") —
        // belongs to the level the run just left. The radio's asking
        // state goes with it: a pending song would answer a menu that
        // no longer hears a world. The edges above may have stopped the
        // tune already; `stop_music` and `stand_all_off` are nothing
        // twice.
        self.world.walkman_song = None;
        self.world.walkman_ask = None;
        self.world.walkman_asked = false;
        self.world.sound.stop_music();
        self.world.sound.stand_all_off();
        let catalog = match levels::Catalog::load() {
            Ok(catalog) => catalog,
            Err(cause) => {
                // Reachable for exactly one launch: `main` reads the
                // catalog only when `--assets` is absent, so a raw-
                // bundle win from a checkout without `config/catalog.ron`
                // gets here. No list, no menu to stand on: the window's
                // law for an end that cannot be framed — let go.
                log::warn!("{cause}: the game lets go of the window instead");
                self.run = RunState::Ended;
                return;
            }
        };
        let entries: Vec<menu::Entry> = catalog
            .levels
            .iter()
            .map(|listed| menu::Entry {
                slug: listed.slug.clone(),
                name: listed.name.clone(),
                bundle: listed.path.clone(),
            })
            .collect();
        self.paint_menu(&entries);
        log::info!(
            "the game's menu: {}",
            entries.iter().map(|entry| entry.name.as_str()).collect::<Vec<_>>().join(", ")
        );
        self.run = RunState::Menu(MenuFrame {
            entries,
            cursor: 0,
            corners: false,
            held: 0.0,
            pointer: None,
            held_ask: None,
            screen_was: None,
            asked: false,
            screen: None,
        });
        // The map draws its own pointer (the records' `MOUSE.SEQ`);
        // the system's would stand beside it twice.
        if let Some(window) = &self.app.window {
            window.set_cursor_visible(false);
        }
    }

    /// Whether the run has anything to hear at all: both bars at silence.
    /// That is the one case no device is opened for — which is exactly
    /// what the launch's `--mute` word means, arrived at from the command
    /// line (`Game::empty`) and kept in step from here.
    fn audio_muted(&self) -> bool {
        self.music_volume == 0 && self.effects_volume == 0
    }

    /// The volumes reach the mixer that owns the speakers now — the
    /// level's if one stands, the boot chain's while the chain does — and
    /// the launch's mute word is put where the volumes say it is, so what
    /// comes next opens a device the same way.
    pub(crate) fn sync_audio(&mut self) {
        let (music, effects) = (menu::slider_gain(self.music_volume), menu::slider_gain(self.effects_volume));
        self.world.sound.set_gains(music, effects);
        self.boot_sound.set_gains(music, effects);
        self.app.args.mute = self.audio_muted();
    }

    /// The one way a NEW level is started — from the menu or from
    /// the previous level's end, the same two calls P3 pinned as
    /// the level switch — and whether it stood. The run puts itself
    /// on it, by slug and bundle together so the two can never point
    /// at different levels, and opens it the way the game opens one:
    /// its own title card, its tune with the card down.
    pub(crate) fn start_level(&mut self, level: &levels::Level) -> bool {
        // What this chapter starts with, when the run's own map memory
        // says so: the lives the chapter before it left at its ending
        // (`menu::carry_for`) and the scepters it held then
        // (`menu::kept_for`). The command's `--lives` still outranks
        // the lives it carries, and the unlock-all word asks for none of
        // it.
        let carry = self.carried_into(&level.slug);
        self.open_level(level, carry)
    }

    fn open_level(&mut self, level: &levels::Level, carry: Carry) -> bool {
        // The world's own cursor law: no map-drawn pointer here.
        if let Some(window) = &self.app.window {
            window.set_cursor_visible(true);
        }
        self.app.args.slug = Some(level.slug.clone());
        self.app.args.assets = Some(level.path.clone());
        let loaded = {
            let Some(renderer) = &mut self.app.renderer else { return false };
            World::load(&self.app.args, &self.app.launch, renderer, carry)
        };
        match loaded {
            Ok(world) => {
                if let (Some(window), Some(loaded_level)) = (&self.app.window, &world.level) {
                    window.set_title(&format!("Lew Leon — {}", loaded_level.manifest.level.name));
                }
                self.world = world;
                // The run has now BEGUN this level: the map's memory
                // of the run (`menu::Progress`) is written at this one
                // edge — from an arrow or the chain, every real level
                // start goes through here; a corner RESTART never
                // starts, it sets this memory down.
                self.progress.start(&level.slug);
                self.keep_map_memory();
                // Presses and releases are swallowed while the frame
                // owns the window, so a key held at a death or at the
                // menu would still be "held" inside the new level and
                // a one-shot latch belongs to the run that ended.
                // Every held key and latch starts clear, exactly as a
                // fresh launch has them.
                self.left_held = false;
                self.up_held = false;
                self.down_held = false;
                self.right_held = false;
                self.jump_held = false;
                self.use_held = false;
                self.jump_latch = false;
                self.equip_latch = false;
                self.use_latch = false;
                self.throw_latch = false;
                self.run = RunState::Playing;
                self.sync_audio();
                self.show_title();
                true
            }
            Err(err) => {
                log::error!("{} does not load: {err:#}", level.name);
                false
            }
        }
    }

    /// The run's own continuation, answered TAK: one kept `berlo` is spent
    /// and the lion goes back to the spot the level marked, on the level's
    /// starting lives. Asked 2026-12-05 as "if player press yes should
    /// start level again with 5 lives and lost berlo", and re-asked at the
    /// picture the same day: "after chose yes to continue on use buawa lion
    /// should back to last checkpoint with 5 lives" — that second ask is
    /// what this answers, and it supersedes the first's "at its beginning".
    ///
    /// The return is the one a spent life already makes — `world.checkpoint`
    /// is the spot the last crown marked, and `lose_a_life` stands him
    /// there with his energy back — with the two things the bought chance
    /// owns: the count the interface holds goes back to the level's own
    /// starting number (`tunables.start_lives`, the same number every other
    /// beginning stands on) and NO life is paid for the return. The level
    /// itself is not restarted: what the run already did — a crocodile
    /// beaten, a plant grown, fruit taken — stays done, because the chance
    /// buys is a chance to go ON, not a replay of the level. A run with no
    /// lion in the world has nowhere to stand up again, and its answer is
    /// the map, exactly as a NIE is — which is why this says whether the
    /// lion stands: the caller is the screen's own answering table, and
    /// only a run that goes on has its ask taken down.
    pub(crate) fn continue_the_run(&mut self) -> bool {
        let kept = self.world.berlo.saturating_sub(1);
        let (at, back) = (self.world.checkpoint, self.world.tunables.start_lives);
        if self.world.lion.is_none() {
            log::warn!("the ask was answered tak with no lion standing in the level: the map takes him");
            self.hand_him_to_the_menu();
            return false;
        }
        self.world.berlo = kept;
        self.world.lives = back;
        if let Some(lion) = self.world.lion.as_mut() {
            lion.respawn(at.0, at.1);
            lion.restore_energy();
        }
        log::info!(
            "the continuation ask was answered tak: one berlo spent, {kept} kept — the lion stands again at the marked spot ({:.0},{:.0}) on {back} lives, the level as it stood",
            at.0,
            at.1
        );
        true
    }

    /// Put the level's OWN green title card in front of the window:
    /// the cooked still, as large as fits with its authored shape,
    /// centred — the same fit the films keep. The level waits
    /// (nothing steps while the card stands, see `frame`); the card
    /// comes down on its beat or on any key, and the level's tune
    /// comes up with it gone, exactly as with a film.
    pub(crate) fn show_title(&mut self) {
        let Some(level) = self.world.level.as_ref() else { return };
        let Some(png) = level.manifest.title.as_ref().map(|card| card.png.clone()) else {
            log::info!("no title card in the bundle: the game opens unframed");
            return;
        };
        // The card travels with its own bundle, so naming the level
        // here is naming which card the window took — the question the
        // second level's acceptance asks (2026-12-03).
        let name = level.manifest.level.name.clone();
        let path = self.app.args.bundle().join(&png);
        let card_image = match image::open(&path) {
            Ok(card_image) => card_image.to_rgba8(),
            Err(cause) => {
                log::warn!("the title card {png} does not open: {cause}");
                return;
            }
        };
        let (card_width, card_height) = card_image.dimensions();
        let Some(renderer) = &mut self.app.renderer else {
            return;
        };
        let tex = renderer.upload_rgba("title", card_width, card_height, &card_image.into_raw());
        log::info!("the level's title card stands: {name} {png} at {card_width}x{card_height}");
        self.run = RunState::TitleCard(TitleShow { tex, width: card_width, height: card_height, held: 0.0 });
    }

    /// The title card's frame: the still drawn into the whole window
    /// like a film's presentation, and ended when its beat has run —
    /// the only clock a still can have is the wall's.
    pub(crate) fn frame_title(&mut self, dt: f32) {
        let RunState::TitleCard(show) = &mut self.run else { return };
        show.held += dt;
        let (tex, card_width, card_height) = (show.tex, show.width, show.height);
        let over = show.held >= self.app.launch.title_beat;
        let (Some(window), Some(renderer), Some(surface)) =
            (self.app.window.clone(), &mut self.app.renderer, &self.app.surface)
        else {
            return;
        };
        let size = window.inner_size();
        let (rect, (surface_width, surface_height)) =
            frame_for(whole_level(&self.app.args, self.world.level.as_ref()), self.app.zoom, size.width, size.height);
        let [dst_left, dst_top, dst_width, dst_height] =
            films::fit(card_width as f32, card_height as f32, surface_width, surface_height);
        let camera = Camera::new(0.0, 0.0, surface_width, surface_height);
        // BLACK first, the whole picture: the card's own screen is a
        // black one, and the band this picture's shape leaves beside
        // the card belongs to that screen, not to the level underneath.
        let card = Sprite {
            tex,
            src: [0, 0, card_width, card_height],
            dst: [dst_left, dst_top, dst_width, dst_height],
            mode: SpriteMode::Normal,
        };
        let sprites: Vec<Sprite> = match self.app.black_tex {
            Some(black) => {
                vec![
                    Sprite {
                        tex: black,
                        src: [0, 0, 1, 1],
                        dst: [0.0, 0.0, surface_width, surface_height],
                        mode: SpriteMode::Normal,
                    },
                    card,
                ]
            }
            None => vec![card],
        };
        match renderer.begin_frame(surface) {
            Ok(frame) => {
                renderer.draw_to_window(&frame, &rect, &camera, &sprites);
                renderer.end_frame(frame);
            }
            Err(FrameUnavailable::Outdated | FrameUnavailable::Lost | FrameUnavailable::Skipped) => {}
        }
        if over {
            self.finish_title("has been read");
        }
    }

    /// The title card is down — its beat ran, or a key took it. The
    /// level's tune starts with the level it was holding back.
    pub(crate) fn finish_title(&mut self, how: &str) {
        if matches!(self.run, RunState::TitleCard(_)) {
            self.run = RunState::Playing;
            log::info!("the level's title card {how}");
            if self.music_on {
                self.world.sound.play_music();
            }
        }
    }

    /// Start the bundle's film for a role, if it carries one: decode
    /// it with the pinned reader, hand its audio to the level's mixer
    /// as one voice that ends with the film, put its first
    /// presentation in the window, and let the player's clock run.
    /// The level's tune stands down while the film speaks.
    pub(crate) fn start_film(&mut self, role: &str) {
        let Some(file) = self
            .world
            .level
            .as_ref()
            .and_then(|level| level.manifest.films.iter().find(|film_record| film_record.role == role))
            .map(|film_record| film_record.file.clone())
        else {
            log::info!("no {role} film in the bundle: the game runs unframed");
            return;
        };
        let path = self.app.args.bundle().join(&file);
        let Ok(bytes) = std::fs::read(&path) else {
            log::warn!("the film {file} is not where the bundle says: playing nothing");
            return;
        };
        let Ok(stream) = is::Stream::parse(&bytes) else {
            log::warn!("the film {file} does not parse: playing nothing");
            return;
        };
        let (width, height) = (stream.width, stream.height);
        let Ok(movie) = stream.decode() else {
            log::warn!("the film {file} does not decode: playing nothing");
            return;
        };
        let name = file.rsplit('/').next().unwrap_or(&file).trim_end_matches(".is").to_owned();
        let seconds: f64 = movie.frames.iter().map(|frame| u64::from(frame.hold.max(1)) as f64 / 70.0).sum();
        log::info!("the film {name} starts: {} presentations over {seconds:.1} s of film", movie.frames.len(),);
        let movie = std::sync::Arc::new(movie);
        self.world.sound.stop_music();
        if !self.app.args.mute {
            self.world.sound.play_film(&name, &movie.audio, movie.channels);
        }
        let mut player = films::FilmPlayer::new(&name, width, height, movie);
        let Some(first) = player.first_rgba() else {
            log::warn!("the film {name} has no frames: playing nothing");
            return;
        };
        let Some(renderer) = &mut self.app.renderer else {
            return;
        };
        let tex = match self.app.film_tex {
            Some((tex, tex_width, tex_height)) if tex_width == width && tex_height == height => {
                renderer.update_rgba(tex, first);
                tex
            }
            _ => renderer.upload_rgba(&name, width as u32, height as u32, first),
        };
        self.app.film_tex = Some((tex, width, height));
        // The player belongs to the state that can stand a film.
        if let RunState::LevelEnd { film, .. } = &mut self.run {
            *film = Some(player);
        }
    }

    /// The film's own frame: re-present as its clock turns, draw it
    /// into the whole window, and end it when its audio is done. The
    /// level underneath is untouched — a film borrows the window, not
    /// the world. Only a level's OWN named film is triggered, by that
    /// level's win (its SEP flight to the credits); `KONIEC` rides the
    /// bundle for the GAME's end, which this build does not reach
    /// (2026-11-30, the user: no end-of-game film after this level).
    pub(crate) fn frame_film(&mut self) {
        let RunState::LevelEnd { film, .. } = &mut self.run else { return };
        if let Some(player) = film.as_mut()
            && let Some(rgba) = player.next_rgba()
            && let (Some(renderer), Some((tex, _, _))) = (&mut self.app.renderer, self.app.film_tex)
        {
            renderer.update_rgba(tex, rgba);
        }
        let over = film.as_ref().is_some_and(films::FilmPlayer::finished);
        let (Some(window), Some(renderer), Some(surface), Some((tex, _, _)), Some((film_width, film_height))) = (
            self.app.window.clone(),
            &mut self.app.renderer,
            &self.app.surface,
            self.app.film_tex,
            film.as_ref().map(films::FilmPlayer::size),
        ) else {
            return;
        };
        let size = window.inner_size();
        let (rect, (surface_width, surface_height)) =
            frame_for(whole_level(&self.app.args, self.world.level.as_ref()), self.app.zoom, size.width, size.height);
        let [dst_left, dst_top, dst_width, dst_height] =
            films::fit(film_width as f32, film_height as f32, surface_width, surface_height);
        let camera = Camera::new(0.0, 0.0, surface_width, surface_height);
        let sprites = [Sprite {
            tex,
            src: [0, 0, film_width as u32, film_height as u32],
            dst: [dst_left, dst_top, dst_width, dst_height],
            mode: SpriteMode::Normal,
        }];
        match renderer.begin_frame(surface) {
            Ok(frame) => {
                renderer.draw_to_window(&frame, &rect, &camera, &sprites);
                renderer.end_frame(frame);
            }
            Err(FrameUnavailable::Outdated | FrameUnavailable::Lost | FrameUnavailable::Skipped) => {}
        }
        if over {
            self.finish_film("ended");
        }
    }

    /// A film is over — its audio ran out, or a key skipped it. The
    /// level's tune comes back with the level — except after the
    /// level's OWN ending film: there the game is letting go, and a
    /// frame of tune before the window closes is not a thing to hear.
    pub(crate) fn finish_film(&mut self, how: &str) {
        let RunState::LevelEnd { asked, film } = &mut self.run else { return };
        if let Some(player) = film.take() {
            log::info!("the film {} {how}", player.name);
            self.world.sound.stop_film(&player.name);
        }
        // A film that is NOT the level's ending hands the tune back
        // with the level; after the ending the game is letting go.
        if self.music_on && !*asked {
            self.world.sound.play_music();
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    use crate::config::Args;
    use clap::Parser;
    use ll_render::Renderer;
    use std::path::Path;

    /// The shipped catalog's one entry: the level a started run
    /// stands on, named the way the catalog names it.
    pub(crate) fn zaria_01() -> levels::Level {
        levels::Level { slug: "zaria-01".into(), name: "ZARIA.01".into(), path: "assets_cooked/zaria-01".into() }
    }
    /// The entry after it — listed since the level's acceptance,
    /// 2026-12-03 — for the tests that stand at the last chapter.
    pub(crate) fn zaria_02() -> levels::Level {
        levels::Level { slug: "zaria-02".into(), name: "ZARIA.02".into(), path: "assets_cooked/zaria-02".into() }
    }
    /// The menu is the catalog (P5 task 2, the catalog law): the
    /// entries behind the arrows are exactly the listed levels —
    /// names, bundles — in the order the file has them, every listed
    /// level has its name drawn for the map, every offered corner its
    /// word, and the cursor's law is the `menu` module's. Built
    /// through the real renderer only to upload the map's pictures;
    /// the list itself never touches them.
    #[test]
    fn the_menu_rows_are_exactly_the_registered_levels() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // the map uploads need an adapter, like `belt_bundle`
        };
        // The catalog is read where it stands — the workspace root,
        // the same cwd every recipe and the game itself run from.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let catalog = levels::Catalog::load().expect("the shipped catalog loads");
        let expected: Vec<(&str, &str)> =
            catalog.levels.iter().map(|level| (level.slug.as_str(), level.name.as_str())).collect();
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        game.show_menu();
        let RunState::Menu(menu_state) = &game.run else {
            panic!("a bare launch stands on the menu");
        };
        let got: Vec<(&str, &str)> =
            menu_state.entries.iter().map(|entry| (entry.slug.as_str(), entry.name.as_str())).collect();
        assert_eq!(got, expected, "implemented means listed");
        let paint = game.app.menu_paint.as_ref().expect("the map painted once");
        // The map carries a slot for every listed level — and when the
        // records stand where they are (the local copy of `data/`), it
        // carries the chapters they name too: the map is the game's
        // chapters, never fewer than the list (`menu::read_art`).
        assert!(paint.arrows.len() >= expected.len(), "every listed level has its arrow and name for the map");
        assert_eq!(paint.words.len(), menu::CORNERS.len(), "every corner of the map has its word");
        // And the cursor walks the standing group (the `menu` law,
        // on the real list): wrapping an equal number of times stands
        // back at the start.
        game.menu_cursor(false);
        game.menu_cursor(true);
        let RunState::Menu(menu_state) = &game.run else { panic!("still the menu") };
        assert_eq!(menu_state.cursor, 0, "wrapping an equal number of times is standing still");
    }

    /// The chain edge of a win at the LAST listed level: the ending
    /// has been seen, the catalog lists nothing after it, so the MAIN
    /// MENU takes the run. (The chain that DOES continue — the win at
    /// the level before — is the test below, on the real catalog since
    /// ZARIA.02 was accepted 2026-12-03 and RAN.01 2026-12-07.) The
    /// test stands on the LAST entry the catalog carries, whatever that
    /// is today: the rule it pins is "nothing after it", not a level
    /// name. The win is also the map's memory: the level counts as
    /// finished, and the menu it returns to is a real menu, the same
    /// level standing there named and startable again.
    #[test]
    fn a_finished_level_with_no_next_returns_to_the_menu() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let catalog = levels::Catalog::load().expect("the shipped catalog loads");
        let last = catalog.levels.last().expect("the shipped catalog lists a last chapter").clone();
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        assert!(game.start_level(&last), "the last listed chapter starts");
        game.level_chain_on();
        assert!(matches!(game.run, RunState::Menu(_)), "no next in the catalog: the menu lists what CAN be played");
        assert!(game.progress.ever_started(), "the map remembers the run started this level");
        let slugs: Vec<String> = catalog.levels.iter().map(|level| level.slug.clone()).collect();
        assert!(game.progress.wins().contains(&last.slug), "the ending is remembered");
        assert_eq!(
            menu::unlocked(&slugs, game.progress.wins()),
            1,
            "the map reaches a prefix of the order and nothing else: winning the LAST chapter alone\n             \u{2014} the one before it unfinished \u{2014} still stands only the first"
        );
        // And the menu it returns to still works: the same level the
        // run just finished stands there, startable again.
        game.menu_confirm();
        assert!(
            matches!(game.run, RunState::TitleCard(_) | RunState::Playing),
            "the menu a win returns to is a real menu"
        );
    }

    /// The win chain, on the REAL catalog: beating ZARIA.01 starts
    /// the entry after it — ZARIA.02 — which opens on its OWN title
    /// card (the cooked `title/title.png` of its bundle, shown by
    /// `start_level`), and starts it on the lives the chapter before
    /// ended with. Asked 2026-11-30 ("skipped until the menu and
    /// ZARIA.02 exist"), stood on two real chapters from ZARIA.02's
    /// acceptance (2026-12-03) and on three since RAN.01's
    /// (2026-12-07) and on four since ENA.03's (2026-12-12) — and it
    /// walks the catalog's own order instead of
    /// naming chapters, because the rule it pins is the chain at EVERY
    /// listed chapter: a fourth chapter joins it by being listed, and
    /// the LAST listed chapter is the other test's, the one that ends
    /// at the menu. The windowed half of this — the card standing in
    /// front of a real window — is `opening_flow`'s launch test; here
    /// the chain, the identity and the carry are the question.
    #[test]
    fn the_win_chain_starts_the_next_listed_level_on_its_own_card() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let save = std::env::temp_dir().join("leo-chain-own-card.ron");
        let _ = std::fs::remove_file(&save);
        let catalog = levels::Catalog::load().expect("the shipped catalog");
        assert!(catalog.levels.len() >= 2, "the chain needs a chapter after the one it starts on");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute", "--save", save.to_str().unwrap()]));
        game.app.renderer = Some(renderer);
        game.framed_start = true; // a start of the game, not a measurement: the chain's own conditions
        assert!(game.start_level(&catalog.levels[0]), "the first listed chapter starts");
        game.world.lives = 2;
        // Ask the chain at each chapter in turn, the catalog's own order:
        // every answer is the entry the catalog names next — that entry's
        // own level, on its own card — and every one starts on the lives
        // the chapter before left. Today that walk is ZARIA.01 →
        // ZARIA.02 → ENA.03 → RAN.01 (the owner's flow order of
        // 2026-12-17), and the lives are carried across all four.
        for at in 0..catalog.levels.len() - 1 {
            let next = &catalog.levels[at + 1];
            game.level_chain_on();
            assert_eq!(
                game.app.args.slug.as_deref(),
                Some(next.slug.as_str()),
                "the chain followed the catalog's order"
            );
            let loaded = game.world.level.as_ref().expect("the next level loaded");
            assert_eq!(loaded.manifest.level.name, next.name, "and it is the level the catalog names next");
            assert!(
                matches!(game.run, RunState::TitleCard(_)),
                "the chained level opens on its OWN card — `start_level` shows it"
            );
            assert_eq!(game.world.lives, 2, "the chapter after starts on the lives the chapter before left with");
        }
        // The written memory says the same from a new process: every
        // chapter the chain walked stands the arrow after it, the last
        // chapter's arrow stands, and that last chapter carries the two
        // lives across the whole order.
        let slugs: Vec<String> = catalog.levels.iter().map(|level| level.slug.clone()).collect();
        let last = slugs.len() - 1;
        let written = menu::Progress::read_from(&save);
        assert_eq!(written.wins(), &slugs[..last], "each ending is the map's memory now");
        assert!(
            menu::stands(slugs.len(), &slugs, &written, false).contains(&last),
            "with every chapter before it finished the last chapter's arrow stands"
        );
        assert_eq!(
            menu::answer(last, &slugs, &written, false),
            menu::Answer::Play(last),
            "and asking that chapter answers with the level, not a locked map"
        );
        assert_eq!(
            menu::carry_for(&slugs, &written, &slugs[last], false),
            Some(2),
            "carried across processes, by the file alone"
        );
        let _ = std::fs::remove_file(&save);
    }

    /// The chain's END is the menu (the exit phrase's middle edge,
    /// not a dead file): with no screens bundle and a `--data` whose
    /// one boot screen does
    /// not parse, the screen is passed over with a word and the
    /// chain's end stands the menu over the catalog.
    #[test]
    fn the_end_of_the_boot_chain_is_the_menu() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let dir = std::env::temp_dir().join("leo-bogus-boot-chain");
        std::fs::create_dir_all(&dir).expect("a temp data dir");
        std::fs::write(dir.join("LOGO.IS"), b"not a film").expect("write the bogus screen");
        let mut game = Game::empty(Args::parse_from([
            "ll-game",
            "--mute",
            "--screens",
            "no-such-screens-bundle",
            "--data",
            dir.to_str().unwrap(),
        ]));
        game.start_boot_screens(&crate::config::Audio::default());
        assert!(matches!(game.run, RunState::Menu(_)), "the unparseable screen is passed over and the menu stands");
    }
    /// P3's Exit, made checkable: a level comes and goes while the
    /// window is nowhere in the picture. `World::load` asks a
    /// renderer and a zoom — not an `App`, not a window — and the
    /// second load is the point: the first `World` owned nothing the
    /// next one needs. A level switch (the menu, P5) is exactly these
    /// two calls with the window standing outside them.
    #[test]
    fn a_level_comes_and_goes_with_the_window_nowhere_in_it() {
        let Ok(mut renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        // `--mute`: loading a level opens its sound bank like the
        // game does; a unit test has no business asking for a device.
        let args = Args::parse_from(["ll-game", "--assets", dir.to_str().unwrap(), "--mute"]);
        let first = World::load(&args, &Launch::default(), &mut renderer, Default::default())
            .expect("the level loads offscreen");
        assert!(first.level.is_some() && first.lion.is_some() && first.terrain.is_some());
        assert!(!first.creatures.is_empty(), "the level's animals come with it");
        let animals = first.creatures.len();
        drop(first);
        let again = World::load(&args, &Launch::default(), &mut renderer, Default::default())
            .expect("a second load through the SAME renderer");
        assert_eq!(again.creatures.len(), animals, "one level reads the same every time");
        // And the renderer stands on, ready for the next picture.
        let _keep = renderer.upload_rgba("the-renderer-stands", 1, 1, &[0, 0, 0, 255]);
    }
}
