//! Collectibles: the items a level offers on its map, the inventory,
//! and the corner HUD that shows what the lion carries.
//!
//! EVERY collectible is an authored object — nothing here is placed
//! by the engine and nothing invents art. ZARIA.01's whole pickup
//! set lives in its own data:
//!
//! - 16 `POCISK` placements with the `pocisk_kokos` sheet: the red
//!   fruit hanging on the big tree and the palms — exactly what the
//!   reference playthrough shows the lion picking up and throwing
//!   (`reference/video/zax37/ZARIA.01.mkv`), counted by the corner
//!   slot. Do NOT invent loose ground coconuts (the user's "big
//!   coconuts appear on the level what shouldn't appear").
//! - `GRABG` group headers (ANI2.DES) whose `.grp` members are
//!   `GRABOBJ` placements — the stick (`kijek.seq`) at 190,210 on
//!   the left canopy and the pickaxe (`kilof.seq`) at 2113,350 at
//!   the far east. `ll_cook` expands the groups, so they arrive as
//!   ordinary placed objects with their real sprites.
//!
//! The lion's basic equipment is NOT found in the level: he carries
//! the machete and the insect swatter (packa) from the start, like
//! the reference shows — the slot holds the machete from the very
//! first HUD frame (`zax37/ZARIA.01.mkv` t≈205), and the shipped
//! data places no such items anywhere (that is why no machete or
//! `SIATKA` world art exists in ANIMACJE). Only the pickaxe and the
//! stick are pickable there; what a level's own third tool IS is its
//! belt's — ZARIA.02's can, ENA.03's carried reins (`ItemKind::Reins`,
//! the one `GRABOBJ` art the census left unread until this named it).
//!
//! These objects already draw through the object pipeline at their
//! authored spots; collecting one is the lion's model meeting that
//! picture — one ask, no reach and no second meeting-place
//! (`WorldItem::collect`) — and it hides the whole authored GROUP:
//! the `.grp` members are one set, so the tool's GWIAZDKI sparkles
//! vanish with it (`group_siblings`) — and the pickup joins the kit
//! WITHOUT touching the corner slot: what the lion holds is the
//! player's choice, and the equipment key is the only thing that
//! changes it. The world never shows generated "icons" for items.
//!
//! The HUD is the original's own too: the level's `belka.des` belt
//! (cooked into `manifest.hud`) lays out the energy head + lives
//! digits bottom-left and the framed item slot bottom-right —
//! every pixel and position authored, the slot's tool icons
//! included (`tools` frames).

use std::collections::BTreeMap;

use ll_format::manifest::Manifest;

use crate::lion::{BODY_HALF, BODY_TOP};

/// Everything the lion can carry. The machete and the insect
/// swatter (packa) are STARTING equipment — held from the first
/// frame, never placed on the map. The pickaxe, stick and watering
/// can are unique pickups; coconuts stack. Declaration order is the
/// equipment cycle order (tools first, fruit last), and `frame`
/// is the item's icon in the belt's `tools` sheet — read off the
/// framed art: 0 the machete blade, 1 the swatter (bag on a
/// stick), 2 the plain stick, 3 the pickaxe.
///
/// The THIRD belt frame is the level's own: ZARIA.01 paints a stick
/// there and its lion asks `A_KAMIEN(1)=K_FIRE,K_F3` with the stick;
/// ZARIA.02 paints a watering can there and its lion asks `A_KONEWKA
/// (1)=K_FIRE,K_F3` with the can — the same slot, this level's tool
/// (compared pixel-for-pixel across the two cooked `hud/tools.png`,
/// 2026-12-03; frames 0, 1 and 3 are byte-identical). So
/// `WateringCan` shares the stick's frame index: no level places
/// both, and each level's belt says what its slot three holds.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum ItemKind {
    #[default]
    Machete,
    Packa,
    Pickaxe,
    Stick,
    WateringCan,
    Coconut,
    /// The scepter (`BERLO`), the level's `berlo.mov`/`kberlo.mov`
    /// placements. NOT a tool and not fruit: it never enters the belt's
    /// slot cycle and has no `tools` icon, because what it is is a chance
    /// kept — the extra life the game offers when the counted lives run
    /// out (see `world::World::berlo` and `level_screens`' continue ask).
    /// Asked 2026-12-05: "berlo should be collectable, it give additional
    /// chance when lion lost all lifes, after that should appears green
    /// titles with continuation ask, amount of berlo and option yes or no
    /// (similar behavior like esc button but), assets to it should be
    /// cooked, if player press yes should start level again with 5 lives
    /// and lost berlo".
    Berlo,
    /// The reins (`GRABOBJ` art `grabobj_lejce`, ENA.03's one carried
    /// item at (330,500) — the owner's 2026-12-12 word names it: "use
    /// the reins on the seahorse"). Named so the load knows it (the
    /// one `unknown GRABOBJ art` warn the census recorded goes away by
    /// being known, not silenced). KEPT like the scepter — it never
    /// stacks and no lion state works it — but HELD like a tool is
    /// held: the level's own belt names its second frame as a looped
    /// strap (`hud/tools.png`, measured against ZARIA.01's swatter at
    /// the same frame, 2026-12-14), which is the shape of the one thing
    /// this level places, so the reins take that slot and the kind
    /// another level paints there steps out of this level's cycle
    /// (`Inventory::in_the_cycle`; ENA's lion states author no
    /// `A_FG_PACKA*` family — measured). WHAT WORKS THEM is the tool
    /// key at the `KONIK`, the owner's word of 2026-12-14 for what
    /// "use the reins on the seahorse" is at the controls: with the
    /// reins in hand, x at the level's mark seats the pair; carrying
    /// them and arriving is not the ask.
    Reins,
}

