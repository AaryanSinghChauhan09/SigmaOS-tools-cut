//! Trim segment + session model.

use crate::timecode::TimeCode;
use crate::OmacutError;

/// A single trim segment (start → end).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrimSegment {
    /// Start timecode.
    pub start: TimeCode,
    /// End timecode.
    pub end: TimeCode,
}

impl TrimSegment {
    /// Duration in seconds.
    pub fn duration(&self) -> f64 {
        self.end.as_secs() - self.start.as_secs()
    }

    /// Whether segment is valid (end > start).
    pub fn is_valid(&self) -> bool {
        self.duration() > 0.0
    }

    /// Validate, erroring on bad ranges.
    pub fn validate(&self) -> Result<(), OmacutError> {
        if !self.is_valid() {
            return Err(OmacutError::InvalidSegment(format!(
                "end {} before start {}",
                self.end.to_hms(),
                self.start.to_hms()
            )));
        }
        Ok(())
    }
}

/// A trim session: input file + keep/cut segments.
#[derive(Debug, Clone)]
pub struct TrimSession {
    /// Input file path.
    pub input: String,
    /// Output file path.
    pub output: String,
    /// Keep segments (what to keep in output).
    pub keep: Vec<TrimSegment>,
}

impl TrimSession {
    /// Total kept duration.
    pub fn kept_duration(&self) -> f64 {
        self.keep.iter().map(|s| s.duration()).sum()
    }

    /// Validate all segments.
    pub fn validate(&self) -> Result<(), OmacutError> {
        if self.keep.is_empty() {
            return Err(OmacutError::InvalidSegment("no keep segments".into()));
        }
        for s in &self.keep {
            s.validate()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_segment_duration() {
        let s = TrimSegment {
            start: TimeCode {
                hours: 0,
                minutes: 0,
                seconds: 10,
                millis: 0,
            },
            end: TimeCode {
                hours: 0,
                minutes: 0,
                seconds: 30,
                millis: 500,
            },
        };
        assert!((s.duration() - 20.5).abs() < 0.001);
        assert!(s.is_valid());
    }

    #[test]
    fn test_invalid_segment() {
        let s = TrimSegment {
            start: TimeCode {
                hours: 0,
                minutes: 1,
                seconds: 0,
                millis: 0,
            },
            end: TimeCode {
                hours: 0,
                minutes: 0,
                seconds: 30,
                millis: 0,
            },
        };
        assert!(s.validate().is_err());
    }
}
