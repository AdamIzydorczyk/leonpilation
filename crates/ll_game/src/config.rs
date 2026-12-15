//! The launch configuration as data (docs/archive/REFACTOR-PLAN.md P4 task 2).
//! Every knob a run starts with resolves in ONE place, in ONE order: the code's
//! default first, then the `--config` file, then the command line — a flag
//! always wins, and a key nobody names keeps its default. The key map's own
//! vocabulary (what an action is called, what a key name parses to) is
//! `keymap`'s; the FILE lives here.
//!
//! The launch surface itself lives here too: `Args`, the truth of every
//! flag of `ll-game`, with its value parsers and the spawn choice
//! (`spawn_point`). What the flags mean for a run is the CLI reference
//! in `docs/testing-and-harness.md`; this is the code they land in.
//! (This block was the head of the binary root until 2026-12-01.)
//!
//! The game's properties (the feel constants and their kind) join
//! the same order one layer further: code default < the global
//! properties file (`config/game.ron`) < the per-level section of
//! `config/levels.ron` < the command line (`--tune`) — the table,
//! the files' shape and the reversal of the older "law, not config"
//! rule are `tunables`' and the dated JOURNAL entry of 2026-12-02.
//! What stays out on purpose: per-level LAW (a level's water speed,
//! its death line) is the level's own `manifest.ron` section, not a
//! properties file — a level runs the same for every player who
//! asks for it, and the cooked bundle is the one authored source
//! for those numbers.

use std::collections::BTreeMap;
use std::path::PathBuf;

use clap::Parser;
use winit::keyboard::KeyCode;

use crate::assets::LevelAssets;
use crate::items::ItemKind;
use crate::keymap::{self, KeyAction};
use crate::powerups::Effect;
use crate::sound;
use crate::tunables::{self, PropValue, Tunables};

#[derive(Clone, Parser)]
#[command(name = "ll-game", version, about = "Lew Leon engine")]
pub struct Args {
    /// Print all registered levels (slug, title, bundle path) and exit.
    #[arg(long, help_heading = "Level & Assets")]
    pub(crate) list_levels: bool,
    /// Print all tunable property names and types (`--tune NAME=VALUE`) and exit.
    #[arg(long, help_heading = "Level & Assets")]
    pub(crate) list_tunables: bool,
    /// Load a cooked level bundle directory directly (overrides `--level`).
    #[arg(long, value_name = "DIR", help_heading = "Level & Assets")]
    pub(crate) assets: Option<PathBuf>,
    /// Select a registered level by catalog slug (`--list-levels` shows valid slugs).
    #[arg(long, value_name = "SLUG", help_heading = "Level & Assets")]
    pub(crate) level: Option<String>,
    /// Resolved catalog slug stamped at launch or level transition (`None` for raw `--assets`).
    #[arg(skip)]
    pub(crate) slug: Option<String>,
    /// Fallback raw original data directory for boot screens when `--screens` is absent.
    #[arg(long, value_name = "DIR", default_value = "data", hide = true)]
    pub(crate) data: PathBuf,
    /// Cooked screens bundle directory (boot films, map art, credits).
    #[arg(long, value_name = "DIR", default_value = "assets_cooked/screens", hide = true)]
    pub(crate) screens: PathBuf,
    /// Save file path for campaign progress (defaults to `saves/progress.ron`).
    #[arg(long, value_name = "PATH", help_heading = "Level & Assets")]
    pub(crate) save: Option<PathBuf>,
    /// Temporarily unlock every catalog chapter on the world map without mutating the save file.
    #[arg(long, help_heading = "Level & Assets")]
    pub(crate) unlock_all: bool,

    /// Launch configuration / key-map file (RON).
    #[arg(long, value_name = "PATH", help_heading = "Display & Audio")]
    pub(crate) config: Option<PathBuf>,
    /// Initial zoom in screen pixels per world pixel (must be > 0; default 2.0).
    #[arg(long, value_name = "FACTOR", value_parser = parse_positive_f32, help_heading = "Display & Audio")]
    pub(crate) zoom: Option<f32>,
    /// Frame the entire level at once inside the 16:9 viewport (disables zoom keys).
    #[arg(long, help_heading = "Display & Audio")]
    pub(crate) world_view: bool,
    /// Window size as `W,H` or `WxH` (minimum 64x64; default 1280x720).
    #[arg(long, value_name = "WxH", value_parser = parse_wh, help_heading = "Display & Audio")]
    pub(crate) window: Option<(u32, u32)>,
    /// Disable audio output.
    #[arg(long, help_heading = "Display & Audio")]
    pub(crate) mute: bool,

