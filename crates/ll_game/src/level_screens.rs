//! What the LEVEL shows about itself: the pause plate, the back-to-menu
//! ask, and the help board — the screens every level's own `.MNU`
//! records define, carried by that bundle's `manifest.screens` and drawn
//! from the pictures it carries in `screens/` (asked 2026-12-03:
//! "during play level on press F1 should appears pomoc/help board …
//! on press P should appears animated red pause title and game should
//! stop, on press esc should appears yellow titles with question that
//! back to menu, all assets to it seems be now in unclaimed dir").
//!
//! The composition is the one law every other picture here uses: a
//! record line places a frame at its offset and the frame's own
//! `source_anchor` compensates its canvas, so a picture stands at
//! `(entry.x − anchor.x, entry.y − anchor.y)` on the authored 320×200
//! canvas — the arithmetic of `frame_box` at the engine root and of
//! `menu::read_art` for the map, on the map's own canvas constants
//! (`menu::BACK_W`/`BACK_H`). Nothing here is measured off the pixels
//! or hard-typed: what stands, where, and at which speed all comes
//! from the level's bundle.
//!
//! The keys are the records' own too. A `DOMENU.MNU` carries its answer
//! words with the game's own comments (`;T||t`, `;N||n`, `;Esc`) and
//! numbers each word to its button (`button=…,1` beside `key=84,1`); a
//! `POMOCn.MNU` ends with `key=27,0` — Escape, no button, the close —
//! and pairs the arrow codes (587, 589) with its `prev`/`next`
//! buttons; a `PAUZA.MNU` carries the single `key=0,1` — code 0 is the
//! wildcard, the same any-key exit a deflation's record names for
//! itself (`A_DEAD(33)=|K_ANY`). The page a `next`/`prev` button jumps
//! to is the number the record writes as that button's arg (measured
//! across the shipped blocks: zaria-01 p1 `next→2, prev→2`; junction
//! p1 `next→2, prev→3`, p3 `next→1` — the wrap is written out, page
//! by page, so the engine never invents one).
//!
//! The ask is INTERACTIVE, as its own record says it should be: the
//! `cursor=mouse.seq` line names the drawn pointer, the buttons carry
//! ids their `key=` lines answer, and the words' sheets carry a second
//! — STOOD — face. Standing on a word (mouse) or walking onto one
//! (Left/Right) holds it, that face draws, and the confirm word, a
//! click, or the record's own letter answers it. That shape — hover,
//! walk, confirm, click — is the map's law, applied here because it is
//! the same ask (asked 2026-12-03: "powrót do menu is not interactive
//! i cant click ore use keyboard to select tak/nie"); the record
//! itself keys no walk word, so the walk keys are this engine's, the
//! map's own.
//!
//! Two readings are this engine's, said plainly: the animation arg is
//! counted in ticks of the original's own 50 ms engine clock (the same
//! clock `placement_sprites` names for a hit blink); a `background=`
//! line may name the level's own background LAYER, and one does for
//! junction (`background=junction.pcx` is that bundle's only layer),
//! read as the whole picture. (`palette=` lines are still passed over:
//! the colours were resolved into the pictures at cook time.) The
//! records are not interpreted beyond that: an unknown line is passed
//! over, exactly as `ll_format::mnu` promises.
//!
//! The screen borrows the WINDOW, not the mixer: no `physics_tick`
//! runs while it stands, but the level's tune keeps playing through it
//! — asked so on 2026-12-03 ("that functionality shouldn't stop music
//! in background"), and the same shape every other window-owner here
//! keeps (a film borrows the window, not the world).

use ll_cook::manifest::{Manifest, ScreenDef};
use ll_render::{FrameUnavailable, Sprite, SpriteMode};
use winit::keyboard::KeyCode;

use crate::keymap::KeyAction;
use crate::menu::{BACK_H, BACK_W};
use crate::state::{Game, RunState};
use crate::view::whole_level;

/// Which of the level's own screens stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScreenKind {
    /// The block's `PAUZA.MNU`: the animated plate over the stopped level.
    Pause,
    /// The block's `DOMENU.MNU`: the back-to-menu ask over the stopped level.
    QuitAsk,
    /// The block's `POMOC…` pages: the help board, page by page.
    Help,
}

impl ScreenKind {
    /// The screen name the block's record carries for this screen. The
    /// help pages are named by their own numbers and ordered by them —
    /// the records name them `POMOC1`, `POMOC2`, …
    fn screen_name(&self) -> &'static str {
        match self {
            ScreenKind::Pause => "pauza",
            ScreenKind::QuitAsk => "domenu",
            ScreenKind::Help => "pomoc",
        }
    }

    fn what(&self) -> &'static str {
        match self {
            ScreenKind::Pause => "pause",
            ScreenKind::QuitAsk => "back-to-menu ask",
            ScreenKind::Help => "help board",
        }
    }
}

/// One picture a screen line places: the sheet the bundle names, and
/// the frames of it this entry shows — one for a `static`/`button`,
/// every one for an `anime`/`canime`. Each frame carries its pixels
/// (`src`) and where it stands on the authored 320×200 canvas (`dst`):
/// the entry's place minus that frame's own `source_anchor`, the
/// frame-local law, computed once when the screen stands.
#[derive(Debug, Clone)]
struct Picture {
    sheet: String,
    frames: Vec<(u32, u32, u32, u32, [f32; 4])>,
    /// Milliseconds per frame while cycling; `None` stands still.
    every_ms: Option<u64>,
}

/// One button a page stands: which picture draws it, and what standing
/// on it and answering is — the words the art's own name states
/// (`tak`→Yes, `nie`→No, `next`→Next, `prev`→Prev, the same reading
/// `check_record_keys` uses). Buttons walk in canvas x order, so a
/// Left key reaches the word on the left.
#[derive(Debug, Clone, Copy)]
struct Select {
    picture: usize,
    asked: ScreenAsk,
}

/// One screen as the records define it: its pictures in the record's
/// order (draw order is sprite-push order, as everywhere here), the
/// buttons it can be stood on and the drawn pointer its `cursor=` line
/// names (both read since 2026-12-03 — asked "powrót do menu is not
/// interactive i cant click ore use keyboard to select tak/nie"; the
/// records themselves carry the `cursor=mouse.seq` line and the
/// words' two faces, so the interactivity is the record's own), and
/// the pages its own `next`/`prev` buttons name. Its `key=` lines are
/// read and checked when the page is composed (see `compose`'s check)
/// and answered by `asked_by`.
#[derive(Debug, Clone)]
struct Page {
    name: String,
    pictures: Vec<Picture>,
    /// The selectable buttons in canvas x order.
    select: Vec<Select>,
    /// The pointer picture this screen draws, placed at the mouse and
    /// nowhere else; `None` when the record names no `cursor=`.
    cursor: Option<Picture>,
    next: Option<usize>,
    prev: Option<usize>,
}

impl Page {
    /// Which button the canvas point stands on, if any — the same
    /// standing test the map's pointer ask uses.
    fn stands_on(&self, at: [f32; 2]) -> Option<usize> {
        self.select.iter().position(|s| {
            let [l, t, r, b] = self.pictures[s.picture].frames[0].4;
            at[0] >= l && at[0] < r && at[1] >= t && at[1] < b
        })
    }
}

