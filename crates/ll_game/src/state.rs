//! The state of a run, as data: what a run IS while it plays.
//! `Game` is the run itself — the window side, the level, the held
//! keys and one-shot latches, the loop's clocks, and where the run
//! stands through `RunState`; `MenuFrame` and `TitleShow` are the
//! picture and the clock of the two states that own the window
//! between levels. This module decides only what the window belongs
//! to and what a key means; it owns no clock — a deflation's and a
//! departure's rows stay the lion's own, and `sync_run_state` derives
//! the mirror states from them (the law of the state table is told
//! in `RunState`'s own comment and `docs/gameplay-mechanics.md`).
//! The frame loop that dispatches on this table stays at the engine
//! root: its order is its law, and that keeping is the root's own,
//! not a move still waiting.
//! (This block was the state middle of the binary root until 2026-12-01.)

use std::time::Instant;

use ll_render::TexId;

use crate::App;
use crate::films;
use crate::inputs::Script;
use crate::menu;
use crate::world::World;

/// The run: the window side (`app`), the level it plays (`world`),
/// and the state of the run itself (`run`) — the player's held keys
/// and pending presses, the loop's clocks, the music intentions, and
/// where the run stands: title card, level, ending, through
/// [`RunState`]. `frame` and `on_key` dispatch on that state.
pub(crate) struct Game {
    pub(crate) app: App,
    pub(crate) world: World,
    /// Whether the player wants the level's tune (the `M` key). An
    /// intention, not a world state: a level with no module or a run
    /// with `--mute` simply never starts anything, and the key still
    /// records what the player wants for the levels that can.
    pub(crate) music_on: bool,
    /// Whether the gamepad is heard at all — the OPCJE screen's
    /// `JOYSTICK` row, the original's own fourth switch (asked
    /// 2026-12-02: "options not looks like orginal game options"). An
    /// intention like `music_on`, never a world state: it decides only
    /// whether the pads' events reach the same verbs the keys drive.
    pub(crate) joystick_on: bool,
    /// The two volume LEVELS the OPCJE screen's bars stand at, in
    /// `menu::SLIDER_STEPS` steps — the original form's own two sliders
    /// (asked 2026-12-02: "audio isnt on/off there are sliders to change
    /// volume"). Intentions like `music_on`, never world state: the
    /// mixer turns them into gains (`sound::Sound::set_gains`) and a
    /// level that names no tune or a run with nothing to hear simply
    /// never starts a voice.
    pub(crate) music_volume: u32,
    pub(crate) effects_volume: u32,
    /// The pads' ear: opened with the window, and heard only while
    /// `joystick_on` stands. `None` when the machine gives the game no
    /// pad device at all — the keyboard answers everything either way.
    pub(crate) pads: Option<gilrs::Gilrs>,
    /// Which of the four directions the left stick holds right now, in
    /// the order `pad_bit` names. A stick is a STATE, not a press: the
    /// held directions are what turn its value changes into the same
    /// down/up edges the keys carry.
    pub(crate) pad_held: [bool; 4],
    /// Whether the deflation's OWN tune is on the speakers. A world
    /// state, not an intention like `music_on`: it is the edge between
    /// one frame of a deflation and the next that starts and stops that
    /// tune, and remembering the edge is what makes it exactly one ask
    /// (see [`sound::Sound::play_death_music`]).
    pub(crate) death_music: bool,
    pub(crate) left_held: bool,
    pub(crate) up_held: bool,
    pub(crate) down_held: bool,
    pub(crate) right_held: bool,
    pub(crate) jump_held: bool,
    /// X key currently down (the fight chain reads it, see
    /// `StepInput::use_held`).
    pub(crate) use_held: bool,
    pub(crate) jump_latch: bool,
    /// Tab press awaiting the next physics tick (equipment cycle).
    pub(crate) equip_latch: bool,
    /// X press awaiting the next physics tick (use the held tool).
    pub(crate) use_latch: bool,
    /// T press awaiting the next physics tick (let go with the fruit).
    pub(crate) throw_latch: bool,
    pub(crate) phys_acc: f32,
    pub(crate) phys_steps: u64,
    pub(crate) last: Instant,
    pub(crate) frame_count: u64,
    /// Parsed `--script` scenario, when given.
    pub(crate) script: Option<Script>,
    /// Where the run itself stands — the one answer `frame` and `on_key`
    /// dispatch from, replacing the `title`/`film`/`run_ended` Options and the
    /// `win_film` flag (docs/archive/REFACTOR-PLAN.md P3); `RunState::Menu`
    /// (P5) is the state a framed launch stands on before and between levels.
    pub(crate) run: RunState,
    /// How far this run has come — which levels it started, which it
    /// finished, and what each ending left (`menu::Progress`, the map's
    /// memory: written at the edges `start_level` and `level_chain_on`,
    /// and — for a launch that opens with the frame — written down to
    /// `config::DEFAULT_SAVE` so the next process stands where this one
    /// left off). No measurement ever reads or writes it; it is why the
    /// map can name its arrows, unlock them, and carry lives into the
    /// chapter after a finished one.
    pub(crate) progress: menu::Progress,
    /// The mixer the boot chain stands on: a boot movie's sound is
    /// inside its own `.IS` (the `ESC` regions' PCM), and it speaks
    /// through this (`sound::Sound::open_screen`, `play_film`). It is
    /// set down when the menu takes the window — the next mixer to be
    /// asked is a level's. Quiet until a launch starts the chain.
    pub(crate) boot_sound: crate::sound::Sound,
    /// Recorded ONCE by `main`, before anything can move: this launch
    /// is the game starting itself — no level named, no scenario
    /// measured, no picture asked for. That is what opens with the
    /// frame (docs/roadmap/v0.2.md's chain: start → intro screens →
    /// menu → level); every other launch keeps the chain it always
    /// had, which is why a run through `Game::empty` (the tests) says no.
    pub(crate) framed_start: bool,
}

