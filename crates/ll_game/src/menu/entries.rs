//! The map's model: what stands on it and what answering one stands
//! to. One entry per chapter the map carries, the run's progress —
//! the map's memory — and what that memory lets stand, carry and
//! answer; the corners and the screens that stand over the map; the
//! word a not-yet-played run is invited by. (Moved out of the module
//! root on 2026-12-03, docs/roadmap/v0.2.md "Owed work, carried in
//! on 2026-12-03" step 2; the laws below are unchanged, word for
//! word where they were written.)

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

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
    /// The scepters the run held at each finished chapter's ending, by
    /// chapter — the number the NEXT chapter begins with
    /// ([`kept_for`], asked 2026-12-05: "bulawa should be passed to
    /// next levels"). Written and read by the same rules as `left`, and
    /// for the same reason: a chapter finished while the unlock-all word
    /// stood hands on nothing, so what an earlier run kept stands
    /// untouched under the word.
    kept: BTreeMap<String, u32>,
}

impl Progress {
    /// The run has begun a level — from an arrow or from the chain:
    /// every real level start goes through `start_level`. A corner
    /// `RESTART` does not start one: it sets this whole memory down
    /// and puts the game back at its first launch (the user asked,
    /// 2026-12-02: "clickin restart back game to first lauch state").
    pub fn start(&mut self, slug: &str) {
        if !self.started.iter().any(|record| record == slug) {
            self.started.push(slug.to_owned());
        }
    }
    /// The run has seen a level's ending: the arrow to the NEXT level
    /// unlocks with it (docs/roadmap/v0.2.md, the user's shape:
    /// "finishing levels unlock new arrows to next levels"), and what
    /// the interface counted at that ending is what the next chapter
    /// starts with (`left`, [`carry_for`] — asked 2026-12-02: "if i
    /// finish zaria 1 with 2 lives zaria 2 starts with 2 lives"), as is
    /// every scepter the run was holding then (`kept`, [`kept_for`] —
    /// asked 2026-12-05: "bulawa should be passed to next levels"). The
    /// flow passes `None` for both numbers while the unlock-all word
    /// stands: that word's runs start every chapter at the shipped
    /// count, carry nothing between chapters, and write no numbers, so a
    /// run's saved numbers stand untouched under it.
    pub fn win(&mut self, slug: &str, lives: Option<u32>, berlo: Option<u32>) {
        if !self.won.iter().any(|record| record == slug) {
            self.won.push(slug.to_owned());
        }
        if let Some(lives) = lives {
            self.left.insert(slug.to_owned(), lives);
        }
        if let Some(berlo) = berlo {
            self.kept.insert(slug.to_owned(), berlo);
        }
    }
    /// The lives a finished chapter's ending left, or `None` when the
    /// run never finished it or finished it under the unlock-all word.
    pub fn left_at(&self, slug: &str) -> Option<u32> {
        self.left.get(slug).copied()
    }
    /// The scepters a finished chapter's ending held, or `None` when the
    /// run never finished it or finished it under the unlock-all word.
    pub fn kept_at(&self, slug: &str) -> Option<u32> {
        self.kept.get(slug).copied()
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
        if let Some(dir) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(|cause| format!("{}: {cause}", dir.display()))?;
        }
        let text = ron::to_string(self).map_err(|cause| format!("{}: {cause}", path.display()))?;
        std::fs::write(path, text).map_err(|cause| format!("{}: {cause}", path.display()))
    }

    /// Read the map's memory back. No file, a file this engine cannot
    /// read: the answer is a fresh memory and a word about it — a game
    /// whose save file is broken starts at its beginning, exactly as a
    /// game with no map art draws the map plain.
    pub fn read_from(path: &Path) -> Progress {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(cause) => {
                log::info!("no map memory in {}: the run stands at its beginning ({cause})", path.display());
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
            Err(cause) => {
                log::warn!("{} is not a map memory this engine can read: starting fresh ({cause})", path.display());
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
    let first_unfinished = slugs.iter().take_while(|listed| won.iter().any(|record| record == *listed)).count();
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
    let at = slugs.iter().position(|listed| listed == slug)?;
    if at == 0 {
        return None;
    }
    progress.left_at(&slugs[at - 1])
}

/// The scepters a chapter begins with: what the chapter BEFORE it in the
/// catalog's order held at its ending (asked 2026-12-05: "bulawa should
/// be passed to next levels"). The same shape as [`carry_for`] — the
/// catalog's order is the level order, so one answer serves the map's
/// arrow, the chain and a later process alike, and the unlock-all word
/// asks for nothing to be carried between chapters.
///
/// Unlike the lives, this answers a plain number and not an option: no
/// level's records start a run holding a chance — the scepter is only
/// ever something the lion picks up — so the number a chapter with no
/// finished predecessor stands on is none.
pub fn kept_for(slugs: &[String], progress: &Progress, slug: &str, unlock_all: bool) -> u32 {
    if unlock_all {
        return 0;
    }
    let Some(at) = slugs.iter().position(|listed| listed == slug) else {
        return 0;
    };
    if at == 0 {
        return 0;
    }
    progress.kept_at(&slugs[at - 1]).unwrap_or(0)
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

/// What a confirmed ask of one listed chapter answers to.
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
pub fn answer(at: usize, slugs: &[String], progress: &Progress, unlock_all: bool) -> Answer {
    if at >= slugs.len() {
        return Answer::Unbuilt;
    }
    if unlock_all || unlocked(slugs, &progress.won) > at { Answer::Play(at) } else { Answer::Locked }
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
    Some(slugs.iter().position(|listed| !progress.started.iter().any(|record| record == listed)).unwrap_or(0))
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

#[cfg(test)]
mod tests {
    use super::{
        Answer, CORNERS, Corner, Screen, answer, carry_for, invitation, kept_for, move_cursor, stands, unlocked,
    };

    fn slugs(count: usize) -> Vec<String> {
        (0..count).map(|index| format!("lvl-{index}")).collect()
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

    /// The map's map of progress: the first level stands whether or not
    /// anything is finished, and only a FINISHED level opens the arrow
    /// after it — a prefix, one level at a time, exactly the catalog's
    /// order.
    #[test]
    fn finishing_a_level_unlocks_the_next_arrow() {
        let three = slugs(3);
        let progress = super::Progress::default();
        assert_eq!(unlocked(&three, &progress.won), 1, "the first level always stands");
        let mut progress = super::Progress::default();
        progress.start("lvl-0");
        progress.win("lvl-0", Some(3), Some(0));
        assert_eq!(unlocked(&three, &progress.won), 2, "the win opens the next");
        let mut progress = progress.clone();
        progress.win("lvl-1", Some(3), Some(0));
        assert_eq!(unlocked(&three, &progress.won), 3, "and the next");
        progress.win("lvl-2", Some(3), Some(0));
        assert_eq!(unlocked(&three, &progress.won), 3, "never past what is listed");
        // Started-but-not-won does NOT open the next: the ending, not
        // the visit, is what unlocks.
        let mut progress = super::Progress::default();
        progress.start("lvl-0");
        progress.start("lvl-1"); // via a restart through a win-less chain
        assert_eq!(unlocked(&three, &progress.won), 1, "the ending, not the visit, is what unlocks");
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
        let progress = super::Progress::default();
        assert_eq!(
            stands(11, &two, &progress, false),
            [0],
            "a fresh run stands one arrow: the first chapter, always reachable"
        );
        let mut won = super::Progress::default();
        won.win("lvl-0", Some(3), Some(0));
        assert_eq!(stands(11, &two, &won, false), [0, 1], "the finished chapter stands the arrow after it");
        let mut both = won.clone();
        both.win("lvl-1", Some(2), Some(0));
        assert_eq!(stands(11, &two, &both, false), [0, 1], "never past what the game lists");
        assert_eq!(
            stands(11, &two, &progress, true),
            (0..11).collect::<Vec<usize>>(),
            "the unlock-all word stands every chapter the map carries"
        );
        assert_eq!(stands(0, &two, &progress, true), Vec::<usize>::new(), "a map that carries no chapters stands none");
        assert_eq!(answer(0, &two, &progress, false), Answer::Play(0), "the first chapter answers");
        assert_eq!(answer(1, &two, &progress, false), Answer::Locked, "the second waits for the first to end");
        assert_eq!(answer(2, &two, &progress, false), Answer::Unbuilt, "the third is not compiled yet");
        // A win opens the way, chapter by chapter — the ending, not the
        // visit (the law `finishing_a_level_unlocks_the_next_arrow` keeps).
        let mut won = super::Progress::default();
        won.win("lvl-0", Some(3), Some(0));
        assert_eq!(answer(1, &two, &won, false), Answer::Play(1), "the win opens the next");
        // The launch's temporary word: every listed chapter answers for
        // this run, and an unbuilt chapter still does not.
        assert_eq!(answer(1, &two, &progress, true), Answer::Play(1), "unlock-all opens the listed ones");
        assert_eq!(answer(2, &two, &progress, true), Answer::Unbuilt, "it compiles nothing");
        // The invitation word, unchanged in law: the one arrow of a run
        // that has played nothing, and no word once it has.
        assert_eq!(invitation(&two, &progress, false), Some(0), "the word rides the first un-started chapter");
        let mut begun = super::Progress::default();
        begun.start("lvl-0");
        assert_eq!(invitation(&two, &begun, false), None, "a run that has played shows no word");
        assert_eq!(invitation(&[], &progress, false), None, "no level to invite to, no word");
        assert_eq!(
            invitation(&two, &progress, true),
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
        for corner in CORNERS {
            assert!(!corner.record().is_empty() && corner.record().ends_with(".SEQ"));
            assert!(!corner.word().is_empty());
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
        assert_eq!(
            super::super::OPTION_ITEMS,
            ["POZIOM TRUDNOSCI", "MUZYKA", "EFEKTY DZWIEKOWE", "JOYSTICK", "WSZYSTKIE POZIOMY"]
        );
        assert_eq!(CORNERS.iter().filter(|corner| corner.screen().is_some()).count(), 2);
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
        let mut progress = super::Progress::default();
        progress.start("lvl-0");
        progress.win("lvl-0", Some(3), Some(0));
        assert!(progress.ever_started(), "a played run shows no invitation word");
        assert_eq!(invitation(&two, &progress, false), None, "its chapters stand named, the word gone");
        // The corner's whole answer: the run's memory set down again.
        let fresh = super::Progress::default();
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
        let mut progress = super::Progress::default();
        assert_eq!(carry_for(&three, &progress, "lvl-1", false), None, "an unfinished predecessor carries nothing");
        progress.win("lvl-0", Some(2), Some(0));
        assert_eq!(
            carry_for(&three, &progress, "lvl-1", false),
            Some(2),
            "zaria 2 starts with the 2 lives zaria 1 ended on"
        );
        assert_eq!(carry_for(&three, &progress, "lvl-0", false), None, "the first chapter has no chapter before it");
        assert_eq!(carry_for(&three, &progress, "lvl-2", false), None, "and a level two steps on carries nothing yet");
        assert_eq!(
            carry_for(&three, &progress, "lvl-9", false),
            None,
            "a bundle the list does not carry carries nothing"
        );
        // The number a chapter left is what its most recent ending
        // left: a run that plays the chapter again and ends on 4 lives
        // starts the next one on 4.
        progress.win("lvl-0", Some(4), Some(0));
        assert_eq!(carry_for(&three, &progress, "lvl-1", false), Some(4), "the ending, latest, is what carries");
    }

    /// THE SCEPTERS CARRY THE SAME WAY (asked 2026-12-05: "bulawa
    /// should be passed to next levels"). One shape for both numbers a
    /// chapter hands on: the chapter before this one, in the catalog's
    /// order, answers with what its ending held — and the answer for a
    /// chapter with no finished predecessor is not its own number but
    /// none, because no level's records start a run holding a chance.
    /// The count is the run's and it adds up: a chapter that picks a
    /// scepter up again is worth one more chance in the next.
    #[test]
    fn the_scepters_an_ending_left_start_the_next_chapter() {
        let three = slugs(3);
        let mut progress = super::Progress::default();
        assert_eq!(kept_for(&three, &progress, "lvl-1", false), 0, "an unfinished predecessor hands on nothing");
        progress.win("lvl-0", Some(3), Some(1));
        assert_eq!(
            kept_for(&three, &progress, "lvl-1", false),
            1,
            "zaria 2 begins holding the berlo zaria 1 ended with"
        );
        assert_eq!(kept_for(&three, &progress, "lvl-0", false), 0, "the first chapter has no chapter before it");
        assert_eq!(kept_for(&three, &progress, "lvl-9", false), 0, "a bundle the list does not carry holds none");
        // What a chapter left is what its most recent ending held: a run
        // that plays it again and finishes holding two carries two.
        progress.win("lvl-0", Some(5), Some(2));
        assert_eq!(kept_for(&three, &progress, "lvl-1", false), 2, "the ending, latest, is what hands it on");
        // And the two numbers answer independently: an ending on no lives
        // with a scepter held still hands the scepter on.
        progress.win("lvl-1", Some(0), Some(2));
        assert_eq!(kept_for(&three, &progress, "lvl-2", false), 2, "the chance outlives the lives that ran out");
    }

    /// THE UNLOCK-ALL WORD STARTS EVERY CHAPTER AT THE SHIPPED NUMBER
    /// AND LEAVES THE SAVED ONES ALONE (asked 2026-12-02: "in case of
    /// unlock all i should have access to all levels with default 5
    /// lives, but after disable that option previously seved values
    /// should be returned not reset"): while the word stands no chapter
    /// reads what a chapter before it handed on and no ending writes a
    /// number — the lives and the kept scepters by one rule, since the
    /// word's run is the one that starts every chapter on its own terms.
    /// The numbers saved before the word are there again the moment it
    /// comes down.
    #[test]
    fn the_unlock_all_word_carries_no_lives_and_keeps_the_saved_ones() {
        let three = slugs(3);
        let mut progress = super::Progress::default();
        progress.win("lvl-0", Some(2), Some(1));
        assert_eq!(carry_for(&three, &progress, "lvl-1", true), None, "the word's runs start at the shipped count");
        assert_eq!(kept_for(&three, &progress, "lvl-1", true), 0, "and they carry no chance between chapters");
        // An ending seen under the word records the ending — the way to
        // the next chapter still opens — but writes no number.
        progress.win("lvl-1", None, None);
        assert!(progress.wins().contains(&"lvl-1".to_string()), "the ending itself still counts");
        assert_eq!(progress.left_at("lvl-1"), None, "and it left no number");
        assert_eq!(progress.kept_at("lvl-1"), None, "nor any chance held");
        assert_eq!(
            carry_for(&three, &progress, "lvl-2", false),
            None,
            "so the next chapter starts at the shipped count"
        );
        assert_eq!(kept_for(&three, &progress, "lvl-2", false), 0, "and holds none");
        assert_eq!(
            carry_for(&three, &progress, "lvl-1", false),
            Some(2),
            "the number saved before the word stands again, unreset"
        );
        assert_eq!(kept_for(&three, &progress, "lvl-1", false), 1, "and so does the scepter");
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
        let mut progress = super::Progress::default();
        progress.start("lvl-0");
        progress.win("lvl-0", Some(2), Some(1));
        progress.write_to(&path).expect("the memory writes, making its directory");
        let back = super::Progress::read_from(&path);
        assert_eq!(back.wins(), &["lvl-0".to_string()], "the finished chapters come back");
        assert_eq!(back.left_at("lvl-0"), Some(2), "and the lives their endings left");
        assert_eq!(back.kept_at("lvl-0"), Some(1), "and the chance it was holding");
        assert_eq!(
            carry_for(&three, &back, "lvl-1", false),
            Some(2),
            "so a new process carries them into the next chapter"
        );
        assert_eq!(invitation(&three, &back, false), None, "a run that has played shows no invitation word");
        // A memory that is not there, and a memory that is not a memory.
        let missing = dir.join("nothing.ron");
        assert_eq!(
            super::Progress::read_from(&missing).wins(),
            &[] as &[String],
            "no file: the run stands at its beginning"
        );
        std::fs::write(&missing, "this is not the map's memory").expect("the broken file writes");
        assert_eq!(
            super::Progress::read_from(&missing).wins(),
            &[] as &[String],
            "a file this engine cannot reads: the same"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
