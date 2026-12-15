//! The engine: loads a cooked bundle, runs the winit event loop,
//! animates and moves the lion, follows it with a proper 2D camera, and
//! walks the run through the boot chain, title card, menu and level
//! switch.
//!
//! This is the engine's library root. It declares every engine module
//! (`pub mod`), holds the run frame — `Args`, `App`, `World`, `Game`
//! and the `RunState` table — and exposes `run()`, the entry sequence
//! the binary calls: logger first, then `Args::parse()`, then the run.
//! The binary (`main.rs`) is the launcher and holds nothing else.
//!
//! Debug keys: arrows/A/D walk; G toggles the ground-polyline overlay;
//! R resets the lion; +/- change zoom; M hushes or restores the level's
//! tune; Esc quits.
use std::collections::BTreeMap;
use std::time::Instant;

use anyhow::Result;
use clap::Parser;
use ll_cook::manifest::{BakedLayer, FILM_LEVEL_END, Manifest, PlacedObject};

use ll_render::{Camera, FrameUnavailable, Lens, Renderer, Sprite, TexId, WindowBinding};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowAttributes, WindowId};

pub mod answers;
pub mod assets;
pub mod combat;
pub mod config;
pub mod creatures;
pub mod entities;
pub mod films;
pub mod flow;
pub mod follow;
pub mod gadgets;
pub mod harness;
pub mod harpoon;
pub mod inputs;
pub mod items;
pub mod keymap;
pub mod layer_art;
pub mod level_build;
pub mod level_screens;
pub mod levels;
pub mod lion;
pub mod map_memory;
pub mod mechanics;
pub mod menu;
pub mod plant_art;
pub mod plant_throw;
pub mod playback;
pub mod powerups;
pub mod present;
pub mod rope_art;
pub mod rows;
pub mod screens;
pub mod sound;
pub mod state;
pub mod terrain;
pub mod thrown;
pub mod tunables;
pub mod view;
pub mod wall_art;
pub mod world;

use combat::{FightState, step_fight};
use config::{Args, Launch};
use creatures::Creature;
use entities::Balloon;
use gadgets::tick_gadgets;
use harness::{run_shot, sim_target};
use items::ItemKind;
use keymap::{KeyAction, KeyMap, Pad};
use level_build::{death_line, world_size};
use lion::{Action, BODY_HALF, Facing, Lion, PHYS_DT, StepInput};
use mechanics::{Boulder, Supply, Waterfall};
use playback::stretch_deflation;
use powerups::steer_input;
use present::lion_body;
use state::{Game, RunState};
use terrain::Terrain;
use thrown::{ThrowRecord, Thrown, step_throws};
use tunables::Tunables;
use view::{frame_for, whole_level};
use world::World;

/// The window side of a run: the window, the renderer that draws through it,
/// the shared pictures, and the configuration the game was launched with. `App`
/// outlives every level: `World::load` uploads a level's textures through this
/// renderer, and swapping a `World` in or out (docs/archive/REFACTOR-PLAN.md
/// P3's Exit) never recreates any of them.
struct App {
    args: Args,
    renderer: Option<Renderer>,
    window: Option<std::sync::Arc<Window>>,
    surface: Option<WindowBinding<'static>>,
    zoom: f32,
    show_ground: bool,
    /// Backdrop layers on/off (`--no-bg`, `B`): a test switch, so the
    /// ground line, placements and actors can be judged without
    /// anything painted behind them.
    show_bg: bool,
    debug_tex: Option<TexId>,
    /// A whole-screen black for the life's cutscene (the deflation,
    /// as the original plays it: black background, animation centred).
    black_tex: Option<TexId>,
    /// The ONE texture a cutscene film re-presents its frames into
    /// (with its size, so a same-sized film reuses it). The renderer's
    /// cache, kept between cuts like the shared textures above; which
    /// film is standing, if any, is `RunState`'s to say.
    film_tex: Option<(TexId, usize, usize)>,
    /// The main map's uploaded pictures (`state::MenuPaint`), read
    /// once from the game's own `ANIMACJE` records and kept between
    /// menus like the shared textures: the map is the game's, not a
    /// level's, and no reopening of it re-reads or re-uploads.
    menu_paint: Option<state::MenuPaint>,
    /// The game's own continuation ask — the `kontyn` record of the
    /// screens bundle the map reads, and the pictures that record
    /// names, uploaded — read once for the same reason and kept the
    /// same way. Which ask stands, when, is the run's (`level_screens`).
    continue_ask: Option<crate::level_screens::ContinueAsk>,
    /// Where the system mouse stands in the window, in window pixels
    /// (`None` until it first moves in). Only the menu listens to it:
    /// `screens::frame_menu` maps it onto the map, draws the records'
    /// pointer there, and a left click answers the ask it stands on.
    pointer: Option<(f64, f64)>,
    /// The key map: what a physical key MEANS (`keymap` is the data
    /// table of the shipped bindings; `--config` rebinds the actions
    /// it names). Like the rest of this side it outlives every level:
    /// keys are the launch's, not a level's.
    keys: KeyMap,
    /// Everything the run runs by, already resolved through
    /// default → file → flag (`config::Launch`): window shape, zoom,
    /// audio, HUD scale, the cut beats. Read by the parts that
    /// honour them; the live state those seed (this side's `zoom`)
    /// is above, this is what the run ASKED for.
    launch: Launch,
}

impl App {
    fn boot(args: Args) -> Self {
        Self {
            args,
            renderer: None,
            window: None,
            surface: None,
            zoom: 2.0,
            show_ground: false,
            show_bg: false,
            debug_tex: None,
            black_tex: None,
            film_tex: None,
            menu_paint: None,
            continue_ask: None,
            pointer: None,
            keys: KeyMap::defaults(),
            launch: Launch::default(),
        }
    }

    /// The part of `init` that owns no level: the window, the
    /// renderer it draws through, the two shared one-pixel textures,
    /// and the configuration copies. This is what survives a level
    /// reload — `World::load` below paints new textures through the
    /// renderer and never touches any of this.
    fn new(event_loop: &ActiveEventLoop, args: Args, launch: &Launch) -> Result<Self> {
        // The frame the launch asked for — its shape, or the default
        // that is exactly the picture's shape, so normally no margin
        // is ever drawn (`config::DEFAULT_WINDOW`). A window of
        // another shape is how the letterbox is checked.
        let (window_width, window_height) = launch.window.unwrap_or(config::DEFAULT_WINDOW);
        let window = std::sync::Arc::new(
            event_loop
                .create_window(
                    WindowAttributes::default()
                        .with_title("Lew Leon — ZARIA.01 (WIP)")
                        .with_inner_size(winit::dpi::PhysicalSize::new(window_width, window_height)),
                )
                .map_err(|cause| anyhow::anyhow!("window: {cause}"))?,
        );
        let mut renderer = pollster::block_on(Renderer::new())?;
        let mut surface = pollster::block_on(renderer.bind_window(window.clone()))?;
        let size = window.inner_size();
        renderer.configure(&mut surface, size.width, size.height);
        let debug_tex = renderer.upload_rgba("debug-px", 1, 1, &[255, 60, 60, 255]);
        let black_tex = renderer.upload_rgba("black-px", 1, 1, &[0, 0, 0, 255]);
        Ok(App {
            // config copies first: reading `args` would come after its
            // own move into the struct otherwise.
            zoom: launch.zoom,
            show_ground: args.ground,
            show_bg: !args.no_bg,
            args,
            renderer: Some(renderer),
            window: Some(window),
            surface: Some(surface),
            debug_tex: Some(debug_tex),
            black_tex: Some(black_tex),
            film_tex: None,
            menu_paint: None,
            continue_ask: None,
            pointer: None,
            keys: KeyMap::defaults(),
            launch: launch.clone(),
        })
    }
}

/// The most fixed steps one presented frame may catch up on when the
/// frame is fed the wall clock: past this the run is a hitch, and the
/// loop drops the time rather than simulating a block of the world
/// nobody saw (`physics_tick`'s own tail). A bound on catching up, not
/// a property of the game — the other half of this pair is the clock a
/// step-bounded run is fed instead, `harness::MEASUREMENT_STEPS_PER_FRAME`.
const MAX_STEPS_PER_FRAME: u64 = 8;

/// A run whose end is COUNTED IN STEPS is a measurement of the level,
/// not a performance: what it shows at step N is the same picture in
/// every run, and the wall clock has no part in deciding which step
/// that is. Feeding such a run the wall clock made it COST its
/// simulated seconds — `--steps 1200` is 10 s of a machine that needs
/// 0.3 s of CPU for them (measured 2026-12-05; the windowed test suite
/// was almost entirely that cost, and every scenario note in the docs
/// had to be budgeted in wall-clock seconds). So a step-bounded run
/// walks 20 ticks per presented frame and goes at the machine's own
/// pace. Nothing in the world moves differently: the accumulator still
/// takes `PHYS_DT` bites, the script's keys are still read per step,
/// and everything below `physics_tick` already counts off `phys_steps`
/// rather than off the frame — which is the law that made this safe to
/// change at all. The window still shows each of those frames, and a
/// title card or film standing in front of the run keeps its real beat:
/// those read the wall clock, never this. 20 is ten times the old
/// real-time rate — enough that a measured minute is a second of wall
/// clock, while the window still reads as a play and not a freeze. A
/// `--frames` run takes none of this: its bound is the window's, and a
/// presented frame is the thing it measures (the other half of this
/// pair is `MAX_STEPS_PER_FRAME`; the law is stated at
/// `docs/testing-and-harness.md §The rules`).
const MEASUREMENT_STEPS_PER_FRAME: u64 = 20;

impl Game {
    /// A game before a level: no world, no window, no picture. This is what a
    /// run stands on while a title card speaks, and the state `main()` hands to
    /// the event loop — `init` is what makes it a level. Named, and the ONLY
    /// way to build a Game, so a field can never be initialized in one place
    /// and forgotten in another (docs/archive/REFACTOR-PLAN.md P1: this
    /// replaces the ~110-field literal `main()` hand-wrote).
    ///
    /// Every value here is a field's own default or a documented
    /// constant; the ones that look like choices are not choices:
    /// `zoom` is the launch's, resolved by `config::Launch` and
    /// handed over by `App::new`, the clocks and cycles are filled
    /// from the level by `World::load`, and `music_on` is the
    /// player's intention, which a muted run simply never acts on.
    fn empty(args: Args) -> Self {
        // Boot is the three parts' empty states: `App::boot` has no
        // window yet, `World::boot` has no level, and the run-flow
        // fields below are the state a run starts in. `App::new` and
        // `World::load`, run by `init`, are what make the first two
        // real.
        let world = World::boot(&args);
        // Read the launch's word before `App::boot` takes the args.
        let silent = args.mute;
        Self {
            app: App::boot(args),
            world,
            music_on: true,
            // The gamepad hears the same verbs as the keyboard until the
            // OPCJE screen's JOYSTICK row says otherwise (asked
            // 2026-12-02: the original's options form asks for a joystick
            // switch, and the engine answers it by reading or ignoring the
            // pads' events).
            joystick_on: true,
            // The two OPCJE sliders start at the top step — which is what
            // every run was before the screen had bars — and a run asked
            // for silent stands both at silence, so the screen shows the
            // launch's word rather than contradicting it.
            music_volume: if silent { 0 } else { crate::menu::SLIDER_STEPS },
            effects_volume: if silent { 0 } else { crate::menu::SLIDER_STEPS },
            pads: None,
            pad_held: [false; 4],
            death_music: false,
            left_held: false,
            up_held: false,
            down_held: false,
            right_held: false,
            jump_held: false,
            use_held: false,
            jump_latch: false,
            equip_latch: false,
            use_latch: false,
            throw_latch: false,
            phys_acc: 0.0,
            phys_steps: 0,
            last: Instant::now(),
            frame_count: 0,
            script: None,
            run: RunState::Boot,
            progress: Default::default(),
            boot_sound: Default::default(),
            framed_start: false,
        }
    }

    fn on_key(&mut self, event: &KeyEvent, event_loop: &ActiveEventLoop) {
        let PhysicalKey::Code(code) = event.physical_key else { return };
        let down = event.state == ElementState::Pressed;
        log::debug!("key {code:?} {}", if down { "down" } else { "up" });
        // A held key is NOT a key press. X11-style auto-repeat sends a
        // fresh Pressed event for every repeat of a key being held, and
        // those repeats were skipping every cutscene the moment it
        // appeared (the user, 2026-11-30: winning with a hand still on
        // the attack key ended the flight film before its first frame —
        // "saw the grab, no film"). Only a key that was not already
        // down counts as the press that takes a screen down.
        let fresh = down && !event.repeat;
        // The keyboard is one road into the same `heard`: the map says
        // what the key MEANS, the state that owns the window says what
        // the intent DOES. A gamepad walks that same road (`poll_pads`).
        let action = self.app.keys.action(code);
        self.heard(action, Some(code), down, fresh, event_loop);
    }

    /// The pads' ear opens with the window, once. A machine that gives
    /// the game no pad device simply has none, like a game with no art
    /// for one part of a picture: the keyboard answers everything.
    fn open_pads(&mut self) {
        if self.pads.is_some() {
            return;
        }
        match gilrs::Gilrs::new() {
            Ok(gil) => {
                log::info!("the game hears the gamepads");
                self.pads = Some(gil);
            }
            Err(cause) => log::info!("no gamepad: {cause}"),
        }
    }

    /// One frame's pad events, drained and answered on the road every
    /// key takes (`heard`). The OPCJE screen's `JOYSTICK` row is the
    /// original's own fourth switch and this is what it switches: off,
    /// the events are still drained — a device nobody reads must not
    /// burst back to life on the next press — and anything the stick
    /// held is let go, so a walk stops at the switch.
    fn poll_pads(&mut self, event_loop: &ActiveEventLoop) {
        let Some(gil) = self.pads.as_mut() else { return };
        // Read them all, then answer them: the ear is a separate thing
        // from the run, and one pad event may stand a level up.
        let mut batch: Vec<gilrs::EventType> = Vec::new();
        while let Some(pad_event) = gil.next_event() {
            if !matches!(pad_event.event, gilrs::EventType::ButtonRepeated(..)) {
                batch.push(pad_event.event);
            }
        }
        for event in batch {
            match event {
                gilrs::EventType::ButtonPressed(button, _) => self.pad_ask(pad_button(button), true, event_loop),
                gilrs::EventType::ButtonReleased(button, _) => self.pad_ask(pad_button(button), false, event_loop),
                // A held button's repeat is not a press — the same law
                // the keyboard's auto-repeat carries — and was already
                // let out of the batch.
                gilrs::EventType::AxisChanged(axis, deflection, _) => {
                    let (left_part, right_part) = match axis {
                        gilrs::ev::Axis::LeftStickX | gilrs::ev::Axis::DPadX => (Some(Pad::Left), Some(Pad::Right)),
                        gilrs::ev::Axis::LeftStickY | gilrs::ev::Axis::DPadY => (Some(Pad::Up), Some(Pad::Down)),
                        _ => (None, None),
                    };
                    for (part, sign) in [(left_part, deflection < 0.0), (right_part, deflection > 0.0)] {
                        let held = part.is_some() && deflection.abs() > PAD_DEAD && sign;
                        self.pad_stick(part, held, event_loop);
                    }
                }
                _ => {}
            }
        }
    }

    /// A direction the stick holds. Only a CHANGE of state is an edge:
    /// a value that merely deepens on the way to the same direction
    /// asks nothing again.
    fn pad_stick(&mut self, part: Option<Pad>, held: bool, event_loop: &ActiveEventLoop) {
        let Some(pad) = part else { return };
        if pad_held_bit(pad).is_none_or(|bit| self.pad_held[bit] == held) {
            return;
        }
        self.pad_ask(Some(pad), held, event_loop);
    }

    /// A pad part's press or release, heard as the verb it carries. The
    /// held-state bookkeeping is kept whether or not the switch is on,
    /// so the ear can be shut mid-walk without the walk running on.
    fn pad_ask(&mut self, part: Option<Pad>, down: bool, event_loop: &ActiveEventLoop) {
        let Some(pad) = part else { return };
        let was = pad_held_bit(pad).is_some_and(|bit| self.pad_held[bit]);
        if let Some(bit) = pad_held_bit(pad) {
            self.pad_held[bit] = down;
        }
        let Some(action) = KeyMap::pad_action(pad) else { return };
        if self.joystick_on {
            // A pad press is never a repeat of one already held.
            self.heard(Some(action), None, down, down, event_loop);
        } else if was {
            self.heard(Some(action), None, false, false, event_loop);
        }
    }

    /// One intent, whichever device named it, answered by the state that
    /// owns the window: first the state table — what a key means while
    /// a cut, a deflation or the map stands — then the shipped verb
    /// table. `down` is the held state, `fresh` a press that is not a
    /// repeat of one already held. `code` is the physical key behind the
    /// intent when a keyboard named it (a pad names none): a film's law
    /// names plain keys, so it reads both.
    /// What a key MEANS while one of the window-owning states stands —
    /// the state table of `heard`, split out of it 2026-12-02 when the
    /// shared function ceiling asked; every arm's law and wording is
    /// unchanged. Returns whether the key is ANSWERED here: the verb
    /// table below only hears a key the state table lets through, and
    /// today that is exactly one — the window's shape (F11), which is
    /// no screen's to swallow (asked 2026-12-02: "F11 still should
    /// switch to fullscreen").
    fn state_key(
        &mut self,
        action: Option<KeyAction>,
        code: Option<KeyCode>,
        down: bool,
        fresh: bool,
        event_loop: &ActiveEventLoop,
    ) -> bool {
        // The ENDING film's one protection first, while the borrow is
        // one expression: it must be SEEN for the launch's ending
        // beat (`config::Launch::ending_beat`) before any key may
        // take it down (see the chain below).
        let end_film_unseen = matches!(
            &self.run,
            RunState::LevelEnd { asked: true, film: Some(film) }
                if film.held_secs() < self.app.launch.ending_beat
        );
        match self.run {
            // A boot screen is an authored cut like every other: it
            // answers only the three asking words (Space, Enter,
            // Escape — `keymap::ends_film`, asked 2026-12-02), and
            // every other key just plays past item. F11 is heard as
            // itself, here and through the verb table below, so the
            // window keeps its shape under a film. (Held-key repeats
            // are not presses — same law as the title card's.)
            RunState::BootScreens { .. } => {
                if fresh && keymap::ends_film(action, code) {
                    self.skip_boot("skipped");
                    return true;
                }
                !matches!(action, Some(KeyAction::ToggleFullscreen))
            }
            // The menu's key law lives with the answering law (`answers::menu_key`);
            // the WINDOW's shape is not the map's to swallow, so F11
            // falls through here as under a film (asked 2026-12-02).
            RunState::Menu(_) => {
                self.menu_key(action, down, fresh, event_loop);
                !matches!(action, Some(KeyAction::ToggleFullscreen))
            }
            RunState::Deflating => {
                if fresh {
                    if let Some(lion) = &mut self.world.lion {
                        lion.skip_deflation();
                    }
                    // The hand-off goes through the mirror, not around
                    // it: the end of the last deflation means the MAIN
                    // MENU (P5), and the mirror is the one place that
                    // knows whether the lion's state still says
                    // deflating.
                    self.sync_run_state();
                }
                true
            }
            // The title card is read or skipped, never watched through
            // with the world running underneath: any key takes it down,
            // as the original's chain lets you push through its screens.
            RunState::TitleCard(_) => {
                if fresh {
                    self.finish_title("skipped");
                }
                true
            }
            // A film is played or skipped, never watched through with
            // the world running underneath: it answers only the three
            // asking words (Space, Enter, Escape — `keymap::ends_film`,
            // asked 2026-12-02: "movies should stop esc, space or
            // enter, rest of keys not") — except the level's ENDING
            // film, which gets seen for at least a beat first: it
            // starts seconds after a fight the player is still pressing
            // keys through, and it is the level's last picture. This
            // engine's number, not a record's. F11 shapes the window
            // while it plays, as under a boot screen.
            RunState::LevelEnd { film: Some(_), .. } => {
                if fresh && !end_film_unseen && keymap::ends_film(action, code) {
                    self.finish_film("skipped");
                    return true;
                }
                !matches!(action, Some(KeyAction::ToggleFullscreen))
            }
            // A level's OWN screen — pause, ask, help — answers with
            // its records' own keys, and with nothing else; the table
            // is `level_screens::asked_by` and the handling is that
            // module's, with the screens.
            RunState::LevelScreen { .. } => level_screens::standing_key(self, action, code, down, fresh),
            // The level at its controls answers the keys that belong to
            // the LEVEL itself — and only here: the three screens
            // never stand over a title, a cut, a film or the map. The
            // ask and the opening are the `level_screens` module's.
            RunState::Playing => level_screens::opening_key(self, action, code, down, fresh, event_loop),
            _ => false,
        }
    }

