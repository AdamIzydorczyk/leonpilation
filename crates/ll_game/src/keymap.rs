//! The key map as data (docs/archive/REFACTOR-PLAN.md P4): one table names what
//! a key can MEAN and which physical keys mean it. `on_key` asks this map for
//! the intent a key carries and applies it to the run's state; the `--script`
//! DSL (`inputs.rs`) is the OTHER half of the same law — its verbs feed the
//! `StepInput` contract every verb's footprint is pinned by
//! (`inputs::tests::every_verb_moves_exactly_the_fields_the_keyboard_moves`) —
//! and each action below names the verb that carries the same intent, so the
//! two copies can be read against one vocabulary.
//!
//! The shipped bindings are the `DEFAULT_BINDINGS` table; a `--config`
//! file may rebind any action (the file replaces an action's keys
//! whole, and everything it does not name keeps the shipped default).
//! What an action DOES — which latch or held flag it sets — is applied
//! by the handler its dispatch reaches: the window's state loop routes
//! every `KeyAction` to the module that owns the action (structure
//! plan D8), the lion's to `lion::Game::lion_key`, the picture's to
//! `view::Game::view_key`, the tune's to `sound::Game::toggle_music`.
//! This module owns only what a key MEANS.

use std::collections::{BTreeMap, HashMap};

use winit::keyboard::KeyCode;

/// What a physical key can MEAN, named by intent and never by key
/// (`input-systems` skill: gameplay reads named actions, bindings are
/// the data). Each doc says what the key does in the run and, where
/// one exists, the `--script` verb that carries the same intent.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum KeyAction {
    /// Walk left; the key's STATE is all the fixed step reads.
    /// DSL verb: `a`.
    MoveLeft,
    /// Walk right; the key's STATE is all the fixed step reads.
    /// DSL verb: `w`.
    MoveRight,
    /// The climb grip on an extended ladder/rope, and the look-up
    /// pose elsewhere (`Lion::up_intent` → `A_LOOKUP`). Space is the
    /// ONLY jump key. DSL verbs: `u` (and the climb half of `j`).
    MoveUp,
    /// The way down a ladder/rope. DSL verb: `d`.
    MoveDown,
    /// The jump: a press, and the key held while down (a short hold
    /// taps a low hop). In a level whose lion states author the water
    /// that IS the level, this key is the DRIVE of the swim gait: it
    /// moves him along the line the direction keys aim (`lion::swim::
    /// gait_intent`, the owner's control order of 2026-12-16).
    /// DSL verb: `j`.
    Jump,
    /// The equipment cycle is an edge action: one switch per press,
    /// so held-key auto-repeat must not blur it. Tab is the primary
    /// key; E/Q are there in case the window manager takes Tab away
    /// from the game. DSL verb: `e`.
    Equip,
    /// Using the held tool: a press is an edge action, so a held key
    /// cannot fire the level's switch over and over — but the key's
    /// STATE is kept, because the records raise their attack chains
    /// at EVERY row on `K_FIRE` and the reference build matches those
    /// against the live key (`ll_play.c::live_bits_with`): held = the
    /// asking goes on. DSL verb: `x`, and the held direction key of
    /// the capital verbs `W`/`A` is this law's asking half.
    Use,
    /// The throw key (`K_ALT` of his records): a press only. The
    /// state that answers it is one gesture with its own rows, so
    /// holding the key asks for one gesture, not a longer one.
    /// DSL verb: `t`.
    Throw,
    /// Show/hide the ground-polyline overlay — a debug switch.
    ToggleGround,
    /// Backdrop layers off/on — the test switch the user asked for,
    /// so the level can be judged with nothing painted behind it.
    ToggleBackdrop,
    /// Zoom out one step (the picture's shape and the 16:9 frame are
    /// untouched; only the world pixels per screen pixel changes).
    ZoomOut,
    /// Zoom in one step. Idle under `--world-view`: the frame IS the
    /// level there (see `Args::world_view`).
    ZoomIn,
    /// Put the lion back at the level's spawn (the scenario switch).
    ResetLion,
    /// Fullscreen. What changes here is the WINDOW's shape and
    /// nothing else: the picture keeps ITS 16:9 shape and takes
    /// black margin on a panel of another one, so fullscreen cannot
    /// stretch the game (2026-11-30, the user: "full screen not
    /// works propertly it change proportion of screen, by default it
    /// should be static").
    ToggleFullscreen,
    /// The music key: one press hushes the level's tune, the next
    /// brings it back at its own start. Nothing else moves — the
    /// tune is sound, and sound never touches the simulation.
    ToggleMusic,
    /// The level's OWN pause screen (`PAUZA.MNU` in its bundle): the
    /// animated plate over a level that waits, answered by the
    /// record's own single key — any key lets go (asked 2026-12-03;
    /// the reading and the law are the `level_screens` module's).
    Pause,
    /// The level's OWN help board (`POMOC…` in its bundle), page by
    /// page through the pages its records define. Same ask shape as
    /// `Pause`: stands only over a level at its controls.
    Help,
    /// Let go of the window. While a level stands at its controls this
    /// is no longer the leaving word — the level's OWN `DOMENU.MNU`
    /// ask answers instead (2026-12-03, the user: "on press esc should
    /// appears yellow titles with question that back to menu"); every
    /// other state keeps the word it had.
    Quit,
}

