//! The menu's PICTURE: every map and screen picture read and uploaded
//! ONCE (`paint_menu`), every frame of the map and of its corner
//! screens drawn (`frame_menu`, `draw_*`), and the rectangles those
//! pictures answer with (`word_over`, `arrow_over`, `item_over`) — an
//! ask is answered by the region the drawer covers, so a hit test and
//! a picture can never drift apart. What a screen IS as state is the
//! `state` module's (`MenuFrame`, the paint shapes); what the records
//! carry and where they place it is `menu`'s; the run's chain that
//! brings these screens up and takes them down is `flow`'s; and the
//! answering of the asks this module only draws is `answers`'. (Laws:
//! the menu parts of §Game flow of docs/architecture.md. Moved out of the
//! flow middle on 2026-12-03, the menu-structure step of
//! docs/roadmap/v0.2.md, "Owed work, carried in on 2026-12-03"; the
//! drawing, measurement and skip laws below are unchanged, word for
//! word where they were written.)

use ll_render::{Camera, FrameUnavailable, Sprite, SpriteMode};

use crate::state::{
    ArrowPaint, Game, MenuFrame, MenuPaint, OptionValue, Options, Paint, RunState, ScreenPaint, ValuePaint, WordPaint,
};
use crate::view::frame_for;
use crate::{films, menu};

/// Whether one arrow stands chosen (the cursor's ask, from keys or
/// pointer), whether the run has begun (the invitation law), and the
/// blink clock's half — what an arrow shows and when.
/// The light one word is drawn with for one frame: `asked` is
/// whether the player holds or stands on THIS word — the
/// emphasized form's question; `blink` is where the blink clock
/// stands — the pictureless fallback's question: a chosen sheet
/// word blinks between its frames and one nothing asks or holds
/// does not stand at all, the only cue a pictureless map can
/// give. One named value because every drawer asked the same two
/// bare bools in the same order, and swapping them at a call site
/// compiles silently. (Named 2026-12-03, the menu-structure step
/// of docs/roadmap/v0.2.md, "Owed work, carried in on 2026-12-03".)
#[derive(Clone, Copy)]
struct Cue {
    asked: bool,
    blink: bool,
}

struct Press {
    chosen: bool,
    invitation: bool,
    blink: bool,
}

/// The map's place in the window: the band its authored 320×200 shape
/// fits and the scale it is drawn at. Every placement below speaks the
/// map's space through it.
struct Band {
    left: f32,
    top: f32,
    scale: f32,
}

/// The navigable rows of a screen: one per option, plus the back row
/// every screen ends with. The credits are read, not set — its only
/// row is the one that closes it.
pub(crate) fn screen_rows(screen: menu::Screen) -> usize {
    match screen {
        // The switches, then the form's own two bottom words — OK and
        // ANULUJ are rows of the screen's group, walked and clicked like
        // the switches, because the original drew them as its answer to
        // that screen.
        menu::Screen::Opcje => menu::OPTION_ITEMS.len() + menu::SCREEN_BUTTONS,
        menu::Screen::Autorzy => 1,
    }
}

/// Upload one composed picture of the map as a window-side `Paint`,
/// anchor and all: every placed menu picture keeps the record's own
/// place.
fn up(renderer: &mut ll_render::Renderer, name: &str, composed: &menu::Composed) -> Paint {
    Paint {
        tex: renderer.upload_rgba(name, composed.width as u32, composed.height as u32, &composed.rgba),
        width: composed.width as u32,
        height: composed.height as u32,
        anchor: composed.anchor,
    }
}

/// A word the records do not carry, drawn from the sheet `menu`
/// authored and uploaded like any other picture.
fn sheet_word(renderer: &mut ll_render::Renderer, name: &str, text: &str) -> Paint {
    let composed = menu::label(text, 2).unwrap_or_else(|| menu::Composed {
        width: 1,
        height: 1,
        rgba: vec![0, 0, 0, 0],
        anchor: [0, 0],
    });
    up(renderer, name, &composed)
}

/// The corner words: the records' pair where the record is, the same
/// word from the sheet where it is not — the map never hides a corner
/// for want of a picture.
fn words_paint(renderer: &mut ll_render::Renderer, art: &menu::Art) -> Vec<WordPaint> {
    art.words
        .iter()
        .enumerate()
        .map(|(index, word)| WordPaint {
            plain: word.plain.as_ref().map(|composed| up(renderer, &format!("menu-word-{index}-plain"), composed)),
            emphasis: word.emphasis.as_ref().map(|composed| up(renderer, &format!("menu-word-{index}-bold"), composed)),
            label: sheet_word(
                renderer,
                &format!("menu-word-{index}-label"),
                &menu::CORNERS[index].word().to_uppercase(),
            ),
        })
        .collect()
}

/// The chapter arrows, one entry per chapter the map HAS: the record's
/// three drawn frames where the record is. The sheet label stands
/// where the record is not, and is named by the catalog. An
/// uncompiled chapter whose record IS present needs no label — its
/// `name` art (the record's own cursive) draws it. A chapter with
/// neither record nor catalog entry has no name to draw and `label`
/// is None, so it simply draws nothing rather than a name this engine
/// invented.
fn arrows_paint(renderer: &mut ll_render::Renderer, art: &menu::Art, entries: &[menu::Entry]) -> Vec<ArrowPaint> {
    art.arrows
        .iter()
        .enumerate()
        .map(|(index, arrow)| {
            let label =
                entries.get(index).map(|entry| sheet_word(renderer, &format!("menu-name-{index}"), &entry.name));
            let mut frame = |composed: Option<&menu::Composed>, tag: &str| {
                composed.map(|composed| up(renderer, &format!("menu-arrow-{index}-{tag}"), composed))
            };
            ArrowPaint {
                pose: frame(arrow.as_ref().and_then(|arrow| arrow.pose.as_ref()), "pose"),
                start: frame(arrow.as_ref().and_then(|arrow| arrow.start.as_ref()), "start"),
                name: frame(arrow.as_ref().and_then(|arrow| arrow.name.as_ref()), "name"),
                label,
            }
        })
        .collect()
}

/// One word of a screen as the records carry it: its plain frame and
/// its emphasized one, `None` where the record does not.
fn word_paint(renderer: &mut ll_render::Renderer, word: &menu::WordArt, tag: &str) -> (Option<Paint>, Option<Paint>) {
    (
        word.plain.as_ref().map(|composed| up(renderer, tag, composed)),
        word.emphasis.as_ref().map(|composed| up(renderer, &format!("{tag}-em"), composed)),
    )
}

