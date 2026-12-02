//! The menu: the frame a framed launch stands on between levels
//! (docs/archive/REFACTOR-PLAN.md P5, docs/roadmap/v0.2.md: "losing
//! ALL lives brings up
//! the MAIN MENU; finishing a level … starts the NEXT level …, until then the
//! window lets go"). The map stands the chapters the RUN has reached —
//! the finished prefix plus the one next, the first chapter always —
//! and every chapter its records or the catalog carries while the
//! temporary unlock-all word stands (the owner's shape of 2026-12-02:
//! "all arrows should be visible only with that param/option unlock
//! all", which retracts their own earlier "rest of arrows to rest of
//! levels (even for now not implemented)"; that in turn had replaced
//! the first law of the map-menu, "implemented means on the map —
//! never more and never less"). What progress decides is which of the
//! standing chapters ANSWERS: an answer of an implemented chapter
//! starts it, a not yet compiled one says so and keeps the map.
//!
//! The map wears the GAME's own pictures: the island map of the original
//! (`ANIMACJE` → `MENU` → `BACK.PCX`), its corner words (`WYJSCIE/
//! RESTART/OPCJE/AUTORZY.SEQ`, each with the normal and the emphasized
//! variant), the level arrows and names (`LEVEL01…LEVEL11.SEQ` — a
//! four-frame chain per chapter: arrow, arrow-and-START, a second arrow
//! pose, the level's own cursive name) and its mouse pointer
//! (`MOUSE.SEQ`). Those records belong to the game and not to any level,
//! so — like the boot screens of `chain` below, and by the same law —
//! they are read RAW from the `--data` tree at runtime; the cook carries
//! a level's art, no level owns the map. The container records carry no
//! palette of their own: `BACK.PCX`'s own tail IS the menu palette, and
//! it is the one this engine reads the words and arrows with (the greens
//! and the reds it draws are the ones in the records — measured
//! 2026-12-02). And the records carry their PLACES: every word, arrow
//! and name frame's anchor IS the negated position on the 320×200 map it
//! stands at — drawing each frame at spot (0,0) through the same
//! anchor subtraction the whole renderer obeys places the menu exactly
//! as the original drew it (verified against the reference recordings
//! and pinned by `the_map_records_are_the_pictures_the_menu_claims`). Where the records
//! are not, the same layout stands on the game's black screen at the
//! `FALLBACK_*` places with drawn frames and labels, exactly as a level
//! with no card keeps its row.
//!
//! The map's words ARE the original's: the corner words and every
//! level's own cursive name sit in the records, so a map read from them
//! needs no letters of this engine's. The 5×7 sheet below is what the
//! map falls back to when the container is not (and to the START
//! invitation word a chapter record does not carry): the menu's first
//! reading — "there is no letter sheet in the authored art, so the menu
//! invents none" (docs/roadmap/v0.2.md, 2026-12-01) — stands only as
//! that fallback; the user's shape ("arrow to first level with START …
//! other arrow with ZARIA level name", 2026-12-02) is what the records
//! themselves draw.
//!
//! The corner OPTIONS: the map shows every corner its records carry —
//! `WYJSCIE`, `RESTART`, `OPCJE`, `AUTORZY` — and answers all four:
//! `WYJSCIE` (let go of the window), `RESTART` (back to the run's
//! beginning), `OPCJE` (the options screen, standing on the block's own
//! `OPTIONS.PCX` plate) and `AUTORZY` (the credits screen, on the same
//! plate). Asked 2026-12-02 — "add rest of positions in options autors
//! and options" — which replaces the first answer of the two waiting
//! corners, "asking waits, the map says so and stands": they do not
//! wait any more. The screens offer only what the engine already keeps
//! — the tune the M key owns, the level's sound, the easy word the
//! launch carries — and say nothing it does not have; the credits say
//! only what its records truly name. Showing a corner is still not
//! promising more than the engine can answer.
//!
//! The map answers MOUSE as well as keys: the pointer is the record's
//! own (`MOUSE.SEQ`), standing ON the picture; over a standing arrow or
//! corner it HOLDS that ask — the same cursor the keys walk — and a
//! click confirms it, exactly as the jump key does. The chosen ask
//! answers visibly: an arrow adds its record's second pose and its
//! name, a corner word takes its emphasized variant.
//!
//! The KEYS reuse the shipped map (`keymap`) with no new actions, read
//! on the original menu's two axes: the move keys LEFT/RIGHT step within
//! the standing arrows or among the corner words, UP/DOWN switch which
//! of the two the keys are walking, the jump key — Space, its only
//! shipped binding — confirms, and Escape lets go. One key law, read
//! differently by the state that owns the window, exactly as every
//! other state reads it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ll_format::{llrs, pcx, seq};
use serde::{Deserialize, Serialize};

/// The menu screen the records are drawn at: `BACK.PCX`'s own size. The
/// original presented the map in a 640×400 mode over the same art; this
/// engine scales the band it frames, so the authored 320×200 is the one
/// coordinate space `MAP_SPOTS` speaks.
pub const BACK_W: usize = 320;
pub const BACK_H: usize = 200;

/// One menu entry: the level, from the catalog. The pictures its arrow
/// stands with are uploaded beside the map by the viewer (`flow`), not
/// carried here; a level whose art will not read keeps its arrow, drawn
/// as a plain frame with its name, because a registered level is playable
/// whatever art it has.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub slug: String,
    /// The level's name as it writes itself — the log line, and the
    /// word the map names the arrow with.
    pub name: String,
    pub bundle: PathBuf,
}

/// The boot screens: the GAME's own three, in the order a launch walks
/// them — the company's logo film, the rights screen, the intro
/// (`LOGO.IS`, `PRAWA.IS`, `INTRO_P.IS`). The user set that order for
/// this engine on 2026-12-02 ("first company logo, then law informations,
/// than intro"); it is also the order the original boots in, which this
/// repository checked against the game's own records of its screens on
/// 2026-12-02 and now pins as its own (the test below; the earlier
/// order this module shipped is corrected in the dated JOURNAL entry of
/// that date). The cook carries `.IS` files verbatim everywhere else,
/// but these belong to no level, so no bundle carries them: they stay
/// raw, read from `--data`, which is a local copy of the game's own
/// directory (the six originals are gitignored and hash-pinned in
/// `docs/provenance.md`). The reader (`ll_format::is`, byte-exact
/// against the original's codec) is the same one the level films ride.
/// A file that is not there is skipped with a word, exactly as a level
/// bundle without a card opens unframed — a game missing one boot screen
/// still starts (`a_launch_without_boot_screens_opens_on_the_menu`).
pub fn chain(data: &Path) -> Vec<PathBuf> {
    ["LOGO.IS", "PRAWA.IS", "INTRO_P.IS"].iter().map(|f| data.join(f)).filter(|p| p.is_file()).collect()
}

/// The cursor's one law, over any list the menu walks — the standing
/// arrows, the corner words: it stays on the list, and stepping past an
/// end arrives at the other one. Two levels, Up from the first, wrap
/// to the last — the same law any count of levels has.
pub fn move_cursor(count: usize, at: usize, up: bool) -> usize {
    if count == 0 {
        return 0;
    }
    if up { (at + count - 1) % count } else { (at + 1) % count }
}

/// How far the run has come: which levels it started, which it
/// finished, and what each of those endings left. This is the map's
/// memory, not the world's — the menu is a frame, not a simulation,
/// and no measurement ever sees it (the determinism law,
/// `docs/architecture.md` §The determinism law). `flow` marks the two
/// edges: `start_level` has started, and `level_chain_on` has seen the
/// ending.
///
/// It is written down between processes (asked 2026-12-02: "when i exit
/// game and back to them if i choose zaria 2 i should start with 2
/// lives"): the game's own walk — a launch that opens with the frame —
/// writes this at its edges and reads it back at its start, so the map
/// a new process opens stands where the last one left off. A
/// `--script`/`--steps`/`--frames`/`--shot` launch is a measurement: it
/// neither reads nor writes the file.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    started: Vec<String>,
    won: Vec<String>,
    /// The lives the interface counted at each finished chapter's
    /// ending, by chapter — the number the NEXT chapter starts from
    /// ([`carry_for`]). A chapter finished while the unlock-all word
    /// stood lefts no number: that word asks every chapter to start at
    /// the shipped count and keeps what the run had saved before it
    /// ("in case of unlock all i should have access to all levels with
    /// default 5 lives, but after disable that option previously seved
    /// values should be returned not reset", asked 2026-12-02). A
    /// later ending writes its own number: what a chapter left is what
    /// its most recent ending had.
    left: BTreeMap<String, u32>,
}

impl Progress {
    /// The run has begun a level — from an arrow or from the chain:
    /// every real level start goes through `start_level`. A corner
    /// `RESTART` does not start one: it sets this whole memory down
    /// and puts the game back at its first launch (the user asked,
    /// 2026-12-02: "clickin restart back game to first lauch state").
    pub fn start(&mut self, slug: &str) {
        if !self.started.iter().any(|s| s == slug) {
            self.started.push(slug.to_owned());
        }
    }
    /// The run has seen a level's ending: the arrow to the NEXT level
    /// unlocks with it (docs/roadmap/v0.2.md, the user's shape:
    /// "finishing levels unlock new arrows to next levels"), and what
    /// the interface counted at that ending is what the next chapter
    /// starts with (`left`, [`carry_for`] — asked 2026-12-02: "if i
    /// finish zaria 1 with 2 lives zaria 2 starts with 2 lives"). The
    /// flow passes `None` for the number while the unlock-all word
    /// stands: that word's runs start every chapter at the shipped
    /// count and write no carry, so a run's saved numbers stand
    /// untouched under it.
    pub fn win(&mut self, slug: &str, lives: Option<u32>) {
        if !self.won.iter().any(|s| s == slug) {
            self.won.push(slug.to_owned());
        }
        if let Some(lives) = lives {
            self.left.insert(slug.to_owned(), lives);
        }
    }
    /// The lives a finished chapter's ending left, or `None` when the
    /// run never finished it or finished it under the unlock-all word.
    pub fn left_at(&self, slug: &str) -> Option<u32> {
        self.left.get(slug).copied()
    }
    /// Whether this run has begun ANY level yet: before that, the map
    /// shows the START invitation; after it, the levels' own arrows.
    pub fn ever_started(&self) -> bool {
        !self.started.is_empty()
    }
    /// The levels this run has finished — the map reads them through
    /// `unlocked`, and the flow's tests ask for them directly.
    pub fn wins(&self) -> &[String] {
        &self.won
    }