    /// One intent, whichever device named it, answered by the state that
    /// owns the window: first the state table — what a key means while
    /// a cut, a deflation or the map stands — then the shipped verb
    /// table. `down` is the held state, `fresh` a press that is not a
    /// repeat of one already held. `code` is the physical key behind the
    /// intent when a keyboard named it (a pad names none): a film's law
    /// names plain keys, so it reads both.
    fn heard(
        &mut self,
        action: Option<KeyAction>,
        code: Option<KeyCode>,
        down: bool,
        fresh: bool,
        event_loop: &ActiveEventLoop,
    ) {
        // A spent life is deflating (`A_DEAD(33)=|K_ANY`): the state's
        // own named way out is any key at all, and it belongs to the
        // deflation alone — the key that skips it is not also a jump.
        // The same state table `frame` dispatches from: the state
        // says what a key MEANS. A deflation's key is its record's
        // own exit and belongs to it alone — the key that skips a
        // cut is not also a jump.
        self.sync_run_state();
        if self.state_key(action, code, down, fresh, event_loop) {
            return;
        }
        // The map, as data (`keymap`): this answers what the physical
        // key MEANS. What an intent DOES is dispatched from here —
        // the state that owns the window routes it, and the handling
        // lives with the module that owns the action (moved there
        // 2026-12-01). Every condition is exactly the one the old `match
        // code` arm carried for that key — held, edge
        // (`!event.repeat`), or press-and-latch — moved with it.
        let Some(action) = action else {
            return;
        };
        match action {
            // The lion's verbs — the walk keys' STATE, the jump, the
            // three edge keys: what they DO is the lion's law and is
            // handled with the verbs that read the latches. This arm
            // only says which intents are his.
            KeyAction::MoveLeft
            | KeyAction::MoveRight
            | KeyAction::MoveUp
            | KeyAction::MoveDown
            | KeyAction::Jump
            | KeyAction::Equip
            | KeyAction::Use
            | KeyAction::Throw => self.lion_key(action, down, fresh),
            // The picture's switches — overlay, backdrop, zoom steps:
            // handled by the view. The WINDOW's shape below is the
            // exception: it stays here, with the window.
            KeyAction::ToggleGround | KeyAction::ToggleBackdrop | KeyAction::ZoomOut | KeyAction::ZoomIn => {
                self.view_key(action, down)
            }
            KeyAction::ResetLion => {
                if down {
                    self.reset_lion();
                }
            }
            // The WINDOW's shape and nothing else (see
            // `KeyAction::ToggleFullscreen`).
            KeyAction::ToggleFullscreen => {
                if down
                    && fresh
                    && let Some(window) = self.app.window.as_ref()
                {
                    let go = window.fullscreen().is_none();
                    window.set_fullscreen(go.then_some(winit::window::Fullscreen::Borderless(None)));
                    log::info!("fullscreen: {}", if go { "on" } else { "off" });
                }
            }
            // The tune's own switch — sound, and sound never touches
            // the simulation (see `KeyAction::ToggleMusic`); what the
            // switch DOES is `sound`'s.
            KeyAction::ToggleMusic => {
                if down && fresh {
                    self.toggle_music();
                }
            }
            // The level's OWN screens are the state table's alone: a
            // level at its controls is the only window they stand in
            // (see `state_key`'s Playing arm, and the ask at
            // `RunState::LevelScreen`: never over a title, a cut or a
            // film). Reaching this table means the run is in one of
            // the states that own no level screen — a boot screen, the
            // ending's departure, an ended run — and there they answer
            // nothing.
            KeyAction::Pause | KeyAction::Help => {}
            KeyAction::Quit => event_loop.exit(),
        }
    }

    /// One frame of the run, in the order the parts already had it:
    /// a title card or a film standing in front of the window IS the
    /// frame; otherwise the fixed step runs, a spent life's audio
    /// edges are answered, the picture advances on the step's clock,
    /// the camera follows, the sprites are built, the window is given
    /// them, and a finished run does its last thing with the picture.
    fn frame(&mut self) {
        // The WALL clock. It is the clock of a played run, and of the
        // things that stand in front of a window in any run — a title
        // card's beat, a film, the map: those speak in real seconds and
        // no measurement flag hastens them. The fixed step has its own
        // clock, chosen below (`MAX_STEPS_PER_FRAME`,
        // `MEASUREMENT_STEPS_PER_FRAME`).
        let wall = self.last.elapsed().as_secs_f32().min(0.05);
        self.last = Instant::now();

        // The state table. A title card or a film standing in front
        // of the window IS the frame: no input reaches the world, no
        // physics runs, the level is not drawn; updating `last` above
        // keeps the first world frame after a cut honest about time,
        // and nothing accumulated while the cut spoke. `Playing`,
        // `Deflating` and `LevelEnd`-without-a-film all fall through
        // to the world below — deflation's frozen step and the
        // ending's unhurried one are the fixed step's own business
        // (`physics_tick`, `sim_stop`), not extra states of the loop.
        self.sync_run_state();
        match self.run {
            RunState::Boot => return,
            RunState::BootScreens { .. } => {
                self.frame_boot();
                return;
            }
            RunState::Menu(_) => {
                self.frame_menu(wall);
                return;
            }
            RunState::TitleCard(_) => {
                self.frame_title(wall);
                return;
            }
            // A level's OWN screen: the level is presented exactly as
            // it stopped and its pictures are drawn over item. No fixed
            // step runs, exactly as for a card or a film — the ask and
            // the law are the `level_screens` module's.
            RunState::LevelScreen { .. } => {
                self.frame_level_screen(wall);
                return;
            }
            RunState::LevelEnd { film: Some(_), .. } => {
                self.frame_film();
                return;
            }
            _ => {}
        }

        // Read before the field borrows below, and ONCE: the step the
        // run stops on must be the same number the loop stops at and
        // `done()` reports (see `sim_target`). One exception, said
        // once and read by both: a run whose level is ENDING must
        // finish that ending — the departure is rows of the same
        // fixed step, so a boundary landing mid-flight would freeze
        // the level's own last picture (see `ending_level`).
        let sim_stop =
            if self.ending_level() { u64::MAX } else { sim_target(self.app.args.steps.as_ref(), self.script.as_ref()) };
        if self.world.level.is_none() || self.world.lion.is_none() || self.world.camera.is_none() {
            return;
        }

        // The phases of one frame, each asked of the state it owns.
        // --- simulate on the fixed 120 Hz step (`physics-tuning` skill:
        // forces and collisions only ever run at the fixed dt; rendering
        // presents once per vsync and never feeds the simulation).
        let before_steps = self.phys_steps;
        // Which clock feeds the fixed step. A played run, and any run
        // whose bound is the WINDOW's (`--frames`), is fed the wall
        // clock. A run whose bound is COUNTED IN STEPS is fed a whole
        // frame of ticks: it is a measurement of the level, and the
        // machine's speed has no part in deciding which step it stops
        // on — see `MEASUREMENT_STEPS_PER_FRAME`.
        let (dt, steps_per_frame) = if self.ends_on_a_step_count() {
            (MEASUREMENT_STEPS_PER_FRAME as f32 * PHYS_DT, MEASUREMENT_STEPS_PER_FRAME)
        } else {
            (wall, MAX_STEPS_PER_FRAME)
        };
        self.physics_tick(dt, sim_stop, steps_per_frame);
        // Re-derive the run's state right here, not only at the top
        // of the next frame: a deflation or a departure can start or
        // end INSIDE the loop above, and the code this replaced
        // re-probed the lion live at every read below item. Stale by
        // one frame, `ending_level()` lies to `done()` and a
        // `--steps` run whose last step is exactly the tick the level
        // ends on lets go of the window mid-departure — the guard
        // the comment above `sim_stop` promises.
        self.sync_run_state();
        self.death_music_audio();
        // Everything below this line — the lion's rows, every animal's,
        // the water of a fall, the armor's lens, the camera — belongs to
        // the world the loop above just ran, so it advances by exactly how
        // far that loop got. This is NOT a detail: paced by the wall
        // clock of the frame loop, the same scenario animated at the
        // frame rate of the machine, so two runs of one `--steps`
        // scenario ended on different pictures (which quietly broke the
        // promise `--steps` makes in its own help text — "what the
        // picture shows at step N is the same in every run" — and made
        // a hitch or a 144 Hz panel change how the game looks: the walk
        // tempo, a boulder's roll, a struck animal's blink among them).
        // On this clock the picture is a function of the simulation, and
        // `dt` keeps exactly one job: feeding the accumulator above.
        // Counted off `phys_steps`, not off `steps`: one float multiply
        // of the whole count is exact where summing `PHYS_DT` per step
        // drifts, so one frame of 6 steps and two frames of 3 give the
        // identical animation time to the bitem.
        let sim_dt = (self.phys_steps - before_steps) as f32 * PHYS_DT;
        let Some((action, frame_idx)) = self.advance_playback(sim_dt) else {
            return;
        };
        self.follow_camera(sim_dt, action);
        let Some((camera, sprites, armor_lens)) = self.build_frame(action, frame_idx, sim_dt) else {
            return;
        };
        if !self.present(&camera, &sprites, &armor_lens) {
            return;
        }

        self.frame_count += 1;
        self.check_run_end(&camera, &sprites, &armor_lens);
    }

    /// Whether this run's END is counted in steps: `--steps`, or a
    /// `--script` whose own length is its end (the same reading the
    /// exit itself uses, `harness::sim_target`). `--frames` answers no
    /// even alongside a script: its bound is the window's, and a
    /// presented frame is the thing that run measures, so it keeps the
    /// wall clock (`docs/testing-and-harness.md §The rules`).
    fn ends_on_a_step_count(&self) -> bool {
        self.app.args.frames.is_none() && sim_target(self.app.args.steps.as_ref(), self.script.as_ref()) != u64::MAX
    }

    /// The fixed step, as many ticks as this frame's clock and the
    /// run's bound allow. Each tick reads the one-shot keys, steps the
    /// lion into the level, steps everything the world answers to, and
    /// only then counts the tick.
    fn physics_tick(&mut self, dt: f32, sim_stop: u64, max_steps: u64) -> u64 {
        self.phys_acc += dt;
        let before_steps = self.phys_steps;
        let mut steps = 0;
        while self.phys_acc >= PHYS_DT && steps < max_steps && before_steps + steps < sim_stop {
            // The level WAITS for a spent life, exactly as the
            // original's black death scene waits: animals, water and
            // every prop hold their places while he deflates — only
            // his state's own countdown steps (its early return is
            // the whole step). The step counter still moves: the cut
            // costs a measured run its STEPS — and in a step-bounded
            // run those are no longer real seconds
            // (`MEASUREMENT_STEPS_PER_FRAME`), which is what the
            // README's scenario notes are budgeted in.
            if self.world.lion.as_ref().is_some_and(|lion| lion.deflating()) {
                if let (Some(level), Some(lion), Some(terrain)) =
                    (&self.world.level, &mut self.world.lion, &mut self.world.terrain)
                {
                    let (world_width, _) = world_size(level);
                    lion.step(&StepInput::default(), terrain, world_width);
                }
                self.phys_steps += 1;
                self.phys_acc -= PHYS_DT;
                steps += 1;
                continue;
            }
            let input = self.tick_input();
            // Where the model stands before the step: collecting a thing
            // sweeps the lion's box along the step he takes, so the ask
            // is the model meeting the picture, not the model arriving
            // beside it (`WorldItem::collect`).
            let lion_from = self.world.lion.as_ref().map_or((0.0, 0.0), |lion| (lion.centre, lion.foot_line));
            self.step_lion(&input);
            self.step_bodies(lion_from);
            self.step_verbs(&input);
            self.step_machines();
            self.tick_audio_edges();
            self.phys_steps += 1;
            self.phys_acc -= PHYS_DT;
            steps += 1;
        }
        if steps == max_steps {
            // After a long hitch, drop time rather than spiral into it.
            // A frame fed the measurement clock takes this whole batch
            // every time, so what this drops there is float residue,
            // never a step.
            self.phys_acc = 0.0;
        }
        steps
    }

    /// Which way the keys point THIS tick: the one-shot latches read
    /// and cleared, the held flags read as they are, the scripted
    /// run's own record answering when there is one.
    fn tick_input(&mut self) -> StepInput {
        // Field-by-field borrows: input flags and world state are disjoint.
        let walk_dir = if self.app.args.auto_walk { 1 } else { (self.right_held as i32) - (self.left_held as i32) };
        // `take_presses`). They are read here, not stored: the use key
        // once stayed latched, and one press of X then worked every
        // stone the lion walked up to.
        let (jump_pressed, equip_pressed, use_pressed, throw_pressed) =
            take_presses(&mut self.jump_latch, &mut self.equip_latch, &mut self.use_latch, &mut self.throw_latch);
        let input = if let Some(script) = &self.script {
            script.input_at(self.phys_steps)
        } else if self.app.args.auto_walk {
            // Walk right, jump in a regular rhythm (headless smoke).
            StepInput {
                dir: 1,
                push: 1,
                jump_pressed: self.phys_steps % 90 == 60,
                jump_held: self.phys_steps % 90 >= 60 && self.phys_steps % 90 < 100,
                up: false,
                down: false,
                equip_pressed: false,
                use_pressed: false,
                throw_pressed: false,
                use_held: false,
            }
        } else {
            StepInput {
                dir: walk_dir,
                push: walk_dir,
                jump_pressed,
                jump_held: self.jump_held,
                up: self.up_held,
                down: self.down_held,
                equip_pressed,
                use_pressed,
                throw_pressed,
                use_held: self.use_held,
            }
        };
        // Which way those keys point. Answered once, here, before
        // anything reads them, and nowhere else (`steer_input`).
        steer_input(&self.world.powers, input)
    }

