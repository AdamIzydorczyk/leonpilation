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
//! so they belong to the SCREENS bundle: the cook drew that block once
//! (`ll-cook screens`) and the launch reads its sheets through the bundle's
//! manifest — the same law as the boot films of `chain`, whose `.IS` files
//! the same bundle carries. Only a checkout without that bundle decodes the
//! container at play time, from `--data` (the cooked reading and the raw
//! one are one picture, pinned by `the_cooked_sheets_are_the_same_pictures_
//! the_records_decode`). The container records carry no
//! palette of their own: `BACK.PCX`'s own tail IS the menu palette, and
//! it is the one the words and arrows are drawn with — at cook time for a
//! sheet, at play time for a raw read (the greens
//! and the reds it draws are the ones in the records — measured
//! 2026-12-02). And the records carry their PLACES: every word, arrow
//! and name frame's anchor IS the negated position on the 320×200 map it
//! stands at — drawing each frame at spot (0,0) through the same
//! anchor subtraction the whole renderer obeys places the menu exactly
//! as the original drew it (verified against the reference recordings
//! and pinned by `the_map_records_are_the_pictures_the_menu_claims`). Where the pictures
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
//!
//! Since 2026-12-03 this module stands as a directory (the menu-structure
//! step of docs/roadmap/v0.2.md, "Owed work, carried in on 2026-12-03"):
//! `entries` carries the map's model, `laws` where everything is drawn,
//! `art` the picture model and its letter sheet, and `records` the
//! reading of the game's own files — the map's `MENU` block and the
//! boot chain. What stays HERE is the module law and the frame size
//! every one of them speaks in, and the re-exports: the whole surface
//! keeps the same `menu::` path it always had.

mod art;
mod entries;
mod laws;
mod records;

pub use art::{
    AUTHORED_LABEL_ROOT, AUTHORED_LABELS, ArrowArt, Art, Composed, ENGINE_ROW, INVITATION, MAX_CHAPTER_RECORDS,
    PRESS_SHIFT, ValueArt, Values, WordArt, label,
};
pub use entries::{
    Answer, Ask, CORNERS, Corner, Entry, Progress, Screen, answer, carry_for, invitation, kept_for, move_cursor,
    stands, unlocked,
};
pub use laws::{
    CREDITS_CENTER_X, CREDITS_LINES, CREDITS_ROWS, FALLBACK_ARROW_SPOTS, FALLBACK_WORD_SPOTS, OPTION_BAR_H,
    OPTION_ITEMS, OPTION_LABEL_EDGE, OPTION_OFF, OPTION_ON, OPTION_ROWS, OPTION_TRACKS, OPTION_VALUE_X, SCREEN_BUTTONS,
    SCREEN_CANCEL, SCREEN_CANCEL_ROW, SCREEN_OK, SCREEN_OK_ROW, SLIDER_STEPS, ValueKind, row_in_form, slider_fill,
    slider_gain, value_pair,
};
pub use records::{SCREENS_BUNDLE, chain, film_for_role, read_art, read_screens_manifest};

/// The menu screen the records are drawn at: `BACK.PCX`'s own size. The
/// original presented the map in a 640×400 mode over the same art; this
/// engine scales the band it frames, so the authored 320×200 is the one
/// coordinate space `MAP_SPOTS` speaks.
pub const BACK_W: usize = 320;
pub const BACK_H: usize = 200;
