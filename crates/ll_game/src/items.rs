//! Collectibles: the items a level offers on its map, the inventory,
//! and the corner HUD that shows what the lion carries.
//!
//! The original placed its tools as separate object groups (the
//! GRABOBJ family — `KIJ`, `KILOF`, `SIATKA` — a DES section
//! `ll_cook` does not parse yet). Until those are cooked, the
//! placements below are engine-side data, laid ON the authored ground
//! polylines so that the level's own routes lead past them: the
//! stick on the opening walk, the insect net as the reward for the
//! authored terrace hop (the level's first big jump), the pickaxe
//! on the high terrace beside the `KAMIEN` rocks it is meant for,
//! and coconuts under the palms and on the far lake stone. A
//! placement test checks every one of them against the real ground
//! so the data cannot drift away from the level.
//!
//! Coconuts use the authored fruit art (the 12×13 `kokos` bake,
//! same pixels as the thrown `pocisk_kokos`). The three tools carry
//! generated placeholder pixel art (`icon_rgba`) — the icon *shape*
//! is the contract here, the texture is a one-line swap when the
//! original groups are cooked.

use std::collections::BTreeMap;

/// What can be collected. Tools are unique; coconuts stack. The
/// declaration order is the HUD order (tools first, fruit last).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum ItemKind {
    InsectNet,
    Pickaxe,
    Stick,
    Coconut,
}

impl ItemKind {
    pub fn label(self) -> &'static str {
        match self {
            ItemKind::InsectNet => "insect net",
            ItemKind::Pickaxe => "pickaxe",
            ItemKind::Stick => "stick",
            ItemKind::Coconut => "coconut",
        }
    }
}

/// One collectible lying on the map; `(x, y)` is its foot point, on
/// the ground surface itself.
pub struct WorldItem {
    pub kind: ItemKind,
    pub x: f32,
    pub y: f32,
    taken: bool,
}

impl WorldItem {
    fn new(kind: ItemKind, x: f32, y: f32) -> Self {
        Self { kind, x, y, taken: false }
    }

    pub fn taken(&self) -> bool {
        self.taken
    }