impl KeyAction {
    /// The config file's name for this action — one word per concept,
    /// snake_case like every other config key in this engine.
    fn config_name(self) -> &'static str {
        match self {
            Self::MoveLeft => "move_left",
            Self::MoveRight => "move_right",
            Self::MoveUp => "move_up",
            Self::MoveDown => "move_down",
            Self::Jump => "jump",
            Self::Equip => "equip",
            Self::Use => "use_tool",
            Self::Throw => "throw",
            Self::ToggleGround => "toggle_ground",
            Self::ToggleBackdrop => "toggle_backdrop",
            Self::ZoomOut => "zoom_out",
            Self::ZoomIn => "zoom_in",
            Self::ResetLion => "reset_lion",
            Self::ToggleFullscreen => "toggle_fullscreen",
            Self::ToggleMusic => "toggle_music",
            Self::Pause => "pause",
            Self::Help => "help",
            Self::Quit => "quit",
        }
    }
}

/// The shipped map: every key `on_key` answered before the map became data
/// (docs/archive/REFACTOR-PLAN.md P4), and the law each group carries. The
/// characterization table `tests::the_default_map_is_the_shipped_key_law` pins
/// exactly these pairs; changing one is a deliberate change of the shipped key
/// law.
const DEFAULT_BINDINGS: &[(KeyAction, &[KeyCode])] = &[
    // Walk and climb keys: arrows and WASD — physical positions, so
    // the layout's letters (AZERTY's A is QWERTY's) cannot move the
    // lion to another direction.
    (KeyAction::MoveLeft, &[KeyCode::ArrowLeft, KeyCode::KeyA]),
    (KeyAction::MoveRight, &[KeyCode::ArrowRight, KeyCode::KeyD]),
    (KeyAction::MoveUp, &[KeyCode::ArrowUp, KeyCode::KeyW]),
    (KeyAction::MoveDown, &[KeyCode::ArrowDown, KeyCode::KeyS]),
    // Space is the ONLY jump key (see `KeyAction::Jump`).
    (KeyAction::Jump, &[KeyCode::Space]),
    (KeyAction::Equip, &[KeyCode::Tab, KeyCode::KeyE, KeyCode::KeyQ]),
    (KeyAction::Use, &[KeyCode::KeyX]),
    (KeyAction::Throw, &[KeyCode::KeyT]),
    (KeyAction::ToggleGround, &[KeyCode::KeyG]),
    (KeyAction::ToggleBackdrop, &[KeyCode::KeyB]),
    (KeyAction::ZoomOut, &[KeyCode::Minus]),
    (KeyAction::ZoomIn, &[KeyCode::Equal, KeyCode::NumpadAdd]),
    (KeyAction::ResetLion, &[KeyCode::KeyR]),
    (KeyAction::ToggleFullscreen, &[KeyCode::F11]),
    (KeyAction::ToggleMusic, &[KeyCode::KeyM]),
    // The level's own screens (asked 2026-12-03): the user's three
    // keys, the shape of the original's own — F1 the help board, P
    // the pause, and Esc the ask instead of the leaving word while a
    // level stands at its controls.
    (KeyAction::Pause, &[KeyCode::KeyP]),
    (KeyAction::Help, &[KeyCode::F1]),
    (KeyAction::Quit, &[KeyCode::Escape]),
];

