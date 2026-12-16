// The module's law pins, grouped by subject as §Where tests
// live asks of a module owning more than one law (2026-12-16, the
// same size payment, docs/JOURNAL.md). The shared fixtures stay at
// this tests-module root, reachable at the paths other pins cite;
// a child's `use super::*` sees them. Test names are unchanged and
// stay citable; only the module path they are reached through grew.
use super::*;
use crate::config::Args;
use crate::flow::tests::zaria_01;
use clap::Parser;
use ll_render::Renderer;

mod map_painting;
mod point_answers;

/// A window-side picture at a known size and anchor, built by
/// hand: the hit-test law is GEOMETRY, and the point it must never
/// drift from is where `place`/`place_label`/`draw_word_pair`
/// stand the picture, not what any adapter uploaded.
fn art(width: u32, height: u32, anchor: [i32; 2]) -> Paint {
    Paint { tex: ll_render::TexId::zero(), width, height, anchor }
}

/// The ONE empty screen paint: every part present at zero size, so
/// it answers nothing anywhere and a test may stand one real thing
/// in its place.
fn empty_screen() -> ScreenPaint {
    let blank = || art(0, 0, [0, 0]);
    ScreenPaint {
        plate: None,
        form: None,
        options: (0..menu::OPTION_ITEMS.len()).map(|_| blank()).collect(),
        option_labels: (0..menu::OPTION_ITEMS.len()).map(|_| None).collect(),
        on: blank(),
        off: blank(),
        difficulty: ValuePaint { off: None, off_em: None, on: None, on_em: None },
        yes_no: ValuePaint { off: None, off_em: None, on: None, on_em: None },
        ok: None,
        ok_em: None,
        cancel: None,
        cancel_em: None,
        ok_word: blank(),
        cancel_word: blank(),
        bar_full: None,
        bar_empty: None,
        knob: None,
        knob_em: None,
        credits: vec![],
    }
}

/// A map paint carrying these corner words over that screen.
fn map_paint(words: Vec<WordPaint>, screen: ScreenPaint) -> MenuPaint {
    MenuPaint { back: None, words, arrows: vec![], invitation: None, pointer: None, screen }
}

/// The arrow's ask is its whole picture and the press is a state
/// one can SEE change (asked 2026-12-02: "on hover mouse to
/// 'start' arrow it should be 'pressed' and title should change to
/// sprite 'ZARIA I'"). Standing on the invitation's word end holds
/// the ask; the map was drawing the invitation with nothing pressed
/// before that, and draws the arrow itself moved down one px, in
/// its unchanged reds, plus the level's own name after it.
/// The stage the ask-the-map tests stand on: a bare launch's map,
/// adapter and records included, its paint taken. None — with the
/// word §Input roots asks — when the records are not here; silent
/// when there is no adapter, as `belt_bundle` is.
fn fresh_map_painted() -> Option<(Game, MenuPaint)> {
    let Ok(renderer) = pollster::block_on(Renderer::new()) else {
        return None; // no adapter: offscreen tests skip, as in `belt_bundle`
    };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::env::set_current_dir(&root).expect("run from the workspace root");
    if !root.join("data/ANIMACJE").is_file() {
        eprintln!(
            "skip: ANIMACJE is not here, and the arrows are the records' own (docs/testing-and-harness.md §Input roots)"
        );
        return None;
    }
    let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
    game.app.renderer = Some(renderer);
    game.show_menu();
    let paint = game.app.menu_paint.take().expect("the map painted once");
    Some((game, paint))
}

/// The map's arrows as `frame_menu` draws them, the invitation
/// taken from the run's own state and flags.
fn map_arrows(game: &Game, paint: &MenuPaint) -> Vec<Sprite> {
    let RunState::Menu(frame) = &game.run else { panic!("the menu took the map") };
    let slugs: Vec<String> = frame.entries.iter().map(|entry| entry.slug.clone()).collect();
    let standing =
        menu::stands(paint.arrows.len().max(frame.entries.len()), &slugs, &game.progress, game.app.launch.unlock_all);
    let band = Band { left: 0.0, top: 0.0, scale: 1.0 };
    let mut sprites = Vec::new();
    Game::draw_arrows(
        &mut sprites,
        Some(paint),
        &band,
        frame,
        &standing,
        menu::invitation(&slugs, &game.progress, game.app.launch.unlock_all),
    );
    sprites
}