/// The menu in view: the entries the catalog lists (implemented =
/// listed — the arrows ARE that list, standing or not per
/// [`menu::Progress`]), where the cursor stands (an index into the
/// standing arrows, or into the corner words while `corners` says the
/// keys walk those), and the seconds it has held: a still frame's
/// only clock is the wall's, the same a title card keeps. The
/// pictures it draws are the window side's — [`MenuPaint`], uploaded
/// once and kept like the shared textures.
/// What the OPCJE screen stands on: one field per row of
/// `menu::OPTION_ITEMS`, in that order, whatever kind of answer the row
/// shows. One type for the whole screen means its drawing, its ask and
/// its `ANULUJ` word all read the same thing — a screen can never show
/// a state it would not put back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Options {
    /// Row 1, `TRUDN.SEQ`: hard (false) or easy (true).
    pub(crate) difficulty: bool,
    /// Row 2, the form's first bar: the level's tune, at a level.
    pub(crate) music: u32,
    /// Row 3, the form's second bar: the level's sound, at a level.
    pub(crate) effects: u32,
    /// Row 4, `TAKNIE.SEQ`: whether the pads are heard.
    pub(crate) joystick: bool,
    /// Row 5, the engine's own row: every chapter stands this run.
    pub(crate) all_levels: bool,
}

/// The state of one row of the OPCJE screen: a switch with two words,
/// or a slider with levels. Same type for the drawing, the ask and the
/// `ANULUJ` word, so a row cannot be shown one way and put back another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OptionValue {
    Bool(bool),
    Level(u32),
}

impl OptionValue {
    /// The value this row's ask would take — what the row shows while
    /// the ask stands on it, so the ask reads before it is taken. A
    /// switch flips; a slider steps up and comes back to silence after
    /// its top step, which is the only order a row with one key has.
    #[must_use]
    pub(crate) fn asked(self) -> Self {
        match self {
            Self::Bool(on) => Self::Bool(!on),
            Self::Level(step) => Self::Level((step + 1) % (menu::SLIDER_STEPS + 1)),
        }
    }

    /// Does this value mean "on" — the state the sheet's words and the
    /// form's bars both read from.
    #[must_use]
    pub(crate) fn is_on(self) -> bool {
        match self {
            Self::Bool(on) => on,
            Self::Level(step) => step > 0,
        }
    }
}