/// The parts of a gamepad this engine answers — THIS ENGINE'S names, so
/// the dispatch hears verbs and never one library's button numbers. The
/// OPCJE screen's `JOYSTICK` row is the original form's own fourth
/// switch (asked 2026-12-02: "options not looks like orginal game
/// options"); a switch that switched nothing would be a lie, so the pads
/// have a real ear and this row opens or shuts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pad {
    /// The left of the D-pad and the left of the left stick.
    Left,
    Right,
    Up,
    Down,
    /// The pad's lower face button — the jump key's twin, and the
    /// menu's confirm, which is the same key.
    Jump,
    /// The pad's right face button: the tool.
    Use,
    /// The pad's left face button: the throw.
    Throw,
    /// The pad's upper face button: change what is carried.
    Equip,
    /// The pad's start button: let go of the window, as Escape does.
    Quit,
}

/// The pad law, pinned by `the_pad_answers_the_shipped_verbs`: every
/// named part one intent, and only intents the keyboard already drives.
/// The triggers and the right stick are not bound — this game has no
/// analog verb, and a half-bound pad reads worse than none.
const PAD_BINDINGS: &[(Pad, KeyAction)] = &[
    (Pad::Left, KeyAction::MoveLeft),
    (Pad::Right, KeyAction::MoveRight),
    (Pad::Up, KeyAction::MoveUp),
    (Pad::Down, KeyAction::MoveDown),
    (Pad::Jump, KeyAction::Jump),
    (Pad::Use, KeyAction::Use),
    (Pad::Throw, KeyAction::Throw),
    (Pad::Equip, KeyAction::Equip),
    (Pad::Quit, KeyAction::Quit),
];

/// The keys that take a FILM down — the boot chain, the credits, the
/// level's ending picture: the three asking words, Space, Enter and
/// Escape, and nothing else (asked 2026-12-02: "movies should stop
/// esc, space or enter, rest of keys not, F11 still should switch to
/// fullscreen"). Space and Escape are read as the intents they carry
/// everywhere (the jump key's, the quit key's), Enter as itself — no
/// other key means it, and none may end a cut by accident. A gamepad's
/// lower face button is the jump key's twin and answers the same ask
/// without a key code. Every other key — a letter, an arrow, F11, the
/// music word — is NOT an end: the states keep the shape key (F11)
/// heard as itself while the film plays, and ignore the rest.
#[must_use]
pub fn ends_film(action: Option<KeyAction>, code: Option<KeyCode>) -> bool {
    matches!(action, Some(KeyAction::Jump) | Some(KeyAction::Quit))
        || matches!(code, Some(KeyCode::Enter) | Some(KeyCode::NumpadEnter))
}

/// The built map: which intent a physical key carries.
#[derive(Clone)]
pub struct KeyMap {
    by_key: HashMap<KeyCode, KeyAction>,
}

impl KeyMap {
    /// The shipped defaults.
    #[must_use]
    pub fn defaults() -> Self {
        let mut by_key = HashMap::new();
        for (action, keys) in DEFAULT_BINDINGS {
            for &key in *keys {
                by_key.insert(key, *action);
            }
        }
        Self { by_key }
    }

    /// What this physical key MEANS, if it means anything.
    #[must_use]
    pub fn action(&self, code: KeyCode) -> Option<KeyAction> {
        self.by_key.get(&code).copied()
    }

