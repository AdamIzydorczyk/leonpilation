//! The game's level catalog (docs/archive/REFACTOR-PLAN.md P4): WHICH levels
//! exist, where each bundle lives, and which one a run loads when the command
//! names none. Until this, `zaria-01` was a string in `Args` — the one level
//! stood in for the definition of the game, and a level select (P6) can only be
//! honest over a list: implemented means listed here.
//!
//! The file is `config/catalog.ron`, an authored file in the authored
//! tree — never in `assets_cooked/`, which is generated and holds only
//! what the cook writes (the catalog-box, docs/roadmap/v0.3-0.9.md,
//! 2026-12-06). A level entry IS its slug: `path` and display `name`
//! are filled at load from the convention and the bundle's own
//! `manifest.ron` (`Catalog::resolve`), written in the file only as
//! overrides. The schema is pinned to this crate: the catalog carries
//! no `format_version` of its own, because nothing outside this crate
//! reads it (docs/asset-pipeline.md). The entries' relative paths
//! carry the same spelling the old baked-in `--assets` default had, so
//! the README's recipes — run from the workspace root — are unchanged.

use std::path::{Path, PathBuf};

use serde::Deserialize;

/// One level a run can be told to load. A level entry IS its slug:
/// `path` is the convention — the bundle under `assets_cooked/`
/// named by the slug — and the display `name` is what that bundle's
/// own `manifest.ron` calls the level, and `load` fills both in
/// (`resolve`). They stay readable fields and stay allowed in the
/// file only as `#[serde(default)]` overrides, for a staged tree
/// that puts a bundle off the convention; the shipped catalog writes
/// slugs and nothing else (the same decision's second half,
/// docs/roadmap/v0.3-0.9.md, 2026-12-06). The refusal holds at every
/// level of the file (`serde-deny-unknown-fields`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    /// The name `--level` and a future menu pick by: the bundle
    /// directory's own name, lowercase — the slug is the directory,
    /// and the entry is the slug.
    pub slug: String,
    /// The level's name as the original wrote it (`ZARIA.01`): what
    /// `ll-cook --level` takes, and what a menu shows. Unwritten in
    /// the file: it is read from the bundle's own `manifest.ron` at
    /// load, and an entry that writes it is an override.
    #[serde(default)]
    pub name: String,
    /// The cooked bundle directory, relative to the working directory
    /// — the same spelling `--assets` takes. Unwritten in the file:
    /// it is the `assets_cooked/<slug>` convention at load, and an
    /// entry that writes it is an override.
    #[serde(default)]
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
    /// The shipped catalog: authored, in `config/`, indexing the bundles.
    /// The entries name slugs; `resolve` fills in the rest.
    pub const FILE: &'static str = "config/catalog.ron";

    pub fn load() -> Result<Self, String> {
        let text = std::fs::read_to_string(Self::FILE).map_err(|cause| format!("{}: {cause}", Self::FILE))?;
        let mut catalog: Self = ron::from_str(&text).map_err(|cause| format!("{}: {}", Self::FILE, cause))?;
        catalog.resolve(std::path::Path::new(""))?;
        Ok(catalog)
    }

    /// A level entry IS its slug: fill in what a slug-only entry does
    /// not write. `path` becomes the `assets_cooked/<slug>` convention
    /// the catalog's header states; `name` becomes the name the
    /// bundle's OWN `manifest.ron` carries — the cook wrote it there
    /// from `--level`, so the catalog cannot quietly disagree with the
    /// bundle it indexes (the box's safety was already shipped as
    /// `the_shipped_catalog_names_what_exists`; this moves the
    /// agreement from three hand-typed fields to one). An entry that
    /// writes a `name` or `path` keeps it — an explicit override is
    /// for a staged tree that stands off the convention, and it is
    /// still read by the tests, never trusted silently. A bundle that
    /// cannot answer for itself is refused here, out loud, at the
    /// boundary: nothing half-read runs.
    pub fn resolve(&mut self, root: &std::path::Path) -> Result<(), String> {
        for level in &mut self.levels {
            if level.path.as_os_str().is_empty() {
                level.path = PathBuf::from("assets_cooked").join(&level.slug);
            }
            if level.name.is_empty() {
                let manifest = root.join(&level.path).join("manifest.ron");
                let text = std::fs::read_to_string(&manifest)
                    .map_err(|cause| format!("{}: {}: {cause}", level.slug, manifest.display()))?;
                let manifest: ll_format::manifest::Manifest = ron::from_str(&text)
                    .map_err(|cause| format!("{}: {}: {}", level.slug, manifest.display(), cause))?;
                level.name = manifest.level.name;
            }
        }
        Ok(())
    }

    pub fn find(&self, slug: &str) -> Option<&Level> {
        self.levels.iter().find(|level| level.slug == slug)
    }
}

