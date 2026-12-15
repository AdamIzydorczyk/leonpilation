//! Authored HUD belt (`belka.des`) and death-cut sprite builders.

use ll_format::manifest::HudItem;
use ll_render::{Sprite, SpriteMode, TexId};

use crate::assets::{self, LevelAssets};
use crate::follow::FollowCam;
use crate::items::{Inventory, ItemKind};
use crate::lion::{self, PHYS_DT};
use crate::present::sprites::sheet_frame;
use crate::rows::ROW_MS_IN_S;
use crate::tunables::Tunables;

/// Half of a hurt body's blink cycle, in physics steps: one iteration
/// of the original's 50 ms engine clock, so the hit is visible for as
/// long as it is real — the window itself is the hurt reaction's own
/// rows (`Lion::hit_from`, `Creature::hit_by_lion`).
pub(super) const BLINK_TICKS: u64 = (lion::ENGINE_ITERATION / PHYS_DT) as u64;

/// Half of the won crown part's blink cycle, in physics steps: four of
/// the engine's own 50 ms iterations. The belt's crown art carries no rows
/// — `crown.seq` is two pictures, the crown and the crown with a jewel set
/// in it — so no record gives this part a pace, and the only blink clock
/// this engine owns is the 50 ms beat above. The hurt blink's own half
/// period is far too quick to read as anything but damage, so the part
/// flashes on four of those beats (asked 2026-12-05: "restored crown part
/// should blinking"). The pace is the engine's; nothing here invents a
/// second clock.
pub(super) const CROWN_BLINK_TICKS: u64 = 4 * BLINK_TICKS;

/// THE WON CROWN PICTURES ITSELF AND THEN GOES. The crown at the middle of
/// the view is the show of a part JUST won, not a banner the run carries:
/// it stands for six whole cycles of the blink above — 144 steps of the
/// engine's fixed beat, 2.4 s, long enough to read the part set and see
/// it flash twice — and then it is gone, and nothing draws a crown until
/// another part is won (`World::crown_won_at`, armed at the win itself).
/// CITED, NOT DROPPED: this repository drew it for the rest of the level,
/// from the first part won to the last frame (the user, 2026-12-08, at the
/// cooked `hud/korona.png` itself: "should dissapear after while, now not
/// disapearing"). No record states a length — `crown.seq` is two pictures
/// and carries no rows — so this length is the engine's, stated here beside
/// the blink clock it is built from, and it is one rule for every ask: the
/// level's own `AC_SHOW_CROWN` word and a stage's end both arm it the same
/// way and end the same way. The count itself is not kept on screen after
/// that: the belt places no counter crown of its own and this adds none,
/// which is what "disappear" asks for.
pub(super) const CROWN_SHOW_TICKS: u64 = 6 * 2 * CROWN_BLINK_TICKS;

/// Whether the mid-screen crown stands at `phys_steps`: `won_at` is the
/// step the run's count last rose at (`None` when it never did), and the
/// show lasts `CROWN_SHOW_TICKS` from there.
pub(super) fn crown_show_stands(won_at: Option<u64>, phys_steps: u64) -> bool {
    won_at.is_some_and(|won| phys_steps.saturating_sub(won) < CROWN_SHOW_TICKS)
}

/// The screen the belt and the level's screens were authored for: 320×200.
/// Every belt part's position and every screen canvas is written in these
/// pixels (`place` below keeps them at their authored distance from the
/// screen's edges), and a picture that belongs to the whole screen — the
/// won crown — is centred in them. Registered as an exception in the
/// engine-constant census: it is the records' canvas, not a knob.
pub(super) const SCREEN_W: f32 = 320.0;
pub(super) const SCREEN_H: f32 = 200.0;