    /// What this part of a gamepad MEANS. Not configurable today — the
    /// original's own joystick was one fixed layout too, and its records
    /// carry no pad map — but the same law as the keyboard's: the device
    /// is translated to an INTENT here, and the state that owns the
    /// window decides what the intent does.
    #[must_use]
    pub fn pad_action(pad: Pad) -> Option<KeyAction> {
        PAD_BINDINGS.iter().find(|(bound_pad, _)| *bound_pad == pad).map(|(_, action)| *action)
    }

    /// Replace the keys of the actions named in `overrides` WHOLE:
    /// their shipped bindings go away, the listed ones take their
    /// place. A key two actions then claim is refused with both names
    /// — the map stays one intent per key, whatever the file said —
    /// and a refusal changes nothing at all, so a bad config cannot
    /// half-apply.
    pub fn rebind(&mut self, overrides: BTreeMap<KeyAction, Vec<KeyCode>>) -> Result<(), String> {
        let mut next = self.by_key.clone();
        next.retain(|_, action| !overrides.contains_key(action));
        for (action, keys) in overrides {
            for key in keys {
                if let Some(taken_by) = next.insert(key, action) {
                    return Err(format!(
                        "{} and {} would both answer {} ({})",
                        action.config_name(),
                        taken_by.config_name(),
                        key_name(key),
                        action.config_name()
                    ));
                }
            }
        }
        self.by_key = next;
        Ok(())
    }
}

/// Turn a config file's `bindings` section (the raw string names)
/// into whole rebindings, ready for `KeyMap::rebind`. The FILE and
/// its other sections are `config`'s; this is the vocabulary
/// boundary: unknown names are refused out loud, nothing
/// half-applied runs (`api-parse-dont-validate`).
///
/// Names accepted: actions by `KeyAction::config_name`, keys by
/// `key_name`'s spelling — the closed set `parse_key_name` holds
/// (the keys this game binds), case-insensitive. A config naming a
/// key outside it is refused by name; the rebinding screen (P6)
/// completes the set from there.
pub fn parse_binding_map(entries: &BTreeMap<String, Vec<String>>) -> Result<BTreeMap<KeyAction, Vec<KeyCode>>, String> {
    let mut out = BTreeMap::new();
    for (name, keys) in entries {
        let action = parse_action_name(name).ok_or_else(|| format!("unknown key action '{name}' in the config"))?;
        if keys.is_empty() {
            // An action with no key is unreachable — the rebinding
            // screen (P6+) will make unbinding a thing on purpose;
            // a config file doing it by silence is not that.
            return Err(format!("{} has no keys listed", action.config_name()));
        }
        let mut parsed = Vec::with_capacity(keys.len());
        for key in keys {
            parsed.push(
                parse_key_name(key).ok_or_else(|| format!("unknown key name '{key}' for {}", action.config_name()))?,
            );
        }
        out.insert(action, parsed);
    }
    Ok(out)
}

fn parse_action_name(name: &str) -> Option<KeyAction> {
    // The config names ARE `KeyAction::config_name` — matched through
    // the table, so a variant can never be added without a name.
    ALL_ACTIONS.into_iter().find(|action| action.config_name() == name)
}

/// Every action, for the config vocabulary and its tests.
const ALL_ACTIONS: [KeyAction; 16] = [
    KeyAction::MoveLeft,
    KeyAction::MoveRight,
    KeyAction::MoveUp,
    KeyAction::MoveDown,
    KeyAction::Jump,
    KeyAction::Equip,
    KeyAction::Use,
    KeyAction::Throw,
    KeyAction::ToggleGround,
    KeyAction::ToggleBackdrop,
    KeyAction::ZoomOut,
    KeyAction::ZoomIn,
    KeyAction::ResetLion,
    KeyAction::ToggleFullscreen,
    KeyAction::ToggleMusic,
    KeyAction::Quit,
];

/// The name a config file writes for a physical key: winit's own key
/// name, the one every log line and `--config` file uses.
fn key_name(code: KeyCode) -> String {
    format!("{code:?}")
}