    /// The bodies that answer to the lion's position: his animals,
    /// what they carry, what is in the air, the level's machinery and
    /// what the ground hands over. `lion_from` is where his model
    /// stood before this physics step — collecting sweeps it across
    /// the step.
    // The physical tick's body order is the law here — what meets
    // what, and in whose frame — and re-ordering it into smaller
    // functions would move the order, not just the lines.
    #[allow(clippy::too_many_lines)]
    fn step_bodies(&mut self, lion_from: (f32, f32)) {
        let (Some(level), Some(lion), Some(terrain)) =
            (&self.world.level, &mut self.world.lion, &mut self.world.terrain)
        else {
            return;
        };
        let lion_pos = (lion.centre, lion.foot_line);
        let (world_width, world_height) = world_size(level);
        // The level's ending is a cutscene: while the departure
        // runs, no animal chases or bites a lion who has left the
        // level. Only `Lion::start_departure` opens that window,
        // and only the level's last animal closes item.
        // Where the view is: the line the level's picture begins at. Every
        // animal is in it except a level's own end guard before its end
        // stage (`Creature::in_the_picture`), and one line answers that at
        // every ask — the flow, the step, the throws, the meets, the draw.
        let view_left = self.world.camera.as_ref().map_or(0.0, |camera| camera.left);
        // …and where the picture ends. A run with no camera has no
        // picture to stand in or leave, so the line is put past every
        // body and the level's own laws, never an edge of the view, are
        // what end a stage.
        let view_right = self.world.camera.as_ref().map_or(f32::MAX, |camera| camera.left + camera.view_width);
        // THE STAGE THE LEVEL'S OWN BIRD WRITES. A ride that reaches the
        // level's own walking ground WITH that bird waiting on it is set
        // down there — the ride's own landing word, its own landing state,
        // and the animal's own first edge, all of them the records'; what
        // is this engine's is asking them at that place (the user,
        // 2026-12-07: "The camera should also stop before the boss fight;
        // in the middle of the lava volcanoes, the character should get
        // out of the balloon"). Asked before the animals are stepped, so
        // his fight runs this tick.
        // …and where this level's own drive stops and where it starts again:
        // the crowns it hangs at the two ends of its volcano band
        // (`the_lava_bands_two_lines`). Said every tick
        // beside the arena for the same reason — a level's placements are not
        // a thing the body carries — and from the first line the view has one
        // thing to look at: this balloon; past the second the level's own
        // pace runs again.
        lion.tell_of_his_free_flight(self.world.free_flight_from, self.world.driven_again_from);
        answer_the_ground_the_levels_bird_waits_on(
            lion,
            &mut self.world.creatures,
            terrain,
            &level.manifest.objects,
            self.world.tunables,
        );
        if !lion.departing() && !lion.departed() {
            // The sky's birds are an obstacle stream, not a row of
            // placements: they come in behind the view's right edge after
            // a drawn wait, cross the picture, and are gone past its left
            // one (`creatures::keep_the_flock_in_the_view`, the user,
            // 2026-12-07, twice over — "birds should came from behind
            // right edge of screen and came to the left" and, at the
            // level's end, "randomly appears from right edge of screen
            // and fly to left edge"). Asked BEFORE the animals are stepped,
            // so the walk answers this frame's lines and the stream places
            // its next bird at this frame's edges.
            if let Some(camera) = &self.world.camera {
                let view = (camera.left, camera.left + camera.view_width, camera.top, camera.top + camera.view_height);
                creatures::keep_the_flock_in_the_view(
                    &mut self.world.creatures,
                    view,
                    world_width,
                    PHYS_DT,
                    &self.world.tunables,
                    &mut self.world.flock_draw,
                );
            }
            let stance = lion_stance(lion);
            for creature in &mut self.world.creatures {
                // An animal the level holds out of its picture — its own
                // end guard, before its end stage — is not in this part of
                // the level at all: it does not fly, throw or get met
                // before its stage begins (`Creature::in_the_picture`,
                // the user, 2026-12-07: "yellow bird should appears at
                // the end and it is boss shouldnt appears before"). Every
                // other animal answers this true at every view.
                if !creature.in_the_picture(view_left) {
                    continue;
                }
                creature.step(PHYS_DT, terrain, lion_pos, stance, world_height);
                // THE LEAVING ENDS AT THE EDGE OF THE PICTURE. A bird
                // whose own record writes a stage of its own leads its
                // flight states to leaving states — RAN.01's vulture
                // writes `[A_ODLOT_L]`/`[A_ODLOT_R]`, each one row, each
                // one a body moving off under its own `G` of (±60,-20)
                // capped at (30,10) — and leads those to `[A_DEAD]` with
                // `AC_TIME`. The record gives that word no clock: the
                // only `time=` on his leaf is 150 ms, shorter than his
                // own 400 ms rows, and the flight states carry none (the
                // gap is cited with `BOSS_FIGHT_SECONDS`). A leaving state
                // is a body leaving, and the one end this level can point
                // at without a number is the edge of what the player is
                // shown, so that is where his `AC_TIME → A_DEAD` is
                // answered and the caller takes him out — the user's
                // "vulture fly out" (2026-12-08), read off the records.
                if creature.leaving_his_fight() && !creature.stands_in_the_view(view_left, view_right) {
                    say_a_bird_that_has_flown_out(&level.manifest.objects, creature);
                }
            }
            // …and the animals that carry one let go of it at the
            // row their own reach opens on. An egg is the level's
            // own `POCISK` body — the art, the smoke and the cost
            // come from the record the animal's line named — and
            // what it is aimed at is the lion it was thrown at.
            step_animal_throws(
                &mut self.world.creatures,
                &self.world.ammo,
                &mut self.world.thrown,
                &mut self.world.throw_id,
                &level.manifest.objects,
                view_left,
                self.world.tunables,
            );
        }
        // …and what is in the air meets them: a thrown body is a
        // body of the level's own `POCISK` class, flying its
        // record's launch, reaching with the window its rows arm.
        let hit_len = self.world.fight.as_ref().map_or(1, |fight| fight.hit_len).max(1);
        step_throws(
            &mut self.world.thrown,
            &mut self.world.creatures,
            lion,
            lion_body(level, lion, self.world.inventory.selected()),
            hit_len,
            &self.world.powers,
            level,
            terrain,
            &self.world.sound,
            &self.world.tunables,
            view_left,
        );
        // …and the bolts the fire poses threw. Their ends are the
        // throw's own ends in the same order — an animal, the
        // level's faces, ground and roof, the map, the guard — with
        // no arc to fall through (`harpoon.rs` names what the
        // records said and what they did not).
        if !self.world.bolts.is_empty() {
            let roofs = self.world.swim_medium.as_ref().map(|medium| medium.roofs.clone()).unwrap_or_default();
            crate::harpoon::step_bolts(
                &mut self.world.bolts,
                &mut self.world.creatures,
                &mut self.world.gadgets,
                level,
                terrain,
                &roofs,
                view_left,
                &self.world.tunables,
            );
        }
        // The level's one pour, asked with once: the tick the can's
        // pose started is the player's word to the machines waiting
        // behind `K_GEN1` (gadgets::tick_gadgets).
        let pour_ask = lion.take_pour_ask();
        tick_gadgets(&mut self.world.gadgets, level, lion, terrain, pour_ask, &self.world.sound, &self.world.tunables);
        // The tick a wall's chain reaches its last state is the tick its
        // corridor's crown appears — asked here, beside the walk of the
        // machines, so the crown and the wall's faces change on the same
        // tick and on the wall's own clock (`entities::open_the_fallen_
        // walls_crowns`; the state boundary itself is `reface_wall`'s).
        entities::open_the_fallen_walls_crowns(&mut self.world.crowns, &self.world.gadgets, &level.manifest.objects);
        for item in &mut self.world.items {
            if item.collect(lion_from, lion_pos) {
                // What a pickup hands the lion depends on what it IS.
                // Tools and fruit join the kit the belt's slot shows;
                // the scepter joins nothing — it is a chance kept for the
                // moment the counted lives run out, and the belt has no
                // icon for it because the level's own art puts it on the
                // continue ask instead (see `ItemKind::Berlo`).
                let held = if item.kind == items::ItemKind::Berlo {
                    self.world.berlo += 1;
                    self.world.berlo
                } else {
                    self.world.inventory.add(item.kind)
                };
                if let Some(object_index) = item.src_index {
                    self.world.hidden_objects.push(object_index);
                    // What the pickup sounds like is the level's
                    // answer for that object (`pickup_sound`):
                    // the tools name a row on their own member
                    // lines, the fruit names none and takes the
                    // level's sample for the art it is drawn with.
                    match pickup_sound(item.kind, level.manifest.objects[object_index].sound) {
                        Pickup::Authored(sample) => self.world.sound.play_index(sample),
                        Pickup::Named(name) => self.world.sound.play(name),
                        Pickup::Silent => {}
                    }
                    // An authored group is ONE set: picking up
                    // the tool takes its GWIAZDKI sparkles too.
                    self.world.hidden_objects.extend(items::group_siblings(&level.manifest.objects, object_index));
                }
                if item.kind == items::ItemKind::Berlo {
                    log::info!(
                        "collected the berlo at ({:.0},{:.0}) — the run keeps {held}, and each one is one more chance",
                        item.centre,
                        item.foot_line
                    );
                } else {
                    log::info!(
                        "collected {} at ({:.0},{:.0}) — holding {held}",
                        item.kind.label(),
                        item.centre,
                        item.foot_line
                    );
                }
            }
        }
        // WHAT HIS HAND HOLDS, SAID EVERY TICK: the kit is the world's,
        // what its key asks is the level's and the body's — the mount's
        // meet at the mark the level authored (`lion::MountRide`, the
        // v0.4 order C4) and the pose gate (`lion::fire`) are the two
        // laws that answer it. Asked after this tick's pickups, so the
        // one who lifted the reins here holds them on the next.
        lion.tell_of_his_tool(self.world.inventory.selected());
        // The placed mount is his mount from the meet's edge: out of
        // the world once, like the balloon at its boarding
        // (`answer_the_mounts_picture` is its twin; his ride draws
        // the animal's live `A_RUN` picture at his feet).
        if let Some(object_index) = lion.take_mount_boarded() {
            self.world.hidden_objects.push(object_index);
        }
    }

    /// The level's machinery: falls, the lake, the boulders rolling,
    /// and what the lake answers when it stops flowing.
    fn step_machines(&mut self) {
        // The level's water pace, resolved once at load — taken
        // before the terrain borrow, like every read of a number.
        let column_speed = self.world.water_speed;
        let (Some(level), Some(terrain)) = (&self.world.level, &mut self.world.terrain) else {
            return;
        };
        let (_, world_height) = world_size(level);
        if step_machinery(
            &mut self.world.boulders,
            &mut self.world.falls,
            &mut self.world.water,
            column_speed,
            terrain,
            &level.manifest,
            world_height,
            &self.world.tunables,
        ) && self.world.water.as_ref().is_some_and(|water| !water.flowing())
        {
            lake_answers_what_it_held(
                &mut self.world.creatures,
                &mut self.world.waiting_creatures,
                &mut self.world.balloons,
                &mut self.world.waiting_balloons,
                &mut self.world.hidden_objects,
            );
        }
    }

    /// The level heard and answered where it stands: the falls by
    /// distance, the power-ups' clocks, the fight's blow, the blade's
    /// row, and a life spent at the bottom of the map.
    fn tick_audio_edges(&mut self) {
        let (Some(level), Some(lion)) = (&self.world.level, &mut self.world.lion) else {
            return;
        };
        // The level's water, heard WHERE IT IS. There is ONE row for it
        // — `wodospad`, "waterfall", and `ZWODOSPD` is the class this
        // level places — for three authored columns, so it is one
        // standing sound, aimed at the nearest column that still flows
        // and turned down by how far off that water is (`sound::carry`:
        // full at 150 px, silence past 450, a slope between). At the
        // lion's own start the nearest water is 1 040 px away and the
        // falls are not heard at all; walking down to the pool is a
        // rise. Asking from the state every tick is the shape:
        // `stand`/`stand_off` are idempotent, so nothing here hunts the
        // tick a column was plugged and the sound cannot drift out of
        // step with the water. The lake has no row of its own in this
        // level's list, so the pool stays silent, and that is the
        // level's silence, not a gap here.
        let nearest = self
            .world
            .falls
            .iter()
            .filter(|water| water.flowing())
            .map(|water| water.water_distance(lion.centre, lion.foot_line))
            .min_by(f32::total_cmp);
        match nearest {
            Some(px) => self.world.sound.stand("wodospad.wav", sound::carry(px, &self.world.tunables)),
            None => self.world.sound.stand_off("wodospad.wav"),
        }
        // The fight, then the balloons, the question-mark boxes and
        // the crowns, answered once both bodies have moved this tick.
        // The clocks of what the boxes handed over run on the same
        // fixed step, and a power-up that has run out is reported:
        // the player is meant to see it go.
        for gone in self.world.powers.tick() {
            log::info!("the lion is no longer under {}", gone.label());
        }
        step_fight(
            lion,
            &mut FightState {
                props: &self.world.tunables,
                creatures: &mut self.world.creatures,
                volcanoes: &mut self.world.volcanoes,
                lava: &mut self.world.lava,
                // How far the level has been reached: the one question a
                // level's own end-guard bird asks before it is in its
                // picture at all (`Creature::in_the_picture`).
                view_left: self.world.camera.as_ref().map_or(0.0, |camera| camera.left),
                // …and its eastern edge. A run with no camera has no picture
                // to be inside, so the level's own width is the picture and
                // everything the level placed is in it.
                view_right: self
                    .world
                    .camera
                    .as_ref()
                    .map_or_else(|| world_size(level).0, |camera| camera.left + camera.view_width),
                lightning: &mut self.world.lightning,
                anchors: &mut self.world.anchors,
                drips: &mut self.world.drips,
                terrain: self.world.terrain.as_ref(),
                camera: self.world.camera.as_ref(),
                storm: &mut self.world.storm,
                painted_walls: &self.world.ride_faces,
                fight: self.world.fight.as_ref(),
                active: &mut self.world.active_fight,
                balloons: &mut self.world.balloons,
                surprises: &mut self.world.surprises,
                draw: &mut self.world.draw,
                powers: &mut self.world.powers,
                crowns: &mut self.world.crowns,
                inventory: &mut self.world.inventory,
                object_anims: &mut self.world.object_anims,
                hidden: &mut self.world.hidden_objects,
                left_behind: &mut self.world.left_behind,
                level_change_asked: &mut self.world.level_change_asked,
                call_draw: &mut self.world.call_draw,
                crown_parts: &mut self.world.crown_parts,
                crown_won_at: &mut self.world.crown_won_at,
                phys_steps: self.phys_steps,
                lives: &mut self.world.lives,
                checkpoint: &mut self.world.checkpoint,
                departure_ticks: self.world.departure_ticks,
                death_ticks: self.world.death_ticks,
                sound: &self.world.sound,
                level,
                ride: self.world.balloon_ride.as_ref(),
                mount: self.world.balloon_mount,
                roof: &self.world.balloon_roof,
                states_its_own_end: self.world.states_its_own_end,
            },
        );
        // A balloon he stepped into is drawn by HIS art now, and his
        // balloon is the level's own placement: the picture goes out of
        // the world at the boarding and comes back when the chain ends.
        answer_the_mounts_picture(lion, self.world.balloon_mount, &mut self.world.hidden_objects);
        // The swing, at the row the state armed item. `Lion::fight_hit_open`
        // is the window the original's one law of damage opens
        // (`ATC_ON`…`ATC_OFF`), so its first tick IS the blow landing,
        // not a drawing detail — and row 0 of the level's list is
        // `miecz.wav`: `miecz`, sword. ENGINE READING: ZARIA.01's list
        // carries one row for a blade and no row for the machete or the
        // packa by name, and those are the two blades this level puts in
        // his hand, so the blade row answers the blade's blow. The other
        // blade-adjacent row, `metal` (1.64 s, a flat envelope), stays
        // unbound: nothing in the level or the code says what rings like
        // that, and guessing would be the engine's sound, not the level's.
        if !self.world.prev_hit_open && lion.fight_hit_open() {
            self.world.sound.play("miecz.wav");
        }
        self.world.prev_hit_open = lion.fight_hit_open();
        // Falling out of the bottom of the map is answered on the
        // tick it happens, like every other part of the world here.
        // It used to sit below the loop — once per FRAME — so the
        // lion kept falling for a few more steps on a slow frame
        // than on a fast one, and two runs of one `--steps`
        // scenario ended on different states with the same step
        // count (measured: the same `--script w6` from (300,650)
        // fell below the map at step 700 in both runs, was answered
        // at step 149 in one and 150 in the other, and their lion
        // ended 0.2 px apart at step 1100).
        if lion.fell_out_of_the_world(death_line(level)) {
            // Out of the world is not a free trip back: it costs the
            // life, exactly as running out of energy does, and the
            // reference is plain that this is the shipped law — its
            // own self-test on THIS level walks five falls and prints
            // `4,3,2,1,0` and then ends the run. Before this the pit
            // took nothing, so the level's one lethal feature was a
            // lift, and the lives the interface counts never moved.
            let (saved_centre, saved_line) = self.world.checkpoint;
            lose_a_life(
                &mut self.world.lives,
                lion,
                &mut self.world.creatures,
                (saved_centre, saved_line),
                "down out of the level",
                self.world.death_ticks,
            );
        }
    }

    fn death_music_audio(&mut self) {
        let Some(lion) = &mut self.world.lion else {
            return;
        };
        // THE EDGES OF A SPENT LIFE OWN THE SPEAKERS (the user,
        // 2026-11-30: the deflation "should mute all other and play
        // own"). The tune a lost life plays starts the frame a life is
        // spent and is taken away the frame the deflation ends — by its
        // own rows or by the key that skips it — and while it runs
        // nothing else is asked: the step loop above takes its
        // deflating branch and asks for no water, no animal and no tune,
        // and `play_death_music` takes away the standing voices that
        // were already running. What plays afterwards is what the game
        // states from the world's state on every frame anyway — the
        // level's tune if the player has it on, the water of the nearest
        // fall — so nothing here is restored, only stopped.
        let deflating = lion.deflating();
        if deflating != self.death_music {
            self.death_music = deflating;
            if deflating {
                // The cut is heard with a tune of its own, so its rows
                // are given as much of their own loop as that ONE PLAY
                // needs — the picture and the music end on the same
                // frame, every row keeps the duration it was written
                // with, and the jingle, which stands, is never left to
                // start again inside its own picture. Without a tune the
                // cut is the state's rows and nothing changes.
                if let Some(rows) = self.world.death_rows.clone() {
                    let tuned = stretch_deflation(&rows, self.world.sound.death_seconds().unwrap_or(0.0));
                    // Held LONGER than the record wrote it, in ms, not in
                    // rows: a state with a tail loop gains rows, and one
                    // that writes no loop of its own gains only the length
                    // of its last one (`playback::deflation_was_held`).
                    if crate::playback::deflation_was_held(&rows, &tuned) {
                        let rows_count = tuned.timeline.len();
                        self.world.death_ticks = rows::state_ticks(&tuned, rows::TIME_FEED_SCALE);
                        self.world.death_seconds = self.world.death_ticks as f32 * PHYS_DT;
                        self.world.death_timeline = Some(tuned);
                        lion.start_deflating(self.world.death_ticks);
                        log::debug!(
                            "the deflation is held to its own tune: {} rows over {:.1} s",
                            rows_count,
                            self.world.death_seconds
                        );
                    }
                }
                self.world.sound.play_death_music();
            } else {
                log::debug!(
                    "the deflation is over: {} rows in {:.1} s",
                    self.world.death_timeline.as_ref().map_or(0, |timeline| timeline.timeline.len()),
                    self.world.death_seconds
                );
                self.world.sound.stop_death_music();
                if self.music_on {
                    self.world.sound.play_music();
                }
            }
        }
    }

    /// The picture of the world the step just ran: the lion's authored
    /// rows, then every animal's playback, on the step's clock. Returns
    /// the ACTION the step left him in and the animator's row — the
    /// draw pass draws THAT action's picture, whatever the sit trigger
    /// below may have started since: the sit's own rows begin on the
    /// NEXT frame, exactly as the one `action` read had it before this
    /// was split into phases.
    fn advance_playback(&mut self, sim_dt: f32) -> Option<(Action, usize)> {
        if self.world.lion.is_none() || self.world.level.is_none() {
            return None;
        }
        // --- animation follows the physical state
        // ONE read, before anything here may change a state: the sit
        // trigger starts `A_TO_BOR` and the radio answers the sit, but
        // neither may decide which picture THIS frame draws.
        let action = self.world.lion.as_ref().map(|lion| lion.action()).unwrap_or(Action::Idle);
        self.tick_sit_trigger(sim_dt);
        self.tick_radio();
        self.restart_fresh_pose(action);
        let (timeline, anim_dt) = self.lion_playback(action, sim_dt);
        let frame_idx = self.set_lion_playback(action, timeline, anim_dt);
        self.tick_creature_playback(action, sim_dt);
        Some((action, frame_idx))
    }

    /// `[A_DRAP]`'s own rows ending is what starts the sit: the
    /// standing state's clock running out raises `A_TO_BOR`.
    fn tick_sit_trigger(&mut self, sim_dt: f32) {
        let Some(lion) = &mut self.world.lion else {
            return;
        };
        let action = lion.action();
        // ENGINE LAW, with the level's own number in it: `[A_DRAP]` raises
        // `A_TO_BOR` on `AC_TIME` — the standing state's clock running out
        // — and that clock is its rows, so the wait is one pass of
        // `[A_DRAP]`'s own rows (`self.world.standing_cycle`, 14.5 s at their pacing). Nothing else
        // counts: `[A_DRAP]` is the STANDING state, and walking, climbing,
        // fighting or looking about is some other state's rows.
        if action == Action::Idle {
            self.world.standing_for += sim_dt;
            if self.world.standing_cycle > 0.0 && self.world.standing_for >= self.world.standing_cycle {
                self.world.standing_for = 0.0;
                lion.start_walkman(self.world.walkman_sit_ticks, self.world.walkman_end_ticks);
                // Said out loud because the frame this happens ON is not
                // the frame that draws it: `advance_playback` read the
                // action before this trigger, so THIS frame still shows
                // the stand and the sit's rows begin on the next one.
                // The step count is the frame's (the step loop has run
                // its full batch by now), and the flow test
                // `a_standing_lion_sits_when_the_levels_own_rows_run_out`
                // reads this line against the state line of that same
                // frame to prove the order.
                log::debug!(
                    "the level's own wait ends at step {} on frame {}: the sit's \
                     rows begin next frame",
                    self.phys_steps,
                    self.frame_count
                );
            }
        } else {
            self.world.standing_for = 0.0;
        }
    }