impl Options {
    /// One row's state, by its index in `menu::OPTION_ITEMS`.
    #[must_use]
    pub(crate) fn value(&self, row: usize) -> OptionValue {
        match row {
            0 => OptionValue::Bool(self.difficulty),
            1 => OptionValue::Level(self.music),
            2 => OptionValue::Level(self.effects),
            3 => OptionValue::Bool(self.joystick),
            _ => OptionValue::Bool(self.all_levels),
        }
    }

    /// …and putting one row's state down.
    pub(crate) fn set(&mut self, row: usize, value: OptionValue) {
        match row {
            0 => self.difficulty = matches!(value, OptionValue::Bool(true)),
            1 => {
                if let OptionValue::Level(step) = value {
                    self.music = step;
                }
            }
            2 => {
                if let OptionValue::Level(step) = value {
                    self.effects = step;
                }
            }
            3 => self.joystick = matches!(value, OptionValue::Bool(true)),
            _ => self.all_levels = matches!(value, OptionValue::Bool(true)),
        }
    }
}

pub(crate) struct MenuFrame {
    pub(crate) entries: Vec<menu::Entry>,
    pub(crate) cursor: usize,
    pub(crate) corners: bool,
    pub(crate) held: f32,
    /// Where the mouse pointer stands, in the menu's own 320×200 space
    /// (`None` until the mouse first moves into the window). `frame_menu`
    /// draws the map's `MOUSE.SEQ` pointer here and reads it for the
    /// pointer's ask; the keyboard never sets it.
    pub(crate) pointer: Option<[f32; 2]>,
    /// The ask the pointer currently HOLDS — an arrow index, or a corner
    /// index while the pointer is over a corner word. Kept so the chosen
    /// arrow can hold its emphasized frames while it is held, and so a
    /// click answers exactly what the pointer stands on.
    pub(crate) held_ask: Option<menu::Ask>,
    /// Whether anything has ASKED this map yet — a key, a hover, a
    /// click. A resting map draws as the original's own recording does
    /// (docs/architecture.md §Game flow): arrows red, names shown,
    /// nothing pressed; the chosen arrow shows its pressed pose only
    /// once the run is actually steering it (asked 2026-12-02: hover
    /// on the START arrow must press it — a press standing lit from
    /// the first frame is no state change to see).
    pub(crate) asked: bool,
    /// The screen a corner stands over the map: `OPCJE`/`AUTORZY`
    /// open theirs (asked 2026-12-02: "add rest of positions in
    /// options autors and options"). While it stands the map's keys
    /// and pointer read the SCREEN — its rows, its switches — and the
    /// corner's own word or Escape puts the map back. The run's
    /// memory (`Progress`) is kept untouched behind a screen.
    pub(crate) screen: Option<menu::Screen>,
    /// What the switches stood at when the screen opened — the answer of
    /// the form's own `ANULUJ` word, which puts back what the screen
    /// changed before it puts the map back (asked 2026-12-02: "options
    /// not looks like orginal game options"; the original's screen
    /// carries both words, and they are two different answers).
    pub(crate) screen_was: Option<Options>,
}

/// One picture uploaded for the map: its texture, its size, and the
/// anchor point its record registered it by (`menu::Composed::anchor`
/// — 0,0 for anything the letter sheet drew), so the map places it
/// exactly where the records would have placed it.
pub(crate) struct Paint {
    pub(crate) tex: TexId,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) anchor: [i32; 2],
}

/// One corner word: the plain variant, the emphasized one the records
/// carry for the selection, and — because the map names its corners even
/// with no records — a sheet-drawn label of the same word, which stands
/// where the record art does not.
pub(crate) struct WordPaint {
    pub(crate) plain: Option<Paint>,
    pub(crate) emphasis: Option<Paint>,
    pub(crate) label: Paint,
}