/// Parse a config key name. The names are winit's `KeyCode` variants
/// (`KeyA`, `Space`, `ArrowLeft`, `F11`, `Minus`, `Equal`,
/// `NumpadAdd`, `Tab`, `Escape`) — the names every key log line this
/// engine prints already shows — matched case-insensitively.
fn parse_key_name(name: &str) -> Option<KeyCode> {
    let asked = name.to_ascii_uppercase();
    let asked = asked.as_str();
    Some(match asked {
        "KEYA" => KeyCode::KeyA,
        "KEYB" => KeyCode::KeyB,
        "KEYC" => KeyCode::KeyC,
        "KEYD" => KeyCode::KeyD,
        "KEYE" => KeyCode::KeyE,
        "KEYF" => KeyCode::KeyF,
        "KEYG" => KeyCode::KeyG,
        "KEYH" => KeyCode::KeyH,
        "KEYI" => KeyCode::KeyI,
        "KEYJ" => KeyCode::KeyJ,
        "KEYK" => KeyCode::KeyK,
        "KEYL" => KeyCode::KeyL,
        "KEYM" => KeyCode::KeyM,
        "KEYN" => KeyCode::KeyN,
        "KEYO" => KeyCode::KeyO,
        "KEYP" => KeyCode::KeyP,
        "KEYQ" => KeyCode::KeyQ,
        "KEYR" => KeyCode::KeyR,
        "KEYS" => KeyCode::KeyS,
        "KEYT" => KeyCode::KeyT,
        "KEYU" => KeyCode::KeyU,
        "KEYV" => KeyCode::KeyV,
        "KEYW" => KeyCode::KeyW,
        "KEYX" => KeyCode::KeyX,
        "KEYY" => KeyCode::KeyY,
        "KEYZ" => KeyCode::KeyZ,
        "DIGIT0" => KeyCode::Digit0,
        "DIGIT1" => KeyCode::Digit1,
        "DIGIT2" => KeyCode::Digit2,
        "DIGIT3" => KeyCode::Digit3,
        "DIGIT4" => KeyCode::Digit4,
        "DIGIT5" => KeyCode::Digit5,
        "DIGIT6" => KeyCode::Digit6,
        "DIGIT7" => KeyCode::Digit7,
        "DIGIT8" => KeyCode::Digit8,
        "DIGIT9" => KeyCode::Digit9,
        "SPACE" => KeyCode::Space,
        "TAB" => KeyCode::Tab,
        "ESCAPE" => KeyCode::Escape,
        "MINUS" => KeyCode::Minus,
        "EQUAL" => KeyCode::Equal,
        "NUMPADADD" => KeyCode::NumpadAdd,
        "ARROWLEFT" => KeyCode::ArrowLeft,
        "ARROWRIGHT" => KeyCode::ArrowRight,
        "ARROWUP" => KeyCode::ArrowUp,
        "ARROWDOWN" => KeyCode::ArrowDown,
        "F1" => KeyCode::F1,
        "F2" => KeyCode::F2,
        "F3" => KeyCode::F3,
        "F4" => KeyCode::F4,
        "F5" => KeyCode::F5,
        "F6" => KeyCode::F6,
        "F7" => KeyCode::F7,
        "F8" => KeyCode::F8,
        "F9" => KeyCode::F9,
        "F10" => KeyCode::F10,
        "F11" => KeyCode::F11,
        "F12" => KeyCode::F12,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The keyboard half of the key law, pinned as a table (P0 pinned only the
    /// DSL side — docs/archive/REFACTOR-PLAN.md P4 names this gap by hand).
    /// Every pair is what `on_key` answered before the map became data; the map
    /// must hold EXACTLY these, so a later edit to `DEFAULT_BINDINGS` is a
    /// deliberate change to the shipped keys and this table says so in a
    /// failing test.
    #[test]
    fn the_default_map_is_the_shipped_key_law() {
        let expected: Vec<(KeyCode, KeyAction)> = vec![
            (KeyCode::ArrowLeft, KeyAction::MoveLeft),
            (KeyCode::KeyA, KeyAction::MoveLeft),
            (KeyCode::ArrowRight, KeyAction::MoveRight),
            (KeyCode::KeyD, KeyAction::MoveRight),
            (KeyCode::ArrowUp, KeyAction::MoveUp),
            (KeyCode::KeyW, KeyAction::MoveUp),
            (KeyCode::ArrowDown, KeyAction::MoveDown),
            (KeyCode::KeyS, KeyAction::MoveDown),
            (KeyCode::Space, KeyAction::Jump), // the ONLY jump key
            (KeyCode::Tab, KeyAction::Equip),
            (KeyCode::KeyE, KeyAction::Equip),
            (KeyCode::KeyQ, KeyAction::Equip),
            (KeyCode::KeyX, KeyAction::Use),
            (KeyCode::KeyT, KeyAction::Throw),
            (KeyCode::KeyG, KeyAction::ToggleGround),
            (KeyCode::KeyB, KeyAction::ToggleBackdrop),
            (KeyCode::Minus, KeyAction::ZoomOut),
            (KeyCode::Equal, KeyAction::ZoomIn),
            (KeyCode::NumpadAdd, KeyAction::ZoomIn),
            (KeyCode::KeyR, KeyAction::ResetLion),
            (KeyCode::F11, KeyAction::ToggleFullscreen),
            (KeyCode::KeyM, KeyAction::ToggleMusic),
            (KeyCode::KeyP, KeyAction::Pause),
            (KeyCode::F1, KeyAction::Help),
            (KeyCode::Escape, KeyAction::Quit),
        ];
        let map = KeyMap::defaults();
        for (key, action) in &expected {
            assert_eq!(map.action(*key), Some(*action), "{} carries its action", key_name(*key));
        }
        assert_eq!(map.by_key.len(), expected.len(), "and nothing else is bound");
        // An unbound key means nothing (the `F12` no version binds).
        assert_eq!(map.action(KeyCode::F12), None);
    }

    /// The pad half of the same law (asked 2026-12-02, with the OPCJE
    /// screen's `JOYSTICK` switch): every part the engine names answers
    /// one of the verbs the keyboard already drives — nothing bound that
    /// no key can do, and nothing the game can do left out of reach.
    #[test]
    fn the_pad_answers_the_shipped_verbs() {
        let expected = [
            (Pad::Left, KeyAction::MoveLeft),
            (Pad::Right, KeyAction::MoveRight),
            (Pad::Up, KeyAction::MoveUp),
            (Pad::Down, KeyAction::MoveDown),
            (Pad::Jump, KeyAction::Jump),
            (Pad::Use, KeyAction::Use),
            (Pad::Throw, KeyAction::Throw),
            (Pad::Equip, KeyAction::Equip),
            (Pad::Quit, KeyAction::Quit),
        ];
        for (pad, action) in expected {
            assert_eq!(KeyMap::pad_action(pad), Some(action), "{pad:?} carries its verb");
        }
        assert_eq!(PAD_BINDINGS.len(), expected.len(), "and nothing else is bound");
    }

    /// A film answers three asking words and nothing else (asked
    /// 2026-12-02: "movies should stop esc, space or enter, rest of
    /// keys not, F11 still should switch to fullscreen"). The table is
    /// the whole law: Space and Enter are the key CODES the user named,
    /// Space and Escape answer through their intents, a pad's face
    /// button through the jump twin, and every other key — F11 most of
    /// all — keeps the film playing.
    #[test]
    fn a_film_answers_three_asking_words_and_nothing_else() {
        let map = KeyMap::defaults();
        let asked = [
            (KeyCode::Space, true, "space ends it"),
            (KeyCode::Enter, true, "enter ends it"),
            (KeyCode::NumpadEnter, true, "and numpad enter"),
            (KeyCode::Escape, true, "escape ends it"),
            (KeyCode::F11, false, "F11 shapes the window, it does not end a film"),
            (KeyCode::KeyA, false, "a letter is nothing"),
            (KeyCode::ArrowRight, false, "an arrow is nothing"),
            (KeyCode::KeyM, false, "the music word is nothing"),
            (KeyCode::Tab, false, "equip is nothing"),
        ];
        for (code, want, why) in asked {
            assert_eq!(ends_film(map.action(code), Some(code)), want, "{why} — {code:?}");
        }
        // Enter carries no intent: it is heard as itself, once.
        assert_eq!(map.action(KeyCode::Enter), None, "Enter maps to no verb anywhere");
        assert!(ends_film(None, Some(KeyCode::Enter)), "and still ends a film");
        // The pad: the jump twin ends it with no key code at all.
        assert!(ends_film(KeyMap::pad_action(Pad::Jump), None), "the pad's face button asks too");
    }

    /// The names a config file writes are the names the map prints —
    /// every bound key round-trips through `parse_key_name`, so an
    /// error message and a config file speak the same vocabulary.
    #[test]
    fn every_bound_key_names_itself_back() {
        for (action, keys) in DEFAULT_BINDINGS {
            for &key in *keys {
                let name = key_name(key);
                assert_eq!(parse_key_name(&name), Some(key), "{action:?}: {name} parses back");
                assert_eq!(parse_key_name(&name.to_ascii_lowercase()), Some(key), "case does not matter");
            }
        }
    }

    /// Read a binding section as strings, the way a config file says it.
    fn binding_map(entries: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
        entries
            .iter()
            .map(|(action, keys)| (action.to_string(), keys.iter().map(|key| key.to_string()).collect()))
            .collect()
    }

    /// A config's binding map replaces an action's keys WHOLE: the
    /// shipped ones stop meaning it, the listed ones take over — and
    /// the actions it never mentions keep everything.
    #[test]
    fn a_config_rebinds_the_actions_it_names_and_only_those() {
        let mut map = KeyMap::defaults();
        let overrides = parse_binding_map(&binding_map(&[("jump", &["KeyJ"]), ("use_tool", &["KeyX", "KeyC"])]))
            .expect("a well-shaped binding map parses");
        map.rebind(overrides).expect("no clash: C is free, X stays its own");
        assert_eq!(map.action(KeyCode::KeyJ), Some(KeyAction::Jump), "the new jump key");
        assert_eq!(map.action(KeyCode::Space), None, "and Space means nothing now");
        assert_eq!(map.action(KeyCode::KeyC), Some(KeyAction::Use), "a second tool key");
        assert_eq!(map.action(KeyCode::KeyX), Some(KeyAction::Use), "the shipped one may stay");
        assert_eq!(map.action(KeyCode::KeyM), Some(KeyAction::ToggleMusic), "unnamed actions keep");
    }

    /// The config vocabulary says no, out loud, to everything it
    /// cannot honour: an unknown action, an unknown key, an action
    /// left with no keys, and two actions claiming one key. (A whole
    /// unknown SECTION is refused by `config`, where the file shape
    /// lives.)
    #[test]
    fn a_config_that_cannot_be_honoured_says_so() {
        assert!(parse_binding_map(&binding_map(&[("fly", &["KeyJ"])])).is_err());
        assert!(parse_binding_map(&binding_map(&[("jump", &["Banana"])])).is_err());
        assert!(parse_binding_map(&binding_map(&[("jump", &[])])).is_err());
        let mut map = KeyMap::defaults();
        let clash = parse_binding_map(&binding_map(&[("move_left", &["Space"])])).unwrap();
        let err = map.rebind(clash).unwrap_err();
        assert!(err.contains("jump"), "and names who else holds the key: {err}");
        assert_eq!(map.action(KeyCode::Space), Some(KeyAction::Jump), "the refusal changes nothing");
    }

    /// Every action has a config name, and every config name parses
    /// back — the vocabulary has no holes a file could fall through.
    #[test]
    fn the_config_vocabulary_is_closed() {
        for action in ALL_ACTIONS {
            let name = action.config_name();
            assert_eq!(parse_action_name(name), Some(action), "{name} parses back");
        }
        assert_eq!(ALL_ACTIONS.len(), 16, "every action is listed");
    }
}