    /// Show the collision ground polyline overlay (`G` toggles live).
    #[arg(long, alias = "show-ground", help_heading = "Debug & Overlays")]
    pub(crate) ground: bool,
    /// Show debug wireframe hitboxes (lion, creatures, regions, walls, ceilings).
    #[arg(long, alias = "show-hitboxes", help_heading = "Debug & Overlays")]
    pub(crate) hitboxes: bool,
    /// Hide background parallax planes and decorative backdrop (`B` toggles live).
    #[arg(long, aliases = ["hide-bg", "no-backdrop"], help_heading = "Debug & Overlays")]
    pub(crate) no_bg: bool,
    /// Hide foreground parallax planes painted in front of actors (e.g. near coral).
    #[arg(long, alias = "hide-fg", help_heading = "Debug & Overlays")]
    pub(crate) no_fg: bool,
    /// Hide the HUD belt overlay (energy head, lives, item slot).
    #[arg(long, alias = "hide-hud", help_heading = "Debug & Overlays")]
    pub(crate) no_hud: bool,
    /// Hide decorative scenery objects while keeping background planes visible.
    #[arg(long, alias = "hide-decor", help_heading = "Debug & Overlays")]
    pub(crate) no_decor: bool,
    /// Spawn no creatures/enemies in the level (for route and gadget debugging).
    #[arg(long, alias = "no-enemies", help_heading = "Debug & Overlays")]
    pub(crate) no_creatures: bool,
    /// Disable environmental hazards (volcanoes, lava, lightning, anchors, ceiling drips).
    #[arg(long, help_heading = "Debug & Overlays")]
    pub(crate) no_hazards: bool,
    /// Make the lion immune to damage and life loss (respawns at checkpoint on pit fall).
    #[arg(long, alias = "invincible", help_heading = "Debug & Overlays")]
    pub(crate) god: bool,
    /// Playback speed multiplier for windowed inspection (e.g. `0.25` slow-mo, `2.0` fast-forward).
    #[arg(long, value_name = "FACTOR", default_value_t = 1.0, value_parser = parse_positive_f32, help_heading = "Debug & Overlays")]
    pub(crate) time_scale: f32,
    /// Debug: synthesize walking right (no keyboard needed).
    #[arg(long, hide = true)]
    pub(crate) auto_walk: bool,

    /// Run fixed-timestep 120 Hz simulation headlessly without GPU/window/audio.
    #[arg(long, conflicts_with = "shot", help_heading = "Simulation & Harness")]
    pub(crate) headless: bool,
    /// With `--headless`: log lion telemetry every N physics steps.
    #[arg(long, value_name = "STEPS", value_parser = parse_positive_u64, help_heading = "Simulation & Harness")]
    pub(crate) trace_every: Option<u64>,
    /// Exit after this many rendered frames.
    #[arg(long, value_name = "N", help_heading = "Simulation & Harness")]
    pub(crate) frames: Option<u64>,
    /// Exit after exactly this many 120 Hz physics steps (deterministic bound).
    #[arg(long, value_name = "N", help_heading = "Simulation & Harness")]
    pub(crate) steps: Option<u64>,
    /// Scripted input DSL (`w`/`a`/`i`/`j`/`u`/`d`/`f`/`e` with durations, comma-separated).
    #[arg(long, value_name = "DSL", help_heading = "Simulation & Harness")]
    pub(crate) script: Option<String>,
    /// Render one full-world PNG screenshot to PATH and exit.
    #[arg(long, value_name = "PATH", help_heading = "Simulation & Harness")]
    pub(crate) shot: Option<PathBuf>,
    /// With `--shot`: pre-simulate this many seconds before capturing (default 0.0).
    #[arg(long, value_name = "SECS", default_value_t = 0.0, value_parser = parse_non_negative_f32, help_heading = "Simulation & Harness")]
    pub(crate) sim: f32,
    /// Deterministic RNG seed for question-mark boxes and storm timing.
    #[arg(long, value_name = "SEED", help_heading = "Simulation & Harness")]
    pub(crate) seed: Option<u64>,
    /// Show the opening title film even during `--script`/`--steps` runs.
    #[arg(long, hide = true)]
    pub(crate) films_always: bool,