    /// Write the map's memory down, making its directory if the path
    /// asks for one that is not there. The file is the game's own
    /// record, not an authored one: `config::DEFAULT_SAVE` is the
    /// default, `--save` points it elsewhere, and the repository
    /// carries neither.
    pub fn write_to(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let text = ron::to_string(self).map_err(|e| format!("{}: {e}", path.display()))?;
        std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Read the map's memory back. No file, a file this engine cannot
    /// read: the answer is a fresh memory and a word about it — a game
    /// whose save file is broken starts at its beginning, exactly as a
    /// game with no map art draws the map plain.
    pub fn read_from(path: &Path) -> Progress {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) => {
                log::info!("no map memory in {}: the run stands at its beginning ({e})", path.display());
                return Progress::default();
            }
        };
        match ron::from_str::<Progress>(&text) {
            Ok(progress) => {
                log::info!(
                    "the map's memory returns from {}: {} of its chapters finished",
                    path.display(),
                    progress.won.len()
                );
                progress
            }
            Err(e) => {
                log::warn!("{} is not a map memory this engine can read: starting fresh ({e})", path.display());
                Progress::default()
            }
        }
    }
}

/// How many of the listed levels the map may REACH on the run's own
/// progress: the leading ones the run has finished, plus the first it
/// has not — that one is the level to play. The catalog's order is the
/// game's order (`levels::next`), so "reached" is a prefix and nothing
/// else. One answer serves both halves of the map now: the arrows that
/// STAND (`stands`) and the answers they give (`answer`).
pub fn unlocked(slugs: &[String], won: &[String]) -> usize {
    let first_unfinished = slugs.iter().take_while(|s| won.iter().any(|w| w == *s)).count();
    (first_unfinished + 1).min(slugs.len())
}

/// The lives a chapter starts with: what the chapter BEFORE it in the
/// catalog's order left at its ending (asked 2026-12-02: "if i finish
/// zaria 1 with 2 lives zaria 2 starts with 2 lives … when i exit game
/// and back to them if i choose zaria 2 i should start with 2 lives,
/// unless i again finish previous level with more lives"). The
/// catalog's order IS the level order (`levels::next`), so "the
/// chapter before it" is one answer for the map, the chain and a later
/// process alike. `None` — the level's own number stands, the shipped
/// 5 — for the FIRST chapter, which no chapter precedes; for a chapter
/// whose predecessor the run has never finished; for a bundle the
/// catalog does not list; and for EVERY chapter while the unlock-all
/// word stands, which asks the run to start anywhere at the shipped
/// count ("in case of unlock all i should have access to all levels
/// with default 5 lives, but after disable that option previously seved
/// values should be returned not reset"). A chapter's own number is
/// what its most recent ending left ([`Progress::win`]).
pub fn carry_for(slugs: &[String], progress: &Progress, slug: &str, unlock_all: bool) -> Option<u32> {
    if unlock_all {
        return None;
    }
    let at = slugs.iter().position(|s| s == slug)?;
    if at == 0 {
        return None;
    }
    progress.left_at(&slugs[at - 1])
}

/// The chapters standing on the map, as indexes: the ones the run has
/// REACHED — the finished prefix plus the one next, the first chapter
/// always included — and, while the unlock-all word stands, EVERY
/// chapter the map carries. The owner set that shape on 2026-12-02
/// ("all arrows should be visible only with that param/option unlock
/// all"), RETRACTING their own shape of the same day ("rest of arrows
/// to rest of levels (even for now not implemented)"), which had the
/// map stand every chapter it has from the first launch: the map now
/// shows the run's way through the game, and the temporary word is
/// what shows the whole of it. `chapters` is what the map CARRIES —
/// the larger of the records' chapter chains and the catalog's list —
/// so a chapter with no bundle still stands as an arrow when the word
/// asks for it, and answers that it is not built ([`answer`], which
/// also decides which of a reached chapter's arrows starts and which
/// only names itself). Before the run has begun any level the
/// invitation word rides one standing arrow ([`invitation`]).
pub fn stands(chapters: usize, slugs: &[String], progress: &Progress, unlock_all: bool) -> Vec<usize> {
    let reached = if unlock_all { chapters } else { unlocked(slugs, progress.wins()).min(chapters) };
    (0..reached).collect()
}

/// What a confirmed ask of chapter `i` answers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Start it — the catalog entry at this index.
    Play(usize),
    /// It is listed but the run has not won its way to it: say so and
    /// keep the map. `unlock_all` (the launch's temporary word,
    /// 2026-12-02: "add option to unlock all temporarly by
    /// command/property") lifts this answer for the run.
    Locked,
    /// This engine has not compiled this chapter yet: say so and keep
    /// the map. The arrow stands because the RECORD stands; a chapter
    /// joins the answers when its records and bundle join the catalog.
    Unbuilt,
}

/// The answer of a confirmed ask, chapter by chapter.
pub fn answer(i: usize, slugs: &[String], progress: &Progress, unlock_all: bool) -> Answer {
    if i >= slugs.len() {
        return Answer::Unbuilt;
    }
    if unlock_all || unlocked(slugs, &progress.won) > i { Answer::Play(i) } else { Answer::Locked }
}

/// The chapter the invitation word rides while the run has begun NO
/// level: the first listed one it has not begun — the first, at the
/// start. `None` once any level has begun (the word marks a run that
/// has played nothing — asked 2026-12-02), `None` when the map has
/// no level to invite to, and `None` while the run's temporary
/// unlock-all word stands — a run told it may play anywhere asks
/// nothing ("on, all levels flag start title shouldn appears", asked
/// 2026-12-02).
pub fn invitation(slugs: &[String], progress: &Progress, unlock_all: bool) -> Option<usize> {
    if unlock_all || progress.ever_started() || slugs.is_empty() {
        return None;
    }
    Some(slugs.iter().position(|s| !progress.started.iter().any(|p| p == s)).unwrap_or(0))
}

/// A corner of the map. The map shows every corner its records carry;
/// each is answered — by an immediate act (`Wyjscie`, `Restart`) or by
/// the screen it opens (`Opcje`, `Autorzy`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    /// Let go of the window — the map's `WYJSCIE`, answered by the run's
    /// existing end law.
    Wyjscie,
    /// Back to the game's first-launch state — the map's `RESTART`,
    /// answered by setting the run's progress down: the map stands
    /// again with its one START invitation, every level un-started.
    Restart,
    /// Credits — the map's `AUTORZY`, answered by the credits screen
    /// (asked 2026-12-02: "add rest of positions in options autors and
    /// options").
    Autorzy,
    /// Options — the map's `OPCJE`, answered by the options screen
    /// (same ask).
    Opcje,
}

/// The corners on the map: exactly the four the records carry, in the
/// picture's own order (the anchors that place them, top-left, top-right,
/// bottom-left, bottom-right).
pub const CORNERS: [Corner; 4] = [Corner::Wyjscie, Corner::Restart, Corner::Autorzy, Corner::Opcje];

impl Corner {
    /// The screen this corner opens, if it is answered by a screen
    /// rather than an immediate act. Every corner the map shows is
    /// answered one way or the other — asking one never just waits.
    pub const fn screen(self) -> Option<Screen> {
        match self {
            Self::Autorzy => Some(Screen::Autorzy),
            Self::Opcje => Some(Screen::Opcje),
            _ => None,
        }
    }
    /// The ANIMACJE/MENU record whose cursive art draws this corner.
    pub fn record(self) -> &'static str {
        match self {
            Self::Wyjscie => "WYJSCIE.SEQ",
            Self::Restart => "RESTART.SEQ",
            Self::Autorzy => "AUTORZY.SEQ",
            Self::Opcje => "OPCJE.SEQ",
        }
    }
    /// The word itself, for where the art is not: the map still names
    /// its corners, in the original's own words.
    pub fn word(self) -> &'static str {
        match self {
            Self::Wyjscie => "wyjscie",
            Self::Restart => "restart",
            Self::Autorzy => "autorzy",
            Self::Opcje => "opcje",
        }
    }
}

/// A screen a corner stands over the map: the map's memory is kept
/// behind it, and its own corner word stands on the screen — the word
/// that opened it is the word that closes it. The screens stand on the
/// block's own `OPTIONS.PCX` plate, that record's own full picture;
/// where the plate is not, the words stand on the plain ground, as
/// everywhere else the missing art only costs the art.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// The options: the engine's own switches, listed on the plate's
    /// free lower band.
    Opcje,
    /// The credits: what the records truly name of the game's making,
    /// and nothing else.
    Autorzy,
}

impl Screen {
    /// The corner word the screen stands under — the word that opened
    /// it and the word that closes it.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Opcje => "opcje",
            Self::Autorzy => "autorzy",
        }
    }
}

