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
//! until 2026-12-01.)

use std::path::PathBuf;
use std::time::Instant;

use anyhow::Result;
use ll_format::is;
use ll_render::{Camera, FrameUnavailable, Sprite, SpriteMode};
use winit::event_loop::ActiveEventLoop;

use crate::config::{DEFAULT_SAVE, Launch};
use crate::inputs::Script;
use crate::state::{
    ArrowPaint, Game, MenuFrame, MenuPaint, OptionValue, Options, Paint, RunState, ScreenPaint, TitleShow, ValuePaint,
    WordPaint,
};
use crate::view::{frame_for, whole_level};
use crate::world::World;
use crate::{App, films, levels, menu};

/// Whether one arrow stands chosen (the cursor's ask, from keys or
/// pointer), whether the run has begun (the invitation law), and the
/// blink clock's half — what an arrow shows and when.
struct Press {
    chosen: bool,
    invitation: bool,
    blink: bool,
}

/// The map's place in the window: the band its authored 320×200 shape
/// fits and the scale it is drawn at. Every placement below speaks the
/// map's space through it.
struct Band {
    x0: f32,
    y0: f32,
    s: f32,
}

/// The navigable rows of a screen: one per option, plus the back row
/// every screen ends with. The credits are read, not set — its only
/// row is the one that closes it.
fn screen_rows(screen: menu::Screen) -> usize {
    match screen {
        // The switches, then the form's own two bottom words — OK and
        // ANULUJ are rows of the screen's group, walked and clicked like
        // the switches, because the original drew them as its answer to
        // that screen.
        menu::Screen::Opcje => menu::OPTION_ITEMS.len() + menu::SCREEN_BUTTONS,
        menu::Screen::Autorzy => 1,
    }
}

/// Upload one composed picture of the map as a window-side `Paint`,
/// anchor and all: every placed menu picture keeps the record's own
/// place.
fn up(renderer: &mut ll_render::Renderer, name: &str, c: &menu::Composed) -> Paint {
    Paint {
        tex: renderer.upload_rgba(name, c.w as u32, c.h as u32, &c.rgba),
        w: c.w as u32,
        h: c.h as u32,
        anchor: c.anchor,
    }
}

/// A word the records do not carry, drawn from the sheet `menu`
/// authored and uploaded like any other picture.
fn sheet_word(renderer: &mut ll_render::Renderer, name: &str, text: &str) -> Paint {
    up(renderer, name, &menu::label(text, 2).expect("the sheet draws every word the menu and its screens write"))
}

/// The corner words: the records' pair where the record is, the same
/// word from the sheet where it is not — the map never hides a corner
/// for want of a picture.
fn words_paint(renderer: &mut ll_render::Renderer, art: &menu::Art) -> Vec<WordPaint> {
    art.words
        .iter()
        .enumerate()
        .map(|(i, w)| WordPaint {
            plain: w.plain.as_ref().map(|c| up(renderer, &format!("menu-word-{i}-plain"), c)),
            emphasis: w.emphasis.as_ref().map(|c| up(renderer, &format!("menu-word-{i}-bold"), c)),
            label: sheet_word(renderer, &format!("menu-word-{i}-label"), &menu::CORNERS[i].word().to_uppercase()),
        })
        .collect()
}

/// The chapter arrows, one entry per chapter the map HAS: the record's
/// three drawn frames where the record is. The sheet label stands
/// where the record is not, and is named by the catalog. An
/// uncompiled chapter whose record IS present needs no label — its
/// `name` art (the record's own cursive) draws it. A chapter with
/// neither record nor catalog entry has no name to draw and `label`
/// is None, so it simply draws nothing rather than a name this engine
/// invented.
fn arrows_paint(renderer: &mut ll_render::Renderer, art: &menu::Art, entries: &[menu::Entry]) -> Vec<ArrowPaint> {
    art.arrows
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let label = entries.get(i).map(|e| sheet_word(renderer, &format!("menu-name-{i}"), &e.name));
            let mut frame =
                |c: Option<&menu::Composed>, tag: &str| c.map(|c| up(renderer, &format!("menu-arrow-{i}-{tag}"), c));
            ArrowPaint {
                pose: frame(a.as_ref().and_then(|a| a.pose.as_ref()), "pose"),
                start: frame(a.as_ref().and_then(|a| a.start.as_ref()), "start"),
                name: frame(a.as_ref().and_then(|a| a.name.as_ref()), "name"),
                label,
            }
        })
        .collect()
}

/// One word of a screen as the records carry it: its plain frame and
/// its emphasized one, `None` where the record does not.
fn word_paint(renderer: &mut ll_render::Renderer, w: &menu::WordArt, tag: &str) -> (Option<Paint>, Option<Paint>) {
    (w.plain.as_ref().map(|c| up(renderer, tag, c)), w.emphasis.as_ref().map(|c| up(renderer, &format!("{tag}-em"), c)))
}

/// A value pair (the `TRUDN`/`TAKNIE` records) as screen parts.
fn value_paint(renderer: &mut ll_render::Renderer, v: &menu::ValueArt, tag: &str) -> ValuePaint {
    let (off, off_em) = match v.off.as_ref() {
        Some(w) => word_paint(renderer, w, &format!("{tag}-off")),
        None => (None, None),
    };
    let (on, on_em) = match v.on.as_ref() {
        Some(w) => word_paint(renderer, w, &format!("{tag}-on")),
        None => (None, None),
    };
    ValuePaint { off, off_em, on, on_em }
}

