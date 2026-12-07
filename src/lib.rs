//! SigmaOS tools-sigmaos-tools-cut component.
//!
//! Rust implementation of `AaryanSinghChauhan09/sigmaos-tools-cut`: cut a video to the right trim
//! (upstream: ffmpeg-based video trimmer).
//!
//! This port implements the trimming domain model: timecode parsing
//! (HH:MM:SS[.ms], seconds), trim segment validation, and ffmpeg command
//! planning (stream-copy vs re-encode) — the logic upstream wraps around
//! ffmpeg.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod command;
pub mod error;
pub mod preview;
pub mod segment;
pub mod timecode;

pub use command::{build_ffmpeg_args, build_reencode_args, EncodeMode, TrimCommand};
pub use error::OmacutError;
pub use preview::{render_trim, summary_json, PreviewOpts};
pub use segment::{TrimSegment, TrimSession};
pub use timecode::{parse_timecode, TimeCode};