/// The options the OPCJE screen lists, in the order the block's own
/// form `OPCJEBK.SEQ` writes them: the difficulty word, the tune, the
/// level's sound, the gamepad — and the run's temporary unlock-all
/// word, the one row the form does not carry. Every one of them is
/// state this engine truly keeps: `args.easy` (the launch's easy word),
/// `music_volume` and `effects_volume` (the tune and the level's sound,
/// at a LEVEL — the form's two bars are volume sliders, not switches,
/// asked 2026-12-02: "audio isnt on/off there are sliders to change
/// volume"; the mixer hears them as gains, [`slider_gain`]),
/// `joystick_on` (the gamepad's events, and the one switch this screen
/// newly answers, asked 2026-12-02: "options not looks like orginal
/// game options" — the original's form asks for a joystick switch and
/// the engine can honour it by hearing or ignoring the pads), and
/// `config::Launch::unlock_all` (the temporary word the screen toggles
/// for this run and stores nowhere). A switch the engine has no state
/// for is still not offered. The words here are the
/// SHEET's labels — they stand only where the record's art is not; the
/// form record itself spells four of these labels and the value words
/// come from `TRUDN.SEQ`/`TAKNIE.SEQ` ([`ValueArt`]).
pub const OPTION_ITEMS: [&str; 5] = ["POZIOM TRUDNOSCI", "MUZYKA", "EFEKTY DZWIEKOWE", "JOYSTICK", "WSZYSTKIE POZIOMY"];
/// The two states a switch shows, for the one row the form carries no
/// art for (`WSZYSTKO`, the engine's own row) — the sheet's words, as
/// everywhere a record is not.
pub const OPTION_ON: &str = "WLACZONY";
pub const OPTION_OFF: &str = "WYLACZONY";
/// The rows, in the order the form record spells them. Their places are
/// measured from that record: `OPCJEBK.SEQ` stands at screen (39,4) by
/// its own anchor (x+39, y+4 from its frame), and its four label lines
/// occupy frame rows 48..66, 70..86, 89..107 and 111..128 — so row 1
/// centres at y=62, row 2 at y=84, row 3 at y=102, row 4 at y=124
/// (measured from the record 2026-12-02). The label x is the CENTRE of
/// a label the SHEET must spell: four of the five labels are already
/// painted in the form, so this x only matters for the fifth row and
/// where the art cannot be read — the fifth row's OWN picture, when it
/// is read, stands by the label column's edge instead, [`OPTION_LABEL_EDGE`].
/// The fifth row is below the form's own last line: the record fills
/// its panel to y=132 and has no line there, so its place is the
/// engine's own, in the panel's bottom margin, on the same columns as
/// the rest.
pub const OPTION_ROWS: [[i32; 2]; 5] = [[155, 62], [155, 84], [115, 102], [155, 124], [155, 140]];
/// The centre of the value column — the x a SHEET word is centred on.
/// The records place themselves: `TRUDN.SEQ` stands its plain frame at
/// x=197..249 and `TAKNIE.SEQ` at x=197..223, both by their own
/// anchors, and the form's lettering runs to x=280 (measured from the
/// records 2026-12-02). This is the middle of that column, for the rows
/// that have no record art or are read without one.
pub const OPTION_VALUE_X: i32 = 223;
/// The LABEL column's edge: the x every label the form spells ENDS at.
/// Measured from `OPCJEBK.SEQ` 2026-12-02: the four label lines' letter
/// ink stops at frame columns 146–148 — screen x=185–187 — whatever the
/// word's length, and each word ends with its own colon ("joystick:",
/// "poziom trudnosc:"), a hand's width before the value column starts
/// at x=197. The form is right-aligning its labels on this edge, so
/// the one label the repository authors ([`AUTHORED_LABELS`]) obeys the
/// same law at its own right edge, colon and all — the fifth row then
/// reads exactly like the fourth (asked 2026-12-02: "WSZYSTKIE POZIOMY:
/// TAK/NIE like joystick"). The y is the fifth row's, below the form's
/// own last line.
pub const OPTION_LABEL_EDGE: [i32; 2] = [187, 140];
/// The two slider bars the form paints, as (x0, x1, centre y) — the
/// record's own bars, measured column by column out of `OPCJEBK.SEQ`:
/// the frame's rows 74..82 and 92..100, its columns 156..240, i.e.
/// screen x=195..279 with their middle at y=82 and y=100 (the records,
/// 2026-12-02). They are the two sound rows' controls, and they are
/// volume controls, not switches (asked 2026-12-02: "audio isnt on/off
/// there are sliders to change volume"): the engine answers them with
/// [`SLIDER_STEPS`] levels and fills the record's own bar to the level
/// it stands at ([`slider_fill`], [`OPTION_BAR_H`]).
pub const OPTION_TRACKS: [[i32; 3]; 2] = [[195, 279, 82], [195, 279, 100]];
/// How tall the record's own bar is — the band its colours stand in.
pub const OPTION_BAR_H: i32 = 9;
/// How many levels a slider row has: silence and four steps of loud.
/// The form draws its bars FULL (every line of the panel was authored at
/// the top) and no record names a ladder, so this is the engine's own —
/// five positions is what a volume control reads on, and it is what the
/// bar is filled in proportion of.
pub const SLIDER_STEPS: u32 = 4;

/// The gain a level answers with — 0.0..=1.0 on top of the mix's master
/// (`sound::MASTER`), which is where a volume belongs.
#[must_use]
pub fn slider_gain(level: u32) -> f32 {
    level.min(SLIDER_STEPS) as f32 / SLIDER_STEPS as f32
}

/// How far the record's own bar is filled for a level, in screen px from
/// the bar's start. At the top step it is the whole bar, which is the
/// picture the record drew — the engine adds nothing at max.
#[must_use]
pub fn slider_fill(level: u32, x0: i32, x1: i32) -> i32 {
    let steps = i32::try_from(SLIDER_STEPS).unwrap_or(1);
    let at = i32::try_from(level.min(SLIDER_STEPS)).unwrap_or(0);
    (x1 - x0 + 1) * at / steps
}

/// The screen's two bottom words, which the block carries as its own
/// records: `PLOK.SEQ` frames OK (plain, emphasized) and `ANULUJ.SEQ`
/// ANULUJ. They are the screen's rows after the switches: OK keeps what
/// the screen set and puts the map back; ANULUJ first puts back what
/// the switches were when the screen opened, then puts the map back —
/// the two answers the original's two words ask for.
pub const SCREEN_OK_ROW: [i32; 2] = [112, 186];
pub const SCREEN_CANCEL_ROW: [i32; 2] = [184, 186];
pub const SCREEN_OK: &str = "OK";
pub const SCREEN_CANCEL: &str = "ANULUJ";
/// How many of a screen's rows are those two words.
pub const SCREEN_BUTTONS: usize = 2;

/// How a row answers, by the switch it is: the difficulty row reads the
/// difficulty pair, the gamepad row the yes/no pair, and the two sound
/// rows are the form's own volume sliders — which is exactly where the
/// records put their lettering: `TRUDN.SEQ` stands on the first row and
/// `TAKNIE.SEQ` on the fourth, and the two rows between them carry a
/// bar and no word (read from the records 2026-12-02,
/// `the_option_words_are_the_pairs_the_form_asks_for`).
/// `WSZYSTKIE POZIOMY`, the engine's own row, has no record of its
/// own — the form spells four labels, not a fifth — but it answers
/// exactly like the gamepad row, with the yes/no pair: a row for a
/// switch that is on or off says TAK or NIE in the same column and the
/// same lettering (asked 2026-12-02: "WSZYSTKIE POZIOMY: TAK/NIE like
/// joystick").
#[must_use]
pub const fn value_pair(row: usize) -> Option<ValueKind> {
    match row {
        0 => Some(ValueKind::Difficulty),
        1 | 2 => Some(ValueKind::Slider),
        // The form's own joystick row and the engine's row below it —
        // one pair, one lettering, whatever row of its kind asks.
        3 | 4 => Some(ValueKind::YesNo),
        _ => None,
    }
}

/// The value KINDS the rows take: two word pairs the block carries, and
/// the bar the form carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    Difficulty,
    YesNo,
    Slider,
}

/// Does the form's own lettering spell this row's label? Rows 0..4 are
/// the four lines measured out of `OPCJEBK.SEQ`; the fifth is the
/// engine's row, and its label is the repository's own art
/// ([`AUTHORED_LABELS`] — the sheet's word where that picture is not),
/// standing at the label column's edge [`OPTION_LABEL_EDGE`].
pub fn row_in_form(row: usize) -> bool {
    row < 4
}

/// What the AUTORZY screen says — only what this repository can say
/// truly of the game's making: its own name, the house and the year
/// its records and provenance name (docs/provenance.md, the year as
/// the dated JOURNAL entry of 2026-12-02). The 1996 developers' own
/// names are carried by no record here, so the screen claims none.
pub const CREDITS_LINES: [&str; 3] = ["LEW LEON", "LONGSOFT", "ROK 1996"];
/// The lines' rows, centred by the drawer on the picture's own middle.
pub const CREDITS_ROWS: [i32; 3] = [64, 96, 124];
/// The middle the credits lines centre on.
pub const CREDITS_CENTER_X: i32 = 160;

/// The ask the pointer holds or a click answers: one of the standing
/// arrows — by its position in the standing list, the same index space
/// the keyboard's cursor uses — or one corner word. One ask, whichever
/// of the two inputs named it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    Arrow(usize),
    Corner(usize),
    /// A row of the options screen, by its index in [`OPTION_ITEMS`].
    Item(usize),
}

/// Where the corner words fall back to when their records are not —
/// the same four places the records' own anchors name (THE ENGINE'S
/// OWN only for that fallback; `the_fallback_places_stand_on_the_map`
/// keeps them inside).
pub const FALLBACK_WORD_SPOTS: [[i32; 2]; 4] = [[8, 4], [255, 3], [4, 180], [260, 183]];

/// Where a NAME label falls back to when the chapter's record is not —
/// one per chapter the map may come to have, in the sea clear of the
/// islands (THE ENGINE'S OWN, for that fallback alone: where the record
/// IS, its own anchor places the arrow and name and this table is never
/// asked). The eleventh is the last the container carries; the twelfth
/// is the scope's last chapter, listed here so a catalog that reaches
/// it has a place before any record does.
pub const FALLBACK_ARROW_SPOTS: [[i32; 2]; 12] = [
    [79, 17],   // the first chapter's, at the spot its own record names
    [112, 8],   // the green isle, upper edge
    [172, 4],   // the rocky isle, upper edge
    [196, 22],  // the coral isle, left edge
    [96, 150],  // the ice isle, lower edge
    [96, 92],   // the ice isle, upper edge
    [286, 96],  // the open sea right of the map
    [244, 96],  // the sea below the coral isle
    [272, 10],  // the far rock at the corner
    [8, 96],    // the open sea left of the map
    [150, 172], // the lower shore's sand
    [40, 130],  // the open water at the lower left, the twelfth's
];

/// One picture this engine has drawn or decoded for the map: RGBA pixels
/// with the anchor the original's records registered it by (0,0 for
/// anything this module draws itself). `flow` uploads these; nothing here
/// touches a GPU.
#[derive(Debug, Clone, PartialEq)]
pub struct Composed {
    pub rgba: Vec<u8>,
    pub w: usize,
    pub h: usize,
    pub anchor: [i32; 2],
}

/// A corner word: the plain variant and the one the original ships for
/// the selection (the .SEQ records carry the normal/emphasized pair —
/// the only selection animation the records hold).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct WordArt {
    pub plain: Option<Composed>,
    pub emphasis: Option<Composed>,
}

/// A value a switch may show, as the block carries it: two words, each
/// in the record's plain and emphasized frame. `TRUDN.SEQ` is the
/// difficulty pair (trudny, łatwy) and `TAKNIE.SEQ` the yes/no pair
/// (nie, tak) — one record per value KIND, four frames each, the
/// emphasized variant being the one the original showed on the row the
/// ask stood on (read from the records 2026-12-02; the frame order is
/// pinned by `the_option_words_are_the_pairs_the_form_asks_for`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ValueArt {
    pub off: Option<WordArt>,
    pub on: Option<WordArt>,
}

/// The screen's value words, one per value KIND the records carry —
/// never one per row, because the original reuses its words exactly as
/// it reuses its lettering: the difficulty row reads the difficulty
/// pair, and the gamepad row — and the engine's row below it — read
/// the yes/no pair. The two sound rows read neither: the form carries
/// their bars, and [`Art::slider`] their knob. Every part is optional:
/// where a record is not, that row speaks with the sheet's words
/// ([`OPTION_ON`], [`OPTION_OFF`]) like every other missing picture.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Values {
    /// `TRUDN.SEQ` — trudny / łatwy.
    pub difficulty: ValueArt,
    /// `TAKNIE.SEQ` — nie / tak.
    pub yes_no: ValueArt,
}

/// The map stands one arrow per chapter it HAS: the chapters the
/// container carries in order from `LEVEL01.SEQ`, and any the catalog
/// lists beyond them. The container runs to `LEVEL11`; the twelfth
/// chapter of the scope has no arrow record, and the probe stops there
/// (the container's own limit — cross-checked against the records
/// 2026-12-02, `the_map_records_are_the_pictures_the_menu_claims`).
/// The probe bound is the scope's chapter count, so a fuller container
/// would still be read; a listed level is never hidden.
pub const MAX_CHAPTER_RECORDS: usize = 24;

