//! Integration tests for sigmaos-tools-sigmaos-tools-cut.

use sigmaos_tools_cut::{
    build_ffmpeg_args, build_reencode_args, parse_timecode, EncodeMode, TimeCode, TrimSegment,
    TrimSession,
};

fn session() -> TrimSession {
    TrimSession {
        input: "in.mkv".into(),
        output: "out.mp4".into(),
        keep: vec![TrimSegment {
            start: parse_timecode("00:01:00").unwrap(),
            end: parse_timecode("00:02:30.500").unwrap(),
        }],
    }
}

#[test]
fn test_copy_command() {
    let cmd = build_ffmpeg_args(&session(), EncodeMode::Copy).unwrap();
    assert_eq!(cmd.args[1], "-ss");
    assert!(cmd.args.contains(&"copy".to_string()));
}

#[test]
fn test_reencode_command() {
    let cmd = build_reencode_args(&session()).unwrap();
    assert!(cmd.args.contains(&"libx264".to_string()));
}

#[test]
fn test_timecode_roundtrip() {
    for s in ["0", "90", "1:30", "01:02:03.500"] {
        let t = parse_timecode(s).unwrap();
        assert!(t.as_secs() >= 0.0);
    }
    let t = TimeCode::from_secs(3661.5);
    assert_eq!(t.to_ffmpeg(), "01:01:01.500");
}

#[test]
fn test_bad_segments() {
    let mut s = session();
    s.keep[0].end = TimeCode::zero();
    assert!(build_ffmpeg_args(&s, EncodeMode::Copy).is_err());
}
