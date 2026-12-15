//! Asset cooker: reads legacy Lew Leon formats and writes PNG + RON manifests.
//!
//! One convention carries the accept harness (`scripts/accept.sh`):
//! every degraded fallback here — a record the level names that the
//! trees do not hold — logs at `warn`. A clean cook is a cook with no
//! warn lines; that is the roadmap's "cook clean (no unknown-record
//! fallbacks)" (`docs/roadmap/v0.3-0.9.md`), and the harness depends
//! on it holding.
//!
//! The binary (`ll-cook`) is the CLI surface; the pieces here (`cook`,
//! `manifest`) are reusable — `manifest` types are consumed verbatim by
//! `ll_game` at load time, so they must round-trip through RON.

pub mod bake_laws;
pub mod cli;
pub mod cook;
pub mod extract;
pub mod interface_colour;
pub use ll_format::manifest;
pub mod objects;
pub mod pictures;
pub mod pipeline;
pub mod screens;
pub mod screens_def;
pub mod sha256;
pub mod unplaced;
