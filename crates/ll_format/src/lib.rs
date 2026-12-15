//! Parsers for the Lew Leon (Longsoft, 1996) original game assets.
//!
//! Pure, allocation-light parsing over already-loaded bytes: no filesystem,
//! no GPU, no rendering. Each module covers one container or codec; the
//! module docs record the byte-level grammar that was verified against the
//! shipped files (see `tests/zaria.rs`, which runs against the real
//! `data/` assets).
//!
//! Design notes (this is an original implementation, not a port):
//! - Every parser returns `Result` with precise, byte-offset-carrying errors
//!   ([`FormatError`]) so tooling can log-and-skip bad records instead of
//!   failing the whole load.
//! - Parsers never mutate their input and never read out of bounds.
//! - Numeric oddities in the original data are surfaced, never silently
//!   repaired; engine-side tuning belongs to the cooker/game, not here.

pub mod blk;
pub mod byte;
pub mod des;
pub mod is;
pub mod llrs;
pub mod manifest;
pub mod mnu;
pub mod modmusic;
pub mod mov;
pub mod pal;
pub mod pcm;
pub mod pcx;
pub mod plt;
pub mod seq;
pub mod suf;
pub mod wav;

mod error;

pub use error::{FormatError, Result};