/// The next level after the one a run is standing on: the catalog's
/// order IS the level order (the authored `.NN` suffixes read as
/// stage numbers, `docs/roadmap/v0.3-0.9.md`), so the next level is
/// the entry after the one whose SLUG the run carries. A slug, not
/// a path: a
/// bundle has one identity however the command spelled its directory,
/// and comparing path strings — what this did until 2026-12-02 — made
/// `--assets ./assets_cooked/zaria-01` read as a level the catalog had
/// never heard of. `None` when the catalog has none after it — which is
/// what makes "finishing a level starts the next … else returns to the
/// menu" answerable from data: with only ZARIA.01 registered, a
/// finished level returns to the menu, because there is no next to start
/// (the roadmap, `docs/roadmap/v0.2.md`: "Skipped until the menu
/// and ZARIA.02 exist"). A run on a raw `--assets` bundle the
/// catalog does not list carries no slug and so has no next either.
pub fn next<'a>(catalog: &'a Catalog, current: &str) -> Option<&'a Level> {
    let at = catalog.levels.iter().position(|level| level.slug == current)?;
    catalog.levels.get(at + 1)
}

/// The level a launch resolved to: the bundle to open, spelled exactly
/// as the command or the catalog spelled it, and the identity of the
/// level it stands on. The bundle says what to load; the slug says
/// WHICH level that is, and the level chain follows the identity
/// (`next`), never the spelling of the path.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    pub path: PathBuf,
    /// The slug when the catalog lists that bundle; `None` for a raw
    /// bundle it does not list — such a run has no place in the order.
    pub slug: Option<String>,
}

/// The listed level a bundle directory IS, by the one convention the
/// catalog states in its own header and
/// `the_shipped_catalog_names_what_exists` pins: the slug is the
/// bundle directory's name. So any spelling of the same directory —
/// `./assets_cooked/…`, a doubled slash, an absolute path, a symlink
/// into it — is the same level and has the same next. A directory the
/// catalog does not list is a raw bundle: it answers nothing here.
pub fn slug_of<'a>(catalog: &'a Catalog, bundle: &Path) -> Option<&'a str> {
    let name = bundle.file_name().and_then(|name| name.to_str())?;
    catalog.levels.iter().find(|level| level.slug == name).map(|level| level.slug.as_str())
}