impl ItemKind {
    pub fn label(self) -> &'static str {
        match self {
            ItemKind::Machete => "machete",
            ItemKind::Packa => "packa",
            ItemKind::Pickaxe => "pickaxe",
            ItemKind::Stick => "stick",
            ItemKind::WateringCan => "watering can",
            ItemKind::Coconut => "coconut",
            ItemKind::Berlo => "berlo",
            ItemKind::Reins => "reins",
        }
    }

    /// Icon frame in the belt `tools` sheet; only tools have one
    /// (the fruit has its own bowl panel).
    pub fn tools_frame(self) -> Option<usize> {
        match self {
            ItemKind::Machete => Some(0),
            ItemKind::Packa => Some(1),
            ItemKind::Stick => Some(2),
            // The can takes the stick's slot: it is that level's
            // third belt tool, and its level's art says so (see
            // `ItemKind`).
            ItemKind::WateringCan => Some(2),
            ItemKind::Pickaxe => Some(3),
            ItemKind::Coconut => None,
            // The scepter has no belt icon: it is never held in the
            // slot, only kept as a chance (see `ItemKind::Berlo`).
            ItemKind::Berlo => None,
            // THE REINS ARE THIS LEVEL'S SECOND BELT FRAME. Measured
            // 2026-12-14 at ENA.03's own cooked `hud/tools.png`: the
            // sheet is two 28x31 frames — a red-tipped shaft at frame
            // 0 and a LOOPED STRAP at frame 1 — and ZARIA.01's frame
            // 1 is the fly-swatter, so the two frames are not the same
            // thing: each level's belt says what its slot holds, and
            // this level's second slot says the reins, the one thing
            // the level places (`grabobj_lejce`, its one placement at
            // (330,500)). The
            // earlier reading here called those frames empty; they are
            // not, and the correction is this line. ENA is the only
            // level that places the reins, so no other level's art is
            // reached by this frame.
            ItemKind::Reins => Some(1),
        }
    }

    /// The frame this kind shows in the corner slot — or NOTHING, when this
    /// level's own placements say that frame is ANOTHER thing's picture.
    ///
    /// A SLOT SHOWS THE THING IT HOLDS, NEVER ANOTHER THING'S PICTURE (the
    /// owner, 2026-12-14, at a picture of ENA.03's belt at the level's first
    /// moment: "reins shouldnt be in equip on start, should be collectible").
    /// Half of that was already true: `Inventory::starting()` is the machete
    /// and the swatter, and `ItemKind::Reins` enters only through
    /// `WorldItem::collect` at the authored `grabobj_lejce` placement — the
    /// mount asks nothing of a body that never collected them
    /// (`lion::ride`). What was not true is the drawing. ENA.03's belt paints
    /// two frames, and its second is the looped strap — the reins' shape —
    /// which `in_the_cycle` already reads as the reins' frame
    /// (`the_belt_frame_a_level_paints_for_a_thing_it_places_belongs_to_that_thing`);
    /// the starting swatter borrows that same index, so before the pickup the
    /// slot showed a pair of reins for a swatter in the hand. Asked what the
    /// slot should draw instead — the swatter's real icon borrowed from
    /// ZARIA.01's sheet (the one-interface reading), or nothing — the owner's
    /// answer is NOTHING: the framed slot stays empty until the thing whose
    /// picture it is comes into the kit.
    ///
    /// THE BOUNDARY, MEASURED 2026-12-15, and it is one level. The condition
    /// is record-keyed and names no level: this level places, as an authored
    /// pickup, a thing that is not the kind being asked, at the frame that
    /// kind would paint. Among the accepted bundles only ENA.03 answers — its
    /// one `grabobj_lejce` at (330,500) is the looped strap, frame 1, the
    /// index the starting swatter would borrow, and the run cannot hold the
    /// strap's own owner before that pickup. ZARIA.01 places its pickaxe at
    /// frame 3 and its stick at frame 2 and nothing at the machete's or the
    /// swatter's frames, so each of that level's pictures is asked only for
    /// the thing it is; ZARIA.02 places only the watering can, whose picture
    /// the can owns at the frame it wears (the stick's), and no stick is ever
    /// held there. RAN.01's belt names no framed slot at all, so its corner
    /// has drawn nothing since its own records were read. Nothing moved for
    /// any of those, at the records or at the accepted pictures.
    pub fn belt_slot_frame(self, manifest: &Manifest) -> Option<usize> {
        let frame = self.tools_frame()?;
        (!places_another_thing_at(manifest, frame, self)).then_some(frame)
    }
}

/// Does this level place, as an authored pickup, some other thing at this
/// belt frame? Read off the placements exactly as `authored_pickups` reads
/// them: the level's `GRABOBJ` members and the sheet each one wears, mapped
/// back through `grabobj_kind`. One frame can answer two kinds — the stick's
/// and the watering can's are both frame 2, because where a level gives the
/// can it wears the stick's slot — which is why this asks the level's records
/// and never a table of frames.
fn places_another_thing_at(manifest: &Manifest, frame: usize, held: ItemKind) -> bool {
    manifest.objects.iter().any(|object| {
        object.kind.eq_ignore_ascii_case("GRABOBJ")
            && object
                .anims
                .first()
                .and_then(|anim| grabobj_kind(&anim.sheet))
                .is_some_and(|kind| kind != held && kind.tools_frame() == Some(frame))
    })
}

/// One collectible lying on the map. `(x, y)` is its foot point and
/// `top`/`half_width` are the rest of the box its OWN drawn frame says it
/// has — derived from the placement, the frame's size and its source
/// anchor, so the box matches exactly what the object pipeline paints.
/// Collecting is one question with one answer: the lion's model —
/// `lion::BODY_HALF` wide about his x, `lion::BODY_TOP` up from his
/// feet, swept along the step he just took — meeting that box
/// (`collect`). No reach halo and no second meeting-place: that model
/// used to be wider than the picture (a ±22 px / 34 px band around a
/// derived point, while a coconut's picture is 12×13), which is what
/// let a lion walking a branch take the fruit hanging under it, and
/// what the user's "lion collecting coconuts below platform, but
/// shouldnt" ended.
pub struct WorldItem {
    pub kind: ItemKind,
    pub centre: f32,
    pub foot_line: f32,
    /// The picture's own box: top edge and half width, from the frame
    /// this placement draws. The bottom edge is `foot_line`, the foot point.
    top: f32,
    half_width: f32,
    pub src_index: Option<usize>,
    taken: bool,
}

impl WorldItem {
    fn at(kind: ItemKind, objects: &Manifest, index: usize) -> Option<Self> {
        let object = &objects.objects[index];
        let anim = object.anims.first()?;
        let sheet = objects.sheets.iter().find(|sheet| sheet.name == anim.sheet)?;
        let frame = sheet.frames.get(anim.frame as usize)?;
        // Objects draw at `pos - source_anchor`; foot = bottom edge.
        let anchor = frame.source_anchor;
        let top = object.pos.top as f32 - anchor.top as f32;
        let centre = object.pos.left as f32 - anchor.left as f32 + frame.width as f32 / 2.0;
        let foot_line = top + frame.height as f32;
        let half_width = frame.width as f32 / 2.0;
        Some(Self { kind, centre, foot_line, top, half_width, src_index: Some(index), taken: false })
    }

    /// THE ONE ASK: the lion's model meeting the picture. His box is
    /// the one the engine already runs him on — `lion::BODY_HALF` wide
    /// about his x, `lion::BODY_TOP` up from his feet — taken along the
    /// whole step he just took, from `from` to `to`; the item's box is
    /// the frame it draws. Any overlap collects; standing, walking or
    /// flying past the picture without meeting it does not.
    ///
    /// The step is swept because a body moves several pixels a physics
    /// tick — 4 px a tick at the top of a jump, more on a plant's
    /// throw — and a fruit's picture is 13 px tall: an un-swept box
    /// test would miss the fruit a fast body passed straight through.
    /// That honesty is all the old reach-halo ever was, and the rest
    /// of it (±22 px, a 34 px band, and once a second band AT the
    /// branch for hanging fruit — the 2026-12-04 ask "collectable
    /// without touching, by walking in platform above") is what let a
    /// lion take fruit through a branch he was standing on; the same
    /// user at this same level a day later ended it: "lion collecting
    /// coconuts below platform, but shouldnt", and the rule confirmed
    /// in one phrase — only by touching the fruit. `A_WISI`, the state
    /// the level's hanging fruit names, says a fruit stays where it
    /// was placed and nothing more; under this ask a lion walking a
    /// branch is simply above the fruit under it, and a body above a
    /// thing never meets it.
    pub fn collect(&mut self, from: (f32, f32), to: (f32, f32)) -> bool {
        if self.taken {
            return false;
        }
        // The model box swept over the step: x between its two ends
        // grown by `BODY_HALF`, y from the highest body top it held to
        // the lowest foot it touched.
        let (left, right) = (from.0.min(to.0) - BODY_HALF, from.0.max(to.0) + BODY_HALF);
        let (high, low) = (from.1.min(to.1) - BODY_TOP, from.1.max(to.1));
        let meets = right > self.centre - self.half_width
            && left < self.centre + self.half_width
            && low > self.top
            && high < self.foot_line;
        if !meets {
            return false;
        }
        self.taken = true;
        true
    }
}

