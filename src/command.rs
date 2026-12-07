//! ffmpeg command planning.

use crate::segment::TrimSession;
use crate::OmacutError;

/// Encode mode for trimming.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeMode {
    /// Stream copy (`-c copy`) — fast, keyframe-aligned cuts only.
    Copy,
    /// Re-encode for frame-accurate cuts.
    Reencode,
}

/// A planned ffmpeg invocation.
#[derive(Debug, Clone)]
pub struct TrimCommand {
    /// Full argv (program name excluded).
    pub args: Vec<String>,
    /// Human-readable summary.
    pub summary: String,
}

/// Build ffmpeg args for a single-segment trim.
///
/// `ffmpeg -ss <start> -to <end> -i input -c copy output` for stream copy;
/// re-encode adds codec args. Multi-segment uses concat filter (not
/// implemented here — callers split into multiple commands).
pub fn build_ffmpeg_args(
    session: &TrimSession,
    mode: EncodeMode,
) -> Result<TrimCommand, OmacutError> {
    session.validate()?;
    if session.keep.len() != 1 {
        return Err(OmacutError::InvalidSegment(format!(
            "expected 1 keep segment, got {}",
            session.keep.len()
        )));
    }
    let seg = session.keep[0];
    let mut args = vec![
        "-y".into(),
        "-ss".into(),
        seg.start.to_ffmpeg(),
        "-to".into(),
        seg.end.to_ffmpeg(),
        "-i".into(),
        session.input.clone(),
    ];
    match mode {
        EncodeMode::Copy => {
            args.push("-c".into());
            args.push("copy".into());
        }
        EncodeMode::Reencode => {
            args.push("-c:v".into());
            args.push("libx264".into());
            args.push("-preset".into());
            args.push("medium".into());
            args.push("-crf".into());
            args.push("18".into());
            args.push("-c:a".into());
            args.push("aac".into());
        }
    }
    args.push(session.output.clone());
    let summary = format!(
        "ffmpeg -ss {} -to {} -i {} -c {} {}",
        seg.start.to_hms(),
        seg.end.to_hms(),
        session.input,
        if mode == EncodeMode::Copy {
            "copy"
        } else {
            "libx264/aac"
        },
        session.output
    );
    Ok(TrimCommand { args, summary })
}

/// Build args for frame-accurate re-encode (input seeking after -i).
pub fn build_reencode_args(session: &TrimSession) -> Result<TrimCommand, OmacutError> {
    session.validate()?;
    if session.keep.len() != 1 {
        return Err(OmacutError::InvalidSegment(
            "expected 1 keep segment".into(),
        ));
    }
    let seg = session.keep[0];
    // Accurate seek: -i first, then -ss/-to as output options.
    let mut args = vec![
        "-y".into(),
        "-i".into(),
        session.input.clone(),
        "-ss".into(),
        seg.start.to_ffmpeg(),
        "-to".into(),
        seg.end.to_ffmpeg(),
        "-c:v".into(),
        "libx264".into(),
        "-crf".into(),
        "18".into(),
        "-c:a".into(),
        "aac".into(),
        session.output.clone(),
    ];
    let summary = format!(
        "ffmpeg -i {} -ss {} -to {} (accurate re-encode) → {}",
        session.input,
        seg.start.to_ffmpeg(),
        seg.end.to_ffmpeg(),
        session.output
    );
    Ok(TrimCommand {
        args: std::mem::take(&mut args),
        summary,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timecode::TimeCode;

    fn session() -> TrimSession {
        TrimSession {
            input: "in.mp4".into(),
            output: "out.mp4".into(),
            keep: vec![crate::segment::TrimSegment {
                start: TimeCode::from_secs(10.0),
                end: TimeCode::from_secs(30.0),
            }],
        }
    }

    #[test]
    fn test_copy_args() {
        let cmd = build_ffmpeg_args(&session(), EncodeMode::Copy).unwrap();
        assert!(cmd.args.contains(&"-c".to_string()));
        assert!(cmd.args.contains(&"copy".to_string()));
        assert!(cmd.args.contains(&"00:00:10.000".to_string()));
        assert!(cmd.args.contains(&"out.mp4".to_string()));
    }

    #[test]
    fn test_reencode_args() {
        let cmd = build_reencode_args(&session()).unwrap();
        assert!(cmd.args.contains(&"libx264".to_string()));
        assert!(cmd.args.windows(2).any(|w| w == ["-ss", "00:00:10.000"]));
    }

    #[test]
    fn test_multi_segment_rejected() {
        let mut s = session();
        s.keep.push(s.keep[0]);
        assert!(build_ffmpeg_args(&s, EncodeMode::Copy).is_err());
    }
}
