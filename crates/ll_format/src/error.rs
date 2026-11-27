use thiserror::Error;

pub type Result<T, E = FormatError> = std::result::Result<T, E>;

/// Errors produced by every parser in this crate.
#[derive(Debug, Error)]
pub enum FormatError {
    #[error("not an llrs container: bad magic {0:?}")]
    BadMagic([u8; 4]),
    #[error("unsupported container version {0} (expected 1)")]
    UnsupportedVersion(u32),
    #[error("truncated input: wanted {want} bytes at offset {at}, have {have}")]
    Truncated { want: usize, at: usize, have: usize },
    #[error("{what} at offset {at}: {reason}")]
    Malformed { what: &'static str, at: usize, reason: String },
    #[error("{what} at offset {at}: out of range ({value})")]
    OutOfRange { what: &'static str, at: usize, value: i64 },
    #[error("record {name:?} not found in {container}")]
    NotFound { container: String, name: String },
    #[error("text line {line}: {reason}")]
    Text { line: usize, reason: String },
}
