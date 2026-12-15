---
name: legacy-asset-decoding
description: >
  Workflow for parsing, cooking, and integrating original 1996 Lew Leon binary and text assets
  (LLRS, DES, MOV, SEQ, PCM, PCX, IS, MOD) while preserving manifest schema discipline and
  panic-free parsing in ll_format and ll_cook.
---

# Decoding & Integrating Legacy 1996 Assets

## Crate Boundaries

- **`crates/ll_format/`** owns all pure byte/text parsers (`llrs`, `des`, `mov`, `seq`, `pcm`, `pcx`, `pal`, `plt`, `is`, `modmusic`, `mnu`, `blk`, `suf`) AND the cooked manifest schema (`crates/ll_format/src/manifest.rs`).
- **`crates/ll_cook/`** owns offline cooking (`ll-cook`) into `assets_cooked/<slug>/`. `ll_game` must never depend on `ll_cook` at runtime.
- **`crates/ll_game/src/assets.rs` and `films.rs`** own runtime asset decoding, single-pass PNG caching, and `FilmPlayer` buffer reuse.

## Strict Format & Safety Rules

1. **Zero panics on untrusted or truncated bytes:** Every parser returns typed `thiserror` `Result` errors. Never use `.unwrap()`, `.expect()`, or unchecked slice indexing in `ll_format` or `ll_cook`.
2. **Manifest versioning:** Any addition to `crates/ll_format/src/manifest.rs` must bump `FORMAT_VERSION` and carry `#[serde(default)]` where backward-compatible defaults apply.
3. **Asset decoding lifecycle:** Decode PNGs once per level load via `assets::decode_png` (do not re-read PNGs per subsystem) and drop CPU-only bitmaps (like `weapon_pictures`) once metadata extraction finishes.
4. **Original assets & fixtures:** Never commit proprietary CD containers (`data/` is gitignored). Record SHA-256 hashes in `docs/provenance.md` and extract slices via `ll-cook extract --slice`.
5. **Cook cleanliness:** Every fallback in `ll_cook` must log at `warn`; a clean cook emits zero warnings.

## Verification

1. Run `cargo test-fast` (`ll_format` unit & fixture suite).
2. Run `cargo lint` to verify panic-free and clippy-clean code.
3. Verify `ll_cook` non-CD tests (`cargo test -p ll_cook --lib`).