/// The interface, exactly as authored. The level's `belka.des`
/// belt (cooked into `manifest.hud`) names every part and its
/// top-left on the original 320x200 screen: the energy head
/// (`energia` on ZARIA, `glowa` on LONA.05, `gotowe` on RAN.01 — 10 or
/// 11 frames, the lion's face fading to a bald head as energy drains) and
/// the lives digits bottom-left (`cyfryd`, `litt`, `lit`, `cyfry_d` … one
/// ten-glyph strip under a dozen names, see `belt_part` and the role rules
/// below; since 2026-12-06 the glyphs are the same big strip in every
/// bundle, whatever a level's belt line
/// spells: `ll_cook::pipeline::INTERFACE_DIGITS`); bottom-right, ONE framed slot
/// picture: `ikoko` is the whole panel with its red fruit bowl, the
/// count digits are a separate digit-per-frame sheet (`cyfry_m`,
/// `litm`), and `tools` carries framed
/// slot images for the held tools. The reference frames settle
/// which shows when: with fruit in the pack the slot is the bowl
/// panel + the count ("03" over it); with a tool held the slot is
/// that tool's frame.
///
/// Like the original, the interface belongs to the SCREEN, not to
/// the world: it is authored for the picture the game shows, so it
/// scales with that picture and hangs at its authored distance from
/// the picture's bottom corners — identical proportion and layout at
/// any window size or zoom. The screen it is measured against is HALF
/// the authored 320x200 one (the caller passes the launch's
/// `hud_scale`; its default is `config::DEFAULT_HUD_SCALE`): at the
/// playing zooms the authored size filled a third of the picture, and
/// the user asked for it scaled down (2026-11-30). The head and the
/// digits are live: the `energia` sheet IS the energy meter (its ten
/// frames are the lion's face fading to a bald
/// head), and `cyfryd` counts the lives the level started with and the
/// ones his energy has since cost (reference PR-550: the level-start
/// verb lands energy 100 and 5 lives).
/// What the belt reads off the run: the numbers it shows and the
/// engine beat its one flashing part is counted in. Grouped because
/// they are one reading of one world — the belt's whole knowledge of
/// it — and not eight separate arguments.
/// `energy` is the health the run is spending RIGHT NOW, and `full` is
/// what its full looks like: his own energy and the level's `energia_at_
/// start` on foot and while a ride carries him, because it is the same
/// number either way — there is no balloon's health apart from his
/// (2026-12-11: "balloon shell and lion shouldnt have separated hp"; what
/// the pair used to carry apart, this level's shell of 1 357, is cited at
/// `config/levels.ron` and docs/JOURNAL.md). Asked as a pair, because the
/// meter is a share: showing the number against a different full would be
/// a second number, not the one at stake. `Lion::
/// health_at_stake` is the one place that decides it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct HudReading {
    pub(crate) energy: f32,
    pub(crate) full: f32,
    pub(crate) lives: u32,
    pub(crate) crown_parts: u32,
    /// The step the last part was won at, or `None`. With `crown_parts`
    /// this decides whether the crown's show still stands — see
    /// `crown_show_stands`.
    pub(crate) crown_won_at: Option<u64>,
    pub(crate) phys_steps: u64,
}

/// A digit strip of the authored belt, by its name FAMILY: `cyfr*`
/// ("cyfry" — digits) and `lit*` ("little") are the interface's two
/// counters in every spelling this repository has read; no other belt
/// word is one — a head, a crown, a tool slot, a bowl never are. The
/// same test the cook applies to the art (`ll_cook::pipeline::digit_kind`).
fn is_digit_strip(sheet: &str) -> bool {
    let stem = sheet.strip_prefix("hud_").unwrap_or(sheet).to_ascii_lowercase();
    stem.starts_with("cyfr") || stem.starts_with("lit")
}

/// The belt's bottom row: every part of it stands at y=152..175 in the
/// twelve belts this repository has cooked, while the only other parts a
/// belt places — its crown pictures, at x=30..85 — stand at y=30..55.
const BELT_BOTTOM_ROW: i32 = 140;