/// A level screen standing in front of the window. `clock` is the wall
/// clock — a still's only clock, exactly as the title card's; the
/// fixed step never runs while this stands, so the level waits.
/// `grab` is the button the keyboard has walked onto and `hover` the
/// one the mouse stands on — the map's two states exactly (its
/// `cursor` and `held_ask`): either marks a word chosen, the walk
/// answers the walked, a click answers the stood, and the frames
/// redraw `hover`'s stand each frame the mouse moves.
#[derive(Debug, Clone)]
pub(crate) struct ScreenShow {
    kind: ScreenKind,
    pages: Vec<Page>,
    page: usize,
    clock: f32,
    grab: Option<usize>,
    hover: Option<usize>,
}

/// `foo.seq` → `foo`: the records name their pictures by their own
/// stems; the bundle names them the same, lower-cased.
fn stem(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(s, _)| s)
}

/// The sheet a screen name names: a `screens_art` picture first —
/// the cook sorted the screens' own art there from the records'
/// `file=`/`value=` lines, and the test
/// `the_level_carries_every_picture_its_own_screens_name` holds it for
/// every block — then anything else the bundle carries (a picture no
/// record names, one of the level's own sheets). A name that matches
/// none of those but matches a LAYER is the whole plane, read as one
/// frame: junction's `background=junction.pcx` (the module doc says
/// so). `None` when the bundle carries no such picture, which the
/// composer says out loud.
enum Found {
    Sheet(ll_cook::manifest::SpriteSheet),
    Plane(ll_cook::manifest::BakedLayer),
}

fn picture_named(manifest: &Manifest, name: &str) -> Option<Found> {
    let listed =
        manifest.screens_art.iter().chain(&manifest.unclaimed).chain(&manifest.sheets).find(|s| s.name == name);
    if let Some(s) = listed {
        return Some(Found::Sheet(s.clone()));
    }
    manifest.layers.iter().find(|l| l.name == name).map(|l| Found::Plane(l.clone()))
}

/// What a key code the record speaks means on this engine's keyboard.
/// Measured across all thirteen blocks: 27 is Escape, 78/110 are N/n,
/// 84/116 are T/t, and 587/589 ride the `prev`/`next` buttons — the
/// arrow keys. A code outside this list is said out loud, never
/// guessed.
fn record_key(code: i32) -> Option<KeyCode> {
    match code {
        27 => Some(KeyCode::Escape),
        78 | 110 => Some(KeyCode::KeyN),
        84 | 116 => Some(KeyCode::KeyT),
        587 => Some(KeyCode::ArrowLeft),
        589 => Some(KeyCode::ArrowRight),
        _ => None,
    }
}

/// Stand one record's pictures up, and read the page numbers its own
/// buttons point at. `page_numbers` is the bundle's order for THIS
/// kind's screens: a button's arg of `3` means the screen whose number
/// is 3 — `next→pomoc3`, wherever the bundle happens to list it.
fn compose(manifest: &Manifest, kind: ScreenKind, def: &ScreenDef, page_numbers: &[i32]) -> Page {
    let mut pictures = Vec::new();
    let mut select: Vec<Select> = Vec::new();
    let mut cursor = None;
    let mut keys = Vec::new();
    let mut buttons: Vec<(i32, String)> = Vec::new();
    let mut next = None;
    let mut prev = None;
    for e in &def.entries {
        match e.kind.as_str() {
            "background" | "static" | "button" | "anime" | "canime" => {
                let Some(p) = placed_picture(manifest, def, e) else { continue };
                let picture_at = pictures.len();
                // A button's second face is its STOOD face — the words
                // carry it (both ask words draw 1 px larger when held);
                // which word answers what is the art's own name.
                if e.kind == "button"
                    && let Some(asked) = e.file.as_deref().and_then(|f| word_ask(stem(f)))
                {
                    select.push(Select { picture: picture_at, asked });
                }
                pictures.push(p);
                // Which page the button jumps to is the number the
                // record itself writes, and which button is which is
                // the art's own name — the `next`/`prev` the records
                // carry beside their arrow keys.
                if let (Some(file), Some(to)) = (e.file.as_deref(), e.arg) {
                    let target = page_numbers.iter().position(|n| *n == to);
                    match stem(file) {
                        "next" => next = target,
                        "prev" => prev = target,
                        _ => {}
                    }
                    buttons.push((to, stem(file).to_owned()));
                }
            }
            "key" => keys.push((e.x, e.y)),
            // `cursor=` names this screen's drawn pointer: the mouse's
            // own picture, placed where the mouse stands (read since
            // the interactivity ask; the module doc says the law).
            "cursor" => {
                if let Some(mut p) = placed_picture(manifest, def, e) {
                    p.frames.truncate(1);
                    cursor = Some(p);
                }
            }
            // `palette=`: colours resolved into the pictures at cook
            // time. Any other line is one this engine has no law for
            // — passed over, as the format promises.
            _ => {}
        }
    }
    check_record_keys(kind, def, &keys, &buttons);
    select.sort_by(|a, b| pictures[a.picture].frames[0].4[0].partial_cmp(&pictures[b.picture].frames[0].4[0]).unwrap());
    Page { name: def.name.clone(), pictures, select, cursor, next, prev }
}

/// What the art's own name says standing on it answers. The words are
/// the records': `tak`/`nie` on the ask, `next`/`prev` on the help.
fn word_ask(name: &str) -> Option<ScreenAsk> {
    match name {
        "tak" => Some(ScreenAsk::Yes),
        "nie" => Some(ScreenAsk::No),
        "next" => Some(ScreenAsk::Next),
        "prev" => Some(ScreenAsk::Prev),
        _ => None,
    }
}

/// One picture line stood up: the bundle's picture named by the line,
/// every frame of it placed by the frame-local law — the entry's
/// place minus that frame's own `source_anchor` (module head). A
/// still shows its one frame; an `anime`/`canime` shows all of them
/// and cycles at its arg's speed, counted in ticks of the original's
/// own 50 ms engine clock — this engine's reading of a number the
/// records give no unit for, said in the module doc. A name the
/// bundle does not carry is said, and the line passes.
fn placed_picture(manifest: &Manifest, def: &ScreenDef, e: &ll_cook::manifest::ScreenEntry) -> Option<Picture> {
    let named = e.value.as_deref().or(e.file.as_deref())?;
    let animating = matches!(e.kind.as_str(), "anime" | "canime");
    let mut frames: Vec<(u32, u32, u32, u32, [f32; 4])> = match picture_named(manifest, stem(named)) {
        None => {
            log::warn!("the {} screen names {named}, the bundle does not carry it: passed", def.name);
            return None;
        }
        Some(Found::Plane(layer)) => {
            let (l, t) = (e.x as f32, e.y as f32);
            vec![(0, 0, layer.size.w, layer.size.h, [l, t, l + layer.size.w as f32, t + layer.size.h as f32])]
        }
        Some(Found::Sheet(sheet)) => sheet
            .frames
            .iter()
            .map(|f| {
                let l = f64::from(e.x - f.source_anchor.x) as f32;
                let t = f64::from(e.y - f.source_anchor.y) as f32;
                (f.x, f.y, f.w, f.h, [l, t, l + f.w as f32, t + f.h as f32])
            })
            .collect(),
    };
    if !matches!(e.kind.as_str(), "anime" | "canime" | "button") {
        // A background or a word that is no one's button shows its
        // one face; a button keeps the STOOD face its sheet carries.
        frames.truncate(1);
    }
    if frames.is_empty() {
        return None;
    }
    let every_ms = animating.then_some(u64::from(e.arg.unwrap_or(2).max(1) as u32) * 50);
    Some(Picture { sheet: stem(named).to_owned(), frames, every_ms })
}

