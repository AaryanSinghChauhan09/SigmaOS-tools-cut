//! Trim preview — render keep/cut segments on a timeline.

use crate::segment::TrimSession;

/// Preview options.
#[derive(Debug, Clone)]
pub struct PreviewOpts {
    /// Timeline width in chars.
    pub width: usize,
    /// Total media duration (seconds).
    pub total_secs: f64,
}

impl Default for PreviewOpts {
    fn default() -> Self {
        Self {
            width: 60,
            total_secs: 60.0,
        }
    }
}

/// Render the trim session as ASCII: kept regions solid, cut regions dim.
pub fn render_trim(session: &TrimSession, opts: &PreviewOpts) -> Vec<String> {
    let mut cells = vec![' '; opts.width];
    // Mark cut regions (everything not in keep segments).
    for (i, c) in cells.iter_mut().enumerate() {
        let t = (i as f64 / opts.width as f64) * opts.total_secs;
        let kept = session
            .keep
            .iter()
            .any(|s| t >= s.start.as_secs() && t < s.end.as_secs());
        *c = if kept { '█' } else { '░' };
    }
    let mut lines = vec![cells.iter().collect::<String>()];
    // Segment labels.
    for seg in &session.keep {
        lines.push(format!(
            "keep {} → {} ({:.1}s)",
            seg.start.to_hms(),
            seg.end.to_hms(),
            seg.duration()
        ));
    }
    lines.push(format!(
        "kept {:.1}s / {:.1}s total",
        session.kept_duration(),
        opts.total_secs
    ));
    lines
}

/// JSON summary of the session.
pub fn summary_json(session: &TrimSession) -> String {
    let segs: Vec<String> = session
        .keep
        .iter()
        .map(|s| {
            format!(
                "{{\"start\":{},\"end\":{},\"duration\":{:.3}}}",
                s.start.as_secs(),
                s.end.as_secs(),
                s.duration()
            )
        })
        .collect();
    format!(
        "{{\"input\":\"{}\",\"output\":\"{}\",\"keep\":[{}],\"kept_secs\":{:.3}}}",
        session.input,
        session.output,
        segs.join(","),
        session.kept_duration()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment::TrimSegment;
    use crate::timecode::parse_timecode;

    #[test]
    fn test_render() {
        let s = TrimSession {
            input: "in.mp4".into(),
            output: "out.mp4".into(),
            keep: vec![TrimSegment {
                start: parse_timecode("00:00:10").unwrap(),
                end: parse_timecode("00:00:20").unwrap(),
            }],
        };
        let lines = render_trim(
            &s,
            &PreviewOpts {
                width: 60,
                total_secs: 60.0,
            },
        );
        assert!(lines[0].contains('█'));
        assert!(lines[0].contains('░'));
        assert!(lines.iter().any(|l| l.contains("keep")));
    }

    #[test]
    fn test_summary() {
        let s = TrimSession {
            input: "a".into(),
            output: "b".into(),
            keep: vec![TrimSegment {
                start: parse_timecode("0").unwrap(),
                end: parse_timecode("10").unwrap(),
            }],
        };
        let j = summary_json(&s);
        assert!(j.contains("\"kept_secs\":10.000"));
    }
}