/// Which belt part plays which of the three roles the interface draws:
/// the energy head, the lives digits, the fruit count. THE ROLES ARE READ
/// FROM THE PLACEMENT, NOT FROM THE SPELLING (2026-12-07, the RAN.01 film
/// reading, docs/roadmap/v0.3-0.9.md §ON FILM, RAN.01, Q7). Asking a list
/// of names was asking the spellings of two levels; the twelve belts this
/// repository has cooked spell the same three parts eleven other ways.
/// Measured across those twelve manifests on 2026-12-07: the head is
/// `energia` eight times, `glowa` (LONA.05) and `glowa1` (KADMAR.07) —
/// Polish for "head" — and `gotowe` once, at RAN.01, and in all twelve it
/// is the belt's LEFTMOST part on its bottom row (x=3..10). The digit
/// strips are `cyfry_d` seven times, plus `cyfryd`, `litt`, `lit`
/// (RAN.01), `litm` once as a LIVES strip and `litmm` once as a fruit
/// strip (KADMAR.07 spells them that way round); which counter one counts
/// is its PLACE, left or right of the screen's middle — the line `place`
/// already hugs the belt to. Asking the two names left ten of the twelve
/// levels with no lives number and three with no energy head, silently.
/// Both recordings of the 1996 build draw the head and the red lives digit
/// at RAN.01 at the places its own `belka1.des` gives them, (3,165) and
/// (40,175), and the head there is RAN's own `GOTOWE.SEQ` art — the meter
/// is the level's part and stays its part (docs/asset-pipeline.md §The
/// interface digits are one font moves only the glyphs). What this does
/// NOT reach, named rather than guessed: the fruit bowl's panel and the
/// tool slot are asked by their own names, because the belt places both at
/// exactly the same place (285,165) and no placement tells them apart —
/// LONA.05's `kula` and KARA.07's `igwiaz` variants wait for the level
/// that lists them.
fn belt_roles(level: &LevelAssets) -> (Option<&HudItem>, Option<&HudItem>, Option<&HudItem>) {
    let on_left = |left: i32| (left as f32) < SCREEN_W / 2.0;
    let digit_strip = |want_left: bool| {
        level.manifest.hud.iter().find(|part| is_digit_strip(&part.sheet) && on_left(part.left) == want_left)
    };
    let head = || {
        level
            .manifest
            .hud
            .iter()
            .filter(|part| on_left(part.left) && part.top >= BELT_BOTTOM_ROW && !is_digit_strip(&part.sheet))
            .min_by_key(|part| part.left)
    };
    (head(), digit_strip(true), digit_strip(false))
}

