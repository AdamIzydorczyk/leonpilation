//! The menu: the frame a framed launch stands on between levels
//! (docs/archive/REFACTOR-PLAN.md P5, docs/roadmap/v0.2.md: "losing
//! ALL lives brings up
//! the MAIN MENU; finishing a level … starts the NEXT level …, until then the
//! window lets go"). The list is EXACTLY the level catalog (`levels`):
//! implemented means listed — a level select can name no level that cannot be
//! played, and it cannot hide a level that can.
//!
//! The menu draws with what the game already HAS: each registered
//! level by its own self-contained picture (its title card PNG, the
//! same plain image `show_title` puts in front of the window), and
//! the frame around the selection from the black texture drawn thin.
//! There is no letter sheet in this game's authored art, so the menu
//! invents none: the engine reading, said plainly, is that a level's
//! own card is how it presents itself (the title-card law, v0.2 —
//! "a level opens with its own name"), and the menu asks for nothing
//! else. Where a level carries no card, its black row is still the
//! level's own screen; where no level carries one, the row is the
//! black of the game (index 0 of any card — the game's screen black).
//!
//! The KEYS reuse the shipped map (`keymap`) with no new actions:
//! the move keys move the selection, the jump key — Space, its only
//! shipped binding — starts, and Escape quits. One key law, read
//! differently by the state that owns the window, exactly as every
//! other state reads it.

use std::path::{Path, PathBuf};

/// One menu entry: the level, from the catalog. Its own picture is
/// uploaded beside the row by the viewer (`main`), not carried here;
/// a level without a card keeps its row, drawn as the game's black
/// screen, because a registered level is playable whatever art it
/// has.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub slug: String,
    /// The level's name as it writes itself — the log line, and the
    /// only word this screen owns.
    pub name: String,
    pub bundle: PathBuf,
}

/// The boot screens: the roadmap (`docs/roadmap/v0.2.md`) names them
/// and their order —
/// the logo film, the intro, the rights screen (`LOGO.IS`,
/// `INTRO_P.IS`, `PRAWA.IS`) — and the cook carries `.IS` files
/// verbatim everywhere else, but these belong to no level, so no
/// bundle carries them: they stay raw, read from `--data`, which is a
/// local copy of the game's own directory (the six originals are
/// gitignored and hash-pinned in `docs/provenance.md`). The
/// reader (`ll_format::is`, byte-exact against the original's codec)
/// is the same one the level films ride. A file that is not there is
/// skipped with a word, exactly as a bundle without a card opens
/// unframed — a game missing one boot screen still starts
/// (`a_launch_without_boot_screens_opens_on_the_menu`).
pub fn chain(data: &Path) -> Vec<PathBuf> {
    ["LOGO.IS", "INTRO_P.IS", "PRAWA.IS"]
        .iter()
        .map(|f| data.join(f))
        .filter(|p| p.is_file())
        .collect()
}

/// The cursor's one law: it stays on the list, and stepping past an
/// end arrives at the other one. Two levels, Up from the first, wrap
/// to the last — the same law any count of levels has.
pub fn move_cursor(count: usize, at: usize, up: bool) -> usize {
    if count == 0 {
        return 0;
    }
    if up {
        (at + count - 1) % count
    } else {
        (at + 1) % count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The chain is exactly the three named screens, in the named
    /// order, and only files that exist join it. Pinned with a
    /// fixture of NAMES, not with the game's bytes: which files join
    /// the chain, in what order, and what a missing one does is a law
    /// of this module, and it holds whether or not anyone here has a
    /// copy of 1997 on disk. (The bytes themselves are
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
        for name in ["PRAWA.IS", "ZARIA1.IS", "LOGO.IS", "INTRO_P.IS"] {
            std::fs::write(dir.join(name), b"").expect("a fixture file");
        }
        let names = |dir: &std::path::Path| -> Vec<String> {
            chain(dir)
                .iter()
                .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
                .collect()
        };
        assert_eq!(
            names(&dir),
            ["LOGO.IS", "INTRO_P.IS", "PRAWA.IS"],
            "the chain is the roadmap's three (docs/roadmap/v0.2.md), in its order, and nothing else"
        );
        // One screen absent: skipped, not fatal, and the others keep
        // their order — the same law as a level bundle with no card.
        std::fs::remove_file(dir.join("INTRO_P.IS")).expect("drop one");
        assert_eq!(
            names(&dir),
            ["LOGO.IS", "PRAWA.IS"],
            "a boot screen that is not there is passed over"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The cursor stays on the list at any count and wraps at both
    /// ends — one level does not move, two toggle, three cycle.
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
}