/// What the lion carries. Tools are held once; coconuts count. The
/// lion starts the level equipped — machete and packa — exactly as
/// the reference shows the slot from the first HUD frame; a picked
/// tool joins the kit. `selected` is what the corner slot draws, and
/// the player's equipment key is the only thing that moves it: the
/// LP shows the player cycling the kit and the slot following, the
/// machete first.
///
/// Nothing a pickup hands him takes that choice away, fruit or tool.
/// The one thing that can change what a frame MEANS is the level's own
/// belt: a frame a level paints for a thing it places belongs to that
/// thing (`in_the_cycle`), so in ENA.03 the reins hold the second frame
/// and the packa has no place there — the level's art and its own state
/// lists say so, not this engine.
/// The belt places `hud_ikoko` (the bowl) at exactly the coordinates
/// of `hud_tools` (see `manifest.hud`), so the fruit is one MORE
/// thing to hold in that one slot, not a second panel that overrides
/// it — the bowl is simply the last entry of the cycle.
#[derive(Default)]
pub struct Inventory {
    counts: BTreeMap<ItemKind, u32>,
    selected: ItemKind,
    belt: crate::level::BeltLayout,
}

impl Inventory {
    /// The kit at level start: the machete and the insect swatter.
    pub fn starting() -> Self {
        Self::starting_for(crate::level::BeltLayout::default())
    }

    /// The starting kit parameterized by this level's belt layout so levels
    /// whose frame 1 belongs to placed reins (such as `ENA.03`) do not expose
    /// a blank/unusable swatter slot before the reins are collected.
    pub fn starting_for(belt: crate::level::BeltLayout) -> Self {
        let mut inv = Self { belt, ..Self::default() };
        inv.add(ItemKind::Machete);
        inv.add(ItemKind::Packa);
        // …and the machete is what the slot holds at level start —
        // the LP's first HUD frame shows it, before anything moves.
        inv.selected = ItemKind::Machete;
        inv
    }

    pub fn add(&mut self, kind: ItemKind) -> u32 {
        // The kit grows; the slot does not move. Picking up a stick
        // while the machete was in hand used to put the stick in
        // hand, which read as the game taking the weapon away: the
        // player had to press the equipment key to get his machete
        // back in the middle of a fight. Only `cycle_selected` — the
        // player's key — chooses what is held; `selected` falls back
        // to the kit on its own if the held thing is ever gone.
        let count = self.counts.entry(kind).or_insert(0);
        // Tools never stack; fruit does.
        *count = (*count + 1).min(if kind == ItemKind::Coconut { u32::MAX } else { 1 });
        *count
    }

    pub fn count(&self, kind: ItemKind) -> u32 {
        self.counts.get(&kind).copied().unwrap_or(0)
    }

    /// Spend one fruit: true only when there was one, and it is gone
    /// from the bag now. Throwing is the only thing that spends fruit
    /// here, and nothing throws what it is not holding — the records give
    /// the throw no ammunition rule of their own (`A_RZUT(1)=K_ALT` is
    /// the whole ask), so this is where that answer lives. The bowl in
    /// the interface counts what is left, as it always has.
    pub fn spend_fruit(&mut self) -> bool {
        let left = self.count(ItemKind::Coconut);
        if left == 0 {
            return false;
        }
        self.counts.insert(ItemKind::Coconut, left - 1);
        true
    }

    /// The held tools in kit order — the ones THIS LEVEL's belt still
    /// names for their frames (see `in_the_cycle`).
    pub fn tools(&self) -> Vec<ItemKind> {
        [ItemKind::Machete, ItemKind::Packa, ItemKind::Pickaxe, ItemKind::Stick, ItemKind::WateringCan]
            .into_iter()
            .filter(|kind| self.in_the_cycle(*kind))
            .collect()
    }

    /// Does this level's belt still name this kind for its frame? Carried
    /// is the first half; the second is the level's own right over its
    /// slots, and there is one case: a placed thing that owns the frame
    /// paints it. The reins are that case — ENA.03's belt paints a looped
    /// strap at frame 1 (`hud/tools.png`, measured against ZARIA.01's
    /// fly-swatter at the same frame) while its lion states author
    /// nothing for that slot (no `A_FG_PACKA*` family anywhere in its
    /// state lists, measured 2026-12-14), so when the reins are carried
    /// they hold that frame and the packa is not this level's thing. A
    /// kind the belt gives no frame — the scepter, the fruit — is not a
    /// tool slot at all; the bowl is `kit`'s own last entry.
    fn in_the_cycle(&self, kind: ItemKind) -> bool {
        if self.count(kind) == 0 {
            return false;
        }
        let Some(frame) = kind.tools_frame() else {
            return false;
        };
        let reins_own_frame1 = self.belt.frame1_is_reins || self.count(ItemKind::Reins) > 0;
        let reins_take_this_frame = ItemKind::Reins.tools_frame() == Some(frame) && reins_own_frame1;
        !(reins_take_this_frame && kind != ItemKind::Reins)
    }

    /// Ordered slot candidates for the corner belt without heap allocation.
    fn cycle_slots(&self) -> ([ItemKind; 7], usize) {
        let order = [
            ItemKind::Machete,
            ItemKind::Packa,
            ItemKind::Pickaxe,
            ItemKind::Stick,
            ItemKind::WateringCan,
            ItemKind::Reins,
        ];
        let mut slots = [ItemKind::Machete; 7];
        let mut len = 0;
        for kind in order {
            if self.in_the_cycle(kind) {
                slots[len] = kind;
                len += 1;
            }
        }
        if self.count(ItemKind::Coconut) > 0 {
            slots[len] = ItemKind::Coconut;
            len += 1;
        }
        (slots, len)
    }

    /// Everything the corner slot can show, in cycle order: the
    /// tools, then what this level's belt names beyond them (the reins),
    /// and the fruit LAST while any is carried (the belt puts
    /// the bowl exactly where the tool frame draws, so it is one
    /// more thing in the hand, not a second panel).
    pub fn kit(&self) -> Vec<ItemKind> {
        let (slots, len) = self.cycle_slots();
        slots[..len].to_vec()
    }

    /// What the slot shows: what the player holds, if THIS LEVEL'S belt
    /// still shows that thing (the starting kit is never lost, so in
    /// practice it always is); else the first thing in the cycle — which
    /// is the level's first slot, the one its own records raise. A kind
    /// this level's belt has taken back (the packa's frame, in a level
    /// that places the reins) therefore stops being what is held, and the
    /// slot falls to the level's F1 tool rather than showing a frame the
    /// level no longer means.
    pub fn selected(&self) -> Option<ItemKind> {
        let (slots, len) = self.cycle_slots();
        let kit = &slots[..len];
        if kit.contains(&self.selected) { Some(self.selected) } else { kit.first().copied() }
    }

    /// Cycle to the next thing held (the player's equipment key).
    /// The fruit is part of the cycle, so the slot answers Tab even
    /// under a tree with a full bag — the old "fruit always wins the
    /// slot" rule made every press look dead.
    pub fn cycle_selected(&mut self) {
        let (slots, len) = self.cycle_slots();
        let kit = &slots[..len];
        if kit.is_empty() {
            return;
        }
        let position_index = kit
            .iter()
            .position(|kind| *kind == self.selected)
            .map_or(0, |position_index| (position_index + 1) % kit.len());
        self.selected = kit[position_index];
    }
}