pub(crate) fn hud_sprites(
    inventory: &Inventory,
    level: &LevelAssets,
    camera: &FollowCam,
    read: &HudReading,
    hud_scale: f32,
) -> Vec<Sprite> {
    let (energy, full, lives, crown_parts, phys_steps) =
        (read.energy, read.full, read.lives, read.crown_parts, read.phys_steps);
    let crown_shown = crown_show_stands(read.crown_won_at, phys_steps);
    // `hud_scale` is the belt's share of the 320-px screen it was
    // authored for — the default, and the user story behind it
    // ("hud is too big in current resolution, should be scaled down",
    // 2026-11-30), is `config::DEFAULT_HUD_SCALE`. The panel and the
    // head keep their authored shape and proportions at that share,
    // the same at every window size and zoom.
    let mut out = Vec::new();

    // Art px -> world px for the CURRENT view; positions are kept
    // at their authored distance from the bottom edge and the near
    // side (the view may show less than the full 200 rows).
    let share = camera.view_width / SCREEN_W * hud_scale;
    let place = |authored_left: i32, authored_top: i32| -> (f32, f32) {
        let screen_left = if (authored_left as f32) < SCREEN_W / 2.0 {
            camera.left + authored_left as f32 * share
        } else {
            camera.left + camera.view_width - (SCREEN_W - authored_left as f32) * share
        };
        (screen_left, camera.top + camera.view_height - (SCREEN_H - authored_top as f32) * share)
    };
    let frame_sprite =
        |sheet: &str, frame_index: usize, offset: f32, authored_left: i32, authored_top: i32| -> Option<Sprite> {
            let (Some(&tex), Some(frame)) = (level.sheets.get(sheet), sheet_frame(level, sheet, frame_index)) else {
                return None;
            };
            let (screen_left, screen_top) = place(authored_left, authored_top);
            Some(Sprite {
                tex,
                src: [frame.left, frame.top, frame.width, frame.height],
                dst: [screen_left + offset, screen_top, frame.width as f32 * share, frame.height as f32 * share],
                mode: SpriteMode::Normal,
            })
        };
    // A number through one of the belt's digit sheets: one frame
    // per digit laid adjacent — exactly the "03" in the frames.
    let digits = |sheet: &str, label: &str, authored_left: i32, authored_top: i32| -> Vec<Sprite> {
        let mut row = Vec::new();
        let mut offset = 0.0;
        for glyph in label.chars() {
            let digit = usize::from(glyph as u8 - b'0');
            if let Some(sprite) = frame_sprite(sheet, digit, offset, authored_left, authored_top) {
                if let Some(frame) = sheet_frame(level, sheet, digit) {
                    offset += frame.width as f32 * share;
                }
                row.push(sprite);
            }
        }
        row
    };
    let placed_of = |sheet: &str| level.manifest.hud.iter().find(|part| part.sheet == sheet);
    // A BELT PART IS ASKED BY ITS ROLE, NOT BY ONE LEVEL'S ART NAME
    // (2026-12-05, the user, at ZARIA.02: "hud not works propertly, not
    // showing amount of lifes and seems not show coconuts, should works
    // same as zaria 1"). The cook writes every belt part's sheet under
    // the record stem the level's own `belka.des` names, and the 1996
    // data spells the SAME parts differently: ZARIA.01 carries the lives
    // digit strip as `CYFRYD.SEQ` and the fruit count as `CYFRY_M.SEQ`,
    // ZARIA.02 as `LIT`T.SEQ` and `LITM.SEQ` (`litt`/`litm` are "little
    // numbers" in Polish — the identical ten-glyph digit strips, 10
    // frames each, at their own authored positions). Asking one name
    // drew the numbers on one level and nothing at all on the other,
    // silently; the belt's shape, roles and cycle are the level-constant
    // law, only the art's name moves. `hud_crown`, which only ZARIA.02's
    // belt places, is asked by its own name because it IS the crown part —
    // one role, one name, and the level's word `AC_SHOW_CROWN` is what
    // asks it to draw (see the crown block below).
    // A FOLLOW-UP AT THE SAME BELT (2026-12-06, the user: "hud in zaria 1
    // have other font of lives and coconut counter that zaria 2, zaria 2
    // should have like zaria 1"): this role list stays exactly as it is,
    // because every level still names its digit sheets with its own word.
    // What moved is the art behind those names — the cook now bakes the
    // canonical big `CYFRYD`/`CYFRY_M` glyphs for every level's digits,
    // whatever its `belka.des` spells
    // (`ll_cook::pipeline::INTERFACE_DIGITS`). Nothing here needs to know:
    // the sheet keeps its name, and the level keeps its authored place.

    // The three parts the interface draws are found by the rules in
    // `belt_roles`, beside this function; the crown and the two slot
    // pictures keep their own asks, which is where their own words are.
    let (head_part, lives_part, fruit_part) = belt_roles(level);

    // Bottom-left: the energy head and the lives number. The head is
    // the meter itself — frame 0 is the whole face, and the sheet
    // walks to the bald head as the number goes to zero — so it reads
    // the live health straight across its frames. WHICH LIVE HEALTH is
    // the pair `HudReading` carries: the one health the run is losing,
    // whoever is holding the keys and whatever is carrying him — the user
    // asked for the head to move with every blow (2026-12-07: "taking
    // damage seems not works or hud lion head to show health not works",
    // and 2026-12-11, at RAN.01's sky: "on hud i dont see any demage when
    // birds hit baloon with lion"). Asked as a share of its own
    // full, never of a second constant. ENGINE READING: the original's
    // own step between frames is not in the readable data.
    if let Some(part) = head_part {
        let frame_count =
            level.manifest.sheets.iter().find(|sheet| sheet.name == part.sheet).map_or(10, |sheet| sheet.frames.len());
        let drained = (1.0 - energy / full.max(1.0)).clamp(0.0, 1.0);
        let frame_index = (drained * (frame_count - 1) as f32).round() as usize;
        out.extend(frame_sprite(&part.sheet, frame_index, 0.0, part.left, part.top));
    }
    if let Some(part) = lives_part {
        out.extend(digits(&part.sheet, &lives.to_string(), part.left, part.top));
    }

    // THE CROWN, ASKED FOR BY THE LEVEL'S OWN WORD
    // (2026-12-05, the user, at ZARIA.02's ending: "after defeat
    // crocodile should appears crown on the screen with first recovered
    // part before start animation", and the same hour: "crown should sow
    // in center part of screen, and restored crown part should blinking").
    // The part is not this engine's invention: ZARIA.02's belt lays
    // `crown.seq` out at (85,55) and writes the switch `crown=on` beside
    // it (`ll_format::des`, kept named in docs/asset-pipeline.md §Belt).
    // WHAT THAT PLACE IS, AND WHY THIS ONE DRAWS ELSEWHERE: the belt is a
    // strip hugged to the screen's bottom corners — `place()` keeps every
    // belt part at its authored distance from the bottom edge and the near
    // side — so (85,55) is a lower-left place, and the first version of
    // this drew the crown there. The user asked twice ("crown should sow
    // in center part of screen", then, at the picture: "crown after kill
    // crocodile should appears in the center of screen not in the left
    // down corner"), so the record's belt placement is what this overrides,
    // named here and in docs/gameplay-mechanics.md: the crown's own role
    // and art are the record's, its PLACE is the middle of the view.
    // It is drawn at the canvas' own scale (`view_width / SCREEN_W`), the size
    // the art holds in the 320×200 canvas the records write in — not at
    // the belt's share `share`: this is one picture about the whole level, not
    // a widget of the belt, and the belt's share has its own law
    // (`a_launch_hud_scale_scales_the_belt`).
    // Its crocodile writes `GEN AC_SHOW_CROWN` on the FIRST row of its
    // `[A_DEAD]` — the level asking for its crown before its dying art
    // has run a row, and its own ending (`AC_XCHG_LEVEL`) only on the
    // last. So the count this draws is the parts those words have asked
    // for, and the picture is the art's own two frames: frame 1 is the
    // crown with a jewel set in it, which is why the FIRST recovered part
    // is what appears first, and frame 0 — the crown with nothing set in
    // it — is never drawn as such, only as the other half of the blink
    // below. A count past the frames the art holds draws its last
    // picture: the art is the ceiling, and this engine adds no crown art
    // of its own. A level whose belt places no crown part draws none,
    // whatever its records ask; ZARIA.01's belt names none. AND THE SHOW
    // ENDS: this picture stands only while `crown_show_stands` says it does
    // — `CROWN_SHOW_TICKS` from the step that part was won at, the count
    // and the step armed together at the win (`World::crown_won_at`), and
    // the belt keeps no counter of its own for after it.
    // THE CROWN PICTURE IS THE GOLD CROWN, asked by the two names the
    // interface files spell it with. RAN.01's belt places BOTH: `hud_crown`
    // at (30,30) — a 292×91 picture whose own pixels are green (85,255,128
    // dominant) — and `hud_korona` at (80,30), the 296×93 gold crown with
    // its two frames of jewels set and unset (254,212,0 dominant). This
    // asked the first and the player was shown a green crown (the user,
    // 2026-12-08: "crown is green not yellow", then, naming the art this
    // repository already cooks: "it have cooked crown", at the cooked
    // picture beside this level's own belt). The gold one is what the
    // mid-screen crown is; a level that places no `hud_korona` — ZARIA.02,
    // ENA2, KARA.07 — keeps the picture its own belt does place, and their
    // gold and olive crowns are their own art, not this one's mistake.
    push_crown_banner(level, camera, crown_parts, crown_shown, phys_steps, &mut out);

    // Bottom-right: ONE slot state at a time, as the reference
    // shows it — the fruit bowl with its count, or the SELECTED
    // piece of equipment. The lion starts the level equipped (the
    // slot holds the machete from the first HUD frame in the LP),
    // and the player cycles the kit; each item draws its framed
    // `tools` sheet icon exactly as authored — or nothing, where
    // this level's own placements give that frame to another thing
    // (`ItemKind::belt_slot_frame`, the owner's "reins shouldnt be
    // in equip on start, should be collectible" of 2026-12-14).
    // The belt places the bowl at exactly the tool frame's position,
    // so the fruit is one MORE entry of that cycle — carrying it
    // never overrides the key, or the switch would look dead.
    match inventory.selected() {
        Some(ItemKind::Coconut) => {
            let fruit = inventory.count(ItemKind::Coconut);
            if let Some(part) = placed_of("hud_ikoko") {
                out.extend(frame_sprite("hud_ikoko", 0, 0.0, part.left, part.top));
            }
            if let Some(part) = fruit_part {
                out.extend(digits(&part.sheet, &format!("{fruit:02}"), part.left, part.top));
            }
        }
        Some(tool) => {
            if let (Some(frame_index), Some(part)) = (tool.belt_slot_frame(&level.manifest), placed_of("hud_tools")) {
                out.extend(frame_sprite("hud_tools", frame_index, 0.0, part.left, part.top));
            }
        }
        None => {}
    }
    out
}