/// A value pair (the `TRUDN`/`TAKNIE` records) as screen parts.
fn value_paint(renderer: &mut ll_render::Renderer, value: &menu::ValueArt, tag: &str) -> ValuePaint {
    let (off, off_em) = match value.off.as_ref() {
        Some(value) => word_paint(renderer, value, &format!("{tag}-off")),
        None => (None, None),
    };
    let (on, on_em) = match value.on.as_ref() {
        Some(value) => word_paint(renderer, value, &format!("{tag}-on")),
        None => (None, None),
    };
    ValuePaint { off, off_em, on, on_em }
}

/// The corner screens' parts: the block's own `OPTIONS.PCX` plate, its
/// OPCJE form, and every word the screens say — the words from the
/// records where the records carry them and from the sheet where they
/// do not. The screens name only the switches the engine keeps and the
/// credits' own named facts.
fn screen_paint(renderer: &mut ll_render::Renderer, art: &menu::Art) -> ScreenPaint {
    let (ok, ok_em) = word_paint(renderer, &art.ok, "menu-ok");
    let (cancel, cancel_em) = word_paint(renderer, &art.cancel, "menu-cancel");
    // The form's two bars, copied out of the form record itself. The
    // engine owns one thing about them: how far the bright part reaches
    // (`menu::slider_fill`). Every colour is the record's own — the bar
    // as it stands, and the same bar with its body in the dark green the
    // record uses for the bar's own end caps, which is the groove with
    // nothing filled. No colour here is invented (asked 2026-12-02:
    // "audio isnt on/off there are sliders to change volume").
    let bars = art.form.as_ref().and_then(|form| {
        let (shift_across, shift_line) = (-form.anchor[0], -form.anchor[1]); // where the form stands
        let [track_left, track_right, track_line] = menu::OPTION_TRACKS[0];
        let (bar_left, bar_top) = (track_left - shift_across, track_line - menu::OPTION_BAR_H / 2 - shift_line);
        let (width, height) = (track_right - track_left + 1, menu::OPTION_BAR_H);
        if bar_left < 1 || bar_top < 0 || bar_left + width > form.width as i32 || bar_top + height > form.height as i32
        {
            return None;
        }
        let at = |column: i32, row: i32| ((row as usize) * form.width + column as usize) * 4;
        // The record's own two greens: the bright body, and the dark of
        // its end cap one column outside the bar.
        let green = |column: i32, row: i32| form.rgba[at(column, row) + 1] as u32;
        let (bright, dark) = (green(bar_left + 2, bar_top + height / 2), green(bar_left - 1, bar_top + height / 2));
        if bright <= dark {
            return None;
        }
        let mid = (bright + dark) / 2;
        let mut copy = |empty: bool| {
            let mut rgba = Vec::with_capacity((width as usize) * (height as usize) * 4);
            for row in 0..height {
                for column in 0..width {
                    let pixel = at(bar_left + column, bar_top + row);
                    let mut colour =
                        [form.rgba[pixel], form.rgba[pixel + 1], form.rgba[pixel + 2], form.rgba[pixel + 3]];
                    if empty && colour[1] as u32 > mid {
                        // Anything brighter than the record's own dark
                        // green IS its dark green: the bar, emptied.
                        let neighbour = at(bar_left - 1, bar_top + row);
                        colour = [form.rgba[neighbour], form.rgba[neighbour + 1], form.rgba[neighbour + 2], 255];
                    }
                    rgba.extend_from_slice(&colour);
                }
            }
            let tex = renderer.upload_rgba(
                if empty { "menu-bar-empty" } else { "menu-bar-full" },
                width as u32,
                height as u32,
                &rgba,
            );
            Some(Paint { tex, width: width as u32, height: height as u32, anchor: [0, 0] })
        };
        Some((copy(false)?, copy(true)?))
    });
    let (bar_full, bar_empty) = match bars {
        Some((full, empty)) => (Some(full), Some(empty)),
        None => (None, None),
    };
    // The bars' knob, from its own record — see [`menu::Art::slider`].
    let (knob, knob_em) = word_paint(renderer, &art.slider, "menu-knob");
    ScreenPaint {
        plate: art.options.as_ref().map(|(rgba, width, height)| {
            (renderer.upload_rgba("menu-options", *width as u32, *height as u32, rgba), *width as u32, *height as u32)
        }),
        form: art.form.as_ref().map(|composed| up(renderer, "menu-form", composed)),
        options: menu::OPTION_ITEMS
            .iter()
            .enumerate()
            .map(|(index, item)| sheet_word(renderer, &format!("menu-opt-{index}"), item))
            .collect(),
        option_labels: art
            .options_labels
            .iter()
            .map(|label| {
                label.as_ref().map(|(rgba, width, height)| Paint {
                    tex: renderer.upload_rgba("menu-opt-authored", *width as u32, *height as u32, rgba),
                    width: *width as u32,
                    height: *height as u32,
                    // Not the sheet's centring law but the FORM's: every
                    // label the form spells ends at `menu::OPTION_LABEL_EDGE`
                    // (measured from its record), so the authored label is
                    // anchored at its own right edge and stands there.
                    anchor: [(*width as i32) - 1, (*height as i32) / 2],
                })
            })
            .collect(),
        on: sheet_word(renderer, "menu-opt-on", menu::OPTION_ON),
        off: sheet_word(renderer, "menu-opt-off", menu::OPTION_OFF),
        difficulty: value_paint(renderer, &art.values.difficulty, "menu-val-trudn"),
        yes_no: value_paint(renderer, &art.values.yes_no, "menu-val-taknie"),
        ok,
        ok_em,
        cancel,
        cancel_em,
        ok_word: sheet_word(renderer, "menu-word-ok", menu::SCREEN_OK),
        cancel_word: sheet_word(renderer, "menu-word-cancel", menu::SCREEN_CANCEL),
        bar_full,
        bar_empty,
        knob,
        knob_em,
        credits: menu::CREDITS_LINES
            .iter()
            .enumerate()
            .map(|(index, line)| sheet_word(renderer, &format!("menu-credit-{index}"), line))
            .collect(),
    }
}