/// Which pickable a `GRABOBJ` member is, by its baked sheet stem.
fn grabobj_kind(sheet: &str) -> Option<ItemKind> {
    match sheet {
        "grabobj_kijek" => Some(ItemKind::Stick),
        "grabobj_kilof" => Some(ItemKind::Pickaxe),
        "grabobj_konewka" => Some(ItemKind::WateringCan),
        // ENA.03's carried item — the name the census recorded as
        // unread, now read (see `ItemKind::Reins` for what it is and
        // why this ends the load's one warn by knowing, not silencing).
        "grabobj_lejce" => Some(ItemKind::Reins),
        _ => None,
    }
}

/// The other placements sharing `idx`'s authored group (the tool and
/// its GWIAZDKI sparkles were placed as ONE set — collecting the
/// member takes the whole set, sparkles included). Empty when `idx`
/// is a standalone placement.
pub fn group_siblings(objects: &[ll_format::manifest::PlacedObject], idx: usize) -> Vec<usize> {
    let Some(group) = objects[idx].group else {
        return Vec::new();
    };
    objects
        .iter()
        .enumerate()
        .filter(|(sibling_index, object)| *sibling_index != idx && object.group == Some(group))
        .map(|(sibling_index, _)| sibling_index)
        .collect()
}

/// The level's whole pickup set, read off its authored placements:
/// fruit from `POCISK`/`pocisk_kokos`, tools from the expanded
/// `GRABG` groups' `GRABOBJ` members. An unknown `GRABOBJ` art is
/// skipped (never guessed at) with a warning naming the sheet.
pub fn authored_pickups(objects: &Manifest) -> Vec<WorldItem> {
    let mut out = Vec::new();
    for (object_index, object) in objects.objects.iter().enumerate() {
        let kind = if object.kind.eq_ignore_ascii_case("POCISK")
            && object.anims.iter().any(|anim| anim.sheet == "pocisk_kokos")
        {
            ItemKind::Coconut
        } else if object.kind.eq_ignore_ascii_case("GRABOBJ") {
            match object.anims.first().and_then(|anim| grabobj_kind(&anim.sheet)) {
                Some(kind) => kind,
                None => {
                    if let Some(anim) = object.anims.first() {
                        log::warn!(
                            "unknown GRABOBJ art {} at ({},{}) — not pickable",
                            anim.sheet,
                            object.pos.left,
                            object.pos.top
                        );
                    }
                    continue;
                }
            }
        } else if object.kind.eq_ignore_ascii_case("BERLO") {
            // THE SCEPTER IS PICKED UP THE SAME ONE WAY as fruit — the
            // lion's model meeting the picture the object pipeline paints
            // (`WorldItem::collect`) — and what it hands him is not a
            // tool and not a throw: it is a chance kept, counted in
            // `world::World::berlo` and spent on the continuation ask
            // (asked 2026-12-05, quoted on `ItemKind::Berlo`). This
            // replaces the census answer that left it as decor
            // (docs/roadmap §CENSUS ZARIA.02 and docs/research,
            // 2026-12-03): every `BERLO,……,berlo.mov|kberlo.mov,X,Y`
            // placement the containers carry is collectible — one per
            // level in the shipped records — by the one rule, whatever
            // the count turns out to be.
            ItemKind::Berlo
        } else {
            continue;
        };
        if let Some(item) = WorldItem::at(kind, objects, object_index) {
            out.push(item);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use ll_format::manifest::PointI32;
    use std::path::Path;

    fn zaria() -> Manifest {
        crate::level::cached_manifest("zaria-01")
    }

    /// The fruit a level places at an authored position, derived exactly
    /// as the world derives it — the test asks `collect` against the
    /// picture the object pipeline paints and never types a box.
    fn picture_at(manifest: &Manifest, items: &[WorldItem], at_across: i32, at_line: i32) -> WorldItem {
        let src = manifest
            .objects
            .iter()
            .position(|object| object.pos == PointI32 { left: at_across, top: at_line })
            .unwrap_or_else(|| panic!("the level places an object at ({at_across},{at_line})"));
        assert!(
            items.iter().any(|item| item.src_index == Some(src)),
            "the fruit at ({at_across},{at_line}) is part of the collection"
        );
        WorldItem::at(ItemKind::Coconut, manifest, src).expect("the placement derives a pickable")
    }

    /// The fruit's own drawn box, as derived: centre, bottom edge, and
    /// the half width and height its frame says.
    fn picture_of(manifest: &Manifest, at_across: i32, at_line: i32) -> (f32, f32, f32, f32) {
        let items = authored_pickups(manifest);
        let item = picture_at(manifest, &items, at_across, at_line);
        (item.centre, item.foot_line, item.half_width, item.foot_line - item.top)
    }

    /// The level's own ground directly over a point — the test's reading
    /// of the same polylines the terrain is built from, used only to
    /// count which fruit hang under a surface.
    fn ground_over(manifest: &Manifest, across: f32, top: f32) -> bool {
        manifest.ground.polylines.iter().any(|polyline| {
            polyline.windows(2).any(|segment| {
                let (from_point, to_point) = (&segment[0], &segment[1]);
                let left_end = from_point.left.min(to_point.left) as f32;
                let right_end = from_point.left.max(to_point.left) as f32;
                if across < left_end || across > right_end {
                    return false;
                }
                let fraction = if to_point.left == from_point.left {
                    0.0
                } else {
                    (across - from_point.left as f32) / (to_point.left - from_point.left) as f32
                };
                from_point.top as f32 + (to_point.top - from_point.top) as f32 * fraction < top
            })
        })
    }

    /// The level's own placements ARE the collection: every authored
    /// fruit and every group-placed tool becomes a pickable, nothing
    /// else may, and their foot points sit exactly on what the
    /// object pipeline draws (`pos - source_anchor + frame box`).
    #[test]
    fn the_authored_placements_are_the_whole_collection() {
        let manifest = zaria();
        let items = authored_pickups(&manifest);

        let fruit_authored = manifest
            .objects
            .iter()
            .filter(|object| {
                object.kind.eq_ignore_ascii_case("POCISK")
                    && object.anims.iter().any(|anim| anim.sheet == "pocisk_kokos")
            })
            .count();
        assert!(fruit_authored >= 10, "the map hangs real fruit");
        assert_eq!(items.iter().filter(|item| item.kind == ItemKind::Coconut).count(), fruit_authored);
        for kind in [ItemKind::Stick, ItemKind::Pickaxe] {
            assert_eq!(
                items.iter().filter(|item| item.kind == kind).count(),
                1,
                "exactly one {} (the level's GRABG groups place one)",
                kind.label()
            );
        }

        // Foot points must match the authored draw boxes: pick the
        // stick's placement and recompute where it paints.
        let stick = items.iter().find(|item| item.kind == ItemKind::Stick).unwrap();
        let item = stick.src_index.expect("items track their placement");
        let object = &manifest.objects[item];
        assert_eq!(object.kind, "GRABOBJ");
        assert_eq!((object.pos.left, object.pos.top), (190, 210), "the authored position");
        let anim = object.anims.first().unwrap();
        let sheet = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet).unwrap();
        let frame = &sheet.frames[anim.frame as usize];
        assert_eq!(
            (stick.centre, stick.foot_line),
            (
                object.pos.left as f32 - frame.source_anchor.left as f32 + frame.width as f32 / 2.0,
                object.pos.top as f32 - frame.source_anchor.top as f32 + frame.height as f32,
            )
        );
    }

    /// A fruit with a typed picture box — only for the geometry of
    /// `collect` itself; everything level-shaped uses `picture_at`.
    fn fruit(centre: f32, foot_line: f32, width: f32, height: f32) -> WorldItem {
        WorldItem {
            kind: ItemKind::Coconut,
            centre,
            foot_line,
            top: foot_line - height,
            half_width: width / 2.0,
            src_index: None,
            taken: false,
        }
    }

    #[test]
    fn walking_or_jumping_into_an_item_collects_it_once() {
        // A 12×13 picture with its foot at (100,200) — the coconut's
        // real art size — so the box is x ∈ [94,106], y ∈ [187,200].
        // (Up the screen is DOWN in y, so `BODY_TOP` up from the feet
        // is `y − 56`.)
        let mut picked = fruit(100.0, 200.0, 12.0, 13.0);
        // Walking past on the same surface — the model, 64 wide about
        // his x, meets the picture.
        assert!(picked.collect((118.0, 200.0), (120.0, 200.0)));
        assert!(!picked.collect((100.0, 200.0), (100.0, 200.0)), "never picked twice");
        // Brushing it mid-jump from the floor below — the head enters
        // the picture at its bottom edge, 200…
        let mut picked = fruit(100.0, 200.0, 12.0, 13.0);
        assert!(picked.collect((100.0, 250.0), (100.0, 245.0)));
        // …but standing under it short of the picture, leaping clean
        // over it, or wide of it never does.
        let mut picked = fruit(100.0, 200.0, 12.0, 13.0);
        assert!(!picked.collect((100.0, 256.0), (100.0, 256.0)), "the head stops 6 px under the picture");
        let mut picked = fruit(100.0, 200.0, 12.0, 13.0);
        assert!(!picked.collect((100.0, 145.0), (100.0, 145.0)), "feet past the picture, a whole body over it");
        assert!(
            !picked.collect((150.0, 200.0), (152.0, 200.0)),
            "a 44 px miss beside the picture — his flank, 32 off his x, still clears it"
        );
        // The step is swept, and that is not decoration: a jump's arc
        // crosses the picture between two ticks, and neither end of
        // that step stands in it.
        let mut picked = fruit(100.0, 200.0, 12.0, 13.0);
        assert!(picked.collect((75.0, 195.0), (125.0, 195.0)), "the step passes through the picture between the ticks");
    }

    /// ZARIA.02 is the level that hangs fruit under a branch, and one
    /// ask answers every fruit on its map: the lion's model meeting the
    /// picture. The two coconuts under the branch by the SEP's ladder —
    /// placed at (186,499) and (210,503), over 100 px below the surface
    /// the level draws as the line (117,384)…(456,399) — are never in
    /// the body of a lion walking that branch, so walking it collects
    /// nothing through it (the user, 2026-12-05, at this level: "lion
    /// collecting coconuts below platform, but shouldnt", and the rule
    /// confirmed: only by touching the fruit). The earlier ask for that
    /// very walk-collect — "coconuts below branch near ladder close to
    /// SEP can be collectable without touching, by walking in platform
    /// above", 2026-12-04 — is withdrawn by the later message; the pin
    /// is re-cut to the rule, not dropped, so both asks are on the
    /// record. What the fruit still answers is its own picture, where
    /// the lion's body actually reaches it.
    #[test]
    fn a_fruit_hanging_under_a_branch_is_not_collected_through_it() {
        let manifest = zaria02();
        let (centre, foot_line, half_width, picture_height) = picture_of(&manifest, 210, 503);
        let branch_line = 391.0;
        assert!(
            foot_line - picture_height > branch_line + BODY_TOP,
            "the fruit's picture hangs under the branch the level draws as (117,384)…(456,399): its top is a whole body below the line at this x"
        );
        let pair = picture_of(&manifest, 186, 499);
        assert!(pair.1 - pair.3 > branch_line, "its pair hangs under the same branch");

        // Walking the branch above the fruit asks nothing — at the
        // fruit's x, past it, and 140 px up: his body never meets the
        // picture, it is a whole body above it.
        let mut picture = picture_at(&manifest, &authored_pickups(&manifest), 210, 503);
        assert!(
            !picture.collect((centre, branch_line), (centre, branch_line)),
            "walking the branch above does not reach through it"
        );
        let mut picture = picture_at(&manifest, &authored_pickups(&manifest), 210, 503);
        assert!(
            !picture.collect((centre, branch_line - 140.0), (centre, branch_line - 140.0)),
            "nor a walk 140 px above the branch"
        );
        let mut picture = picture_at(&manifest, &authored_pickups(&manifest), 210, 503);
        assert!(
            !picture.collect((centre + half_width + 31.0, branch_line), (centre + half_width + 33.0, branch_line)),
            "nor a walk past it on the branch"
        );

        // At the fruit's own height, under the branch, his body IS on
        // it — the picture is 13 px tall, his body 56: once, and only.
        // The level's own route meets it in the air: the floor under it
        // is y=690 and a standing jump there tops out with the head 9
        // px short of the pair's low edge, so what touches it is a body
        // dropping past on a jump off the branch — feet through the
        // 510s, the whole picture inside his body.
        let mut picture = picture_at(&manifest, &authored_pickups(&manifest), 210, 503);
        assert!(
            picture.collect((centre, foot_line), (centre, foot_line)),
            "under the branch, at the fruit: touching it collects"
        );
        assert!(!picture.collect((centre, foot_line), (centre, foot_line)), "…and it is his once, only");
        let mut picture = picture_at(&manifest, &authored_pickups(&manifest), 210, 503);
        assert!(
            !picture.collect((centre, 690.0), (centre, 690.0)),
            "the floor under the fruit asks nothing: his head stops at 634, the picture ends at 516"
        );
        let mut picture = picture_at(&manifest, &authored_pickups(&manifest), 210, 503);
        assert!(
            !picture.collect((centre, 577.0), (centre, 577.0)),
            "the top of a jump from that floor: 9 px short, and no closer"
        );
        let mut picture = picture_at(&manifest, &authored_pickups(&manifest), 210, 503);
        assert!(
            picture.collect((centre, 495.0), (centre, 515.0)),
            "a body dropping past on a jump off the branch is on it"
        );

        // And the open air: every fruit of this level with no ground
        // over it is still a thing the lion has to reach, and the ask
        // for it is the same one — nothing special hangs off `A_WISI`.
        let under = authored_pickups(&manifest)
            .iter()
            .filter(|item| item.kind == ItemKind::Coconut)
            .filter(|item| ground_over(&manifest, item.centre, item.top))
            .count();
        assert_eq!(under, 5, "5 of the level's 23 fruit hang under a surface; the other 18 hang in open air");
    }

    #[test]
    fn tools_are_held_once_and_coconuts_stack() {
        let mut inv = Inventory::default();
        assert_eq!(inv.add(ItemKind::Pickaxe), 1);
        assert_eq!(inv.add(ItemKind::Pickaxe), 1, "tools never stack");
        assert_eq!(inv.count(ItemKind::Pickaxe), 1);
        for repeat in 1..=3 {
            assert_eq!(inv.add(ItemKind::Coconut), repeat);
        }
        assert_eq!(inv.count(ItemKind::Stick), 0);
    }

    /// The lion starts equipped (machete + packa, machete in hand)
    /// exactly as the LP shows the slot from its first frame, a
    /// pickup only joins the kit — it never takes the weapon out of
    /// his hand — and the cycle steps only through what is held.
    #[test]
    fn the_lion_starts_equipped_pickups_join_the_kit_and_cycle_walks_it() {
        let mut inv = Inventory::starting();
        assert_eq!(inv.count(ItemKind::Machete), 1);
        assert_eq!(inv.count(ItemKind::Packa), 1);
        assert_eq!(inv.selected(), Some(ItemKind::Machete), "machete first");
        inv.add(ItemKind::Stick);
        assert_eq!(inv.count(ItemKind::Stick), 1, "the stick is his now");
        assert_eq!(inv.selected(), Some(ItemKind::Machete), "…and he still holds the machete");
        inv.cycle_selected();
        assert_eq!(inv.selected(), Some(ItemKind::Packa), "the key moves the slot, in kit order");
        inv.cycle_selected();
        assert_eq!(inv.selected(), Some(ItemKind::Stick), "…to everything he has, nothing else");
        inv.cycle_selected();
        assert_eq!(inv.selected(), Some(ItemKind::Machete), "and wraps");
    }

    /// The corner slot answers the equipment key WITH a full bag:
    /// the belt draws the fruit bowl over the tool frame (same
    /// authored coordinates), so the fruit is one more thing to hold
    /// — carrying it must never pin the slot, or every Tab press
    /// looks dead under a tree. And the bag never chooses the hand
    /// either: a first coconut joins the kit and stays there.
    #[test]
    fn carrying_fruit_still_cycles_and_never_pins_the_slot() {
        let mut inv = Inventory::starting();
        assert_eq!(inv.add(ItemKind::Coconut), 1);
        assert_eq!(inv.selected(), Some(ItemKind::Machete), "the bag does not choose the hand");
        inv.cycle_selected();
        assert_eq!(inv.selected(), Some(ItemKind::Packa));
        inv.cycle_selected();
        assert_eq!(inv.selected(), Some(ItemKind::Coconut), "the bowl is part of the kit");
        inv.cycle_selected();
        assert_eq!(inv.selected(), Some(ItemKind::Machete));
        // More fruit, same hand.
        assert_eq!(inv.add(ItemKind::Coconut), 2);
        assert_eq!(inv.selected(), Some(ItemKind::Machete));
    }

    /// Each `.grp` member carries its group header: the tool and its
    /// two GWIAZDKI sparkles are ONE authored set — collecting the
    /// member must take the sparkles with it.
    #[test]
    fn a_pickup_shares_its_group_with_its_sparkles() {
        let manifest = zaria();
        for (authored_left, authored_top) in [(190, 210), (2113, 350)] {
            let object_index = manifest
                .objects
                .iter()
                .position(|object| {
                    object.kind == "GRABOBJ" && object.pos.left == authored_left && object.pos.top == authored_top
                })
                .expect("authored pickable");
            let group = manifest.objects[object_index].group.expect("member knows its group header");
            assert_eq!((group.left, group.top), (authored_left, authored_top), "the header IS at the authored spot");
            let mut joined = group_siblings(&manifest.objects, object_index);
            assert_eq!(joined.len(), 2, "the two sparkles");
            joined.sort();
            assert!(joined.iter().all(|&member_index| manifest.objects[member_index].kind == "GWIAZDKI"));
            // A standalone placement (fruit) has no group.
            let fruit = manifest
                .objects
                .iter()
                .position(|object| {
                    object.kind == "POCISK" && object.anims.iter().any(|anim| anim.sheet == "pocisk_kokos")
                })
                .unwrap();
            assert!(group_siblings(&manifest.objects, fruit).is_empty());
        }
    }

    /// THE `tools` belt sheet holds framed icons; read off the art
    /// they are: machete, packa (bag on a stick), stick, pickaxe.
    /// THE FRAMES ARE THE LEVEL'S OWN: ZARIA.02's cooked
    /// `hud/tools.png` paints a watering can where ZARIA.01's paints
    /// the stick (compared pixel-for-pixel 2026-12-03; slots 0, 1 and
    /// 3 byte-identical), and their records ask `K_F3` for the can and
    /// the stick respectively. No level places both, so they share the
    /// frame index. ENA.03 paints its SECOND frame as a looped strap
    /// where ZARIA.01's paints the swatter (measured 2026-12-14, and
    /// `the_belt_frame_a_level_paints_for_a_thing_it_places_belongs_to_that_thing`
    /// stands on the comparison), and that is what the reins are held
    /// at — the one thing that level places.
    #[test]
    fn every_tool_maps_to_its_frame_in_the_belt() {
        for (kind, frame) in [
            (ItemKind::Machete, 0),
            (ItemKind::Packa, 1),
            (ItemKind::Stick, 2),
            (ItemKind::WateringCan, 2),
            (ItemKind::Pickaxe, 3),
            (ItemKind::Reins, 1),
        ] {
            assert_eq!(kind.tools_frame(), Some(frame));
        }
        assert_eq!(ItemKind::Coconut.tools_frame(), None, "fruit has its own panel");
        assert_eq!(ItemKind::Berlo.tools_frame(), None, "a chance is never held in the slot");
    }

    /// ZARIA.02's `GRABG` group places `grabobj_konewka` at
    /// (1250,670) with its GWIAZDKI sparkles: the can is a pickable
    /// like the stick and the pickaxe of other levels — loading its
    /// bundle names nothing, and collecting it takes the whole group.
    #[test]
    fn the_watering_can_of_zaria_02_is_a_pickable_with_its_group() {
        let manifest = zaria02();
        let can = manifest
            .objects
            .iter()
            .position(|object| {
                object.kind.eq_ignore_ascii_case("GRABOBJ")
                    && object.anims.iter().any(|anim| anim.sheet == "grabobj_konewka")
            })
            .expect("the record places the can");
        let picks = authored_pickups(&manifest);
        let picked = picks
            .iter()
            .find(|item| item.src_index == Some(can))
            .expect("the can is pickable — no unknown-GRABOBJ warn, no skip");
        assert_eq!(picked.kind, ItemKind::WateringCan);
        assert_eq!((manifest.objects[can].pos.left, manifest.objects[can].pos.top), (1250, 670), "the authored spot");
        let mut joined = group_siblings(&manifest.objects, can);
        joined.sort();
        assert!(
            !joined.is_empty() && joined.iter().all(|&member_index| manifest.objects[member_index].kind == "GWIAZDKI"),
            "its sparkles travel with it"
        );
        // And nothing else in that level is an unknown `GRABOBJ` art:
        // the whole load is named.
        for object in manifest.objects.iter().filter(|object| object.kind.eq_ignore_ascii_case("GRABOBJ")) {
            assert!(
                object.anims.first().is_some_and(|anim| grabobj_kind(&anim.sheet).is_some()),
                "{} names a tool this engine carries",
                object.anims.first().map_or("?", |anim| anim.sheet.as_str())
            );
        }
    }

    fn zaria02() -> Manifest {
        crate::level::cached_manifest("zaria-02")
    }

    fn ena03() -> Manifest {
        crate::level::cached_manifest("ena-03")
    }

    /// THE CARRIED ITEM IS NAMED, KEPT, AND HELD AT THIS LEVEL'S
    /// SECOND FRAME (the v0.4 order's C3, and its correction of
    /// 2026-12-14). ENA.03's one `GRABOBJ` at (330,500) wears art the
    /// census recorded as unread (`unknown GRABOBJ art grabobj_lejce`
    /// — its load's ONLY warn, which ends by being known, not
    /// silenced); the owner's 2026-12-12 word names the thing: "use
    /// the reins on the seahorse". The record reads whole: one
    /// `GRABOBJ` member placed with its GWIAZDKI sparkles as one group
    /// (the group law every ZARIA tool already runs), asking sample 18
    /// — `przedm.wav`, the item's own word, which `pickup_sound`
    /// plays as it plays any authored one. What it IS, since 2026-12-14,
    /// is a held slot: this level's own belt paints a LOOPED STRAP at
    /// its second frame (`the_belt_frame_a_level_paints_for_a_thing_it_places_belongs_to_that_thing`
    /// is the comparison, and the earlier reading of those frames as
    /// EMPTY is cited and corrected there), which is the shape of the
    /// one thing the level places. It never stacks and no lion state
    /// works it; what works it is the tool key at the mount's meet (C4).
    #[test]
    fn the_reins_ena_places_are_a_pickable_kept_and_held_at_the_levels_own_frame() {
        let manifest = ena03();
        let reins = manifest
            .objects
            .iter()
            .position(|object| {
                object.kind.eq_ignore_ascii_case("GRABOBJ")
                    && object.anims.iter().any(|anim| anim.sheet == "grabobj_lejce")
            })
            .expect("the record places its carried item");
        assert_eq!(
            (manifest.objects[reins].pos.left, manifest.objects[reins].pos.top),
            (330, 500),
            "the authored spot"
        );
        let picks = authored_pickups(&manifest);
        let picked = picks
            .iter()
            .find(|item| item.src_index == Some(reins))
            .expect("the reins are pickable — the census' one warn is now named, not silenced");
        assert_eq!(picked.kind, ItemKind::Reins);
        // The box is the picture the object pipeline paints — the one
        // `WorldItem::at` law, no second meeting-place: measured from
        // the frame (20×27 at source anchor (7,11)) off the placement,
        // the box is x=323..343, its foot line y=516.
        let anim = manifest.objects[reins].anims.first().unwrap();
        let sheet = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet).expect("the art is cooked");
        let frame = &sheet.frames[anim.frame as usize];
        assert_eq!(
            (frame.width, frame.height, frame.source_anchor.left, frame.source_anchor.top),
            (20, 27, 7, 11),
            "the picture, as cooked"
        );
        assert_eq!((picked.centre, picked.foot_line), (333.0, 516.0), "the box is exactly that picture");
        // The whole level's GRABOBJ set is named now — no unknown art,
        // no warn line at any level's load (the clean-cook-silence law
        // holds at load too).
        for object in manifest.objects.iter().filter(|object| object.kind.eq_ignore_ascii_case("GRABOBJ")) {
            assert!(
                object.anims.first().is_some_and(|anim| grabobj_kind(&anim.sheet).is_some()),
                "{} names a thing this engine carries",
                object.anims.first().map_or("?", |anim| anim.sheet.as_str())
            );
        }
        // Its sparkles travel with it, as every authored group's do.
        let joined = group_siblings(&manifest.objects, reins);
        assert!(
            !joined.is_empty() && joined.iter().all(|&i| manifest.objects[i].kind == "GWIAZDKI"),
            "one set, taken whole"
        );
        // The sound is the placement's own word: sample 18, which the
        // level's table names `przedm.wav` — the item sound.
        assert_eq!(manifest.objects[reins].sound, Some(18), "the record asks it at the placement");
        assert_eq!(
            manifest.sounds.iter().find(|row| row.index == 18).map(|row| row.name.as_str()),
            Some("przedm.wav"),
            "the sample named IS the item's"
        );
        assert!(matches!(crate::pickup_sound(ItemKind::Reins, Some(18)), crate::Pickup::Authored(18)));
        // KEPT, AND HELD AT THIS LEVEL'S SECOND FRAME: the count never
        // stacks, the slot does not move by itself, and the cycle the
        // equipment key walks becomes this level's — its own first
        // frame and the reins, not the swatter whose icon this level's
        // art does not paint (`in_the_cycle`).
        assert_eq!(ItemKind::Reins.tools_frame(), Some(1), "the frame this level's belt paints for them");
        let mut inv = Inventory::starting();
        assert_eq!(inv.add(ItemKind::Reins), 1, "a carried thing is carried once");
        assert_eq!(inv.add(ItemKind::Reins), 1, "it never stacks");
        assert_eq!(inv.count(ItemKind::Reins), 1, "the carry is a count the mount can ask");
        assert_eq!(
            inv.kit(),
            [ItemKind::Machete, ItemKind::Reins],
            "this level's cycle: its first frame and the reins — the packa's icon is not this level's art"
        );
        assert_eq!(inv.selected(), Some(ItemKind::Machete), "a pickup never moves the slot");
        inv.cycle_selected();
        assert_eq!(inv.selected(), Some(ItemKind::Reins), "the key reaches them, one press from the first slot");
    }

    /// A FRAME A LEVEL PAINTS FOR A THING IT PLACES BELONGS TO THAT
    /// THING (`Inventory::in_the_cycle`). Two records, read against
    /// each other: ENA.03's cooked `hud/tools.png` is TWO 28×31 frames
    /// and ZARIA.01's is FOUR, and their second frames are not the
    /// same picture — ZARIA.01's is the bag-on-a-stick the Packa kind
    /// draws, ENA.03's is a looped strap, the shape of the one thing
    /// that level places (`grabobj_lejce`, its one placement at
    /// (330,500)). So a
    /// frame index is not a global icon table: it is this level's belt
    /// saying what its slot holds, and where a level's art names a
    /// placed thing, that thing holds the frame and the kind whose icon
    /// is not painted here steps out of this level's cycle. The
    /// starting kit is never lost — the packa is still carried, still
    /// every other level's second slot; it simply has no frame in a
    /// level that gave that frame to the reins.
    #[test]
    fn the_belt_frame_a_level_paints_for_a_thing_it_places_belongs_to_that_thing() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked");
        let sheet_of = |level: &str| -> image::RgbaImage {
            crate::assets::decode_png(&root.join(level).join("hud/tools.png"))
                .unwrap_or_else(|e| panic!("{level}'s belt: {e}"))
        };
        let (enas, zaras) = (sheet_of("ena-03"), sheet_of("zaria-01"));
        // The frames are 28 px wide, the pitch the belt's own draw
        // counts them at (`ItemKind::tools_frame`, `present::frame_sprite`).
        let frame_count = |sheet: &image::RgbaImage| usize::try_from(sheet.width()).unwrap() / 28;
        assert_eq!((frame_count(&enas), frame_count(&zaras)), (2, 4), "each level's belt names its own slots");
        let frame_of = |sheet: &image::RgbaImage, index: usize| -> Vec<u8> {
            let mut pixels = Vec::new();
            for y in 0..sheet.height() {
                pixels.extend_from_slice(&sheet.get_pixel(28 * index as u32, y).0[..3]);
                pixels.extend_from_slice(&sheet.get_pixel(28 * index as u32 + 27, y).0[..3]);
            }
            pixels
        };
        assert_ne!(frame_of(&enas, 1), frame_of(&zaras, 1), "the second frame is the level's own picture");
        // And the inventory answers that: the same starting kit, with
        // and without the thing this level places.
        let without = Inventory::starting();
        assert_eq!(without.kit(), [ItemKind::Machete, ItemKind::Packa], "the packa is every other level's second slot");
        let mut with = Inventory::starting();
        with.add(ItemKind::Reins);
        assert_eq!(
            with.tools(),
            [ItemKind::Machete],
            "the packa has no frame in a level that gave that frame to the reins"
        );
        assert_eq!(with.count(ItemKind::Packa), 1, "the kit is never lost — only this level's cycle changes");
        let mut held = Inventory::starting();
        held.add(ItemKind::Reins);
        held.selected = ItemKind::Packa;
        assert_eq!(held.selected(), Some(ItemKind::Machete), "a slot the level took back stops being what is held");
    }

    /// THE FRAME A LEVEL PLACES A THING AT IS THAT THING'S PICTURE AND NO
    /// OTHER THING'S — the drawing half of the owner's "reins shouldnt be in
    /// equip on start, should be collectible" (2026-12-14, his picture:
    /// ENA.03's belt at the level's first moment). The collect half was
    /// already true: the reins enter only through `WorldItem::collect` and the
    /// mount asks nothing without them (`lion::ride`, pinned at
    /// `lion::tests::the_mount_answers_the_reins_at_the_mark_and_an_empty_-
    /// hands_arrival_is_refused`). What was not true is the picture: ENA.03's
    /// own `hud/tools.png` paints two frames — a red-tipped shaft and a looped
    /// strap — and the strap is the shape of its one `grabobj_lejce` at
    /// (330,500); the starting swatter borrows that same index, so the slot
    /// showed a pair of reins to a lion holding a swatter. Asked what that
    /// slot should draw instead — the swatter's icon borrowed from ZARIA.01's
    /// sheet, or nothing — the owner answered NOTHING. The table below is the
    /// whole boundary, measured at the bundles this repository accepts; only
    /// ENA.03's second row changed.
    #[test]
    fn the_belt_slot_pictures_only_the_thing_a_levels_records_place_at_that_frame() {
        let (ena03, zaria01, zaria02) = (ena03(), zaria(), zaria02());
        for (slug, level, kind, expected) in [
            // ENA.03 places the reins at frame 1, so that frame belongs to
            // them: the swatter, which would borrow it, is shown NOTHING, and
            // the machete's frame stays its own.
            ("ena-03", &ena03, ItemKind::Machete, Some(0)),
            ("ena-03", &ena03, ItemKind::Packa, None),
            ("ena-03", &ena03, ItemKind::Reins, Some(1)),
            // ZARIA.01: its pickaxe and stick own the frames they are placed
            // at, and nothing is placed at the machete's or the swatter's.
            ("zaria-01", &zaria01, ItemKind::Machete, Some(0)),
            ("zaria-01", &zaria01, ItemKind::Packa, Some(1)),
            ("zaria-01", &zaria01, ItemKind::Stick, Some(2)),
            ("zaria-01", &zaria01, ItemKind::Pickaxe, Some(3)),
            // ZARIA.02: one watering can, and its picture is the can's own.
            ("zaria-02", &zaria02, ItemKind::Machete, Some(0)),
            ("zaria-02", &zaria02, ItemKind::Packa, Some(1)),
            ("zaria-02", &zaria02, ItemKind::WateringCan, Some(2)),
            // One frame answers two kinds, so each level's records decide
            // which one it pictures — and neither of these two kinds is ever
            // held at the level that does not place it.
            ("zaria-02", &zaria02, ItemKind::Stick, None),
            ("zaria-01", &zaria01, ItemKind::WateringCan, None),
        ] {
            assert_eq!(kind.belt_slot_frame(level), expected, "{kind:?} in {slug}'s corner slot");
        }
        // RAN.01's belt names no framed slot at all — its `belka1.des` carries
        // no `TOOLS` part — so its corner has drawn nothing since its own
        // records were read, and this law never reaches it.
        //
        // And the cycle law stands untouched: ENA.03's kit with the reins in
        // it still drops the swatter out of the cycle and keeps the strap
        // (`the_belt_frame_a_level_paints_for_a_thing_it_places_belongs_to_-
        // that_thing`), and a pickup never moves the slot.
        let mut carried = Inventory::starting();
        carried.add(ItemKind::Reins);
        assert_eq!(carried.kit(), [ItemKind::Machete, ItemKind::Reins], "the cycle is the level's, as it was");
    }

    /// THE SCEPTER IS A PICKUP, NOT DECOR — and never a belt slot
    /// (asked 2026-12-05: "berlo should be collectable, it give
    /// additional chance when lion lost all lifes"). ZARIA.02's records
    /// place one `BERLO` at (1920,190); the level's own placement
    /// derives a pickable there, its box is the picture the object
    /// pipeline paints, and the one meeting law takes it — his model
    /// crossing the picture, not a band around a typed point. What it
    /// hands him is not a tool: no belt slot ever shows one, because
    /// what it buys is the continuation ask (`level_screens`).
    #[test]
    fn the_scepter_a_level_places_is_a_pickable_and_never_a_slot() {
        let manifest = zaria02();
        let items = authored_pickups(&manifest);
        let placed = manifest.objects.iter().filter(|object| object.kind.eq_ignore_ascii_case("BERLO")).count();
        assert_eq!(placed, 1, "ZARIA.02's records place exactly one scepter");
        assert_eq!(
            items.iter().filter(|item| item.kind == ItemKind::Berlo).count(),
            placed,
            "every one of them is a pickable, not decor"
        );

        let item =
            items.iter().find(|item| item.kind == ItemKind::Berlo).expect("the level's own placement is a pickable");
        let src = item.src_index.expect("items track their placement");
        let object = &manifest.objects[src];
        assert_eq!((object.pos.left, object.pos.top), (1920, 190), "the position the level writes");
        let anim = object.anims.first().expect("and it names its picture");
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet).expect("the level carries that sheet");
        let frame = sheet.frames.get(anim.frame as usize).expect("the level names a frame its sheet holds").clone();
        assert_eq!(
            (item.centre, item.foot_line),
            (
                object.pos.left as f32 - frame.source_anchor.left as f32 + frame.width as f32 / 2.0,
                object.pos.top as f32 - frame.source_anchor.top as f32 + frame.height as f32
            ),
            "its box is the picture, foot-centre and all"
        );

        // The one meeting law, asked of the same derived item the world
        // holds: no band, no second place.
        let mut picked = WorldItem::at(ItemKind::Berlo, &manifest, src).expect("the placement derives a pickable");
        assert!(
            !picked.collect(
                (picked.centre - 400.0, picked.foot_line - 10.0),
                (picked.centre - 200.0, picked.foot_line - 10.0)
            ),
            "walking past the picture without meeting it takes nothing"
        );
        assert!(
            picked.collect((picked.centre - 20.0, picked.foot_line - 10.0), (picked.centre, picked.foot_line)),
            "meeting it takes it"
        );
        assert!(
            !picked.collect((picked.centre, picked.foot_line), (picked.centre + 1.0, picked.foot_line)),
            "and it is taken once"
        );
        assert_eq!(ItemKind::Berlo.tools_frame(), None, "no belt slot ever shows a scepter");
    }

    #[test]
    fn ena_belt_layout_hides_unpainted_packa_before_reins_pickup() {
        let layout = crate::level::BeltLayout::from_manifest(&ena03());
        assert!(layout.frame1_is_reins, "ENA.03 places reins at belt frame 1");

        let mut inv = Inventory::starting_for(layout);
        assert_eq!(
            inv.kit(),
            [ItemKind::Machete],
            "before picking up reins, ENA.03 exposes only slot 0 (no blank Packa slot)"
        );
        inv.cycle_selected();
        assert_eq!(inv.selected(), Some(ItemKind::Machete), "cycling before reins stays on Machete");

        inv.add(ItemKind::Reins);
        assert_eq!(inv.kit(), [ItemKind::Machete, ItemKind::Reins], "picking up reins adds slot 1 cleanly");
        inv.cycle_selected();
        assert_eq!(inv.selected(), Some(ItemKind::Reins));
    }
}