    /// Override lion spawn position on foot (`X,Y` in world pixels).
    #[arg(long, value_name = "X,Y", value_parser = parse_xy, help_heading = "Scenario & Spawn Overrides")]
    pub(crate) spawn: Option<(i32, i32)>,
    /// Start aboard the balloon at world position `X,Y` (mutually exclusive with `--spawn`).
    #[arg(long, value_name = "X,Y", value_parser = parse_xy, conflicts_with = "spawn", help_heading = "Scenario & Spawn Overrides")]
    pub(crate) aboard: Option<(i32, i32)>,
    /// Start holding comma-separated items (`stick`, `pickaxe`, `machete`, `watering-can`, `packa`, `coconut`, `reins`).
    #[arg(long, value_name = "ITEMS", value_parser = parse_item, value_delimiter = ',', help_heading = "Scenario & Spawn Overrides")]
    pub(crate) give: Vec<ItemKind>,
    /// Force question-mark boxes to grant a specific effect by name.
    #[arg(long, value_name = "EFFECT", value_parser = Effect::parse, help_heading = "Scenario & Spawn Overrides")]
    pub(crate) power: Option<Effect>,
    /// Start the level already under a specific power-up effect.
    #[arg(long, alias = "start-effect", value_name = "EFFECT", value_parser = Effect::parse, help_heading = "Scenario & Spawn Overrides")]
    pub(crate) under: Option<Effect>,
    /// Override starting energy (`0.0..=100.0`).
    #[arg(long, value_name = "ENERGY", value_parser = parse_energy, help_heading = "Scenario & Spawn Overrides")]
    pub(crate) energy: Option<f32>,
    /// Override starting life count.
    #[arg(long, value_name = "LIVES", help_heading = "Scenario & Spawn Overrides")]
    pub(crate) lives: Option<u32>,
    /// Override waterfall flow speed in pixels/second (must be > 0).
    #[arg(long, value_name = "PX_PER_S", value_parser = parse_positive_f32, help_heading = "Scenario & Spawn Overrides")]
    pub(crate) water_speed: Option<f32>,
    /// Start with all waterfalls closed (`--dry-falls` or `--dry-falls=false`).
    #[arg(long, num_args = 0..=1, default_missing_value = "true", help_heading = "Scenario & Spawn Overrides")]
    pub(crate) dry_falls: Option<bool>,
    /// Start with ladders and ropes already lowered (`--climbs-down` or `--climbs-down=false`).
    #[arg(long, num_args = 0..=1, default_missing_value = "true", help_heading = "Scenario & Spawn Overrides")]
    pub(crate) climbs_down: Option<bool>,
    /// Enable/disable easy mode (doubles question-mark box charges).
    #[arg(long, num_args = 0..=1, default_missing_value = "true", help_heading = "Scenario & Spawn Overrides")]
    pub(crate) easy: Option<bool>,
    /// Override one engine tunable (`NAME=VALUE`, repeatable; see `--list-tunables`).
    #[arg(long, value_name = "NAME=VALUE", help_heading = "Scenario & Spawn Overrides")]
    pub(crate) tune: Vec<String>,
}

/// `--window W,H` or `WxH` value parser.
fn parse_wh(value: &str) -> Result<(u32, u32), String> {
    let (width, height) = value
        .split_once(',')
        .or_else(|| value.split_once('x'))
        .or_else(|| value.split_once('X'))
        .ok_or_else(|| "expected W,H or WxH".to_owned())?;
    let (width, height) =
        (width.trim().parse::<u32>().map_err(|_| "bad W")?, height.trim().parse::<u32>().map_err(|_| "bad H")?);
    if width < 64 || height < 64 {
        return Err("the window is at least 64x64".to_owned());
    }
    Ok((width, height))
}

/// `--spawn X,Y` value parser.
fn parse_xy(value: &str) -> Result<(i32, i32), String> {
    let (left, top) = value.split_once(',').ok_or_else(|| "expected X,Y".to_owned())?;
    Ok((left.trim().parse().map_err(|_| "bad X")?, top.trim().parse().map_err(|_| "bad Y")?))
}

/// Positive `u64` parser (`--trace-every`).
fn parse_positive_u64(value: &str) -> Result<u64, String> {
    let parsed = value.trim().parse::<u64>().map_err(|_| format!("invalid integer '{value}'"))?;
    if parsed == 0 {
        return Err("expected a positive step count (>= 1)".to_owned());
    }
    Ok(parsed)
}

/// Positive finite `f32` parser (`--zoom`, `--water-speed`, `--time-scale`).
fn parse_positive_f32(value: &str) -> Result<f32, String> {
    let parsed = value.trim().parse::<f32>().map_err(|_| format!("invalid number '{value}'"))?;
    if !parsed.is_finite() || parsed <= 0.0 {
        return Err(format!("expected a positive number, got {value}"));
    }
    Ok(parsed)
}