impl Game {
    /// Read the map's pictures (`menu::read_art` — the screens bundle
    /// first, the raw `ANIMACJE` only without it) and upload their
    /// pictures ONCE, kept on `App` between menus like the shared
    /// textures. The names the map must say — the levels' own names
    /// and the invitation — are drawn here from the sheet `menu`
    /// authored, so the corners and arrows keep their words even
    /// where the pictures are not (the why of that sheet is the
    /// `menu` module's head).
    pub(crate) fn paint_menu(&mut self, entries: &[menu::Entry]) {
        if self.app.menu_paint.is_some() {
            return;
        }
        let art = menu::read_art(&self.app.args.screens, &self.app.args.data, entries.len());
        if art.back.is_none() {
            log::info!(
                "no map art in {} or {}: the map stands drawn plain",
                self.app.args.screens.display(),
                self.app.args.data.display()
            );
        }
        let Some(renderer) = self.app.renderer.as_mut() else { return };
        let back = art.back.as_ref().map(|(rgba, width, height)| {
            (renderer.upload_rgba("menu-back", *width as u32, *height as u32, rgba), *width as u32, *height as u32)
        });
        // The corner words the RECORDS carry are the art; a label of
        // the same word from the sheet stands where they do not, so
        // the map never hides an option it can honour.
        let words = words_paint(renderer, &art);
        let arrows = arrows_paint(renderer, &art, entries);
        let invitation = menu::label(menu::INVITATION, 2).map(|composed| up(renderer, "menu-invitation", &composed));
        let pointer = art.pointer.as_ref().map(|composed| up(renderer, "menu-pointer", composed));
        // The corner screens' parts. The plate is the block's own
        // record; every word on it is the sheet's — the screens say
        // only the switches the engine keeps and the credits' own
        // named facts, and the letter sheet is how this game spells
        // what its records do not carry.
        let screen = screen_paint(renderer, &art);
        self.app.menu_paint = Some(MenuPaint { back, words, arrows, invitation, pointer, screen });
    }

    /// The menu's frame: the game's black screen, the island map in
    /// the band its authored 320×200 shape fits (the film's `fit`,
    /// the title card's presentation), and on it the corner words,
    /// the standing chapter arrows and the mouse pointer — every
    /// recorded picture placed THROUGH ITS OWN ANCHOR, which is the
    /// place on the map it stands at (the same subtraction every
    /// placed picture obeys; the records place the menu, not this
    /// engine). The selection answers visibly, as the records show it:
    /// a corner word in its EMPHASIZED variant; the chosen chapter
    /// holding its second arrow pose beside the standing one and the
    /// level's own name; the invitation chapter drawn as its record's
    /// START frame, arrow and word together. Where a record is not,
    /// the sheet label stands at the fallback place and a chosen one
    /// blinks — the only cue a pictureless map can give.
    pub(crate) fn frame_menu(&mut self, dt: f32) {
        // The switches, read once for the frame — the same list `Game::
        // option_values` answers for ANULUJ and the row's ask, kept in
        // step by the row order in `menu::OPTION_ITEMS`.
        let values = self.option_values();
        let RunState::Menu(frame) = &mut self.run else { return };
        let (Some(window), Some(renderer), Some(surface)) =
            (self.app.window.clone(), &mut self.app.renderer, &self.app.surface)
        else {
            return;
        };
        frame.held += dt;
        let size = window.inner_size();
        // No world to frame: the menu owns the whole window, so the
        // letterbox follows the window's own shape — deliberately NOT
        // the level-sized `--world-view` frame the title and films
        // ask for; there is no level's px here to honour.
        let (rect, (surface_width, surface_height)) = frame_for(None, self.app.zoom, size.width, size.height);
        let camera = Camera::new(0.0, 0.0, surface_width, surface_height);
        let mut sprites: Vec<Sprite> = Vec::new();
        let Some(black) = self.app.black_tex else { return };
        sprites.push(Sprite {
            tex: black,
            src: [0, 0, 1, 1],
            dst: [0.0, 0.0, surface_width, surface_height],
            mode: SpriteMode::Normal,
        });
        // The map's band and scale: the authored 320×200 as large as
        // fits. Every anchor and spot below speaks that space.
        let [band_left, band_top, band_width, band_height] =
            films::fit(menu::BACK_W as f32, menu::BACK_H as f32, surface_width, surface_height);
        let band = Band { left: band_left, top: band_top, scale: band_width / menu::BACK_W as f32 };
        let paint = self.app.menu_paint.as_ref();
        // The pointer on the picture: the window's mouse, mapped into
        // the map's own 320×200 space. The keyboard never sets this.
        frame.pointer = self.app.pointer.map(|(pointer_across, pointer_line)| {
            [
                ((pointer_across - band_left as f64) / band.scale as f64) as f32,
                ((pointer_line - band_top as f64) / band.scale as f64) as f32,
            ]
        });
        if let Some((tex, width, height)) = paint.and_then(|paint| paint.back) {
            sprites.push(Sprite {
                tex,
                src: [0, 0, width, height],
                dst: [band_left, band_top, band_width, band_height],
                mode: SpriteMode::Normal,
            });
        }
        if let Some(screen) = frame.screen {
            // A screen a corner opened stands OVER the map — plate,
            // the corner's own word, and the rows; the map's ground
            // waits behind it, and the run's memory is kept untouched.
            Self::pointer_screen(frame, paint, screen);
            Self::draw_screen(&mut sprites, paint, &band, frame, screen, &values);
        } else {
            Self::frame_map(&mut sprites, paint, &band, frame, &self.progress, self.app.launch.unlock_all);
        }
        // The map's own pointer, drawn last, over every ask it stands
        // on. A cursor is NOT a map picture: it is placed at the
        // pointer's place on the map but drawn at its record's OWN
        // pixels — the zoom scales the world the pointer points into,
        // never the pointer (asked 2026-12-02: "the pointer … is too
        // big"). Its anchor is the tip, the hotspot it points with.
        if let (Some(pt), Some(paint)) = (frame.pointer, paint.and_then(|paint| paint.pointer.as_ref())) {
            let (screen_left, screen_top) = (band.left + pt[0] * band.scale, band.top + pt[1] * band.scale);
            sprites.push(Sprite {
                tex: paint.tex,
                src: [0, 0, paint.width, paint.height],
                dst: [
                    screen_left - paint.anchor[0] as f32,
                    screen_top - paint.anchor[1] as f32,
                    paint.width as f32,
                    paint.height as f32,
                ],
                mode: SpriteMode::Normal,
            });
        }
        match renderer.begin_frame(surface) {
            Ok(frame) => {
                renderer.draw_to_window(&frame, &rect, &camera, &sprites);
                renderer.end_frame(frame);
            }
            Err(FrameUnavailable::Outdated | FrameUnavailable::Lost | FrameUnavailable::Skipped) => {}
        }
    }