/// A record's `key=` lines ARE the answering law: check every one of
/// them against the table, and say the words when a record keys a
/// code this engine does not speak or means something the table would
/// answer differently. (`key=0,1` is the wildcard code — the pause
/// kind's own first arm answers it. Where a page gives two buttons
/// the same id — zaria-01's `next` and `prev` both id 2 — the line
/// cannot say which button it means, and the arrow codes in
/// `asked_by` do; the line is then checked only for the id standing
/// on a real button.)
fn check_record_keys(kind: ScreenKind, def: &ScreenDef, keys: &[(i32, i32)], buttons: &[(i32, String)]) {
    for (code, id) in keys {
        if *code == 0 {
            continue;
        }
        let named: Vec<&str> = buttons.iter().filter(|(b, _)| *b == *id).map(|(_, art)| art.as_str()).collect();
        let expected = match id {
            0 => ScreenAsk::No,
            _ => match named.len() {
                0 => {
                    log::warn!("the {} screen keys {code} to button {id}, which the page carries: passed", def.name);
                    continue;
                }
                1 => match named[0] {
                    "tak" => ScreenAsk::Yes,
                    "nie" => ScreenAsk::No,
                    "next" => ScreenAsk::Next,
                    "prev" => ScreenAsk::Prev,
                    _ => continue,
                },
                _ => ScreenAsk::Nothing,
            },
        };
        let Some(key) = record_key(*code) else {
            log::warn!("the {} screen keys {code}, a word this engine does not speak: passed", def.name);
            continue;
        };
        if expected != ScreenAsk::Nothing && asked_by(kind, None, Some(key)) != expected {
            log::warn!(
                "the {} screen keys {code} to {}, but the table answers {:?}: the law is checked, not assumed",
                def.name,
                named[0],
                asked_by(kind, None, Some(key))
            );
        }
    }
}

/// The screens this level's own records define, in the order the
/// records' page numbers give them. `None` when the bundle carries no
/// such screen — the caller says so, like every missing input.
fn screens_of(manifest: &Manifest, kind: ScreenKind) -> Option<Vec<Page>> {
    let named: Vec<&ScreenDef> = match kind {
        ScreenKind::Pause | ScreenKind::QuitAsk => {
            manifest.screens.iter().filter(|s| s.name == kind.screen_name()).collect()
        }
        ScreenKind::Help => {
            let mut pages: Vec<(u32, &ScreenDef)> = manifest
                .screens
                .iter()
                .filter_map(|s| {
                    let digits = s.name.strip_prefix(kind.screen_name())?;
                    digits.parse::<u32>().ok().map(|n| (n, s))
                })
                .collect();
            pages.sort_by_key(|(n, _)| *n);
            pages.into_iter().map(|(_, s)| s).collect()
        }
    };
    if named.is_empty() {
        return None;
    }
    let numbers: Vec<i32> = named
        .iter()
        .map(|s| s.name.strip_prefix(kind.screen_name()).and_then(|d| d.parse::<i32>().ok()).unwrap_or(0))
        .collect();
    Some(named.iter().map(|def| compose(manifest, kind, def, &numbers)).collect())
}

impl ScreenShow {
    fn page(&self) -> &Page {
        &self.pages[self.page]
    }

    /// The word that STANDS: the one the pointer holds, or failing
    /// that the one the keyboard walked onto — the map's two states,
    /// either marking a word chosen.
    fn stood(&self) -> Option<usize> {
        self.hover.or(self.grab)
    }

    /// The walk: Left/Right step the stand across the page's words,
    /// wrapping — the map's cursor law, "wrapping an equal number of
    /// times stands back at the start". An unwalked screen starts at
    /// the end the key names: Left takes the leftmost word.
    fn walk(&mut self, right: bool) {
        let n = self.page().select.len();
        if n == 0 {
            return;
        }
        self.grab = Some(match self.grab {
            None => {
                if right {
                    n - 1
                } else {
                    0
                }
            }
            Some(k) => {
                if right {
                    (k + 1) % n
                } else {
                    (k + n - 1) % n
                }
            }
        });
        self.hover = None;
    }

    /// Turn to the page a `prev`/`next` answer names — the number the
    /// record's own button carries. The stand starts over with the
    /// page, as it does with the screen.
    fn turn(&mut self, asked: ScreenAsk) {
        let target = if asked == ScreenAsk::Next { self.page().next } else { self.page().prev };
        if let Some(target) = target.filter(|t| *t < self.pages.len()) {
            self.page = target;
            self.clock = 0.0;
            self.grab = None;
            self.hover = None;
        }
    }

    /// Which frame of a picture this clock shows: every frame in turn,
    /// at the record's own speed; a still keeps its one — unless it is
    /// the stood word, which draws the second face its own sheet
    /// carries, the held face the records painted.
    fn frame_of(&self, p: &Picture, picture_at: usize) -> usize {
        if let Some(i) = self.stood()
            && self.page().select.get(i).is_some_and(|s| s.picture == picture_at)
        {
            return 1.min(p.frames.len() - 1);
        }
        match p.every_ms {
            None => 0,
            Some(ms) => ((self.clock * 1000.0) as u64 / ms) as usize % p.frames.len(),
        }
    }

    /// The page's pictures as sprites over the frozen level: the
    /// records' canvas (the map's `BACK_W × BACK_H`) covers the
    /// camera's whole view, so world px per canvas px is the view's
    /// own scale — the picture stands in front of the window at any
    /// zoom and under a full-level view. A stood word draws its
    /// second face. The screen's own `cursor=` picture is NOT one of
    /// the screen's pictures: pushed last it stands at the mouse,
    /// and its pixels are RAW world pixels — word for word the
    /// numbers `frame_map` draws its cursor at, on the same
    /// `view_size` world both cameras frame — so the ask's pointer
    /// and the map's are one cursor at one size at every zoom
    /// (asked 2026-12-03: "cursor size is not consistent, should be
    /// scaled to same size like in main menu"; nothing of the
    /// picture it points into — no band, no canvas scale — towers
    /// it, which is what the map's 2026-12-02 law always meant).
    fn page_sprites(
        &self,
        level: &crate::assets::LevelAssets,
        camera: &ll_render::Camera,
        at: Option<[f32; 2]>,
    ) -> Vec<Sprite> {
        let (kx, ky) = (camera.view_width / BACK_W as f32, camera.view_height / BACK_H as f32);
        let texture = |name: &str| {
            level
                .screens_art
                .get(name)
                .or_else(|| level.unclaimed.get(name))
                .or_else(|| level.sheets.get(name))
                .or_else(|| level.layers.get(name))
                .copied()
        };
        let mut sprites = Vec::new();
        let mut push = |p: &Picture, frame: usize| {
            let Some(tex) = texture(&p.sheet) else { return };
            let (sx, sy, sw, sh, [l, t, r, b]) = p.frames[frame];
            sprites.push(Sprite {
                tex,
                src: [sx, sy, sw, sh],
                dst: [camera.left + l * kx, camera.top + t * ky, (r - l) * kx, (b - t) * ky],
                mode: SpriteMode::Normal,
            });
        };
        for (i, p) in self.page().pictures.iter().enumerate() {
            push(p, self.frame_of(p, i));
        }
        if let (Some(pt), Some(c)) = (at, self.page().cursor.as_ref())
            && let Some(tex) = texture(&c.sheet)
        {
            let (sx, sy, sw, sh, _) = c.frames[0];
            sprites.push(Sprite {
                tex,
                src: [sx, sy, sw, sh],
                dst: cursor_world_rect(camera, pt, c.frames[0]),
                mode: SpriteMode::Normal,
            });
        }
        sprites
    }
}

