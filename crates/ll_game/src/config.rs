//! The launch configuration as data (docs/archive/REFACTOR-PLAN.md P4 task 2).
//! Every knob a run starts with resolves in ONE place, in ONE order: the code's
//! default first, then the `--config` file, then the command line — a flag
//! always wins, and a key nobody names keeps its default. The key map's own
//! vocabulary (what an action is called, what a key name parses to) is
//! `keymap`'s; the FILE lives here.
//!
//! What stays out, on purpose: the engine's feel constants
//! (`lion::JUMP_VELOCITY` and their kind) are law, not config —
//! P4's Exit says so in as many words. And per-level law (a level's
//! water speed, its death line) is the level's own `manifest.ron`
//! section, not a launch file: a level runs the same for every
//! player who asks for it.

use std::collections::BTreeMap;

use winit::keyboard::KeyCode;

use crate::keymap::{self, KeyAction};
use crate::{Args, sound};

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
        Self {
            master: sound::MASTER,
            voices: sound::MAX_VOICES,
        }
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
}

/// The default frame is 1280×720 — exactly the picture's shape, so
/// normally no margin is ever drawn. A window of another shape
/// (`--window`, or the file's `window` section) is how the letterbox
/// is checked, and what a fullscreen on a panel of another shape
/// becomes.
pub const DEFAULT_WINDOW: (u32, u32) = (1280, 720);

/// The starting zoom — screen pixels per world pixel. The zoom keys
/// step from here through the ladder in `on_key` (`--world-view`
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
                let text = std::fs::read_to_string(path)
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                parse_file(&text)?
            }
            None => ConfigFile::default(),
        };
        Ok(merge(args, &file))
    }
}

/// The merge itself, apart from any disk: what the command line left
/// unnamed the file may name, and what neither names keeps the code
/// default.
fn merge(args: &Args, file: &ConfigFile) -> Launch {
    let audio_defaults = Audio::default();
    let audio = match &file.audio {
        Some(a) => Audio {
            master: a.master.unwrap_or(audio_defaults.master),
            voices: a.voices.unwrap_or(audio_defaults.voices),
        },
        None => audio_defaults,
    };
    Launch {
        window: args
            .window
            .or_else(|| file.window.as_ref().map(|w| (w.width, w.height))),
        zoom: args.zoom.or(file.zoom).unwrap_or(DEFAULT_ZOOM),
        audio,
        hud_scale: file.hud_scale.unwrap_or(DEFAULT_HUD_SCALE),
        title_beat: file.title_beat.unwrap_or(DEFAULT_TITLE_BEAT),
        ending_beat: file.ending_beat.unwrap_or(DEFAULT_ENDING_BEAT),
        rebindings: keymap::parse_binding_map(&file.bindings)
            .expect("parse_file already parsed the bindings"),
    }
}

/// The `--config` file's shape, in RON. Every section is optional —
/// naming nothing changes nothing (`serde-default-compat`) — and a
/// name outside this shape is refused out loud, never guessed past
/// (`serde-deny-unknown-fields`, `api-parse-dont-validate`). The
/// file names this struct:
/// `ConfigFile(window: Some(WindowSection(width: 1600, height: 900)),
/// zoom: Some(2.0), audio: Some(AudioSection(master: Some(0.8))),
/// hud_scale: Some(0.5), title_beat: Some(4.0),
/// ending_beat: Some(2.0), bindings: { "jump": ["KeyJ"] })` —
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
    let file: ConfigFile = ron::from_str(text).map_err(|e| format!("config: {e}"))?;
    if let Some(w) = &file.window
        && (w.width < 64 || w.height < 64)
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

    /// Every default is the number the game has always run by — the
    /// file exists to change them, never to move them.
    #[test]
    fn the_defaults_are_the_shipped_numbers() {
        let l = merge(&args(&[]), &ConfigFile::default());
        assert_eq!(l.window, None, "the picture's own shape by default");
        assert_eq!(l.zoom, DEFAULT_ZOOM);
        assert_eq!(l.audio.master, sound::MASTER);
        assert_eq!(l.audio.voices, sound::MAX_VOICES);
        assert_eq!(l.hud_scale, DEFAULT_HUD_SCALE);
        assert_eq!(l.title_beat, DEFAULT_TITLE_BEAT);
        assert_eq!(l.ending_beat, DEFAULT_ENDING_BEAT);
        assert!(l.rebindings.is_empty());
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
        let only_file = merge(&args(&[]), &file);
        assert_eq!(only_file.window, Some((1600, 900)));
        assert_eq!(only_file.zoom, 3.0);
        assert_eq!(only_file.audio.master, 0.25);
        assert_eq!(only_file.audio.voices, 4);
        assert_eq!(only_file.hud_scale, 0.75);
        assert_eq!(only_file.title_beat, 1.5);
        assert_eq!(only_file.ending_beat, 0.5);
        let with_flags = merge(&args(&["--zoom", "4.0", "--window", "800,600"]), &file);
        assert_eq!(with_flags.zoom, 4.0, "the flag wins");
        assert_eq!(with_flags.window, Some((800, 600)), "the flag wins");
        assert_eq!(with_flags.title_beat, 1.5, "what no flag speaks for, the file still fills");
    }

    /// The one file, every section, the binding vocabulary honoured
    /// beside the rest — the file is parsed whole or refused whole.
    #[test]
    fn one_config_names_everything_and_the_bindings_come_too() {
        let file = parse_file(
            r#"ConfigFile(zoom: Some(2.0), bindings: { "jump": ["KeyJ"], "use_tool": ["KeyX", "KeyC"] })"#,
        )
        .expect("bindings ride the same file");
        let l = merge(&args(&[]), &file);
        assert_eq!(l.rebindings.len(), 2, "both rebindings survive the merge");
        assert_eq!(l.zoom, 2.0);
        assert_eq!(l.audio, Audio::default(), "unnamed sections keep their defaults");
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
        assert!(parse_file(r#"ConfigFile(audio: Some(AudioSection(vol: Some(0.5))))"#).is_err(), "no guessing past `vol`");
        assert!(parse_file(r#"ConfigFile(bindings: { "fly": ["KeyJ"] })"#).is_err());
        assert!(parse_file(r#"ConfigFile(window: Some(WindowSection(width: 1280)))"#).is_err(), "a half window");
    }
}