    /// The map itself, under an ask: the corner words and the chapter
    /// arrows as the records place them, the standing count from the
    /// records and catalog, and the invitation read from the run's
    /// own state and flags — no word once any level has begun, and
    /// none at all while the unlock-all word stands.
    fn frame_map(
        sprites: &mut Vec<Sprite>,
        paint: Option<&MenuPaint>,
        band: &Band,
        frame: &mut MenuFrame,
        progress: &menu::Progress,
        unlock_all: bool,
    ) {
        let slugs: Vec<String> = frame.entries.iter().map(|entry| entry.slug.clone()).collect();
        let standing: Vec<usize> = menu::stands(Self::map_carried(paint, frame), &slugs, progress, unlock_all);
        Self::pointer_ask(frame, paint, &standing);
        Self::draw_words(sprites, paint, band, frame);
        let invite = menu::invitation(&slugs, progress, unlock_all);
        Self::draw_arrows(sprites, paint, band, frame, &standing, invite);
    }

    /// Which ask the pointer STANDS on — the picture it draws is the
    /// region that answers, art or fallback label alike — and the
    /// pointer's ask becomes the cursor: ONE selection, whether the
    /// keys walked to it or the pointer stood on it. It is taken on
    /// MOVING onto an ask; a resting pointer never overrules a key.
    fn pointer_ask(frame: &mut MenuFrame, paint: Option<&MenuPaint>, standing: &[usize]) {
        let held = match (frame.pointer, paint) {
            (Some(pt), Some(paint)) => Self::word_over(pt, paint)
                .map(menu::Ask::Corner)
                .or_else(|| Self::arrow_over(pt, paint, standing).map(menu::Ask::Arrow)),
            _ => None,
        };
        if held.is_some() {
            frame.asked = true;
        }
        if held != frame.held_ask {
            match held {
                Some(menu::Ask::Corner(corner)) => {
                    frame.corners = true;
                    frame.cursor = corner;
                }
                Some(menu::Ask::Arrow(item)) => {
                    frame.corners = false;
                    frame.cursor = item;
                }
                // A screen row is no ask on the map: the map never
                // holds one, and it moves nothing.
                Some(menu::Ask::Item(_)) => {}
                None => {}
            }
            frame.held_ask = held;
        }
    }

    /// The corner word the point stands on: its record's rectangle —
    /// or the sheet label's rectangle at the fallback place where the
    /// record is not.
    fn word_over(pt: [f32; 2], paint: &MenuPaint) -> Option<usize> {
        paint
            .words
            .iter()
            .enumerate()
            .find(|(word_index, word)| match word.plain.as_ref() {
                Some(piece) => inside(art_rect(piece), pt),
                None => inside(sheet_rect(&word.label, menu::FALLBACK_WORD_SPOTS[*word_index], false), pt),
            })
            .map(|(word_index, _)| word_index)
    }

    /// The standing arrow the point stands on, by its position in the
    /// standing group. An arrow's ask is its WHOLE picture: the standing
    /// pose and the pose carrying the START word are one invitation, and
    /// standing on any of its parts stands on the ask (asked
    /// 2026-12-02: hovering the START arrow must press it — the word is
    /// part of the arrow); with no record, the label's rectangle at the
    /// fallback place answers.
    fn arrow_over(pt: [f32; 2], paint: &MenuPaint, standing: &[usize]) -> Option<usize> {
        standing
            .iter()
            .enumerate()
            .find(|(_standing_place, arrow_index)| {
                paint.arrows.get(**arrow_index).is_some_and(|arrow| match (arrow.pose.as_ref(), arrow.start.as_ref()) {
                    (None, None) => arrow.label.as_ref().is_some_and(|label| {
                        inside(
                            sheet_rect(
                                label,
                                menu::FALLBACK_ARROW_SPOTS[**arrow_index % menu::FALLBACK_ARROW_SPOTS.len()],
                                true,
                            ),
                            pt,
                        )
                    }),
                    (pose, start) => {
                        pose.map(art_rect).is_some_and(|rect| inside(rect, pt))
                            || start.map(art_rect).is_some_and(|rect| inside(rect, pt))
                    }
                })
            })
            .map(|(arrow_index, _)| arrow_index)
    }

    /// The row of an open screen the point stands on, by its index in
    /// the screen's rows (see [`screen_rows`]): an option row, or
    /// the back row every screen ends with. The credits screen has only
    /// its back row — it is read, not set.
    fn item_over(pt: [f32; 2], paint: &MenuPaint, screen: menu::Screen) -> Option<usize> {
        let art = &paint.screen;
        if screen == menu::Screen::Opcje {
            for (row_index, label) in art.options.iter().enumerate() {
                let spot = [menu::OPTION_VALUE_X, menu::OPTION_ROWS[row_index][1]];
                if inside(sheet_rect(label, menu::OPTION_ROWS[row_index], false), pt) {
                    return Some(row_index);
                }
                // The row's authored label answers where it STANDS —
                // the picture `draw_option_rows` put at the label
                // column's edge, not the sheet spot behind it.
                if let Some(piece) = art.option_labels.get(row_index).and_then(|piece| piece.as_ref()) {
                    let edge = menu::OPTION_LABEL_EDGE;
                    let rect = (
                        edge[0] as f32 - piece.anchor[0] as f32,
                        edge[1] as f32 - piece.anchor[1] as f32,
                        piece.width as f32,
                        piece.height as f32,
                    );
                    if inside(rect, pt) {
                        return Some(row_index);
                    }
                }
                // The row's control answers too: a word pair where it
                // stands, a bar across its whole track (the row is a
                // slider, and a slider is answered by touching it).
                match menu::value_pair(row_index) {
                    Some(menu::ValueKind::Difficulty) => {
                        if art.difficulty.over(pt, spot) {
                            return Some(row_index);
                        }
                    }
                    Some(menu::ValueKind::YesNo) => {
                        if art.yes_no.over(pt, spot) {
                            return Some(row_index);
                        }
                    }
                    Some(menu::ValueKind::Slider) => {
                        let [track_left, track_right, track_line] = menu::OPTION_TRACKS[row_index - 1];
                        let (bar_height, half_width) = (menu::OPTION_BAR_H, 3);
                        if track_left - half_width <= pt[0] as i32
                            && pt[0] as i32 <= track_right + half_width
                            && (pt[1] as i32 - track_line).abs() <= bar_height / 2 + half_width
                        {
                            return Some(row_index);
                        }
                    }
                    None => {}
                }
            }
            let rows = screen_rows(screen);
            for (off, art, emphasis, sheet, spot) in [
                (0usize, art.ok.as_ref(), art.ok_em.as_ref(), &art.ok_word, menu::SCREEN_OK_ROW),
                (1, art.cancel.as_ref(), art.cancel_em.as_ref(), &art.cancel_word, menu::SCREEN_CANCEL_ROW),
            ] {
                let over = match (art, emphasis) {
                    (Some(piece), _) => inside(word_rect(piece, spot), pt),
                    (None, Some(piece)) => inside(word_rect(piece, spot), pt),
                    (None, None) => inside(sheet_word_rect(sheet, spot), pt),
                };
                if over {
                    return Some(rows - menu::SCREEN_BUTTONS + off);
                }
            }
            return None;
        }
        if inside(sheet_word_rect(&art.cancel_word, menu::SCREEN_CANCEL_ROW), pt) {
            return Some(screen_rows(screen) - 1);
        }
        None
    }