/// Non-negative finite `f32` parser (`--sim`).
fn parse_non_negative_f32(value: &str) -> Result<f32, String> {
    let parsed = value.trim().parse::<f32>().map_err(|_| format!("invalid number '{value}'"))?;
    if !parsed.is_finite() || parsed < 0.0 {
        return Err(format!("expected a non-negative number, got {value}"));
    }
    Ok(parsed)
}

/// Energy range parser (`0.0..=100.0`).
fn parse_energy(value: &str) -> Result<f32, String> {
    let parsed = value.trim().parse::<f32>().map_err(|_| format!("invalid number '{value}'"))?;
    if !parsed.is_finite() || !(0.0..=100.0).contains(&parsed) {
        return Err(format!("energy must be within 0..=100, got {value}"));
    }
    Ok(parsed)
}

/// `--give` value parser: tools, projectiles, and mounts by HUD label
/// (accepting hyphenated forms such as `watering-can`).
fn parse_item(asked: &str) -> Result<ItemKind, String> {
    let items = [
        ItemKind::Machete,
        ItemKind::Packa,
        ItemKind::Pickaxe,
        ItemKind::Stick,
        ItemKind::WateringCan,
        ItemKind::Coconut,
        ItemKind::Reins,
    ];
    let normalized = asked.trim().replace('-', " ");
    items.into_iter().find(|item| item.label().eq_ignore_ascii_case(&normalized)).ok_or_else(|| {
        let valid: Vec<&str> = items.iter().map(|item| item.label()).collect();
        format!("unknown item '{asked}' (valid: {})", valid.join(", "))
    })
}

/// Where the lion starts: the spot the run named — `--spawn`, on foot,
/// or `--aboard`, in his balloon (`world::load` opens the ride there) —
/// scenario tests begin at the spot under test instead of replaying the
/// opening chain — or the authored level spawn. Both words name ONE spot:
/// a ride carries him, so the position of the run and the position of the
/// balloon are the same question, which is why the launch refuses to be
/// asked two of them.
pub(crate) fn spawn_point(args: &Args, level: &LevelAssets) -> (f32, f32) {
    args.spawn.or(args.aboard).map_or_else(
        || {
            let spawn = &level.manifest.level.spawn;
            (spawn.left as f32, spawn.top as f32)
        },
        |(left, top)| (left as f32, top as f32),
    )
}

impl Args {
    /// The bundle this run loads, always resolved by the time
    /// anything reads it: `--assets` as given, or the catalog's
    /// answer (`levels`) stamped by `run`.
    pub(crate) fn bundle(&self) -> &std::path::Path {
        self.assets.as_deref().unwrap_or_else(|| std::path::Path::new(""))
    }
}

/// What every mixed sample is multiplied by, and the concurrent
/// voice bound. A mixer with no launch input (`Mixer::new`,
/// `Audio::default`) sits at `sound`'s shipped defaults; `merge`
/// fills anything the file names over them.
#[derive(Clone, Debug, PartialEq)]
pub struct Audio {
    /// What every mixed sample is multiplied by.
    pub master: f32,
    /// Concurrent voices before the oldest gives way.
    pub voices: usize,
}

impl Default for Audio {
    fn default() -> Self {
        Self { master: sound::MASTER, voices: sound::MAX_VOICES }
    }
}

/// What a run runs by: every launch knob, already resolved through
/// the order above. Built once (`Launch::resolve`), read by the parts
/// that honour them — `App` (window, zoom), `sound` (audio), the
/// presentation (HUD scale), the flow (the beats), `on_key` (the
/// rebindings).
#[derive(Clone)]
pub struct Launch {
    /// A window of another shape than the picture's, or `None` for
    /// the default. The game's picture keeps ITS 16:9 shape either
    /// way; this only asks what panel to draw it into.
    pub window: Option<(u32, u32)>,
    /// Screen pixels per world pixel, the zoom the run starts at.
    pub zoom: f32,
    pub audio: Audio,
    /// How big the authored HUD sits in the picture (see
    /// `DEFAULT_HUD_SCALE`).
    pub hud_scale: f32,
    /// How long the level's title card stands before the level is
    /// handed the window (see `DEFAULT_TITLE_BEAT`).
    pub title_beat: f32,
    /// The least time the level's ENDING film stays up before a key
    /// may end it (see `DEFAULT_ENDING_BEAT`).
    pub ending_beat: f64,
    /// Actions whose keys the file named, ready for `KeyMap::rebind`.
    pub rebindings: BTreeMap<KeyAction, Vec<KeyCode>>,
    /// The game's properties below the level layer: the code's
    /// constants with the global properties file applied. The
    /// per-level section and the `--tune` flags sit on top of this
    /// at the level's load — `tunables::resolve_for`.
    pub tunables: Tunables,
    /// The `--tune` flags, name-ordered, replayed last (above the
    /// per-level section, which cannot override a flag).
    pub tune_flags: BTreeMap<String, PropValue>,
    /// The map's temporary word (see `Args::unlock_all`): every listed
    /// chapter answers as if reached, for this run only. Nothing under
    /// the code's named properties — it is a launch knob like the
    /// window shape, not a level tunable.
    pub unlock_all: bool,
}

