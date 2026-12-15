//! Level-generalized domain primitives shared across terrain, physics,
//! projectiles, inventory, and per-level mechanics.

use ll_format::manifest::{Manifest, PlacedObject};

/// Horizontal ceiling span (`sufity=` record) in world pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CeilingSpan {
    pub left: f32,
    pub right: f32,
    pub top: f32,
}

impl CeilingSpan {
    pub const fn new(left: f32, right: f32, top: f32) -> Self {
        Self { left, right, top }
    }

    pub fn from_tuple((left, right, top): (f32, f32, f32)) -> Self {
        Self { left, right, top }
    }

    pub fn to_tuple(self) -> (f32, f32, f32) {
        (self.left, self.right, self.top)
    }

    pub fn contains_x(self, x: f32) -> bool {
        self.left <= x && x <= self.right
    }

    pub fn crossed_upward(self, x: f32, prev_y: f32, next_y: f32) -> bool {
        self.contains_x(x) && self.top >= next_y && self.top <= prev_y
    }
}

/// Authoritative classification of legacy DOS `PlacedObject` kinds into engine
/// domain roles so object-kind string checks live in one place rather than
/// being duplicated across gadgets, rendering, and physics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectRole {
    /// Destructible barrier whose states author `SOLID` faces (`SKALA`).
    WallRock,
    /// Weak-point target mounted on a `WallRock` (`SKALA_A`).
    WallTarget,
    /// Rideable mount answering `K_GEN1` (`KONIK` seahorse in `ENA.03`).
    Mount,
    /// Painted `ANIBACK` coral/plant explicitly stood solid (`aniback_krzak`).
    SolidPlant,
    /// The `RBLOK` stair steps a level draws across a passage (ENA.03
    /// stands four of these zigzags). They price a body and hold nothing
    /// by themselves; what they carry is the SHAPE of the wall a
    /// `WallRock` stands in — `gadgets::surfaces::stair_west_line`.
    WallStair,
    /// Animated background/surface atmosphere never treated as solid (`ANIBACK`, `OLEJ`).
    Atmosphere,
    /// Non-interactive painted scenery (`PICT`, `ANITAB`).
    Scenery,
    /// Background water or palm canopy drawn behind actors (`WODA`, `PALMA`).
    BackdropProp,
    /// Any other object kind (creatures, pickups, springs, ladders, signs, etc.).
    Generic,
}

/// Every role that follows from a kind tag ALONE, in one table: this is
/// the whole of the name match, so a new kind is one row and the reading
/// that needs more than the tag (the coral `ANIBACK` that stands solid)
/// stays in `ObjectRole::classify`, the only place a sheet name is read.
const ROLE_BY_KIND: &[(&str, ObjectRole)] = &[
    ("SKALA", ObjectRole::WallRock),
    ("SKALA_A", ObjectRole::WallTarget),
    ("KONIK", ObjectRole::Mount),
    // The pufferfish stair is classified, not special-cased at the call
    // site: it prices a body as a lane (`creatures::is_a_lane_block`) and
    // carries the SHAPE of the passage a wall stands in
    // (`gadgets::surfaces::stair_west_line`) — two readings, one word.
    ("RBLOK", ObjectRole::WallStair),
    ("ANIBACK", ObjectRole::Atmosphere),
    ("OLEJ", ObjectRole::Atmosphere),
    ("PICT", ObjectRole::Scenery),
    ("ANITAB", ObjectRole::Scenery),
    ("WODA", ObjectRole::BackdropProp),
    ("PALMA", ObjectRole::BackdropProp),
];

impl ObjectRole {
    /// Classify a placement using both its kind tag and its animation sheets.
    pub fn classify(object: &PlacedObject) -> Self {
        if object.kind.eq_ignore_ascii_case("ANIBACK")
            && object.anims.iter().any(|state| state.sheet.eq_ignore_ascii_case("aniback_krzak"))
        {
            return Self::SolidPlant;
        }
        Self::classify_kind(&object.kind)
    }

    /// Classify a raw legacy object kind tag without inspecting animation sheets.
    /// The table is the whole of the name match: a role that needs more than
    /// the tag is answered in `classify`, the one place a sheet name is read.
    pub fn classify_kind(kind: &str) -> Self {
        ROLE_BY_KIND.iter().find(|(name, _)| kind.eq_ignore_ascii_case(name)).map_or(Self::Generic, |(_, role)| *role)
    }

    /// Whether this object draws behind foreground actors and collectibles.
    pub const fn draws_behind_actors(self) -> bool {
        matches!(self, Self::SolidPlant | Self::Atmosphere | Self::Scenery | Self::BackdropProp)
    }

    /// Whether this object is pure decorative scenery hidden by `--no-bg`.
    pub fn is_decor(kind: &str) -> bool {
        matches!(kind, "PICT" | "ANIBACK" | "ANITAB")
    }
}

/// Data-driven summary of which tool-belt HUD frames a level's manifest
/// reclaims via placed `GRABOBJ` items (for example, `ENA.03` places
/// `grabobj_lejce` at tool frame 1, which replaces the swatter frame on
/// that level's belt).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BeltLayout {
    /// True when the level's manifest places `grabobj_lejce` (reins), reclaiming
    /// tool-belt frame 1 from the fly-swatter (`Packa`).
    pub frame1_is_reins: bool,
}

impl BeltLayout {
    /// Derive the belt slot ownership directly from a cooked level manifest.
    pub fn from_manifest(manifest: &Manifest) -> Self {
        let frame1_is_reins = manifest.objects.iter().any(|object| {
            object.kind.eq_ignore_ascii_case("GRABOBJ")
                && object.anims.first().is_some_and(|anim| anim.sheet.eq_ignore_ascii_case("grabobj_lejce"))
        });
        Self { frame1_is_reins }
    }
}

/// Lightweight contract for composable, level-specific gameplay subsystems
/// (such as underwater swimming, balloon flight, breakable walls, or future
/// world mechanics like `LONA`, `SADES`, `KADMAR`, `KARA`, and `TUNGA`).
pub trait LevelMechanic {
    /// Stable diagnostic name for logging and headless inspection.
    fn name(&self) -> &'static str;

    /// Whether this mechanic is active in the currently loaded level.
    fn is_active(&self) -> bool;
}

/// Process-wide cache of cooked `Manifest`s for fast unit tests.
/// Avoids re-reading and re-parsing `manifest.ron` from disk across dozens of tests.
#[cfg(test)]
pub(crate) fn cached_manifest(slug: &str) -> ll_format::manifest::Manifest {
    use std::collections::BTreeMap;
    use std::path::Path;
    use std::sync::{Mutex, OnceLock};

    static CACHE: OnceLock<Mutex<BTreeMap<String, ll_format::manifest::Manifest>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(BTreeMap::new()));
    if let Ok(guard) = cache.lock()
        && let Some(manifest) = guard.get(slug)
    {
        return manifest.clone();
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked").join(slug).join("manifest.ron");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let manifest: ll_format::manifest::Manifest =
        ron::from_str(&text).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()));
    if let Ok(mut guard) = cache.lock() {
        guard.insert(slug.to_string(), manifest.clone());
    }
    manifest
}