    /// The radio: one ask at the row its own list names, then ONE
    /// standing voice while the sit runs, and the level's tune back up
    /// when it is put away.
    fn tick_radio(&mut self) {
        let Some(lion) = &self.world.lion else {
            return;
        };
        // on its SECOND row, which is row 2 of this level's list,
        // `metal.wav`. It is asked at the tick that row begins, on the
        // clock the state's art plays at, so the sound starts on the frame
        // that asks for it — the same pairing the animals' and machines'
        // rows get (see `creatures::ask_at`, `Gadget::just_asked`). The
        // ask is ONE ask; what it starts STANDS: the state's first row
        // writes `smp_loop 0`, so the song loops under the whole wait
        // (`Sound::stand_index`), and no other voice of it joins item.
        // While it runs the level's own tune is OFF — the level ducks
        // that tune for its radio in the numbers themselves (`VOL_MUSIC`
        // 170→120→80→40 down the sit, 60→110→190 back up the stand) and
        // the user asked the plain form of it (2026-11-30). The sit's
        // animation loops by its own rows (`12,0` back to its fourth),
        // so song and picture run the same loop until the player asks.
        if !lion.walkman_playing() {
            if let Some(song_index) = self.world.walkman_song.take() {
                // The radio is put away: its song goes with it, and the
                // tune comes back up — that is the level's `VOL_MUSIC`
                // walk, and it only comes back if the player has it on.
                if let Some(name) = self.world.sound.name_of(song_index) {
                    self.world.sound.stand_off(name);
                }
                if self.music_on {
                    self.world.sound.play_music();
                }
                log::debug!("sound: the radio is away and the level's tune plays again");
            }
            self.world.walkman_ask = None;
            self.world.walkman_asked = false;
        } else {
            if !self.world.walkman_asked && self.world.walkman_ask.is_none() {
                self.world.walkman_ask = self.world.walkman_play.as_ref().and_then(|timeline| {
                    let (song_index, rows) = timeline.sound.clone()?;
                    Some((song_index, rows::row_start_clock_ticks(timeline, *rows.first()?)))
                });
            }
            if let Some((song_index, at)) = self.world.walkman_ask
                && lion.walkman_elapsed() >= at
            {
                self.world.walkman_ask = None;
                self.world.walkman_asked = true;
                self.world.walkman_song = Some(song_index);
                self.world.sound.stop_music();
                self.world.sound.stand_index(song_index, 1.0);
                log::debug!("sound: the radio stands, looping, and the level's tune is off");
            }
            if let Some(song_index) = self.world.walkman_song {
                // Standing law: ask it every tick, hear one voice.
                self.world.sound.stand_index(song_index, 1.0);
            }
        }
    }

    /// The level's animals advance their authored rows on the same
    /// clock the lion's just ran on. A spent life holds all of them:
    /// the cutscene pauses the level, and its animals stand where the
    /// lion left them. (His OWN animator is NOT held here — the
    /// deflation is the one picture that runs.)
    fn tick_creature_playback(&mut self, action: Action, sim_dt: f32) {
        if action == Action::Death {
            return;
        }
        let Some(level) = &self.world.level else {
            return;
        };
        for creature in &mut self.world.creatures {
            if let Some(object) = level.manifest.objects.get(creature.src_index) {
                creature.advance_playback(object, sim_dt);
            }
        }
    }

    fn follow_camera(&mut self, sim_dt: f32, action: Action) {
        // The lion is borrowed mutably here because the band's two lines are
        // read ONCE, by him (`Lion::stands_in_his_levels_lava` — the latch
        // that makes them one-way is his, and the view must not carry a
        // second copy of where the band is).
        let (Some(level), Some(lion), Some(camera)) = (&self.world.level, &mut self.world.lion, &mut self.world.camera)
        else {
            return;
        };
        let (world_width, world_height) = world_size(level);
        // The camera follows, and when he LOOKS — the authored
        // look-up/look-down states — it shifts its top toward what he
        // is looking at, so the answer to the look is on screen. The
        // camera's own world clamp ends the shift at the map: at the
        // bottom of a level a look down moves nothing, because the
        // view already sits on its bottom edge.
        let look = match action {
            Action::LookUp => 1,
            Action::LookDown => -1,
            _ => 0,
        };
        // THE LEVEL'S OWN DRIVE. On a ride the level opened, the view
        // runs at the ride record's own pace and the ride's own motion
        // neither speeds it nor stalls it; the ride is held at the view's
        // left edge instead of being left behind by it, and the view
        // stops for a ride the LEVEL is holding — a face of its own
        // ground is not carried anywhere. (The user, 2026-12-07, and the
        // law is `follow::RIDE_CARRY_VIEW`.)
        // A CHECKPOINT IS NOT A PLACE THIS VIEW MAY REFUSE (the user,
        // 2026-12-11: "after death lion can respawn not in baloon, it happens
        // when die in erupting vulcano segment after boss fight, backing to
        // checkpoint in place where was boss fight causing respawn without
        // baloon"). The life law puts the next life at the mark the level's
        // OWN crown turned at and runs its cut there (`lose_a_life`, the
        // crown's own word `a lost life comes back there`). In this band that
        // mark stands west of the edge this view has stopped giving back, and
        // the face that edge answers — asked of every frame below, at
        // `FollowCam::his_pictures_west_face` — answered the NEW life too:
        // measured on the shipped level at the anchor's own flags, the frame
        // after a life spent at the top of the sky over x=15 735 he stood at
        // the crown at x=14 520, and the frame after that he was back at
        // x=15 734.8, on foot, in the level's own lava, 4.2 s of cut later,
        // with his balloon parked where it had fallen and the mark he was
        // sent to out of the picture. The face is the answer to a body that
        // steers itself west out of the map the player can see; it is not a
        // veto on a place the level named, and a place the level named is
        // where the view stands. `Lion::view_is_owed` is said by the respawn
        // itself, so this asks once per lost life and never twice; the cut is
        // the hard one every teleport uses (`FollowCam::snap`). Measured with
        // this in: the new life stands at the crown, the crown's own record
        // calls its balloon (`the turned crown asks his own record:
        // A_MA_KORONE…`), and the ride goes on — the cycle this engine
        // already runs at its arena
        // (`combat::tests::the_end_of_his_stage_asks_him_back_to_his_own_-
        // balloon`). The words that made this view hold its ground and made
        // its edge a face of the map (2026-12-08, 2026-12-10) stand
        // untouched: from that frame on the band holds its ground again and
        // his back key is still stopped at the picture's edge.
        if lion.view_is_owed() {
            lion.the_view_is_paid();
            camera.snap(lion.centre, lion.foot_line, world_width, world_height);
        }
        camera.set_levels_drive(lion.ride_drive());
        // …AND BETWEEN THOSE TWO LINES THE PICTURE IS THE PLAYER'S OWN. The
        // level's volcanoes span a band, and its ride changes hands at the
        // crowns the level hangs at its ends: from the first the drive is
        // off and the view has one thing to look at — this balloon, or the
        // lion standing on the plate the level set him down by — and past
        // the east end the level drives again, above. Between them the view
        // follows him and gives no ground back: it never runs west over
        // ground he has already crossed (the user, 2026-12-08, of exactly
        // that segment: "control with camera following (without auto moving)
        // should start on begining of vulcano with erupting lava (where is
        // crown checkpoint) … camera that following character shouldnt allow
        // move camera back"). Named, not general: outside that band, and in
        // every level that places no lava, this view follows both ways, as
        // its own foot work has always done.
        camera.keep_his_ground(lion.stands_in_his_levels_lava().unwrap_or(false));
        camera.update(sim_dt, lion.centre, lion.foot_line, lion.speed_across, look, world_width, world_height);
        // THE PICTURE'S LEFT EDGE IS HIS WEST FACE, IN EITHER HAND. Two words
        // stand behind this line and neither is dropped by the other. The
        // first (the user, 2026-12-07: "it shouldn't be possible to stop the
        // camera simply by placing a balloon at the left edge of the screen —
        // the character should then be pushed"; and 2026-12-08: "control
        // should give possibility move forward and back (still with auto move
        // camera)") is the ride the LEVEL drives: it is not left behind by the
        // view and not pinned to it, and what it is kept from passing is the
        // picture's own left edge — `follow::RIDE_BACK_EDGE_VIEW` — not the
        // carry line, which is where the VIEW comes to a ride the LEVEL is
        // HOLDING (a ride the level's own ground holds is where the view
        // stops; nothing is pushed through a face of that ground). The second
        // (the user, 2026-12-10: "when autoscroll is off shouldnt be possible
        // go out of map on left edge") is the same sky with the drive off:
        // there the view is told to hold its ground and the ride is his own
        // four keys, and measured on that route a held back key carried the
        // balloon 2 352 px west of the picture's edge — out of the map as
        // anything the player can see. ONE question answers both, and it is the
        // view's: `FollowCam::his_pictures_west_face`. A view that follows
        // both ways answers nothing, and there the map's own edge is the face
        // as it always was. A body is held at the face it meets FIRST — this
        // line only ever tightens a wall's face or an arena's end — and the
        // `max(BODY_HALF)` keeps the world's own face the harder one.
        if let Some(west_face) = camera.his_pictures_west_face() {
            lion.centre = lion.centre.max(west_face.max(BODY_HALF)).min(world_width);
        }
    }

    /// Hand the picture to the window. `false` = no surface to draw on,
    /// and the frame is over: no count, no end check.
    fn present(&mut self, camera: &Camera, sprites: &[Sprite], armor_lens: &Option<Lens>) -> bool {
        // --- present
        let (Some(renderer), Some(surface)) = (&mut self.app.renderer, &self.app.surface) else {
            return false;
        };
        match renderer.begin_frame(surface) {
            Ok(frame) => {
                let size = self.app.window.as_ref().unwrap().inner_size();
                let (rect, _) = frame_for(
                    whole_level(&self.app.args, self.world.level.as_ref()),
                    self.app.zoom,
                    size.width,
                    size.height,
                );
                match &armor_lens {
                    Some(lens) => renderer.draw_to_window_with_lens(&frame, &rect, camera, sprites, lens),
                    None => renderer.draw_to_window(&frame, &rect, camera, sprites),
                }
                renderer.end_frame(frame);
            }
            Err(FrameUnavailable::Outdated | FrameUnavailable::Lost) => {
                let size = self.app.window.as_ref().unwrap().inner_size();
                let Some(surface) = &mut self.app.surface else { return false };
                renderer.configure(surface, size.width, size.height);
            }
            Err(FrameUnavailable::Skipped) => {}
        }
        true
    }

    /// What a finished run does with its last picture: the `--shot`
    /// capture it asked for, and the level's own ending.
    fn check_run_end(&mut self, camera: &Camera, sprites: &[Sprite], armor_lens: &Option<Lens>) {
        // Last frame of a `--frames`/`--script` run with --shot:
        // save what the simulation ended looking like (visible check
        // of time-relative states, e.g. a mid-throw frame). A run that
        // asked for a window of another shape (`--window`, or the config
        // file's `window` section) saves the
        // WHOLE window instead: on such a surface the margin beside the
        // picture is part of what the player sees, and it is the thing
        // that check is about.
        if self.done()
            && let (Some(path), Some(renderer)) = (self.app.args.shot.clone(), &mut self.app.renderer)
        {
            let whole_window = self.app.launch.window.is_some();
            let (shot_width, shot_height) = if whole_window {
                let size = self.app.window.as_ref().unwrap().inner_size();
                (size.width.max(1), size.height.max(1))
            } else {
                (camera.view_width.max(1.0) as u32, camera.view_height.max(1.0) as u32)
            };
            let target = renderer.create_render_target("end-shot", shot_width, shot_height);
            if whole_window {
                let (rect, _) = frame_for(
                    whole_level(&self.app.args, self.world.level.as_ref()),
                    self.app.zoom,
                    shot_width,
                    shot_height,
                );
                match &armor_lens {
                    Some(lens) => renderer.draw_window_into_with_lens(&target, &rect, camera, sprites, lens),
                    None => renderer.draw_window_into(&target, &rect, camera, sprites),
                }
            } else {
                match &armor_lens {
                    Some(lens) => renderer.draw_with_lens(&target, camera, sprites, lens),
                    None => renderer.draw(&target, camera, sprites),
                }
            }
            match renderer.read_rgba(&target) {
                Ok(rgba) => {
                    let _ = image::save_buffer(&path, &rgba, shot_width, shot_height, image::ColorType::Rgba8);
                    log::info!("wrote {}/{}", path.display(), shot_width);
                }
                Err(cause) => log::warn!("end-shot failed: {cause}"),
            }
        }

        self.walk_level_end();
    }

    /// The walk of a level's ending, answered every frame once the run
    /// stands in `LevelEnd`.
    ///
    /// The level ends with its OWN ending. Where the level's records
    /// carry a departure — ZARIA.01 — it comes in the original's two
    /// parts: first the departure cutscene inside the world —
    /// `A_ODLOT`, the vulture taking the lion and flying away
    /// (2026-11-30, the user: "level should be ended by animation
    /// with SEP") — then the level's own film, its named `.IS`
    /// carrying the two of them over the jungle to the credits
    /// (same conversation: "the animation that should appears at
    /// end" — ZARIA1.IS was wrongly opening the level; its frames
    /// are the flight). Where a death's own rows write the level's
    /// word `GEN AC_XCHG_LEVEL` — ZARIA.02, the census in
    /// docs/roadmap — the word itself ends the level and no lion
    /// departs: the animal's death is the last picture the level
    /// shows. Both doors stand in the SAME state and walk the same
    /// clauses.
    ///
    /// The two parts of the departure ending are ONE ending: the film
    /// is asked for the tick its rows are done, with NO beat held on
    /// the last one. That beat was a second protection against a
    /// skip the first frame of a film cannot survive, and it is
    /// paid for twice over — the film already asks to be SEEN for
    /// `END_FILM_SEEN`, and a held key stopped being a press
    /// (2026-11-30, after "saw the grab, no film"); what a still
    /// in the middle of a flap reads as, held for two seconds, is
    /// a stall: "the lag between the level's catch animation and
    /// the end film". When the film is down — or in a measurement
    /// run, which never frames itself, without one — the game
    /// lets go of the window (docs/roadmap/v0.2.md: the
    /// end-of-run framing comes with the menu and the next level).
    /// The win chain belongs to the LevelEnd state: `asked` is its
    /// once-only memory (the old `win_film` flag), and no branch
    /// reads it after `Ended`. Same clauses, same frame-by-frame
    /// walk: ask the film once, let go only when it stands down
    /// (or was never in the bundle, or this is a measurement run
    /// that frames nothing).
    fn walk_level_end(&mut self) {
        // Either door: the lion departed, or the beaten animal's death
        // wrote the level's own word to change the level.
        let exchanged = self.world.level_change_asked;
        if !self.world.lion.as_ref().is_some_and(|lion| lion.departed()) && !exchanged {
            return;
        }
        // `sync_run_state` runs at the top of every frame AND right
        // after `physics_tick`, so a lion that became departing — even
        // inside this frame's steps — stands in `LevelEnd` by here.
        // The arm below only answers states that never end a level.
        let (asked, film_down) = match &self.run {
            RunState::LevelEnd { asked, film } => (*asked, film.is_none()),
            _ => return,
        };
        if self.plays_films() && !asked {
            if let RunState::LevelEnd { asked, .. } = &mut self.run {
                *asked = true;
            }
            self.start_film(FILM_LEVEL_END);
        } else if !self.plays_films() {
            log::info!("the level's end has played: the game lets go of the window");
            self.world.sound.stop_music();
            self.run = RunState::Ended;
        } else if film_down {
            self.level_chain_on();
        }
    }

    /// Derive `Deflating` and `LevelEnd` from the only clocks they
    /// describe — the lion's own state, or the level's own word that
    /// it is done (`world::level_change_asked`, ZARIA.02's crocodile)
    /// — at the top of every frame
    /// and key, which is exactly when the old code re-probed
    /// `lion.deflating()` and `lion.departing()`. The mirror is read
    /// from the fact, never kept beside it: the state owns its rows,
    /// the run only records what they mean for the window. The
    /// old code could not reach a deflation under a cut or a
    /// departure before the end; one state per run says so.
    fn sync_run_state(&mut self) {
        let (deflating, departing) = self
            .world
            .lion
            .as_ref()
            .map_or((false, false), |lion| (lion.deflating(), lion.departing() || lion.departed()));
        match self.run {
            RunState::Playing if deflating => self.run = RunState::Deflating,
            RunState::Deflating if !deflating => {
                if self.world.lives == 0 && self.plays_films() {
                    // The last life the interface counts is spent and
                    // its deflation has run its own length (the cut
                    // belongs to the lion and outlives no one). What
                    // stands next is the run's own doing: a `BERLO`
                    // kept is the game's continuation ask (the level
                    // waits behind it and its tune plays on, as behind
                    // every screen here); with no chance kept the MAIN
                    // MENU takes him (docs/roadmap/v0.2.md, the shape
                    // the user set 2026-11-30: "losing ALL lives brings
                    // up the MAIN MENU"). A measured run has no frame
                    // to stand on and keeps its old law — the count
                    // simply stops — so every pinned scenario stays
                    // exactly the picture it was.
                    if self.world.berlo > 0 && self.open_continue_ask() {
                        // The ask owns the window now. Nothing here
                        // touches the speakers: the deflation's own
                        // tune ends on its own edge, the frame's
                        // `death_music_audio` the state table has not
                        // skipped, and the level's tune comes back up
                        // under the ask — the law every screen here
                        // keeps.
                        log::info!(
                            "the last life is spent with {} berlo kept: the game asks the run whether it goes on",
                            self.world.berlo
                        );
                    } else {
                        log::info!("the last life is spent: the game hands him to the main menu");
                        self.hand_him_to_the_menu();
                    }
                } else {
                    self.run = RunState::Playing;
                }
            }
            RunState::Playing | RunState::Deflating if departing || self.world.level_change_asked => {
                self.run = RunState::LevelEnd { asked: false, film: None }
            }
            _ => {}
        }
    }

    /// The run is over and the map takes him: the last life's own tune
    /// goes with him, and the edge that would bring it back is cleared
    /// — the same frame's `death_music_audio` would otherwise restart
    /// the level's tune a line after it was stopped, and a key-skipped
    /// cut leaves no frame to hear its death-music end. Nothing of a
    /// dead life plays under the map.
    pub(crate) fn hand_him_to_the_menu(&mut self) {
        self.world.sound.stop_music();
        self.world.sound.stop_death_music();
        self.death_music = false;
        self.show_menu();
    }
}
/// How the lion's body is committed this tick — on his feet, off the
/// ground with a hand on a rung, or in his arc — as ONE value, because
/// the two unsupported cases are different questions to an animal and a
/// bare `grounded` flag conflated them (`creatures::LionStance`,
/// `Creature::gesture_is_asked`). The order is the lion's own: a grip
/// owns the tick (`Lion::step_climb` returns before any footing is
/// read), so it is asked first.
fn lion_stance(lion: &lion::Lion) -> creatures::LionStance {
    if lion.gripping() {
        creatures::LionStance::Hanging
    } else if lion.grounded() {
        creatures::LionStance::Standing
    } else {
        creatures::LionStance::Airborne
    }
}