/// The map's memory stands here when `--save` says nothing else: a
/// file the game writes for itself, beside the other local roots this
/// repository does not carry (`data/`, `assets_cooked/`). Nothing here
/// authored it and nothing here pins its bytes — it is what the run
/// did, and a clone without one simply starts at the beginning.
pub const DEFAULT_SAVE: &str = "saves/progress.ron";

/// The default frame is 1280×720 — exactly the picture's shape, so
/// normally no margin is ever drawn. A window of another shape
/// (`--window`, or the file's `window` section) is how the letterbox
/// is checked, and what a fullscreen on a panel of another shape
/// becomes.
pub const DEFAULT_WINDOW: (u32, u32) = (1280, 720);

/// The starting zoom — screen pixels per world pixel. The zoom keys
/// step from here through the ladder in `view::view_key` (`--world-view`
/// makes them idle).
pub const DEFAULT_ZOOM: f32 = 2.0;

/// How big the HUD sits, as a share of the 320-px screen its art was
/// authored for. The belt is authored for the original's full 320-px
/// screen, but this game's view shows 320 world px at 6× zoom only —
/// at the playing zooms the belt at 1:1 with that screen fills a
/// third of the picture. The user, 2026-11-30: "hud is too big in
/// current resolution, should be scaled down" — so the default is
/// HALF the authored share: the panel and the head keep their
/// authored shape and proportions at half their share of the
/// picture, the same at every window size and zoom.
pub const DEFAULT_HUD_SCALE: f32 = 0.5;

/// The beat the green title card is held before the level is handed
/// the window — long enough to read the chapter's name. This
/// engine's number, not a record's (nothing in the data says how
/// long the original held its card); any key cuts it short, as it
/// does every authored cut here.
pub const DEFAULT_TITLE_BEAT: f32 = 4.0;

/// The least time the level's ENDING film stays up before a key may
/// end it. It begins seconds after a fight the player is still keyed
/// up in, and it is the level's last picture, so it gets seen for a
/// beat first. This engine's number, not a record's.
pub const DEFAULT_ENDING_BEAT: f64 = 2.0;

impl Default for Launch {
    fn default() -> Self {
        Self {
            window: None,
            zoom: DEFAULT_ZOOM,
            audio: Audio::default(),
            hud_scale: DEFAULT_HUD_SCALE,
            title_beat: DEFAULT_TITLE_BEAT,
            ending_beat: DEFAULT_ENDING_BEAT,
            rebindings: BTreeMap::new(),
            tunables: Tunables::default(),
            tune_flags: BTreeMap::new(),
            unlock_all: false,
        }
    }
}

impl Launch {
    /// Resolve everything: read the `--config` file if one was asked
    /// for, then merge (default → file → command line). A file that
    /// cannot be honoured stops the launch with its own words.
    pub fn resolve(args: &Args) -> Result<Self, String> {
        let file = match &args.config {
            Some(path) => {
                let text = std::fs::read_to_string(path).map_err(|cause| format!("{}: {cause}", path.display()))?;
                parse_file(&text)?
            }
            None => ConfigFile::default(),
        };
        // The properties layers the launch can already know: the
        // global file, and the flags (validated against the table
        // now, so a bad one stops the launch rather than the load).
        let props = tunables::read_global_file()?;
        let mut tune_flags = BTreeMap::new();
        for flag in &args.tune {
            let (name, value) = tunables::parse_flag(flag)?;
            tune_flags.insert(name, value);
        }
        merge(args, &file, &props, tune_flags)
    }
}