/// One chapter arrow as uploaded: the standing red arrow, the START
/// pose, the level's own cursive name, and — where the chapter's
/// record is not — a sheet label of its catalog name to stand in for
/// the whole thing. A chapter the records do not carry and the catalog
/// does not list has no name to draw, so the label is `None` and the
/// chapter simply draws nothing. The record's second pose is NOT
/// uploaded: it answers a held arrow by REPAINING it in greys — a
/// colour change — and a pressed arrow changes no colour
/// (asked 2026-12-02: "hold on arrow shouldnt change color, should
/// give pressed effect"; the press is the shift in
/// [`Game::arrow_base`]). Every real part keeps its record anchor, so
/// all of a chapter's frames land as one picture.
pub(crate) struct ArrowPaint {
    pub(crate) pose: Option<Paint>,
    pub(crate) start: Option<Paint>,
    pub(crate) name: Option<Paint>,
    pub(crate) label: Option<Paint>,
}

/// The map's uploaded pictures: the island ground, one word per corner,
/// one chapter arrow per chapter the map HAS (every chapter the records
/// carry, and the catalog's count too — `menu::read_art`), the
/// invitation word, the mouse pointer, and the corner screens' parts.
/// `back` and the real arrow frames are absent where the container was
/// not; the words, names and pointer fall back to labels drawn from the
/// sheet, so the layout stands regardless (see `menu` and
/// `screens::paint_menu`).
pub(crate) struct MenuPaint {
    pub(crate) back: Option<(TexId, u32, u32)>,
    pub(crate) words: Vec<WordPaint>,
    pub(crate) arrows: Vec<ArrowPaint>,
    pub(crate) invitation: Option<Paint>,
    pub(crate) pointer: Option<Paint>,
    pub(crate) screen: ScreenPaint,
}

/// The corner screens' parts: the block's own `OPTIONS.PCX` plate
/// (`None` where the record is not — the screen then stands on the
/// plain ground, like every other missing art costs only its art),
/// one label per option row, the two state words, the credits lines,
/// and the back row every screen ends with.
pub(crate) struct ScreenPaint {
    pub(crate) plate: Option<(TexId, u32, u32)>,
    /// `OPCJEBK.SEQ` — the form's own panel of lettering, standing at
    /// its record's place; `None` where the record is not, and then the
    /// sheet spells the labels at `menu::OPTION_ROWS` instead.
    pub(crate) form: Option<Paint>,
    pub(crate) options: Vec<Paint>,
    /// The authored label for the row no record spells (the screens
    /// bundle's `authored/`),
    /// standing at the label column's edge, `menu::OPTION_LABEL_EDGE` —
    /// where the sheet's word would NOT be, for the form right-aligns
    /// its labels and the authored one follows it.
    pub(crate) option_labels: Vec<Option<Paint>>,
    pub(crate) on: Paint,
    pub(crate) off: Paint,
    /// The value words by KIND, as the records carry them, and the two
    /// bottom words (OK keeps the screen's settings, ANULUJ puts back
    /// what they were).
    pub(crate) difficulty: ValuePaint,
    pub(crate) yes_no: ValuePaint,
    pub(crate) ok: Option<Paint>,
    pub(crate) ok_em: Option<Paint>,
    pub(crate) cancel: Option<Paint>,
    pub(crate) cancel_em: Option<Paint>,
    /// The sheet's words for the two bottom rows, standing only where
    /// their records do not.
    pub(crate) ok_word: Paint,
    pub(crate) cancel_word: Paint,
    /// The form's own slider bars, copied out of the form record: the
    /// bar as the record drew it, and the same bar with its body in the
    /// record's own dark green — the empty part of the groove. Every
    /// colour is the record's; the engine decides only where the bright
    /// part stops (`menu::slider_fill`). `None` where the form is not.
    pub(crate) bar_full: Option<Paint>,
    pub(crate) bar_empty: Option<Paint>,
    /// The record's own knob for those bars, plain and emphasized —
    /// stood at the filled edge of a row's bar.
    pub(crate) knob: Option<Paint>,
    pub(crate) knob_em: Option<Paint>,
    pub(crate) credits: Vec<Paint>,
}

/// One value word in its two states' art: a row asks which of these it
/// shows by what its switch IS (`menu::ValueArt`).
pub(crate) struct ValuePaint {
    pub(crate) off: Option<Paint>,
    pub(crate) off_em: Option<Paint>,
    pub(crate) on: Option<Paint>,
    pub(crate) on_em: Option<Paint>,
}