    /// The corners: every word the records carry, each in its plain
    /// variant — or the sheet's label at the fallback place where the
    /// record is not — and in the EMPHASIZED variant while the
    /// selection stands on it, keys or pointer alike.
    fn draw_words(sprites: &mut Vec<Sprite>, paint: Option<&MenuPaint>, band: &Band, frame: &MenuFrame) {
        let Some(paint) = paint else { return };
        for (word_index, word) in paint.words.iter().enumerate() {
            let chosen = frame.corners && frame.cursor % menu::CORNERS.len() == word_index;
            let art = if chosen { word.emphasis.as_ref().or(word.plain.as_ref()) } else { word.plain.as_ref() };
            match art {
                Some(piece) => place(sprites, piece, band, [0, 0]),
                // A chosen corner's sheet label blinks too: where no
                // art carries an emphasized frame, the blink is the only
                // cue the map can give — the frame's own law, the one
                // `arrow_base` and `draw_one_word` keep for every other
                // pictureless ask (brought to one rule 2026-12-03, the
                // menu-structure step of docs/roadmap/v0.2.md, "Owed
                // work, carried in on 2026-12-03").
                None => {
                    if !chosen || frame.held.rem_euclid(1.0) < 0.5 {
                        place_label(sprites, &word.label, band, menu::FALLBACK_WORD_SPOTS[word_index], false);
                    }
                }
            }
        }
    }

    /// The arrows on the map: EVERY chapter it has (`menu::stands`) —
    /// the records' chapters and the catalog's, whichever counts more —
    /// whether or not the run may answer one (`menu::answer` decides
    /// that when the ask is confirmed, not here). The records place
    /// themselves. At REST the map shows ONLY the arrows: an unasked
    /// map, and every chapter the ask does not stand on, draws its
    /// standing frame and no name ("all level names appears at once,
    /// should be visible only arrows, on hold should appears names",
    /// asked 2026-12-02 — which supersedes "a started run's standing
    /// arrows keep their names at rest" of an earlier that same day).
    /// The held ask answers twice at once: the ARROW ITSELF takes the
    /// press — the same picture, its own reds unchanged, standing one
    /// map px lower (`menu::PRESS_SHIFT`; "hold on arrow shouldnt
    /// change color, should give pressed effect", asked later that
    /// same day — the record's own second pose answers by REPAINING
    /// the arrow in greys, so it could only recolour, and the map
    /// does not read it) — and it raises the chapter's name. The START word
    /// SWITCHES: the chosen invitation drops its word (the record's
    /// pressed frame carries none) and what stands there is the
    /// shifted red arrow and the name, never word and name at once. An
    /// unasked invitation stands on the record's "start" frame (asked
    /// 2026-12-02: "on hover mouse to 'start' arrow it should be
    /// 'pressed' and title should change to sprite 'ZARIA I'"). An
    /// arrow's ask is its WHOLE picture — pose, invitation word and
    /// all — so standing on any part of it stands on the ask. An
    /// arrow with no record keeps a sheet label at the fallback place
    /// — chosen it blinks, the only cue a pictureless map can give; a
    /// listed level is playable whatever art it has. Every arrow is
    /// laid FIRST and the one name last: a chapter's title is the
    /// foreground of the map's chapter art, never covered by another
    /// chapter's arrow (asked 2026-12-02: "levels titles in menu
    /// should be foreground, not be cover by arrows").
    fn draw_arrows(
        sprites: &mut Vec<Sprite>,
        paint: Option<&MenuPaint>,
        band: &Band,
        frame: &MenuFrame,
        standing: &[usize],
        invite: Option<usize>,
    ) {
        let Some(paint) = paint else { return };
        let chosen_arrow = if frame.corners || standing.is_empty() {
            None
        } else {
            frame.asked.then(|| frame.cursor % standing.len())
        };
        for (standing_place, &arrow_index) in standing.iter().enumerate() {
            let Some(arrow) = paint.arrows.get(arrow_index) else { continue };
            let press = Press {
                chosen: chosen_arrow == Some(standing_place),
                invitation: invite == Some(arrow_index),
                blink: frame.held.rem_euclid(1.0) < 0.5,
            };
            Self::arrow_base(sprites, band, paint, arrow, arrow_index, &press);
        }
        // The name LAST, after every arrow. A chapter's title is the
        // foreground of the map's chapter art: drawn between two
        // arrows, another chapter's arrow cut through it (asked
        // 2026-12-02: "levels titles in menu should be foreground, not
        // be cover by arrows"). The name belongs to the held ask, and
        // the map spells one chapter at a time — so one name, laid over
        // the whole group.
        if let Some(standing_place) = chosen_arrow
            && let Some(arrow) = paint.arrows.get(standing[standing_place])
        {
            Self::arrow_name(sprites, band, arrow);
        }
    }

    /// One arrow's picture at rest or pressed. At rest: the START
    /// frame while the run has begun nothing, otherwise the standing
    /// pose — and NO name anywhere ("on hold should appears names":
    /// the name belongs to the ask, asked 2026-12-02). Pressed (the
    /// ask stands on it): the SAME standing pose in its own reds, one
    /// map px lower — a button's press is the move, never a recolour
    /// ("hold on arrow shouldnt change color, should give pressed
    /// effect", asked 2026-12-02; `menu::PRESS_SHIFT`) — and the
    /// word gives way: the title SWITCHES to the name the ask draws,
    /// word and name are never shown at once (the record's own pressed
    /// frame carries no word either). Where the record is not, a sheet
    /// label at the fallback place, chosen it blinks, the only cue a
    /// pictureless map can give.
    fn arrow_base(
        sprites: &mut Vec<Sprite>,
        band: &Band,
        paint: &MenuPaint,
        arrow: &ArrowPaint,
        arrow_index: usize,
        press: &Press,
    ) {
        let standing_art = if press.invitation && !press.chosen {
            arrow.start.as_ref().or(arrow.pose.as_ref())
        } else {
            arrow.pose.as_ref()
        };
        let spot = menu::FALLBACK_ARROW_SPOTS[arrow_index % menu::FALLBACK_ARROW_SPOTS.len()];
        if let Some(piece) = standing_art {
            let shift = if press.chosen { menu::PRESS_SHIFT } else { [0, 0] };
            place(sprites, piece, band, shift);
        } else if press.invitation && (press.chosen || press.blink) {
            if let Some(label) = paint.invitation.as_ref() {
                place_label(sprites, label, band, spot, true);
            }
        } else if let Some(label) = arrow.label.as_ref()
            && (!press.chosen || press.blink)
        {
            place_label(sprites, label, band, spot, true);
        }
    }