/// The merge itself, apart from any disk: what the command line left
/// unnamed the file may name, and what neither names keeps the code
/// default — and the properties base is the code's constants with
/// the global properties layer applied (the per-level section and
/// the flags above it are `tunables::resolve_for`'s, at the load).
fn merge(
    args: &Args,
    file: &ConfigFile,
    props: &BTreeMap<String, PropValue>,
    tune_flags: BTreeMap<String, PropValue>,
) -> Result<Launch, String> {
    let mut tune = Tunables::default();
    tunables::apply_layer(&mut tune, props)?;
    let audio_defaults = Audio::default();
    let audio = match &file.audio {
        Some(file_audio) => Audio {
            master: file_audio.master.unwrap_or(audio_defaults.master),
            voices: file_audio.voices.unwrap_or(audio_defaults.voices),
        },
        None => audio_defaults,
    };
    Ok(Launch {
        window: args.window.or_else(|| file.window.as_ref().map(|window| (window.width, window.height))),
        zoom: args.zoom.or(file.zoom).unwrap_or(DEFAULT_ZOOM),
        audio,
        hud_scale: file.hud_scale.unwrap_or(DEFAULT_HUD_SCALE),
        title_beat: file.title_beat.unwrap_or(DEFAULT_TITLE_BEAT),
        ending_beat: file.ending_beat.unwrap_or(DEFAULT_ENDING_BEAT),
        rebindings: keymap::parse_binding_map(&file.bindings)?,
        tunables: tune,
        tune_flags,
        unlock_all: args.unlock_all || file.unlock_all.unwrap_or(false),
    })
}

