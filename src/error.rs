//! Error types for the omacut component.

/// Errors in timecode parsing or trim planning.
#[derive(Debug, thiserror::Error)]
pub enum OmacutError {
    /// Invalid timecode format.
    #[error("invalid timecode: {0}")]
    InvalidTimecode(String),

    /// Invalid trim segment (end before start, negative duration).
    #[error("invalid segment: {0}")]
    InvalidSegment(String),

    /// I/O error probing media.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
