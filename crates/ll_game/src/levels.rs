//! The game's level catalog (docs/archive/REFACTOR-PLAN.md P4): WHICH levels
//! exist, where each bundle lives, and which one a run loads when the command
//! names none. Until this, `zaria-01` was a string in `Args` — the one level
//! stood in for the definition of the game, and a level select (P6) can only be
//! honest over a list: implemented means listed here.
//!
//! The file is `assets_cooked/levels.ron`, beside the bundles it
//! indexes; the relative path is the same spelling the old baked-in
//! `--assets` default had, so the README's recipes — run from the
//! workspace root — are unchanged.

use std::path::{Path, PathBuf};

use serde::Deserialize;

/// One level a run can be told to load. The refusal holds at every
/// level of the file (`serde-deny-unknown-fields`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    /// The name `--level` and a future menu pick by: the bundle
    /// directory's own name, lowercase — the slug is the directory.
    pub slug: String,
    /// The level's name as the original wrote it (`ZARIA.01`): what
    /// `ll-cook --level` takes, and what a menu shows.
    pub name: String,
    /// The cooked bundle directory, relative to the working directory
    /// — the same spelling `--assets` takes.
    pub path: PathBuf,
}

/// The whole catalog. Unknown names are refused at the boundary
/// (`serde-deny-unknown-fields`); nothing half-read runs.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    /// The level a run starts when the command names none — the
    /// default, moved out of `Args` and into data (P4).
    pub default: String,
    pub levels: Vec<Level>,
}

impl Catalog {
    /// The shipped catalog, beside the bundles it indexes.
    pub const FILE: &'static str = "assets_cooked/levels.ron";

    pub fn load() -> Result<Self, String> {
        let text = std::fs::read_to_string(Self::FILE)
            .map_err(|e| format!("{}: {e}", Self::FILE))?;
        ron::from_str(&text).map_err(|e| format!("{}: {}", Self::FILE, e))
    }

    pub fn find(&self, slug: &str) -> Option<&Level> {
        self.levels.iter().find(|l| l.slug == slug)
    }
}

/// The next level after the one a run is standing on: the catalog's
/// order IS the level order (the authored `.NN` suffixes read as
/// stage numbers, ROADMAP v0.3), so the next level is the entry
/// after the one whose bundle is running. `None` when the catalog
/// has none after it — which is what makes "finishing a level
/// starts the next … else returns to the menu" answerable from
/// data: with only ZARIA.01 registered, a finished level returns
/// to the menu, because there is no next to start (ROADMAP:
/// "Skipped until the menu and ZARIA.02 exist"). A run on a raw
/// `--assets` bundle is not in the list and so has no next either.
pub fn next<'a>(catalog: &'a Catalog, current: &Path) -> Option<&'a Level> {
    let at = catalog.levels.iter().position(|l| l.path == current)?;
    catalog.levels.get(at + 1)
}