/// Whether the window's system cursor must stand aside while this
/// screen stands: exactly when the standing page draws the record's
/// own pointer — two pointers would else stand at once (the map
/// states the law in `flow::show_menu`'s `set_cursor_visible`). The
/// shipped ask and help pages every name a `cursor=`, and no pause
/// plate does, so the system's stays over a plate: the record says
/// nothing to draw (asked 2026-12-03: "system and game cursor are
/// visible in same time").
fn hides_system_cursor(show: &ScreenShow) -> bool {
    show.page().cursor.is_some()
}

/// The drawn pointer's world rectangle: it STANDS at the mouse —
/// the canvas place, at this screen's own scale, with the record's
/// entry offset riding on it — and its `sw × sh` record pixels and
/// that offset are RAW WORLD PIXELS. These are `frame_map`'s
/// numbers word for word (place at the picture's scale, sheet at
/// raw px): the menu camera and the level camera frame the same
/// `view_size` world, so one function states one cursor, one size,
/// on the map and behind the ask alike — at every zoom and window of
/// THAT frame. Nothing of the picture the pointer points into — no
/// band, no canvas scale — scales it (asked 2026-12-03: "cursor size
/// is not consistent, should be scaled to same size like in main
/// menu"). The frame is part of the law: under `--world-view` the
/// level camera frames the level's own rectangle instead
/// (`view::cam_view`), and there a page and its pointer follow that
/// view's scale — scoped in docs/architecture.md §The level's own
/// screens, not broken by it.
fn cursor_world_rect(camera: &ll_render::Camera, pt: [f32; 2], frame: (u32, u32, u32, u32, [f32; 4])) -> [f32; 4] {
    let (kx, ky) = (camera.view_width / BACK_W as f32, camera.view_height / BACK_H as f32);
    let (sw, sh, [l, t, ..]) = (frame.2, frame.3, frame.4);
    [camera.left + pt[0] * kx + l, camera.top + pt[1] * ky + t, sw as f32, sh as f32]
}

/// What a level screen is ASKED by a key: one table, every screen's
/// answering law in one place, beside the records it reads. Only
/// presses reach it — `heard`'s `fresh` law, so a release answers
/// nothing. And F11 is never the screen's to swallow (asked
/// 2026-12-02: the window's shape belongs to the window).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScreenAsk {
    Resume,
    /// The ask's own `tak`: the map takes the run.
    Yes,
    No,
    Nothing,
    /// The help page its `prev` button names.
    Prev,
    /// The help page its `next` button names.
    Next,
    /// Walk the stand onto the next word (asked 2026-12-03: the ask
    /// is to be selectable, as its own record — buttons, faces,
    /// pointer — says it should be).
    GrabLeft,
    GrabRight,
    /// Answer the word that stands. The engine's confirm word, the
    /// same one every other ask here uses.
    Confirm,
}

pub(crate) fn asked_by(kind: ScreenKind, action: Option<KeyAction>, code: Option<KeyCode>) -> ScreenAsk {
    if matches!(action, Some(KeyAction::ToggleFullscreen)) {
        return ScreenAsk::Nothing;
    }
    match kind {
        // `key=0,1`: the wildcard code — the same any-key exit a
        // deflation's own record names for itself (`|K_ANY`).
        ScreenKind::Pause => ScreenAsk::Resume,
        ScreenKind::QuitAsk => match (action, code) {
            // The record's own words first: T = tak (`key=84,1`,
            // `;T||t`), N/n/Esc = nie (`key=78,2`/`key=110,2`/
            // `key=27,2`, `;N||n`, `;Esc`). They answer wherever a
            // stand is — the records key the words themselves.
            (_, Some(KeyCode::KeyT)) => ScreenAsk::Yes,
            (Some(KeyAction::Quit), _) | (_, Some(KeyCode::Escape | KeyCode::KeyN)) => ScreenAsk::No,
            // The words can also be STOOD and then answered: the walk
            // is this engine's shape for the ask (the record gives no
            // walk key — the interactivity is asked for by the user
            // 2026-12-03, and the map's walk law is the rule applied
            // here), and the confirm word is every other ask's.
            (Some(KeyAction::MoveLeft), _) | (_, Some(KeyCode::ArrowLeft)) => ScreenAsk::GrabLeft,
            (Some(KeyAction::MoveRight), _) | (_, Some(KeyCode::ArrowRight)) => ScreenAsk::GrabRight,
            (Some(KeyAction::Jump), _) | (_, Some(KeyCode::Enter | KeyCode::Space)) => ScreenAsk::Confirm,
            _ => ScreenAsk::Nothing,
        },
        ScreenKind::Help => match (action, code) {
            // `key=27,0` — Escape, no button: the close. The arrow
            // codes ride the `prev`/`next` buttons' own keys (587 and
            // 589 beside them, in every block); F1 closes what F1
            // opened — this engine's courtesy, not a record's. The
            // confirm word turns a page, as the reference build's
            // selector reads its pages with Left/Right/Enter.
            (Some(KeyAction::Quit | KeyAction::Help), _) | (_, Some(KeyCode::Escape)) => ScreenAsk::No,
            (Some(KeyAction::MoveLeft), _) | (_, Some(KeyCode::ArrowLeft)) => ScreenAsk::Prev,
            (Some(KeyAction::MoveRight), _)
            | (_, Some(KeyCode::ArrowRight))
            | (Some(KeyAction::Jump), _)
            | (_, Some(KeyCode::Enter | KeyCode::Space)) => ScreenAsk::Next,
            _ => ScreenAsk::Nothing,
        },
    }
}

// --- the run's side: the state table's two arms, standing a screen
// up, answering one, framing one. The ARMS stay in `state_key` — the
// state table is the engine root's law — but what they DO lives here,
// with the screens (the 2026-12-01 pattern: the handling moves to the
// module that owns the action). ---

/// The level at its controls, asked by a key: whether one of the
/// level's own screens should stand. True means the key was the
/// screen's and reaches no one else; false is the key's still the
/// world's. This is the ONLY window the screens open in — while a
/// title, a cut, a film or the map owns the window, those states'
/// own key laws stand and these keys are not asked (2026-12-03, the
/// user: the three keys work "only during play level, not when
/// movies/animation are playing or title is showing"). The ask is the
/// level's own `DOMENU` record: while it can be read, Escape is its
/// question, not the leaving word; a bundle whose records carry no
/// such screen keeps the old word, and says so (every missing input
/// is named).
pub(crate) fn opening_key(
    game: &mut Game,
    action: Option<KeyAction>,
    code: Option<KeyCode>,
    down: bool,
    fresh: bool,
    event_loop: &winit::event_loop::ActiveEventLoop,
) -> bool {
    if !fresh || !down {
        return false;
    }
    match (action, code) {
        (Some(KeyAction::Pause), _) => game.open_level_screen(ScreenKind::Pause),
        (Some(KeyAction::Help), _) => game.open_level_screen(ScreenKind::Help),
        (Some(KeyAction::Quit), _) | (None, Some(KeyCode::Escape)) => {
            if game.open_level_screen(ScreenKind::QuitAsk) {
                true
            } else {
                event_loop.exit();
                true
            }
        }
        _ => false,
    }
}

