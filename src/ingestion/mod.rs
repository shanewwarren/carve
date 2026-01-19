// Video probing with ffprobe

use crate::error::{CarveError, Result};
use std::path::Path;
use std::process::Command;

/// Executes ffprobe to extract metadata from a media file
///
/// # Arguments
/// * `input_path` - Path to the media file to probe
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
/// let json_output = probe_file(Path::new("video.mp4"))?;
/// # Ok::<(), carve::error::CarveError>(())
/// ```
#[allow(dead_code)] // Will be used in Task 3.2 (MediaInfo parsing)
pub fn probe_file(input_path: &Path) -> Result<String> {
    // Build the ffprobe command
    // Command: ffprobe -v quiet -print_format json -show_format -show_streams <input>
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
        let result = probe_file(Path::new("nonexistent_file_12345.mp4"));

        // ffprobe should fail (either not found or execution error)
        assert!(result.is_err());
    }

    #[test]
    fn test_probe_file_invalid_media() {
        // Create a temporary file with non-media content
        let mut temp_file = create_test_file();
        writeln!(temp_file, "This is not a media file").unwrap();
        temp_file.flush().unwrap();

        let result = probe_file(temp_file.path());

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
}
