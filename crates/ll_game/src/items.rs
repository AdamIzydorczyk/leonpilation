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
//! stick are pickable.
//!
//! These objects already draw through the object pipeline at their
//! authored spots; collecting one hides its whole authored GROUP —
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

use ll_cook::manifest::Manifest;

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
        }
    }
}

/// The state of a fruit the level authored HANGING. `POCISK` writes it
/// first — `A_WISI`, Polish for "it hangs" — and says so three times
/// over: the row is one held frame (`0,0`), its physics are `gravity =
/// (0,0)`, and its gate is `K_NEVER`, the gate this engine reads as
/// "stays until the level asks". ZARIA.02 puts 21 of its 23 fruit in
/// that state, and two of them UNDER a branch: the coconuts at
/// (186,499),(210,503) hang 101 and 104 px below the surface the level
/// draws as the line (117,384)…(456,399), the branch that stands by the
/// ladder at (180,245) under the SEP's tent. The user asked for those
/// on 2026-12-04: "coconuts below branch near ladder close to SEP can
/// be collectable without touching, by walking in platform above".
const HANGING_STATE: &str = "A_WISI";

/// One collectible lying on the map; `(x, y)` is its foot point —
/// derived from the placement and its drawn frame box, so it matches
/// exactly what the object pipeline paints. `src_index` is the
/// manifest placement collecting hides. `hangs_from` is the y of the
/// surface a hanging fruit hangs under, if the level put one over it
/// (see `hangs_from` below and `HANGING_STATE`).
pub struct WorldItem {
    pub kind: ItemKind,
    pub x: f32,
    pub y: f32,
    pub src_index: Option<usize>,
    /// The surface this fruit hangs from — the level's own ground,
    /// read at load, not a typed reach: ENGINE LAW over the level's
    /// geometry (the user, 2026-12-04, quoted on `HANGING_STATE`). No
    /// record names a reach, and none is needed: the level's own
    /// polylines say which fruit hang from a branch and which sit in
    /// open air. Of ZARIA.02's 23 fruit exactly five have a surface
    /// over them — three at the branch they touch (gaps of 1, 2 and 5
    /// px) and the two under it (101 and 104 px) — and every other
    /// fruit in the level has nothing above it at all, so it keeps
    /// being a thing the lion must reach himself.
    hangs_from: Option<f32>,
    taken: bool,
}

impl WorldItem {
    fn at(kind: ItemKind, objects: &Manifest, index: usize) -> Option<Self> {
        let o = &objects.objects[index];
        let a = o.anims.first()?;
        let sheet = objects.sheets.iter().find(|s| s.name == a.sheet)?;
        let f = sheet.frames.get(a.frame as usize)?;
        // Objects draw at `pos - source_anchor`; foot = bottom edge.
        let an = f.source_anchor;
        let x = o.pos.x as f32 - an.x as f32 + f.w as f32 / 2.0;
        let y = o.pos.y as f32 - an.y as f32 + f.h as f32;
        let hangs_from =
            (a.state == HANGING_STATE).then(|| surface_over(objects, x, o.pos.y as f32 - an.y as f32)).flatten();
        Some(Self { kind, x, y, src_index: Some(index), hangs_from, taken: false })
    }

    /// Body-vs-item overlap: the lion's box (feet at `(x, y)`, body
    /// 56 up) against the item's ~32-tall spot plus a small reach
    /// halo — walking past it or brushing it mid-jump collects,
    /// passing fully below or leaping well above does not.
    ///
    /// A fruit that hangs is also collected at the surface it hangs
    /// FROM: the same body band moved up to that surface, which is what
    /// "walking in platform above" is — the lion never touches the
    /// fruit, he walks the branch it dangles from.
    fn touches(&self, lion_x: f32, lion_y: f32) -> bool {
        let in_band = |at: f32| lion_y > at - 34.0 && lion_y - 56.0 < at;
        lion_x > self.x - 22.0 && lion_x < self.x + 22.0 && (in_band(self.y) || self.hangs_from.is_some_and(in_band))
    }

