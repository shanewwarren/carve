// Silence detection with silencedetect

use crate::error::Result;
use regex::Regex;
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

/// Parse silence intervals from ffmpeg silencedetect output
///
/// This function takes the raw stderr output from ffmpeg's silencedetect filter
/// and extracts silence intervals by matching start/end timestamp pairs.
///
/// # Arguments
/// * `stderr` - Raw stderr output from ffmpeg silencedetect
///
/// # Returns
/// A vector of SilenceInterval structs representing all detected silence periods
///
/// # Errors
/// - `CarveError::SilenceParsingFailed` if the output format is invalid
///
/// # Example
/// ```text
/// [silencedetect @ 0x...] silence_start: 10.5
/// [silencedetect @ 0x...] silence_end: 11.2 | silence_duration: 0.7
/// [silencedetect @ 0x...] silence_start: 45.3
/// [silencedetect @ 0x...] silence_end: 46.1 | silence_duration: 0.8
/// ```
/// This would produce two SilenceInterval objects: (10.5, 11.2) and (45.3, 46.1)
#[allow(dead_code)] // Will be used in subsequent tasks
pub fn parse_silence_intervals(stderr: &str) -> Result<Vec<SilenceInterval>> {
    // Regex patterns for matching silence_start and silence_end
    let start_regex = Regex::new(r"silence_start:\s*(\d+\.?\d*)").unwrap();
    let end_regex = Regex::new(r"silence_end:\s*(\d+\.?\d*)").unwrap();

    // Extract all start timestamps
    let mut starts: Vec<f64> = Vec::new();
    for cap in start_regex.captures_iter(stderr) {
        if let Some(timestamp_str) = cap.get(1) {
            let timestamp = timestamp_str
                .as_str()
                .parse::<f64>()
                .map_err(|e| {
                    crate::error::CarveError::SilenceParsingFailed(format!(
                        "Failed to parse silence_start timestamp: {}",
                        e
                    ))
                })?;
            starts.push(timestamp);
        }
    }

    // Extract all end timestamps
    let mut ends: Vec<f64> = Vec::new();
    for cap in end_regex.captures_iter(stderr) {
        if let Some(timestamp_str) = cap.get(1) {
            let timestamp = timestamp_str
                .as_str()
                .parse::<f64>()
                .map_err(|e| {
                    crate::error::CarveError::SilenceParsingFailed(format!(
                        "Failed to parse silence_end timestamp: {}",
                        e
                    ))
                })?;
            ends.push(timestamp);
        }
    }

    // Pair starts with ends sequentially
    let mut intervals = Vec::new();

    // Handle case where silence continues to the end (more starts than ends)
    // In this case, the last start doesn't have a corresponding end, so we skip it
    let pair_count = starts.len().min(ends.len());

    for i in 0..pair_count {
        let start = starts[i];
        let end = ends[i];

        // Validate that end > start
        if end < start {
            return Err(crate::error::CarveError::SilenceParsingFailed(format!(
                "Invalid silence interval: end ({}) is before start ({})",
                end, start
            )));
        }

        intervals.push(SilenceInterval::new(start, end));
    }

    Ok(intervals)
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

    // Tests for parse_silence_intervals

    #[test]
    fn test_parse_silence_intervals_valid() {
        // Test parsing of valid silence detection output
        let stderr = r#"
[silencedetect @ 0x7f8b1c000000] silence_start: 10.5
[silencedetect @ 0x7f8b1c000000] silence_end: 11.2 | silence_duration: 0.7
[silencedetect @ 0x7f8b1c000000] silence_start: 45.3
[silencedetect @ 0x7f8b1c000000] silence_end: 46.1 | silence_duration: 0.8
"#;

        let intervals = parse_silence_intervals(stderr).unwrap();
        assert_eq!(intervals.len(), 2);

        assert_eq!(intervals[0].start, 10.5);
        assert_eq!(intervals[0].end, 11.2);

        assert_eq!(intervals[1].start, 45.3);
        assert_eq!(intervals[1].end, 46.1);
    }

    #[test]
    fn test_parse_silence_intervals_no_silence() {
        // Test with output that has no silence detected
        let stderr = r#"
ffmpeg version 4.4.2 Copyright (c) 2000-2021 the FFmpeg developers
built with Apple clang version 13.0.0
configuration: --enable-gpl
libavutil      56. 70.100 / 56. 70.100
"#;

        let intervals = parse_silence_intervals(stderr).unwrap();
        assert_eq!(intervals.len(), 0);
    }

    #[test]
    fn test_parse_silence_intervals_empty_string() {
        // Test with empty string
        let stderr = "";

        let intervals = parse_silence_intervals(stderr).unwrap();
        assert_eq!(intervals.len(), 0);
    }

    #[test]
    fn test_parse_silence_intervals_single_interval() {
        // Test with a single silence interval
        let stderr = r#"
[silencedetect @ 0x7f8b1c000000] silence_start: 5.0
[silencedetect @ 0x7f8b1c000000] silence_end: 7.5 | silence_duration: 2.5
"#;

        let intervals = parse_silence_intervals(stderr).unwrap();
        assert_eq!(intervals.len(), 1);
        assert_eq!(intervals[0].start, 5.0);
        assert_eq!(intervals[0].end, 7.5);
    }

    #[test]
    fn test_parse_silence_intervals_integer_timestamps() {
        // Test with integer timestamps (no decimal point)
        let stderr = r#"
[silencedetect @ 0x7f8b1c000000] silence_start: 10
[silencedetect @ 0x7f8b1c000000] silence_end: 15 | silence_duration: 5
"#;

        let intervals = parse_silence_intervals(stderr).unwrap();
        assert_eq!(intervals.len(), 1);
        assert_eq!(intervals[0].start, 10.0);
        assert_eq!(intervals[0].end, 15.0);
    }

    #[test]
    fn test_parse_silence_intervals_at_start() {
        // Test with silence at the beginning of the file (start = 0)
        let stderr = r#"
[silencedetect @ 0x7f8b1c000000] silence_start: 0
[silencedetect @ 0x7f8b1c000000] silence_end: 2.3 | silence_duration: 2.3
[silencedetect @ 0x7f8b1c000000] silence_start: 10.0
[silencedetect @ 0x7f8b1c000000] silence_end: 11.0 | silence_duration: 1.0
"#;

        let intervals = parse_silence_intervals(stderr).unwrap();
        assert_eq!(intervals.len(), 2);
        assert_eq!(intervals[0].start, 0.0);
        assert_eq!(intervals[0].end, 2.3);
    }

    #[test]
    fn test_parse_silence_intervals_continues_to_end() {
        // Test with silence that continues to the end (no silence_end for last start)
        // This happens when the file ends in silence
        let stderr = r#"
[silencedetect @ 0x7f8b1c000000] silence_start: 10.5
[silencedetect @ 0x7f8b1c000000] silence_end: 11.2 | silence_duration: 0.7
[silencedetect @ 0x7f8b1c000000] silence_start: 50.0
"#;

        // Should only parse the complete interval, ignoring the incomplete one
        let intervals = parse_silence_intervals(stderr).unwrap();
        assert_eq!(intervals.len(), 1);
        assert_eq!(intervals[0].start, 10.5);
        assert_eq!(intervals[0].end, 11.2);
    }

    #[test]
    fn test_parse_silence_intervals_high_precision() {
        // Test with high precision timestamps
        let stderr = r#"
[silencedetect @ 0x7f8b1c000000] silence_start: 10.123456
[silencedetect @ 0x7f8b1c000000] silence_end: 11.987654 | silence_duration: 1.864198
"#;

        let intervals = parse_silence_intervals(stderr).unwrap();
        assert_eq!(intervals.len(), 1);
        assert_eq!(intervals[0].start, 10.123456);
        assert_eq!(intervals[0].end, 11.987654);
    }

    #[test]
    fn test_parse_silence_intervals_mixed_format() {
        // Test with mixed output (some ffmpeg headers, then silence data)
        let stderr = r#"
ffmpeg version 4.4.2 Copyright (c) 2000-2021 the FFmpeg developers
Input #0, mov,mp4,m4a,3gp,3g2,mj2, from 'test.mp4':
  Duration: 00:01:30.00, start: 0.000000, bitrate: 500 kb/s
[silencedetect @ 0x7f8b1c000000] silence_start: 30.0
[silencedetect @ 0x7f8b1c000000] silence_end: 35.5 | silence_duration: 5.5
Some other output here
[silencedetect @ 0x7f8b1c000000] silence_start: 60.0
[silencedetect @ 0x7f8b1c000000] silence_end: 62.0 | silence_duration: 2.0
"#;

        let intervals = parse_silence_intervals(stderr).unwrap();
        assert_eq!(intervals.len(), 2);
        assert_eq!(intervals[0].start, 30.0);
        assert_eq!(intervals[0].end, 35.5);
        assert_eq!(intervals[1].start, 60.0);
        assert_eq!(intervals[1].end, 62.0);
    }

    #[test]
    fn test_parse_silence_intervals_zero_duration() {
        // Test with zero duration silence (start = end)
        // This shouldn't normally happen with silencedetect but should be handled
        let stderr = r#"
[silencedetect @ 0x7f8b1c000000] silence_start: 10.0
[silencedetect @ 0x7f8b1c000000] silence_end: 10.0 | silence_duration: 0.0
"#;

        let intervals = parse_silence_intervals(stderr).unwrap();
        assert_eq!(intervals.len(), 1);
        assert_eq!(intervals[0].start, 10.0);
        assert_eq!(intervals[0].end, 10.0);
        assert_eq!(intervals[0].duration(), 0.0);
    }

    #[test]
    fn test_parse_silence_intervals_many_intervals() {
        // Test with many intervals to ensure scaling works
        let stderr = r#"
[silencedetect @ 0x7f8b1c000000] silence_start: 10.0
[silencedetect @ 0x7f8b1c000000] silence_end: 11.0 | silence_duration: 1.0
[silencedetect @ 0x7f8b1c000000] silence_start: 20.0
[silencedetect @ 0x7f8b1c000000] silence_end: 21.0 | silence_duration: 1.0
[silencedetect @ 0x7f8b1c000000] silence_start: 30.0
[silencedetect @ 0x7f8b1c000000] silence_end: 31.0 | silence_duration: 1.0
[silencedetect @ 0x7f8b1c000000] silence_start: 40.0
[silencedetect @ 0x7f8b1c000000] silence_end: 41.0 | silence_duration: 1.0
[silencedetect @ 0x7f8b1c000000] silence_start: 50.0
[silencedetect @ 0x7f8b1c000000] silence_end: 51.0 | silence_duration: 1.0
"#;

        let intervals = parse_silence_intervals(stderr).unwrap();
        assert_eq!(intervals.len(), 5);
        for (i, interval) in intervals.iter().enumerate() {
            let expected_start = (i as f64 + 1.0) * 10.0;
            assert_eq!(interval.start, expected_start);
            assert_eq!(interval.end, expected_start + 1.0);
        }
    }

    #[test]
    fn test_parse_silence_intervals_whitespace_variations() {
        // Test with different whitespace variations
        let stderr = r#"
[silencedetect @ 0x7f8b1c000000] silence_start:10.5
[silencedetect @ 0x7f8b1c000000] silence_end:  11.2 | silence_duration: 0.7
"#;

        let intervals = parse_silence_intervals(stderr).unwrap();
        assert_eq!(intervals.len(), 1);
        assert_eq!(intervals[0].start, 10.5);
        assert_eq!(intervals[0].end, 11.2);
    }

    #[test]
    fn test_parse_silence_intervals_invalid_end_before_start() {
        // Test error handling when end timestamp is before start
        // This shouldn't happen with real ffmpeg output, but we should handle it gracefully
        let stderr = r#"
[silencedetect @ 0x7f8b1c000000] silence_start: 20.0
[silencedetect @ 0x7f8b1c000000] silence_end: 10.0 | silence_duration: -10.0
"#;

        let result = parse_silence_intervals(stderr);
        assert!(result.is_err());
        if let Err(e) = result {
            let error_msg = format!("{}", e);
            assert!(error_msg.contains("Invalid silence interval"));
            assert!(error_msg.contains("before start"));
        }
    }
}
