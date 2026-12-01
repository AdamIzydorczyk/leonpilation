//! The menu: the frame a framed launch stands on between levels
//! (REFACTOR-PLAN P5, ROADMAP v0.2: "losing ALL lives brings up the
//! MAIN MENU; finishing a level … starts the NEXT level …, until then
//! the window lets go"). The list is EXACTLY the level catalog
//! (`levels`): implemented means listed — a level select can name no
//! level that cannot be played, and it cannot hide a level that can.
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
//! the move keys move the selection, the jump key — Space AND Enter,
//! already both bound — starts, and Escape quits. One key law, read
//! differently by the state that owns the window, exactly as every
//! other state reads it.

use std::path::PathBuf;

/// One menu entry: the level, from the catalog, and where its own
/// picture sits beside it.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub slug: String,
    /// The level's name as it writes itself — the log line, and the
    /// only word this screen owns.
    pub name: String,
    pub bundle: PathBuf,
    /// The card inside the bundle; `None` when the level carries
    /// none — the row stays, drawn as the game's black screen,
    /// because a registered level is playable whatever art it has.
    pub card: Option<PathBuf>,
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