fn push_crown_banner(
    level: &LevelAssets,
    camera: &FollowCam,
    crown_parts: u32,
    crown_shown: bool,
    phys_steps: u64,
    out: &mut Vec<Sprite>,
) {
    let Some(part) = ["hud_korona", "hud_crown"]
        .iter()
        .find_map(|name| level.manifest.hud.iter().find(|entry| entry.sheet == *name))
    else {
        return;
    };
    if crown_parts == 0 || !crown_shown {
        return;
    }
    let Some(sheet) = level.manifest.sheets.iter().find(|share| share.name == part.sheet) else {
        return;
    };
    if sheet.frames.is_empty() {
        return;
    }
    let Some(&tex) = level.sheets.get(&part.sheet) else {
        return;
    };
    let parts = (crown_parts as usize).min(sheet.frames.len() - 1);
    let blink = phys_steps % (2 * CROWN_BLINK_TICKS) >= CROWN_BLINK_TICKS;
    let frame = &sheet.frames[if blink { parts.saturating_sub(1) } else { parts }];
    let view_scale = camera.view_width / SCREEN_W;
    let (drawn_width, drawn_height) = (frame.width as f32 * view_scale, frame.height as f32 * view_scale);
    out.push(Sprite {
        tex,
        src: [frame.left, frame.top, frame.width, frame.height],
        dst: [
            camera.left + (camera.view_width - drawn_width) / 2.0,
            camera.top + (camera.view_height - drawn_height) / 2.0,
            drawn_width,
            drawn_height,
        ],
        mode: SpriteMode::Normal,
    });
}

