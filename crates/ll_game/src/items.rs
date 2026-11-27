//! Collectibles: the items a level offers on its map, the inventory,
//! and the corner HUD that shows what the lion carries.
//!
//! Coconuts are AUTHORED objects: ZARIA.01 places 16 `POCISK`
//! elements with the `pocisk_kokos` sheet — the red fruit hanging on
//! the big tree and the palms, exactly what the reference
//! playthrough shows the lion picking up and throwing
//! (`reference/video/zax37/ZARIA.01.mkv`), with the corner slot
//! counting them. They already draw as placed objects; collecting
//! one only hides the placement and counts it (`authored_fruit`).
//! Do NOT invent loose ground coconuts — the reference and the user
//! both reject them ("big coconuts appear on the level what
//! shouldn't appear").
//!
//! The tools are the open half: the original placed them as separate
//! object groups (the GRABOBJ family — `KIJ`, `KILOF`, `SIATKA` — a
//! DES section `ll_cook` does not parse yet), so their placements
//! here are engine-side data, laid ON the authored ground polylines
//! so the level's own routes lead past them: the stick on the
//! opening walk, the insect net as the reward for the authored
//! terrace hop, the pickaxe on the high terrace beside the `KAMIEN`
//! rocks it is meant for. A placement test checks them against the
//! real ground so the data cannot drift away from the level. The
//! tools carry generated placeholder pixel art (`icon_rgba`) — the
//! icon *shape* is the contract here, the texture is a one-line
//! swap when the original groups are cooked.
//!
//! The HUD replicates the original interface's item slot (bottom
//! right of the reference frames): a red-bordered cyan panel that
//! counts coconuts in chunky red digits beside the fruit icon, and
//! shows collected tool icons. The original's bottom-left lion face
//! and life count come from `BELKA*.DES` HUD art the cook does not
//! read yet — that half waits for it.

use std::collections::BTreeMap;

use ll_cook::manifest::PlacedObject;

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
/// the ground surface itself. Authored objects carry the manifest
/// index in `src_index` so collecting can hide the placement.
pub struct WorldItem {
    pub kind: ItemKind,
    pub x: f32,
    pub y: f32,
    pub src_index: Option<usize>,
    taken: bool,
}

impl WorldItem {
    fn new(kind: ItemKind, x: f32, y: f32) -> Self {
        Self { kind, x, y, src_index: None, taken: false }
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

/// The engine-placed tools of a level. Only ZARIA.01 has curated
/// placements for now; every other level offers none rather than
/// guessing. (Coconuts are NOT here — they are authored, see
/// `authored_fruit`.)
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
    ]
}

/// The authored fruit of a level: every `POCISK` placement drawing
/// from the `pocisk_kokos` sheet is a pickable coconut (hanging on
/// the tree and palms — that is how the original shows them). The
/// foot point is derived from the drawn frame box, and the manifest
/// index is kept so a collected fruit stops drawing.
pub fn authored_fruit(objects: &[PlacedObject]) -> Vec<WorldItem> {
    // `pocisk_kokos` is one 12x13 frame anchored top-left at pos,
    // so the fruit occupies (pos.x, pos.y)..(pos.x+12, pos.y+13).
    let (fruit_w, fruit_h) = (12.0f32, 13.0f32);
    objects
        .iter()
        .enumerate()
        .filter(|(_, o)| {
            o.kind.eq_ignore_ascii_case("POCISK")
                && o.anims.iter().any(|a| a.sheet == "pocisk_kokos")
        })
        .map(|(i, o)| {
            let mut it = WorldItem::new(
                ItemKind::Coconut,
                o.pos.x as f32 + fruit_w / 2.0,
                o.pos.y as f32 + fruit_h,
            );
            it.src_index = Some(i);
            it
        })
        .collect()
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
    Some(render_art(art))
}

fn render_art(art: &[&str]) -> (u32, u32, Vec<u8>) {
    let h = art.len() as u32;
    let w = art[0].chars().count() as u32;
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for row in art {
        for c in row.chars() {
            rgba.extend_from_slice(&pixel(c));
        }
    }
    (w, h, rgba)
}

/// The original's corner slot: dark-red border, bright cyan panel
/// (the fruit-count panel in the reference frames, ~0x62-B2-D6
/// interior with a maroon frame). Drawn scaled, so any window size
/// keeps the same look.
pub fn slot_rgba() -> (u32, u32, Vec<u8>) {
    const S: usize = 32;
    let mut rgba = vec![0u8; S * S * 4];
    for y in 0..S {
        for x in 0..S {
            let c = if x < 2 || y < 2 || x >= S - 2 || y >= S - 2 {
                [120, 25, 25, 255] // dark red frame
            } else if x < 3 || y < 3 || x >= S - 3 || y >= S - 3 {
                [70, 12, 12, 255] // inner frame shade
            } else {
                [98, 178, 214, 255] // cyan panel
            };
            let i = (y * S + x) * 4;
            rgba[i..i + 4].copy_from_slice(&c);
        }
    }
    (S as u32, S as u32, rgba)
}