    /// The other half of the held ask: the chapter's own name, laid
    /// after EVERY arrow so it is the foreground of the map's chapter
    /// art — the only moment the map ever spells a chapter's name ("on
    /// hold should appears names", asked 2026-12-02; "levels titles in
    /// menu should be foreground, not be cover by arrows", the same
    /// day). The arrow's own half of the press — the standing pose,
    /// shifted — stands in `arrow_base`; the name is this half.
    fn arrow_name(sprites: &mut Vec<Sprite>, band: &Band, arrow: &ArrowPaint) {
        if let Some(piece) = arrow.name.as_ref() {
            place(sprites, piece, band, [0, 0]);
        }
    }

    /// The ask the pointer holds OVER A SCREEN: one of its rows, or the
    /// corner word that opened it — standing on that word is the ask
    /// that closes the screen again. Same taking law as the map's
    /// (`pointer_ask`): taken on moving onto it; a resting pointer
    /// never overrules the keys.
    fn pointer_screen(frame: &mut MenuFrame, paint: Option<&MenuPaint>, screen: menu::Screen) {
        let held = match (frame.pointer, paint) {
            (Some(pt), Some(paint)) => Self::word_over(pt, paint)
                .filter(|ask_index| menu::CORNERS[*ask_index].screen() == Some(screen))
                .map(menu::Ask::Corner)
                .or_else(|| Self::item_over(pt, paint, screen).map(menu::Ask::Item)),
            _ => None,
        };
        if held.is_some() {
            frame.asked = true;
        }
        if held != frame.held_ask {
            if let Some(held) = held {
                frame.cursor = match held {
                    menu::Ask::Corner(ask_index) | menu::Ask::Item(ask_index) => ask_index,
                    menu::Ask::Arrow(_) => frame.cursor,
                };
            }
            frame.held_ask = held;
        }
    }

    /// A corner screen over the map: the block's own `OPTIONS.PCX`
    /// plate whole in the map's band, the OPCJE form `OPCJEBK.SEQ` on
    /// it — the title, the four labels and the two slider tracks, as
    /// the record spells them — then the switches' answers and the
    /// form's own two bottom words. Where a record is not, the sheet
    /// spells its words at the same places instead (missing art costs
    /// only its art). The options show their CURRENT values; the
    /// credits say their lines and nothing else. The chosen row stands
    /// emphasised: an option's value word swaps to the other one its
    /// ask would answer with (so the ask reads before it is taken), a
    /// chosen bottom word takes its record's emphasized frame, and a
    /// sheet word blinks where the sheet draws it.
    fn draw_screen(
        sprites: &mut Vec<Sprite>,
        paint: Option<&MenuPaint>,
        band: &Band,
        frame: &MenuFrame,
        screen: menu::Screen,
        values: &Options,
    ) {
        let Some(paint) = paint else { return };
        let art = &paint.screen;
        if let Some((tex, width, height)) = art.plate {
            sprites.push(Sprite {
                tex,
                src: [0, 0, width, height],
                dst: [band.left, band.top, 320.0 * band.scale, 200.0 * band.scale],
                mode: SpriteMode::Normal,
            });
        }
        if screen == menu::Screen::Opcje
            && let Some(form) = art.form.as_ref()
        {
            place(sprites, form, band, [0, 0]);
        }
        // The corner that opened the screen draws itself on it, and
        // while the ask stands on it (the keys in the corner group or
        // the pointer on the word) it is the closing ask: emphasized.
        let corner = match screen {
            menu::Screen::Opcje => menu::Corner::Opcje,
            menu::Screen::Autorzy => menu::Corner::Autorzy,
        };
        let corner_index = menu::CORNERS.iter().position(|corner_record| *corner_record == corner).unwrap_or(0);
        let word_chosen =
            frame.held_ask == Some(menu::Ask::Corner(corner_index)) || (frame.corners && frame.cursor == corner_index);
        let blink = frame.held.rem_euclid(1.0) < 0.5;
        Self::draw_one_word(sprites, paint, band, corner_index, Cue { asked: word_chosen, blink });
        let rows = screen_rows(screen);
        // The chosen row follows the ask that HOLDS: the pointer on a
        // row chooses that row, and the pointer on the corner word
        // chooses no row at all. With nothing held, it is the one
        // cursor the keys walked.
        let chosen = match frame.held_ask {
            Some(menu::Ask::Item(item_index)) => Some(item_index % rows),
            Some(menu::Ask::Corner(_)) | Some(menu::Ask::Arrow(_)) => None,
            _ => frame.asked.then(|| frame.cursor % rows).filter(|_| !frame.corners),
        };
        if screen == menu::Screen::Opcje {
            Self::draw_option_rows(sprites, art, band, chosen, values, blink);
            Self::draw_screen_words(sprites, art, band, chosen, rows, blink);
        } else {
            for (item_index, label) in art.credits.iter().enumerate() {
                place_label(sprites, label, band, [menu::CREDITS_CENTER_X, menu::CREDITS_ROWS[item_index]], false);
            }
            // The credits screen is the one screen the records carry no
            // form for, so it keeps the sheet's single closing word.
            Self::draw_word_pair(
                sprites,
                band,
                [None, None],
                Some(&art.cancel_word),
                menu::SCREEN_CANCEL_ROW,
                Cue { asked: chosen == Some(rows - 1), blink },
            );
        }
    }