/// The first frame of the `death` sheet that is no longer a BODY but a
/// streak of one: the cooked frame boxes fall from 42 px tall (frame 19)
/// to 13 px (frame 20) and stay under 20 for the rest of the sheet.
/// Everything from here on in the cut is the lion with the air out of
/// him, and that half is what the user refused to leave in one place
/// (2026-11-30): "second part of animation shouldnt be centred, lion
/// without air should go right".
pub(crate) const DEFLATION_STREAK_FRAME: usize = 20;

/// How fast the deflated half of the cut carries him, as a share of the
/// PICTURE's width per SECOND of its own animation — the same unit the
/// camera is framed in (`follow::LEAD_VIEW`), because this cut is a
/// picture and a picture has no px of its own. Per second and not per
/// row: a cut held to a tune is longer by MORE COPIES of the same rows,
/// so a travel counted in rows changes speed with the number of copies,
/// and one measured against the length of the cut crawls. Per second it
/// is one speed at any length and at any pacing of the rows.
///
/// The record asks for no movement at all (`A_DEAD` writes no `m`/`FC`
/// word on any row, its body is `F=0,0 G=0,0`), but the record has
/// nothing to say about the cut's picture either, and the art says the
/// opposite of standing still: every streak frame puts his head at the
/// RIGHT edge of the box and streams his fur off to the left, which is
/// drawn to travel. Held on one vertical line it reads as a stamp.
pub(crate) const DEFLATION_CARRY_VIEW_PER_S: f32 = 0.045;