/// The lion being out: one of the lives the interface counts is spent and
/// the next one starts again at the last spot he marked — the level's start
/// until he reaches a crown, that crown's spot after — with his energy
/// back at the level's start number, because that is what a NEW life is.
/// ENGINE READING, an authored one: the shipped counter starts at 5, the
/// death verb's `dec` has no floor, and the two stages the original splits
/// this over (the step that notices, the next step that spends) land in
/// the same tick here — one frame of this engine IS one step. What the
/// original does at the count's zero is its loop's exit into its own
/// game-over routine — and this engine now has that frame (P5): a run that
/// frames its levels hands the last deflation to the MAIN MENU (see
/// `sync_run_state`), so the count reaching zero is where the run's end
/// begins. A measured run frames nothing and keeps the old honest half:
/// the count simply stops, and the log says so.
/// Both ways out of a life are this one law: running out of energy, and
/// falling past the level's line. A pit is not free in this level. And
/// a stage the lion was fighting when the life went out is put back to
/// its first second with him — the level's own bird stands down to his
/// stone and waits again (`Creature::stand_down_to_his_stone`, the
/// user's word of 2026-12-10, "fail during boss fight should reset
/// timer of waiting to boss fly away").
fn lose_a_life(
    lives: &mut u32,
    lion: &mut Lion,
    creatures: &mut [Creature],
    at: (f32, f32),
    cause: &str,
    deflate_ticks: i64,
) {
    if *lives == 0 {
        log::warn!(
            "the lion is {cause} with no lives left: the count stops here; \
             his last deflation ends on the main menu (a measured run just \
             stops the count)"
        );
    } else {
        *lives -= 1;
        log::info!("the lion is {cause}: {} lives left", *lives);
    }
    for creature in creatures.iter_mut() {
        creature.stand_down_to_his_stone();
    }
    lion.respawn(at.0, at.1);
    lion.restore_energy();
    // The life is paid for with the authored animation the user asked
    // for by its look (2026-11-30): the lion deflating "like a
    // balloon" — his own `A_DEAD` rows on the `death` sheet, run at
    // the checkpoint before the next life is asked to do anything.
    // Any key skips them (`|K_ANY` is in the state's own record).
    lion.start_deflating(deflate_ticks);
}

/// Advance the scripted set pieces and test the lion against them:
/// the catapult needs a landing from above, everything else fires
/// on body contact (ladders/ropes unroll, palms shake).
/// Scenery kinds draw BEFORE interactive content: the shipped bake
/// order lists the central palms (ANIPL2) after their coconuts
/// (ANI2, `kokos`), which hid the fruit behind the leaves. Palms,
/// backdrop pictures and water paint behind props and actors.
fn is_backdrop(object: &ll_cook::manifest::PlacedObject) -> bool {
    matches!(object.kind.as_str(), "PICT" | "ANIBACK" | "ANITAB" | "WODA" | "PALMA")
}

/// Draw order: backdrops first (each group keeps manifest order).
fn draw_order(objects: &[ll_cook::manifest::PlacedObject]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..objects.len()).collect();
    order.sort_by_key(|&index| !is_backdrop(&objects[index])); // stable sort
    order
}

/// Painted decoration that is not part of the level's gameplay: static
/// pictures and their animated cousins. ZARIA.01's includes backdrop
/// art placed as objects (`pict_plan3..pict_plan6`) and leaf clusters
/// (`pict_lisc0`), so it is scenery the same as the plan layers — just
/// delivered through the object pipeline. This is what the test view
/// (`--no-bg`, `B`) drops along with the layers.
///
/// Deliberately NOT here: palms (their crowns are the pond platforms
/// and they hold the fruit), water (the swimmers' lane), ladders,
/// ropes, the catapult, stones, fruit, tools and their sparkles — all
/// things the lion can stand on, take or use.
fn is_decor(object: &ll_cook::manifest::PlacedObject) -> bool {
    matches!(object.kind.as_str(), "PICT" | "ANIBACK" | "ANITAB")
}

/// The row of the authored stone gesture (`A_KAMIEN`, `seq=stone`) at
/// which its art stops working at the stone: rows 0..6 are the lion
/// bent over it with the stick, row 7 is the stone gone and the lion
/// going over backwards. That is the moment the boulder comes loose.
const PRY_PUSH_ROW: usize = 7;