/// The `--config` file's shape, in RON. Every section is optional —
/// naming nothing changes nothing (`serde-default-compat`) — and a
/// name outside this shape is refused out loud, never guessed past
/// (`serde-deny-unknown-fields`, `api-parse-dont-validate`). The
/// file names this struct:
/// `ConfigFile(window: Some(WindowSection(width: 1600, height: 900)),
/// zoom: Some(2.0), audio: Some(AudioSection(master: Some(0.8))),
/// hud_scale: Some(0.5), title_beat: Some(4.0),
/// ending_beat: Some(2.0), unlock_all: Some(true),
/// bindings: { "jump": ["KeyJ"] })` —
/// RON spells an optional value explicitly; a section that is not
/// written at all is the same as `None`.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigFile {
    #[serde(default)]
    bindings: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    window: Option<WindowSection>,
    #[serde(default)]
    zoom: Option<f32>,
    #[serde(default)]
    audio: Option<AudioSection>,
    #[serde(default)]
    hud_scale: Option<f32>,
    #[serde(default)]
    title_beat: Option<f32>,
    #[serde(default)]
    ending_beat: Option<f64>,
    #[serde(default)]
    unlock_all: Option<bool>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct WindowSection {
    width: u32,
    height: u32,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AudioSection {
    #[serde(default)]
    master: Option<f32>,
    #[serde(default)]
    voices: Option<usize>,
}

/// Parse the config text — the binding vocabulary is parsed through
/// `keymap` at the same moment, so the whole file is either honoured
/// whole or refused whole.
fn parse_file(text: &str) -> Result<ConfigFile, String> {
    let file: ConfigFile = ron::from_str(text).map_err(|cause| format!("config: {cause}"))?;
    if let Some(window) = &file.window
        && (window.width < 64 || window.height < 64)
    {
        // The same floor `--window` holds: a window asked for has to
        // be able to hold a picture.
        return Err("the window is at least 64x64".to_owned());
    }
    keymap::parse_binding_map(&file.bindings).map(|_| ())?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn args(argv: &[&str]) -> Args {
        Args::parse_from(std::iter::once("ll-game").chain(argv.iter().copied()))
    }

    /// The empty properties layers, for the merge's own tests (the
    /// files are `tunables`' tests).
    fn no_props() -> BTreeMap<String, PropValue> {
        BTreeMap::new()
    }

    /// Every default is the number the game has always run by — the
    /// file exists to change them, never to move them.
    #[test]
    fn the_defaults_are_the_shipped_numbers() {
        let merged = merge(&args(&[]), &ConfigFile::default(), &no_props(), BTreeMap::new()).expect("valid defaults");
        assert_eq!(merged.window, None, "the picture's own shape by default");
        assert_eq!(merged.zoom, DEFAULT_ZOOM);
        assert_eq!(merged.audio.master, sound::MASTER);
        assert_eq!(merged.audio.voices, sound::MAX_VOICES);
        assert_eq!(merged.hud_scale, DEFAULT_HUD_SCALE);
        assert_eq!(merged.title_beat, DEFAULT_TITLE_BEAT);
        assert_eq!(merged.ending_beat, DEFAULT_ENDING_BEAT);
        assert!(merged.rebindings.is_empty());
    }

    /// The order is the whole law of this module: the file fills
    /// what the command line left unnamed, and never replaces what
    /// it said.
    #[test]
    fn a_flag_outranks_the_file_and_the_file_outranks_the_default() {
        let file = parse_file(
            r#"ConfigFile(
               window: Some(WindowSection(width: 1600, height: 900)),
               zoom: Some(3.0),
               audio: Some(AudioSection(master: Some(0.25), voices: Some(4))),
               hud_scale: Some(0.75), title_beat: Some(1.5),
               ending_beat: Some(0.5))"#,
        )
        .expect("the full shape parses");
        let only_file = merge(&args(&[]), &file, &no_props(), BTreeMap::new()).expect("valid file config");
        assert_eq!(only_file.window, Some((1600, 900)));
        assert_eq!(only_file.zoom, 3.0);
        assert_eq!(only_file.audio.master, 0.25);
        assert_eq!(only_file.audio.voices, 4);
        assert_eq!(only_file.hud_scale, 0.75);
        assert_eq!(only_file.title_beat, 1.5);
        assert_eq!(only_file.ending_beat, 0.5);
        let with_flags = merge(&args(&["--zoom", "4.0", "--window", "800,600"]), &file, &no_props(), BTreeMap::new())
            .expect("valid flag config");
        assert_eq!(with_flags.zoom, 4.0, "the flag wins");
        assert_eq!(with_flags.window, Some((800, 600)), "the flag wins");
        assert_eq!(with_flags.title_beat, 1.5, "what no flag speaks for, the file still fills");
    }

    /// A temporary word, both doors: `--unlock-all` says it, and a
    /// `--config` file may name `unlock_all` instead (asked
    /// 2026-12-02: "add option to unlock all temporarly by
    /// command/property"). The default is the map keeping the run's
    /// own way; either door opens it for this run only — it is a
    /// launch word, never stored progress.
    #[test]
    fn unlock_all_comes_from_the_command_or_the_file() {
        let merged = merge(&args(&[]), &ConfigFile::default(), &no_props(), BTreeMap::new()).expect("valid defaults");
        assert!(!merged.unlock_all, "by default the map keeps the run's own way");
        let by_flag = merge(&args(&["--unlock-all"]), &ConfigFile::default(), &no_props(), BTreeMap::new())
            .expect("valid flag config");
        assert!(by_flag.unlock_all, "the command's word opens the listed chapters");
        let file = parse_file("ConfigFile(unlock_all: Some(true))").expect("the property parses");
        let by_file = merge(&args(&[]), &file, &no_props(), BTreeMap::new()).expect("valid file config");
        assert!(by_file.unlock_all, "so does the file's");
        let off = parse_file("ConfigFile(unlock_all: Some(false))").expect("a declined word parses");
        assert!(
            !merge(&args(&[]), &off, &no_props(), BTreeMap::new()).expect("valid file config").unlock_all,
            "a file may keep it closed"
        );
    }

    /// The one file, every section, the binding vocabulary honoured
    /// beside the rest — the file is parsed whole or refused whole.
    #[test]
    fn one_config_names_everything_and_the_bindings_come_too() {
        let file =
            parse_file(r#"ConfigFile(zoom: Some(2.0), bindings: { "jump": ["KeyJ"], "use_tool": ["KeyX", "KeyC"] })"#)
                .expect("bindings ride the same file");
        let merged = merge(&args(&[]), &file, &no_props(), BTreeMap::new()).expect("valid bindings config");
        assert_eq!(merged.rebindings.len(), 2, "both rebindings survive the merge");
        assert_eq!(merged.zoom, 2.0);
        assert_eq!(merged.audio, Audio::default(), "unnamed sections keep their defaults");
    }

    /// A file outside the shape says no: no unknown sections or
    /// keys, no tiny window, no unknown action or key. The whole
    /// vocabulary is one boundary.
    #[test]
    fn a_file_outside_the_shape_is_refused_out_loud() {
        assert!(parse_file(r#"ConfigFile(zooms: Some(2.0))"#).is_err(), "unknown key");
        assert!(
            parse_file(r#"ConfigFile(window: Some(WindowSection(width: 8, height: 600)))"#).is_err(),
            "a window that cannot hold a picture"
        );
        assert!(
            parse_file(r#"ConfigFile(audio: Some(AudioSection(vol: Some(0.5))))"#).is_err(),
            "no guessing past `vol`"
        );
        assert!(parse_file(r#"ConfigFile(bindings: { "fly": ["KeyJ"] })"#).is_err());
        assert!(parse_file(r#"ConfigFile(window: Some(WindowSection(width: 1280)))"#).is_err(), "a half window");
    }

    #[test]
    fn spawn_arg_parses_a_world_point() {
        // `--spawn X,Y` lets a scenario start anywhere — the parser
        // accepts clean and spaced points, rejects everything else.
        assert_eq!(parse_xy("940,508"), Ok((940, 508)));
        assert_eq!(parse_xy(" -12, 690 "), Ok((-12, 690)));
        assert!(parse_xy("940").is_err());
        assert!(parse_xy("a,b").is_err());
    }

    #[test]
    fn the_engine_knobs_are_asks_not_answers() {
        let asked = Args::parse_from([
            "ll-game",
            "--dry-falls",
            "--climbs-down",
            "--easy",
            "--energy",
            "30",
            "--water-speed",
            "90",
        ]);
        assert_eq!(asked.dry_falls, Some(true));
        assert_eq!(asked.climbs_down, Some(true));
        assert_eq!(asked.easy, Some(true));
        assert_eq!(asked.energy, Some(30.0));
        assert_eq!(asked.water_speed, Some(90.0));
        let declined = Args::parse_from(["ll-game", "--dry-falls", "false", "--easy", "false"]);
        assert_eq!(declined.dry_falls, Some(false), "a level that said yes can be declined");
        assert_eq!(declined.easy, Some(false));
        let quiet = Args::parse_from(["ll-game"]);
        assert_eq!(quiet.dry_falls, None, "silent: the level's word answers");
        assert_eq!(quiet.climbs_down, None);
        assert_eq!(quiet.easy, None);
        assert_eq!(quiet.energy, None);
        assert_eq!(quiet.water_speed, None);
    }

    #[test]
    fn cli_parsers_accept_reins_wxh_aliases_and_reject_out_of_range() {
        let parsed = Args::parse_from([
            "ll-game",
            "--give",
            "reins,watering-can,machete",
            "--window",
            "1600x900",
            "--hide-bg",
            "--show-ground",
            "--no-enemies",
            "--start-effect",
            "invisibility",
            "--list-tunables",
        ]);
        assert_eq!(parsed.give, vec![ItemKind::Reins, ItemKind::WateringCan, ItemKind::Machete]);
        assert_eq!(parsed.window, Some((1600, 900)));
        assert!(parsed.no_bg);
        assert!(parsed.ground);
        assert!(parsed.no_creatures);
        assert_eq!(parsed.under, Some(Effect::Invisibility));
        assert!(parsed.list_tunables);

        assert!(Args::try_parse_from(["ll-game", "--zoom", "0"]).is_err());
        assert!(Args::try_parse_from(["ll-game", "--zoom", "-2"]).is_err());
        assert!(Args::try_parse_from(["ll-game", "--energy", "105"]).is_err());
        assert!(Args::try_parse_from(["ll-game", "--energy", "-1"]).is_err());
        assert!(Args::try_parse_from(["ll-game", "--sim", "-0.5"]).is_err());
        assert!(Args::try_parse_from(["ll-game", "--water-speed", "0"]).is_err());
        assert!(Args::try_parse_from(["ll-game", "--time-scale", "0"]).is_err());
        assert!(Args::try_parse_from(["ll-game", "--trace-every", "0"]).is_err());
        let bad_item = parse_item("bogus").expect_err("unknown item should list valid names");
        assert!(bad_item.contains("reins"), "error should list reins: {bad_item}");
    }

    #[test]
    fn cli_debug_flags_and_aliases_parse() {
        let debug_flags = Args::parse_from([
            "ll-game",
            "--hide-fg",
            "--hide-hud",
            "--hide-decor",
            "--no-hazards",
            "--invincible",
            "--show-hitboxes",
            "--time-scale",
            "0.25",
            "--trace-every",
            "60",
        ]);
        assert!(debug_flags.no_fg);
        assert!(debug_flags.no_hud);
        assert!(debug_flags.no_decor);
        assert!(debug_flags.no_hazards);
        assert!(debug_flags.god);
        assert!(debug_flags.hitboxes);
        assert_eq!(debug_flags.time_scale, 0.25);
        assert_eq!(debug_flags.trace_every, Some(60));
    }
}
