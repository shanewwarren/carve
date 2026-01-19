// Silence detection with silencedetect

/// Represents an interval of silence in an audio/video file
///
/// A silence interval is defined by start and end timestamps in seconds.
/// These intervals represent periods where the audio amplitude is below
/// the configured threshold for at least the minimum duration.
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(dead_code)] // Will be used in subsequent tasks
pub struct SilenceInterval {
    /// Start time of the silence in seconds
    pub start: f64,
    /// End time of the silence in seconds
    pub end: f64,
}

impl SilenceInterval {
    /// Create a new SilenceInterval
    ///
    /// # Arguments
    /// * `start` - Start time in seconds
    /// * `end` - End time in seconds
    ///
    /// # Panics
    /// Panics if start > end
    pub fn new(start: f64, end: f64) -> Self {
        assert!(
            start <= end,
            "SilenceInterval start ({}) must be <= end ({})",
            start,
            end
        );
        Self { start, end }
    }

    /// Calculate the duration of this silence interval
    ///
    /// # Returns
    /// Duration in seconds
    pub fn duration(&self) -> f64 {
        self.end - self.start
    }

    /// Calculate the midpoint of this silence interval
    ///
    /// This is useful for finding the best split point within the silence.
    ///
    /// # Returns
    /// Midpoint timestamp in seconds
    pub fn midpoint(&self) -> f64 {
        (self.start + self.end) / 2.0
    }

    /// Check if a timestamp falls within this silence interval
    ///
    /// # Arguments
    /// * `timestamp` - Time in seconds to check
    ///
    /// # Returns
    /// `true` if the timestamp is within [start, end], inclusive
    pub fn contains(&self, timestamp: f64) -> bool {
        timestamp >= self.start && timestamp <= self.end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_silence_interval_new() {
        let interval = SilenceInterval::new(10.5, 11.2);
        assert_eq!(interval.start, 10.5);
        assert_eq!(interval.end, 11.2);
    }

    #[test]
    #[should_panic(expected = "SilenceInterval start")]
    fn test_silence_interval_new_invalid() {
        // Start > end should panic
        SilenceInterval::new(11.2, 10.5);
    }

    #[test]
    fn test_silence_interval_duration() {
        let interval = SilenceInterval::new(10.5, 11.2);
        assert!((interval.duration() - 0.7).abs() < 0.001);

        // Zero duration
        let interval = SilenceInterval::new(5.0, 5.0);
        assert!((interval.duration() - 0.0).abs() < 0.001);
    }

    #[test]
    fn test_silence_interval_midpoint() {
        let interval = SilenceInterval::new(10.0, 20.0);
        assert_eq!(interval.midpoint(), 15.0);

        let interval = SilenceInterval::new(10.5, 11.5);
        assert_eq!(interval.midpoint(), 11.0);

        // Zero duration
        let interval = SilenceInterval::new(5.0, 5.0);
        assert_eq!(interval.midpoint(), 5.0);
    }

    #[test]
    fn test_silence_interval_contains() {
        let interval = SilenceInterval::new(10.0, 20.0);

        // Inside
        assert!(interval.contains(15.0));
        assert!(interval.contains(10.0)); // Start boundary
        assert!(interval.contains(20.0)); // End boundary

        // Outside
        assert!(!interval.contains(9.9));
        assert!(!interval.contains(20.1));
        assert!(!interval.contains(0.0));
        assert!(!interval.contains(100.0));
    }

    #[test]
    fn test_silence_interval_equality() {
        let interval1 = SilenceInterval::new(10.0, 20.0);
        let interval2 = SilenceInterval::new(10.0, 20.0);
        let interval3 = SilenceInterval::new(10.0, 21.0);

        assert_eq!(interval1, interval2);
        assert_ne!(interval1, interval3);
    }

    #[test]
    fn test_silence_interval_edge_cases() {
        // Very small interval
        let interval = SilenceInterval::new(0.001, 0.002);
        assert!((interval.duration() - 0.001).abs() < 0.0001);

        // Very large interval
        let interval = SilenceInterval::new(0.0, 3600.0);
        assert_eq!(interval.duration(), 3600.0);
        assert_eq!(interval.midpoint(), 1800.0);
    }
}