/// What taking an item out of the level makes heard.
///
/// The level asks most of it itself: both tool groups write `sample=10`
/// on their member lines (`KIJ.GRP`, `KILOF.GRP`) and row 10 of this
/// level's list is `przedm.wav` — `przedmiot`, "object". The fruit asks
/// for NOTHING: ZARIA.01's 16 `POCISK` placements carry no `sample=`
/// word at all, which is why picking a coconut up was silent while a
/// pickaxe was not. The level still names the sound for it — row 9 of
/// its own list is `kokos.wav`, and that body's art is `kokos.ani`
/// (`pocisk_kokos`): the sample and the sprite are the SAME word, so
/// playing it is reading the level, not inventing a sound (the user,
/// 2026-11-30: "kokos.wav should be a sound of collecting
/// coconut(pocisk)"). An authored row always outranks that name.
enum Pickup {
    /// The row the object's own placement authored.
    Authored(u32),
    /// The level's sample under this name.
    Named(&'static str),
    /// As silent as the level left item.
    Silent,
}

fn pickup_sound(kind: ItemKind, authored: Option<u32>) -> Pickup {
    match authored {
        Some(sample) => Pickup::Authored(sample),
        None if matches!(kind, ItemKind::Coconut) => Pickup::Named("kokos.wav"),
        None => Pickup::Silent,
    }
}

/// One physics tick of everything in the air: the body flies under its
/// own record's launch, reaches an animal once (the same one-hit-per-id
/// law one machete blow uses, with the blow's force — it is his throw,
/// and it must reach what his arm reaches), and is spent by the meeting:
/// the reference's answer entry for `POCISK` ends by SPENDING the object.
/// Anything the air gives up is taken out here, smoke included.
/// What the animals that carry one let go of, at the row their own
/// reach opens on: the body is the record their own placement named —
/// its art, its smoke, its class — and what it costs the lion is the
/// animal's authored `damage=`, the same number its bite carries. The
/// animal's facing already answers which way: `Creature::step` turns it
/// toward the lion its attack is aimed at.
fn step_animal_throws(
    creatures: &mut [Creature],
    ammo: &BTreeMap<usize, ThrowRecord>,
    thrown: &mut Vec<Thrown>,
    next_id: &mut u32,
    objects: &[PlacedObject],
    view_left: f32,
    props: Tunables,
) {
    for creature in creatures.iter_mut() {
        if !creature.in_the_picture(view_left) {
            continue; // the level's own bird, before its end stage
        }
        // Two ways a body leaves an animal: the gesture its own reach
        // opens on, and — for the one animal whose leaf writes a fight
        // of its own — letting go of it while a flight state runs, at
        // the rhythm `BOSS_BOMB_SECONDS` states (RAN.01's vulture has
        // no `A_ATAK` and no throw line at all: his record carries the
        // body and states its fall, and the word of 2026-12-07 asks
        // that he drop it on the lion below him).
        let let_go = creature.fight_bomb_due();
        if !let_go && !creature.throw_due() {
            continue;
        }
        let Some(record) = ammo.get(&creature.src_index) else {
            continue;
        };
        let (hand_across, hand_line) = if let_go { creature.fight_drop_point() } else { creature.throwing_hand() };
        let id = *next_id;
        *next_id += 1;
        if let_go {
            thrown.push(Thrown::dropped(
                record,
                (hand_across, hand_line),
                creature.facing,
                id,
                creature.src_index,
                creature.attack_damage(),
                props,
            ));
            log::info!(
                "the {} at ({:.0},{:.0}) lets go of the body its own record carries: a {} falls from it at \
                 ({hand_across:.0},{hand_line:.0}) under the force its own flight states, {} off the lion",
                kind_of(objects, creature.src_index),
                creature.centre,
                creature.foot_line,
                kind_of(objects, record.src_index),
                creature.attack_damage(),
            );
            continue;
        }
        thrown.push(Thrown::aimed_at(
            record,
            (hand_across, hand_line),
            creature.facing,
            creature.throw_aim(),
            id,
            creature.src_index,
            creature.attack_damage(),
            props,
        ));
        let (aim_across, aim_line) = creature.throw_aim();
        log::info!(
            "the {} at ({:.0},{:.0}) throws what its own record carries: a {} leaves it at \
             ({hand_across:.0},{hand_line:.0}), aimed at ({aim_across:.0},{aim_line:.0}), {:.0} off the lion",
            kind_of(objects, creature.src_index),
            creature.centre,
            creature.foot_line,
            kind_of(objects, record.src_index),
            creature.attack_damage(),
        );
    }
}

/// HIS LEAVING ENDS AT THE EDGE OF THE PICTURE. A bird whose own record
/// writes a stage of its own leads its flight states to leaving states —
/// RAN.01's vulture writes `[A_ODLOT_L]`/`[A_ODLOT_R]`, each one row,
/// each one a body moving off under its own `G` of (±60,-20) capped at
/// (30,10) — and leads those to `[A_DEAD]` with `AC_TIME`. The record
/// gives that word no clock of its own: the only `time=` on his leaf is
/// 150 ms, shorter than his own 400 ms rows, and his flight states carry
/// none (the gap is cited with `creatures::BOSS_FIGHT_SECONDS`). A
/// leaving state IS a body leaving, and the one end this level can point
/// at without inventing a number is the edge of what the player is shown,
/// so that is where his `AC_TIME → A_DEAD` is answered and the caller
/// takes him out — the user's "vulture fly out" (2026-12-08), read off
/// the records and said here so the log carries which record was overruled
/// and how.
fn say_a_bird_that_has_flown_out(objects: &[PlacedObject], creature: &mut Creature) {
    creature.mark_fight_gone();
    log::info!(
        "the {} has flown out of the picture at ({:.0},{:.0}): its own leaving states carried it there, and \
         its record's AC_TIME → A_DEAD is answered — its stage is over",
        kind_of(objects, creature.src_index),
        creature.centre,
        creature.foot_line,
    );
}

/// What the level's own ground answers about the arena a lion is at — the
/// READING half of the law above, told to no one yet: which animal's
/// plate it is, where that plate begins, and whether the lion stands on it
/// or his ride flies over it. `None` is ONE answer, not three: this lion
/// is at no arena this frame. `answer_the_ground_the_levels_bird_waits_on`
/// is the other half, the SAYING, and one question per function is what
/// keeps each of them a question a reader can hold at once (the size
/// ratchet's CCN of 17 is what this split keeps, and it is the only reason
/// for it — the two halves are the same law in the same order).
struct ThePlateTheLevelsBirdWaitsOn {
    /// The animal whose plate this is, by his placement record's index —
    /// the one the stage word is raised on and the one the logs name.
    src_index: usize,
    bird_centre: f32,
    bird_foot_line: f32,
    /// The plate's own two ends and its line: its name, as the level drew
    /// it, and never a piece of other ground at the same height.
    plate_west: f32,
    plate_east: f32,
    plate_line: f32,
    /// Where a body may be set down on it: past the level's own walls,
    /// never past the bird the arena belongs to.
    begin: f32,
    /// Whether a ride carried the lion here, and whether his stage still
    /// waits for a lion.
    carried: bool,
    stage_waits: bool,
    /// The two questions a plate answers: the ride's own reach for the
    /// ground over it, and his feet on it.
    stands_on_his_plate: bool,
    ride_over_his_plate: bool,
    /// The line the level moors its OWN balloon at, when it moors one
    /// over this plate — the `y` that placement states. RAN.01: the
    /// `BAL_RAN` at (14 520, 210), inside `ran.blk`'s plate at
    /// x=14 450…14 950. Said to the lion as part of his arena
    /// (`lion::Arena::moor_line`), where it becomes the line his ride is
    /// set down AT (the forty-first word, 2026-12-09: "baloon should
    /// stay in air and ladder should reach ground").
    moor_line: Option<f32>,
}

/// THE PLACE THE RIDE IS SET DOWN AT IS A PLACE THE LEVEL'S GROUND IS FREE
/// TO STAND A BODY ON. One rule, asked of any place the reading reaches for
/// — the beginning of a plate or a crown's own column: while one of the
/// level's own faces runs through the standing body (`lion::BODY_HALF` each
/// side of its anchor, `lion::BODY_TOP` tall), that face's own face with a
/// body's half added is the place, and the walk stops at the first place
/// that leaves nothing to stand in. It is asked never past the bird the
/// arena belongs to, so a level whose faces crowd its bird can never have
/// its lion set down beyond him.
///
/// WHY ASKED AT ALL: the forty-third word (2026-12-09, at RAN.01) named the
/// two columns its `ran.blk` writes as the lion's own ground path — "moving
/// area should be between vulcano on left and high rock on right, also lion
/// should be limited to that path on ground" — and those faces are that
/// arena's ends (`world::level_records::free_the_ground_of_his_arena`), so
/// they stand. RAN.01's crown sits at x=14 520, 20 px east of the volcano's
/// face at x=14 500: a lion set down at that exact column is set down INSIDE
/// the volcano, and measured walking west from there he walked out of the
/// arena through the very face the word names as its end, into the lava
/// channel at (14 459,281). CITED, NOT DROPPED: the twenty-ninth word's
/// "before boss fight lion should land exacly in place where is crown check
/// point" (2026-12-08) — the crown's own place, wherever the level's ground
/// is free to stand a body on it; where one of its faces runs through that
/// place, the first place that face leaves free is the same place, 12 px
/// along the same ground.
fn a_place_the_ground_is_free_to_stand_at(terrain: &Terrain, asked: f32, ground_line: f32, never_past: f32) -> f32 {
    let mut place = asked;
    loop {
        let Some(face) = terrain.first_wall_from(place - lion::BODY_HALF, ground_line - lion::BODY_TOP, ground_line)
        else {
            break place;
        };
        // Nothing of the body stands in that face, or moving clear of it
        // would pass the bird or stand us back where we were: asked and
        // answered.
        if face >= place + lion::BODY_HALF || face + lion::BODY_HALF >= never_past || face + lion::BODY_HALF <= place {
            break place;
        }
        place = face + lion::BODY_HALF;
    }
}

fn the_plate_the_levels_bird_waits_on(
    lion: &Lion,
    creatures: &[Creature],
    terrain: &Terrain,
    objects: &[PlacedObject],
    props: Tunables,
) -> Option<ThePlateTheLevelsBirdWaitsOn> {
    // Two ways a lion comes to his arena: carried, and on foot. Either one
    // is asked at the same place; only the carried one costs a flight its
    // landing, and only the lion standing on the ground raises the bird.
    // Carried means the RIDE is still carrying him, not the flight phase:
    // the descent (`A_START_LAD1`) and the set-down are inside the arena,
    // and the arena's claim on the balloon's x runs through them — see
    // `Lion::hold_his_ride_at_the_arena`.
    let carried = lion.riding();
    if !carried && !lion.grounded() {
        return None;
    }
    // How near is "at his arena": the carried balloon is asked while the
    // bird is ahead of it inside `BOSS_STOP_PX` (the line at which a ride
    // is over the ground that plate is — stated there); on foot the lion
    // is asked inside `BOSS_ARENA_PX`, the same line the level's crown is
    // staged by. Both are only the *question*: what is answered below is
    // asked of the plate itself.
    let near_px = if carried { props.boss_stop_px } else { props.boss_arena_px };
    let bird = creatures.iter().position(|creature| {
        // His arena is his while his stage has not ended: waiting for the
        // lion, or running. The one question that asks his WAITING state
        // is the start below (`start_his_fight` answers `false` once his
        // machine runs, so nothing else has to).
        (creature.fight_waits() || creature.fighting())
            && (!carried || creature.centre >= lion.centre)
            && (creature.centre - lion.centre).abs() <= near_px
    })?;
    // His plate: the level's own ground under HIS POST — the place its
    // records seated him at — asked at the SAME reach the load seated him
    // and named his stage ground at (`Creature::surface_search_reach`):
    // the two readers of his post find the same polyline, because this IS
    // that same ask, made at that same place. It is asked at the post and
    // not wherever he stands this tick, because his own machine raises him
    // out of reach of his own ground while his stage runs — and a stage
    // does not end because the bird left the ground it names (the user,
    // 2026-12-10, at the volcano stage: "jumping, and looking up still
    // works during boss fight"; measured that day, from the moment his
    // bird rose above that reach the whole arena went quiet mid-stage and
    // the lion standing on his own plate had his hop and his look back).
    // The post is the record's, and the record wins (`sit_his_stone`); a
    // level that lays no ground under his post answers none here either —
    // the same ask, the same nothing found.
    let stage_waits = creatures[bird].fight_waits();
    let (bird_centre, bird_foot_line, src_index) =
        (creatures[bird].centre, creatures[bird].foot_line, creatures[bird].src_index);
    let (post_centre, post_line) = creatures[bird].his_post();
    let (plate_west, plate_east, plate_line) =
        terrain.ground_extent_below(post_centre, post_line, post_line + creatures[bird].surface_search_reach())?;
    // The beginning of that plate — its own west end, with a standing body's
    // half so no body is set down hanging off the ground the level drew —
    // asked at the one rule above. The faces that stand STRICTLY INSIDE such
    // a plate are not built at all (`Terrain::take_walls_inside_arenas`);
    // the ones at its ends are its ENDS and stand
    // (`world::level_records::free_the_ground_of_his_arena`), so on RAN.01
    // this is the volcano's own face with a body's half added, x=14 532 —
    // the first place the level's ground is walkable, which is what the
    // thirteenth word asked for.
    let mut begin =
        a_place_the_ground_is_free_to_stand_at(terrain, plate_west + lion::BODY_HALF, plate_line, bird_centre);
    // …AND WHEN THE LEVEL STOOD A CROWN ON ITS OWN PLATE, THE PLACE THE
    // RIDE IS SET DOWN AT IS THAT CROWN'S OWN PLACE, EXACTLY (the user,
    // 2026-12-08, at RAN.01: "before boss fight lion should land exacly
    // in place where is crown check point"). The level's placement IS the
    // checkpoint, so the checkpoint's place is the set-down's place, and
    // the pairing and the guard are `entities::stage_crown_across` — a
    // crown in THIS bird's arena, never past the bird the arena belongs
    // to. CITED, NOT DROPPED: the thirteenth word's "should at begining
    // of platfrom" — the level's own crown stands 70 px inside that same
    // beginning, at the place that word was reaching for; its reading
    // stands, and the placement now names it.
    if let Some(at_crown) = entities::stage_crown_across(objects, src_index, plate_west, bird_centre, &props) {
        // …AND THAT PLACE IS ASKED AT THE SAME RULE, so a crown standing
        // where one of the level's own faces runs through a standing body is
        // met at the first place that face leaves free (the forty-third
        // word, 2026-12-09: "also lion should be limited to that path on
        // ground" — RAN.01's crown stands 20 px east of its volcano's face,
        // and a lion set down at that exact column was set down inside it).
        begin = a_place_the_ground_is_free_to_stand_at(terrain, at_crown, plate_line, bird_centre);
    }
    // THE TWO QUESTIONS THE ARENA ASKS, both answered off the same
    // polyline, because a level's plate is itself and not another piece of
    // ground at the same height: its two ends are its name.
    //
    //  * over his plate — the ground the ride flies over, asked with the
    //    ride's own reach (`RIDE_GROUND_REACH_PX`), the same question that
    //    ends a ride at level ground anywhere else in this game;
    //  * stands on his plate — the plate at HIS FEET, within a body's own
    //    settling band, and his feet are on the ground. This is the one
    //    the bird's stage waits for: the thirteenth word's "boss should
    //    fly into air after lion will be on platform". It is asked while a
    //    ride still holds him as well, because `[A_LADOW]`'s own chain
    //    runs 46 rows of 400 ms — 18 s of getting-off art — and the lion
    //    is on the level's platform from the moment the ground answers,
    //    not 18 s later.
    let stands_on_his_plate = lion.grounded()
        && terrain
            .ground_extent_below(lion.centre, lion.foot_line, lion.foot_line + 1.0)
            .is_some_and(|(west, east, _)| (west, east) == (plate_west, plate_east));
    let ride_over_his_plate = terrain
        .ground_extent_below(lion.centre, lion.foot_line, lion.foot_line + props.ride_ground_reach_px)
        .is_some_and(|(west, east, _)| (west, east) == (plate_west, plate_east));
    // …and the third thing this plate answers when the level moored its
    // own balloon over it: the LINE that balloon stands at. The level
    // places it, hides it while he rides (`answer_the_mounts_picture`)
    // and takes it back at the end of his chain, so that `y` is where
    // his own balloon belongs too — the set-down's ladder goes down from
    // there and the balloon never lands (the forty-first word). A level
    // that moors nothing over this plate — a bird on ground no balloon
    // was placed over — says nothing, and his set-down stays what it was.
    let moor_line = level_build::the_mooring_between(objects, plate_west, plate_east);
    Some(ThePlateTheLevelsBirdWaitsOn {
        src_index,
        bird_centre,
        bird_foot_line,
        plate_west,
        plate_east,
        plate_line,
        begin,
        carried,
        stage_waits,
        stands_on_his_plate,
        ride_over_his_plate,
        moor_line,
    })
}

/// THE ARENA IS ONE PLATE OF THE LEVEL'S OWN GROUND, NOT A DISTANCE THIS
/// ENGINE KEEPS. The level's own bird — the animal whose leaf writes a
/// fight of its own — was placed by its level ON a piece of ground the
/// level's own ground records lay. That polyline is his arena: where a
/// ride the level drove is brought to and set down, where the fight is
/// fought, the line no balloon crosses back over, and the ground his
/// stage is fought on foot. Read at the thirteenth word (the user,
/// 2026-12-08, on RAN.01): "since achive stage with volcanos throving
/// lava auto camera move should be stopped and camera should follow
/// controled baloon (with no possibility of go back)", "before boss fight
/// when lion go out from baloon it doing it in wrong place should at
/// begining of platfrom", "boss should fly into air after lion will be on
/// platform", "lion shouldnt jump on the ground". Every one of those is
/// answered off the same record — RAN.01's `ran.blk` puts the plate at
/// x=14 450…14 950 at y=339, 500 px wide, its own bird at its middle —
/// and none of them is a number this engine had to invent. The place he is
/// let out at is a place the level's ground is FREE to stand a body on —
/// moved clear of any of its own faces that would stand through that body,
/// flush at the face (`a_place_the_ground_is_free_to_stand_at`, the same
/// faces `step_move` stops a body at): a body is never set down behind a
/// wall it could not walk through, and a crown's own column is met at the
/// first place the faces leave free. The wall records the level wrote
/// STRICTLY INSIDE such a plate are not built at all — its two faces are its
/// ends, which is what the sixteenth word asked of the bushes in it and the
/// forty-third word made the lion's own ground path
/// (`Terrain::take_walls_inside_arenas`,
/// `world::level_records::free_the_ground_of_his_arena`,
/// docs/engine-conventions.md).
///
/// What happens at that place is two records' own words, and this engine
/// only asks them there: the flight's own landing word
/// (`Lion::ask_to_be_set_down`) and the bird's own rest state raising
/// `K_GEN1 → A_START_FLY` (`Creature::start_his_fight`). Asked of the
/// whole cast because only one animal in it can be the arena: the ones
/// whose leaf writes no such machine are never asked (the user,
/// 2026-12-07, at RAN.01: "The camera should also stop before the boss
/// fight; in the middle of the lava volcanoes, the character should get
/// out of the balloon").
fn answer_the_ground_the_levels_bird_waits_on(
    lion: &mut Lion,
    creatures: &mut [Creature],
    terrain: &Terrain,
    objects: &[PlacedObject],
    props: Tunables,
) {
    let Some(plate) = the_plate_the_levels_bird_waits_on(lion, creatures, terrain, objects, props) else {
        lion.tell_of_the_arena(None);
        return;
    };
    let ThePlateTheLevelsBirdWaitsOn {
        src_index,
        bird_centre,
        bird_foot_line,
        plate_west,
        plate_east,
        plate_line,
        begin,
        carried,
        stage_waits,
        stands_on_his_plate,
        ride_over_his_plate,
        moor_line,
    } = plate;
    lion.tell_of_the_arena((ride_over_his_plate || stands_on_his_plate).then_some(lion::Arena {
        begin,
        west: plate_west,
        east: plate_east,
        ground_line: plate_line,
        under_him: stands_on_his_plate,
        moor_line,
    }));
    // THE RIDE IS BROUGHT TO THE BEGINNING OF HIS PLATFORM — the line
    // above is where the flight holds him (`lion::hold_his_ride_at_the_arena`)
    // and where the picture stops running on its own pace and takes the
    // balloon instead (`lion::ride_drive`) — and the engine asks the
    // flight's OWN landing word there. CITED, NOT DROPPED: the same word
    // used to raise the bird in the same breath, the twelfth word's
    // reading of "the character should get out of the balloon"; the
    // thirteenth asks the bird to rise only once the lion stands on the
    // platform, so the reach is answered on the ground, below, and nothing
    // else.
    if carried && ride_over_his_plate && stage_waits && lion.ride_at_the_arena_beginning() && lion.ask_to_be_set_down()
    {
        log::info!(
            "the level's own ground begins at ({plate_west:.0},{plate_line:.0}) and its own {kind} waits on \
             that plate at ({bird_at:.0},{bird_feet:.0}): the ride is held at the beginning of that ground \
             ({begin:.0}) and its own word lands him there",
            kind = kind_of(objects, src_index),
            bird_at = bird_centre,
            bird_feet = bird_foot_line,
        );
    }
    // ON HIS PLATFORM: the bird's stage begins. Asked whether a ride still
    // carries the lion or not — the ground under his feet is the answer,
    // and no flight is asked here, only his rest state's word.
    if !stands_on_his_plate {
        return;
    }
    for creature in creatures.iter_mut() {
        if creature.src_index != src_index || !creature.start_his_fight() {
            continue;
        }
        log::info!(
            "the lion stands on the level's own platform at ({lion_centre:.0},{lion_feet:.0}) — the ground its own \
             {kind} waits on at ({bird_now:.0},{bird_line:.0}), from x={plate_west:.0} to x={plate_east:.0}: its \
             rest state's own K_GEN1 rises — his fight begins",
            lion_centre = lion.centre,
            lion_feet = lion.foot_line,
            kind = kind_of(objects, src_index),
            bird_now = creature.centre,
            bird_line = creature.foot_line,
        );
    }
}
/// One physics tick of the cliff head: the boulders roll under their
/// authored words to the x each of their own placements names, a
/// boulder that stands up becomes ground (its `A_STAND` is authored
/// `SOLID`), the waterfall whose column it now lies across stops, and
/// when every fall of the level is closed the pool's own edge is
/// answered — its supply is cut, its art becomes the still pool, and
/// the shore opens. True when any of that happened this tick, which is
/// when the terrain has to be rebuilt: a seated boulder is one-way
/// ground AND the faces of its body. `column_speed` is
/// how fast the water of a fall that still runs moves — the level's
/// word (`World::water_speed`, resolved from `manifest.gameplay`),
/// cooked at the art's own pattern `COLUMN_SPEED_PX_PER_S`.
#[allow(clippy::too_many_arguments)] // the record's own field list plus the properties this run resolved
fn step_machinery(
    boulders: &mut [Boulder],
    falls: &mut [Waterfall],
    water: &mut Option<Supply>,
    column_speed: f32,
    terrain: &mut Terrain,
    manifest: &Manifest,
    world_height: f32,
    props: &tunables::Tunables,
) -> bool {
    if boulders.is_empty() {
        return false;
    }
    let mut new_ground = Vec::new();
    let mut new_faces = Vec::new();
    for boulder in boulders.iter_mut() {
        let Some(object) = manifest.objects.get(boulder.src_index) else { continue };
        if boulder.step(object, PHYS_DT, terrain, world_height, props) {
            if let Some(top) = boulder.platform() {
                new_ground.push(top);
            }
            // The same `SOLID` word that makes its top ground makes its
            // sides a wall: a stone that has come to rest is part of the
            // rock, and the next one along is IN FRONT of him, not under
            // his feet.
            if let Some(faces) = boulder.side_walls(object) {
                new_faces.extend(faces);
            }
        }
    }
    if !new_ground.is_empty() {
        terrain.add_platforms(&new_ground);
    }
    if !new_faces.is_empty() {
        terrain.add_walls(&new_faces);
        log::info!("the seated stones are part of the rock now: {} faces added", new_faces.len());
    }
    let mut changed = false;
    for fall in falls.iter_mut() {
        fall.step(PHYS_DT, column_speed);
        if fall.flowing() && boulders.iter().any(|boulder| fall.plugged_by(boulder)) {
            changed |= fall.cut();
        }
    }
    if !falls.is_empty()
        && falls.iter().all(|fall| !fall.flowing())
        && let Some(water) = water.as_mut()
        && let Some(object) = manifest.objects.get(water.src_index)
    {
        water.cut(object);
        changed = true;
    }
    changed
}

/// The lake answers its own creatures. With the supply cut, the ones it
/// placed under the water come out — the two fish of the head and the
/// spider at the foot of its falls — and are drawn and walk about from
/// then on. Held in manifest order, like every other live list here.
/// The supply is cut, and everything the level placed in its own water
/// comes back out of it: the fish of its pool and the spider at the foot
/// of its falls, and the balloons that hung under the lake (the user,
/// 2026-11-30: "baloon below water should appears after water dissapears
/// same way like fishes and spider"). One release for one law — see
/// `split_in_the_water`, which is what held them back at load. Both lists
/// go back in manifest order and their placements stop being hidden.
fn lake_answers_what_it_held(
    creatures: &mut Vec<Creature>,
    waiting: &mut Vec<Creature>,
    balloons: &mut Vec<Balloon>,
    waiting_balloons: &mut Vec<Balloon>,
    hidden: &mut Vec<usize>,
) {
    if waiting.is_empty() && waiting_balloons.is_empty() {
        return;
    }
    let let_go: Vec<usize> = waiting.iter().map(|creature| creature.src_index).collect();
    creatures.append(waiting);
    creatures.sort_by_key(|creature| creature.src_index);
    let free: Vec<usize> = waiting_balloons.iter().map(|balloon| balloon.src_index).collect();
    balloons.append(waiting_balloons);
    balloons.sort_by_key(|balloon| balloon.src_index);
    hidden.retain(|object_index| !let_go.contains(object_index) && !free.contains(object_index));
    log::info!("the water is gone: {} creatures and {} balloons come out of it", let_go.len(), free.len());
}

/// The mount's picture answers the chain that uses it. A balloon he
/// stepped into is drawn by HIS art, so the still picture the level
/// placed goes out of the world at the boarding (`Lion::take_ride_boarded`)
/// and comes back when the chain ends — its last row run out, or a fall
/// that ended it (`Lion::take_ride_ended`). The ride is a cycle (the law
/// and its records: docs/engine-conventions.md §The balloon ride runs as
/// the chain of states the lion wrote), so the same placement is walked to
/// again, and a mount that stayed hidden after its own ride would leave a
/// level with one balloon in it no balloon at all.
fn answer_the_mounts_picture(lion: &mut Lion, mount: Option<usize>, hidden: &mut Vec<usize>) {
    let (boarded, ended) = (lion.take_ride_boarded(), lion.take_ride_ended());
    let Some(mount) = mount else {
        return;
    };
    if boarded && !hidden.contains(&mount) {
        hidden.push(mount);
    }
    if ended {
        hidden.retain(|index| *index != mount);
    }
}

/// The drawn art box of one frame at a placement — the exact geometry
/// of `Sprite::anchored`, mirroring included. Every trigger, climb
/// window and collision query uses this, so physics always matches
/// what is on screen.
fn frame_box(
    authored_point: ll_cook::manifest::PointI32,
    frame: &ll_cook::manifest::SpriteFrame,
    mirrored: bool,
) -> (f32, f32, f32, f32) {
    let (left, top) = (authored_point.left as f32, authored_point.top as f32);
    let (anchor_across, anchor_line) = (frame.source_anchor.left as f32, frame.source_anchor.top as f32);
    // Mirroring follows `Sprite::anchored`: a flipped frame draws at
    // `pos + anchor - width .. pos + anchor`. Ignoring it leaves a
    // mirrored prop's physics ~one frame-width off its art.
    let left_edge = if mirrored { left + anchor_across - frame.width as f32 } else { left - anchor_across };
    (left_edge, top - anchor_line, left_edge + frame.width as f32, top - anchor_line + frame.height as f32)
}

/// One-line debug view of every live creature (kind @ x, foot y).
fn creature_states(creatures: &[Creature], objects: &[ll_cook::manifest::PlacedObject]) -> String {
    creatures
        .iter()
        .map(|creature| {
            format!(
                "{}@({:.0},{:.0})",
                objects[creature.src_index].kind.to_lowercase(),
                creature.centre,
                creature.foot_line
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The plane a placement rides, when the level really put it on one:
/// `None` for the world, and for any plane that moves with the world.
fn rides_a_plane(layers: &[BakedLayer], object: &PlacedObject) -> Option<usize> {
    let plane_index = object.plane?;
    layers.get(plane_index).filter(|layer| layer.scroll != [100, 100]).map(|_| plane_index)
}
/// What a placement is called, for the log.
fn kind_of(objects: &[PlacedObject], src_index: usize) -> String {
    objects.get(src_index).map_or_else(|| "creature".to_string(), |object| object.kind.to_lowercase())
}

/// What an animal leaves behind when it is ended on the spot: the
/// picture the level wrote inside it, placed where the animal fell and
/// facing as its own art was facing — the frame the picture takes the
/// place of. Both venues that end an animal owe the level this answer.
fn animal_left_behind(
    manifest: &Manifest,
    objects: &[PlacedObject],
    creature: &Creature,
    left_behind: &mut Vec<(usize, f32, f32, Facing)>,
) {
    for (picture_index, _) in attached_pictures(manifest, &objects[creature.src_index]) {
        if !left_behind.iter().any(|(other_index, ..)| *other_index == picture_index) {
            left_behind.push((picture_index, creature.centre, creature.foot_line, creature.facing));
            log::info!(
                "the {} leaves its picture at ({:.0},{:.0}), facing {:?}",
                kind_of(objects, creature.src_index),
                creature.centre,
                creature.foot_line,
                creature.facing
            );
        }
    }
}

/// Where the lion's blow answers: the same reach an animal's attack
/// uses (`creatures::ATTACK_BOX`, this engine's reading of a state's
/// attack box), set out in front of him from his own body. What is
/// authored is that the state arms a hit, and that it is in front of
/// the one who made item.
fn lion_strike_box(body: (f32, f32, f32, f32), facing: Facing) -> (f32, f32, f32, f32) {
    let reach = creatures::ATTACK_BOX.0;
    match facing {
        Facing::Right => (body.0, body.1 - 10.0, body.2 + reach, body.3 + 10.0),
        Facing::Left => (body.0 - reach, body.1 - 10.0, body.2, body.3 + 10.0),
    }
}

/// The pictures one placement's own record carried, with the index each
/// is known by to the draw path. The level writes the rhino as
/// `NOSOROG,dummy,nos.mov,1700,600` followed by `damage=`, `bounds=`,
/// `scope=`, `energy=` and then `PICT,panc.seq,20,29` — an image at an
/// offset from that animal, not a picture at the world corner (20,29),
/// which is where reading it as a placement put item. Cooked, each carries
/// `attached_to` = its parent's position; this is who they belong to.
/// ZARIA.01 writes exactly one, under its one rhino.
///
/// Only images: the same ownership law also re-parents the `POCISK` line
/// a bird's record carries, and that is a body it throws, not a picture
/// it leaves behind (`thrown::ThrowRecord::carried_by` reads it).
pub(crate) fn attached_pictures<'a>(
    manifest: &'a Manifest,
    parent: &'a PlacedObject,
) -> impl Iterator<Item = (usize, &'a PlacedObject)> + 'a {
    manifest
        .objects
        .iter()
        .enumerate()
        .filter(move |(_, object)| object.attached_to == Some(parent.pos) && object.kind.eq_ignore_ascii_case("PICT"))
}

/// The box a placement's own picture covers in the world. `pos` is the
/// frame's `source_anchor` point — that is how `object_state_sprite`
/// draws it and how the level's own fruit points are computed (see
/// `items::WorldItem::at`) — so the picture runs from `pos` back by
/// that anchor. It is the box the player SEES, which is why it is also
/// the box a thing he reaches answers to.
pub(crate) fn object_picture_box(manifest: &Manifest, object: &PlacedObject) -> Option<(f32, f32, f32, f32)> {
    let anim = object.anims.first()?;
    placed_picture_box(manifest, object, 0, anim.frame as usize)
}

/// The same box for one of the placement's OTHER states and a frame
/// number inside it — the state index is part of the question, because
/// rows are numbers inside one sheet and the same number in another state
/// of the same placement is a different picture (as in
/// `present::shown_state_sprite`, which draws this same box). A caller
/// that wants the frame a placement is SHOWING asks its own state chain,
/// as `level_build::Volcano::shown_picture` does — the volcano's body IS
/// the frame it is drawing.
pub(crate) fn placed_picture_box(
    manifest: &Manifest,
    object: &PlacedObject,
    state: usize,
    frame_number: usize,
) -> Option<(f32, f32, f32, f32)> {
    let anim = object.anims.get(state)?;
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet)?;
    let frame = sheet.frames.get(frame_number)?;
    let (left, top) = (
        object.pos.left as f32 - frame.source_anchor.left as f32,
        object.pos.top as f32 - frame.source_anchor.top as f32,
    );
    Some((left, top, left + frame.width as f32, top + frame.height as f32))
}

/// One physics tick of the one-shot keys: each is read AND cleared here,
/// so a press is exactly one tick and never a state that stays on. A latch
/// left set repeats its action at whatever the lion walks up to next — the
/// use key once was, and a single X then worked every stone on the cliff
/// without another press.
fn take_presses(
    jump: &mut bool,
    equip: &mut bool,
    use_key: &mut bool,
    throw_key: &mut bool,
) -> (bool, bool, bool, bool) {
    (std::mem::take(jump), std::mem::take(equip), std::mem::take(use_key), std::mem::take(throw_key))
}

impl ApplicationHandler for Game {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.app.window.is_some() {
            return; // wayland re-entry
        }
        if let Err(cause) = self.init(event_loop) {
            eprintln!("error: {cause:#}");
            event_loop.exit();
            return;
        }
        self.open_pads();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput { event, .. } => self.on_key(&event, event_loop),
            // The window HEARS the mouse; the states whose records
            // carry a pointer answer it — the map, and a level's own
            // screens since 2026-12-03 (their `cursor=` lines name it;
            // the states that own the window decide what an input
            // means — the same law as the keys). The frame loop
            // already runs vsync-paced, so no redraw is asked here.
            WindowEvent::CursorMoved { position, .. } => {
                self.app.pointer = Some((position.x, position.y));
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => match self.run {
                RunState::Menu(_) => self.menu_click(),
                RunState::LevelScreen(_) => self.level_screen_click(),
                _ => {}
            },
            WindowEvent::Resized(size) => {
                // A resize reaches the SURFACE and stops there: the
                // picture's rectangle and the world it frames are
                // recomputed from the new size on every frame, and
                // what the player SEES does not depend on the window
                // at all (see `view::view_size`).
                if let (Some(renderer), Some(surface)) = (&self.app.renderer, &mut self.app.surface) {
                    renderer.configure(surface, size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                self.poll_pads(event_loop);
                self.frame();
                if self.done() || matches!(self.run, RunState::Ended) {
                    event_loop.exit();
                } else if let Some(window) = &self.app.window {
                    // Wayland only sends the next RedrawRequested after we
                    // request it (tied to the compositor's frame callback);
                    // this keeps the loop running, vsync-paced, on every
                    // backend.
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

/// Which held-stick slot a direction occupies, `None` for a part that
/// is not a direction.
fn pad_held_bit(pad: Pad) -> Option<usize> {
    match pad {
        Pad::Left => Some(0),
        Pad::Right => Some(1),
        Pad::Up => Some(2),
        Pad::Down => Some(3),
        _ => None,
    }
}

/// How far a stick must be from its centre before it means a direction
/// — a quarter of the way, in the `[-1.0, 1.0]` the device reports.
/// THIS ENGINE'S number, no record's: a stick at rest must never walk
/// the lion, and the original's own calibration screen (`KALIBRUJ`) says
/// the 1996 game drew such a line somewhere too.
const PAD_DEAD: f32 = 0.25;

/// The library's button names, in this engine's words — the pad map is
/// `keymap`'s law, and nothing downstream of here knows what `South` is.
fn pad_button(button: gilrs::ev::Button) -> Option<Pad> {
    use gilrs::ev::Button;
    Some(match button {
        Button::DPadLeft => Pad::Left,
        Button::DPadRight => Pad::Right,
        Button::DPadUp => Pad::Up,
        Button::DPadDown => Pad::Down,
        Button::South => Pad::Jump,
        Button::East => Pad::Use,
        Button::West => Pad::Throw,
        Button::North => Pad::Equip,
        Button::Start => Pad::Quit,
        _ => return None,
    })
}

/// Whether a launch means the GAME starting itself: no level named
/// (`--level`/`--assets`), no bounded measurement asked — `--script`,
/// `--steps`, and `--frames` too, whose wall-clock bound is a
/// measurement like the others (README: "`--frames N` exits after N
/// presented frames"; the count only advances on the world path, so a
/// framed run could never reach it) — and no single picture asked
/// (`--shot`). Only that launch opens with the frame (P5); every
/// other keeps the chain it has always had.
fn opens_with_the_frame(args: &Args) -> bool {
    args.level.is_none()
        && args.assets.is_none()
        && args.shot.is_none()
        && args.script.is_none()
        && args.steps.is_none()
        && args.frames.is_none()
}

pub fn run() -> std::process::ExitCode {
    env_logger::init();
    let mut args = Args::parse();
    let game_frame = opens_with_the_frame(&args);
    // Which level the run loads is the catalog's answer, not a
    // string baked into `Args` (P4): `--assets` already names a raw
    // bundle; otherwise `--level`'s slug, or the catalog's own
    // default, decides — once, here, so every consumer downstream
    // (the offscreen `--shot` included) sees the same bundle. And
    // with it, WHICH level that bundle is, by slug: the level chain
    // follows that identity, so a run is not thrown out of the order
    // by the spelling of a path.
    if args.assets.is_none() {
        match levels::Catalog::load().and_then(|catalog| levels::bundle(&args, &catalog)) {
            Ok(level) => {
                args.assets = Some(level.path);
                args.slug = level.slug;
            }
            Err(cause) => {
                eprintln!("error: {cause}");
                return std::process::ExitCode::FAILURE;
            }
        }
    } else if let Some(bundle) = args.assets.clone() {
        // The raw door: the bundle opens exactly as the command
        // spelled item. When its directory is a listed level, the run
        // stands on that level all the same, and `--assets
        // ./assets_cooked/zaria-01` keeps the chain its proper
        // spelling always had; a tree with no catalog to read answers
        // as it always did — the level loads and the chain has no next.
        args.slug =
            levels::Catalog::load().ok().and_then(|catalog| levels::slug_of(&catalog, &bundle).map(str::to_owned));
    }
    if let Some(path) = &args.shot
        && args.frames.is_none()
        && args.script.is_none()
    {
        match run_shot(&args, path) {
            Ok(()) => return std::process::ExitCode::SUCCESS,
            Err(cause) => {
                eprintln!("error: {cause:#}");
                return std::process::ExitCode::FAILURE;
            }
        }
    }
    let mut game = Game::empty(args);
    game.framed_start = game_frame;
    let Ok(event_loop) = EventLoop::new() else {
        eprintln!("error: no display available");
        return std::process::ExitCode::FAILURE;
    };
    // The frame loop is driven by request_redraw (see RedrawRequested), so
    // the loop may sleep between events.
    event_loop.set_control_flow(ControlFlow::Wait);
    match event_loop.run_app(&mut game) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(cause) => {
            eprintln!("error: {cause}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::level_balloons;
    use crate::follow::FollowCam;
    use crate::level_build::{level_falls, split_in_the_water};
    use crate::present::plane_shift;
    use crate::tunables::Tunables;
    use std::path::Path;

    /// The shipped catalog's one entry: what a started run stands on,
    /// named the way the catalog names it (slug, name, bundle).
    fn zaria_01() -> levels::Level {
        levels::Level { slug: "zaria-01".into(), name: "ZARIA.01".into(), path: "assets_cooked/zaria-01".into() }
    }

    /// The rule itself: an authored row outranks everything; the fruit
    /// with no row takes the level's `kokos.wav`; anything else stays as
    /// silent as the level left item.
    #[test]
    fn a_pickup_asks_the_levels_own_sound_for_that_object() {
        assert!(matches!(pickup_sound(ItemKind::Pickaxe, Some(10)), Pickup::Authored(10)));
        assert!(matches!(pickup_sound(ItemKind::Coconut, None), Pickup::Named("kokos.wav")));
        assert!(
            matches!(pickup_sound(ItemKind::Coconut, Some(10)), Pickup::Authored(10)),
            "a fruit placement that ever authors a row is heard, not the name"
        );
        assert!(matches!(pickup_sound(ItemKind::Stick, None), Pickup::Silent));
    }

    #[test]
    fn a_key_press_is_one_physics_tick_not_a_state() {
        // X is a press: one tick sees it and it is gone again. Latched, one
        // press would work every stone the lion walks up to, and the
        // level's three stations are meant to cost three presses.
        let (mut jump, mut equip, mut use_key, mut throw_key) = (false, false, false, false);
        assert_eq!((false, false, false, false), take_presses(&mut jump, &mut equip, &mut use_key, &mut throw_key));
        jump = true;
        use_key = true;
        throw_key = true;
        assert_eq!((true, false, true, true), take_presses(&mut jump, &mut equip, &mut use_key, &mut throw_key));
        assert_eq!((false, false, false, false), take_presses(&mut jump, &mut equip, &mut use_key, &mut throw_key));
        assert_eq!((false, false, false, false), take_presses(&mut jump, &mut equip, &mut use_key, &mut throw_key));
    }

    /// The cooked level, read the way the game reads it: a crown's
    /// contract is its own record, not this engine's invention, so the
    /// test reads that record off the shipped bundle.
    fn zaria() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ZARIA.01 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }
    /// P4's data path, pinned at the shipped bundle: the level RECORDS
    /// its own run law, at exactly the numbers the engine used to
    /// answer from its constants — so cooking and reading change
    /// nothing, which is what the golden anchors then prove again
    /// byte for byte. And the two numbers that become geometry:
    /// the catch row and the climb band, read the way the load and
    /// the climb read them.
    #[test]
    fn the_shipped_level_records_its_run_law_at_the_shipped_numbers() {
        let manifest = zaria();
        assert_eq!(manifest.gameplay, ll_cook::manifest::Gameplay::default());
        assert_eq!(
            manifest.gameplay.water_speed,
            mechanics::COLUMN_SPEED_PX_PER_S,
            "the recorded water default IS the engine's shipped pattern"
        );
        assert_eq!(manifest.level.death_line, 1200, "700-tall world + the level's 500 below");
        let band = manifest.gameplay.climb_pace_min..=manifest.gameplay.climb_pace_max;
        assert!(band.contains(&31.0) && band.contains(&58.8), "the level's ladder and rope climbs are still climbs");
    }

    /// A stone that has come to rest is part of the rock, not only a
    /// surface: `KAMIEN1.MOV` writes `SOLID` on `[A_STAND]` alone, and
    /// the reference build's SOLID pushes a body out of its SIDES
    /// (`ll_level.c::FUN_00053ae0`) as well as holding it up. The window
    /// asked for exactly this — walking along the top of one stone, the
    /// next one ahead has to BE there. So the pass that seats a boulder
    /// has to put its faces into the same terrain the lion's move asks.
    #[test]
    fn seating_a_stone_puts_its_faces_in_the_lion_s_way() {
        use lion::{BODY_HALF, BODY_TOP};
        let manifest = zaria();
        let world_height = manifest.level.world_size.height as f32;
        let mut terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
        let mut boulders: Vec<Boulder> = manifest
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| Boulder::is_boulder(object))
            .filter_map(|(object_index, object)| {
                let (width, height) = Boulder::standing_box(object, &manifest.sheets)?;
                Boulder::from_placed(object_index, object, (width, height), &terrain, world_height)
            })
            .collect();
        assert_eq!(boulders.len(), 3, "ZARIA.01 places three stones");

        // Walking into a WAITING stone is not stopped: `A_STOP` and `A_GO`
        // carry no SOLID word, so in the original neither is a body.
        let first = &boulders[0];
        assert!(first.side_walls(&manifest.objects[first.src_index]).is_none(), "a held stone presents no faces");
        assert_eq!(
            terrain.wall_ahead(
                first.centre - 80.0,
                first.centre - 50.0,
                BODY_HALF,
                first.foot_line - BODY_TOP,
                first.foot_line
            ),
            None,
            "and nothing in the level stops him there yet"
        );

        for boulder in boulders.iter_mut() {
            let object = &manifest.objects[boulder.src_index];
            assert!(boulder.release(object), "every stone names the switch its station answers");
        }
        // Worked loose and left to the machinery: the same pass that
        // makes its top ground adds its faces.
        for _ in 0..(40.0 / PHYS_DT) as u32 {
            step_machinery(
                &mut boulders,
                &mut Vec::new(),
                &mut None,
                0.0,
                &mut terrain,
                &manifest,
                world_height,
                &Tunables::default(),
            );
        }
        for boulder in &boulders {
            let object = &manifest.objects[boulder.src_index];
            let faces = boulder
                .side_walls(object)
                .unwrap_or_else(|| panic!("the route ends in its notch: x={}", boulder.centre));
            assert_eq!(faces.len(), 2, "both of its sides");
            assert!(
                faces.iter().all(|width| (width.bottom - boulder.foot_line).abs() < 0.01),
                "each face runs down to its feet"
            );
            // Walking at its side, on the ground it stands on, he is
            // stopped AT the face rather than walking through the rock.
            let got = terrain
                .wall_ahead(
                    boulder.centre - 80.0,
                    boulder.centre - 50.0,
                    BODY_HALF,
                    boulder.foot_line - BODY_TOP,
                    boulder.foot_line,
                )
                .expect("the stone in front of him is in his way");
            let left = boulder.centre - boulder.width / 2.0;
            assert!((got - left).abs() < 0.01, "stopped at the face at {left:.0}, not {got:.0}");
            // Standing on its top he is not inside its own band: the face
            // starts AT the top, so he walks across and off the edge.
            let top = boulder.foot_line - boulder.height;
            assert_eq!(
                terrain.wall_ahead(boulder.centre - 10.0, boulder.centre + 10.0, BODY_HALF, top - BODY_TOP, top),
                None,
                "the top of the stone he stands on is not a wall"
            );
        }
    }

    /// The meet that pops a balloon is his box against the box of the
    /// picture the level placed — the same test as the fruit, the
    /// tools, the crown and the question-mark boxes, no smaller and no
    /// larger. The reference build read ONE point of a balloon
    /// (`pos` + 10,10); this engine asks the picture, and one of the
    /// level's own placements is what that difference costs to play.
    #[test]
    fn a_balloon_is_popped_by_its_picture_and_not_by_a_point() {
        let manifest = zaria();
        let balloons = level_balloons(&manifest.objects);
        // The one east of the three rolling stones, at (1542,272).
        let east = balloons
            .iter()
            .find(|balloon| balloon.centre > 1500.0 && balloon.foot_line < 300.0)
            .expect("the one past the rolling stones");
        let picture = object_picture_box(&manifest, &manifest.objects[east.src_index]).expect("its picture");
        assert_eq!((picture.2 - picture.0, picture.3 - picture.1), (24.0, 49.0), "a box he can be inside, not a point");

        // The level's ground, read at its columns, says the authored
        // point is met by nothing: no surface of this level runs
        // within 60 px of it — the terrace is above it, the valley
        // floor 400 px below.
        let (probe_across, probe_line) = (east.centre + 10.0, east.foot_line + 10.0);
        let at_point = ground_at(&manifest, probe_across);
        assert!(
            at_point.iter().all(|surface_line| (surface_line - probe_line).abs() > 60.0),
            "nothing stands at the point: {at_point:?}"
        );
        // …and the surface the PICTURE hangs under ends one body's
        // height above its top: the ledge at (1402..1546, y≈231),
        // whose east end is 4 px inside the picture's own column.
        // Stepping off that ledge, he falls into the picture — that is
        // the meet the level placed, and the point asked past it.
        let ledge = ground_at(&manifest, picture.0 + 4.0)
            .into_iter()
            .filter(|surface_line| *surface_line < picture.1)
            .max_by(|from_point, to_point| from_point.total_cmp(to_point))
            .expect("the ledge it hangs under");
        assert!(picture.1 - ledge <= 41.0, "the drop off the ledge lands inside the picture: ledge {ledge}");
    }

    /// The y of every ground segment of the level that runs across one
    /// column. Test-only on purpose: whether a placement can be
    /// reached is a fact about the cooked data, so it is asked of the
    /// cooked data, not of a hand-written pair of numbers.
    fn ground_at(manifest: &Manifest, across: f32) -> Vec<f32> {
        manifest
            .ground
            .polylines
            .iter()
            .flat_map(|poly| poly.windows(2))
            .filter_map(|segment| {
                let (from_point, to_point) = (segment[0], segment[1]);
                let (left_end, right_end) = (from_point.left.min(to_point.left), from_point.left.max(to_point.left));
                if across < left_end as f32 || across > right_end as f32 || from_point.left == to_point.left {
                    return None;
                }
                let fraction = (across - from_point.left as f32) / (to_point.left - from_point.left) as f32;
                Some(from_point.top as f32 + fraction * (to_point.top - from_point.top) as f32)
            })
            .collect()
    }
    #[test]
    fn a_mirrored_frame_s_box_sits_on_the_other_side_of_its_position() {
        // The `palma_palm` rest frame: 94x104 anchored at (-6,-12),
        // and the `palml` placement at (965,335) drawn flipped.
        let authored_point = ll_cook::manifest::PointI32 { left: 965, top: 335 };
        let frame = ll_cook::manifest::SpriteFrame {
            left: 0,
            top: 0,
            width: 94,
            height: 104,
            ink: None,
            anchor: ll_cook::manifest::PointI32 { left: 47, top: 52 },
            source_anchor: ll_cook::manifest::PointI32 { left: -6, top: -12 },
            water_line: None,
        };
        assert_eq!(frame_box(authored_point, &frame, false), (971.0, 347.0, 1065.0, 451.0));
        assert_eq!(frame_box(authored_point, &frame, true), (865.0, 347.0, 959.0, 451.0));
        // The authored crown line (885,380)-(947,380) for this
        // placement lies inside the MIRRORED box — physics that
        // ignored the flip missed the drawn palm by ~100 px, which
        // is why only the first, unmirrored palm ever reacted.
        let mirrored_box = frame_box(authored_point, &frame, true);
        assert!(mirrored_box.0 < 885.0 && 947.0 < mirrored_box.2);
    }

    /// A PALMA placement as the cook writes it — only the fields the
    /// ordering rule reads matter; the rest are inert.
    /// The test view (`--no-bg`, `B`) drops the painted scenery along
    /// with the backdrop layers, and nothing that the lion can stand on,
    /// take or use — including the backdrop art ZARIA.01 places as
    /// objects (`pict_plan*`) and its leaf clusters (`pict_lisc0`).
    #[test]
    fn painted_scenery_drops_out_but_every_interactable_stays() {
        let placed = |kind: &str| ll_cook::manifest::PlacedObject { kind: kind.into(), ..palm_at(0, [(0, 0), (1, 0)]) };
        for kind in ["PICT", "ANIBACK", "ANITAB"] {
            assert!(is_decor(&placed(kind)), "{kind} is painted scenery");
        }
        for kind in [
            "PALMA",  // the pond platforms, and the fruit hangs on them
            "KORONA", // a crown line: ground
            "WODA",   // the swimmers' lane
            "POCISK", "GRABOBJ", "KAMIEN", "GWIAZDKI", // a pickup's own sparkles
            "DRABINKA", "LINA", "KATAPULT", "LICHA", "RYBA", "PAJAK",
        ] {
            assert!(!is_decor(&placed(kind)), "{kind} belongs to the gameplay");
        }
    }

    fn palm_at(across: i32, crown: [(i32, i32); 2]) -> ll_cook::manifest::PlacedObject {
        let point = |placed: (i32, i32)| ll_cook::manifest::PointI32 { left: placed.0, top: placed.1 };
        ll_cook::manifest::PlacedObject {
            kind: "PALMA".into(),
            pos: ll_cook::manifest::PointI32 { left: across, top: 0 },
            raw: false,
            collision: crown.map(point).to_vec(),
            anims: Vec::new(),
            bounds: None,
            scope: Vec::new(),
            damage: None,
            energy: None,
            power: None,
            sound: None,
            physics: None,
            group: None,
            attached_to: None,
            plane: None,
            params: vec![],
            lions_own: false,
        }
    }
    /// ZARIA.01 says which of its planes its own animals ride:
    /// `plany=T|TA|TALAB` over `tlo=plan3,plan2,plan1` and
    /// `animacje=ani3.des,ani2.des,ani1.des`, which puts `ANI3.DES` —
    /// the background snake at (1613,415) and the web at (1280,390) —
    /// on layer 1, the mid plan, while everything the lion can meet
    /// rides the world. The cook keeps that; the engine then draws a
    /// plane's objects with the plane, at the level's own law:
    /// `1613 - 0.85·camera`, which is what the reference build measures
    /// for the snake — not at its raw coordinates, which left it
    /// hanging in the air above the rhino.
    #[test]
    fn the_background_animals_ride_the_plane_the_level_put_them_on() {
        let manifest = zaria();
        for across in [1613, 1280] {
            let object = manifest
                .objects
                .iter()
                .find(|object| object.kind == "ANIBACK" && object.pos.left == across)
                .expect("ZARIA.01 places both background animals");
            assert_eq!(rides_a_plane(&manifest.layers, object), Some(1), "ANI3.DES = cell 0 = the mid plan");
        }
        for kind in ["NOSOROG", "SEP2", "KORONA", "PALMA", "BAL"] {
            let object = manifest.objects.iter().find(|object| object.kind == kind).expect("placed by the level");
            assert_eq!(rides_a_plane(&manifest.layers, object), None, "{kind} rides the world");
        }

        // The drift itself, on the mid plan's authored 85/66.
        let camera = FollowCam::new(1700.0, 640.0, 340.0, 250.0, 2240.0, 700.0, Tunables::default());
        let (shift_across, shift_down) = plane_shift(&manifest.layers[1], &camera);
        assert!((shift_across - camera.left * 0.15).abs() < 0.01, "the mid plan lags the camera by 15% sideways");
        assert!((shift_down - camera.top * 0.34).abs() < 0.01, "and by 34% up and down");
        // Composed: screen position = authored - 0.85·camera, the law
        // the reference build reads off the film for this one object.
        let screen_across = 1613.0 + shift_across - camera.left;
        assert!(
            (screen_across - (1613.0 - 0.85 * camera.left)).abs() < 0.01,
            "the snake stands where the level put it on its plane"
        );
        // The world plane adds nothing.
        assert_eq!(plane_shift(&manifest.layers[2], &camera), (0.0, 0.0));
    }
    /// The one pass that sorts placements (P0 characterization for the
    /// classification pass P1 asks for): scenery kinds come FIRST, and
    /// each group keeps the order the manifest writes — the overlap of
    /// the level's art is a property of the data, not of the sort.
    #[test]
    fn the_draw_order_puts_scenery_behind_and_keeps_authored_order() {
        let manifest = zaria();
        let back = manifest.objects.iter().filter(|object| is_backdrop(object)).count();
        assert!(back > 0 && back < manifest.objects.len(), "the real bundle has scenery and actors both");
        let order = draw_order(&manifest.objects);
        let mut same = order.clone();
        same.sort();
        assert_eq!(same, (0..manifest.objects.len()).collect::<Vec<usize>>(), "one entry per placement");
        let flags: Vec<bool> = order.iter().map(|&index| is_backdrop(&manifest.objects[index])).collect();
        let cut = flags.iter().position(|is_back| !*is_back).expect("an interactive placement");
        assert!(
            flags[..cut].iter().all(|is_back| *is_back) && flags[cut..].iter().all(|is_back| !*is_back),
            "backdrops keep the front; none slips in behind the actors"
        );
        for pair in order.windows(2) {
            let (first, is_back) = (pair[0], pair[1]);
            if is_backdrop(&manifest.objects[first]) == is_backdrop(&manifest.objects[is_back]) {
                assert!(first < is_back, "inside a group the manifest's own order stands");
            }
        }
    }
    /// The P3 review's boundary, pinned: a `--steps` run whose last
    /// step is exactly the tick the level's ending starts on must NOT
    /// let go of the window mid-departure. The code this guards
    /// against is a stale mirror: `done()` asks `ending_level()`, and
    /// what it must read is where the lion stands NOW — the code
    /// before the state machine re-probed the lion live at that read.
    /// `frame` re-syncs right after `physics_tick` for exactly this;
    /// here the pair (departing lion, `LevelEnd`) and `done()`'s
    /// answer are asked directly. No window, no device, no level.
    #[test]
    fn a_departure_started_inside_the_last_step_is_not_cut_short() {
        let mut game = Game::empty(Args::parse_from(["ll-game", "--steps", "120", "--mute"]));
        let mut lion = Lion::new(0.0, 0.0, Tunables::default());
        assert!(lion.start_departure(40), "the level's end starts");
        game.world.lion = Some(lion);
        // The state mid-frame: the departure began INSIDE the physics
        // loop this frame, so the run has only the frame-top mirror.
        game.run = RunState::Playing;
        game.sync_run_state();
        assert!(
            matches!(game.run, RunState::LevelEnd { asked: false, film: None }),
            "the mirror follows the lion, not the frame boundary"
        );
        game.phys_steps = 120; // the run's boundary tick has passed
        assert!(!game.done(), "the level's own ending outranks the step count");
    }

    /// The other level end, read off the records: the death's last row
    /// writes `GEN AC_XCHG_LEVEL` — the level's own word that it is
    /// done (the ZARIA.02 census, docs/roadmap, 2026-12-03). The
    /// world carries that word, and the mirror answers it as it
    /// answers a departure — with NO lion departing, which is exactly
    /// what the old gate stood on. A measured run then lets go of its
    /// end the same measured way.
    #[test]
    fn a_level_change_word_ends_the_run_without_a_departure() {
        let mut game = Game::empty(Args::parse_from(["ll-game", "--steps", "120", "--mute"]));
        game.world.level_change_asked = true;
        game.run = RunState::Playing;
        game.sync_run_state();
        assert!(
            matches!(game.run, RunState::LevelEnd { asked: false, film: None }),
            "the mirror follows the level's word, not the lion"
        );
        game.phys_steps = 120;
        assert!(!game.done(), "the level's own ending outranks the step count");
        game.walk_level_end();
        assert!(matches!(game.run, RunState::Ended), "a measured run lets go of its end the same measured way");
    }

    /// The chain edge of a death-out (P5, the v0.2 acceptance): the
    /// LAST deflation the interface counts ends on the MAIN MENU —
    /// the mirror, not a bypass. And the other law, kept on purpose:
    /// a measured run frames nothing and just stops the count, so
    /// every pinned scenario stays the picture it was.
    #[test]
    fn the_last_deflation_hands_the_window_to_the_main_menu() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        assert!(game.start_level(&zaria_01()), "the level stands");
        // The last life is spent and its cut has run its length: the
        // mirror's `Deflating → !deflating` edge with the count at zero.
        game.world.lives = 0;
        game.run = RunState::Deflating;
        game.sync_run_state();
        assert!(matches!(game.run, RunState::Menu(_)), "losing ALL lives brings up the MAIN MENU");
        // And the measured half of the law: a run with a step target
        // frames no menu — the count simply stops and the run goes on.
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return;
        };
        let mut measured = Game::empty(Args::parse_from(["ll-game", "--mute", "--steps", "10"]));
        measured.app.renderer = Some(renderer);
        assert!(measured.start_level(&zaria_01()));
        measured.world.lives = 0;
        measured.run = RunState::Deflating;
        measured.sync_run_state();
        assert!(matches!(measured.run, RunState::Playing), "a measured run keeps its old honest half");
    }

    /// The frame belongs to the game starting itself and to nothing
    /// else: every aimed or bounded launch keeps the chain it has
    /// always had — including `--frames`, the wall-clock bound, a
    /// measurement like `--steps` whose counter only advances on the
    /// world path.
    #[test]
    fn only_the_game_starting_itself_opens_with_the_frame() {
        let framed = |extra: &[&str]| {
            opens_with_the_frame(&Args::parse_from(std::iter::once("ll-game").chain(extra.iter().copied())))
        };
        assert!(framed(&[]), "a bare launch is the game starting itself");
        for aimed in [
            ["--level", "zaria-01"].as_slice(),
            &["--assets", "somewhere"],
            &["--shot", "1,1"],
            &["--script", "i1"],
            &["--steps", "1"],
            &["--frames", "1"],
        ] {
            assert!(!framed(aimed), "{aimed:?} names its own chain");
        }
    }

    /// Which runs the measurement clock drives: those whose END is a
    /// counted step — `--steps`, or a `--script`, which ends on its own
    /// count. `--frames` never is: that bound is the window's, and a run
    /// that counts presented frames keeps the wall clock it presents
    /// them at.
    #[test]
    fn only_a_step_count_bounds_the_run_the_measurement_clock_drives() {
        let bounded = |extra: &[&str]| {
            let args = Args::parse_from(std::iter::once("ll-game").chain(extra.iter().copied()));
            let mut game = Game::empty(args);
            // What `init` does with a `--script` before the first frame
            // (`flow::init`): the run is bounded by the PARSED scenario,
            // not by the letters on the command line.
            game.script = game
                .app
                .args
                .script
                .as_deref()
                .map(crate::inputs::Script::parse)
                .transpose()
                .expect("the test's script parses");
            game.ends_on_a_step_count()
        };
        assert!(bounded(&["--steps", "120"]), "a step target bounds the run");
        assert!(bounded(&["--script", "i1"]), "a scripted scenario ends on its own count plus the settle");
        for unbounded in
            [["--frames", "120"].as_slice(), &["--frames", "120", "--script", "i1"], &["--level", "zaria-01"], &[]]
        {
            assert!(!bounded(unbounded), "{unbounded:?} is bounded by the window or not at all");
        }
    }

    /// And the batch itself moves the clock, not the world: the same
    /// level, walked 240 steps at the played run's catch-up bound and
    /// at the measurement batch, ends on the same step with the lion at
    /// the same place — the same proof the golden anchors make at the
    /// process boundary, held in-unit where a broken batch shows up as
    /// a red instead of a re-record. (Asked 2026-12-05, when the
    /// windowed suite turned out to be ninety per cent simulated
    /// seconds; `docs/testing-and-harness.md §The rules` states the
    /// law.)
    #[test]
    fn the_measurement_batch_moves_the_clock_and_not_the_world() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut ended: Vec<(u64, f32, f32, f32)> = Vec::new();
        for batch in [MAX_STEPS_PER_FRAME, MEASUREMENT_STEPS_PER_FRAME, 1] {
            let Ok(renderer) = pollster::block_on(Renderer::new()) else {
                return; // no adapter: offscreen tests skip, as in `belt_bundle`
            };
            let mut game = Game::empty(Args::parse_from(["ll-game", "--mute", "--steps", "240"]));
            game.app.renderer = Some(renderer);
            assert!(game.start_level(&zaria_01()), "the level stands");
            game.run = RunState::Playing;
            while game.phys_steps < 240 {
                game.physics_tick(batch as f32 * PHYS_DT, 240, batch);
            }
            let lion = game.world.lion.as_ref().expect("the level stands a lion");
            ended.push((game.phys_steps, lion.centre, lion.foot_line, lion.speed_down));
        }
        assert_eq!(ended[0], ended[1], "8 ticks a frame or 20: the same 240 steps, the same place to end them");
        assert_eq!(ended[0], ended[2], "and one tick a frame, the worst hitch, answers the same");
    }

    /// The balloons the level placed in its own water wait for the supply
    /// to be cut — the same law, the same predicate, the same release as
    /// the fish of its pool and the spider at the foot of its falls (the
    /// user, 2026-11-30: "baloon below water should appears after water
    /// dissapears same way like fishes and spider"). Two of this level's
    /// six hang there: the near edge of the lake at (990,608) and the
    /// column of its middle fall at (1270,460).
    #[test]
    fn the_balloons_under_the_lake_wait_for_the_supply_with_the_rest_of_its_water() {
        let manifest = zaria();
        // The lake and its falls, built the way `init` builds them.
        let water = manifest
            .objects
            .iter()
            .enumerate()
            .find(|(_, object)| Supply::is_water(object))
            .and_then(|(object_index, object)| {
                let sheet = manifest.sheets.iter().find(|sheet| sheet.name == object.anims[0].sheet)?;
                let frame = sheet.frames.first()?;
                Supply::from_placed(object_index, object, (frame.width, frame.height))
            })
            .expect("the level places its own supply");
        let falls = level_falls(&manifest);
        assert_eq!(falls.len(), 3, "the level's three falls are its water's heads");
        let mut hidden = Vec::new();
        let (dry, wet) = split_in_the_water(
            level_balloons(&manifest.objects),
            |balloon: &Balloon| balloon.src_index,
            &manifest.objects,
            &water,
            &falls,
            &mut hidden,
        );
        let waiting: Vec<(i32, i32)> =
            wet.iter().map(|balloon| (balloon.centre as i32, balloon.foot_line as i32)).collect();
        assert_eq!(waiting, vec![(1270, 460), (990, 608)], "in the water, they wait");
        assert_eq!(dry.len(), 4, "the four that hang in the air hang there");
        assert_eq!(hidden.len(), waiting.len(), "and the object pipeline is told to stop drawing them");
        // The supply is cut: the water lets go of what it held, in the
        // level's own order, and their placements draw again.
        let mut balloons = dry;
        let mut waiting = wet;
        lake_answers_what_it_held(&mut Vec::new(), &mut Vec::new(), &mut balloons, &mut waiting, &mut hidden);
        assert_eq!(balloons.len(), 6, "all six are hanging again");
        assert!(waiting.is_empty(), "nothing is left waiting");
        assert!(hidden.is_empty(), "and nothing is left hidden");
        assert!(balloons.windows(2).all(|pair| pair[0].src_index < pair[1].src_index), "in the level's own order");
    }

    /// The set-down's place is a place the level's ground is free to stand a
    /// body on — asked once, of every place the reading reaches for. Built
    /// from RAN.01's own records: its `ran.blk` plate at x=14 450…14 950
    /// y=339 and the two barrier rows standing on it, `14500,280,100` (the
    /// volcano's face) and `14742,280,100` (the rock its bird sits on), and
    /// the crown the level stood at x=14 520 (the forty-third word,
    /// 2026-12-09: "also lion should be limited to that path on ground").
    #[test]
    fn a_body_is_never_set_down_inside_the_levels_own_face() {
        let point = |across: i32, line: i32| ll_cook::manifest::PointI32 { left: across, top: line };
        let mut arena = Terrain::from_polylines(&[vec![point(14_450, 339), point(14_950, 339)]], 400.0);
        arena.add_walls(&[
            crate::terrain::Wall { face: 14_500.0, top: 280.0, bottom: 380.0 },
            crate::terrain::Wall { face: 14_742.0, top: 280.0, bottom: 380.0 },
        ]);
        let bird = 14_800.0;
        let free = |asked| a_place_the_ground_is_free_to_stand_at(&arena, asked, 339.0, bird);
        // The plate's own beginning: its west end with a body's half stands
        // inside the volcano's face, so the first free place is asked for —
        // x=14 532, which is that walk's west end as well.
        assert_eq!(free(14_482.0), 14_532.0, "the volcano's face with a body's half");
        // The crown's exact column, 20 px east of that same face: a standing
        // body reaches 32 px each side of its anchor, so the crown is met at
        // the first place its own face leaves free, 12 px along the ground.
        assert_eq!(free(14_520.0), 14_532.0, "the crown is met where the level's ground is free");
        // A place no face touches answers itself — the middle of the arena is
        // walkable ground, and the rule does not move a body that is clear.
        assert_eq!(free(14_600.0), 14_600.0, "free ground answers itself");
        // The rock's face stops a body the same way from the east side…
        assert_eq!(free(14_720.0), 14_774.0, "and the rock's face leaves the same place free");
        // …and the bird is the limit: asked never past him, a place by the
        // rock is left exactly where it was rather than set down past him.
        assert_eq!(
            a_place_the_ground_is_free_to_stand_at(&arena, 14_720.0, 339.0, 14_742.0),
            14_720.0,
            "never past the bird the arena belongs to"
        );
    }

    /// THE ARENA OF THE LEVEL'S OWN BIRD HOLDS WHILE HE IS IN THE AIR
    /// (the user, 2026-12-10, at the volcano stage, a third word on its
    /// keys: "jumping, and looking up still works during boss fight").
    /// Measured that day at the shipped level: seconds into his 30 s stage
    /// his own take-off rows carry him above the reach his ground is asked
    /// at, and the whole arena went quiet — 1 902 of 3 000 steps of the
    /// on-foot scenario at his own plate ran with no arena told at all,
    /// and 580 of those frames showed the lion's hop or look on that
    /// plate. The plate is the ground under HIS POST — the same ask this
    /// function made while he sat there, made at that same place — and the
    /// record's post is his stage (`sit_his_stone`); a stage does not end
    /// because the bird left the ground it names.
    #[test]
    fn the_arena_of_the_levels_own_bird_holds_while_he_is_in_the_air() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
        let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
        let (world_width, world_height) =
            (manifest.level.world_size.width as f32, manifest.level.world_size.height as f32);
        let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
        let props = Tunables::default();

        // RAN.01's own bird, built as the level builds him, and told his
        // stage bounds as the load tells them: the two faces its records
        // stand on that ground (`world::level_records`, the forty-third
        // word's reading).
        let object =
            manifest.objects.iter().find(|object| object.kind == "SEP_RAN").expect("RAN.01 places its own bird");
        let index = manifest.objects.iter().position(|other| std::ptr::eq(other, object)).expect("the level placed it");
        let run_index = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run_index].sheet).expect("its art is baked");
        let rest = &sheet.frames[crate::creatures::rest_frame(object)];
        let air = crate::level_build::the_air_the_level_authors(&manifest);
        let mut bird = Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), props, air, None)
            .expect("the bird is an actor");
        bird.tell_of_his_stage_ground((14_500.0, 339.0, 14_742.0));
        assert!(bird.start_his_fight(), "the engine opens his stage the way the ride's landing word does");

        // The lion stands on the plate itself first, as the level's ride
        // sets him down there — he is the body the bird's machine answers.
        let mut lion = Lion::new(14_700.0, 339.0, props);
        for _ in 0..10 {
            lion.step(&StepInput::default(), &terrain, world_width);
        }

        // His own machine walks — the take-off, then the circle, one body
        // let go per state — for six seconds. Then ask the thing that used
        // to end the stage: is his ground still findable at him? It is not,
        // and that must not be the end of the arena.
        let lion_at = (14_700.0, 339.0);
        let steps = |seconds: f32| (f64::from(seconds) / f64::from(PHYS_DT)).round() as u64;
        let mut creatures = vec![bird];
        for tick in 0..steps(6.0) {
            if tick % steps(props.boss_bomb_seconds) == 0 {
                creatures[0].fight_signal("K_GEN2");
            }
            creatures[0].step(PHYS_DT, &terrain, lion_at, lion_stance(&lion), world_height);
        }
        assert!(creatures[0].fighting(), "his stage still runs");
        assert!(
            creatures[0].foot_line + creatures[0].surface_search_reach() < 339.0,
            "he stands past the reach the plate used to be found at: feet={:.0}, reach={:.0}",
            creatures[0].foot_line,
            creatures[0].surface_search_reach()
        );

        // He was on his plate the whole while, and still is.
        assert!(lion.grounded(), "he stands on his plate");

        // The arena is asked, and it answers: the stage still holds the
        // keys of the foot-fight — `stands_on_the_levels_arena` is the one
        // condition the hop and the look refuse on (`step_jump`, `step_
        // climb`). Before this reading, the same ask returned no plate at
        // all from the second his bird rose, and both refusals lapsed.
        answer_the_ground_the_levels_bird_waits_on(&mut lion, &mut creatures, &terrain, &manifest.objects, props);
        assert!(
            lion.stands_on_the_levels_arena(),
            "the bird's own machine has him in the air and the lion on the plate is no longer in his own arena: \
             bird feet={:.0}, lion=({:.0},{:.0})",
            creatures[0].foot_line,
            lion.centre,
            lion.foot_line
        );
    }
}