impl ValuePaint {
    /// Stands a point on this word, drawn centred on the row's `spot` —
    /// the value column is a row's most obvious ask, so the pointer
    /// reading a screen answers the row its value stands in.
    pub(crate) fn over(&self, pointer: [f32; 2], spot: [i32; 2]) -> bool {
        [self.off.as_ref(), self.off_em.as_ref(), self.on.as_ref(), self.on_em.as_ref()]
            .into_iter()
            .flatten()
            .any(|picture| crate::screens::inside(crate::screens::word_rect(picture, spot), pointer))
    }
}

pub(crate) struct TitleShow {
    pub(crate) tex: TexId,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) held: f32,
}

/// Where the run stands — the state table `frame` and `on_key` dispatch from
/// (docs/archive/REFACTOR-PLAN.md P3). A state here decides only what the
/// window belongs to and what a key means. It never owns a clock: a deflation's
/// and a departure's rows are the lion's own state, exactly as the engine's law
/// has always had them, and the `Deflating` and `LevelEnd` arms are a mirror
/// derived from that fact — `sync_run_state` derives it at the top of every
/// frame and key, so asking the state and asking the lion answer the same. The
/// combinations the old Option flags could not reach (a deflation under a title
/// card or a film, a film before the departure) stay unreachable: one state at
/// a time IS what they now say.
pub(crate) enum RunState {
    /// No window, no level: the shape `Game::empty` stands on until
    /// `resumed` runs `init`. `frame` and `on_key` do nothing here
    /// that a worldless run could notice.
    Boot,
    /// The GAME's own boot screens stand in front of the window,
    /// before the first level: `queue` is what remains of the chain
    /// (`menu::chain`) and `film` the one in view, if any. Only the
    /// three asking words take a screen down — Space, Enter, Escape,
    /// per `keymap::ends_film` (asked 2026-12-02: "movies should stop
    /// esc, space or enter, rest of keys not") — and F11 still shapes
    /// the window; every other key plays past. No seen-first beat:
    /// these open the game, they do not follow a fight. When the queue
    /// runs out the menu takes the window.
    BootScreens { queue: Vec<std::path::PathBuf>, film: Option<films::FilmPlayer> },
    /// The menu owns the window, before the first level and between
    /// them (see [`MenuFrame`] and the `menu` module): the list is
    /// the catalog, and keys mean the selection, not the world.
    Menu(MenuFrame),
    /// The level's green title card in front of the window (see
    /// `show_title` and [`TitleShow`]): the simulation waits and the
    /// card is the whole frame. A still has no audio to end it, so
    /// its beat — or any key — is all that says when it is read.
    TitleCard(TitleShow),
    /// The level owns the window: keys mean the world.
    Playing,
    /// One of the LEVEL's own screens stands in front of its window —
    /// the pause plate, the back-to-menu ask, the help board, all read
    /// from that bundle's `manifest.screens` (see the `level_screens`
    /// module, asked 2026-12-03). The level waits: no fixed-step tick
    /// runs while this stands — while its tune plays on, the screen
    /// borrowing the window and not the mixer. The records' own keys
    /// answer it, and no other key does; these screens stand only
    /// over a level at its controls, never over a title, a cut or a
    /// film (asked the same day: "that functionality should … only
    /// during play level, not when movies/animation are playing or
    /// title is showing").
    LevelScreen(Box<crate::level_screens::ScreenShow>),
    /// A spent life's deflation holds the world: the fixed step runs
    /// only its countdown, and any fresh key is the state's own
    /// named way out (`A_DEAD(33)=|K_ANY`).
    Deflating,
    /// The level is ending, by either of its two doors: a departing
    /// lion (the departure inside the world, `asked` false, `film`
    /// None, then — asked once, the tick its rows run out — the
    /// level's ending film standing in front of the window, `film`
    /// Some), or the level's own word `GEN AC_XCHG_LEVEL` written on
    /// a beaten animal's death rows (ZARIA.02), which opens the same
    /// state with no departure at all. Nothing is let go until what
    /// the level asked for is down.
    LevelEnd { asked: bool, film: Option<films::FilmPlayer> },
    /// The ending has fully played (or the run was a measurement and
    /// never framed one): the window may go.
    Ended,
}