    /// The OPCJE rows: each answer where the form's own column stands,
    /// from the record that carries it — and every row shows the state
    /// it STANDS, moved only by the ask itself. What the cursor chooses
    /// is the records' own SELECTION pose: the chosen row holds the
    /// emphasized frame of its current word, a chosen bar its
    /// emphasized knob (the pairs' four frames are the records', read
    /// 2026-12-02; the state-not-the-cursor law is asked 2026-12-02:
    /// "it should change state only after click, same sliders"). A row
    /// whose label the form does not spell is labelled by the sheet —
    /// or by the repository's own art for it, `menu::AUTHORED_LABELS`
    /// — and a row whose picture is missing speaks its state with the
    /// sheet's words, as every missing picture does.
    fn draw_option_rows(
        sprites: &mut Vec<Sprite>,
        screen: &ScreenPaint,
        band: &Band,
        chosen: Option<usize>,
        values: &Options,
        blink: bool,
    ) {
        for (row_index, label) in screen.options.iter().enumerate() {
            if !menu::row_in_form(row_index) {
                match screen.option_labels.get(row_index).and_then(|piece| piece.as_ref()) {
                    // The authored label stands by the label column's
                    // edge, as every label the form spells does.
                    Some(piece) => place(sprites, piece, band, menu::OPTION_LABEL_EDGE),
                    None => {
                        if chosen != Some(row_index) || blink {
                            place_label(sprites, label, band, menu::OPTION_ROWS[row_index], false);
                        }
                    }
                }
            }
            let cue = Cue { asked: chosen == Some(row_index), blink };
            // The row shows the state it STANDS — always. The cursor
            // never moves a switch (asked 2026-12-02: "when i touch
            // cursor in joystick option it changes state to opposite,
            // it should change state only after click, same sliders");
            // what the cursor does change is the RECORDS' own selection
            // pose: the chosen row holds the emphasized frame of its
            // current word, a chosen bar its emphasized knob. The ask
            // itself is what moves the state (`Game::toggle_option`).
            let shown = values.value(row_index);
            let row_line = menu::OPTION_ROWS[row_index][1];
            if menu::value_pair(row_index) == Some(menu::ValueKind::Slider) {
                if screen.bar_full.is_some() && screen.bar_empty.is_some() {
                    Self::draw_slider(sprites, screen, band, row_index - 1, level_of(shown), cue.asked);
                    continue;
                }
                // No form, no bar: the row says its state in words.
                let sheet = if shown.is_on() { &screen.on } else { &screen.off };
                Self::draw_word_pair(
                    sprites,
                    band,
                    [None, None],
                    Some(sheet),
                    [menu::OPTION_VALUE_X, row_line],
                    Cue { asked: false, blink: false },
                );
                continue;
            }
            let on_row = shown.is_on();
            let pair = match menu::value_pair(row_index) {
                Some(menu::ValueKind::Difficulty) => &screen.difficulty,
                Some(menu::ValueKind::YesNo) => &screen.yes_no,
                // Slider rows were answered above; the engine's row
                // shares the yes/no pair (menu::value_pair).
                _ => continue,
            };
            let art = if on_row { pair.on.as_ref() } else { pair.off.as_ref() };
            let emphasis = if on_row { pair.on_em.as_ref() } else { pair.off_em.as_ref() };
            let sheet = if on_row { &screen.on } else { &screen.off };
            Self::draw_word_pair(sprites, band, [art, emphasis], Some(sheet), [menu::OPTION_VALUE_X, row_line], cue);
        }
    }

    /// One row's bar, filled to the level it shows: the record's own bar
    /// for the filled part, the record's own emptied groove for the rest,
    /// both standing exactly where the record drew them — so a row at
    /// its top step is the record's picture pixel for pixel, and only a
    /// row below it shows anything the engine decided.
    fn draw_slider(
        sprites: &mut Vec<Sprite>,
        screen: &ScreenPaint,
        band: &Band,
        track: usize,
        level: u32,
        asking: bool,
    ) {
        let (Some(full), Some(empty)) = (screen.bar_full.as_ref(), screen.bar_empty.as_ref()) else { return };
        let [track_left, track_right, track_line] = menu::OPTION_TRACKS[track];
        let (track_width, bar_height) = (full.width as i32, menu::OPTION_BAR_H);
        let (fill, bar_line) =
            (menu::slider_fill(level, track_left, track_right).min(track_width), track_line - bar_height / 2);
        let quad = |paint: &Paint, src: i32, at: i32, span: i32| Sprite {
            tex: paint.tex,
            src: [src as u32, 0, span as u32, bar_height as u32],
            dst: [
                band.left + at as f32 * band.scale,
                band.top + bar_line as f32 * band.scale,
                span as f32 * band.scale,
                bar_height as f32 * band.scale,
            ],
            mode: SpriteMode::Normal,
        };
        if fill > 0 {
            sprites.push(quad(full, 0, track_left, fill));
        }
        if fill < track_width {
            sprites.push(quad(empty, fill, track_left + fill, track_width - fill));
        }
        // The record's own knob, stood AT the filled edge: `SCROLL.SEQ`
        // is anchored at its own middle (pinned by
        // `the_option_words_are_the_pairs_the_form_asks_for`), so the
        // spot is where its middle stands. A chosen row holds the
        // record's emphasized knob, as every chosen word does.
        let knob = if asking { screen.knob_em.as_ref() } else { screen.knob.as_ref() };
        if let Some(knob_piece) = knob {
            place(sprites, knob_piece, band, [(track_left + fill).min(track_right), track_line]);
        }
    }

    /// The screen's two bottom words, OK and ANULUJ, in their records'
    /// plain and emphasized frames — the sheet's words where the
    /// records are not.
    fn draw_screen_words(
        sprites: &mut Vec<Sprite>,
        screen: &ScreenPaint,
        band: &Band,
        chosen: Option<usize>,
        rows: usize,
        blink: bool,
    ) {
        let rows = rows - menu::SCREEN_BUTTONS;
        Self::draw_word_pair(
            sprites,
            band,
            [screen.ok.as_ref(), screen.ok_em.as_ref()],
            Some(&screen.ok_word),
            menu::SCREEN_OK_ROW,
            Cue { asked: chosen == Some(rows), blink },
        );
        Self::draw_word_pair(
            sprites,
            band,
            [screen.cancel.as_ref(), screen.cancel_em.as_ref()],
            Some(&screen.cancel_word),
            menu::SCREEN_CANCEL_ROW,
            Cue { asked: chosen == Some(rows + 1), blink },
        );
    }

    /// One word of a screen, art first: the record's plain frame, or
    /// its emphasized one when the ask stands on it, and only where no
    /// art carries the word, the sheet's — at the place `spot` names
    /// (the art's own anchor already stands it there, so an art word is
    /// placed at [0,0]). A sheet word blinks when asked, as everywhere
    /// else a chosen pictureless word blinks.
    fn draw_word_pair(
        sprites: &mut Vec<Sprite>,
        band: &Band,
        art: [Option<&Paint>; 2],
        sheet: Option<&Paint>,
        spot: [i32; 2],
        cue: Cue,
    ) {
        let chosen_art = if cue.asked { art[1].or(art[0]) } else { art[0] };
        match chosen_art {
            // The record's own anchor is its place; a row's spot only
            // moves the word up or down to sit CENTRED on that row, so
            // one pair's frames serve every row of their kind and the
            // form's lettering stays exactly where it was drawn.
            Some(piece) => {
                let centre = -piece.anchor[1] + piece.height as i32 / 2;
                place(sprites, piece, band, [0, spot[1] - centre]);
            }
            None => {
                if let Some(label) = sheet
                    && (!cue.asked || cue.blink)
                {
                    place_label(sprites, label, band, [spot[0], spot[1] - (label.height as i32 / 2)], false);
                }
            }
        }
    }