/// The corner screens' parts: the block's own `OPTIONS.PCX` plate, its
/// OPCJE form, and every word the screens say — the words from the
/// records where the records carry them and from the sheet where they
/// do not. The screens name only the switches the engine keeps and the
/// credits' own named facts.
fn screen_paint(renderer: &mut ll_render::Renderer, art: &menu::Art) -> ScreenPaint {
    let (ok, ok_em) = word_paint(renderer, &art.ok, "menu-ok");
    let (cancel, cancel_em) = word_paint(renderer, &art.cancel, "menu-cancel");
    // The form's two bars, copied out of the form record itself. The
    // engine owns one thing about them: how far the bright part reaches
    // (`menu::slider_fill`). Every colour is the record's own — the bar
    // as it stands, and the same bar with its body in the dark green the
    // record uses for the bar's own end caps, which is the groove with
    // nothing filled. No colour here is invented (asked 2026-12-02:
    // "audio isnt on/off there are sliders to change volume").
    let bars = art.form.as_ref().and_then(|f| {
        let (sx, sy) = (-f.anchor[0], -f.anchor[1]); // where the form stands
        let [tx0, tx1, ty] = menu::OPTION_TRACKS[0];
        let (x0, y0) = (tx0 - sx, ty - menu::OPTION_BAR_H / 2 - sy);
        let (w, h) = (tx1 - tx0 + 1, menu::OPTION_BAR_H);
        if x0 < 1 || y0 < 0 || x0 + w > f.w as i32 || y0 + h > f.h as i32 {
            return None;
        }
        let at = |x: i32, y: i32| ((y as usize) * f.w + x as usize) * 4;
        // The record's own two greens: the bright body, and the dark of
        // its end cap one column outside the bar.
        let g = |x: i32, y: i32| f.rgba[at(x, y) + 1] as u32;
        let (bright, dark) = (g(x0 + 2, y0 + h / 2), g(x0 - 1, y0 + h / 2));
        if bright <= dark {
            return None;
        }
        let mid = (bright + dark) / 2;
        let mut copy = |empty: bool| {
            let mut rgba = Vec::with_capacity((w as usize) * (h as usize) * 4);
            for y in 0..h {
                for x in 0..w {
                    let p = at(x0 + x, y0 + y);
                    let mut px = [f.rgba[p], f.rgba[p + 1], f.rgba[p + 2], f.rgba[p + 3]];
                    if empty && px[1] as u32 > mid {
                        // Anything brighter than the record's own dark
                        // green IS its dark green: the bar, emptied.
                        let d = at(x0 - 1, y0 + y);
                        px = [f.rgba[d], f.rgba[d + 1], f.rgba[d + 2], 255];
                    }
                    rgba.extend_from_slice(&px);
                }
            }
            let tex =
                renderer.upload_rgba(if empty { "menu-bar-empty" } else { "menu-bar-full" }, w as u32, h as u32, &rgba);
            Some(Paint { tex, w: w as u32, h: h as u32, anchor: [0, 0] })
        };
        Some((copy(false)?, copy(true)?))
    });
    let (bar_full, bar_empty) = match bars {
        Some((full, empty)) => (Some(full), Some(empty)),
        None => (None, None),
    };
    // The bars' knob, from its own record — see [`menu::Art::slider`].
    let (knob, knob_em) = word_paint(renderer, &art.slider, "menu-knob");
    ScreenPaint {
        plate: art.options.as_ref().map(|(rgba, w, h)| {
            (renderer.upload_rgba("menu-options", *w as u32, *h as u32, rgba), *w as u32, *h as u32)
        }),
        form: art.form.as_ref().map(|c| up(renderer, "menu-form", c)),
        options: menu::OPTION_ITEMS
            .iter()
            .enumerate()
            .map(|(k, t)| sheet_word(renderer, &format!("menu-opt-{k}"), t))
            .collect(),
        option_labels: art
            .options_labels
            .iter()
            .map(|l| {
                l.as_ref().map(|(rgba, w, h)| Paint {
                    tex: renderer.upload_rgba("menu-opt-authored", *w as u32, *h as u32, rgba),
                    w: *w as u32,
                    h: *h as u32,
                    // Not the sheet's centring law but the FORM's: every
                    // label the form spells ends at `menu::OPTION_LABEL_EDGE`
                    // (measured from its record), so the authored label is
                    // anchored at its own right edge and stands there.
                    anchor: [(*w as i32) - 1, (*h as i32) / 2],
                })
            })
            .collect(),
        on: sheet_word(renderer, "menu-opt-on", menu::OPTION_ON),
        off: sheet_word(renderer, "menu-opt-off", menu::OPTION_OFF),
        difficulty: value_paint(renderer, &art.values.difficulty, "menu-val-trudn"),
        yes_no: value_paint(renderer, &art.values.yes_no, "menu-val-taknie"),
        ok,
        ok_em,
        cancel,
        cancel_em,
        ok_word: sheet_word(renderer, "menu-word-ok", menu::SCREEN_OK),
        cancel_word: sheet_word(renderer, "menu-word-cancel", menu::SCREEN_CANCEL),
        bar_full,
        bar_empty,
        knob,
        knob_em,
        credits: menu::CREDITS_LINES
            .iter()
            .enumerate()
            .map(|(k, t)| sheet_word(renderer, &format!("menu-credit-{k}"), t))
            .collect(),
    }
}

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
        let launch = Launch::resolve(&args).map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut app = App::new(event_loop, args, &launch)?;
        let script =
            app.args.script.as_deref().map(Script::parse).transpose().map_err(|e| anyhow::anyhow!("--script: {e}"))?;
        // The launch's rebindings replace the keys of the actions
        // they name, whole; every action they never mention keeps
        // the shipped binding (`keymap`).
        if !launch.rebindings.is_empty() {
            app.keys.rebind(launch.rebindings.clone()).map_err(|e| anyhow::anyhow!("config: {e}"))?;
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
        let world = World::load(args, &launch, renderer, None)?;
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
    /// none, the MAIN MENU takes the run. With only ZARIA.01
    /// registered there is no next today — the journal's own
    /// "Skipped until the menu and ZARIA.02 exist", now answered by
    /// the menu half of that sentence.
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
            // zaria 2 starts with 2 lives") — except while the
            // unlock-all word stands, which asks every chapter to
            // start at the shipped count and writes no carry, so what
            // the run saved before the word stands untouched.
            let left = if self.app.launch.unlock_all { None } else { Some(self.world.lives) };
            self.progress.win(&slug, left);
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

    /// Whether the run is standing on its level's ending: the
    /// departure running, or done and not yet let go. Every mode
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
    /// chain's first file (the raw `.IS` the pinned reader decodes
    /// byte-exactly), presented by its OWN audio clock like every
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
        let queue = menu::chain(self.app.args.data.as_path());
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
                Ok(b) => b,
                Err(e) => {
                    log::warn!("the boot screen {} is not there: {e}", path.display());
                    continue;
                }
            };
            let name = path.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
            let Ok(stream) = is::Stream::parse(&bytes) else {
                log::warn!("the boot screen {} does not parse: passing", path.display());
                continue;
            };
            let (width, height) = (stream.width, stream.height);
            let Ok(movie) = stream.decode() else {
                log::warn!("the boot screen {} does not decode: passing", path.display());
                continue;
            };
            let player = films::FilmPlayer::new(&name, width, height, &movie);
            let Some(first) = player.first_rgba() else {
                log::warn!("the boot screen {} has no frames: passing", path.display());
                continue;
            };
            // The movie speaks with the sound inside its own file. It is
            // asked before the first frame stands, like every film here,
            // so picture and PCM start on one beat.
            self.boot_sound.play_film(&name, &movie.audio, movie.channels);
            let Some(renderer) = &mut self.app.renderer else {
                return;
            };
            let tex = match self.app.film_tex {
                Some((t, w, h)) if w == width && h == height => {
                    renderer.update_rgba(t, &first);
                    t
                }
                _ => renderer.upload_rgba(&name, width as u32, height as u32, &first),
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
        let rgba = match &mut self.run {
            RunState::BootScreens { film, .. } => film.as_mut().and_then(|p| p.next_rgba()),
            _ => None,
        };
        if let Some(rgba) = rgba
            && let (Some(renderer), Some((tex, _, _))) = (self.app.renderer.as_mut(), self.app.film_tex)
        {
            renderer.update_rgba(tex, &rgba);
        }
        let over = match &self.run {
            RunState::BootScreens { film, .. } => film.as_ref().is_some_and(|p| p.finished()),
            _ => false,
        };
        let (Some(window), Some(surface), Some((tex, w, h))) =
            (self.app.window.clone(), &self.app.surface, self.app.film_tex)
        else {
            return;
        };
        let size = window.inner_size();
        let (rect, (sw, sh)) = frame_for(None, self.app.zoom, size.width, size.height);
        let camera = Camera::new(0.0, 0.0, sw, sh);
        let [x, y, dw, dh] = films::fit(w as f32, h as f32, sw, sh);
        let mut sprites: Vec<Sprite> = Vec::new();
        if let Some(black) = self.app.black_tex {
            sprites.push(Sprite { tex: black, src: [0, 0, 1, 1], dst: [0.0, 0.0, sw, sh], mode: SpriteMode::Normal });
        }
        sprites.push(Sprite { tex, src: [0, 0, w as u32, h as u32], dst: [x, y, dw, dh], mode: SpriteMode::Normal });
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
        let catalog = match levels::Catalog::load() {
            Ok(c) => c,
            Err(e) => {
                // Reachable for exactly one launch: `main` reads the
                // catalog only when `--assets` is absent, so a raw-
                // bundle win from a tree without `levels.ron` gets
                // here. No list, no menu to stand on: the window's
                // law for an end that cannot be framed — let go.
                log::warn!("{e}: the game lets go of the window instead");
                self.run = RunState::Ended;
                return;
            }
        };
        let entries: Vec<menu::Entry> = catalog
            .levels
            .iter()
            .map(|l| menu::Entry { slug: l.slug.clone(), name: l.name.clone(), bundle: l.path.clone() })
            .collect();
        self.paint_menu(&entries);
        log::info!("the game's menu: {}", entries.iter().map(|e| e.name.as_str()).collect::<Vec<_>>().join(", "));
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
        if let Some(w) = &self.app.window {
            w.set_cursor_visible(false);
        }
    }

    /// Read the map's records (`menu::read_art` — the game's own
    /// `ANIMACJE`, read raw like the boot screens) and upload their
    /// pictures ONCE, kept on `App` between menus like the shared
    /// textures. The names the map must say — the levels' own names
    /// and the invitation — are drawn here from the sheet `menu`
    /// authored, so the corners and arrows keep their words even
    /// where the container is not (the why of that sheet is the
    /// `menu` module's head).
    fn paint_menu(&mut self, entries: &[menu::Entry]) {
        if self.app.menu_paint.is_some() {
            return;
        }
        let art = menu::read_art(&self.app.args.data, entries.len());
        if art.back.is_none() {
            log::info!("no map art in {}: the map stands drawn plain", self.app.args.data.display());
        }
        let Some(renderer) = self.app.renderer.as_mut() else { return };
        let back = art
            .back
            .as_ref()
            .map(|(rgba, w, h)| (renderer.upload_rgba("menu-back", *w as u32, *h as u32, rgba), *w as u32, *h as u32));
        // The corner words the RECORDS carry are the art; a label of
        // the same word from the sheet stands where they do not, so
        // the map never hides an option it can honour.
        let words = words_paint(renderer, &art);
        let arrows = arrows_paint(renderer, &art, entries);
        let invitation = menu::label(menu::INVITATION, 2).map(|c| up(renderer, "menu-invitation", &c));
        let pointer = art.pointer.as_ref().map(|c| up(renderer, "menu-pointer", c));
        // The corner screens' parts. The plate is the block's own
        // record; every word on it is the sheet's — the screens say
        // only the switches the engine keeps and the credits' own
        // named facts, and the letter sheet is how this game spells
        // what its records do not carry.
        let screen = screen_paint(renderer, &art);
        self.app.menu_paint = Some(MenuPaint { back, words, arrows, invitation, pointer, screen });
    }

    /// The menu's frame: the game's black screen, the island map in
    /// the band its authored 320×200 shape fits (the film's `fit`,
    /// the title card's presentation), and on it the corner words,
    /// the standing chapter arrows and the mouse pointer — every
    /// recorded picture placed THROUGH ITS OWN ANCHOR, which is the
    /// place on the map it stands at (the same subtraction every
    /// placed picture obeys; the records place the menu, not this
    /// engine). The selection answers visibly, as the records show it:
    /// a corner word in its EMPHASIZED variant; the chosen chapter
    /// holding its second arrow pose beside the standing one and the
    /// level's own name; the invitation chapter drawn as its record's
    /// START frame, arrow and word together. Where a record is not,
    /// the sheet label stands at the fallback place and a chosen one
    /// blinks — the only cue a pictureless map can give.
    pub(crate) fn frame_menu(&mut self, dt: f32) {
        // The switches, read once for the frame — the same list `Game::
        // option_values` answers for ANULUJ and the row's ask, kept in
        // step by the row order in `menu::OPTION_ITEMS`.
        let values = self.option_values();
        let RunState::Menu(m) = &mut self.run else { return };
        let (Some(window), Some(renderer), Some(surface)) =
            (self.app.window.clone(), &mut self.app.renderer, &self.app.surface)
        else {
            return;
        };
        m.held += dt;
        let size = window.inner_size();
        // No world to frame: the menu owns the whole window, so the
        // letterbox follows the window's own shape — deliberately NOT
        // the level-sized `--world-view` frame the title and films
        // ask for; there is no level's px here to honour.
        let (rect, (sw, sh)) = frame_for(None, self.app.zoom, size.width, size.height);
        let camera = Camera::new(0.0, 0.0, sw, sh);
        let mut sprites: Vec<Sprite> = Vec::new();
        let Some(black) = self.app.black_tex else { return };
        sprites.push(Sprite { tex: black, src: [0, 0, 1, 1], dst: [0.0, 0.0, sw, sh], mode: SpriteMode::Normal });
        // The map's band and scale: the authored 320×200 as large as
        // fits. Every anchor and spot below speaks that space.
        let [x0, y0, bw, bh] = films::fit(menu::BACK_W as f32, menu::BACK_H as f32, sw, sh);
        let band = Band { x0, y0, s: bw / menu::BACK_W as f32 };
        let paint = self.app.menu_paint.as_ref();
        // The pointer on the picture: the window's mouse, mapped into
        // the map's own 320×200 space. The keyboard never sets this.
        m.pointer = self
            .app
            .pointer
            .map(|(mx, my)| [((mx - x0 as f64) / band.s as f64) as f32, ((my - y0 as f64) / band.s as f64) as f32]);
        if let Some((tex, w, h)) = paint.and_then(|p| p.back) {
            sprites.push(Sprite { tex, src: [0, 0, w, h], dst: [x0, y0, bw, bh], mode: SpriteMode::Normal });
        }
        if let Some(screen) = m.screen {
            // A screen a corner opened stands OVER the map — plate,
            // the corner's own word, and the rows; the map's ground
            // waits behind it, and the run's memory is kept untouched.
            Self::pointer_screen(m, paint, screen);
            Self::draw_screen(&mut sprites, paint, &band, m, screen, &values);
        } else {
            Self::frame_map(&mut sprites, paint, &band, m, &self.progress, self.app.launch.unlock_all);
        }
        // The map's own pointer, drawn last, over every ask it stands
        // on. A cursor is NOT a map picture: it is placed at the
        // pointer's place on the map but drawn at its record's OWN
        // pixels — the zoom scales the world the pointer points into,
        // never the pointer (asked 2026-12-02: "the pointer … is too
        // big"). Its anchor is the tip, the hotspot it points with.
        if let (Some(pt), Some(p)) = (m.pointer, paint.and_then(|p| p.pointer.as_ref())) {
            let (sx, sy) = (band.x0 + pt[0] * band.s, band.y0 + pt[1] * band.s);
            sprites.push(Sprite {
                tex: p.tex,
                src: [0, 0, p.w, p.h],
                dst: [sx - p.anchor[0] as f32, sy - p.anchor[1] as f32, p.w as f32, p.h as f32],
                mode: SpriteMode::Normal,
            });
        }
        match renderer.begin_frame(surface) {
            Ok(frame) => {
                renderer.draw_to_window(&frame, &rect, &camera, &sprites);
                renderer.end_frame(frame);
            }
            Err(FrameUnavailable::Outdated | FrameUnavailable::Lost | FrameUnavailable::Skipped) => {}
        }
    }

    /// The map itself, under an ask: the corner words and the chapter
    /// arrows as the records place them, the standing count from the
    /// records and catalog, and the invitation read from the run's
    /// own state and flags — no word once any level has begun, and
    /// none at all while the unlock-all word stands.
    fn frame_map(
        sprites: &mut Vec<Sprite>,
        paint: Option<&MenuPaint>,
        band: &Band,
        m: &mut MenuFrame,
        progress: &menu::Progress,
        unlock_all: bool,
    ) {
        let slugs: Vec<String> = m.entries.iter().map(|e| e.slug.clone()).collect();
        let standing: Vec<usize> = menu::stands(Self::map_carried(paint, m), &slugs, progress, unlock_all);
        Self::pointer_ask(m, paint, &standing);
        Self::draw_words(sprites, paint, band, m);
        let invite = menu::invitation(&slugs, progress, unlock_all);
        Self::draw_arrows(sprites, paint, band, m, &standing, invite);
    }

    /// Which ask the pointer STANDS on — the picture it draws is the
    /// region that answers, art or fallback label alike — and the
    /// pointer's ask becomes the cursor: ONE selection, whether the
    /// keys walked to it or the pointer stood on it. It is taken on
    /// MOVING onto an ask; a resting pointer never overrules a key.
    fn pointer_ask(m: &mut MenuFrame, paint: Option<&MenuPaint>, standing: &[usize]) {
        let held = match (m.pointer, paint) {
            (Some(pt), Some(paint)) => Self::word_over(pt, paint)
                .map(menu::Ask::Corner)
                .or_else(|| Self::arrow_over(pt, paint, standing).map(menu::Ask::Arrow)),
            _ => None,
        };
        if held.is_some() {
            m.asked = true;
        }
        if held != m.held_ask {
            match held {
                Some(menu::Ask::Corner(j)) => {
                    m.corners = true;
                    m.cursor = j;
                }
                Some(menu::Ask::Arrow(k)) => {
                    m.corners = false;
                    m.cursor = k;
                }
                // A screen row is no ask on the map: the map never
                // holds one, and it moves nothing.
                Some(menu::Ask::Item(_)) => {}
                None => {}
            }
            m.held_ask = held;
        }
    }

    /// The corner word the point stands on: its record's rectangle —
    /// or the sheet label's rectangle at the fallback place where the
    /// record is not.
    fn word_over(pt: [f32; 2], paint: &MenuPaint) -> Option<usize> {
        paint
            .words
            .iter()
            .enumerate()
            .find(|(j, w)| match w.plain.as_ref() {
                Some(p) => inside(art_rect(p), pt),
                None => inside(sheet_rect(&w.label, menu::FALLBACK_WORD_SPOTS[*j], false), pt),
            })
            .map(|(j, _)| j)
    }

    /// The standing arrow the point stands on, by its position in the
    /// standing group. An arrow's ask is its WHOLE picture: the standing
    /// pose and the pose carrying the START word are one invitation, and
    /// standing on any of its parts stands on the ask (asked
    /// 2026-12-02: hovering the START arrow must press it — the word is
    /// part of the arrow); with no record, the label's rectangle at the
    /// fallback place answers.
    fn arrow_over(pt: [f32; 2], paint: &MenuPaint, standing: &[usize]) -> Option<usize> {
        standing
            .iter()
            .enumerate()
            .find(|(_k, i)| {
                paint.arrows.get(**i).is_some_and(|a| match (a.pose.as_ref(), a.start.as_ref()) {
                    (None, None) => a.label.as_ref().is_some_and(|l| {
                        inside(
                            sheet_rect(l, menu::FALLBACK_ARROW_SPOTS[**i % menu::FALLBACK_ARROW_SPOTS.len()], true),
                            pt,
                        )
                    }),
                    (pose, start) => {
                        pose.map(art_rect).is_some_and(|r| inside(r, pt))
                            || start.map(art_rect).is_some_and(|r| inside(r, pt))
                    }
                })
            })
            .map(|(k, _)| k)
    }

    /// The row of an open screen the point stands on, by its index in
    /// the screen's rows (see [`Game::screen_rows`]): an option row, or
    /// the back row every screen ends with. The credits screen has only
    /// its back row — it is read, not set.
    fn item_over(pt: [f32; 2], paint: &MenuPaint, screen: menu::Screen) -> Option<usize> {
        let s = &paint.screen;
        if screen == menu::Screen::Opcje {
            for (k, l) in s.options.iter().enumerate() {
                let spot = [menu::OPTION_VALUE_X, menu::OPTION_ROWS[k][1]];
                if inside(sheet_rect(l, menu::OPTION_ROWS[k], false), pt) {
                    return Some(k);
                }
                // The row's authored label answers where it STANDS —
                // the picture `draw_option_rows` put at the label
                // column's edge, not the sheet spot behind it.
                if let Some(p) = s.option_labels.get(k).and_then(|p| p.as_ref()) {
                    let e = menu::OPTION_LABEL_EDGE;
                    let rect =
                        (e[0] as f32 - p.anchor[0] as f32, e[1] as f32 - p.anchor[1] as f32, p.w as f32, p.h as f32);
                    if inside(rect, pt) {
                        return Some(k);
                    }
                }
                // The row's control answers too: a word pair where it
                // stands, a bar across its whole track (the row is a
                // slider, and a slider is answered by touching it).
                match menu::value_pair(k) {
                    Some(menu::ValueKind::Difficulty) => {
                        if s.difficulty.over(pt, spot) {
                            return Some(k);
                        }
                    }
                    Some(menu::ValueKind::YesNo) => {
                        if s.yes_no.over(pt, spot) {
                            return Some(k);
                        }
                    }
                    Some(menu::ValueKind::Slider) => {
                        let [tx0, tx1, ty] = menu::OPTION_TRACKS[k - 1];
                        let (h, hw) = (menu::OPTION_BAR_H, 3);
                        if tx0 - hw <= pt[0] as i32
                            && pt[0] as i32 <= tx1 + hw
                            && (pt[1] as i32 - ty).abs() <= h / 2 + hw
                        {
                            return Some(k);
                        }
                    }
                    None => {}
                }
            }
            let rows = screen_rows(screen);
            for (off, art, em, sheet, spot) in [
                (0usize, s.ok.as_ref(), s.ok_em.as_ref(), &s.ok_word, menu::SCREEN_OK_ROW),
                (1, s.cancel.as_ref(), s.cancel_em.as_ref(), &s.cancel_word, menu::SCREEN_CANCEL_ROW),
            ] {
                let over = match (art, em) {
                    (Some(p), _) => inside(word_rect(p, spot), pt),
                    (None, Some(p)) => inside(word_rect(p, spot), pt),
                    (None, None) => inside(sheet_word_rect(sheet, spot), pt),
                };
                if over {
                    return Some(rows - menu::SCREEN_BUTTONS + off);
                }
            }
            return None;
        }
        if inside(sheet_word_rect(&s.cancel_word, menu::SCREEN_CANCEL_ROW), pt) {
            return Some(screen_rows(screen) - 1);
        }
        None
    }

    /// The corners: every word the records carry, each in its plain
    /// variant — or the sheet's label at the fallback place where the
    /// record is not — and in the EMPHASIZED variant while the
    /// selection stands on it, keys or pointer alike.
    fn draw_words(sprites: &mut Vec<Sprite>, paint: Option<&MenuPaint>, band: &Band, m: &MenuFrame) {
        let Some(paint) = paint else { return };
        for (j, w) in paint.words.iter().enumerate() {
            let chosen = m.corners && m.cursor % menu::CORNERS.len() == j;
            let word = if chosen { w.emphasis.as_ref().or(w.plain.as_ref()) } else { w.plain.as_ref() };
            match word {
                Some(p) => place(sprites, p, band, [0, 0]),
                None => place_label(sprites, &w.label, band, menu::FALLBACK_WORD_SPOTS[j], false),
            }
        }
    }

    /// The arrows on the map: EVERY chapter it has (`menu::stands`) —
    /// the records' chapters and the catalog's, whichever counts more —
    /// whether or not the run may answer one (`menu::answer` decides
    /// that when the ask is confirmed, not here). The records place
    /// themselves. At REST the map shows ONLY the arrows: an unasked
    /// map, and every chapter the ask does not stand on, draws its
    /// standing frame and no name ("all level names appears at once,
    /// should be visible only arrows, on hold should appears names",
    /// asked 2026-12-02 — which supersedes "a started run's standing
    /// arrows keep their names at rest" of an earlier that same day).
    /// The held ask answers twice at once: the ARROW ITSELF takes the
    /// press — the same picture, its own reds unchanged, standing one
    /// map px lower (`menu::PRESS_SHIFT`; "hold on arrow shouldnt
    /// change color, should give pressed effect", asked later that
    /// same day — the record's own second pose answers by REPAINING
    /// the arrow in greys, so it could only recolour, and the map
    /// does not read it) — and it raises the chapter's name. The START word
    /// SWITCHES: the chosen invitation drops its word (the record's
    /// pressed frame carries none) and what stands there is the
    /// shifted red arrow and the name, never word and name at once. An
    /// unasked invitation stands on the record's "start" frame (asked
    /// 2026-12-02: "on hover mouse to 'start' arrow it should be
    /// 'pressed' and title should change to sprite 'ZARIA I'"). An
    /// arrow's ask is its WHOLE picture — pose, invitation word and
    /// all — so standing on any part of it stands on the ask. An
    /// arrow with no record keeps a sheet label at the fallback place
    /// — chosen it blinks, the only cue a pictureless map can give; a
    /// listed level is playable whatever art it has. Every arrow is
    /// laid FIRST and the one name last: a chapter's title is the
    /// foreground of the map's chapter art, never covered by another
    /// chapter's arrow (asked 2026-12-02: "levels titles in menu
    /// should be foreground, not be cover by arrows").
    fn draw_arrows(
        sprites: &mut Vec<Sprite>,
        paint: Option<&MenuPaint>,
        band: &Band,
        m: &MenuFrame,
        standing: &[usize],
        invite: Option<usize>,
    ) {
        let Some(paint) = paint else { return };
        let chosen_arrow =
            if m.corners || standing.is_empty() { None } else { m.asked.then(|| m.cursor % standing.len()) };
        for (k, &i) in standing.iter().enumerate() {
            let Some(a) = paint.arrows.get(i) else { continue };
            let press = Press {
                chosen: chosen_arrow == Some(k),
                invitation: invite == Some(i),
                blink: m.held.rem_euclid(1.0) < 0.5,
            };
            Self::arrow_base(sprites, band, paint, a, i, &press);
        }
        // The name LAST, after every arrow. A chapter's title is the
        // foreground of the map's chapter art: drawn between two
        // arrows, another chapter's arrow cut through it (asked
        // 2026-12-02: "levels titles in menu should be foreground, not
        // be cover by arrows"). The name belongs to the held ask, and
        // the map spells one chapter at a time — so one name, laid over
        // the whole group.
        if let Some(k) = chosen_arrow
            && let Some(a) = paint.arrows.get(standing[k])
        {
            Self::arrow_name(sprites, band, a);
        }
    }

    /// One arrow's picture at rest or pressed. At rest: the START
    /// frame while the run has begun nothing, otherwise the standing
    /// pose — and NO name anywhere ("on hold should appears names":
    /// the name belongs to the ask, asked 2026-12-02). Pressed (the
    /// ask stands on it): the SAME standing pose in its own reds, one
    /// map px lower — a button's press is the move, never a recolour
    /// ("hold on arrow shouldnt change color, should give pressed
    /// effect", asked 2026-12-02; `menu::PRESS_SHIFT`) — and the
    /// word gives way: the title SWITCHES to the name the ask draws,
    /// word and name are never shown at once (the record's own pressed
    /// frame carries no word either). Where the record is not, a sheet
    /// label at the fallback place, chosen it blinks, the only cue a
    /// pictureless map can give.
    fn arrow_base(sprites: &mut Vec<Sprite>, band: &Band, paint: &MenuPaint, a: &ArrowPaint, i: usize, press: &Press) {
        let standing_art =
            if press.invitation && !press.chosen { a.start.as_ref().or(a.pose.as_ref()) } else { a.pose.as_ref() };
        let spot = menu::FALLBACK_ARROW_SPOTS[i % menu::FALLBACK_ARROW_SPOTS.len()];
        if let Some(p) = standing_art {
            let shift = if press.chosen { menu::PRESS_SHIFT } else { [0, 0] };
            place(sprites, p, band, shift);
        } else if press.invitation && (press.chosen || press.blink) {
            if let Some(l) = paint.invitation.as_ref() {
                place_label(sprites, l, band, spot, true);
            }
        } else if let Some(l) = a.label.as_ref()
            && (!press.chosen || press.blink)
        {
            place_label(sprites, l, band, spot, true);
        }
    }

    /// The other half of the held ask: the chapter's own name, laid
    /// after EVERY arrow so it is the foreground of the map's chapter
    /// art — the only moment the map ever spells a chapter's name ("on
    /// hold should appears names", asked 2026-12-02; "levels titles in
    /// menu should be foreground, not be cover by arrows", the same
    /// day). The arrow's own half of the press — the standing pose,
    /// shifted — stands in `arrow_base`; the name is this half.
    fn arrow_name(sprites: &mut Vec<Sprite>, band: &Band, a: &ArrowPaint) {
        if let Some(p) = a.name.as_ref() {
            place(sprites, p, band, [0, 0]);
        }
    }

    /// The ask the pointer holds OVER A SCREEN: one of its rows, or the
    /// corner word that opened it — standing on that word is the ask
    /// that closes the screen again. Same taking law as the map's
    /// (`pointer_ask`): taken on moving onto it; a resting pointer
    /// never overrules the keys.
    fn pointer_screen(m: &mut MenuFrame, paint: Option<&MenuPaint>, screen: menu::Screen) {
        let held = match (m.pointer, paint) {
            (Some(pt), Some(paint)) => Self::word_over(pt, paint)
                .filter(|j| menu::CORNERS[*j].screen() == Some(screen))
                .map(menu::Ask::Corner)
                .or_else(|| Self::item_over(pt, paint, screen).map(menu::Ask::Item)),
            _ => None,
        };
        if held.is_some() {
            m.asked = true;
        }
        if held != m.held_ask {
            if let Some(h) = held {
                m.cursor = match h {
                    menu::Ask::Corner(j) | menu::Ask::Item(j) => j,
                    menu::Ask::Arrow(_) => m.cursor,
                };
            }
            m.held_ask = held;
        }
    }

    /// A corner screen over the map: the block's own `OPTIONS.PCX`
    /// plate whole in the map's band, the OPCJE form `OPCJEBK.SEQ` on
    /// it — the title, the four labels and the two slider tracks, as
    /// the record spells them — then the switches' answers and the
    /// form's own two bottom words. Where a record is not, the sheet
    /// spells its words at the same places instead (missing art costs
    /// only its art). The options show their CURRENT values; the
    /// credits say their lines and nothing else. The chosen row stands
    /// emphasised: an option's value word swaps to the other one its
    /// ask would answer with (so the ask reads before it is taken), a
    /// chosen bottom word takes its record's emphasized frame, and a
    /// sheet word blinks where the sheet draws it.
    fn draw_screen(
        sprites: &mut Vec<Sprite>,
        paint: Option<&MenuPaint>,
        band: &Band,
        m: &MenuFrame,
        screen: menu::Screen,
        values: &Options,
    ) {
        let Some(paint) = paint else { return };
        let s = &paint.screen;
        if let Some((tex, w, h)) = s.plate {
            sprites.push(Sprite {
                tex,
                src: [0, 0, w, h],
                dst: [band.x0, band.y0, 320.0 * band.s, 200.0 * band.s],
                mode: SpriteMode::Normal,
            });
        }
        if screen == menu::Screen::Opcje
            && let Some(form) = s.form.as_ref()
        {
            place(sprites, form, band, [0, 0]);
        }
        // The corner that opened the screen draws itself on it, and
        // while the ask stands on it (the keys in the corner group or
        // the pointer on the word) it is the closing ask: emphasized.
        let corner = match screen {
            menu::Screen::Opcje => menu::Corner::Opcje,
            menu::Screen::Autorzy => menu::Corner::Autorzy,
        };
        let j = menu::CORNERS.iter().position(|c| *c == corner).unwrap_or(0);
        let word_chosen = m.held_ask == Some(menu::Ask::Corner(j)) || (m.corners && m.cursor == j);
        let blink = m.held.rem_euclid(1.0) < 0.5;
        Self::draw_one_word(sprites, paint, band, j, word_chosen, blink);
        let rows = screen_rows(screen);
        // The chosen row follows the ask that HOLDS: the pointer on a
        // row chooses that row, and the pointer on the corner word
        // chooses no row at all. With nothing held, it is the one
        // cursor the keys walked.
        let chosen = match m.held_ask {
            Some(menu::Ask::Item(k)) => Some(k % rows),
            Some(menu::Ask::Corner(_)) | Some(menu::Ask::Arrow(_)) => None,
            _ => m.asked.then(|| m.cursor % rows).filter(|_| !m.corners),
        };
        if screen == menu::Screen::Opcje {
            Self::draw_option_rows(sprites, s, band, chosen, values, blink);
            Self::draw_screen_words(sprites, s, band, chosen, rows, blink);
        } else {
            for (k, l) in s.credits.iter().enumerate() {
                place_label(sprites, l, band, [menu::CREDITS_CENTER_X, menu::CREDITS_ROWS[k]], false);
            }
            // The credits screen is the one screen the records carry no
            // form for, so it keeps the sheet's single closing word.
            Self::draw_word_pair(
                sprites,
                band,
                [None, None],
                Some(&s.cancel_word),
                menu::SCREEN_CANCEL_ROW,
                chosen == Some(rows - 1),
                blink,
            );
        }
    }

    /// The OPCJE rows: each answer where the form's own column stands,
    /// from the record that carries it — and every row shows the state
    /// it STANDS, moved only by the ask itself. What the cursor chooses
    /// is the records' own SELECTION pose: the chosen row holds the
    /// emphasized frame of its current word, a chosen bar its
    /// emphasized knob (the pairs' four frames are the records', read
    /// 2026-12-02; the state-not-the-cursor law is asked 2026-12-02:
    /// "it should change state only after click, same sliders"). A row
    /// whose label the form does not spell is labelled by the sheet —
    /// or by the repository's own art for it, `menu::AUTHORED_LABELS`
    /// — and a row whose picture is missing speaks its state with the
    /// sheet's words, as every missing picture does.
    fn draw_option_rows(
        sprites: &mut Vec<Sprite>,
        s: &ScreenPaint,
        band: &Band,
        chosen: Option<usize>,
        values: &Options,
        blink: bool,
    ) {
        for (k, l) in s.options.iter().enumerate() {
            if !menu::row_in_form(k) {
                match s.option_labels.get(k).and_then(|p| p.as_ref()) {
                    // The authored label stands by the label column's
                    // edge, as every label the form spells does.
                    Some(p) => place(sprites, p, band, menu::OPTION_LABEL_EDGE),
                    None => {
                        if chosen != Some(k) || blink {
                            place_label(sprites, l, band, menu::OPTION_ROWS[k], false);
                        }
                    }
                }
            }
            let asking = chosen == Some(k);
            // The row shows the state it STANDS — always. The cursor
            // never moves a switch (asked 2026-12-02: "when i touch
            // cursor in joystick option it changes state to opposite,
            // it should change state only after click, same sliders");
            // what the cursor does change is the RECORDS' own selection
            // pose: the chosen row holds the emphasized frame of its
            // current word, a chosen bar its emphasized knob. The ask
            // itself is what moves the state (`Game::toggle_option`).
            let shown = values.value(k);
            let y = menu::OPTION_ROWS[k][1];
            if menu::value_pair(k) == Some(menu::ValueKind::Slider) {
                if s.bar_full.is_some() && s.bar_empty.is_some() {
                    Self::draw_slider(sprites, s, band, k - 1, level_of(shown), asking);
                    continue;
                }
                // No form, no bar: the row says its state in words.
                let sheet = if shown.is_on() { &s.on } else { &s.off };
                Self::draw_word_pair(sprites, band, [None, None], Some(sheet), [menu::OPTION_VALUE_X, y], false, false);
                continue;
            }
            let on_row = shown.is_on();
            let pair = match menu::value_pair(k) {
                Some(menu::ValueKind::Difficulty) => &s.difficulty,
                Some(menu::ValueKind::YesNo) => &s.yes_no,
                // Slider rows were answered above; the engine's row
                // shares the yes/no pair (menu::value_pair).
                _ => continue,
            };
            let art = if on_row { pair.on.as_ref() } else { pair.off.as_ref() };
            let em = if on_row { pair.on_em.as_ref() } else { pair.off_em.as_ref() };
            let sheet = if on_row { &s.on } else { &s.off };
            Self::draw_word_pair(sprites, band, [art, em], Some(sheet), [menu::OPTION_VALUE_X, y], asking, blink);
        }
    }

    /// One row's bar, filled to the level it shows: the record's own bar
    /// for the filled part, the record's own emptied groove for the rest,
    /// both standing exactly where the record drew them — so a row at
    /// its top step is the record's picture pixel for pixel, and only a
    /// row below it shows anything the engine decided.
    fn draw_slider(sprites: &mut Vec<Sprite>, s: &ScreenPaint, band: &Band, track: usize, level: u32, asking: bool) {
        let (Some(full), Some(empty)) = (s.bar_full.as_ref(), s.bar_empty.as_ref()) else { return };
        let [tx0, tx1, ty] = menu::OPTION_TRACKS[track];
        let (wide, h) = (full.w as i32, menu::OPTION_BAR_H);
        let (fill, y) = (menu::slider_fill(level, tx0, tx1).min(wide), ty - h / 2);
        let quad = |paint: &Paint, src: i32, at: i32, span: i32| Sprite {
            tex: paint.tex,
            src: [src as u32, 0, span as u32, h as u32],
            dst: [band.x0 + at as f32 * band.s, band.y0 + y as f32 * band.s, span as f32 * band.s, h as f32 * band.s],
            mode: SpriteMode::Normal,
        };
        if fill > 0 {
            sprites.push(quad(full, 0, tx0, fill));
        }
        if fill < wide {
            sprites.push(quad(empty, fill, tx0 + fill, wide - fill));
        }
        // The record's own knob, stood AT the filled edge: `SCROLL.SEQ`
        // is anchored at its own middle (pinned by
        // `the_option_words_are_the_pairs_the_form_asks_for`), so the
        // spot is where its middle stands. A chosen row holds the
        // record's emphasized knob, as every chosen word does.
        let knob = if asking { s.knob_em.as_ref() } else { s.knob.as_ref() };
        if let Some(k) = knob {
            place(sprites, k, band, [(tx0 + fill).min(tx1), ty]);
        }
    }

    /// The screen's two bottom words, OK and ANULUJ, in their records'
    /// plain and emphasized frames — the sheet's words where the
    /// records are not.
    fn draw_screen_words(
        sprites: &mut Vec<Sprite>,
        s: &ScreenPaint,
        band: &Band,
        chosen: Option<usize>,
        rows: usize,
        blink: bool,
    ) {
        let rows = rows - menu::SCREEN_BUTTONS;
        Self::draw_word_pair(
            sprites,
            band,
            [s.ok.as_ref(), s.ok_em.as_ref()],
            Some(&s.ok_word),
            menu::SCREEN_OK_ROW,
            chosen == Some(rows),
            blink,
        );
        Self::draw_word_pair(
            sprites,
            band,
            [s.cancel.as_ref(), s.cancel_em.as_ref()],
            Some(&s.cancel_word),
            menu::SCREEN_CANCEL_ROW,
            chosen == Some(rows + 1),
            blink,
        );
    }

    /// One word of a screen, art first: the record's plain frame, or
    /// its emphasized one when the ask stands on it, and only where no
    /// art carries the word, the sheet's — at the place `spot` names
    /// (the art's own anchor already stands it there, so an art word is
    /// placed at [0,0]). A sheet word blinks when asked, as everywhere
    /// else a chosen pictureless word blinks.
    fn draw_word_pair(
        sprites: &mut Vec<Sprite>,
        band: &Band,
        art: [Option<&Paint>; 2],
        sheet: Option<&Paint>,
        spot: [i32; 2],
        asked: bool,
        blink: bool,
    ) {
        let chosen_art = if asked { art[1].or(art[0]) } else { art[0] };
        match chosen_art {
            // The record's own anchor is its place; a row's spot only
            // moves the word up or down to sit CENTRED on that row, so
            // one pair's frames serve every row of their kind and the
            // form's lettering stays exactly where it was drawn.
            Some(p) => {
                let centre = -p.anchor[1] + p.h as i32 / 2;
                place(sprites, p, band, [0, spot[1] - centre]);
            }
            None => {
                if let Some(l) = sheet
                    && (!asked || blink)
                {
                    place_label(sprites, l, band, [spot[0], spot[1] - (l.h as i32 / 2)], false);
                }
            }
        }
    }

    /// One corner word, plain or emphasized, art or sheet label — the
    /// same picture `draw_words` puts on the map, asked for one corner
    /// so a screen can carry its own word.
    fn draw_one_word(
        sprites: &mut Vec<Sprite>,
        paint: &MenuPaint,
        band: &Band,
        j: usize,
        emphasized: bool,
        blink: bool,
    ) {
        let Some(w) = paint.words.get(j) else { return };
        let art = if emphasized { &w.emphasis } else { &w.plain };
        match art.as_ref() {
            Some(p) => place(sprites, p, band, [0, 0]),
            None => {
                if !emphasized || blink {
                    place_label(sprites, &w.label, band, menu::FALLBACK_WORD_SPOTS[j], false);
                }
            }
        }
    }

    /// The list the keys are walking right now: the chapters standing
    /// on the map, the rows of an open screen, or the corner words
    /// while `corners` says the keys walk those.
    fn menu_group(&self, corners: bool) -> usize {
        if corners {
            return menu::CORNERS.len();
        }
        let RunState::Menu(m) = &self.run else { return 0 };
        match m.screen {
            Some(screen) => screen_rows(screen),
            None => self.map_standing().len(),
        }
    }

    /// The chapters the map CARRIES: the count the records were read
    /// at, and the count the catalog lists — whichever is more, the
    /// same law `menu::read_art` uses to size the arrows. Standing is a
    /// subset of this (`menu::stands`: the run's reached prefix, or all
    /// of it under the unlock-all word); with no window only the
    /// catalog's count is there to carry.
    fn map_carried(paint: Option<&MenuPaint>, m: &MenuFrame) -> usize {
        paint.map(|p| p.arrows.len()).unwrap_or(0).max(m.entries.len())
    }

    /// Which chapters stand on the map right now — the one answer the
    /// picture (`frame_map`) and the keys (`menu_group`) both use, so
    /// the cursor can never walk past what is drawn.
    fn map_standing(&self) -> Vec<usize> {
        let RunState::Menu(m) = &self.run else { return Vec::new() };
        let slugs: Vec<String> = m.entries.iter().map(|e| e.slug.clone()).collect();
        menu::stands(
            Self::map_carried(self.app.menu_paint.as_ref(), m),
            &slugs,
            &self.progress,
            self.app.launch.unlock_all,
        )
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
            RunState::Menu(m) => m.corners,
            _ => return,
        };
        let count = self.menu_group(corners);
        if let RunState::Menu(m) = &mut self.run {
            m.asked = true;
            m.cursor = menu::move_cursor(count, m.cursor, !forward);
        }
    }

    /// Switch WHICH group the keys walk — the chapters or the rows of
    /// an open screen on one side, the corner words on the other, the
    /// original map's up/down. The cursor re-stands inside the new
    /// group by the same one law.
    pub(crate) fn menu_mode(&mut self) {
        let (corners, asked_over) = match &mut self.run {
            RunState::Menu(m) => {
                m.asked = true;
                m.corners = !m.corners;
                (m.corners, m.screen.is_some())
            }
            _ => return,
        };
        let count = self.menu_group(corners).max(1);
        if let RunState::Menu(m) = &mut self.run {
            m.cursor %= count;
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
        let RunState::Menu(m) = &self.run else { return };
        let (screen, corners, cursor) = (m.screen, m.corners, m.cursor);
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
    fn menu_corner_ask(&mut self, corner: menu::Corner, open: Option<menu::Screen>) {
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
                    log::info!("the {} screen goes back to the map", want.map_or("", |s| s.word()));
                } else if want == Some(menu::Screen::Autorzy) && self.open_credits_film() {
                    // The credits play as the game's own film; the map
                    // stands again when it ends.
                } else {
                    let was = Some(self.option_values());
                    if let RunState::Menu(m) = &mut self.run {
                        m.screen = want;
                        m.corners = false;
                        m.cursor = 0;
                        m.held_ask = None;
                        m.screen_was = was;
                    }
                    log::info!("the map's {} opens the {} screen", corner.word(), want.map_or("", |s| s.word()));
                }
            }
        }
    }

    /// The credits as the game's OWN film. `AUTORZY.IS` is the CD's
    /// authored scroll of names — asked 2026-12-02: "click authors
    /// should appears movie with list of authors scrolled down", and
    /// the records carry exactly that (the file `docs/provenance.md`
    /// names by its SHA-256). When the data root carries it and a
    /// picture can stand, it plays as every authored cut here plays —
    /// spoken through to its last block, or taken down by the three
    /// asking words (`keymap::ends_film`: Space, Enter, Escape — asked
    /// the same day: "movies should stop esc, space or enter, rest of
    /// keys not") — and when it ends the
    /// map stands again, the same way the boot chain hands over.
    /// Where the film is not, this answers false and the caller opens
    /// the credits as words instead.
    fn open_credits_film(&mut self) -> bool {
        let film = self.app.args.data.join("AUTORZY.IS");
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
        let rows = screen_rows(screen);
        let k = cursor % rows;
        match screen {
            // The credits keep their one row: the way back.
            menu::Screen::Autorzy => {}
            menu::Screen::Opcje => match k {
                k if k < menu::OPTION_ITEMS.len() => {
                    self.toggle_option(k);
                    return;
                }
                // ANULUJ, the second of the form's two words.
                k if k == rows - 1 => {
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
        let RunState::Menu(m) = &self.run else { return };
        let slugs: Vec<String> = m.entries.iter().map(|e| e.slug.clone()).collect();
        match menu::answer(cursor, &slugs, &self.progress, self.app.launch.unlock_all) {
            menu::Answer::Play(i) => {
                let Some(e) = m.entries.get(i).cloned() else { return };
                // A standing arrow the run may answer IS a catalog
                // entry — its three fields are the entry's, because
                // the menu is the catalog — so starting it is the same
                // call the chain makes, with the level named.
                let level = levels::Level { slug: e.slug, name: e.name, path: e.bundle };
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
        if let RunState::Menu(m) = &mut self.run {
            m.screen = None;
            m.held_ask = None;
        }
    }

    /// Escape on the menu: a screen a corner opened goes back down to
    /// the map first — the map is what the screen stands over, and
    /// Escape is the way out of it (asked 2026-12-02: the corners
    /// open screens now). With no screen standing, the key is the
    /// corner `wyjscie` always was: the game lets go of the window.
    pub(crate) fn menu_quit(&mut self, event_loop: &ActiveEventLoop) {
        if let RunState::Menu(m) = &mut self.run
            && m.screen.take().is_some()
        {
            m.held_ask = None;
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
    fn option_values(&self) -> Options {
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
    fn sync_audio(&mut self) {
        let (music, effects) = (menu::slider_gain(self.music_volume), menu::slider_gain(self.effects_volume));
        self.world.sound.set_gains(music, effects);
        self.boot_sound.set_gains(music, effects);
        self.app.args.mute = self.audio_muted();
    }

    /// `ANULUJ`: put the switches back as they were when the screen
    /// opened, then let the caller put the map back. A screen that took
    /// no record (an older `MenuFrame`) restores nothing — the switches
    /// simply stand where the player left them.
    fn cancel_screen(&mut self) {
        let was = match &self.run {
            RunState::Menu(m) => m.screen_was,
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
        let RunState::Menu(m) = &mut self.run else { return };
        let Some(ask) = m.held_ask else { return };
        match ask {
            menu::Ask::Arrow(k) => {
                m.corners = false;
                m.cursor = k;
            }
            menu::Ask::Corner(j) => {
                m.corners = true;
                m.cursor = j;
            }
            menu::Ask::Item(k) => {
                m.corners = false;
                m.cursor = k;
            }
        }
        self.menu_confirm();
    }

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
    fn keep_map_memory(&self) {
        if !self.framed_start {
            return;
        }
        if let Err(e) = self.progress.write_to(&self.map_memory_path()) {
            log::warn!("the map's memory stays unwritten: {e}");
        }
    }

    /// Read the map's memory back, at the one place the game's own walk
    /// begins. Nothing else asks for it: a measurement starts a level
    /// directly and never stands on the map.
    fn read_map_memory(&mut self) {
        self.progress = menu::Progress::read_from(&self.map_memory_path());
    }

    /// The lives this chapter starts with, from what the chapter the
    /// catalog lists BEFORE it left at its ending — one answer for the
    /// map's arrow, the chain and a later process alike
    /// (`menu::carry_for`). `None` is the level's own number: the
    /// first chapter, a predecessor never finished, an unlisted
    /// bundle, and every chapter while the unlock-all word stands.
    fn carried_lives(&self, slug: &str) -> Option<u32> {
        let catalog = levels::Catalog::load().ok()?;
        let slugs: Vec<String> = catalog.levels.iter().map(|l| l.slug.clone()).collect();
        menu::carry_for(&slugs, &self.progress, slug, self.app.launch.unlock_all)
    }

    /// The one way a NEW level is started — from the menu or from
    /// the previous level's end, the same two calls P3 pinned as
    /// the level switch — and whether it stood. The run puts itself
    /// on it, by slug and bundle together so the two can never point
    /// at different levels, and opens it the way the game opens one:
    /// its own title card, its tune with the card down.
    pub(crate) fn start_level(&mut self, level: &levels::Level) -> bool {
        // The world's own cursor law: no map-drawn pointer here.
        if let Some(w) = &self.app.window {
            w.set_cursor_visible(true);
        }
        self.app.args.slug = Some(level.slug.clone());
        self.app.args.assets = Some(level.path.clone());
        // What this chapter starts with, when the run's own map memory
        // says so: the lives the chapter before it left at its ending
        // (`menu::carry_for`). The command's `--lives` still outranks
        // it, and the unlock-all word asks for none of it.
        let carry = self.carried_lives(&level.slug);
        let loaded = {
            let Some(renderer) = &mut self.app.renderer else { return false };
            World::load(&self.app.args, &self.app.launch, renderer, carry)
        };
        match loaded {
            Ok(world) => {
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

    /// Put the level's OWN green title card in front of the window:
    /// the cooked still, as large as fits with its authored shape,
    /// centred — the same fit the films keep. The level waits
    /// (nothing steps while the card stands, see `frame`); the card
    /// comes down on its beat or on any key, and the level's tune
    /// comes up with it gone, exactly as with a film.
    pub(crate) fn show_title(&mut self) {
        let Some(png) = self.world.level.as_ref().and_then(|l| l.manifest.title.as_ref()).map(|t| t.png.clone()) else {
            log::info!("no title card in the bundle: the game opens unframed");
            return;
        };
        let path = self.app.args.bundle().join(&png);
        let img = match image::open(&path) {
            Ok(img) => img.to_rgba8(),
            Err(e) => {
                log::warn!("the title card {png} does not open: {e}");
                return;
            }
        };
        let (w, h) = img.dimensions();
        let Some(renderer) = &mut self.app.renderer else {
            return;
        };
        let tex = renderer.upload_rgba("title", w, h, &img.into_raw());
        log::info!("the level's title card stands: {png} at {w}x{h}");
        self.run = RunState::TitleCard(TitleShow { tex, w, h, held: 0.0 });
    }

    /// The title card's frame: the still drawn into the whole window
    /// like a film's presentation, and ended when its beat has run —
    /// the only clock a still can have is the wall's.
    pub(crate) fn frame_title(&mut self, dt: f32) {
        let RunState::TitleCard(show) = &mut self.run else { return };
        show.held += dt;
        let (tex, w, h) = (show.tex, show.w, show.h);
        let over = show.held >= self.app.launch.title_beat;
        let (Some(window), Some(renderer), Some(surface)) =
            (self.app.window.clone(), &mut self.app.renderer, &self.app.surface)
        else {
            return;
        };
        let size = window.inner_size();
        let (rect, (sw, sh)) =
            frame_for(whole_level(&self.app.args, self.world.level.as_ref()), self.app.zoom, size.width, size.height);
        let [x, y, dw, dh] = films::fit(w as f32, h as f32, sw, sh);
        let camera = Camera::new(0.0, 0.0, sw, sh);
        // BLACK first, the whole picture: the card's own screen is a
        // black one, and the band this picture's shape leaves beside
        // the card belongs to that screen, not to the level underneath.
        let card = Sprite { tex, src: [0, 0, w, h], dst: [x, y, dw, dh], mode: SpriteMode::Normal };
        let sprites: Vec<Sprite> = match self.app.black_tex {
            Some(black) => {
                vec![Sprite { tex: black, src: [0, 0, 1, 1], dst: [0.0, 0.0, sw, sh], mode: SpriteMode::Normal }, card]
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
            .and_then(|l| l.manifest.films.iter().find(|f| f.role == role))
            .map(|f| f.file.clone())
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
        let secs: f64 = movie.frames.iter().map(|p| u64::from(p.hold.max(1)) as f64 / 70.0).sum();
        log::info!("the film {name} starts: {} presentations over {secs:.1} s of film", movie.frames.len(),);
        self.world.sound.stop_music();
        if !self.app.args.mute {
            self.world.sound.play_film(&name, &movie.audio, movie.channels);
        }
        let player = films::FilmPlayer::new(&name, width, height, &movie);
        let Some(first) = player.first_rgba() else {
            log::warn!("the film {name} has no frames: playing nothing");
            return;
        };
        let Some(renderer) = &mut self.app.renderer else {
            return;
        };
        let tex = match self.app.film_tex {
            Some((t, w, h)) if w == width && h == height => {
                renderer.update_rgba(t, &first);
                t
            }
            _ => renderer.upload_rgba(&name, width as u32, height as u32, &first),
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
            renderer.update_rgba(tex, &rgba);
        }
        let over = film.as_ref().is_some_and(films::FilmPlayer::finished);
        let (Some(window), Some(renderer), Some(surface), Some((tex, _, _)), Some((w, h))) = (
            self.app.window.clone(),
            &mut self.app.renderer,
            &self.app.surface,
            self.app.film_tex,
            film.as_ref().map(films::FilmPlayer::size),
        ) else {
            return;
        };
        let size = window.inner_size();
        let (rect, (sw, sh)) =
            frame_for(whole_level(&self.app.args, self.world.level.as_ref()), self.app.zoom, size.width, size.height);
        let [x, y, dw, dh] = films::fit(w as f32, h as f32, sw, sh);
        let camera = Camera::new(0.0, 0.0, sw, sh);
        let sprites = [Sprite { tex, src: [0, 0, w as u32, h as u32], dst: [x, y, dw, dh], mode: SpriteMode::Normal }];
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

/// Is a point inside a rectangle on the map's 320×200 band. The map's
/// asks are answered by the picture's region — the same rectangle the
/// frame draws — so a hit test and a draw can never drift apart.
pub(crate) fn inside(r: (f32, f32, f32, f32), pt: [f32; 2]) -> bool {
    pt[0] >= r.0 && pt[0] < r.0 + r.2 && pt[1] >= r.1 && pt[1] < r.1 + r.3
}

/// What a row's value is worth as a bar level: a switch is silence or
/// the top step, a slider its own level. Only asked for a slider row;
/// the other half is here so no row can stop the picture.
fn level_of(value: OptionValue) -> u32 {
    match value {
        OptionValue::Level(v) => v,
        OptionValue::Bool(on) => u32::from(on) * menu::SLIDER_STEPS,
    }
}

/// The rectangle an anchored picture covers on the map: the record's
/// own place, exactly as `place` draws it.
pub(crate) fn art_rect(p: &Paint) -> (f32, f32, f32, f32) {
    (-p.anchor[0] as f32, -p.anchor[1] as f32, p.w as f32, p.h as f32)
}

/// The rectangle a sheet label covers in a missing picture's place —
/// centred on its fallback spot, `below` standing it one line under,
/// exactly as `place_label` draws it.
fn sheet_rect(l: &Paint, spot: [i32; 2], below: bool) -> (f32, f32, f32, f32) {
    let top = if below { spot[1] as f32 + 6.0 } else { spot[1] as f32 };
    (spot[0] as f32 - l.w as f32 * 0.5, top, l.w as f32, l.h as f32)
}

/// The rectangle a screen word's ART covers, exactly as
/// `Game::draw_word_pair` draws it: the record's own place moved so the
/// word's middle stands on the row's spot. A screen's hit test and its
/// picture come from one place.
pub(crate) fn word_rect(p: &Paint, spot: [i32; 2]) -> (f32, f32, f32, f32) {
    let dy = spot[1] - (-p.anchor[1] + p.h as i32 / 2);
    (-p.anchor[0] as f32, (-p.anchor[1] + dy) as f32, p.w as f32, p.h as f32)
}

/// …and the rectangle a SHEET word covers where a record does not —
/// centred on the same spot, as the same drawer stands it.
fn sheet_word_rect(l: &Paint, spot: [i32; 2]) -> (f32, f32, f32, f32) {
    (spot[0] as f32 - l.w as f32 * 0.5, spot[1] as f32 - l.h as f32 * 0.5, l.w as f32, l.h as f32)
}

/// Place one uploaded picture at a spot on the map's 320×200 band,
/// scaled to it, minus the picture's own anchor — the same subtraction
/// every placed picture obeys (`menu::Composed::anchor`). The records
/// put their pictures on the map through this; `spot` is their place.
fn place(sprites: &mut Vec<Sprite>, p: &Paint, band: &Band, spot: [i32; 2]) {
    let (sx, sy) = (band.x0 + spot[0] as f32 * band.s, band.y0 + spot[1] as f32 * band.s);
    sprites.push(Sprite {
        tex: p.tex,
        src: [0, 0, p.w, p.h],
        dst: [
            sx - p.anchor[0] as f32 * band.s,
            sy - p.anchor[1] as f32 * band.s,
            p.w as f32 * band.s,
            p.h as f32 * band.s,
        ],
        mode: SpriteMode::Normal,
    });
}

/// A sheet label CENTRED on its fallback spot, so no word hangs off the
/// map whatever its length. `below` stands it one line under the spot —
/// under an arrow — else at it, as a corner word does.
fn place_label(sprites: &mut Vec<Sprite>, l: &Paint, band: &Band, spot: [i32; 2], below: bool) {
    let (sx, sy) = (band.x0 + spot[0] as f32 * band.s, band.y0 + spot[1] as f32 * band.s);
    let top = if below { sy + 6.0 * band.s } else { sy };
    sprites.push(Sprite {
        tex: l.tex,
        src: [0, 0, l.w, l.h],
        dst: [sx - l.w as f32 * band.s * 0.5, top, l.w as f32 * band.s, l.h as f32 * band.s],
        mode: SpriteMode::Normal,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::config::Args;
    use clap::Parser;
    use ll_render::Renderer;
    use std::path::Path;

    /// The shipped catalog's one entry: the level a started run
    /// stands on, named the way the catalog names it.
    fn zaria_01() -> levels::Level {
        levels::Level { slug: "zaria-01".into(), name: "ZARIA.01".into(), path: "assets_cooked/zaria-01".into() }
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
        let expected: Vec<(&str, &str)> = catalog.levels.iter().map(|l| (l.slug.as_str(), l.name.as_str())).collect();
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        game.show_menu();
        let RunState::Menu(m) = &game.run else {
            panic!("a bare launch stands on the menu");
        };
        let got: Vec<(&str, &str)> = m.entries.iter().map(|e| (e.slug.as_str(), e.name.as_str())).collect();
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
        let RunState::Menu(m) = &game.run else { panic!("still the menu") };
        assert_eq!(m.cursor, 0, "wrapping an equal number of times is standing still");
    }
    /// Paint-preparation, pinned ahead of the split (step 1): `paint_menu`
    /// reads and uploads ONCE — "uploaded once and kept between menus
    /// like the shared textures" — so a reopened map (a level's end, a
    /// restart, any later `show_menu`) stands on the same textures,
    /// never a second read. And the order law of every vector it builds:
    /// one word per corner in `menu::CORNERS` order, its fallback label
    /// spelling that corner's own word; one entry per option row in
    /// `menu::OPTION_ITEMS` order, the authored label present exactly
    /// where `menu::AUTHORED_LABELS` authors one; one line per
    /// `menu::CREDITS_LINES`; the invitation word there. No records are
    /// needed for these counts — they are the drawer's law either way.
    #[test]
    fn the_map_is_painted_once_and_keeps_the_forms_order() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        game.show_menu();
        let first = game.app.menu_paint.as_ref().expect("the first menu paints");
        assert_eq!(first.words.len(), menu::CORNERS.len(), "one word per corner of the map");
        for (j, w) in first.words.iter().enumerate() {
            let want = menu::label(&menu::CORNERS[j].word().to_uppercase(), 2).expect("the sheet spells the corners");
            assert_eq!(
                (usize::from(u16::try_from(w.label.w).unwrap()), usize::from(u16::try_from(w.label.h).unwrap())),
                (want.w, want.h),
                "and each fallback label is that corner's own word"
            );
        }
        assert!(first.invitation.is_some(), "the invitation word is prepared with the rest");
        assert_eq!(
            first.screen.options.len(),
            menu::OPTION_ITEMS.len(),
            "one label per option row, in the form's order"
        );
        assert_eq!(
            first.screen.option_labels.len(),
            menu::OPTION_ITEMS.len(),
            "and authored labels are indexed by ROW — as the drawer indexes them"
        );
        for (row, p) in first.screen.option_labels.iter().enumerate() {
            assert_eq!(
                p.is_some(),
                menu::AUTHORED_LABELS.iter().any(|(r, _, _)| *r == row),
                "row {row} carries an authored label exactly where one is authored"
            );
        }
        assert_eq!(first.screen.credits.len(), menu::CREDITS_LINES.len(), "one line per named credit, nothing else");
        // The once-law: a reopened map stands on the first upload,
        // not on a second read of the container.
        let kept =
            (first.words[0].label.tex, first.screen.options[0].tex, first.screen.on.tex, first.screen.ok_word.tex);
        game.show_menu();
        let again = game.app.menu_paint.as_ref().expect("and it stands again");
        assert_eq!(
            (again.words[0].label.tex, again.screen.options[0].tex, again.screen.on.tex, again.screen.ok_word.tex),
            kept,
            "a reopened menu is the SAME upload — read once, kept between menus"
        );
    }

    /// A window-side picture at a known size and anchor, built by
    /// hand: the hit-test law is GEOMETRY, and the point it must never
    /// drift from is where `place`/`place_label`/`draw_word_pair`
    /// stand the picture, not what any adapter uploaded.
    fn art(w: u32, h: u32, anchor: [i32; 2]) -> Paint {
        Paint { tex: ll_render::TexId::zero(), w, h, anchor }
    }

    /// The ONE empty screen paint: every part present at zero size, so
    /// it answers nothing anywhere and a test may stand one real thing
    /// in its place.
    fn empty_screen() -> ScreenPaint {
        let z = || art(0, 0, [0, 0]);
        ScreenPaint {
            plate: None,
            form: None,
            options: (0..menu::OPTION_ITEMS.len()).map(|_| z()).collect(),
            option_labels: (0..menu::OPTION_ITEMS.len()).map(|_| None).collect(),
            on: z(),
            off: z(),
            difficulty: ValuePaint { off: None, off_em: None, on: None, on_em: None },
            yes_no: ValuePaint { off: None, off_em: None, on: None, on_em: None },
            ok: None,
            ok_em: None,
            cancel: None,
            cancel_em: None,
            ok_word: z(),
            cancel_word: z(),
            bar_full: None,
            bar_empty: None,
            knob: None,
            knob_em: None,
            credits: vec![],
        }
    }

    /// A map paint carrying these corner words over that screen.
    fn map_paint(words: Vec<WordPaint>, screen: ScreenPaint) -> MenuPaint {
        MenuPaint { back: None, words, arrows: vec![], invitation: None, pointer: None, screen }
    }

    /// Hit-testing, pinned ahead of the split (step 1): a click answers
    /// exactly the rectangle the DRAWER covers. `inside` is half-open;
    /// `art_rect` is `place`'s subtraction (top-left at −anchor);
    /// `sheet_rect` centres a label on its spot and `below` stands it
    /// one line under; `word_rect` moves a record word so its MIDDLE
    /// stands on the row's spot, and `sheet_word_rect` centres the
    /// sheet's word on the same spot. On those, `word_over` answers
    /// the record's rectangle where the record is and the fallback
    /// label's where it is not; `arrow_over` answers an arrow by its
    /// WHOLE picture — pose and START word are one ask — and a label
    /// arrow by its place at the fallback spot. No adapter, no
    /// records: the rectangles are built by hand, and the test is that
    /// ask and picture share one law.
    #[test]
    fn a_point_answers_exactly_the_rectangle_that_stands() {
        // `inside` is half-open: the near edge belongs, the far edge
        // belongs to the next rectangle — so two touching asks never
        // both answer one point.
        let r = (10.0, 20.0, 30.0, 40.0);
        assert!(inside(r, [10.0, 20.0]) && inside(r, [39.99, 59.99]));
        assert!(!inside(r, [9.99, 20.0]) && !inside(r, [40.0, 60.0]));

        // `art_rect` is exactly what `place` covers: top-left at
        // MINUS the anchor, size as drawn.
        let p = art(40, 20, [-100, -50]);
        assert_eq!(art_rect(&p), (100.0, 50.0, 40.0, 20.0));
        assert!(inside(art_rect(&p), [100.0, 50.0]) && !inside(art_rect(&p), [140.0, 70.0]));

        // A sheet label is CENTRED on its spot; `below` stands it one
        // line under, exactly as `place_label` draws it.
        let l = art(30, 10, [0, 0]);
        assert_eq!(sheet_rect(&l, [100, 100], false), (85.0, 100.0, 30.0, 10.0));
        assert_eq!(sheet_rect(&l, [100, 100], true), (85.0, 106.0, 30.0, 10.0));

        // A record word on a screen row: the row's spot moves it only
        // UP OR DOWN, its middle centred on the row's line, while x
        // stays exactly where the record drew it — one pair's frames
        // serve every row of their kind (`draw_word_pair`). The
        // sheet's word centres on the spot itself.
        let word = art(20, 10, [-3, -7]); // the record's place: x=3
        let spot = [120, 90];
        let wr = word_rect(&word, spot);
        assert!(
            (wr.0 - 3.0).abs() < 1e-3 && (wr.1 + 5.0 - 90.0).abs() < 1e-3,
            "the word's middle on the row's line, its x at the record's place"
        );
        let sw = sheet_word_rect(&l, spot);
        assert!(
            (sw.0 + 15.0 - 120.0).abs() < 1e-3 && (sw.1 + 5.0 - 90.0).abs() < 1e-3,
            "the sheet word's middle stands on the spot"
        );

        // `word_over`: the record's rectangle where the record is…
        let words = vec![
            WordPaint { plain: Some(art(30, 20, [-8, -4])), emphasis: None, label: art(10, 10, [0, 0]) },
            WordPaint { plain: None, emphasis: None, label: art(40, 12, [0, 0]) },
        ];
        let paint = map_paint(words, empty_screen());
        assert_eq!(Game::word_over([20.0, 10.0], &paint), Some(0), "the record word answers at its own rectangle");
        assert_eq!(Game::word_over([50.0, 10.0], &paint), None, "and nothing outside it");
        // …and the fallback label's at the fallback place where it is not.
        let fb = sheet_rect(&paint.words[1].label, menu::FALLBACK_WORD_SPOTS[1], false);
        assert_eq!(
            Game::word_over([fb.0 + 20.0, fb.1 + 6.0], &paint),
            Some(1),
            "the corner with no record answers where its label STANDS"
        );

        // `arrow_over`: pose and START word are ONE ask — a point on
        // either answers the same standing index…
        let a = MenuPaint {
            back: None,
            words: vec![],
            arrows: vec![ArrowPaint {
                pose: Some(art(50, 30, [-60, -10])),
                start: Some(art(40, 12, [-70, -50])),
                name: None,
                label: None,
            }],
            invitation: None,
            pointer: None,
            screen: empty_screen(),
        };
        assert_eq!(Game::arrow_over([70.0, 20.0], &a, &[0]), Some(0), "the pose answers");
        assert_eq!(
            Game::arrow_over([80.0, 55.0], &a, &[0]),
            Some(0),
            "and so does the START word — one picture, one ask"
        );
        // …and a chapter with no record answers at its label's place.
        let la = art(44, 12, [0, 0]);
        let a2 = MenuPaint {
            arrows: vec![ArrowPaint { pose: None, start: None, name: None, label: Some(art(44, 12, [0, 0])) }],
            ..a
        };
        let lr = sheet_rect(&la, menu::FALLBACK_ARROW_SPOTS[0], true);
        assert_eq!(
            Game::arrow_over([lr.0 + 2.0, lr.1 + 2.0], &a2, &[0]),
            Some(0),
            "a label arrow answers where its label stands"
        );
        assert_eq!(Game::arrow_over([lr.0 - 1.0, lr.1 + 2.0], &a2, &[0]), None, "and not beside it");
    }

    /// `item_over` on an OPCJE screen: a row answers by its label at
    /// the sheet spot, by its AUTHORED label at the label column's
    /// edge (NOT the sheet spot behind it), by its value pair where
    /// that stands, and across a slider's whole track; the bottom
    /// words answer as the rows past the switches, at the sheet
    /// rectangles the drawer stands them at. Same law, same
    /// rectangles — pinned ahead of the split.
    #[test]
    fn an_opcje_point_answers_its_row_by_what_the_drawer_stands() {
        let mut screen = empty_screen();
        // Every row carries a real sheet label (that is what the form
        // stands when its record spells nothing); row 3 (JOYSTICK)
        // also gets an AUTHORED label at the label edge and its
        // TAK/NIE pair at the value spot.
        screen.options = (0..menu::OPTION_ITEMS.len()).map(|_| art(50, 12, [0, 0])).collect();
        screen.option_labels[3] = Some(art(60, 12, [0, 0]));
        let on = art(24, 10, [-12, -5]);
        screen.yes_no.on = Some(art(24, 10, [-12, -5]));
        screen.ok_word = art(20, 10, [0, 0]);
        screen.cancel_word = art(30, 10, [0, 0]);
        let paint = map_paint(vec![], screen);

        // A row's sheet label answers at its sheet rectangle — the
        // centred spot the drawer stands it at, not the row origin.
        let lr = sheet_rect(&paint.screen.options[1], menu::OPTION_ROWS[1], false);
        assert_eq!(
            Game::item_over([lr.0 + 1.0, lr.1 + 1.0], &paint, menu::Screen::Opcje),
            Some(1),
            "the sheet label's rectangle answers its row"
        );
        // The authored label answers where it STANDS — the label
        // column's edge — as the drawer put it, not the sheet spot.
        let er = art(60, 12, [0, 0]);
        let e = menu::OPTION_LABEL_EDGE;
        assert_eq!(
            Game::item_over(
                [e[0] as f32 - er.anchor[0] as f32 + 1.0, e[1] as f32 - er.anchor[1] as f32 + 1.0],
                &paint,
                menu::Screen::Opcje
            ),
            Some(3),
            "the authored label answers at the edge it stands at"
        );
        // Its value pair answers where the pair stands: the word's
        // middle on the row's value spot — `word_rect`, one law.
        let vr = word_rect(&on, [menu::OPTION_VALUE_X, menu::OPTION_ROWS[3][1]]);
        assert_eq!(
            Game::item_over([vr.0 + 12.0, vr.1 + 5.0], &paint, menu::Screen::Opcje),
            Some(3),
            "the value word answers where it stands"
        );
        // A slider row is answered across its whole track — the bar,
        // not a word (asked 2026-12-02: a slider is touched, not read),
        // and only across it: past either end no row answers.
        let [tx0, tx1, ty] = menu::OPTION_TRACKS[0];
        assert_eq!(
            Game::item_over([tx0 as f32 - 2.0, ty as f32], &paint, menu::Screen::Opcje),
            Some(1),
            "the bar's track answers its row"
        );
        assert_eq!(
            Game::item_over([tx1 as f32 + 5.0, ty as f32], &paint, menu::Screen::Opcje),
            None,
            "past the track's far end nothing answers"
        );
        // The two bottom words are rows past the switches, answered at
        // the sheet rectangles the drawer stands them at.
        let rows = menu::OPTION_ITEMS.len() + menu::SCREEN_BUTTONS;
        let ok_r = sheet_word_rect(&paint.screen.ok_word, menu::SCREEN_OK_ROW);
        let cancel_r = sheet_word_rect(&paint.screen.cancel_word, menu::SCREEN_CANCEL_ROW);
        assert_eq!(
            Game::item_over([ok_r.0 + 1.0, ok_r.1 + 1.0], &paint, menu::Screen::Opcje),
            Some(rows - menu::SCREEN_BUTTONS),
            "OK answers as its row"
        );
        assert_eq!(
            Game::item_over([cancel_r.0 + 1.0, cancel_r.1 + 1.0], &paint, menu::Screen::Opcje),
            Some(rows - 1),
            "and ANULUJ as the last"
        );
    }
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
    /// The chain edge of a win, with only one level registered (P5):
    /// the ending has been seen, the catalog lists nothing after
    /// ZARIA.01, so the MAIN MENU takes the run — the journal's
    /// "Skipped until the menu and ZARIA.02 exist", now answered by
    /// the half that exists. (The catalog's ORDER itself — next for
    /// first, none for last — is the `levels::next` unit test.) The
    /// win is also the map's memory: the level counts as finished,
    /// and the menu it returns to is a real menu, the same level
    /// standing there named and startable again.
    #[test]
    fn a_finished_level_with_no_next_returns_to_the_menu() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        assert!(game.start_level(&zaria_01()));
        game.level_chain_on();
        assert!(matches!(game.run, RunState::Menu(_)), "no next in the catalog: the menu lists what CAN be played");
        assert!(game.progress.ever_started(), "the map remembers the run started this level");
        let slugs: Vec<String> = vec!["zaria-01".into()];
        assert_eq!(
            menu::unlocked(&slugs, game.progress.wins()),
            1,
            "the ending, not the visit, is what the map remembers"
        );
        // And the menu it returns to still works: the same level the
        // run just finished stands there, startable again.
        game.menu_confirm();
        assert!(
            matches!(game.run, RunState::TitleCard(_) | RunState::Playing),
            "the menu a win returns to is a real menu"
        );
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
        if let RunState::Menu(m) = &game.run {
            let slugs: Vec<String> = m.entries.iter().map(|e| e.slug.clone()).collect();
            assert_eq!(
                menu::invitation(&slugs, &game.progress, game.app.launch.unlock_all),
                Some(0),
                "the map raises its one START invitation again"
            );
        }
    }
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
        game.level_chain_on();
        let written = menu::Progress::read_from(&save);
        assert_eq!(written.wins(), &["zaria-01".to_string()], "the ending is the map's memory now");
        assert_eq!(written.left_at("zaria-01"), Some(2), "and the lives its ending left with it");
        // A new process reads that memory where its own walk begins.
        let mut next = Game::empty(asked());
        next.framed_start = true;
        next.read_map_memory();
        assert_eq!(next.progress.left_at("zaria-01"), Some(2), "what the last process saved stands again");
        assert_eq!(next.carried_lives("zaria-01"), None, "the FIRST chapter carries nothing, memory or no memory");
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

    /// Opens the OPCJE screen the way the keys do: the corner group, the
    /// fourth corner's word, and its confirm. Shared by the two screens'
    /// tests, so neither one drifts from how the map actually asks.
    fn open_opcje(game: &mut Game) {
        game.menu_mode();
        // The walk starts from the corner group's first word, wherever
        // the rows left the cursor.
        if let RunState::Menu(m) = &mut game.run {
            m.cursor = 0;
        }
        for _ in 0..3 {
            game.menu_cursor(true); // wyjscie → restart → autorzy → opcje
        }
        game.menu_confirm();
        if let RunState::Menu(m) = &game.run {
            assert_eq!(m.screen, Some(menu::Screen::Opcje), "opcje opens its screen");
            assert!(!m.corners, "the keys walk the rows now");
            assert_eq!(m.cursor, 0, "the screen opens standing on its first row");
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
        if let RunState::Menu(m) = &game.run {
            assert_eq!(m.screen, None, "OK puts the map back");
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
        if let RunState::Menu(m) = &game.run {
            assert_eq!(m.screen, None, "ANULUJ puts the map back too");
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
        let RunState::Menu(m) = &game.run else { panic!("a bare launch stands on the menu") };
        assert!(!m.corners && m.cursor == 0, "the map opens on the chapter group, at its first arrow");
        let chapters = game.map_standing().len();
        assert!(chapters >= 1, "the first chapter always stands");
        for _ in 0..chapters * 2 + 1 {
            game.menu_cursor(true);
            let RunState::Menu(m) = &game.run else { panic!("still the menu") };
            assert!(!m.corners && m.cursor < chapters, "the chapter group wraps inside itself, never past what stands");
        }
        // Up/down switches to the corner group; the cursor re-stands
        // inside it and the walk cycles every word.
        game.menu_mode();
        let RunState::Menu(m) = &game.run else { panic!("still the menu") };
        assert!(m.corners, "up/down puts the keys on the corner group");
        assert!(m.cursor < menu::CORNERS.len(), "the cursor re-stands inside the new group");
        for j in 1..=menu::CORNERS.len() {
            game.menu_cursor(true);
            if let RunState::Menu(m) = &game.run {
                assert_eq!(m.cursor, j % menu::CORNERS.len(), "the corner walk cycles every word");
            }
        }
        // The form's own corner word opens its screen, and the group
        // becomes the switches plus the form's two bottom words.
        for _ in 0..3 {
            game.menu_cursor(true); // wyjscie → restart → autorzy → opcje
        }
        game.menu_confirm();
        let RunState::Menu(m) = &game.run else { panic!("a screen stands over the map") };
        assert_eq!(m.screen, Some(menu::Screen::Opcje), "the corner's word opens the screen it answers with");
        assert!(!m.corners && m.cursor == 0, "the screen puts the keys on its rows, at the first");
        let rows = menu::OPTION_ITEMS.len() + menu::SCREEN_BUTTONS;
        for k in 1..=rows {
            game.menu_cursor(true);
            if let RunState::Menu(m) = &game.run {
                assert_eq!(m.cursor, k % rows, "the row walk steps through every row and wraps");
                assert_eq!(m.screen, Some(menu::Screen::Opcje), "walking the rows never closes the screen");
            }
        }
        // The switch works over an open screen too: corners out, rows
        // back — the cursor re-stands inside each group, never past it.
        game.menu_mode();
        if let RunState::Menu(m) = &game.run {
            assert!(m.corners, "the keys can leave the rows for the corners again");
        }
        game.menu_cursor(true);
        if let RunState::Menu(m) = &game.run {
            assert_eq!(m.cursor, 1, "and the corner walk still walks the corners");
        }
        game.menu_mode();
        let RunState::Menu(m) = &game.run else { panic!("still the menu") };
        assert!(!m.corners && m.cursor < rows, "back over the screen, the cursor re-stands inside its rows");
        assert_eq!(m.screen, Some(menu::Screen::Opcje), "the screen stands through all of it");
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
        if let RunState::Menu(m) = &mut game.run {
            m.cursor = 0;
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
        assert!(
            game.map_standing().len() > 1,
            "with the word up the records give the map chapters the catalog does not list"
        );
        game.menu_cursor(true); // to the second chapter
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
        if let RunState::Menu(m) = &game.run {
            assert_eq!(m.screen, Some(menu::Screen::Autorzy), "the corner opens its screen and keeps the map");
        } else {
            panic!("a screen stands over the map, not instead of it");
        }
        game.menu_confirm(); // the credits have one row: the way back
        assert!(matches!(game.run, RunState::Menu(_)), "the map stands on after its screen");
        if let RunState::Menu(m) = &game.run {
            assert_eq!(m.screen, None, "the back row puts the map back");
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
        if let RunState::Menu(m) = &mut game.run {
            m.held_ask = Some(menu::Ask::Corner(0)); // the pointer stands on wyjscie
        }
        game.menu_click();
        assert!(matches!(game.run, RunState::Ended), "the click answers the held corner as the key would");
    }
    /// The arrow's ask is its whole picture and the press is a state
    /// one can SEE change (asked 2026-12-02: "on hover mouse to
    /// 'start' arrow it should be 'pressed' and title should change to
    /// sprite 'ZARIA I'"). Standing on the invitation's word end holds
    /// the ask; the map was drawing the invitation with nothing pressed
    /// before that, and draws the arrow itself moved down one px, in
    /// its unchanged reds, plus the level's own name after it.
    /// The stage the ask-the-map tests stand on: a bare launch's map,
    /// adapter and records included, its paint taken. None — with the
    /// word §Input roots asks — when the records are not here; silent
    /// when there is no adapter, as `belt_bundle` is.
    fn fresh_map_painted() -> Option<(Game, MenuPaint)> {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return None; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        if !root.join("data/ANIMACJE").is_file() {
            eprintln!(
                "skip: ANIMACJE is not here, and the arrows are the records' own (docs/testing-and-harness.md §Input roots)"
            );
            return None;
        }
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        game.show_menu();
        let paint = game.app.menu_paint.take().expect("the map painted once");
        Some((game, paint))
    }

    #[test]
    fn hovering_the_start_word_asks_the_map_and_presses_the_arrow() {
        let Some((mut game, paint)) = fresh_map_painted() else { return };
        let RunState::Menu(m) = &mut game.run else { panic!("a bare launch stands on the map") };
        assert!(!m.asked, "a map nobody has asked yet presses nothing");
        let band = Band { x0: 0.0, y0: 0.0, s: 1.0 };
        let mut rest: Vec<Sprite> = Vec::new();
        Game::draw_arrows(&mut rest, Some(&paint), &band, m, &[0], Some(0));
        // The invitation's word end — the drawn word below the arrow's
        // head, part of the same ask, not a separate one.
        let word = paint.arrows[0].start.as_ref().expect("the chapter's invitation is its record's");
        m.pointer = Some([-word.anchor[0] as f32 + word.w as f32 - 3.0, -word.anchor[1] as f32 + word.h as f32 - 3.0]);
        Game::pointer_ask(m, Some(&paint), &[0]);
        assert_eq!(m.held_ask, Some(menu::Ask::Arrow(0)), "standing on the word is standing on the arrow");
        assert!(!m.corners && m.cursor == 0, "the held ask becomes the one cursor, on the arrow group");
        assert!(m.asked, "standing on an ask IS asking the map");
        let mut asked: Vec<Sprite> = Vec::new();
        Game::draw_arrows(&mut asked, Some(&paint), &band, m, &[0], Some(0));
        let standing = paint.arrows[0].pose.as_ref().expect("the chapter record carries its own red arrow");
        let name = paint.arrows[0].name.as_ref().expect("the chapter record carries the level's own name");
        let has = |v: &[Sprite], p: &Paint| v.iter().any(|s| s.tex == p.tex);
        let at = |v: &[Sprite], p: &Paint| -> Option<[f32; 4]> { v.iter().find(|s| s.tex == p.tex).map(|s| s.dst) };
        assert!(
            !has(&rest, standing) && !has(&rest, name),
            "at rest the map shows the invitation frame, unpressed and nameless"
        );
        assert!(
            has(&asked, standing) && has(&asked, name),
            "the held ask keeps the arrow's OWN reds and raises its name"
        );
        // The press is a move, not a recolour: the same picture, one
        // map px lower than its anchor place (asked 2026-12-02:
        // "hold on arrow shouldnt change color, should give pressed
        // effect"). The band here is the identity, so the unshifted
        // place is exactly the anchor law.
        let pressed = at(&asked, standing).expect("the pressed arrow is the same picture as the standing one");
        let want = [
            -standing.anchor[0] as f32 + menu::PRESS_SHIFT[0] as f32,
            -standing.anchor[1] as f32 + menu::PRESS_SHIFT[1] as f32,
            standing.w as f32,
            standing.h as f32,
        ];
        assert_eq!(pressed, want, "the press is the move down, colours unchanged");
        assert!(
            has(&rest, word) && !has(&asked, word),
            "the title SWITCHES: asked, the START word gives way to the name — never both at once"
        );
        // The asked map draws nothing of the chapter beyond the moved
        // arrow and the name: the invitation word has given way.
        let drawn = asked
            .iter()
            .filter(|s| s.tex == standing.tex || paint.arrows[0].name.as_ref().is_some_and(|n| s.tex == n.tex))
            .count();
        assert_eq!(drawn, asked.len(), "the only chapter art the asked map draws is the pressed arrow and the name");
    }
    /// The other half of the name law (asked 2026-12-02, later that
    /// same day: "all level names appears at once, should be visible
    /// only arrows, on hold should appears names"): a run that HAS
    /// begun shows its chapters as ARROWS ONLY at rest — no name
    /// anywhere — and the one held ask answers with the arrow moved
    /// one px down in its unchanged reds, and its name. This
    /// supersedes the earlier "after first
    /// lauch other arrow with ZARIA level name".
    /// The stage both halves of the name-and-press law stand on: an
    /// adapter, the records, and a run that HAS begun its level with
    /// its map up and painted. None — with the word §Input roots
    /// asks for — when the records are not here; silent when there is
    /// no adapter, as `belt_bundle` is.
    fn started_run_on_its_map() -> Option<(Game, MenuPaint)> {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return None; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        if !root.join("data/ANIMACJE").is_file() {
            eprintln!(
                "skip: ANIMACJE is not here, and the names are the records' own (docs/testing-and-harness.md §Input roots)"
            );
            return None;
        }
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        assert!(game.start_level(&zaria_01()), "the run stands on a level first");
        game.show_menu();
        let paint = game.app.menu_paint.take().expect("the map painted once");
        Some((game, paint))
    }

    #[test]
    fn a_started_run_shows_only_arrows_and_names_the_held_one() {
        let Some((mut game, paint)) = started_run_on_its_map() else { return };
        let RunState::Menu(m) = &mut game.run else { panic!("the menu took the run") };
        assert!(!m.asked, "a fresh map presses nothing even of a started run");
        let band = Band { x0: 0.0, y0: 0.0, s: 1.0 };
        let mut rest: Vec<Sprite> = Vec::new();
        Game::draw_arrows(&mut rest, Some(&paint), &band, m, &[0], None);
        let arrow = paint.arrows[0].pose.as_ref().expect("the chapter record carries its own red arrow");
        let name = paint.arrows[0].name.as_ref().expect("the chapter record carries the level's own name");
        let word = paint.arrows[0].start.as_ref().expect("the chapter record carries its START invitation");
        let has = |v: &[Sprite], p: &Paint| v.iter().any(|s| s.tex == p.tex);
        let at = |v: &[Sprite], p: &Paint| -> Option<[f32; 4]> { v.iter().find(|s| s.tex == p.tex).map(|s| s.dst) };
        assert!(has(&rest, arrow), "a standing chapter shows its own red arrow, nothing more");
        assert!(!has(&rest, name), "and NO name — at rest the map is arrows only (asked 2026-12-02)");
        assert!(
            !has(&rest, word),
            "the START word is gone once ANY level has begun — it marks a run that has played nothing (asked 2026-12-02)"
        );
        // The hold: keys have asked the map and stand on this chapter.
        m.asked = true;
        let mut held: Vec<Sprite> = Vec::new();
        Game::draw_arrows(&mut held, Some(&paint), &band, m, &[0], None);
        assert!(has(&held, arrow) && has(&held, name), "the held chapter keeps its OWN reds and only now names itself");
        let (still, press) = (at(&rest, arrow).expect("the resting arrow stands at its anchor"), at(&held, arrow));
        assert_eq!(
            press,
            Some([still[0] + menu::PRESS_SHIFT[0] as f32, still[1] + menu::PRESS_SHIFT[1] as f32, still[2], still[3],]),
            "the press is the MOVE down — the same picture, its colours unchanged (asked 2026-12-02)"
        );
        assert_eq!(
            held.iter().filter(|s| s.tex == arrow.tex).count(),
            1,
            "the arrow is not doubled under the press: one picture, moved"
        );
    }
    /// THE TITLE IS THE FOREGROUND (asked 2026-12-02: "levels titles
    /// in menu should be foreground, not be cover by arrows"): the name
    /// a held ask raises is laid AFTER every arrow the map stands, so
    /// no other chapter's arrow is painted over it. The order in the
    /// list IS the engine's foreground — a later sprite covers an
    /// earlier one — so the order is what a picture can be pinned by.
    #[test]
    fn a_held_chapters_name_stands_over_every_arrow() {
        let Some((mut game, paint)) = started_run_on_its_map() else { return };
        // The word is what stands every chapter (the standing law), and
        // this law is about the whole group — so the map is drawn with
        // it up.
        let RunState::Menu(frame) = &game.run else { panic!("a started run stands on its map") };
        let slugs: Vec<String> = frame.entries.iter().map(|e| e.slug.clone()).collect();
        let standing: Vec<usize> = menu::stands(paint.arrows.len(), &slugs, &game.progress, true);
        let RunState::Menu(m) = &mut game.run else { panic!("a started run stands on its map") };
        let held = 1.min(standing.len() - 1);
        m.cursor = held;
        m.asked = true;
        let band = Band { x0: 0.0, y0: 0.0, s: 1.0 };
        let mut sprites: Vec<Sprite> = Vec::new();
        Game::draw_arrows(&mut sprites, Some(&paint), &band, m, &standing, None);
        let laid_at = |p: &Paint| sprites.iter().position(|s| s.tex == p.tex);
        let name = paint.arrows[held].name.as_ref().expect("the chapter record carries the level's own name");
        let named = laid_at(name).expect("the held chapter is named");
        let arrows: Vec<usize> =
            standing.iter().filter_map(|&i| paint.arrows[i].pose.as_ref().and_then(laid_at)).collect();
        assert_eq!(arrows.len(), standing.len(), "every chapter stands on its own arrow");
        assert!(
            arrows.iter().all(|k| *k < named),
            "no arrow is laid after the title: the name is the map's foreground"
        );
    }

    /// The map's arrows as `frame_menu` draws them, the invitation
    /// taken from the run's own state and flags.
    fn map_arrows(game: &Game, paint: &MenuPaint) -> Vec<Sprite> {
        let RunState::Menu(m) = &game.run else { panic!("the menu took the map") };
        let slugs: Vec<String> = m.entries.iter().map(|e| e.slug.clone()).collect();
        let standing =
            menu::stands(paint.arrows.len().max(m.entries.len()), &slugs, &game.progress, game.app.launch.unlock_all);
        let band = Band { x0: 0.0, y0: 0.0, s: 1.0 };
        let mut sprites = Vec::new();
        Game::draw_arrows(
            &mut sprites,
            Some(paint),
            &band,
            m,
            &standing,
            menu::invitation(&slugs, &game.progress, game.app.launch.unlock_all),
        );
        sprites
    }

    /// THE UNLOCK-ALL WORD SILENCES THE INVITATION (asked 2026-12-02:
    /// "on, all levels flag start title shouldn appears"): while the
    /// temporary word stands, no chapter carries the START frame —
    /// every chapter stands as a plain arrow, for a run told it may
    /// play anywhere is asked to start nothing.
    #[test]
    fn the_unlock_all_word_takes_the_invitation_down() {
        let Some((mut game, paint)) = fresh_map_painted() else { return };
        let word = paint.arrows[0].start.as_ref().expect("the chapter record carries its START invitation");
        let arrow = paint.arrows[0].pose.as_ref().expect("the chapter record carries its own red arrow");
        let has = |v: &[Sprite], p: &Paint| v.iter().any(|s| s.tex == p.tex);
        // Without the word, the first arrow wears it — the law that
        // stands, so the next paragraph is not an accident.
        let RunState::Menu(m) = &game.run else { panic!("a bare launch stands on the map") };
        let slugs: Vec<String> = m.entries.iter().map(|e| e.slug.clone()).collect();
        assert_eq!(
            menu::invitation(&slugs, &game.progress, false),
            Some(0),
            "a run that has played nothing is invited to the first"
        );
        let invited = map_arrows(&game, &paint);
        assert!(has(&invited, word), "the invitation rides the first chapter, in its record's own frame");
        // With the word up, nothing to invite: no START frame anywhere,
        // every chapter standing as its own plain arrow.
        game.app.launch.unlock_all = true;
        let opened = map_arrows(&game, &paint);
        let wears_a_word = |s: &Sprite| paint.arrows.iter().any(|a| a.start.as_ref().is_some_and(|p| p.tex == s.tex));
        assert!(!opened.iter().any(wears_a_word), "no chapter wears the START word under the unlock-all flag");
        assert!(has(&opened, arrow), "and every chapter stands as its own arrow");
    }

    /// THE MAP STANDS THE RUN'S WAY (asked 2026-12-02: "all arrows
    /// should be visible only with that param/option unlock all"),
    /// pinned as DRAWN: the arrow pictures the map puts up are exactly
    /// the standing chapters — one for a run that has finished nothing
    /// (the first chapter, always reachable), and every chapter the
    /// records carry while the temporary word stands.
    #[test]
    fn the_map_draws_only_the_arrows_that_stand() {
        let Some((mut game, paint)) = fresh_map_painted() else { return };
        let drawn = |sprites: &[Sprite], i: usize| {
            let a = &paint.arrows[i];
            [a.pose.as_ref(), a.start.as_ref()].into_iter().flatten().any(|p| sprites.iter().any(|s| s.tex == p.tex))
        };
        let closed = map_arrows(&game, &paint);
        assert!(drawn(&closed, 0), "the first chapter stands, whatever the run has done");
        let others = (1..paint.arrows.len()).filter(|&i| drawn(&closed, i)).count();
        assert_eq!(others, 0, "a run that has finished nothing stands no other arrow");
        // A finished chapter stands the arrow AFTER it — and no further
        // than the game lists: only ZARIA.01 is registered today, so a
        // run that has won it still stands one arrow (the next chapter
        // exists as the record's art, not as a level; `menu::stands`
        // and `menu::unlocked` bound the way by the catalog, and
        // `the_map_stands_the_reached_chapters_and_the_word_stands_all`
        // pins the two-level case).
        game.progress.win("zaria-01", Some(3));
        let won_a_run = map_arrows(&game, &paint);
        assert_eq!(
            (1..paint.arrows.len()).filter(|&i| drawn(&won_a_run, i)).count(),
            0,
            "the way is a prefix over what the game lists: no arrow for a chapter it has none of"
        );
        // The word is what shows the whole map.
        game.app.launch.unlock_all = true;
        let opened = map_arrows(&game, &paint);
        assert_eq!(
            (0..paint.arrows.len()).filter(|&i| drawn(&opened, i)).count(),
            paint.arrows.len(),
            "the unlock-all word stands every chapter the map carries"
        );
    }

    /// The chain's END is the menu (the exit phrase's middle edge,
    /// not a dead file): with a `--data` whose one boot screen does
    /// not parse, the screen is passed over with a word and the
    /// chain's end stands the menu over the catalog.
    #[test]
    fn the_end_of_the_boot_chain_is_the_menu() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let dir = std::env::temp_dir().join("leo-bogus-boot-chain");
        std::fs::create_dir_all(&dir).expect("a temp data dir");
        std::fs::write(dir.join("LOGO.IS"), b"not a film").expect("write the bogus screen");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute", "--data", dir.to_str().unwrap()]));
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
        let first = World::load(&args, &Launch::default(), &mut renderer, None).expect("the level loads offscreen");
        assert!(first.level.is_some() && first.lion.is_some() && first.terrain.is_some());
        assert!(!first.creatures.is_empty(), "the level's animals come with it");
        let animals = first.creatures.len();
        drop(first);
        let again = World::load(&args, &Launch::default(), &mut renderer, None)
            .expect("a second load through the SAME renderer");
        assert_eq!(again.creatures.len(), animals, "one level reads the same every time");
        // And the renderer stands on, ready for the next picture.
        let _keep = renderer.upload_rgba("the-renderer-stands", 1, 1, &[0, 0, 0, 255]);
    }
    /// THE LIVES A LEVEL STARTS ON, in the order the words rank
    /// (asked 2026-12-02: "if i finish zaria 1 with 2 lives zaria 2
    /// starts with 2 lives"): the command's own `--lives` first, the
    /// map's memory of the chapter before second, the level's shipped
    /// count last. `menu::carry_for` is what decides the number and
    /// when it applies; this pins that the number reaches the world.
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
            Some(2),
        )
        .expect("the level loads offscreen");
        assert_eq!(carried.lives, 2, "the lives the chapter before left are what this one stands on");
        let asked = World::load(
            &Args::parse_from(["ll-game", "--assets", bundle, "--mute", "--lives", "1"]),
            &Launch::default(),
            &mut renderer,
            Some(4),
        )
        .expect("the scenario loads offscreen");
        assert_eq!(asked.lives, 1, "a number the command asked for outranks the memory");
        let plain = World::load(
            &Args::parse_from(["ll-game", "--assets", bundle, "--mute"]),
            &Launch::default(),
            &mut renderer,
            None,
        )
        .expect("and with neither word the level's own count stands");
        assert_eq!(plain.lives, 5, "the shipped count is the level's own");
    }
}