/// Chunky red count digits (the original shows "03" for three
/// fruit): a strip of ten 5x7 glyphs, 0-9 left to right, drawn
/// through the shared palette ('#' = digit red).
pub fn digits_rgba() -> (u32, u32, Vec<u8>) {
    let rows: Vec<String> = (0..7)
        .map(|r| (0..10).flat_map(|d| DIGITS[d][r].chars()).collect())
        .collect();
    let art: Vec<&str> = rows.iter().map(String::as_str).collect();
    render_art(&art)
}

const DIGITS: [[&str; 7]; 10] = [
    [".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###."], // 0
    ["..#..", "..#..", "..#..", "..#..", "..#..", "..#..", ".###."], // 1
    [".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####"], // 2
    [".###.", "....#", "...#.", "..##.", "...#.", "#...#", ".###."], // 3
    ["#..#.", "#..#.", "#..#.", "#####", "...#.", "...#.", "...#."], // 4
    ["#####", "#....", "####.", "....#", "....#", "#...#", ".###."], // 5
    [".###.", "#...#", "#....", "####.", "#...#", "#...#", ".###."], // 6
    ["#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#..."], // 7
    [".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###."], // 8
    [".###.", "#...#", "#...#", ".####", "....#", "....#", ".###."], // 9
];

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
        '#' => [215, 25, 15, 255],   // digit red (count glyphs)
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

    /// The curated tool placements are only honest while they stand
    /// on the REAL level ground — check every one against the cooked
    /// polylines — and the coconuts must be the AUTHORED fruit, not
    /// invented ground spots (the user's "big coconuts appear on the
    /// level what shouldn't appear").
    #[test]
    fn curated_zaria_items_stand_on_the_authored_ground() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron"))
            .expect("cooked ZARIA.01 manifest (test needs it)");
        let m: ll_cook::manifest::Manifest =
            ron::from_str(&text).expect("parse manifest.ron");
        let terrain = Terrain::from_polylines(&m.ground.polylines, m.level.world_size.h as f32);

        let items = level_items(&m.level.name);
        assert!(
            items.iter().all(|i| i.kind != ItemKind::Coconut),
            "coconuts are authored objects, never invented spots"
        );
        for kind in [ItemKind::Stick, ItemKind::InsectNet, ItemKind::Pickaxe] {
            assert_eq!(
                items.iter().filter(|i| i.kind == kind).count(),
                1,
                "exactly one {}",
                kind.label()
            );
        }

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

    /// The level's own fruit is the collection: ZARIA.01 places the
    /// `pocisk_kokos` fruit on tree and palms; every one of them
    /// must become a pickable, and nothing else may.
    #[test]
    fn the_authored_fruit_is_the_coconut_collection() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).unwrap();
        let m: ll_cook::manifest::Manifest = ron::from_str(&text).unwrap();

        let fruit = authored_fruit(&m.objects);
        let authored = m
            .objects
            .iter()
            .filter(|o| {
                o.kind.eq_ignore_ascii_case("POCISK")
                    && o.anims.iter().any(|a| a.sheet == "pocisk_kokos")
            })
            .count();
        assert!(authored >= 10, "the map hangs real fruit");
        assert_eq!(fruit.len(), authored);
        for f in &fruit {
            assert_eq!(f.kind, ItemKind::Coconut);
            let i = f.src_index.expect("fruit tracks its placement");
            assert!(matches!(m.objects[i].kind.as_str(), "POCISK"));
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

    #[test]
    fn hud_slot_panel_and_digits_render() {
        let (w, h, rgba) = slot_rgba();
        assert_eq!((w, h), (32, 32));
        assert_eq!(&rgba[0..4], &[120, 25, 25, 255], "red frame corner");
        let mid = ((16 * 32) + 16) * 4;
        assert_eq!(&rgba[mid..mid + 4], &[98, 178, 214, 255], "cyan panel");

        let (w, h, rgba) = digits_rgba();
        assert_eq!((w, h), (50, 7), "ten 5x7 glyphs");
        for d in 0..10u32 {
            let red = (0..5)
                .flat_map(|x| (0..7).map(move |y| ((y * 50 + d * 5 + x) * 4) as usize))
                .filter(|i| rgba[*i] > 150)
                .count();
            assert!(red >= 8, "digit {d} is only {red} px — unreadable");
        }
    }
}