/// A standing screen, asked by a key. Only presses answer — the
/// records' answering law, the table `asked_by`. A release still
/// belongs to the keys, so a hand that let go of the walk while the
/// plate stood is not still holding it when the level plays again.
/// F11 shapes the window as under a film.
pub(crate) fn standing_key(
    game: &mut Game,
    action: Option<KeyAction>,
    code: Option<KeyCode>,
    down: bool,
    fresh: bool,
) -> bool {
    if fresh {
        game.answer_level_screen(action, code);
    } else if !down
        && let Some(
            a @ (KeyAction::MoveLeft
            | KeyAction::MoveRight
            | KeyAction::MoveUp
            | KeyAction::MoveDown
            | KeyAction::Jump
            | KeyAction::Equip
            | KeyAction::Use
            | KeyAction::Throw),
        ) = action
    {
        game.lion_key(a, false, false);
    }
    !matches!(action, Some(KeyAction::ToggleFullscreen))
}

impl Game {
    /// Stand one of the level's own screens in front of the window.
    /// The fixed step stops with the state table — the level waits,
    /// exactly as it does for a title card — and the one-shot latches
    /// are let go, the same law `start_level` keeps for a frame that
    /// owns the window. Nothing touches the mixer: the level's tune
    /// plays on behind the screen (the ask at the module head).
    /// Returns whether the screen stood: a bundle whose records carry
    /// none says so, and the key falls back to what it meant before
    /// the records were read at all.
    pub(crate) fn open_level_screen(&mut self, kind: ScreenKind) -> bool {
        let Some(level) = self.world.level.as_ref() else {
            return false;
        };
        let Some(pages) = screens_of(&level.manifest, kind) else {
            log::warn!("the level carries no {} screen: the key passes", kind.what());
            return false;
        };
        self.jump_latch = false;
        self.equip_latch = false;
        self.use_latch = false;
        self.throw_latch = false;
        log::info!(
            "the level's {} stands: {} (the level waits, the tune plays on)",
            kind.what(),
            pages.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", ")
        );
        let hover = self
            .frame_rect()
            .zip(self.app.pointer)
            .and_then(|(r, (mx, my))| pages[0].stands_on(Self::pointer_on_canvas(&r, mx, my)));
        self.run = RunState::LevelScreen(Box::new(ScreenShow { kind, pages, page: 0, clock: 0.0, grab: None, hover }));
        self.sync_system_cursor();
        true
    }

    /// Keep the window's system cursor in step with the standing
    /// screen — asked on every transition a screen makes: opening,
    /// turning a page, coming down (answered TAK, `show_menu` hides
    /// the system cursor its own way). The law is the record's:
    /// `hides_system_cursor`.
    fn sync_system_cursor(&mut self) {
        let hidden = match &self.run {
            RunState::LevelScreen(show) => hides_system_cursor(show),
            _ => false,
        };
        if let Some(w) = &self.app.window {
            w.set_cursor_visible(!hidden);
        }
    }

    /// The rectangle this window's picture is presented into — the
    /// very one `frame_for` gives the presentation, read for input
    /// mapping too. `None` with no window (an offscreen test, a
    /// measurement).
    fn frame_rect(&self) -> Option<ll_render::DrawRect> {
        let window = self.app.window.as_ref()?;
        let size = window.inner_size();
        Some(
            crate::view::frame_for(
                whole_level(&self.app.args, self.world.level.as_ref()),
                self.app.zoom,
                size.width,
                size.height,
            )
            .0,
        )
    }

    /// Where the window's mouse stands on the record's canvas: the
    /// same inverse of the frame rectangle `frame_menu` uses for the
    /// map's 320×200.
    fn pointer_on_canvas(rect: &ll_render::DrawRect, mx: f64, my: f64) -> [f32; 2] {
        [
            ((mx - f64::from(rect.x)) * BACK_W as f64 / f64::from(rect.width.max(1))) as f32,
            ((my - f64::from(rect.y)) * BACK_H as f64 / f64::from(rect.height.max(1))) as f32,
        ]
    }

    /// Answer the key a standing screen hears. Presses only reach it;
    /// a release belongs to the keys, not to the screen (its held
    /// state keeps honest through the window's law in `state_key`).
    pub(crate) fn answer_level_screen(&mut self, action: Option<KeyAction>, code: Option<KeyCode>) {
        let kind = match &self.run {
            RunState::LevelScreen(show) => show.kind,
            _ => return,
        };
        let asked = asked_by(kind, action, code);
        self.apply_ask(asked);
    }

    /// A click answers exactly the word the pointer stands on, exactly
    /// the map's law: standing on it holds it, and the click answers
    /// the hold. A click standing on nothing asks nothing.
    pub(crate) fn level_screen_click(&mut self) {
        let RunState::LevelScreen(show) = &mut self.run else { return };
        let Some(i) = show.hover else { return };
        let Some(sel) = show.page().select.get(i).copied() else { return };
        show.grab = Some(i);
        self.apply_ask(sel.asked);
    }

    /// One answered ask, however it was asked — key or click.
    fn apply_ask(&mut self, asked: ScreenAsk) {
        match asked {
            ScreenAsk::Nothing => {}
            asked @ (ScreenAsk::GrabLeft | ScreenAsk::GrabRight) => {
                let RunState::LevelScreen(show) = &mut self.run else { return };
                show.walk(asked == ScreenAsk::GrabRight);
            }
            ScreenAsk::Confirm => {
                let RunState::LevelScreen(show) = &self.run else { return };
                let Some(i) = show.stood() else { return };
                let Some(sel) = show.page().select.get(i).copied() else { return };
                let asked = sel.asked;
                self.apply_ask(asked);
            }
            asked @ (ScreenAsk::Prev | ScreenAsk::Next) => {
                let RunState::LevelScreen(show) = &mut self.run else { return };
                show.turn(asked);
                self.sync_system_cursor();
            }
            ScreenAsk::Resume | ScreenAsk::No => {
                let RunState::LevelScreen(show) = &self.run else { return };
                log::info!("the level's {} comes down: the level plays again", show.kind.what());
                self.run = RunState::Playing;
                self.sync_system_cursor();
            }
            ScreenAsk::Yes => {
                log::info!("the ask was answered yes: the map takes the run");
                self.world.sound.stop_music();
                self.show_menu();
            }
        }
    }

    /// One frame of a standing screen: the level presented exactly as
    /// it stopped — no `physics_tick`, no playback advance — with the
    /// record's pictures over it, animated on the wall clock as the
    /// title card's beat is kept. The 320×200 canvas the records write
    /// in maps to the whole visible view, so the picture stands in
    /// front of the window at any zoom and under a full-level view.
    /// The frame also reads the pointer: standing on a word holds it
    /// (the word's own STOOD face is what its sheet carries) and the
    /// screen's `cursor=` picture is drawn last, at the mouse, at the
    /// map's raw-pixel size — one cursor, one size, map and ask
    /// alike (`cursor_world_rect`).
    pub(crate) fn frame_level_screen(&mut self, dt: f32) {
        {
            let RunState::LevelScreen(show) = &mut self.run else { return };
            show.clock += dt;
        }
        let Some((action, frame_idx)) = self.advance_playback(0.0) else { return };
        let Some((camera, mut sprites, armor_lens)) = self.build_frame(action, frame_idx, 0.0) else { return };
        // Where the mouse stands on the record's canvas. The drawn
        // pointer is `cursor_world_rect`'s: the map's raw-pixel
        // cursor at the map's own size, whatever the zoom (asked
        // 2026-12-03: "cursor size is not consistent").
        let rect = self.frame_rect();
        let at = rect.zip(self.app.pointer).map(|(r, (mx, my))| Self::pointer_on_canvas(&r, mx, my));
        {
            let RunState::LevelScreen(show) = &mut self.run else { return };
            let held = at.and_then(|pt| show.page().stands_on(pt));
            show.hover = held;
        }
        {
            let RunState::LevelScreen(show) = &self.run else { return };
            if let Some(level) = self.world.level.as_ref() {
                sprites.append(&mut show.page_sprites(level, &camera, at));
            }
        }
        let (Some(_window), Some(renderer), Some(surface)) =
            (self.app.window.clone(), &mut self.app.renderer, &self.app.surface)
        else {
            return;
        };
        let Some(rect) = rect else { return };
        let frame = match renderer.begin_frame(surface) {
            Ok(frame) => frame,
            Err(FrameUnavailable::Outdated | FrameUnavailable::Lost | FrameUnavailable::Skipped) => return,
        };
        match &armor_lens {
            Some(lens) => renderer.draw_to_window_with_lens(&frame, &rect, &camera, &sprites, lens),
            None => renderer.draw_to_window(&frame, &rect, &camera, &sprites),
        }
        renderer.end_frame(frame);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Args;
    use crate::flow::tests::zaria_01;
    use clap::Parser;
    use ll_cook::manifest::Manifest;
    use ll_render::Renderer;
    use std::path::Path;

    /// One shipped bundle, read exactly as the game reads it. These
    /// manifests are inputs this repository carries and stages
    /// (docs/provenance.md): a missing one is a broken checkout.
    fn bundle(slug: &str) -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(format!("assets_cooked/{slug}"));
        let text = std::fs::read_to_string(dir.join("manifest.ron"))
            .unwrap_or_else(|_| panic!("{slug}'s bundle is staged here and is not: docs/provenance.md"));
        ron::from_str(&text).expect("a shipped manifest parses")
    }

    fn picture<'a>(page: &'a Page, sheet: &str) -> &'a Picture {
        page.pictures.iter().find(|p| p.sheet == sheet).unwrap_or_else(|| panic!("the screen draws {sheet}"))
    }

    /// The pause plate, position and all: the record places it at its
    /// offset with the frame's own anchor compensating — `pauza.seq`
    /// frame 0 stands at (−anchor) = (116,86) — and its 41 frames
    /// cycle at the record's arg 2, read as ticks of the 50 ms clock.
    /// No `background` line, no background picture: the stopped level
    /// shows through.
    #[test]
    fn the_pause_plate_stands_where_its_record_puts_it() {
        let pages = screens_of(&bundle("zaria-01"), ScreenKind::Pause).expect("zaria-01 carries PAUZA.MNU");
        assert_eq!(pages.len(), 1, "the block defines one pause screen");
        assert_eq!(pages[0].name, "pauza");
        assert_eq!(pages[0].pictures.len(), 1, "the plate is the screen's only picture");
        let p = picture(&pages[0], "pauza");
        assert_eq!(p.frames.len(), 41, "every frame of the plate cycles — that is the animation");
        assert_eq!(p.every_ms, Some(100), "arg 2 on the 50 ms engine clock");
        let (sx, sy, sw, sh, [l, t, r, b]) = p.frames[0];
        assert_eq!((sx, sy, sw, sh), (0, 0, 92, 26), "the frame's pixels");
        assert_eq!((l, t, r, b), (116.0, 86.0, 208.0, 112.0), "and where the anchor places them");
    }

    /// The ask, position and all: the yellow question at (36,60), the
    /// two words under it at (86,105) and (170,106) — all from the
    /// frames' anchors, none typed here. The words are buttons and
    /// carry TWO faces each — idle and stood — and the record's
    /// `cursor=` line names the drawn pointer at its own 24×24; the
    /// walk order is the words' canvas order, tak left of nie. The
    /// answer law is the records' `;T||t`, `;N||n`, `;Esc` — checked
    /// by the test below against every shipped block.
    #[test]
    fn the_ask_stands_where_its_record_puts_it() {
        let pages = screens_of(&bundle("zaria-01"), ScreenKind::QuitAsk).expect("zaria-01 carries DOMENU.MNU");
        let page = &pages[0];
        assert_eq!(page.name, "domenu");
        for (sheet, at) in [("powrot", (36.0, 60.0)), ("tak", (86.0, 105.0)), ("nie", (170.0, 106.0))] {
            let p = picture(page, sheet);
            let [l, t, ..] = p.frames[0].4;
            assert_eq!((l, t), at, "{sheet} stands where its frame's anchor puts it");
        }
        assert_eq!(picture(page, "powrot").frames.len(), 1, "the question is no one's button: one face");
        for sheet in ["tak", "nie"] {
            assert_eq!(picture(page, sheet).frames.len(), 2, "{sheet} carries its STOOD face — the record's, not ours");
        }
        let walked = |s: &str| picture(page, s).frames[0].4[0];
        assert!(walked("tak") < walked("nie"), "the walk goes left to right in canvas order");
        let asks: Vec<ScreenAsk> = page.select.iter().map(|s| s.asked).collect();
        assert_eq!(asks, [ScreenAsk::Yes, ScreenAsk::No], "the left word answers tak, the right nie");
        let cursor = page.cursor.as_ref().expect("the record's own cursor= line names a pointer");
        assert_eq!((cursor.sheet.as_str(), cursor.frames[0].2, cursor.frames[0].3), ("mouse", 24, 24));
        // Standing tests: on a word, between them, outside all.
        assert_eq!(page.stands_on([100.0, 120.0]), Some(0), "the pointer stands on tak");
        assert_eq!(page.stands_on([200.0, 120.0]), Some(1), "and on nie");
        assert_eq!(page.stands_on([160.0, 90.0]), None, "the question itself is nobody's button");
    }

    /// The ask's pointer is the map's pointer, one size: `frame_map`
    /// draws its cursor at raw record pixels in the world it frames —
    /// `view_size(zoom)` (view.rs) — and the level camera frames the
    /// same world at the same units. So the two are pinned by one
    /// arithmetic: the sheet is 24×24 raw world px at every zoom,
    /// placed at its canvas place with the record's anchor offset in
    /// raw px (asked 2026-12-03: "cursor size is not consistent,
    /// should be scaled to same size like in main menu").
    #[test]
    fn the_ask_pointer_is_the_maps_pointer_size() {
        // The record's own mouse.seq: 24×24, its tip 1 px into the sheet.
        let frame = (0, 0, 24, 24, [1.0, 0.0, 25.0, 24.0]);
        let at = [100.0, 50.0]; // where the mouse stands on the record's canvas
        for zoom in [1.0f32, 2.0, 4.0] {
            // The view both cameras hold: `view_size`'s frame.
            let camera = ll_render::Camera::new(1000.0, 500.0, 1280.0 / zoom, 720.0 / zoom);
            let [dx, dy, dw, dh] = cursor_world_rect(&camera, at, frame);
            assert_eq!([dw, dh], [24.0, 24.0], "raw record pixels, as frame_map draws them, at any zoom");
            // Its place: the canvas place at this screen's scale, plus
            // the record's +1 px tip offset in raw px — the map's
            // anchor subtraction, same sign, same units.
            let (kx, ky) = (1280.0 / zoom / BACK_W as f32, 720.0 / zoom / BACK_H as f32);
            assert_eq!(
                [dx - camera.left, dy - camera.top],
                [at[0] * kx + 1.0, at[1] * ky],
                "at the place it points, anchor-compensated in raw px"
            );
        }
    }

    /// The help board is the level's OWN: every bundle answers for its
    /// own pages — zaria-01 two, junction three (the records say so,
    /// and junction's `background=junction.pcx` names its own
    /// background LAYER, read as the whole plane), ena2 one. The page
    /// each `next`/`prev` button jumps to is the number the record
    /// writes as its arg, wrap included.
    #[test]
    fn the_help_pages_are_the_levels_own_in_the_records_own_order() {
        let m = bundle("zaria-01");
        let pages = screens_of(&m, ScreenKind::Help).expect("zaria-01 carries POMOC1/2.MNU");
        assert_eq!(
            pages.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
            ["pomoc1", "pomoc2"],
            "the records' own page numbers order the pages"
        );
        assert_eq!(
            (pages[0].next, pages[0].prev),
            (Some(1), Some(1)),
            "p1: next→pomoc2, prev→pomoc2 — the record's own numbers"
        );
        assert_eq!((pages[1].next, pages[1].prev), (Some(0), Some(0)));
        let back = picture(&pages[0], "back");
        assert_eq!(back.frames.len(), 1, "one board background");
        assert_eq!(back.frames[0].2, 320, "the authored canvas it covers");

        let j = bundle("junction");
        let pages = screens_of(&j, ScreenKind::Help).expect("junction carries three help pages");
        assert_eq!(pages.len(), 3);
        assert_eq!(
            (pages[0].next, pages[0].prev),
            (Some(1), Some(2)),
            "the wrap is written in the records, page by page"
        );
        assert_eq!((pages[2].next, pages[2].prev), (Some(0), Some(1)));
        assert_eq!(picture(&pages[0], "junction").frames[0].2, 320, "its own background LAYER stands behind it");

        let e = bundle("ena2");
        let pages = screens_of(&e, ScreenKind::Help).expect("ena2 carries one help page");
        assert_eq!(pages.len(), 1, "a block that defines one page shows one page");
        assert_eq!((pages[0].next, pages[0].prev), (None, None), "and its record names no turning");
    }

    /// The engine speaks every key the shipped records name — code 0
    /// (the wildcard) or one `record_key` bridges. A record keying a
    /// word the engine does not speak is said out loud by `compose`
    /// for a bundle from another tree; for these bundles it never is.
    #[test]
    fn the_engine_speaks_every_key_the_shipped_records_name() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join("assets_cooked");
        let mut seen = 0;
        for entry in std::fs::read_dir(&root).expect("the staged bundles are here") {
            let dir = entry.expect("a bundle entry").path();
            let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
            let Ok(manifest) = ron::from_str::<Manifest>(&text) else { continue };
            for screen in &manifest.screens {
                for e in screen.entries.iter().filter(|e| e.kind == "key") {
                    seen += 1;
                    assert!(e.x == 0 || record_key(e.x).is_some(), "{} keys {}, no word for it", screen.name, e.x);
                }
            }
        }
        assert!(seen >= 66, "every block's screens carry their keys — saw {seen}");
    }

    /// Two pointers never stand at once, and which screens say so is
    /// the records' own: every shipped ask and help page names a
    /// `cursor=` — the system cursor must stand aside there — and no
    /// shipped pause plate does, so the system's stays over the
    /// plate. Read per page, per staged bundle (asked 2026-12-03:
    /// "system and game cursor are visible in same time").
    #[test]
    fn the_records_say_which_screens_hide_the_system_cursor() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join("assets_cooked");
        let mut seen = [0; 3];
        for entry in std::fs::read_dir(&root).expect("the staged bundles are here") {
            let dir = entry.expect("a bundle entry").path();
            let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
            let Ok(manifest) = ron::from_str::<Manifest>(&text) else { continue };
            for (i, kind) in [ScreenKind::QuitAsk, ScreenKind::Help, ScreenKind::Pause].iter().enumerate() {
                let Some(pages) = screens_of(&manifest, *kind) else { continue };
                seen[i] += pages.len();
                let drawn = !matches!(kind, ScreenKind::Pause);
                for page in 0..pages.len() {
                    let show =
                        ScreenShow { kind: *kind, pages: pages.clone(), page, clock: 0.0, grab: None, hover: None };
                    assert_eq!(
                        hides_system_cursor(&show),
                        drawn,
                        "{}/{} page {page}: the record {} a cursor= line",
                        dir.file_name().unwrap().to_string_lossy(),
                        kind.what(),
                        if drawn { "names" } else { "names no" }
                    );
                }
            }
        }
        assert!(seen.iter().all(|n| *n >= 12), "every staged block carries all three screens — saw {seen:?}");
    }

    /// One table, every screen's law. A press only (releases never
    /// answer), F11 never the screen's, the records' letters for the
    /// ask, the walk and confirm of the interactive ask (asked
    /// 2026-12-03), and one wildcard for the pause — the same any-key
    /// exit a deflation's own record names.
    #[test]
    fn one_table_answers_every_level_screen() {
        use KeyAction as K;
        use KeyCode as C;
        let table: Vec<(ScreenKind, Option<K>, Option<C>, ScreenAsk)> = vec![
            (ScreenKind::Pause, None, Some(C::KeyM), ScreenAsk::Resume),
            (ScreenKind::Pause, Some(K::MoveRight), None, ScreenAsk::Resume),
            (ScreenKind::Pause, Some(K::ToggleFullscreen), None, ScreenAsk::Nothing),
            (ScreenKind::QuitAsk, None, Some(C::KeyT), ScreenAsk::Yes),
            (ScreenKind::QuitAsk, None, Some(C::KeyN), ScreenAsk::No),
            (ScreenKind::QuitAsk, Some(K::Quit), Some(C::Escape), ScreenAsk::No),
            (ScreenKind::QuitAsk, None, Some(C::Enter), ScreenAsk::Confirm),
            (ScreenKind::QuitAsk, Some(K::Jump), Some(C::Space), ScreenAsk::Confirm),
            (ScreenKind::QuitAsk, Some(K::MoveRight), Some(C::ArrowRight), ScreenAsk::GrabRight),
            (ScreenKind::QuitAsk, Some(K::MoveLeft), Some(C::ArrowLeft), ScreenAsk::GrabLeft),
            (ScreenKind::QuitAsk, Some(K::ZoomIn), None, ScreenAsk::Nothing),
            (ScreenKind::Help, Some(K::Quit), Some(C::Escape), ScreenAsk::No),
            (ScreenKind::Help, Some(K::Help), Some(C::F1), ScreenAsk::No),
            (ScreenKind::Help, Some(K::MoveLeft), None, ScreenAsk::Prev),
            (ScreenKind::Help, Some(K::MoveRight), None, ScreenAsk::Next),
            (ScreenKind::Help, None, Some(C::ArrowLeft), ScreenAsk::Prev),
            (ScreenKind::Help, None, Some(C::ArrowRight), ScreenAsk::Next),
            // The confirm word turns the page, as the reference
            // build's selector reads its pages.
            (ScreenKind::Help, Some(K::Jump), None, ScreenAsk::Next),
            (ScreenKind::Help, None, Some(C::Enter), ScreenAsk::Next),
            (ScreenKind::Help, Some(K::ToggleFullscreen), None, ScreenAsk::Nothing),
        ];
        for (kind, action, code, asked) in table {
            assert_eq!(asked_by(kind, action, code), asked, "{kind:?}: {action:?}/{code:?}");
        }
    }

    /// The world waits behind a standing screen: no fixed-step tick,
    /// no playback advance, the lion exactly where he stopped — while
    /// the records' own word lets him go. (The music law — the tune
    /// plays on — is the same shape: nothing here touches the mixer.)
    #[test]
    fn a_standing_screen_stops_the_fixed_step_and_the_records_word_lets_go() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        assert!(game.start_level(&zaria_01()));
        game.run = RunState::Playing;
        let (steps, lion_x, lion_y) = (
            game.phys_steps,
            game.world.lion.as_ref().expect("the lion").x,
            game.world.lion.as_ref().expect("the lion").y,
        );
        assert!(game.open_level_screen(ScreenKind::Pause), "zaria-01's own record defines the plate");
        // The REAL frame: the state table's LevelScreen arm owns the
        // whole frame, so `physics_tick` is never reached — whatever
        // the wall clock says between calls.
        for _ in 0..8 {
            game.frame();
        }
        assert_eq!(game.phys_steps, steps, "the fixed step waits while the plate stands");
        let lion = game.world.lion.as_ref().expect("the lion");
        assert_eq!((lion.x, lion.y), (lion_x, lion_y), "and the level is exactly where it stopped");
        let RunState::LevelScreen(show) = &game.run else { panic!("the plate stands") };
        assert_eq!(show.kind, ScreenKind::Pause);
        game.answer_level_screen(Some(KeyAction::ToggleMusic), None);
        assert!(matches!(game.run, RunState::Playing), "any key — the record's wildcard — lets go");
    }

    /// A yes answered at the ask hands the run to the map — the
    /// record's own `tak`, and the same edge every other level-to-map
    /// hand uses.
    #[test]
    fn the_asks_tak_hands_the_run_to_the_map() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        assert!(game.start_level(&zaria_01()));
        game.run = RunState::Playing;
        assert!(game.open_level_screen(ScreenKind::QuitAsk));
        game.answer_level_screen(None, Some(KeyCode::KeyT));
        assert!(matches!(game.run, RunState::Menu(_)), "T answers the records own tak: the map takes the run");
    }

    /// The ask's tak takes the level's speakers down with the run
    /// (asked 2026-12-03: "walkman music keeps playing in the main
    /// menu after leaving play" — the sit's song stood when the ask
    /// answered yes, and the menu heard it ever after). The game's own
    /// mute keeps the real device away; the mixer is the test's, so
    /// the question stays about WHICH voices stand, never about a card.
    #[test]
    fn the_asks_tak_takes_the_levels_speakers_down_with_it() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        assert!(game.start_level(&zaria_01()));
        game.run = RunState::Playing;
        // The level's own bank and tunes on a test mixer — the rows,
        // names and rates are the shipped ones, no device is involved.
        game.world.sound = crate::sound::Sound::open_for_tests(std::path::Path::new("assets_cooked/zaria-01"));
        // The level heard and standing as if the lion had walked to its
        // water and sat down with his radio: the tune, the waterfall,
        // and the song its `[A_BORRING sample=2]` row names.
        game.world.sound.play_music();
        game.world.sound.stand("wodospad.wav", 1.0);
        game.world.sound.stand_index(2, 1.0);
        game.world.walkman_song = Some(2);
        assert_eq!(game.world.sound.standing_voices(), 3, "the tune, the water and the radio all stand");
        assert!(game.open_level_screen(ScreenKind::QuitAsk));
        game.answer_level_screen(None, Some(KeyCode::KeyT));
        assert!(matches!(game.run, RunState::Menu(_)), "the tak still takes the map");
        assert_eq!(game.world.sound.standing_voices(), 0, "and nothing of the level plays under the menu");
    }

    /// The ask is interactive (asked 2026-12-03): the walk stands on
    /// a word — the left key takes the left word, the walk wraps —
    /// and the confirm word answers the word that stands. Nie answered
    /// plays on; tak answered takes the map.
    #[test]
    fn the_walk_stands_on_a_word_and_the_confirm_answers_it() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        assert!(game.start_level(&zaria_01()));
        game.run = RunState::Playing;

        assert!(game.open_level_screen(ScreenKind::QuitAsk));
        game.answer_level_screen(Some(KeyAction::MoveLeft), None);
        let RunState::LevelScreen(show) = &game.run else { panic!("the ask stands") };
        assert_eq!(show.stood(), Some(0), "Left stands the hold on tak — the left word");
        game.answer_level_screen(Some(KeyAction::MoveRight), None);
        game.answer_level_screen(Some(KeyAction::MoveRight), None);
        let RunState::LevelScreen(show) = &game.run else { panic!("still standing") };
        assert_eq!(show.stood(), Some(0), "the walk wraps — twice right stands back where it started");
        game.answer_level_screen(Some(KeyAction::MoveRight), None);
        game.answer_level_screen(Some(KeyAction::Jump), None);
        assert!(matches!(game.run, RunState::Playing), "nie stood and was confirmed: the level plays again");
        assert!(game.open_level_screen(ScreenKind::QuitAsk));
        game.answer_level_screen(Some(KeyAction::MoveLeft), None);
        game.answer_level_screen(None, Some(KeyCode::Space));
        assert!(matches!(game.run, RunState::Menu(_)), "tak stood and Space confirmed: the map takes the run");
    }

    /// A click answers exactly the word the pointer stands on — the
    /// map's law. A click standing on nothing asks nothing.
    #[test]
    fn a_click_answers_exactly_the_word_the_pointer_stands_on() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        assert!(game.start_level(&zaria_01()));
        game.run = RunState::Playing;
        assert!(game.open_level_screen(ScreenKind::QuitAsk));
        game.level_screen_click();
        assert!(matches!(game.run, RunState::LevelScreen(_)), "a click standing on nothing asks nothing");
        let RunState::LevelScreen(show) = &mut game.run else { return };
        show.hover = Some(0); // the frames set this from the pointer; stands_on is pinned above
        game.level_screen_click();
        assert!(matches!(game.run, RunState::Menu(_)), "standing on tak and clicking answers tak");
    }
}
