// Video probing with ffprobe

use crate::error::{CarveError, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Represents metadata extracted from a media file
#[derive(Debug, Clone)]
#[allow(dead_code)] // Will be used in subsequent tasks
pub struct MediaInfo {
    /// Path to the input media file
    pub path: PathBuf,
    /// Total duration of the media in seconds
    pub duration_secs: f64,
    /// Audio codec name (e.g., "aac", "mp3")
    pub audio_codec: String,
    /// Audio sample rate in Hz
    pub sample_rate: u32,
    /// Number of audio channels
    pub channels: u8,
    /// Audio bitrate if available (in bits per second)
    pub bit_rate: Option<u64>,
    /// Container format name (e.g., "mov,mp4,m4a")
    pub format_name: String,
}

#[allow(dead_code)] // Will be used in Task 8.1 (main pipeline)
impl MediaInfo {
    /// Estimate the duration in seconds for a target file size given a bitrate
    ///
    /// # Arguments
    /// * `target_bytes` - Target file size in bytes
    /// * `bitrate_kbps` - Audio bitrate in kilobits per second
    ///
    /// # Returns
    /// Estimated duration in seconds
    pub fn estimate_duration_for_size(&self, target_bytes: u64, bitrate_kbps: u32) -> f64 {
        let bits_per_second = bitrate_kbps as u64 * 1000;
        let target_bits = target_bytes * 8;
        target_bits as f64 / bits_per_second as f64
    }

    /// Parse MediaInfo from ffprobe JSON output
    ///
    /// # Arguments
    /// * `input_path` - Path to the media file
    /// * `json_output` - JSON output from ffprobe
    ///
    /// # Returns
    /// * `Ok(MediaInfo)` - Successfully parsed metadata
    /// * `Err(CarveError)` - Error if JSON parsing fails or no audio stream found
    pub fn from_ffprobe_json(input_path: &Path, json_output: &str) -> Result<Self> {
        // Parse the JSON output
        let probe_data: FfprobeOutput = serde_json::from_str(json_output)
            .map_err(|e| CarveError::FfprobeParsingFailed(e.to_string()))?;

        // Find the first audio stream
        let audio_stream = probe_data
            .streams
            .iter()
            .find(|s| s.codec_type.as_deref() == Some("audio"))
            .ok_or_else(|| CarveError::NoAudioStream(input_path.to_path_buf()))?;

        // Extract duration from format section
        let duration_str = probe_data
            .format
            .duration
            .as_ref()
            .ok_or_else(|| CarveError::FfprobeParsingFailed("Missing duration".to_string()))?;

        let duration_secs = duration_str
            .parse::<f64>()
            .map_err(|e| CarveError::FfprobeParsingFailed(format!("Invalid duration: {}", e)))?;

        // Validate duration
        if duration_secs <= 0.0 {
            return Err(CarveError::InvalidMediaFile {
                path: input_path.to_path_buf(),
                reason: "Media duration must be greater than 0".to_string(),
            });
        }

        // Extract audio codec
        let audio_codec = audio_stream
            .codec_name
            .clone()
            .ok_or_else(|| CarveError::FfprobeParsingFailed("Missing codec_name".to_string()))?;

        // Extract sample rate
        let sample_rate_str = audio_stream.sample_rate.as_ref().ok_or_else(|| {
            CarveError::FfprobeParsingFailed("Missing sample_rate".to_string())
        })?;

        let sample_rate = sample_rate_str.parse::<u32>().map_err(|e| {
            CarveError::FfprobeParsingFailed(format!("Invalid sample_rate: {}", e))
        })?;

        // Validate sample rate
        if sample_rate == 0 {
            return Err(CarveError::InvalidMediaFile {
                path: input_path.to_path_buf(),
                reason: "Sample rate must be greater than 0".to_string(),
            });
        }

        // Extract channels
        let channels = audio_stream.channels.ok_or_else(|| {
            CarveError::FfprobeParsingFailed("Missing channels".to_string())
        })?;

        // Extract bitrate (optional)
        let bit_rate = audio_stream
            .bit_rate
            .as_ref()
            .and_then(|br: &String| br.parse::<u64>().ok());

        // Extract format name
        let format_name = probe_data.format.format_name.clone();

        Ok(MediaInfo {
            path: input_path.to_path_buf(),
            duration_secs,
            audio_codec,
            sample_rate,
            channels,
            bit_rate,
            format_name,
        })
    }
}

/// ffprobe JSON output structure
#[derive(Debug, Deserialize)]
#[allow(dead_code)] // Used by from_ffprobe_json
struct FfprobeOutput {
    format: FfprobeFormat,
    streams: Vec<FfprobeStream>,
}

/// Format section of ffprobe output
#[derive(Debug, Deserialize)]
#[allow(dead_code)] // Used by from_ffprobe_json
struct FfprobeFormat {
    #[serde(rename = "format_name")]
    format_name: String,
    duration: Option<String>,
}

/// Stream section of ffprobe output
#[derive(Debug, Deserialize)]
#[allow(dead_code)] // Used by from_ffprobe_json
struct FfprobeStream {
    codec_type: Option<String>,
    codec_name: Option<String>,
    sample_rate: Option<String>,
    channels: Option<u8>,
    bit_rate: Option<String>,
}

/// Executes ffprobe to extract metadata from a media file
///
/// # Arguments
/// * `input_path` - Path to the media file to probe
/// * `verbose` - If true, prints the ffprobe command being executed
///
/// # Returns
/// * `Ok(String)` - JSON output from ffprobe on success
/// * `Err(CarveError)` - Error if ffprobe is not found, fails to execute, or returns non-zero exit code
///
/// # Example
/// ```no_run
/// use std::path::Path;
/// use carve::ingestion::probe_file;
///
/// let json_output = probe_file(Path::new("video.mp4"), false)?;
/// # Ok::<(), carve::error::CarveError>(())
/// ```
#[allow(dead_code)] // Will be used in Task 3.2 (MediaInfo parsing)
pub fn probe_file(input_path: &Path, verbose: bool) -> Result<String> {
    // Build the ffprobe command
    // Command: ffprobe -v quiet -print_format json -show_format -show_streams <input>

    // Print command in verbose mode
    if verbose {
        println!(
            "  Running: ffprobe -v quiet -print_format json -show_format -show_streams {}",
            input_path.display()
        );
    }

    let output = Command::new("ffprobe")
        .arg("-v")
        .arg("quiet")
        .arg("-print_format")
        .arg("json")
        .arg("-show_format")
        .arg("-show_streams")
        .arg(input_path)
        .output()
        .map_err(|e| {
            // If the error is NotFound, it means ffprobe is not installed
            if e.kind() == std::io::ErrorKind::NotFound {
                CarveError::FfprobeNotFound
            } else {
                CarveError::Io(e)
            }
        })?;

    // Check if ffprobe executed successfully
    if !output.status.success() {
        let exit_code = output.status.code().unwrap_or(-1);
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(CarveError::FfprobeExecutionFailed {
            code: exit_code,
            stderr,
        });
    }

    // Convert stdout to String
    let json_output = String::from_utf8_lossy(&output.stdout).to_string();

    Ok(json_output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// Helper function to create a temporary test file
    fn create_test_file() -> tempfile::NamedTempFile {
        tempfile::NamedTempFile::new().expect("Failed to create temp file")
    }

    #[test]
    fn test_probe_file_nonexistent() {
        // Test that probing a non-existent file returns an error
        let result = probe_file(Path::new("nonexistent_file_12345.mp4"), false);

        // ffprobe should fail (either not found or execution error)
        assert!(result.is_err());
    }

    #[test]
    fn test_probe_file_invalid_media() {
        // Create a temporary file with non-media content
        let mut temp_file = create_test_file();
        writeln!(temp_file, "This is not a media file").unwrap();
        temp_file.flush().unwrap();

        let result = probe_file(temp_file.path(), false);

        // This should fail because the file is not a valid media file
        // The exact error depends on whether ffprobe is installed
        match result {
            Err(CarveError::FfprobeNotFound) => {
                // ffprobe not installed - this is acceptable for the test
            }
            Err(CarveError::FfprobeExecutionFailed { .. }) => {
                // ffprobe failed because the file is invalid - expected
            }
            Ok(_) => {
                // Should not succeed with invalid media
                panic!("Expected error when probing invalid media file");
            }
            Err(e) => {
                panic!("Unexpected error type: {:?}", e);
            }
        }
    }

    #[test]
    fn test_probe_file_ffprobe_not_found_error() {
        // This test verifies that we correctly map NotFound IO error to FfprobeNotFound
        // We can't easily test this without actually removing ffprobe,
        // but we can verify the error type exists
        let err = CarveError::FfprobeNotFound;
        assert_eq!(
            err.to_string(),
            "ffprobe not found - please install ffmpeg (https://ffmpeg.org/download.html)"
        );
    }

    #[test]
    fn test_probe_file_execution_failed_error() {
        // Verify the execution failed error format
        let err = CarveError::FfprobeExecutionFailed {
            code: 1,
            stderr: "Error message".to_string(),
        };
        assert_eq!(
            err.to_string(),
            "ffprobe command failed with exit code 1: Error message"
        );
    }

    // MediaInfo tests

    #[test]
    fn test_mediainfo_from_ffprobe_json_valid() {
        // Sample valid ffprobe output
        let json = r#"{
            "format": {
                "format_name": "mov,mp4,m4a,3gp,3g2,mj2",
                "duration": "3600.123"
            },
            "streams": [
                {
                    "codec_type": "audio",
                    "codec_name": "aac",
                    "sample_rate": "48000",
                    "channels": 2,
                    "bit_rate": "128000"
                }
            ]
        }"#;

        let path = Path::new("test.mp4");
        let media_info = MediaInfo::from_ffprobe_json(path, json).unwrap();

        assert_eq!(media_info.path, path);
        assert_eq!(media_info.duration_secs, 3600.123);
        assert_eq!(media_info.audio_codec, "aac");
        assert_eq!(media_info.sample_rate, 48000);
        assert_eq!(media_info.channels, 2);
        assert_eq!(media_info.bit_rate, Some(128000));
        assert_eq!(media_info.format_name, "mov,mp4,m4a,3gp,3g2,mj2");
    }

    #[test]
    fn test_mediainfo_from_ffprobe_json_no_bitrate() {
        // Sample ffprobe output without bitrate
        let json = r#"{
            "format": {
                "format_name": "matroska,webm",
                "duration": "120.5"
            },
            "streams": [
                {
                    "codec_type": "audio",
                    "codec_name": "opus",
                    "sample_rate": "48000",
                    "channels": 2
                }
            ]
        }"#;

        let path = Path::new("test.webm");
        let media_info = MediaInfo::from_ffprobe_json(path, json).unwrap();

        assert_eq!(media_info.duration_secs, 120.5);
        assert_eq!(media_info.audio_codec, "opus");
        assert_eq!(media_info.bit_rate, None);
    }

    #[test]
    fn test_mediainfo_from_ffprobe_json_no_audio_stream() {
        // ffprobe output with no audio stream
        let json = r#"{
            "format": {
                "format_name": "mov,mp4",
                "duration": "100.0"
            },
            "streams": [
                {
                    "codec_type": "video",
                    "codec_name": "h264"
                }
            ]
        }"#;

        let path = Path::new("test.mp4");
        let result = MediaInfo::from_ffprobe_json(path, json);

        assert!(matches!(result, Err(CarveError::NoAudioStream(ref p)) if p == path));
    }

    #[test]
    fn test_mediainfo_from_ffprobe_json_missing_duration() {
        // ffprobe output missing duration
        let json = r#"{
            "format": {
                "format_name": "mov,mp4"
            },
            "streams": [
                {
                    "codec_type": "audio",
                    "codec_name": "aac",
                    "sample_rate": "48000",
                    "channels": 2
                }
            ]
        }"#;

        let path = Path::new("test.mp4");
        let result = MediaInfo::from_ffprobe_json(path, json);

        assert!(result.is_err());
        match result {
            Err(CarveError::FfprobeParsingFailed(msg)) => {
                assert!(msg.contains("Missing duration"));
            }
            _ => panic!("Expected FfprobeParsingFailed error"),
        }
    }

    #[test]
    fn test_mediainfo_from_ffprobe_json_zero_duration() {
        // ffprobe output with zero duration
        let json = r#"{
            "format": {
                "format_name": "mov,mp4",
                "duration": "0.0"
            },
            "streams": [
                {
                    "codec_type": "audio",
                    "codec_name": "aac",
                    "sample_rate": "48000",
                    "channels": 2
                }
            ]
        }"#;

        let path = Path::new("test.mp4");
        let result = MediaInfo::from_ffprobe_json(path, json);

        assert!(result.is_err());
        match result {
            Err(CarveError::InvalidMediaFile { path: ref p, reason }) => {
                assert_eq!(p, path);
                assert!(reason.contains("duration must be greater than 0"));
            }
            _ => panic!("Expected InvalidMediaFile error"),
        }
    }

    #[test]
    fn test_mediainfo_from_ffprobe_json_zero_sample_rate() {
        // ffprobe output with zero sample rate
        let json = r#"{
            "format": {
                "format_name": "mov,mp4",
                "duration": "100.0"
            },
            "streams": [
                {
                    "codec_type": "audio",
                    "codec_name": "aac",
                    "sample_rate": "0",
                    "channels": 2
                }
            ]
        }"#;

        let path = Path::new("test.mp4");
        let result = MediaInfo::from_ffprobe_json(path, json);

        assert!(result.is_err());
        match result {
            Err(CarveError::InvalidMediaFile { path: ref p, reason }) => {
                assert_eq!(p, path);
                assert!(reason.contains("Sample rate must be greater than 0"));
            }
            _ => panic!("Expected InvalidMediaFile error"),
        }
    }

    #[test]
    fn test_mediainfo_from_ffprobe_json_invalid_json() {
        // Invalid JSON
        let json = r#"{ invalid json"#;

        let path = Path::new("test.mp4");
        let result = MediaInfo::from_ffprobe_json(path, json);

        assert!(result.is_err());
        match result {
            Err(CarveError::FfprobeParsingFailed(_)) => {}
            _ => panic!("Expected FfprobeParsingFailed error"),
        }
    }

    #[test]
    fn test_mediainfo_estimate_duration_for_size() {
        let json = r#"{
            "format": {
                "format_name": "mov,mp4",
                "duration": "100.0"
            },
            "streams": [
                {
                    "codec_type": "audio",
                    "codec_name": "aac",
                    "sample_rate": "48000",
                    "channels": 2,
                    "bit_rate": "128000"
                }
            ]
        }"#;

        let path = Path::new("test.mp4");
        let media_info = MediaInfo::from_ffprobe_json(path, json).unwrap();

        // 25 MB at 64 kbps
        let target_bytes = 25 * 1024 * 1024;
        let bitrate_kbps = 64;
        let duration = media_info.estimate_duration_for_size(target_bytes, bitrate_kbps);

        // Expected: (25 * 1024 * 1024 * 8) / (64 * 1000) = 3276.8 seconds
        assert!((duration - 3276.8).abs() < 0.1);

        // Test with different values
        let target_bytes = 10 * 1024 * 1024; // 10 MB
        let bitrate_kbps = 128; // 128 kbps
        let duration = media_info.estimate_duration_for_size(target_bytes, bitrate_kbps);

        // Expected: (10 * 1024 * 1024 * 8) / (128 * 1000) = 655.36 seconds
        assert!((duration - 655.36).abs() < 0.1);
    }

    #[test]
    fn test_mediainfo_with_video_and_audio_streams() {
        // ffprobe output with both video and audio streams
        let json = r#"{
            "format": {
                "format_name": "mov,mp4",
                "duration": "200.0"
            },
            "streams": [
                {
                    "codec_type": "video",
                    "codec_name": "h264"
                },
                {
                    "codec_type": "audio",
                    "codec_name": "mp3",
                    "sample_rate": "44100",
                    "channels": 2,
                    "bit_rate": "192000"
                }
            ]
        }"#;

        let path = Path::new("test.mp4");
        let media_info = MediaInfo::from_ffprobe_json(path, json).unwrap();

        // Should extract the audio stream
        assert_eq!(media_info.audio_codec, "mp3");
        assert_eq!(media_info.sample_rate, 44100);
        assert_eq!(media_info.channels, 2);
        assert_eq!(media_info.bit_rate, Some(192000));
    }
}
