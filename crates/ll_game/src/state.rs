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

use crate::films;
use crate::inputs::Script;
use crate::menu;
use crate::world::World;
use crate::App;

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
    /// Recorded ONCE by `main`, before anything can move: this launch
    /// is the game starting itself — no level named, no scenario
    /// measured, no picture asked for. That is what opens with the
    /// frame (docs/roadmap/v0.2.md's chain: start → intro screens →
    /// menu → level); every other launch keeps the chain it always
    /// had, which is why a run through `Game::empty` (the tests) says no.
    pub(crate) framed_start: bool,
}

/// The green title card in view: the cooked still as one texture,
/// its authored size (the original's 320×200 — the shape the card
/// keeps in any window), and the seconds it has held. A still has
/// no audio to end it, so the card's beat is this engine's, and
/// any key cuts it short like every authored cut does.
/// The menu in view: the entries the catalog lists (implemented =
/// listed), each with its OWN picture uploaded where it carries one
/// (`None` rows draw the game's black screen — index 0 of a card,
/// the screen black itself), the cursor, and the seconds it has
/// held: a still frame's only clock is the wall's, the same a title
/// card keeps.
pub(crate) struct MenuFrame {
    pub(crate) entries: Vec<menu::Entry>,
    pub(crate) cards: Vec<Option<(TexId, u32, u32)>>,
    pub(crate) cursor: usize,
    pub(crate) held: f32,
}

pub(crate) struct TitleShow {
    pub(crate) tex: TexId,
    pub(crate) w: u32,
    pub(crate) h: u32,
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
    /// (`menu::chain`) and `film` the one in view, if any. Any fresh
    /// key takes down the screen it stands on — the skip-on-key law
    /// of every authored cut, the title card's exactly (no
    /// seen-first beat: these open the game, they do not follow a
    /// fight). When the queue runs out the menu takes the window.
    BootScreens {
        queue: Vec<std::path::PathBuf>,
        film: Option<films::FilmPlayer>,
    },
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
    /// A spent life's deflation holds the world: the fixed step runs
    /// only its countdown, and any fresh key is the state's own
    /// named way out (`A_DEAD(33)=|K_ANY`).
    Deflating,
    /// The level is ending in its OWN two parts: the departure inside
    /// the world (`asked` false, `film` None), then — asked once,
    /// the tick its rows run out — the level's ending film standing
    /// in front of the window (`film` Some). Nothing is let go until
    /// both are down.
    LevelEnd { asked: bool, film: Option<films::FilmPlayer> },
    /// The ending has fully played (or the run was a measurement and
    /// never framed one): the window may go.
    Ended,
}