/// A held arrow's press: the picture gives way by this many map px —
/// a button's own press is the move down, not a change of colour
/// (asked 2026-12-02: "hold on arrow shouldnt change color, should
/// give pressed effect"). The record's own second pose is a grey
/// repainting of the arrow, not a moved one, so the engine authors
/// the move and keeps every colour the records painted.
pub const PRESS_SHIFT: [i32; 2] = [0, 1];

/// A chapter arrow, exactly as its record carries it: the standing
/// pose, the START pose (its frame 1 — the arrow with the invitation
/// word drawn into it), and the level's own cursive name. The record's
/// frame 2 is read and dropped: it is the record's own answer to a
/// held arrow, but it is painted in its palette's greys — for the
/// first chapters even frame 0's shape unchanged — a recolour, and the
/// owner asked that a pressed arrow not change colour at all ("hold on
/// arrow shouldnt change color, should give pressed effect",
/// 2026-12-02; measured in `the_records_second_pose_is_a_repaint_not_a_move`).
/// The map's press is a position shift instead
/// ([`PRESS_SHIFT`], drawn by `Game::arrow_base`).
/// Every frame keeps its own record anchor, which IS its place on the
/// map — the map needs no spots of its own for these.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ArrowArt {
    pub pose: Option<Composed>,
    pub start: Option<Composed>,
    pub name: Option<Composed>,
}

/// The map's authored pictures, read from the `MENU` block of the
/// game's own `ANIMACJE` container. Every part is optional: a game that
/// cannot read one draws that part plain (`flow::frame_menu`), and says
/// so once.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Art {
    /// `BACK.PCX` — the island map itself, the whole frame's ground.
    pub back: Option<(Vec<u8>, usize, usize)>,
    /// The corner words, one per `CORNERS` entry.
    pub words: Vec<WordArt>,
    /// The chapter arrows and names, one per chapter the map HAS: index
    /// `i` is `LEVEL{i+1:02}.SEQ`, the record for the (i+1)-th chapter.
    /// The container carries the chains through `LEVEL11` — the
    /// twelfth chapter of the scope has no arrow record, and the probe
    /// stops at the first chapter whose record is not; a chapter the
    /// records do not carry but the catalog lists is a `None` slot, and
    /// its arrow falls back to a label at `FALLBACK_ARROW_SPOTS`.
    pub arrows: Vec<Option<ArrowArt>>,
    /// `OPTIONS.PCX` — the full-screen plate the block carries for the
    /// corner screens (`Screen::Opcje`, `Screen::Autorzy`). Read with
    /// its OWN palette tail: it is a whole picture, not a decoupage.
    pub options: Option<(Vec<u8>, usize, usize)>,
    /// `OPCJEBK.SEQ` — the OPCJE screen's own FORM: its title, its
    /// four labels and its two slider tracks, one composed picture
    /// standing where its own anchor says (39,4). This is what made our
    /// options screen look nothing like the original's: the original
    /// spells its form, we were spelling ours ([`OPTION_ROWS`]).
    pub form: Option<Composed>,
    /// The value words the rows show (`TRUDN.SEQ`, `TAKNIE.SEQ`) and
    /// the screen's two bottom words (`PLOK.SEQ` = OK, `ANULUJ.SEQ` =
    /// ANULUJ).
    pub values: Values,
    pub ok: WordArt,
    pub cancel: WordArt,
    /// `SCROLL.SEQ` — the knob the form's two volume bars move with
    /// (asked 2026-12-02: "audio isnt on/off there are sliders to
    /// change volume"). Two frames, plain then emphasized, like every
    /// word record — and the one record of the block anchored INSIDE
    /// itself: its anchor is its own middle, so it is the picture you
    /// stand at a spot rather than by a corner. `flow::draw_slider`
    /// stands it at the bar's filled edge.
    pub slider: WordArt,
    /// The authored labels for rows no record spells, read from
    /// [`AUTHORED_LABEL_ROOT`], one per option row (`None` except where
    /// [`AUTHORED_LABELS`] names a picture for that row).
    pub options_labels: Vec<Option<(Vec<u8>, usize, usize)>>,
    /// `MOUSE.SEQ` — the pointer the original drew for the map's mouse.
    pub pointer: Option<Composed>,
}

/// Read the map's records from `<data>/ANIMACJE`. Nothing here is a
/// failure worth stopping a launch for: an absent container, an absent
/// block, an undecodable record all answer the same way — that part
/// stands without its art, and the layout still counts: `words` always
/// carries one entry per offered corner and `arrows` one per chapter
/// the map HAS — every chapter the container carries in order, plus
/// any the catalog lists beyond them — each `None` where no art was
/// read. The palette is `BACK.PCX`'s own tail:
/// the block's records carry none, and the map is drawn with exactly
/// that palette, so the words' greens and the arrows' reds are the
/// records'. `OPTIONS.PCX` is read with its OWN palette: it is a whole
/// plate, not a picture cut out of one.
pub fn read_art(data: &Path, catalog_len: usize) -> Art {
    let mut art = Art { words: CORNERS.iter().map(|_| WordArt::default()).collect(), ..Art::default() };
    // The authored labels come first: they belong to the repository, not
    // to the container, and a game with no records still shows them.
    read_authored_at(Path::new(AUTHORED_LABEL_ROOT), &mut art);
    let Ok(bytes) = std::fs::read(data.join("ANIMACJE")) else {
        art.arrows = (0..catalog_len).map(|_| None).collect();
        return art;
    };
    let Ok(container) = llrs::Container::parse(&bytes) else {
        art.arrows = (0..catalog_len).map(|_| None).collect();
        return art;
    };
    let Some(block) = container.find("MENU") else {
        art.arrows = (0..catalog_len).map(|_| None).collect();
        return art;
    };
    let Ok(records) = container.block(block) else {
        art.arrows = (0..catalog_len).map(|_| None).collect();
        return art;
    };
    let find = |name: &str| -> Option<Vec<u8>> {
        let rec = records.iter().find(|r| r.id != 0 && r.name.as_deref() == Some(name))?;
        container.payload(rec).ok().map(|p| p.to_vec())
    };
    // The map has one arrow per chapter it HAS: every chapter the
    // container carries in order from LEVEL01, and the catalog's count
    // too, whichever is more — a listed level never goes unarrowed, and
    // an uncompiled chapter the record carries stands on its own art.
    art.arrows = (0..chapter_count(&find).max(catalog_len)).map(|_| None).collect();
    let Some(palette) = read_back(&find, &mut art) else { return art };
    read_words(&find, &mut art, &palette);
    read_arrows(&find, &mut art, &palette);
    read_options(&find, &mut art);
    read_screen_words(&find, &mut art, &palette);
    read_pointer(&find, &mut art, &palette);
    art
}

/// How many chapter chains the block carries, counted from `LEVEL01`
/// and stopping at the first whose record is not (the container runs to
/// `LEVEL11`; the bound is the scope's ceiling, not the records').
fn chapter_count(find: &impl Fn(&str) -> Option<Vec<u8>>) -> usize {
    (1..=MAX_CHAPTER_RECORDS).take_while(|i| find(&format!("LEVEL{i:02}.SEQ")).is_some()).count()
}

/// The map's own backdrop, and with it the palette every other picture
/// on it uses: `BACK.PCX`'s own tail. `None` when that record is not
/// there or will not decode — then no picture stands with art.
fn read_back(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art) -> Option<Vec<[u8; 3]>> {
    let payload = find("BACK.PCX")?;
    let img = pcx::PcxImage::decode(&payload).ok()?;
    art.back = Some((pcx_rgba(&img), img.width, img.height));
    Some(Vec::from_iter(img.palette.chunks(3).map(|c| [c[0], c[1], c[2]])))
}

/// The corner words, one entry per offered corner, each `None` where no
/// art was read. A word's frames are complete pictures, not a delta
/// chain — the probe of 2026-12-02 drew the first one whole and the
/// second the same word emphasized; that second variant is what the
/// original used for the selection.
fn read_words(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art, palette: &[[u8; 3]]) {
    for (i, c) in CORNERS.iter().enumerate() {
        let Some(payload) = find(c.record()) else { continue };
        let Ok(blob) = seq::SeqBlob::parse(&payload) else { continue };
        art.words[i].plain = compose(&blob, blob.frames(), |k| k == 0, palette);
        art.words[i].emphasis = compose(&blob, blob.frames(), |k| k > 0, palette);
    }
}

/// One entry per catalog level, each `None` where no art was read. A
/// chapter's record is the (i+1)-th, the name the container's own index
/// carries; its four frames are the arrow, the arrow carrying the
/// invitation word, a second pose, and the level's own cursive name —
/// each anchored at its own place on the map (measured against the
/// records and the reference recordings of the menu, 2026-12-02;
/// `the_map_records_are_the_pictures_the_menu_claims` keeps that
/// reading pinned).
fn read_arrows(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art, palette: &[[u8; 3]]) {
    for (i, slot) in art.arrows.iter_mut().enumerate() {
        let Some(payload) = find(&format!("LEVEL{:02}.SEQ", i + 1)) else { continue };
        let Ok(blob) = seq::SeqBlob::parse(&payload) else { continue };
        let frame = |k: usize| compose(&blob, blob.frames(), |n| n == k, palette);
        // Frame 2 is not read: it is a grey repainting of the arrow
        // (the why is ArrowArt's own doc); the press is a move.
        *slot = Some(ArrowArt { pose: frame(0), start: frame(1), name: frame(3) });
    }
}

/// The map's own mouse pointer, its first frame.
fn read_pointer(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art, palette: &[[u8; 3]]) {
    if let Some(payload) = find("MOUSE.SEQ")
        && let Ok(blob) = seq::SeqBlob::parse(&payload)
    {
        art.pointer = compose(&blob, blob.frames(), |k| k == 0, palette);
    }
}

/// The screens' plate: `OPTIONS.PCX`, the block's own full picture,
/// read with its own palette tail — it is a whole screen, not a
/// decoupage cut from the map's palette.
fn read_options(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art) {
    let Some(payload) = find("OPTIONS.PCX") else { return };
    let Ok(img) = pcx::PcxImage::decode(&payload) else { return };
    art.options = Some((pcx_rgba(&img), img.width, img.height));
}

