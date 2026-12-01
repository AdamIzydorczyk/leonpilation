//! Asset cooker: reads legacy Lew Leon formats and writes PNG + RON manifests.
//!
//! The binary (`ll-cook`) is the CLI surface; the pieces here (`cook`,
//! `manifest`) are reusable — `manifest` types are consumed verbatim by
//! `ll_game` at load time, so they must round-trip through RON.

pub mod bake_laws;
pub mod cli;
pub mod cook;
pub mod manifest;
pub mod objects;
pub mod pipeline;