/// Which bundle a run loads and which level it stands on: an explicit
/// `--assets` path — a raw bundle, registered or not, the harness's
/// door — else the `--level` slug, else the catalog's own default. A
/// named slug the catalog doesn't have is refused with what IS known,
/// not run as a guess (`api-parse-dont-validate`).
pub fn bundle(args: &crate::config::Args, catalog: &Catalog) -> Result<Resolved, String> {
    if let Some(path) = &args.assets {
        return Ok(Resolved { path: path.clone(), slug: slug_of(catalog, path).map(str::to_owned) });
    }
    let slug = match &args.level {
        Some(requested) => requested.clone(),
        None => catalog.default.clone(),
    };
    catalog.find(&slug).map(|level| Resolved { path: level.path.clone(), slug: Some(level.slug.clone()) }).ok_or_else(
        || {
            let known: Vec<&str> = catalog.levels.iter().map(|level| level.slug.as_str()).collect();
            format!("no level '{slug}' — the catalog knows: {}", known.join(", "))
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Args;
    use clap::Parser;

    fn catalog() -> Catalog {
        // The override form: name and path written. What a shipped
        // slug-only entry resolves to is pinned by
        // `a_level_entry_is_its_slug`; the helpers below (ask-by-slug,
        // the chain) read a resolved catalog without touching disk.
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
    /// header states, its name is the name the cooked bundle writes
    /// into its own `manifest.ron` (the cook writes it from `--level`),
    /// and no slug is listed twice. Since 2026-12-06 the shipped
    /// entries write ONLY slugs (docs/roadmap/v0.3-0.9.md, the same
    /// decision's second half), so this test first pins that — one
    /// fact per line, no hand-typed copies to drift — and then
    /// resolves, so every check below weighs the derived answer, the
    /// same one the game plays. Without it the wrongness of an entry
    /// answers as a game bug, not as a data bug.
    #[test]
    fn the_shipped_catalog_names_what_exists() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = std::fs::read_to_string(root.join(Catalog::FILE)).expect("the shipped catalog is in the tree");
        let mut catalog: Catalog = ron::from_str(&text).expect("it parses");
        assert!(!catalog.levels.is_empty(), "the game lists its levels");
        for level in &catalog.levels {
            assert!(
                level.name.is_empty() && level.path.as_os_str().is_empty(),
                "{}: a shipped entry IS its slug — name and path are derived, never typed",
                level.slug
            );
        }
        catalog.resolve(&root).expect("every entry resolves from its slug and its bundle");
        let default = catalog.find(&catalog.default).expect("the default is one of the listed levels");
        assert!(root.join(&default.path).join("manifest.ron").is_file(), "the listed bundle is there");
        let mut listed: Vec<&str> = Vec::new();
        for level in &catalog.levels {
            assert!(
                !listed.contains(&level.slug.as_str()),
                "a slug is listed once: {level:?} repeats one of {listed:?}"
            );
            listed.push(&level.slug);
            // The slug IS the bundle directory's name, and the path is
            // that directory under `assets_cooked/` — the convention the
            // file's own header states, in these words: "`slug` is the
            // bundle directory's name under `assets_cooked/`, what the
            // game's `--level` picks by".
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
                .unwrap_or_else(|cause| panic!("{}: its bundle's manifest reads: {cause}", level.slug));
            let manifest: ll_format::manifest::Manifest = ron::from_str(&text)
                .unwrap_or_else(|cause| panic!("{}: its bundle's manifest parses: {cause}", level.slug));
            assert_eq!(
                manifest.level.name, level.name,
                "{}: the catalog's name is the name the cooked bundle carries",
                level.slug
            );
        }
    }

    /// The order of the file IS the order of the game — `next` walks
    /// it, the menu draws it — and the order the levels were authored
    /// in is written in their own names: `WORLD.NN`, the `.NN` read as
    /// the stage number (the reading `next` documents,
    /// `docs/roadmap/v0.3-0.9.md`:
    /// "the authored `.NN` suffixes read as stage numbers 01–12"). One
    /// entry makes any order look right; at twelve a reordered line is
    /// an unreviewed change to which level follows which, so the
    /// reading itself is pinned here and shown to refuse the two ways
    /// an order goes wrong. What it does NOT decide is which world
    /// follows which, or whether a stage number is skipped — a level
    /// that is not registered yet is not listed, and the sequence of
    /// worlds is the data's to answer.
    #[test]
    fn the_catalogs_order_is_the_authored_order() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = std::fs::read_to_string(root.join(Catalog::FILE)).expect("the shipped catalog is in the tree");
        let mut catalog: Catalog = ron::from_str(&text).expect("it parses");
        // The order reading is a reading of NAMES, and the shipped file
        // no longer writes them: resolve first, exactly as `load` does,
        // so the reading weighs the names the game itself sees.
        catalog.resolve(&root).expect("every entry resolves from its slug and its bundle");
        authored_order(&catalog.levels).expect("the shipped catalog runs in the authored order");

        // The same reading, shown to answer: a world split down the
        // file, numbers out of their order, and a name that carries no
        // number at all are each refused; a gap is not, because an
        // unregistered level is simply not one of the listed ones.
        assert!(
            authored_order(&listed(&["ZARIA.01", "RAN.01", "ZARIA.02"])).is_err(),
            "one world's levels stand together, in their own order"
        );
        assert!(authored_order(&listed(&["ZARIA.02", "ZARIA.01"])).is_err(), "inside a world the stage numbers rise");
        assert!(authored_order(&listed(&["ZARIA.1"])).is_err(), "the number is two digits, as the original wrote it");
        assert!(authored_order(&listed(&["ZARIA"])).is_err(), "an authored name carries its number");
        assert!(
            authored_order(&listed(&["ZARIA.01", "ZARIA.03", "RAN.01"])).is_ok(),
            "a gap only says a level is not registered yet"
        );

        /// Entries for the reading alone: what it reads is the name.
        fn listed(names: &[&str]) -> Vec<Level> {
            names
                .iter()
                .map(|name| Level {
                    slug: name.to_lowercase().replace('.', "-"),
                    name: (*name).to_string(),
                    path: PathBuf::from("assets_cooked"),
                })
                .collect()
        }

        /// The authored reading of a list: every name is `WORLD.NN`,
        /// one world's levels stand together, and inside a world the
        /// numbers rise. `Err` names the entry that breaks it.
        fn authored_order(levels: &[Level]) -> Result<(), String> {
            let mut worlds: Vec<&str> = Vec::new();
            let mut group: Option<(&str, u32)> = None;
            for level in levels {
                let Some((world, digits)) = level.name.rsplit_once('.') else {
                    return Err(format!(
                        "{}: an authored name is `WORLD.NN` — its number is what the chain reads",
                        level.slug
                    ));
                };
                let number: u32 = digits
                    .parse()
                    .map_err(|cause| format!("{}: `{digits}` is no stage number: {cause}", level.slug))?;
                if digits.len() != 2 {
                    return Err(format!("{}: the stage number is two digits, as the original wrote it", level.slug));
                }
                match group {
                    Some((same, last)) if same == world => {
                        if number <= last {
                            return Err(format!(
                                "{}: {world}.{number} comes after {world}.{last} in the authored \
                                 order, and the file's order IS that order",
                                level.slug
                            ));
                        }
                    }
                    // A new world starts a group — and a group is listed
                    // once, so one world's levels are never split down
                    // the file.
                    _ => {
                        if worlds.contains(&world) {
                            return Err(format!(
                                "{}: {world} is listed twice — one world's levels stand together",
                                level.slug
                            ));
                        }
                        worlds.push(world);
                    }
                }
                group = Some((world, number));
            }
            Ok(())
        }
    }

    /// The asks in order: `--assets` raw, `--level` by slug, silence
    /// through the catalog's default — and an unlisted slug refused
    /// with the names that ARE known. The bundle is the answer as it
    /// was spelled; the level it stands on travels with it.
    #[test]
    fn a_level_is_asked_for_by_path_or_by_slug() {
        let catalog = catalog();
        let raw = Args::parse_from(["ll-game", "--assets", "/tmp/some-bundle"]);
        let resolved = bundle(&raw, &catalog).unwrap();
        assert_eq!(resolved.path, PathBuf::from("/tmp/some-bundle"));
        assert_eq!(resolved.slug, None, "a bundle the catalog does not list is no level of this game");
        let by_slug = Args::parse_from(["ll-game", "--level", "zaria-01"]);
        assert_eq!(
            bundle(&by_slug, &catalog).unwrap(),
            Resolved { path: PathBuf::from("assets_cooked/zaria-01"), slug: Some("zaria-01".into()) },
            "the ask by slug is the entry: its bundle AND its identity"
        );
        let quiet = Args::parse_from(["ll-game"]);
        assert_eq!(
            bundle(&quiet, &catalog).unwrap().path,
            PathBuf::from("assets_cooked/zaria-01"),
            "the default is the catalog's, not `Args`'"
        );
        // A slug the file does not name: `zaria-03` stands in for it —
        // `zaria-02` was this example until the level was accepted and
        // joined the file (2026-12-03).
        let unknown = Args::parse_from(["ll-game", "--level", "zaria-03"]);
        let err = bundle(&unknown, &catalog).unwrap_err();
        assert!(err.contains("zaria-03") && err.contains("zaria-01"), "refused, naming what exists: {err}");
    }

    /// A level entry IS its slug (the same decision's second half,
    /// docs/roadmap/v0.3-0.9.md, 2026-12-06): an entry that writes
    /// only a slug resolves to the convention bundle and takes its
    /// name from that bundle's own `manifest.ron` — and a slug whose
    /// bundle cannot answer for itself is refused at the boundary,
    /// naming the slug and the file. The engine learns nothing new
    /// about the level either way: the derivation is the same
    /// agreement `the_shipped_catalog_names_what_exists` already
    /// checked, now stated once instead of hand-typed three ways.
    #[test]
    fn a_level_entry_is_its_slug() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut catalog: Catalog = ron::from_str(
            r#"Catalog(
                default: "zaria-01",
                levels: [Level(slug: "zaria-01")],
            )"#,
        )
        .expect("a slug-only entry parses");
        catalog.resolve(&root).expect("the entry resolves from its slug and the shipped bundle");
        let level = catalog.find("zaria-01").expect("the entry is there");
        assert_eq!(level.path, PathBuf::from("assets_cooked/zaria-01"), "the path is the convention");
        assert_eq!(level.name, "ZARIA.01", "the name is the word the bundle's own manifest carries");
        let mut broken: Catalog =
            ron::from_str(r#"Catalog(default: "no-such-level", levels: [Level(slug: "no-such-level")])"#)
                .expect("one more shape parses");
        let err = broken.resolve(&root).unwrap_err();
        assert!(
            err.contains("no-such-level") && err.contains("manifest.ron"),
            "a silent bundle is refused by name: {err}"
        );
    }

    /// The chain answers the LEVEL, not the spelling of its path: the
    /// same bundle written `./assets_cooked/zaria-01`, with a doubled
    /// slash, with a trailing one, or absolute, is the same level and
    /// has the same next. What this pins: `next` used to compare
    /// `l.path == args.bundle()`, so any other spelling answered "no
    /// next level" — a data bug wearing a game-flow bug's clothes
    /// (fixed 2026-12-02).
    #[test]
    fn the_chain_follows_the_slug_not_the_spelling_of_the_path() {
        let mut catalog = catalog();
        catalog.levels.push(Level {
            slug: "zaria-02".into(),
            name: "ZARIA.02".into(),
            path: "assets_cooked/zaria-02".into(),
        });
        for spelling in [
            "./assets_cooked/zaria-01",
            "assets_cooked//zaria-01",
            "assets_cooked/zaria-01/",
            // An absolute path in a tree this repository does not have,
            // spelled on purpose — refs-check: named exception
            "/home/player/another-tree/assets_cooked/zaria-01",
        ] {
            let args = Args::parse_from(["ll-game", "--assets", spelling]);
            let here = bundle(&args, &catalog).expect("a raw bundle always loads");
            assert_eq!(here.path, PathBuf::from(spelling), "the bundle opens exactly as the command spelled it");
            assert_eq!(here.slug.as_deref(), Some("zaria-01"), "{spelling} stands on the level its directory names");
            assert_eq!(
                next(&catalog, here.slug.as_deref().expect("a listed bundle has an identity"))
                    .map(|level| level.slug.as_str()),
                Some("zaria-02"),
                "and the chain answers the same for every spelling of it"
            );
        }
    }

    /// The next level is the order of the file: second after
    /// first, none after last, none for a slug the file does not
    /// name, and no identity at all for a bundle it does not list
    /// (the raw `--assets` door).
    #[test]
    fn the_next_level_is_the_catalogs_order() {
        let mut catalog = catalog();
        assert!(next(&catalog, "zaria-01").is_none(), "one level: no next");
        catalog.levels.push(Level {
            slug: "zaria-02".into(),
            name: "ZARIA.02".into(),
            path: "assets_cooked/zaria-02".into(),
        });
        assert_eq!(
            next(&catalog, "zaria-01").map(|level| level.slug.as_str()),
            Some("zaria-02"),
            "the entry after the running one"
        );
        assert!(next(&catalog, "zaria-02").is_none(), "last has no next");
        assert!(next(&catalog, "zaria-03").is_none(), "a slug the file does not name has no next");
        assert!(slug_of(&catalog, Path::new("/tmp/raw-bundle")).is_none(), "a raw bundle is not in the order at all");
    }

    /// The boundary refuses at every level of the file: a name the
    /// catalog doesn't have, and a name one of its ENTRIES doesn't
    /// have — nothing half-read runs.
    #[test]
    fn a_typo_anywhere_in_the_catalog_is_refused() {
        assert!(ron::from_str::<Catalog>(r#"Catalog(defaults: "zaria-01", levels: [])"#).is_err());
        assert!(
            ron::from_str::<Catalog>(
                r#"Catalog(default: "zaria-01", levels: [Level(slug: "s", name: "N", pathe: "x")])"#
            )
            .is_err()
        );
    }
}