/// How far right that carry may take him, as a share of the picture's
/// width. It is reached with the longest cut this level has — the
/// deflation held to the length of its tune — so nothing about a spent
/// life rests in one place, and where he is going is past the edge of
/// the frame, which is where a lion blown clear of the picture goes. The
/// limit is not the cut: a shorter cut, the one heard without the tune,
/// never gets that far and stops with him still in the picture.
pub(crate) const DEFLATION_CARRY_VIEW: f32 = 0.6;

/// How far a moment of the cut has carried him, as a share of the
/// picture: `elapsed` is the seconds since the DEFLATED half began — his
/// animation's own clock, the rows at the pace they are played at — and
/// never since the life was spent, which put a jump on the screen two
/// seconds before the first streak frame ("now it doing some jump right
/// and walking in place", the user, 2026-11-30).
pub(crate) fn deflation_carry(elapsed: f32, tunables: &Tunables) -> f32 {
    (tunables.deflation_carry_view_per_s * elapsed.max(0.0)).min(tunables.deflation_carry_view)
}

/// The seconds a cut spends before its deflated half begins: its own
/// rows, at the clock they are played at. The picture is framed by that
/// and not by a count of rows, because the list this cut plays is longer
/// than the state's own and a row number is not a clock.
pub(crate) fn deflation_way_in_seconds(rows: &[(usize, u32)]) -> f32 {
    rows.iter()
        .take_while(|(frame, _)| *frame < DEFLATION_STREAK_FRAME)
        .map(|(_, duration)| *duration as f32)
        .sum::<f32>()
        / ROW_MS_IN_S
}

/// The spent life as the original presents it: a black screen with the
/// deflation at its centre — the animation and nothing else.
///
/// THREE laws of the picture. SIZE: one UNIFORM scale for every frame,
/// the original's screen as the measure (its frames are 63 px bodies in
/// a 200 px screen — the same fraction here, whatever the window).
/// Scaling each frame by its OWN box cannot work: the cooked frames are
/// TRIMMED, his outline tighter as he deflates (h 63→59), and a
/// per-frame scale makes him swell and shrink mid-cut — the bug this
/// reads. PLACEMENT: through each frame's OWN anchor — the same foot
/// line and body-centre the world draws him by — so his feet hold one
/// baseline and his centre holds one vertical line as the body sinks
/// between them. The whole animation box sits at the centre of the
/// screen, exactly as the original's death scene does. CARRY: that
/// vertical line belongs to the puffing-up half only. From the first
/// streak frame the body is carried right at the animation's own pace
/// ([`DEFLATION_CARRY_VIEW_PER_S`]) to a limit ([`DEFLATION_CARRY_VIEW`])
/// Parameters describing the current frame of the death-cutscreen overlay.
pub(crate) struct DeathScreen<'a> {
    pub black: Option<TexId>,
    pub state_sheet: &'a str,
    pub rows: &'a [(usize, u32)],
    pub row: usize,
    pub elapsed: f32,
    pub view_width: f32,
    pub view_height: f32,
    pub tunables: &'a Tunables,
}