    /// Body-vs-item overlap: the lion's box (feet at `(x, y)`, body
    /// 56 up) against the item's ~32-tall spot plus a small reach
    /// halo — walking past it or brushing it mid-jump collects,
    /// passing fully below or leaping well above does not.
    fn touches(&self, lion_x: f32, lion_y: f32) -> bool {
        lion_x > self.x - 22.0
            && lion_x < self.x + 22.0
            && lion_y > self.y - 34.0
            && lion_y - 56.0 < self.y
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

/// What the lion carries. Tools are held once; coconuts count.
#[derive(Default)]
pub struct Inventory {
    counts: BTreeMap<ItemKind, u32>,
}

impl Inventory {
    pub fn add(&mut self, kind: ItemKind) -> u32 {
        let n = self.counts.entry(kind).or_insert(0);
        // Tools never stack; fruit does.
        *n = (*n + 1).min(if kind == ItemKind::Coconut { u32::MAX } else { 1 });
        *n
    }

    pub fn count(&self, kind: ItemKind) -> u32 {
        self.counts.get(&kind).copied().unwrap_or(0)
    }
}

/// The collectibles of a level, at their spots. Only ZARIA.01 has
/// curated placements for now; every other level offers none rather
/// than guessing.
pub fn level_items(level_name: &str) -> Vec<WorldItem> {
    if !level_name.eq_ignore_ascii_case("ZARIA.01") {
        return Vec::new();
    }
    // Every y is the authored ground line at that x — do not "fix"
    // one without the placement test, which checks them all.
    vec![
        // The opening walk.
        WorldItem::new(ItemKind::Stick, 300.0, 683.0),
        // Reward for the authored shore → rock-terrace hop.
        WorldItem::new(ItemKind::InsectNet, 810.0, 552.0),
        // The high terrace above the KAMIEN rocks — the pickaxe's
        // own job is those rocks, so they share a ledge.
        WorldItem::new(ItemKind::Pickaxe, 1470.0, 231.0),
        // Under the palms the fruit falls from, and one on the far
        // lake stone so the crossing pays off too.
        WorldItem::new(ItemKind::Coconut, 835.0, 550.0),
        WorldItem::new(ItemKind::Coconut, 945.0, 508.0),
        WorldItem::new(ItemKind::Coconut, 1050.0, 506.0),
        WorldItem::new(ItemKind::Coconut, 1020.0, 330.0),
        WorldItem::new(ItemKind::Coconut, 1360.0, 659.0),
    ]
}

/// Placeholder icon art for a tool: RGBA, top-down rows. `None` for
/// the coconut — it has real authored art, never a placeholder.
pub fn icon_rgba(kind: ItemKind) -> Option<(u32, u32, Vec<u8>)> {
    let art: &[&str] = match kind {
        ItemKind::InsectNet => &NET_ART,
        ItemKind::Pickaxe => &PICKAXE_ART,
        ItemKind::Stick => &STICK_ART,
        ItemKind::Coconut => return None,
    };
    let h = art.len() as u32;
    let w = art[0].chars().count() as u32;
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for row in art {
        for c in row.chars() {
            rgba.extend_from_slice(&pixel(c));
        }
    }
    Some((w, h, rgba))
}

fn pixel(c: char) -> [u8; 4] {
    match c {
        'r' => [200, 70, 60, 255],   // net hoop
        'm' => [235, 235, 215, 255], // net mesh
        'd' => [70, 75, 90, 255],    // dark steel
        'D' => [170, 175, 190, 255], // steel
        'h' => [110, 70, 35, 255],   // dark wood
        'H' => [185, 130, 70, 255],  // wood
        'b' => [120, 80, 40, 255],   // stick bark
        'g' => [70, 150, 60, 255],   // leaf
        _ => [0, 0, 0, 0],           // transparent
    }
}

const NET_ART: [&str; 16] = [
    "................",
    ".....rrrrrr.....",
    "....r.....r.....",
    "...r.m.m.m.r....",
    "...r.mmmmm.r....",
    "...r.m.m.m.r....",
    "...r.mmmmm.r....",
    "...r.m.m.m.r....",
    "....r.....r.....",
    ".....rr.rrr.....",
    "........hh......",
    ".......hh.......",
    "......hh........",
    ".....hh.........",
    "....hh..........",
    "................",
];

const PICKAXE_ART: [&str; 16] = [
    "................",
    "..dd........dd..",
    ".dd.dddddddd.dd.",
    ".dDDDDDDDDDDDDd.",
    "..dDDDDhhDDDDd..",
    ".......hHh......",
    ".......hHh......",
    ".......hHh......",
    ".......hHh......",
    ".......hHh......",
    ".......hHh......",
    ".......hHh......",
    "......hHh.......",
    "......hHh.......",
    ".....hhh........",
    "................",
];

const STICK_ART: [&str; 16] = [
    "................",
    ".............bb.",
    "............bbb.",
    "..........bbb...",
    "....g...bbb.....",
    "...ggg.bbb......",
    "....g..bbb......",
    ".......bbb......",
    "......bbb.......",
    ".....bbb........",
    "....bbb.........",
    "...bbb..........",
    "..bbb...........",
    ".bbb............",
    "bbb.............",
    "................",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::Terrain;
    use std::path::Path;

    /// The curated placements are only honest while they stand on the
    /// REAL level ground — check every one against the cooked
    /// polylines, and insist the promised set exists.
    #[test]
    fn curated_zaria_items_stand_on_the_authored_ground() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron"))
            .expect("cooked ZARIA.01 manifest (test needs it)");
        let m: ll_cook::manifest::Manifest =
            ron::from_str(&text).expect("parse manifest.ron");
        let terrain = Terrain::from_polylines(&m.ground.polylines, m.level.world_size.h as f32);

        let items = level_items(&m.level.name);
        for kind in [ItemKind::Stick, ItemKind::InsectNet, ItemKind::Pickaxe] {
            assert_eq!(
                items.iter().filter(|i| i.kind == kind).count(),
                1,
                "exactly one {}",
                kind.label()
            );
        }
        assert!(
            items.iter().filter(|i| i.kind == ItemKind::Coconut).count() >= 4,
            "the palms should offer real fruit"
        );

        for it in &items {
            assert!(it.x > 0.0 && it.x < m.level.world_size.w as f32);
            let (_, y) = terrain.support(it.x, it.y, 2.0).unwrap_or_else(|| {
                panic!(
                    "{} at ({},{}) floats — no authored ground line at x={}",
                    it.kind.label(),
                    it.x,
                    it.y,
                    it.x
                )
            });
            assert!(
                (y - it.y).abs() <= 2.0,
                "{} at ({},{}) drifts off the surface at y={y}",
                it.kind.label(),
                it.x,
                it.y
            );
        }
    }

    #[test]
    fn other_levels_are_empty_for_now() {
        assert!(level_items("ENA2").is_empty());
    }

    #[test]
    fn walking_or_jumping_into_an_item_collects_it_once() {
        let mut it = WorldItem::new(ItemKind::Coconut, 100.0, 200.0);
        // Walking past on the same surface.
        assert!(it.collect(118.0, 200.0));
        assert!(!it.collect(100.0, 200.0), "never picked twice");
        // Brushing it mid-jump just above the shelf works…
        let mut it = WorldItem::new(ItemKind::Coconut, 100.0, 200.0);
        assert!(it.collect(100.0, 170.0));
        // …but leaping well over it, passing fully below it, or
        // wide of it never does.
        let mut it = WorldItem::new(ItemKind::Coconut, 100.0, 200.0);
        assert!(!it.collect(100.0, 150.0));
        assert!(!it.collect(100.0, 270.0));
        assert!(!it.collect(130.0, 200.0));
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

    #[test]
    fn tool_icons_are_real_pixels_and_coconut_has_none() {
        for kind in [ItemKind::InsectNet, ItemKind::Pickaxe, ItemKind::Stick] {
            let (w, h, rgba) = icon_rgba(kind).unwrap();
            assert_eq!((w, h), (16, 16));
            assert_eq!(rgba.len(), (w * h * 4) as usize);
            let solid = rgba.chunks_exact(4).filter(|p| p[3] > 0).count();
            assert!(solid > 40, "{} icon is almost empty", kind.label());
        }
        assert!(icon_rgba(ItemKind::Coconut).is_none(), "it has real art");
    }
}
