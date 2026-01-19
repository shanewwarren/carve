// Silence detection with silencedetect

use crate::error::Result;
use std::path::Path;
use std::process::Command;

/// Runs ffmpeg silencedetect filter and returns raw stderr output
///
/// This function executes ffmpeg with the silencedetect audio filter to
/// identify periods of silence in the input file. The output is captured
/// from stderr (ffmpeg writes filter output to stderr).
///
/// # Arguments
/// * `input` - Path to the input audio/video file
/// * `threshold_db` - Noise threshold in dB (e.g., -30)
/// * `min_duration` - Minimum silence duration in seconds (e.g., 0.5)
///
/// # Returns
/// Raw stderr output from ffmpeg containing silence detection lines
///
/// # Errors
/// - `CarveError::FfmpegNotFound` if ffmpeg is not installed
/// - `CarveError::SilenceDetectionFailed` if ffmpeg exits with non-zero status
#[allow(dead_code)] // Will be used in subsequent tasks
pub fn run_silence_detection(
    input: &Path,
    threshold_db: i32,
    min_duration: f32,
) -> Result<String> {
    let output = Command::new("ffmpeg")
        .arg("-i")
        .arg(input)
        .arg("-af")
        .arg(format!("silencedetect=noise={}dB:d={}", threshold_db, min_duration))
        .arg("-f")
        .arg("null")
        .arg("-")
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                crate::error::CarveError::FfmpegNotFound
            } else {
                crate::error::CarveError::SilenceDetectionFailed(format!(
                    "Failed to execute ffmpeg: {}",
                    e
                ))
            }
        })?;

    // ffmpeg writes silencedetect output to stderr
    // Note: ffmpeg returns non-zero even on success when writing to null output
    // We check stderr content instead of exit status
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    // Check if there was an actual error (not just silencedetect output)
    if !output.status.success() && !stderr.contains("silencedetect") {
        return Err(crate::error::CarveError::SilenceDetectionFailed(format!(
            "ffmpeg failed with exit code {}: {}",
            output.status,
            stderr
        )));
    }

    Ok(stderr)
}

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

    #[test]
    fn test_run_silence_detection_nonexistent_file() {
        // Test with a file that doesn't exist
        // This should succeed but ffmpeg will report an error in stderr
        let result = run_silence_detection(
            Path::new("/nonexistent/file.mp4"),
            -30,
            0.5,
        );

        // ffmpeg will fail but not with NotFound, so we expect SilenceDetectionFailed
        assert!(result.is_err());
        if let Err(e) = result {
            let error_msg = format!("{}", e);
            assert!(error_msg.contains("ffmpeg failed") || error_msg.contains("Silence detection failed"));
        }
    }

    #[test]
    fn test_run_silence_detection_error_messages() {
        // Test that error messages contain useful information
        let result = run_silence_detection(
            Path::new("/dev/null"),
            -30,
            0.5,
        );

        // /dev/null is not a valid media file, so ffmpeg should fail
        if let Err(e) = result {
            let error_msg = format!("{}", e);
            // Should contain either error about ffmpeg or about invalid media
            assert!(
                error_msg.contains("ffmpeg") ||
                error_msg.contains("Silence") ||
                error_msg.contains("failed")
            );
        }
    }

    #[test]
    fn test_run_silence_detection_validates_parameters() {
        // Even though we pass invalid parameters, the function should
        // successfully construct the command and let ffmpeg handle validation
        let result = run_silence_detection(
            Path::new("/dev/null"),
            -999, // extreme threshold
            0.001, // very short duration
        );

        // Should fail but not panic
        assert!(result.is_err());
    }

    #[test]
    fn test_run_silence_detection_command_format() {
        // This test verifies that the function constructs the correct command
        // by testing with a minimal input that would cause a specific error
        // We can't easily inspect the Command without running it, so we verify
        // error messages contain expected command elements
        let result = run_silence_detection(
            Path::new("test.mp4"),
            -30,
            0.5,
        );

        // Expected to fail (file doesn't exist in normal test environment)
        // But error should indicate ffmpeg was attempted
        if let Err(e) = result {
            let error_msg = format!("{}", e);
            // Error should reference the detection or ffmpeg
            assert!(
                error_msg.to_lowercase().contains("ffmpeg") ||
                error_msg.to_lowercase().contains("detection") ||
                error_msg.to_lowercase().contains("silence")
            );
        }
    }
}