    /// One corner word, plain or emphasized, art or sheet label — the
    /// same picture `draw_words` puts on the map, asked for one corner
    /// so a screen can carry its own word.
    fn draw_one_word(sprites: &mut Vec<Sprite>, paint: &MenuPaint, band: &Band, word_index: usize, cue: Cue) {
        let Some(word) = paint.words.get(word_index) else { return };
        let art = if cue.asked { &word.emphasis } else { &word.plain };
        match art.as_ref() {
            Some(piece) => place(sprites, piece, band, [0, 0]),
            None => {
                if !cue.asked || cue.blink {
                    place_label(sprites, &word.label, band, menu::FALLBACK_WORD_SPOTS[word_index], false);
                }
            }
        }
    }
    /// The chapters the map CARRIES: the count the records were read
    /// at, and the count the catalog lists — whichever is more, the
    /// same law `menu::read_art` uses to size the arrows. Standing is a
    /// subset of this (`menu::stands`: the run's reached prefix, or all
    /// of it under the unlock-all word); with no window only the
    /// catalog's count is there to carry.
    fn map_carried(paint: Option<&MenuPaint>, frame: &MenuFrame) -> usize {
        paint.map(|paint| paint.arrows.len()).unwrap_or(0).max(frame.entries.len())
    }

    /// Which chapters stand on the map right now — the one answer the
    /// picture (`frame_map`) and the keys (`menu_group`) both use, so
    /// the cursor can never walk past what is drawn.
    pub(crate) fn map_standing(&self) -> Vec<usize> {
        let RunState::Menu(frame) = &self.run else { return Vec::new() };
        let slugs: Vec<String> = frame.entries.iter().map(|entry| entry.slug.clone()).collect();
        menu::stands(
            Self::map_carried(self.app.menu_paint.as_ref(), frame),
            &slugs,
            &self.progress,
            self.app.launch.unlock_all,
        )
    }
}

/// Is a point inside a rectangle on the map's 320×200 band. The map's
/// asks are answered by the picture's region — the same rectangle the
/// frame draws — so a hit test and a draw can never drift apart.
pub(crate) fn inside(rect: (f32, f32, f32, f32), pt: [f32; 2]) -> bool {
    pt[0] >= rect.0 && pt[0] < rect.0 + rect.2 && pt[1] >= rect.1 && pt[1] < rect.1 + rect.3
}

/// What a row's value is worth as a bar level: a switch is silence or
/// the top step, a slider its own level. Only asked for a slider row;
/// the other half is here so no row can stop the picture.
fn level_of(value: OptionValue) -> u32 {
    match value {
        OptionValue::Level(level) => level,
        OptionValue::Bool(on) => u32::from(on) * menu::SLIDER_STEPS,
    }
}

/// The rectangle an anchored picture covers on the map: the record's
/// own place, exactly as `place` draws it.
pub(crate) fn art_rect(piece: &Paint) -> (f32, f32, f32, f32) {
    (-piece.anchor[0] as f32, -piece.anchor[1] as f32, piece.width as f32, piece.height as f32)
}

/// The rectangle a sheet label covers in a missing picture's place —
/// centred on its fallback spot, `below` standing it one line under,
/// exactly as `place_label` draws it.
fn sheet_rect(piece: &Paint, spot: [i32; 2], below: bool) -> (f32, f32, f32, f32) {
    let top = if below { spot[1] as f32 + 6.0 } else { spot[1] as f32 };
    (spot[0] as f32 - piece.width as f32 * 0.5, top, piece.width as f32, piece.height as f32)
}

/// The rectangle a screen word's ART covers, exactly as
/// `Game::draw_word_pair` draws it: the record's own place moved so the
/// word's middle stands on the row's spot. A screen's hit test and its
/// picture come from one place.
pub(crate) fn word_rect(piece: &Paint, spot: [i32; 2]) -> (f32, f32, f32, f32) {
    let shift_line = spot[1] - (-piece.anchor[1] + piece.height as i32 / 2);
    (-piece.anchor[0] as f32, (-piece.anchor[1] + shift_line) as f32, piece.width as f32, piece.height as f32)
}

/// …and the rectangle a SHEET word covers where a record does not —
/// centred on the same spot, as the same drawer stands it.
fn sheet_word_rect(piece: &Paint, spot: [i32; 2]) -> (f32, f32, f32, f32) {
    (
        spot[0] as f32 - piece.width as f32 * 0.5,
        spot[1] as f32 - piece.height as f32 * 0.5,
        piece.width as f32,
        piece.height as f32,
    )
}

/// Place one uploaded picture at a spot on the map's 320×200 band,
/// scaled to it, minus the picture's own anchor — the same subtraction
/// every placed picture obeys (`menu::Composed::anchor`). The records
/// put their pictures on the map through this; `spot` is their place.
fn place(sprites: &mut Vec<Sprite>, piece: &Paint, band: &Band, spot: [i32; 2]) {
    let (screen_left, screen_top) = (band.left + spot[0] as f32 * band.scale, band.top + spot[1] as f32 * band.scale);
    sprites.push(Sprite {
        tex: piece.tex,
        src: [0, 0, piece.width, piece.height],
        dst: [
            screen_left - piece.anchor[0] as f32 * band.scale,
            screen_top - piece.anchor[1] as f32 * band.scale,
            piece.width as f32 * band.scale,
            piece.height as f32 * band.scale,
        ],
        mode: SpriteMode::Normal,
    });
}

/// A sheet label CENTRED on its fallback spot, so no word hangs off the
/// map whatever its length. `below` stands it one line under the spot —
/// under an arrow — else at it, as a corner word does.
fn place_label(sprites: &mut Vec<Sprite>, piece: &Paint, band: &Band, spot: [i32; 2], below: bool) {
    let (screen_left, screen_top) = (band.left + spot[0] as f32 * band.scale, band.top + spot[1] as f32 * band.scale);
    let top = if below { screen_top + 6.0 * band.scale } else { screen_top };
    sprites.push(Sprite {
        tex: piece.tex,
        src: [0, 0, piece.width, piece.height],
        dst: [
            screen_left - piece.width as f32 * band.scale * 0.5,
            top,
            piece.width as f32 * band.scale,
            piece.height as f32 * band.scale,
        ],
        mode: SpriteMode::Normal,
    });
}

#[cfg(test)]
mod tests;