/// The one authored art the screens carry: `art/authored/`'s PNG for
/// the fifth row's label, the word the block has no record for. The
/// owner authored it (2026-12-02, over the OPCJE screen: "here is
/// tekst for option WSZYSTKO, find way to convert it to png without
/// background"); it is repository content, tracked and recorded in
/// docs/provenance.md, never cooked. The root is the working directory,
/// the same in-repo default `config/` and `assets_cooked/` are, and a
/// game run from elsewhere simply shows the sheet's word instead.
pub const AUTHORED_LABEL_ROOT: &str = "art/authored";
/// Which row is the engine's own — the one the form spells no label
/// for. [`AUTHORED_LABELS`] names its rows by this index.
pub const ENGINE_ROW: usize = 4;
/// (row, word, file): the label, per ROW, that the repository authors.
pub const AUTHORED_LABELS: [(usize, &str, &str); 1] = [(ENGINE_ROW, "WSZYSTKIE POZIOMY", "wszystkie-poziomy.png")];

/// The options' authored labels, read from `art/authored/` beside the
/// rest of the screen's words: one entry per OPTION ROW (the vector a
/// drawer indexes by row, `None` on every row the repository authors
/// nothing for and on any row whose file is not — that row then speaks
/// with the sheet's words, as everywhere a picture is not).
fn read_authored_at(root: &Path, art: &mut Art) {
    art.options_labels = (0..OPTION_ITEMS.len())
        .map(|row| {
            let (_, _, file) = AUTHORED_LABELS.into_iter().find(|(r, _, _)| *r == row)?;
            let path = root.join(file);
            let img = image::ImageReader::open(&path).ok()?.with_guessed_format().ok()?.decode().ok()?.to_rgba8();
            let (w, h) = (img.width() as usize, img.height() as usize);
            Some((img.into_raw(), w, h))
        })
        .collect();
    // A tracked file that fails to read is a bug, not a missing record:
    // say so once. (A clone without the file at all stays silent, as
    // every missing picture does.)
    for (row, _, file) in AUTHORED_LABELS {
        if art.options_labels[row].is_none() && root.join(file).exists() {
            log::warn!("the authored label {file} is there but did not read");
        }
    }
}

/// The OPCJE screen's own words, every one of them the block's record:
/// `OPCJEBK.SEQ` is the form (one frame, a whole panel of lettering),
/// `TRUDN.SEQ`/`TAKNIE.SEQ` are the value pairs, `PLOK.SEQ`/`ANULUJ.SEQ`
/// the two bottom words. A value record is four frames — two words,
/// each plain then emphasized, the pairs read in the record's own order
/// (pinned against the frames 2026-12-02); a word record is two frames,
/// plain then emphasized, exactly like the corner words. Nothing here
/// is required: an absent record leaves that row to the sheet's words.
fn read_screen_words(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art, palette: &[[u8; 3]]) {
    if let Some(payload) = find("OPCJEBK.SEQ")
        && let Ok(blob) = seq::SeqBlob::parse(&payload)
    {
        art.form = compose(&blob, blob.frames(), |k| k == 0, palette);
    }
    let pair = |name: &str| -> ValueArt {
        let Some(payload) = find(name) else { return ValueArt::default() };
        let Ok(blob) = seq::SeqBlob::parse(&payload) else { return ValueArt::default() };
        let one = |plain: usize, emph: usize| WordArt {
            plain: compose(&blob, blob.frames(), |k| k == plain, palette),
            emphasis: compose(&blob, blob.frames(), |k| k == emph, palette),
        };
        let frames = blob.frames().len();
        ValueArt { off: Some(one(0, 1)), on: if frames >= 4 { Some(one(2, 3)) } else { None } }
    };
    art.values.difficulty = pair("TRUDN.SEQ");
    art.values.yes_no = pair("TAKNIE.SEQ");
    let word = |name: &str| -> WordArt {
        let Some(payload) = find(name) else { return WordArt::default() };
        let Ok(blob) = seq::SeqBlob::parse(&payload) else { return WordArt::default() };
        WordArt {
            plain: compose(&blob, blob.frames(), |k| k == 0, palette),
            emphasis: compose(&blob, blob.frames(), |k| k > 0, palette),
        }
    };
    art.ok = word("PLOK.SEQ");
    art.cancel = word("ANULUJ.SEQ");
    art.slider = word("SCROLL.SEQ");
}

/// The PCX's pixels through its own palette — the menu's palette.
fn pcx_rgba(img: &pcx::PcxImage) -> Vec<u8> {
    let pal: Vec<[u8; 3]> = img.palette.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    let mut rgba = vec![0u8; img.indices.len() * 4];
    for (i, &idx) in img.indices.iter().enumerate() {
        let [r, g, b] = pal[idx as usize];
        rgba[i * 4] = r;
        rgba[i * 4 + 1] = g;
        rgba[i * 4 + 2] = b;
        rgba[i * 4 + 3] = 255;
    }
    rgba
}

/// Normalize the chosen frames of one record into ONE picture. A frame
/// is rasterized and placed at `pixel − anchor` — the same subtraction
/// the whole renderer obeys for placed art (docs/engine-conventions.md
/// §Sprite anchors are subtracted) — and the picture keeps that anchor
/// origin in `Composed::anchor` so it lands on the map where the record
/// would have landed it. Chosen frames only ever overlap for a word's
/// variants today; the union keeps that harmless.
fn compose(
    blob: &seq::SeqBlob<'_>,
    frames: &[seq::SeqFrame],
    take: impl Fn(usize) -> bool,
    palette: &[[u8; 3]],
) -> Option<Composed> {
    let mut placed: Vec<(i32, i32, u8)> = Vec::new();
    for (i, f) in frames.iter().enumerate() {
        if !take(i) {
            continue;
        }
        let Ok(raster) = blob.render(f) else {
            continue;
        };
        let [ax, ay] = f.anchor.unwrap_or([0, 0]);
        for y in 0..raster.height {
            for x in 0..raster.width {
                let p = y * raster.width + x;
                if raster.mask[p] != 0 {
                    placed.push((x as i32 - ax, y as i32 - ay, raster.indices[p]));
                }
            }
        }
    }
    if placed.is_empty() {
        return None;
    }
    let min_x = placed.iter().map(|(x, _, _)| *x).min()?;
    let min_y = placed.iter().map(|(_, y, _)| *y).min()?;
    let w = (placed.iter().map(|(x, _, _)| *x).max()? - min_x + 1) as usize;
    let h = (placed.iter().map(|(_, y, _)| *y).max()? - min_y + 1) as usize;
    let mut rgba = vec![0u8; w * h * 4];
    for (x, y, idx) in placed {
        let [r, g, b] = palette[idx as usize];
        let p = ((y - min_y) as usize * w + (x - min_x) as usize) * 4;
        rgba[p] = r;
        rgba[p + 1] = g;
        rgba[p + 2] = b;
        rgba[p + 3] = 255;
    }
    Some(Composed { rgba, w, h, anchor: [-min_x, -min_y] })
}

/// The map's letter sheet, authored HERE for the fallback the module's
/// head names: where the records carry a word, that word IS the map's
/// and this sheet is never asked. A 5×7 grid per glyph (rows top to
/// bottom, the high bit of each row the leftmost column), for the words
/// the map must still say without its records — the levels' own names
/// as the catalog writes them and the invitation word. It draws
/// uppercase only; anything it has no grid for is a space.
pub const INVITATION: &str = "START";

/// The letter grids, one per row bit — A–Z, 0–9, `.` and `-`, and the
/// space last. Authored by this engine; a label of only these letters
/// is what `label` draws.
const FONTS: [(char, [u8; 7]); 39] = [
    ('A', [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11]),
    ('B', [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E]),
    ('C', [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E]),
    ('D', [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E]),
    ('E', [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F]),
    ('F', [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10]),
    ('G', [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F]),
    ('H', [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11]),
    ('I', [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E]),
    ('J', [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C]),
    ('K', [0x11, 0x11, 0x12, 0x1C, 0x12, 0x11, 0x11]),
    ('L', [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F]),
    ('M', [0x11, 0x11, 0x15, 0x15, 0x11, 0x11, 0x11]),
    ('N', [0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11]),
    ('O', [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E]),
    ('P', [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10]),
    ('Q', [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D]),
    ('R', [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11]),
    ('S', [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E]),
    ('T', [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04]),
    ('U', [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E]),
    ('V', [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04]),
    ('W', [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A]),
    ('X', [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11]),
    ('Y', [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04]),
    ('Z', [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F]),
    ('0', [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E]),
    ('1', [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E]),
    ('2', [0x0E, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1F]),
    ('3', [0x1F, 0x01, 0x02, 0x06, 0x01, 0x11, 0x0E]),
    ('4', [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02]),
    ('5', [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E]),
    ('6', [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E]),
    ('7', [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08]),
    ('8', [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E]),
    ('9', [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C]),
    ('.', [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C]),
    ('-', [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00]),
    (' ', [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]),
];