/// Which bundle a run loads: an explicit `--assets` path — a raw
/// bundle, registered or not, the harness's door — else the
/// `--level` slug, else the catalog's own default. A named slug the
/// catalog doesn't have is refused with what IS known, not run as a
/// guess (`api-parse-dont-validate`).
pub fn bundle(args: &crate::config::Args, catalog: &Catalog) -> Result<PathBuf, String> {
    if let Some(path) = &args.assets {
        return Ok(path.clone());
    }
    let slug = match &args.level {
        Some(s) => s.clone(),
        None => catalog.default.clone(),
    };
    catalog.find(&slug).map(|l| l.path.clone()).ok_or_else(|| {
        let known: Vec<&str> = catalog.levels.iter().map(|l| l.slug.as_str()).collect();
        format!("no level '{slug}' — the catalog knows: {}", known.join(", "))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Args;
    use clap::Parser;

    fn catalog() -> Catalog {
        ron::from_str(
            r#"Catalog(
                default: "zaria-01",
                levels: [
                    Level(slug: "zaria-01", name: "ZARIA.01", path: "assets_cooked/zaria-01"),
                ],
            )"#,
        )
        .expect("the catalog shape parses")
    }

    /// The shipped catalog IS valid and IS the tree it indexes: it
    /// parses, its default names a level it lists, and for EVERY entry
    /// the bundle is where it says — relative to the workspace root the
    /// README runs from — its slug is that bundle directory's own name,
    /// its path follows the `assets_cooked/<slug>` convention the file's
    /// header states, its `name` is the name the cooked bundle writes
    /// into its own `manifest.ron` (the cook writes it from `--level`),
    /// and no slug is listed twice. `slug`, `name` and `path` state the
    /// same fact three ways, and adding a level is one hand-edited entry
    /// (AGENTS.md): without this test the wrongness of an entry answers
    /// as a game bug, not as a data bug.
    #[test]
    fn the_shipped_catalog_names_what_exists() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = std::fs::read_to_string(root.join(Catalog::FILE))
            .expect("the shipped catalog is in the tree");
        let catalog: Catalog = ron::from_str(&text).expect("it parses");
        assert!(!catalog.levels.is_empty(), "the game lists its levels");
        let dflt = catalog
            .find(&catalog.default)
            .expect("the default is one of the listed levels");
        assert!(root.join(&dflt.path).join("manifest.ron").is_file(), "the listed bundle is there");
        let mut listed: Vec<&str> = Vec::new();
        for level in &catalog.levels {
            assert!(
                !listed.contains(&level.slug.as_str()),
                "a slug is listed once: {level:?} repeats one of {listed:?}"
            );
            listed.push(&level.slug);
            // The slug IS the bundle directory's name, and the path is
            // that directory under `assets_cooked/` — the convention the
            // file's own header states, in these words: "`slug` is this
            // directory's name, what `--level` picks by".
            assert_eq!(
                level.path.file_name().and_then(|name| name.to_str()),
                Some(level.slug.as_str()),
                "{}: the slug is the bundle directory's own name",
                level.slug
            );
            assert_eq!(
                level.path,
                PathBuf::from("assets_cooked").join(&level.slug),
                "{}: a bundle sits at `assets_cooked/<slug>`",
                level.slug
            );
            // The bundle's own manifest is the entry's other half: the
            // cook wrote the level's name there, so a catalog that
            // disagrees with it is the one that is wrong.
            let manifest = root.join(&level.path).join("manifest.ron");
            let text = std::fs::read_to_string(&manifest)
                .unwrap_or_else(|e| panic!("{}: its bundle's manifest reads: {e}", level.slug));
            let manifest: ll_cook::manifest::Manifest = ron::from_str(&text)
                .unwrap_or_else(|e| panic!("{}: its bundle's manifest parses: {e}", level.slug));
            assert_eq!(
                manifest.level.name, level.name,
                "{}: the catalog's name is the name the cooked bundle carries",
                level.slug
            );
        }
    }

    /// The asks in order: `--assets` raw, `--level` by slug, silence
    /// through the catalog's default — and an unlisted slug refused
    /// with the names that ARE known.
    #[test]
    fn a_level_is_asked_for_by_path_or_by_slug() {
        let cat = catalog();
        let raw = Args::parse_from(["ll-game", "--assets", "/tmp/some-bundle"]);
        assert_eq!(bundle(&raw, &cat).unwrap(), PathBuf::from("/tmp/some-bundle"));
        let by_slug = Args::parse_from(["ll-game", "--level", "zaria-01"]);
        assert_eq!(
            bundle(&by_slug, &cat).unwrap(),
            PathBuf::from("assets_cooked/zaria-01")
        );
        let quiet = Args::parse_from(["ll-game"]);
        assert_eq!(
            bundle(&quiet, &cat).unwrap(),
            PathBuf::from("assets_cooked/zaria-01"),
            "the default is the catalog's, not `Args`'"
        );
        let unknown = Args::parse_from(["ll-game", "--level", "zaria-02"]);
        let err = bundle(&unknown, &cat).unwrap_err();
        assert!(err.contains("zaria-02") && err.contains("zaria-01"), "refused, naming what exists: {err}");
    }

    /// The next level is the order of the file: second after
    /// first, none after last, none for a bundle that is not
    /// listed (the raw `--assets` door).
    #[test]
    fn the_next_level_is_the_catalogs_order() {
        let mut cat = catalog();
        assert!(next(&cat, Path::new("assets_cooked/zaria-01")).is_none(), "one level: no next");
        cat.levels.push(Level {
            slug: "zaria-02".into(),
            name: "ZARIA.02".into(),
            path: "assets_cooked/zaria-02".into(),
        });
        assert_eq!(
            next(&cat, Path::new("assets_cooked/zaria-01")).map(|l| l.slug.as_str()),
            Some("zaria-02"),
            "the entry after the running one"
        );
        assert!(next(&cat, Path::new("assets_cooked/zaria-02")).is_none(), "last has no next");
        assert!(next(&cat, Path::new("/tmp/raw-bundle")).is_none(), "a raw bundle is not in the order");
    }

    /// The boundary refuses at every level of the file: a name the
    /// catalog doesn't have, and a name one of its ENTRIES doesn't
    /// have — nothing half-read runs.
    #[test]
    fn a_typo_anywhere_in_the_catalog_is_refused() {
        assert!(ron::from_str::<Catalog>(r#"Catalog(defaults: "zaria-01", levels: [])"#).is_err());
        assert!(ron::from_str::<Catalog>(
            r#"Catalog(default: "zaria-01", levels: [Level(slug: "s", name: "N", pathe: "x")])"#
        )
        .is_err());
    }
}