    /// Collect by the lion at `(x, y)`; returns true only on the
    /// pickup that actually took it (once per item).
    pub fn collect(&mut self, lion_x: f32, lion_y: f32) -> bool {
        if self.taken || !self.touches(lion_x, lion_y) {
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
/// The belt places `hud_ikoko` (the bowl) at exactly the coordinates
/// of `hud_tools` (see `manifest.hud`), so the fruit is one MORE
/// thing to hold in that one slot, not a second panel that overrides
/// it — the bowl is simply the last entry of the cycle.
#[derive(Default)]
pub struct Inventory {
    counts: BTreeMap<ItemKind, u32>,
    selected: ItemKind,
}

impl Inventory {
    /// The kit at level start: the machete and the insect swatter.
    pub fn starting() -> Self {
        let mut inv = Self::default();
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
        let n = self.counts.entry(kind).or_insert(0);
        // Tools never stack; fruit does.
        *n = (*n + 1).min(if kind == ItemKind::Coconut { u32::MAX } else { 1 });
        *n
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

    /// The held tools in kit order.
    pub fn tools(&self) -> Vec<ItemKind> {
        [ItemKind::Machete, ItemKind::Packa, ItemKind::Pickaxe, ItemKind::Stick, ItemKind::WateringCan]
            .into_iter()
            .filter(|k| self.count(*k) > 0)
            .collect()
    }

    /// Everything the corner slot can show, in cycle order: the
    /// tools, and the fruit LAST while any is carried (the belt puts
    /// the bowl exactly where the tool frame draws, so it is one
    /// more thing in the hand, not a second panel).
    pub fn kit(&self) -> Vec<ItemKind> {
        let mut k = self.tools();
        if self.count(ItemKind::Coconut) > 0 {
            k.push(ItemKind::Coconut);
        }
        k
    }

    /// What the slot shows: what the player holds, if still held
    /// (the starting kit is never lost, so in practice it always
    /// is), else the first thing in the kit.
    pub fn selected(&self) -> Option<ItemKind> {
        if self.count(self.selected) > 0 { Some(self.selected) } else { self.kit().first().copied() }
    }

    /// Cycle to the next thing held (the player's equipment key).
    /// The fruit is part of the cycle, so the slot answers Tab even
    /// under a tree with a full bag — the old "fruit always wins the
    /// slot" rule made every press look dead.
    pub fn cycle_selected(&mut self) {
        let kit = self.kit();
        if kit.is_empty() {
            return;
        }
        let i = kit.iter().position(|k| *k == self.selected).map_or(0, |i| (i + 1) % kit.len());
        self.selected = kit[i];
    }
}

/// Which pickable a `GRABOBJ` member is, by its baked sheet stem.
fn grabobj_kind(sheet: &str) -> Option<ItemKind> {
    match sheet {
        "grabobj_kijek" => Some(ItemKind::Stick),
        "grabobj_kilof" => Some(ItemKind::Pickaxe),
        "grabobj_konewka" => Some(ItemKind::WateringCan),
        _ => None,
    }
}

/// The other placements sharing `idx`'s authored group (the tool and
/// its GWIAZDKI sparkles were placed as ONE set — collecting the
/// member takes the whole set, sparkles included). Empty when `idx`
/// is a standalone placement.
pub fn group_siblings(objects: &[ll_cook::manifest::PlacedObject], idx: usize) -> Vec<usize> {
    let Some(g) = objects[idx].group else {
        return Vec::new();
    };
    objects.iter().enumerate().filter(|(j, o)| *j != idx && o.group == Some(g)).map(|(j, _)| j).collect()
}

/// The level's own surface directly over a point: the LOWEST of its
/// ground polylines that crosses `x` and lies above `top` — the top of
/// the picture standing under it. Read straight out of `manifest.ground`
/// (the same polylines `level_build` lays as terrain), because the
/// question "does this fruit hang from a branch?" is one the level
/// answers and the engine only reads. `None` when nothing stands over
/// it — a fruit in open air hangs from nothing and is collected the way
/// every other pickable is, by the lion reaching it.
fn surface_over(objects: &Manifest, x: f32, top: f32) -> Option<f32> {
    let mut best: Option<f32> = None;
    for poly in &objects.ground.polylines {
        for w in poly.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            let lo = a.x.min(b.x) as f32;
            let hi = a.x.max(b.x) as f32;
            if x < lo || x > hi {
                continue;
            }
            let t = if b.x == a.x { 0.0 } else { (x - a.x as f32) / (b.x - a.x) as f32 };
            let y = a.y as f32 + (b.y - a.y) as f32 * t;
            if y < top && best.is_none_or(|cur| y > cur) {
                best = Some(y);
            }
        }
    }
    best
}

/// The level's whole pickup set, read off its authored placements:
/// fruit from `POCISK`/`pocisk_kokos`, tools from the expanded
/// `GRABG` groups' `GRABOBJ` members. An unknown `GRABOBJ` art is
/// skipped (never guessed at) with a warning naming the sheet.
pub fn authored_pickups(objects: &Manifest) -> Vec<WorldItem> {
    let mut out = Vec::new();
    for (i, o) in objects.objects.iter().enumerate() {
        let kind = if o.kind.eq_ignore_ascii_case("POCISK") && o.anims.iter().any(|a| a.sheet == "pocisk_kokos") {
            ItemKind::Coconut
        } else if o.kind.eq_ignore_ascii_case("GRABOBJ") {
            match o.anims.first().and_then(|a| grabobj_kind(&a.sheet)) {
                Some(k) => k,
                None => {
                    if let Some(a) = o.anims.first() {
                        log::warn!("unknown GRABOBJ art {} at ({},{}) — not pickable", a.sheet, o.pos.x, o.pos.y);
                    }
                    continue;
                }
            }
        } else {
            continue;
        };
        if let Some(it) = WorldItem::at(kind, objects, i) {
            out.push(it);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use ll_cook::manifest::PointI32;
    use std::path::Path;

    fn zaria() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ZARIA.01 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }

    /// The `(foot point, hanging surface)` of the fruit a level places at
    /// an authored position — a fruit with nothing over it says `None`.
    fn fruit_at(m: &Manifest, items: &[WorldItem], x: i32, y: i32) -> (f32, f32, Option<f32>) {
        let src = m
            .objects
            .iter()
            .position(|o| o.pos == PointI32 { x, y })
            .unwrap_or_else(|| panic!("the level places an object at ({x},{y})"));
        let it = items
            .iter()
            .find(|i| i.src_index == Some(src))
            .unwrap_or_else(|| panic!("the fruit at ({x},{y}) is part of the collection"));
        (it.x, it.y, it.hangs_from)
    }

    /// A fruit carrying the surface `authored_pickups` read over it, so
    /// the test asks `touches` and never types a reach.
    fn hanging_fruit(x: f32, y: f32, hangs_from: Option<f32>) -> WorldItem {
        WorldItem { kind: ItemKind::Coconut, x, y, src_index: None, hangs_from, taken: false }
    }

    /// The level's own placements ARE the collection: every authored
    /// fruit and every group-placed tool becomes a pickable, nothing
    /// else may, and their foot points sit exactly on what the
    /// object pipeline draws (`pos - source_anchor + frame box`).
    #[test]
    fn the_authored_placements_are_the_whole_collection() {
        let m = zaria();
        let items = authored_pickups(&m);

        let fruit_authored = m
            .objects
            .iter()
            .filter(|o| o.kind.eq_ignore_ascii_case("POCISK") && o.anims.iter().any(|a| a.sheet == "pocisk_kokos"))
            .count();
        assert!(fruit_authored >= 10, "the map hangs real fruit");
        assert_eq!(items.iter().filter(|i| i.kind == ItemKind::Coconut).count(), fruit_authored);
        for kind in [ItemKind::Stick, ItemKind::Pickaxe] {
            assert_eq!(
                items.iter().filter(|i| i.kind == kind).count(),
                1,
                "exactly one {} (the level's GRABG groups place one)",
                kind.label()
            );
        }

        // Foot points must match the authored draw boxes: pick the
        // stick's placement and recompute where it paints.
        let stick = items.iter().find(|i| i.kind == ItemKind::Stick).unwrap();
        let i = stick.src_index.expect("items track their placement");
        let o = &m.objects[i];
        assert_eq!(o.kind, "GRABOBJ");
        assert_eq!((o.pos.x, o.pos.y), (190, 210), "the authored position");
        let a = o.anims.first().unwrap();
        let sheet = m.sheets.iter().find(|s| s.name == a.sheet).unwrap();
        let f = &sheet.frames[a.frame as usize];
        assert_eq!(
            (stick.x, stick.y),
            (
                o.pos.x as f32 - f.source_anchor.x as f32 + f.w as f32 / 2.0,
                o.pos.y as f32 - f.source_anchor.y as f32 + f.h as f32,
            )
        );
    }

    #[test]
    fn walking_or_jumping_into_an_item_collects_it_once() {
        let mut it =
            WorldItem { kind: ItemKind::Coconut, x: 100.0, y: 200.0, src_index: None, hangs_from: None, taken: false };
        // Walking past on the same surface.
        assert!(it.collect(118.0, 200.0));
        assert!(!it.collect(100.0, 200.0), "never picked twice");
        // Brushing it mid-jump just above the shelf works…
        let mut it =
            WorldItem { kind: ItemKind::Coconut, x: 100.0, y: 200.0, src_index: None, hangs_from: None, taken: false };
        assert!(it.collect(100.0, 170.0));
        // …but leaping well over it, passing fully below it, or
        // wide of it never does.
        let mut it =
            WorldItem { kind: ItemKind::Coconut, x: 100.0, y: 200.0, src_index: None, hangs_from: None, taken: false };
        assert!(!it.collect(100.0, 150.0));
        assert!(!it.collect(100.0, 270.0));
        assert!(!it.collect(130.0, 200.0));
    }

    /// ZARIA.02 is the level that hangs fruit under a branch, and its
    /// own polylines are the whole rule: the two coconuts under the
    /// branch by the SEP's ladder are read as hanging from that branch
    /// — and the lion walking the branch collects them, 104 px above the
    /// fruit, without ever touching it (the user, 2026-12-04:
    /// "coconuts below branch near ladder close to SEP can be
    /// collectable without touching, by walking in platform above").
    /// Every fruit the level hangs in open air keeps `hangs_from` none:
    /// this law never reaches a fruit the level did not hang from a
    /// surface.
    #[test]
    fn a_fruit_hanging_under_a_branch_is_collected_from_the_branch() {
        let m = zaria02();
        let items = authored_pickups(&m);
        let branch = (385.0, 388.0);
        assert!(
            fruit_at(&m, &items, 186, 499).2.is_some_and(|s| s > branch.0 && s < branch.1),
            "the branch the level draws as (117,384)…(456,399), read at this fruit's x"
        );
        assert!(fruit_at(&m, &items, 210, 503).2.is_some(), "its pair hangs from the same branch");

        // Walking the branch takes the fruit under it, once; the floor
        // under the fruit, a walk far above the branch, and a walk past
        // it on the branch all ask nothing.
        let (fx, fy, hang) = fruit_at(&m, &items, 210, 503);
        let on_branch = hang.expect("it hangs from the branch");
        let mut it = hanging_fruit(fx, fy, hang);
        assert!(it.collect(fx, on_branch), "walking the branch above takes the fruit under it");
        assert!(!it.collect(fx, on_branch), "…and it is his once, only");
        let mut it = hanging_fruit(fx, fy, hang);
        assert!(!it.collect(fx, 690.0), "the floor under the fruit asks nothing");
        assert!(!it.collect(fx, on_branch - 140.0), "nor a walk 140 px above the branch");
        assert!(!it.collect(fx + 40.0, on_branch), "nor a walk past it on the branch");

        // And the open air: every fruit of this level without a surface
        // over it is still a thing the lion has to reach.
        let loose = items.iter().filter(|i| i.kind == ItemKind::Coconut && i.hangs_from.is_none()).count();
        assert_eq!(loose, 18, "18 of the level's 23 fruit hang in open air and keep their own law");
    }

    #[test]
    fn tools_are_held_once_and_coconuts_stack() {
        let mut inv = Inventory::default();
        assert_eq!(inv.add(ItemKind::Pickaxe), 1);
        assert_eq!(inv.add(ItemKind::Pickaxe), 1, "tools never stack");
        assert_eq!(inv.count(ItemKind::Pickaxe), 1);
        for n in 1..=3 {
            assert_eq!(inv.add(ItemKind::Coconut), n);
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
        let m = zaria();
        for (x, y) in [(190, 210), (2113, 350)] {
            let i = m
                .objects
                .iter()
                .position(|o| o.kind == "GRABOBJ" && o.pos.x == x && o.pos.y == y)
                .expect("authored pickable");
            let g = m.objects[i].group.expect("member knows its group header");
            assert_eq!((g.x, g.y), (x, y), "the header IS at the authored spot");
            let mut joined = group_siblings(&m.objects, i);
            assert_eq!(joined.len(), 2, "the two sparkles");
            joined.sort();
            assert!(joined.iter().all(|&j| m.objects[j].kind == "GWIAZDKI"));
            // A standalone placement (fruit) has no group.
            let fruit = m
                .objects
                .iter()
                .position(|o| o.kind == "POCISK" && o.anims.iter().any(|a| a.sheet == "pocisk_kokos"))
                .unwrap();
            assert!(group_siblings(&m.objects, fruit).is_empty());
        }
    }

    /// The `tools` belt sheet holds four framed icons; read off the
    /// art they are: machete, packa (bag on a stick), stick, pickaxe.
    /// The THIRD slot belongs to the level: ZARIA.02's cooked
    /// `hud/tools.png` paints a watering can where ZARIA.01's paints
    /// the stick (compared pixel-for-pixel 2026-12-03; slots 0, 1 and
    /// 3 byte-identical), and its records ask `K_F3` for the can and
    /// `K_F3` for the stick respectively. No level places both, so
    /// they share the frame index.
    #[test]
    fn every_tool_maps_to_its_frame_in_the_belt() {
        for (kind, frame) in [
            (ItemKind::Machete, 0),
            (ItemKind::Packa, 1),
            (ItemKind::Stick, 2),
            (ItemKind::WateringCan, 2),
            (ItemKind::Pickaxe, 3),
        ] {
            assert_eq!(kind.tools_frame(), Some(frame));
        }
        assert_eq!(ItemKind::Coconut.tools_frame(), None, "fruit has its own panel");
    }

    /// ZARIA.02's `GRABG` group places `grabobj_konewka` at
    /// (1250,670) with its GWIAZDKI sparkles: the can is a pickable
    /// like the stick and the pickaxe of other levels — loading its
    /// bundle names nothing, and collecting it takes the whole group.
    #[test]
    fn the_watering_can_of_zaria_02_is_a_pickable_with_its_group() {
        let m = zaria02();
        let can = m
            .objects
            .iter()
            .position(|o| {
                o.kind.eq_ignore_ascii_case("GRABOBJ") && o.anims.iter().any(|a| a.sheet == "grabobj_konewka")
            })
            .expect("the record places the can");
        let picks = authored_pickups(&m);
        let it = picks
            .iter()
            .find(|p| p.src_index == Some(can))
            .expect("the can is pickable — no unknown-GRABOBJ warn, no skip");
        assert_eq!(it.kind, ItemKind::WateringCan);
        assert_eq!((m.objects[can].pos.x, m.objects[can].pos.y), (1250, 670), "the authored spot");
        let mut joined = group_siblings(&m.objects, can);
        joined.sort();
        assert!(
            !joined.is_empty() && joined.iter().all(|&j| m.objects[j].kind == "GWIAZDKI"),
            "its sparkles travel with it"
        );
        // And nothing else in that level is an unknown `GRABOBJ` art:
        // the whole load is named.
        for o in m.objects.iter().filter(|o| o.kind.eq_ignore_ascii_case("GRABOBJ")) {
            assert!(
                o.anims.first().is_some_and(|a| grabobj_kind(&a.sheet).is_some()),
                "{} names a tool this engine carries",
                o.anims.first().map_or("?", |a| a.sheet.as_str())
            );
        }
    }

    fn zaria02() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ZARIA.02 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }
}
