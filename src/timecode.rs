//! Timecode parsing — `HH:MM:SS[.mmm]` and bare seconds.

use crate::OmacutError;

/// A point in time within a media file.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct TimeCode {
    /// Hours.
    pub hours: u32,
    /// Minutes.
    pub minutes: u32,
    /// Seconds.
    pub seconds: u32,
    /// Milliseconds.
    pub millis: u32,
}

impl TimeCode {
    /// Zero timecode.
    pub fn zero() -> Self {
        Self {
            hours: 0,
            minutes: 0,
            seconds: 0,
            millis: 0,
        }
    }

    /// Total seconds as f64.
    pub fn as_secs(&self) -> f64 {
        self.hours as f64 * 3600.0
            + self.minutes as f64 * 60.0
            + self.seconds as f64
            + self.millis as f64 / 1000.0
    }

    /// From total seconds.
    pub fn from_secs(secs: f64) -> Self {
        let total_ms = (secs * 1000.0).round() as u64;
        let h = total_ms / 3_600_000;
        let m = (total_ms % 3_600_000) / 60_000;
        let s = (total_ms % 60_000) / 1000;
        let ms = total_ms % 1000;
        Self {
            hours: h as u32,
            minutes: m as u32,
            seconds: s as u32,
            millis: ms as u32,
        }
    }

    /// Format as `HH:MM:SS.mmm` (ffmpeg `-ss` format).
    pub fn to_ffmpeg(&self) -> String {
        format!(
            "{:02}:{:02}:{:02}.{:03}",
            self.hours, self.minutes, self.seconds, self.millis
        )
    }

    /// Format as `HH:MM:SS` (no millis).
    pub fn to_hms(&self) -> String {
        format!("{:02}:{:02}:{:02}", self.hours, self.minutes, self.seconds)
    }
}

/// Parse `HH:MM:SS[.mmm]` or bare seconds (`12.5`, `90`).
pub fn parse_timecode(s: &str) -> Result<TimeCode, OmacutError> {
    let s = s.trim();
    if s.is_empty() {
        return Err(OmacutError::InvalidTimecode("empty".into()));
    }
    // Bare seconds (with optional .fraction).
    if !s.contains(':') {
        let secs: f64 = s
            .parse()
            .map_err(|_| OmacutError::InvalidTimecode(s.into()))?;
        if secs < 0.0 {
            return Err(OmacutError::InvalidTimecode("negative".into()));
        }
        return Ok(TimeCode::from_secs(secs));
    }
    let parts: Vec<&str> = s.split(':').collect();
    if !(2..=3).contains(&parts.len()) {
        return Err(OmacutError::InvalidTimecode(s.into()));
    }
    let hours = if parts.len() == 3 {
        parts[0]
            .parse::<u32>()
            .map_err(|_| OmacutError::InvalidTimecode(s.into()))?
    } else {
        0
    };
    let min_idx = if parts.len() == 3 { 1 } else { 0 };
    let minutes = parts[min_idx]
        .parse::<u32>()
        .map_err(|_| OmacutError::InvalidTimecode(s.into()))?;
    let sec_part = parts[min_idx + 1];
    let (secs_str, ms_str) = match sec_part.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (sec_part, None),
    };
    let seconds = secs_str
        .parse::<u32>()
        .map_err(|_| OmacutError::InvalidTimecode(s.into()))?;
    let millis = ms_str
        .map(|m| {
            // Pad/truncate to 3 digits.
            let mut m = m.to_string();
            while m.len() < 3 {
                m.push('0');
            }
            m.truncate(3);
            m.parse::<u32>().unwrap_or(0)
        })
        .unwrap_or(0);
    if minutes >= 60 || seconds >= 60 {
        return Err(OmacutError::InvalidTimecode(format!(
            "{s}: minutes/seconds out of range"
        )));
    }
    Ok(TimeCode {
        hours,
        minutes,
        seconds,
        millis,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hms() {
        let t = parse_timecode("01:30:45").unwrap();
        assert_eq!(t.hours, 1);
        assert_eq!(t.minutes, 30);
        assert_eq!(t.seconds, 45);
        assert!((t.as_secs() - 5445.0).abs() < 0.001);
    }

    #[test]
    fn test_parse_mmss() {
        let t = parse_timecode("05:30").unwrap();
        assert_eq!(t.minutes, 5);
        assert_eq!(t.seconds, 30);
    }

    #[test]
    fn test_parse_seconds() {
        let t = parse_timecode("12.5").unwrap();
        assert_eq!(t.seconds, 12);
        assert_eq!(t.millis, 500);
        let t = parse_timecode("90").unwrap();
        assert_eq!(t.minutes, 1);
        assert_eq!(t.seconds, 30);
    }

    #[test]
    fn test_ffmpeg_format() {
        let t = TimeCode {
            hours: 1,
            minutes: 2,
            seconds: 3,
            millis: 400,
        };
        assert_eq!(t.to_ffmpeg(), "01:02:03.400");
    }

    #[test]
    fn test_invalid() {
        assert!(parse_timecode("aa:bb").is_err());
        assert!(parse_timecode("1:99:00").is_err()); // minutes out of range? 99 minutes → err
        assert!(parse_timecode("").is_err());
    }
}