/// A label's pixels: the word `text` in the sheet above, at the given
/// pixel scale, white ink on nothing. The map draws the levels' names
/// and the invitation; no other words are this engine's to say.
pub fn label(text: &str, scale: usize) -> Option<Composed> {
    let scale = scale.max(1);
    let chars: Vec<usize> = text
        .chars()
        .map(|c| {
            let up = c.to_ascii_uppercase();
            FONTS.iter().position(|(g, _)| *g == up).unwrap_or(FONTS.len() - 1)
        })
        .collect();
    if chars.is_empty() {
        return None;
    }
    let cw = 6 * scale; // 5 px of grid + one px between
    let w = cw * chars.len() - scale;
    let h = 7 * scale;
    let mut rgba = vec![0u8; w * h * 4];
    for (gi, &fi) in chars.iter().enumerate() {
        let rows = FONTS[fi].1;
        for (ry, row) in rows.iter().enumerate() {
            for cx in 0..5usize {
                if row & (1 << (4 - cx)) != 0 {
                    let px = gi * cw + cx * scale;
                    for sy in 0..scale {
                        let p = ((ry * scale + sy) * w + px) * 4;
                        rgba[p] = 255;
                        rgba[p + 1] = 255;
                        rgba[p + 2] = 255;
                        rgba[p + 3] = 255;
                    }
                }
            }
        }
    }
    Some(Composed { rgba, w, h, anchor: [0, 0] })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The chain is exactly the three named screens, in the named
    /// order, and only files that exist join it. Pinned with a
    /// fixture of NAMES, not with the game's bytes: which files join
    /// the chain, in what order, and what a missing one does is a law
    /// of this module, and it holds whether or not anyone here has a
    /// copy of 1996 on disk. (The bytes themselves are
    /// `ll_format`'s decode pins, and what a launch with no chain
    /// does is `a_launch_without_boot_screens_opens_on_the_menu`.)
    #[test]
    fn the_boot_chain_is_the_named_screens_that_exist() {
        let empty = std::env::temp_dir().join("leo-no-such-boot-dir");
        assert!(chain(&empty).is_empty(), "no files, no chain");
        let dir = std::env::temp_dir().join("leo-boot-chain");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a fixture dir");
        // Written out of order on purpose, with a film the game does
        // not boot with (`ZARIA1.IS` — a LEVEL's ending, in a level
        // bundle) among them: the chain is a name list, not a
        // directory listing.
        for name in ["INTRO_P.IS", "ZARIA1.IS", "PRAWA.IS", "LOGO.IS"] {
            std::fs::write(dir.join(name), b"").expect("a fixture file");
        }
        let names = |dir: &std::path::Path| -> Vec<String> {
            chain(dir).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect()
        };
        assert_eq!(
            names(&dir),
            ["LOGO.IS", "PRAWA.IS", "INTRO_P.IS"],
            "the company first, then the rights, then the intro — the order the user set on 2026-12-02 and this \
             repository pins as its own"
        );
        // One screen absent: skipped, not fatal, and the others keep
        // their order — the same law as a level bundle with no card.
        std::fs::remove_file(dir.join("PRAWA.IS")).expect("drop one");
        assert_eq!(names(&dir), ["LOGO.IS", "INTRO_P.IS"], "a boot screen that is not there is passed over");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The cursor stays on the list at any count and wraps at both
    /// ends — one level does not move, two toggle, three cycle. The
    /// same law walks the arrows and the corner words alike.
    #[test]
    fn the_cursor_stays_on_the_list_and_wraps() {
        assert_eq!(move_cursor(1, 0, true), 0);
        assert_eq!(move_cursor(1, 0, false), 0);
        assert_eq!(move_cursor(2, 0, false), 1);
        assert_eq!(move_cursor(2, 1, false), 0, "past the last, the first");
        assert_eq!(move_cursor(2, 0, true), 1, "before the first, the last");
        let mut at = 0;
        for _ in 0..4 {
            at = move_cursor(3, at, false);
        }
        assert_eq!(at, 1, "three levels cycle");
    }

    fn slugs(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("lvl-{i}")).collect()
    }

    /// The map's map of progress: the first level stands whether or not
    /// anything is finished, and only a FINISHED level opens the arrow
    /// after it — a prefix, one level at a time, exactly the catalog's
    /// order.
    #[test]
    fn finishing_a_level_unlocks_the_next_arrow() {
        let three = slugs(3);
        let p = Progress::default();
        assert_eq!(unlocked(&three, &p.won), 1, "the first level always stands");
        let mut p = Progress::default();
        p.start("lvl-0");
        p.win("lvl-0", Some(3));
        assert_eq!(unlocked(&three, &p.won), 2, "the win opens the next");
        let mut p = p.clone();
        p.win("lvl-1", Some(3));
        assert_eq!(unlocked(&three, &p.won), 3, "and the next");
        p.win("lvl-2", Some(3));
        assert_eq!(unlocked(&three, &p.won), 3, "never past what is listed");
        // Started-but-not-won does NOT open the next: the ending, not
        // the visit, is what unlocks.
        let mut p = Progress::default();
        p.start("lvl-0");
        p.start("lvl-1"); // via a restart through a win-less chain
        assert_eq!(unlocked(&three, &p.won), 1, "the ending, not the visit, is what unlocks");
    }

    /// THE MAP STANDS THE RUN'S WAY (asked 2026-12-02: "all arrows
    /// should be visible only with that param/option unlock all"),
    /// which RETRACTS the same day's earlier shape ("rest of arrows to
    /// rest of levels (even for now not implemented)"): a fresh run
    /// stands ONE arrow — the first chapter, always reachable — and
    /// each finished chapter stands the arrow after it, never past what
    /// the game lists. The temporary launch-word `unlock_all` stands
    /// EVERY chapter the map carries, and compiles nothing: an unlisted
    /// chapter still answers that it is not built. The answers keep
    /// their law, and so does the invitation word — one arrow rides it
    /// until the run begins a level, and none after.
    #[test]
    fn the_map_stands_the_reached_chapters_and_the_word_stands_all() {
        let two = slugs(2);
        let p = Progress::default();
        assert_eq!(
            stands(11, &two, &p, false),
            [0],
            "a fresh run stands one arrow: the first chapter, always reachable"
        );
        let mut won = Progress::default();
        won.win("lvl-0", Some(3));
        assert_eq!(stands(11, &two, &won, false), [0, 1], "the finished chapter stands the arrow after it");
        let mut both = won.clone();
        both.win("lvl-1", Some(2));
        assert_eq!(stands(11, &two, &both, false), [0, 1], "never past what the game lists");
        assert_eq!(
            stands(11, &two, &p, true),
            (0..11).collect::<Vec<usize>>(),
            "the unlock-all word stands every chapter the map carries"
        );
        assert_eq!(stands(0, &two, &p, true), Vec::<usize>::new(), "a map that carries no chapters stands none");
        assert_eq!(answer(0, &two, &p, false), Answer::Play(0), "the first chapter answers");
        assert_eq!(answer(1, &two, &p, false), Answer::Locked, "the second waits for the first to end");
        assert_eq!(answer(2, &two, &p, false), Answer::Unbuilt, "the third is not compiled yet");
        // A win opens the way, chapter by chapter — the ending, not the
        // visit (the law `finishing_a_level_unlocks_the_next_arrow` keeps).
        let mut won = Progress::default();
        won.win("lvl-0", Some(3));
        assert_eq!(answer(1, &two, &won, false), Answer::Play(1), "the win opens the next");
        // The launch's temporary word: every listed chapter answers for
        // this run, and an unbuilt chapter still does not.
        assert_eq!(answer(1, &two, &p, true), Answer::Play(1), "unlock-all opens the listed ones");
        assert_eq!(answer(2, &two, &p, true), Answer::Unbuilt, "it compiles nothing");
        // The invitation word, unchanged in law: the one arrow of a run
        // that has played nothing, and no word once it has.
        assert_eq!(invitation(&two, &p, false), Some(0), "the word rides the first un-started chapter");
        let mut begun = Progress::default();
        begun.start("lvl-0");
        assert_eq!(invitation(&two, &begun, false), None, "a run that has played shows no word");
        assert_eq!(invitation(&[], &p, false), None, "no level to invite to, no word");
        assert_eq!(
            invitation(&two, &p, true),
            None,
            "the unlock-all word silences the invitation: a run told it may play anywhere asks nothing"
        );
    }

    /// The map shows every corner its records carry — all four, in the
    /// picture's own order. Each is named by the original's own record
    /// and every one is answered (by an act or by a screen) — showing
    /// a corner is the records' law, answering it the engine's.
    #[test]
    fn the_map_shows_every_corner_it_has() {
        assert_eq!(CORNERS, [Corner::Wyjscie, Corner::Restart, Corner::Autorzy, Corner::Opcje]);
        for c in CORNERS {
            assert!(!c.record().is_empty() && c.record().ends_with(".SEQ"));
            assert!(!c.word().is_empty());
        }
    }

    /// Of the corners the map shows, every one is ANSWERED: `wyjscie`
    /// and `restart` by an immediate act, `opcje` and `autorzy` by the
    /// screen they open (asked 2026-12-02: "add rest of positions in
    /// options autors and options"). No corner is left waiting, and no
    /// answer claims a switch the engine does not keep.
    #[test]
    fn the_map_answers_every_corner_it_shows() {
        // The two that act, and the two that open their screens — all
        // four have an answer, none of them just waits.
        assert_eq!(Corner::Opcje.screen(), Some(Screen::Opcje));
        assert_eq!(Corner::Autorzy.screen(), Some(Screen::Autorzy));
        assert_eq!(Corner::Wyjscie.screen(), None, "wyjscie acts, it opens no screen");
        assert_eq!(Corner::Restart.screen(), None, "restart acts, it opens no screen");
        // The options the OPCJE screen lists are exactly the switches
        // the engine already keeps; the credits name only what its
        // records truly say.
        assert_eq!(OPTION_ITEMS, ["POZIOM TRUDNOSCI", "MUZYKA", "EFEKTY DZWIEKOWE", "JOYSTICK", "WSZYSTKIE POZIOMY"]);
        assert_eq!(CORNERS.iter().filter(|c| c.screen().is_some()).count(), 2);
    }

    /// The corner `RESTART` answers by setting the run's memory down:
    /// the game stands back at its FIRST LAUNCH — nothing begun, the
    /// map's one invitation up again ("if level is started at least
    /// once, start title should disapeard, clickin restart back game
    /// to first lauch state", asked 2026-12-02). So the word is the
    /// mark of a run that has played NOTHING, and only putting the run
    /// back to nothing brings it back.
    #[test]
    fn a_restart_brings_the_first_launch_back() {
        let two = slugs(2);
        let mut p = Progress::default();
        p.start("lvl-0");
        p.win("lvl-0", Some(3));
        assert!(p.ever_started(), "a played run shows no invitation word");
        assert_eq!(invitation(&two, &p, false), None, "its chapters stand named, the word gone");
        // The corner's whole answer: the run's memory set down again.
        let fresh = Progress::default();
        assert!(!fresh.ever_started(), "back at the beginning, nothing is begun");
        assert_eq!(invitation(&two, &fresh, false), Some(0), "the word rides the first arrow again");
    }

    /// THE LIVES CARRY (asked 2026-12-02: "if i finish zaria 1 with 2
    /// lives zaria 2 starts with 2 lives"). The chapter before this one
    /// in the catalog's order answers the number its ending left; the
    /// first chapter and a chapter whose predecessor was never finished
    /// answer nothing, which is the level's own number. A later ending
    /// writes its own number — "unless i again finish previous level
    /// with more lives".
    #[test]
    fn the_lives_an_ending_left_start_the_next_chapter() {
        let three = slugs(3);
        let mut p = Progress::default();
        assert_eq!(carry_for(&three, &p, "lvl-1", false), None, "an unfinished predecessor carries nothing");
        p.win("lvl-0", Some(2));
        assert_eq!(carry_for(&three, &p, "lvl-1", false), Some(2), "zaria 2 starts with the 2 lives zaria 1 ended on");
        assert_eq!(carry_for(&three, &p, "lvl-0", false), None, "the first chapter has no chapter before it");
        assert_eq!(carry_for(&three, &p, "lvl-2", false), None, "and a level two steps on carries nothing yet");
        assert_eq!(carry_for(&three, &p, "lvl-9", false), None, "a bundle the list does not carry carries nothing");
        // The number a chapter left is what its most recent ending
        // left: a run that plays the chapter again and ends on 4 lives
        // starts the next one on 4.
        p.win("lvl-0", Some(4));
        assert_eq!(carry_for(&three, &p, "lvl-1", false), Some(4), "the ending, latest, is what carries");
    }

    /// THE UNLOCK-ALL WORD STARTS EVERY CHAPTER AT THE SHIPPED NUMBER
    /// AND LEAVES THE SAVED ONES ALONE (asked 2026-12-02: "in case of
    /// unlock all i should have access to all levels with default 5
    /// lives, but after disable that option previously seved values
    /// should be returned not reset"): while the word stands no chapter
    /// reads a carry and no ending writes one; the numbers saved before
    /// the word are there again the moment it comes down.
    #[test]
    fn the_unlock_all_word_carries_no_lives_and_keeps_the_saved_ones() {
        let three = slugs(3);
        let mut p = Progress::default();
        p.win("lvl-0", Some(2));
        assert_eq!(carry_for(&three, &p, "lvl-1", true), None, "the word's runs start at the shipped count");
        // An ending seen under the word records the ending — the way to
        // the next chapter still opens — but writes no number.
        p.win("lvl-1", None);
        assert!(p.wins().contains(&"lvl-1".to_string()), "the ending itself still counts");
        assert_eq!(p.left_at("lvl-1"), None, "and it left no number");
        assert_eq!(carry_for(&three, &p, "lvl-2", false), None, "so the next chapter starts at the shipped count");
        assert_eq!(
            carry_for(&three, &p, "lvl-1", false),
            Some(2),
            "the number saved before the word stands again, unreset"
        );
    }

    /// THE MAP'S MEMORY IS WRITTEN DOWN AND COMES BACK (asked
    /// 2026-12-02: "when i exit game and back to them if i choose
    /// zaria 2 i should start with 2 lives"). The file is the game's
    /// own record: written at the run's edges, read back at its start,
    /// and a file that is not there or cannot be read answers with a
    /// fresh memory — a game whose save is broken starts at its
    /// beginning, exactly as a map with no art draws plain.
    #[test]
    fn the_maps_memory_is_written_down_and_comes_back() {
        let dir = std::env::temp_dir().join("leo-map-memory-test");
        let path = dir.join("progress.ron");
        let _ = std::fs::remove_file(&path);
        let three = slugs(3);
        let mut p = Progress::default();
        p.start("lvl-0");
        p.win("lvl-0", Some(2));
        p.write_to(&path).expect("the memory writes, making its directory");
        let back = Progress::read_from(&path);
        assert_eq!(back.wins(), &["lvl-0".to_string()], "the finished chapters come back");
        assert_eq!(back.left_at("lvl-0"), Some(2), "and the lives their endings left");
        assert_eq!(
            carry_for(&three, &back, "lvl-1", false),
            Some(2),
            "so a new process carries them into the next chapter"
        );
        assert_eq!(invitation(&three, &back, false), None, "a run that has played shows no invitation word");
        // A memory that is not there, and a memory that is not a memory.
        let missing = dir.join("nothing.ron");
        assert_eq!(Progress::read_from(&missing).wins(), &[] as &[String], "no file: the run stands at its beginning");
        std::fs::write(&missing, "this is not the map's memory").expect("the broken file writes");
        assert_eq!(Progress::read_from(&missing).wins(), &[] as &[String], "a file this engine cannot reads: the same");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Every FALLBACK place stands inside the map it is drawn on — the
    /// places this engine authors for the no-record case may be the
    /// engine's, but none of them may fall off the picture. Where the
    /// records ARE, their own anchors place the pictures instead.
    #[test]
    fn the_fallback_places_stand_on_the_map() {
        assert_eq!(FALLBACK_ARROW_SPOTS.len(), 12, "the eleven the container carries, plus the scope's twelfth");
        for [x, y] in FALLBACK_ARROW_SPOTS.iter().chain(FALLBACK_WORD_SPOTS.iter()) {
            assert!((0..BACK_W as i32).contains(x), "x {x} off the map");
            assert!((0..BACK_H as i32).contains(y), "y {y} off the map");
        }
    }

    /// The letter sheet answers every word the map has to say: the
    /// invitation and the names the shipped catalog writes (uppercase,
    /// digits, the dot). An unknown letter draws a gap, never a fail.
    #[test]
    fn the_sheet_draws_every_word_the_map_writes() {
        let start = label(INVITATION, 2).expect("the invitation draws");
        assert_eq!(start.w, (6 * 5 - 1) * 2, "five glyphs at the sheet's cell");
        assert_eq!(start.h, 14, "the 7-row grid at two px a row");
        assert!(start.rgba.iter().any(|p| *p > 0), "white ink, not an empty frame");
        let names: Vec<Composed> = ["ZARIA.01", "ENA.03", "KADMAR.07", "TUNGA2.12"]
            .iter()
            .map(|n| label(n, 2).unwrap_or_else(|| panic!("the name {n} does not draw")))
            .collect();
        assert!(names.iter().all(|n| n.rgba.iter().any(|p| *p > 0)));
    }

    // --- the authored pictures themselves, on the machine that has them ---

    /// The container the map is read from, in the order the tests are
    /// honest about (docs/testing-and-harness.md §Input roots): a local
    /// copy under `data/`, else the tree named by `$LL_CD`, else the
    /// reason this leg cannot run.
    fn container() -> Option<std::path::PathBuf> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let here = root.join("data/ANIMACJE");
        if here.is_file() {
            return Some(here);
        }
        if let Some(cd) = std::env::var_os("LL_CD").map(PathBuf::from) {
            let disc = cd.join("LEO/ANIMACJE");
            if disc.is_file() {
                return Some(disc);
            }
            eprintln!("skip: no ANIMACJE in the tree named by $LL_CD ({})", cd.display());
            return None;
        }
        eprintln!("skip: data/ANIMACJE is not carried here and $LL_CD names no original tree (docs/provenance.md)");
        None
    }

    /// The map's records are what the module says they are — and they
    /// place themselves. Asked of the container only where one is (the
    /// names, counts and places below are this repository's own pins
    /// against the records it reads, cross-checked 2026-12-02 against
    /// the records themselves and the reference recordings of the
    /// original menu): BACK is 320×200; every corner word carries its
    /// plain+emphasized pair and its composed anchor puts it at that
    /// corner of the picture; and the block carries the mouse pointer.
    /// The chapter chains and the screens' plate are the other half of
    /// the same reading — `the_map_carries_every_chapter_chain_and_the_
    /// plate`.
    #[test]
    fn the_map_records_are_the_pictures_the_menu_claims() {
        let Some(path) = container() else { return };
        let art = read_art(path.parent().unwrap(), 3);
        let (_, w, h) = art.back.as_ref().expect("the island map reads");
        assert_eq!((*w, *h), (BACK_W, BACK_H), "the map is its authored size");
        let at = |c: &Composed| (-c.anchor[0], -c.anchor[1]); // where a frame STANDS
        for (j, word) in art.words.iter().enumerate() {
            assert!(word.plain.is_some() && word.emphasis.is_some(), "{} carries its pair", CORNERS[j].word());
        }
        // The four corners of the picture, in the CORNERS order — the
        // places the original's own anchors name, not this engine's.
        let placed: Vec<(i32, i32)> = art.words.iter().map(|wd| at(wd.plain.as_ref().unwrap())).collect();
        assert!(placed[0].0 < 90 && placed[0].1 < 60, "wyjscie stands top-left, at {:?}", placed[0]);
        assert!(placed[1].0 > 200 && placed[1].1 < 60, "restart stands top-right, at {:?}", placed[1]);
        assert!(placed[2].0 < 90 && placed[2].1 > (h - 60) as i32, "autorzy stands bottom-left, at {:?}", placed[2]);
        assert!(placed[3].0 > 200 && placed[3].1 > (h - 60) as i32, "opcje stands bottom-right, at {:?}", placed[3]);
        assert!(art.pointer.is_some(), "the block carries its mouse pointer");
    }

    /// The fifth row's authored label is read FOR ITS ROW: the vector
    /// `read_authored_at` returns is indexed as the drawer indexes it —
    /// one entry per option row, the picture standing on the row the
    /// table names (2026-12-02: the shipped screen drew the sheet's
    /// word instead, because the row looked its label up by the label
    /// table's index. "wszystkie poziomy havent sprite"). The art is
    /// this repository's own, so this test needs no game records.
    #[test]
    fn the_authored_label_reads_for_the_row_that_asks_it() {
        let mut art = Art::default();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../art/authored");
        read_authored_at(&root, &mut art);
        assert_eq!(art.options_labels.len(), OPTION_ITEMS.len(), "one entry per option row");
        for (row, read) in art.options_labels.iter().enumerate() {
            let want = AUTHORED_LABELS.iter().any(|(r, _, _)| *r == row);
            assert_eq!(read.is_some(), want, "row {row} carries an authored label exactly when one is authored for it");
        }
        let Some((rgba, w, h)) = art.options_labels[ENGINE_ROW].as_ref() else {
            panic!("the engine's row has its authored label");
        };
        assert!(*w > *h * 6, "a WORD, wide lettering ({w}x{h})");
        assert!(rgba.chunks(4).any(|p| p[3] > 200), "and it paints");
    }

    /// The OPCJE screen is the records' own form, not the engine's
    /// picture of one (asked 2026-12-02: "options not looks like orginal
    /// game options"). What the block carries, pinned against it — this
    /// repository's own reading, cross-checked with the records the same
    /// day: `OPCJEBK.SEQ` is one composed panel standing at (39,4);
    /// `TRUDN.SEQ` and `TAKNIE.SEQ` carry four frames each — the two
    /// words of the pair, each plain then emphasized — and the pairs
    /// stand in the panel's own value column, the difficulty pair on the
    /// first row and the yes/no pair on the fourth; `PLOK.SEQ` and
    /// `ANULUJ.SEQ` are the screen's two bottom words at their own
    /// places. The frame ORDER is what this test is really for: rows
    /// 0..3 of the screen show one pair or the other, and a swapped pair
    /// would answer a switch with the wrong word.
    #[test]
    fn the_option_words_are_the_pairs_the_form_asks_for() {
        let Some(path) = container() else { return };
        let art = read_art(path.parent().unwrap(), 3);
        let stands = |c: &Composed| (-c.anchor[0], -c.anchor[1]);
        let middle = |c: &Composed| (stands(c).0 + c.w as i32 / 2, stands(c).1 + c.h as i32 / 2);

        // The form: one panel, its own title, labels and tracks.
        let form = art.form.as_ref().expect("the OPCJE form reads");
        assert_eq!((form.w, form.h), (242, 129), "the form is the panel the record draws");
        assert_eq!(stands(form), (39, 4), "and it stands where its own anchor says");

        // The form's labels are RIGHT-ALIGNED on one edge: measured
        // 2026-12-02, the letter ink of each of the four label lines
        // stops at frame column 147-148 — whatever the word's length —
        // and its last drawn mark is a colon (at most 4 px tall: two
        // dots), so every label ends a hand's width before the value
        // column at frame x=158 (screen 197). The fifth row's authored
        // label obeys that same edge.
        let green = |x: usize, y: usize| -> bool {
            let p = (y * form.w + x) * 4;
            let (r, g, b) = (form.rgba[p], form.rgba[p + 1], form.rgba[p + 2]);
            g > 150 && r < 120 && b < 120
        };
        for band in [48usize..66, 70..86, 89..107, 111..128] {
            let ink: Vec<usize> = (2..150).filter(|x| band.clone().any(|y| green(*x, y))).collect();
            let last = *ink.last().unwrap_or_else(|| panic!("the form spells a label in rows {band:?}"));
            assert!((145..=148).contains(&last), "its label ink ends at frame 146-148, not {last}");
            let tall = band.clone().filter(|y| green(last, *y)).count();
            assert!(tall <= 4, "and ends on a colon ({tall}px tall), as the record draws every label");
        }
        assert_eq!(OPTION_LABEL_EDGE[0], 39 + 148, "the edge the screen right-aligns its own label on is the form's");
        assert!(OPTION_LABEL_EDGE[0] + 9 < OPTION_VALUE_X, "and keeps the column clear");

        // The two value pairs, each four frames.
        for (kind, pair) in [("TRUDN", &art.values.difficulty), ("TAKNIE", &art.values.yes_no)] {
            for (which, word) in [("off", &pair.off), ("on", &pair.on)] {
                let word = word.as_ref().unwrap_or_else(|| panic!("{kind} carries its {which} word"));
                let (plain, em) = (
                    word.plain.as_ref().unwrap_or_else(|| panic!("{kind} {which} carries its plain frame")),
                    word.emphasis.as_ref().unwrap_or_else(|| panic!("{kind} {which} carries its emphasized frame")),
                );
                // The emphasized frame is the same word with its edge
                // thickened — one px wider on each side. That is what
                // makes frames 0/1 and 2/3 one word's pair, and 0..1 the
                // word the record put up first.
                assert_eq!(em.w, plain.w + 2, "{kind} {which}: the emphasized frame is the same word, outlined");
                assert_eq!(em.h, plain.h + 1, "{kind} {which}: and one px taller");
                assert!(stands(em).0 < stands(plain).0, "the outlined word keeps its centre");
            }
        }
        // Which word is which: the difficulty pair's first word is the
        // LONGER one ("trudny" over "łatwy"), the yes/no pair's first
        // the shorter ("nie" under "tak"). The widths are the records'.
        let d = &art.values.difficulty;
        let n = &art.values.yes_no;
        let w = |c: &Option<WordArt>| c.as_ref().unwrap().plain.as_ref().unwrap().w;
        assert!(w(&d.off) > w(&d.on), "the difficulty pair stands trudny first ({}, {})", w(&d.off), w(&d.on));
        assert!(w(&n.off) < w(&n.on), "the yes/no pair stands nie first ({}, {})", w(&n.off), w(&n.on));

        // Where they stand: the panel's value column, on the rows the
        // screen draws them on. One pair per kind, never per row — the
        // form reuses one column for every answer.
        let col = |c: &Composed| (-c.anchor[0]) >= 150 && (-c.anchor[0]) + c.w as i32 <= 290;
        let on_row = |c: &Composed, row: usize| (middle(c).1 - OPTION_ROWS[row][1]).abs() <= 1;
        for pair in [&d.off, &d.on] {
            let c = pair.as_ref().unwrap().plain.as_ref().unwrap();
            assert!(col(c), "the difficulty pair stands in the form's value column");
            assert!(on_row(c, 0), "on the difficulty row");
        }
        for pair in [&n.off, &n.on] {
            let c = pair.as_ref().unwrap().plain.as_ref().unwrap();
            assert!(col(c), "the yes/no pair stands in the same column");
            assert!(on_row(c, 3), "on the row the record was drawn for");
        }
        assert_eq!(value_pair(0), Some(ValueKind::Difficulty), "the form asks the difficulty pair for its first row");
        assert_eq!(value_pair(3), Some(ValueKind::YesNo), "and the yes/no pair for its fourth");
        assert_eq!(
            value_pair(4),
            Some(ValueKind::YesNo),
            "and the engine's own row reads the same pair as the gamepad row (asked 2026-12-02)"
        );
        assert!(!row_in_form(4), "the form spells four labels, not the fifth");

        // The two bottom words: their records' own places, which are the
        // places the screen stands them on.
        for (word, spot) in [(&art.ok, SCREEN_OK_ROW), (&art.cancel, SCREEN_CANCEL_ROW)] {
            let c = word.plain.as_ref().expect("the block carries the screen's bottom words");
            assert_eq!(middle(c), (spot[0], spot[1]), "{spot:?} is the middle the record stands its word at");
        }

        // The bars' knob. It is the one record of the block anchored
        // INSIDE itself: a positive anchor is a point of the picture,
        // and this one is the picture's own middle — the knob is a
        // thing the game stands AT a spot (the filled edge of its
        // bar), not by a corner.
        for which in [&art.slider.plain, &art.slider.emphasis] {
            let c = which.as_ref().expect("the block carries the bars' knob");
            assert!(c.anchor[0] > 0 && c.anchor[1] > 0, "the knob is anchored inside itself");
            let off = (c.anchor[0] * 2 - c.w as i32, c.anchor[1] * 2 - c.h as i32);
            assert!(off.0.abs() <= 3 && off.1.abs() <= 3, "and its anchor is its middle: {off:?} off");
        }
    }

    /// The other half of the reading: EVERY chapter the container
    /// carries stands on the map — the chains run LEVEL01…LEVEL11 and
    /// the reading counts them all, whatever the catalog happens to
    /// list. (The twelfth chapter of the scope has no arrow record;
    /// the probe stops at the records' end — this repository's own
    /// reading, cross-checked 2026-12-02.) Each chain is a four-frame
    /// arrow — arrow, arrow with the invitation word, a second pose,
    /// the level's own cursive name — each frame landing inside the
    /// map at its own anchor; and the block carries the screens'
    /// plate, a full-picture `OPTIONS.PCX`.
    #[test]
    fn the_map_carries_every_chapter_chain_and_the_plate() {
        let Some(path) = container() else { return };
        let art = read_art(path.parent().unwrap(), 3);
        let at = |c: &Composed| (-c.anchor[0], -c.anchor[1]); // where a frame STANDS
        assert_eq!(art.arrows.len(), 11, "the map has every chapter the records carry");
        for (i, chain) in art.arrows.iter().enumerate() {
            let chain = chain.as_ref().unwrap_or_else(|| panic!("chapter {} reads", i + 1));
            assert!(chain.pose.is_some() && chain.name.is_some(), "chapter {} carries its arrow and name", i + 1);
        }
        // The block carries the screens' plate too.
        let Some((_, ow, oh)) = art.options.as_ref() else { panic!("the OPTIONS.PCX plate reads") };
        assert_eq!((*ow, *oh), (BACK_W, BACK_H), "a full-screen plate, the picture's own size");
        // A whole chapter arrow, a START frame and a
        // WIDE name, all of them on the picture: the first chapter is
        // read through the same call a launch makes.
        let one = art.arrows.first().and_then(|a| a.as_ref()).expect("the chapter reads");
        for part in [&one.pose, &one.start, &one.name] {
            let c = part.as_ref().expect("a frame of the chapter chain");
            let (x, y) = at(c);
            assert!(
                x >= 0 && y >= 0 && x + c.w as i32 <= BACK_W as i32 && y + c.h as i32 <= BACK_H as i32,
                "the frame stands on the map"
            );
        }
        assert!(one.pose.as_ref().unwrap().w >= 16, "a whole arrow, not a speck");
        assert!(one.name.as_ref().unwrap().w > one.name.as_ref().unwrap().h * 3, "a NAME is wide lettering");
    }

    /// One frame of a chain, decoded to the facts the pin asks: the
    /// pixels it places in its anchor's space, how many of them are
    /// painted in the given greys of all it paints, and the shades.
    fn frame_paint(
        blob: &seq::SeqBlob<'_>,
        k: usize,
        greys: &[u8],
    ) -> (std::collections::HashSet<(i32, i32)>, usize, usize, std::collections::HashSet<u8>) {
        let f = &blob.frames()[k];
        let r = blob.render(f).expect("the frame renders");
        let a = f.anchor.unwrap_or([0, 0]);
        let mut pts = std::collections::HashSet::new();
        let mut idx = std::collections::HashSet::new();
        let (mut all, mut grey) = (0usize, 0usize);
        for y in 0..r.height as i32 {
            for x in 0..r.width as i32 {
                let p = (y as usize) * r.width + x as usize;
                if r.mask[p] != 0 {
                    pts.insert((x - a[0], y - a[1]));
                    let ix = r.indices[p];
                    idx.insert(ix);
                    all += 1;
                    grey += usize::from(greys.contains(&ix));
                }
            }
        }
        (pts, all, grey, idx)
    }

    /// A chapter chain's second pose — the record's own answer to a
    /// held arrow — is a REPAINING, not a move: measured 2026-12-02,
    /// every chain's frame 2 paints almost wholly in its palette's
    /// greys (87, 88, 89, 252), where the standing frame 0 paints no
    /// grey at all; and for the first four chapters its shape is frame
    /// 0's pixel for pixel. The owner asked that a pressed arrow
    /// change no colour ("hold on arrow shouldnt change color, should
    /// give pressed effect"), so the map reads no pressed pose: the
    /// press it draws is `PRESS_SHIFT`, a move, in the record's own
    /// colours.
    #[test]
    fn the_records_second_pose_is_a_repaint_not_a_move() {
        let Some(path) = container() else { return };
        let bytes = std::fs::read(&path).expect("the container is here");
        let c = llrs::Container::parse(&bytes).expect("the container parses");
        let recs = c.block(c.find("MENU").expect("the MENU block")).expect("the block reads");
        let greys = [87u8, 88, 89, 252];
        for i in 0..11 {
            let name = format!("LEVEL{:02}.SEQ", i + 1);
            let rec = recs
                .iter()
                .find(|r| r.name.as_deref() == Some(name.as_str()))
                .unwrap_or_else(|| panic!("{name} is here"));
            let blob = seq::SeqBlob::parse(c.payload(rec).expect("the payload")).expect("the chain parses");
            let (p0, _a0, _g0, i0) = frame_paint(&blob, 0, &greys);
            let (p2, a2, g2, _i2) = frame_paint(&blob, 2, &greys);
            assert!(i0.is_disjoint(&greys.into()), "{name}: the standing arrow paints no grey");
            assert!(g2 * 10 >= a2 * 9, "{name}: the record's second pose is painted in greys");
            if i < 4 {
                assert_eq!(p0, p2, "{name}: for the first chapters it does not even move — a repain alone");
            }
        }
    }

    /// The same reading the game runs — through `read_art`, from the
    /// directory an actual launch would carry — with no container at
    /// all: no part has art, but the layout still counts, and nothing
    /// fails. The drawing's law needs no art to hold.
    #[test]
    fn the_map_stands_without_its_art_when_the_container_is_not() {
        let art = read_art(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../no-such-tree"), 3);
        assert_eq!(art.back, None, "no container, no map, no error");
        assert!(art.words.iter().all(|w| *w == WordArt::default()));
        assert_eq!(art.arrows, vec![None; 3], "the layout still counts the levels");
    }
}