/// — the second half of this animation is a lion with no air in him
/// travelling, not standing ([`DEFLATION_STREAK_FRAME`]).
pub(crate) fn death_screen_sprites(level: &assets::LevelAssets, screen: &DeathScreen<'_>) -> Vec<Sprite> {
    let DeathScreen { black, state_sheet, rows, row, elapsed, view_width, view_height, tunables } = *screen;
    let mut out = Vec::new();
    if let Some(black_tex) = black {
        out.push(Sprite {
            tex: black_tex,
            src: [0, 0, 1, 1],
            dst: [0.0, 0.0, view_width, view_height],
            mode: SpriteMode::Normal,
        });
    }
    // THE CUT DRAWS THE ART THE DYING STATE'S OWN RECORD NAMES (the user,
    // 2026-12-07, at RAN.01: "after death should appears animation of
    // death dedicated for this map"). A life is paid for with the level's
    // lion script's `A_DEAD` rows, and those rows are numbers in a sheet —
    // the sheet the record itself names is the only place they are the
    // pictures they are. Measured over the shipped bundles: ZARIA's lion
    // states name their `death` sheet themselves, so asking the record
    // moves nothing there; RAN.01's lion writes `A_DEAD`/`A_DEAD1` on `uj05_1`
    // — its own balloon-burst, 64 rows — and carries no sheet called
    // `death` at all, so on the level that asked for its death animation
    // the cut was a black screen with nothing on it. A sheet named `death`
    // stays the second ask: it is what a record that names no state falls
    // back to (`playback::find_timeline`'s own order, kept here as the
    // fallback it is).
    let Some(sheet) = [state_sheet, "death"]
        .into_iter()
        .find_map(|wanted| level.manifest.sheets.iter().find(|candidate| candidate.name == wanted))
    else {
        return out;
    };
    let Some(tex) = level.sheets.get(&sheet.name).copied() else {
        return out;
    };
    let Some(&(frame_index, _)) = rows.get(row).or(rows.last()) else {
        return out;
    };
    let Some(frame) = sheet.frames.get(frame_index.min(sheet.frames.len() - 1)) else {
        return out;
    };
    let dst = death_cut_placement(frame, sheet, elapsed, view_width, view_height, tunables);
    out.push(Sprite { tex, src: [frame.left, frame.top, frame.width, frame.height], dst, mode: SpriteMode::Normal });
    out
}

/// Where one frame of the cut stands in the picture's own coordinates:
/// the same size and placement law `death_screen_sprites` states, kept
/// apart from the sprite so the framing of a spent life can be read and
/// tested without a texture behind it.
pub(crate) fn death_cut_placement(
    frame: &ll_format::manifest::SpriteFrame,
    sheet: &ll_format::manifest::SpriteSheet,
    elapsed: f32,
    view_width: f32,
    view_height: f32,
    tunables: &Tunables,
) -> [f32; 4] {
    // One scale for every frame of the sheet — never `frame.height`-relative.
    let scale = view_height / 200.0;
    // The tallest body of the animation, centred on the screen; its
    // foot line is the baseline every frame stands on.
    let tallest = sheet.frames.iter().map(|candidate| candidate.height).max().unwrap_or(1) as f32 * scale;
    let feet = view_height / 2.0 + tallest / 2.0;
    // The deflated half of the cut travels; the puffing half holds the
    // centre, exactly as the original framed it — `elapsed` is negative
    // until the air is out of him, and a negative carry is no carry.
    let carried = deflation_carry(elapsed, tunables) * view_width;
    [
        view_width / 2.0 - frame.anchor.left as f32 * scale + carried,
        feet - frame.anchor.top as f32 * scale,
        frame.width as f32 * scale,
        frame.height as f32 * scale,
    ]
}
