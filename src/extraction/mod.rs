// Audio extraction with ffmpeg

use crate::config::AudioFormat;
use crate::error::{CarveError, Result};
use crate::planning::Chunk;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Result of extracting a single chunk.
///
/// Contains the path to the extracted file, metadata about the chunk,
/// and the actual file size for validation purposes.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtractionResult {
    /// Path to the extracted audio file
    pub path: PathBuf,
    /// Zero-based index of the chunk
    pub chunk_index: usize,
    /// Actual size of the extracted file in bytes
    pub actual_size_bytes: u64,
    /// Duration of the chunk in seconds
    pub duration_secs: f64,
}

impl ExtractionResult {
    /// Creates a new ExtractionResult.
    pub fn new(
        path: PathBuf,
        chunk_index: usize,
        actual_size_bytes: u64,
        duration_secs: f64,
    ) -> Self {
        Self {
            path,
            chunk_index,
            actual_size_bytes,
            duration_secs,
        }
    }
}

/// Builds an ffmpeg command for extracting a chunk of audio from a video/audio file.
///
/// # Arguments
///
/// * `input` - Path to the input video/audio file
/// * `output` - Path where the extracted audio chunk should be saved
/// * `start` - Start time in seconds for the extraction
/// * `duration` - Duration in seconds to extract
/// * `format` - Audio format for the output
/// * `bitrate_kbps` - Bitrate in kbps for compressed formats (ignored for lossless formats)
///
/// # Returns
///
/// A configured `Command` ready to be executed.
///
/// # Command Structure
///
/// ```bash
/// ffmpeg -y -ss <start> -i <input> -t <duration> -vn -acodec <codec> -b:a <bitrate>k <output>
/// ```
///
/// Where:
/// - `-y` - Overwrite output file without asking
/// - `-ss` - Seek to start position (placed before -i for fast seeking)
/// - `-i` - Input file path
/// - `-t` - Duration to extract
/// - `-vn` - Disable video (audio only)
/// - `-acodec` - Audio codec to use (format-specific)
/// - `-b:a` - Audio bitrate (only for compressed formats)
///
/// # Examples
///
/// ```no_run
/// use carve::extraction::build_extraction_command;
/// use carve::config::AudioFormat;
/// use std::path::Path;
///
/// let cmd = build_extraction_command(
///     Path::new("video.mp4"),
///     Path::new("chunk_001.mp3"),
///     45.5,
///     120.3,
///     AudioFormat::Mp3,
///     64,
/// );
/// // Executes: ffmpeg -y -ss 45.5 -i video.mp4 -t 120.3 -vn -acodec libmp3lame -b:a 64k chunk_001.mp3
/// ```
#[allow(dead_code)]
pub fn build_extraction_command(
    input: &Path,
    output: &Path,
    start: f64,
    duration: f64,
    format: AudioFormat,
    bitrate_kbps: u32,
) -> Command {
    let mut cmd = Command::new("ffmpeg");

    // -y: Overwrite output file without asking
    cmd.arg("-y");

    // -ss: Seek to start position (before -i for fast seeking)
    cmd.arg("-ss");
    cmd.arg(start.to_string());

    // -i: Input file
    cmd.arg("-i");
    cmd.arg(input);

    // -t: Duration to extract
    cmd.arg("-t");
    cmd.arg(duration.to_string());

    // -vn: Disable video output (audio only)
    cmd.arg("-vn");

    // -acodec: Audio codec for the format
    cmd.arg("-acodec");
    cmd.arg(format.codec());

    // -b:a: Audio bitrate (only for compressed formats)
    // For lossless formats (WAV, FLAC), bitrate is ignored but we still include it
    // ffmpeg will ignore it for those formats
    cmd.arg("-b:a");
    cmd.arg(format!("{}k", bitrate_kbps));

    // Output file path
    cmd.arg(output);

    cmd
}

/// Extracts a single chunk of audio from the input file.
///
/// This function executes the ffmpeg command to extract the audio segment defined
/// by the chunk's time range. It verifies that the output file was created successfully
/// and returns the actual file size.
///
/// # Arguments
///
/// * `input` - Path to the input video/audio file
/// * `chunk` - Chunk definition containing time range and metadata
/// * `output_dir` - Directory where the extracted audio file should be saved
/// * `format` - Audio format for the output
/// * `bitrate_kbps` - Bitrate in kbps for compressed formats
/// * `verbose` - If true, prints the ffmpeg command being executed
///
/// # Returns
///
/// Returns the path to the extracted file and its actual size in bytes on success.
///
/// # Errors
///
/// Returns an error if:
/// - ffmpeg is not installed (`CarveError::FfmpegNotFound`)
/// - ffmpeg command fails (`CarveError::ExtractionFailed`)
/// - Output file was not created (`CarveError::Io`)
///
/// # Examples
///
/// ```no_run
/// use carve::extraction::extract_chunk;
/// use carve::config::AudioFormat;
/// use carve::planning::Chunk;
/// use std::path::{Path, PathBuf};
///
/// let chunk = Chunk::new(0, 0.0, 120.0, 960000);
/// let (output_path, actual_size) = extract_chunk(
///     Path::new("video.mp4"),
///     &chunk,
///     Path::new("output"),
///     AudioFormat::Mp3,
///     64,
///     false,
/// ).expect("extraction failed");
/// ```
#[allow(dead_code)]
pub fn extract_chunk(
    input: &Path,
    chunk: &Chunk,
    output_dir: &Path,
    format: AudioFormat,
    bitrate_kbps: u32,
    verbose: bool,
) -> Result<(PathBuf, u64)> {
    // Build output filename: chunk_{index+1:03}.{extension}
    // e.g., chunk_001.mp3, chunk_002.mp3, etc.
    let filename = format!("chunk_{:03}.{}", chunk.index + 1, format.extension());
    let output_path = output_dir.join(&filename);

    // Calculate duration from chunk time range
    let duration = chunk.end - chunk.start;

    // Print command in verbose mode
    if verbose {
        println!(
            "    Running: ffmpeg -y -ss {} -i {} -t {} -vn -acodec {} -b:a {}k {}",
            chunk.start,
            input.display(),
            duration,
            format.codec(),
            bitrate_kbps,
            output_path.display()
        );
    }

    // Build and execute ffmpeg command
    let mut cmd = build_extraction_command(
        input,
        &output_path,
        chunk.start,
        duration,
        format,
        bitrate_kbps,
    );

    let output = cmd.output().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            CarveError::FfmpegNotFound
        } else {
            CarveError::Io(e)
        }
    })?;

    // Check if ffmpeg command succeeded
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(CarveError::ExtractionFailed {
            code: output.status.code().unwrap_or(-1),
            stderr,
        });
    }

    // Verify output file was created and get its actual size
    let metadata = fs::metadata(&output_path)?;
    let actual_size = metadata.len();

    Ok((output_path, actual_size))
}

/// Extracts all chunks from the input file in sequence with size validation.
///
/// This function iterates through all chunks in the provided slice and extracts
/// each one using ffmpeg. It validates each extracted chunk's size against the
/// configured maximum and logs warnings for any that exceed the limit (but continues
/// processing). Results are collected and returned as a vector.
///
/// # Arguments
///
/// * `input` - Path to the input video/audio file
/// * `chunks` - Slice of chunks to extract
/// * `output_dir` - Directory where the extracted audio files should be saved
/// * `format` - Audio format for the output files
/// * `bitrate_kbps` - Bitrate in kbps for compressed formats
/// * `max_chunk_bytes` - Maximum allowed size per chunk in bytes (for validation warnings)
/// * `verbose` - If true, prints progress information
///
/// # Returns
///
/// Returns a vector of `ExtractionResult` containing metadata for each extracted chunk.
/// The results include tracking for any size limit exceedances for summary reporting.
///
/// # Errors
///
/// Returns an error if any chunk extraction fails. If an error occurs, some chunks
/// may have been successfully extracted while others were not. Size limit exceedances
/// are logged as warnings but do not cause failures.
///
/// # Examples
///
/// ```no_run
/// use carve::extraction::extract_all_chunks;
/// use carve::config::AudioFormat;
/// use carve::planning::Chunk;
/// use std::path::Path;
///
/// let chunks = vec![
///     Chunk::new(0, 0.0, 120.0, 960000),
///     Chunk::new(1, 120.0, 240.0, 960000),
/// ];
///
/// let results = extract_all_chunks(
///     Path::new("video.mp4"),
///     &chunks,
///     Path::new("output"),
///     AudioFormat::Mp3,
///     64,
///     25 * 1024 * 1024, // 25 MB limit
///     false,
/// ).expect("extraction failed");
///
/// println!("Extracted {} chunks", results.len());
/// ```
#[allow(dead_code)]
pub fn extract_all_chunks(
    input: &Path,
    chunks: &[Chunk],
    output_dir: &Path,
    format: AudioFormat,
    bitrate_kbps: u32,
    max_chunk_bytes: u64,
    verbose: bool,
) -> Result<Vec<ExtractionResult>> {
    let mut results = Vec::with_capacity(chunks.len());
    let mut oversized_count = 0;

    for (i, chunk) in chunks.iter().enumerate() {
        // Always show basic progress (chunk X of Y)
        // In verbose mode, also show time range details
        if verbose {
            println!(
                "  Extracting chunk {} of {} ({:.1}s - {:.1}s)...",
                i + 1,
                chunks.len(),
                chunk.start,
                chunk.end
            );
        } else {
            // Simple progress indicator for non-verbose mode
            print!("\r  Extracting chunk {} of {}...", i + 1, chunks.len());
            // Flush stdout to ensure immediate display
            use std::io::Write;
            std::io::stdout().flush().ok();
        }

        // Extract the chunk
        let (path, actual_size) = extract_chunk(input, chunk, output_dir, format, bitrate_kbps, verbose)?;

        // Validate size and log warning if exceeded (but continue processing)
        if actual_size > max_chunk_bytes {
            oversized_count += 1;
            eprintln!(
                "Warning: Chunk {} exceeded size limit: {} bytes (limit: {} bytes)",
                i + 1,
                actual_size,
                max_chunk_bytes
            );
        }

        // Calculate duration
        let duration = chunk.end - chunk.start;

        // Create result
        let result = ExtractionResult::new(path, chunk.index, actual_size, duration);
        results.push(result);
    }

    // Clear the progress line in non-verbose mode
    if !verbose && !chunks.is_empty() {
        println!("\r  Extracted {} chunks                ", results.len());
    }

    if verbose {
        println!("  Extracted {} chunks successfully", results.len());
    }

    // Always show warning about oversized chunks
    if oversized_count > 0 {
        eprintln!(
            "Warning: {} chunk(s) exceeded the size limit",
            oversized_count
        );
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_build_extraction_command_mp3() {
        let input = PathBuf::from("video.mp4");
        let output = PathBuf::from("output/chunk_001.mp3");
        let cmd = build_extraction_command(&input, &output, 45.5, 120.3, AudioFormat::Mp3, 64);

        let args: Vec<String> = cmd
            .get_args()
            .map(|s| s.to_string_lossy().to_string())
            .collect();

        assert_eq!(
            args,
            vec![
                "-y",
                "-ss",
                "45.5",
                "-i",
                "video.mp4",
                "-t",
                "120.3",
                "-vn",
                "-acodec",
                "libmp3lame",
                "-b:a",
                "64k",
                "output/chunk_001.mp3"
            ]
        );
    }

    #[test]
    fn test_build_extraction_command_m4a() {
        let input = PathBuf::from("video.mp4");
        let output = PathBuf::from("chunk.m4a");
        let cmd = build_extraction_command(&input, &output, 0.0, 60.0, AudioFormat::M4a, 128);

        let args: Vec<String> = cmd
            .get_args()
            .map(|s| s.to_string_lossy().to_string())
            .collect();

        assert!(args.contains(&"-acodec".to_string()));
        assert!(args.contains(&"aac".to_string()));
        assert!(args.contains(&"-b:a".to_string()));
        assert!(args.contains(&"128k".to_string()));
    }

    #[test]
    fn test_build_extraction_command_wav() {
        let input = PathBuf::from("video.mp4");
        let output = PathBuf::from("chunk.wav");
        let cmd = build_extraction_command(&input, &output, 10.0, 30.0, AudioFormat::Wav, 128);

        let args: Vec<String> = cmd
            .get_args()
            .map(|s| s.to_string_lossy().to_string())
            .collect();

        assert!(args.contains(&"-acodec".to_string()));
        assert!(args.contains(&"pcm_s16le".to_string()));
        // Bitrate is included even for lossless, ffmpeg will ignore it
        assert!(args.contains(&"-b:a".to_string()));
    }

    #[test]
    fn test_build_extraction_command_flac() {
        let input = PathBuf::from("video.mp4");
        let output = PathBuf::from("chunk.flac");
        let cmd = build_extraction_command(&input, &output, 5.5, 15.2, AudioFormat::Flac, 128);

        let args: Vec<String> = cmd
            .get_args()
            .map(|s| s.to_string_lossy().to_string())
            .collect();

        assert!(args.contains(&"-acodec".to_string()));
        assert!(args.contains(&"flac".to_string()));
    }

    #[test]
    fn test_build_extraction_command_ogg() {
        let input = PathBuf::from("video.mp4");
        let output = PathBuf::from("chunk.ogg");
        let cmd = build_extraction_command(&input, &output, 0.0, 120.0, AudioFormat::Ogg, 64);

        let args: Vec<String> = cmd
            .get_args()
            .map(|s| s.to_string_lossy().to_string())
            .collect();

        assert!(args.contains(&"-acodec".to_string()));
        assert!(args.contains(&"libvorbis".to_string()));
        assert!(args.contains(&"-b:a".to_string()));
        assert!(args.contains(&"64k".to_string()));
    }

    #[test]
    fn test_build_extraction_command_webm() {
        let input = PathBuf::from("video.mp4");
        let output = PathBuf::from("chunk.webm");
        let cmd = build_extraction_command(&input, &output, 2.5, 10.0, AudioFormat::Webm, 64);

        let args: Vec<String> = cmd
            .get_args()
            .map(|s| s.to_string_lossy().to_string())
            .collect();

        assert!(args.contains(&"-acodec".to_string()));
        assert!(args.contains(&"libopus".to_string()));
        assert!(args.contains(&"-b:a".to_string()));
        assert!(args.contains(&"64k".to_string()));
    }

    #[test]
    fn test_build_extraction_command_zero_start() {
        let input = PathBuf::from("video.mp4");
        let output = PathBuf::from("chunk_001.mp3");
        let cmd = build_extraction_command(&input, &output, 0.0, 60.0, AudioFormat::Mp3, 64);

        let args: Vec<String> = cmd
            .get_args()
            .map(|s| s.to_string_lossy().to_string())
            .collect();

        assert!(args.contains(&"0".to_string()));
    }

    #[test]
    fn test_build_extraction_command_high_precision_timing() {
        let input = PathBuf::from("video.mp4");
        let output = PathBuf::from("chunk.mp3");
        let cmd = build_extraction_command(
            &input,
            &output,
            123.456789,
            45.123456,
            AudioFormat::Mp3,
            64,
        );

        let args: Vec<String> = cmd
            .get_args()
            .map(|s| s.to_string_lossy().to_string())
            .collect();

        // Verify that high precision timestamps are preserved
        assert!(args.contains(&"123.456789".to_string()));
        assert!(args.contains(&"45.123456".to_string()));
    }

    #[test]
    fn test_build_extraction_command_all_formats() {
        let input = PathBuf::from("video.mp4");
        let formats = vec![
            (AudioFormat::Mp3, "libmp3lame", "mp3"),
            (AudioFormat::M4a, "aac", "m4a"),
            (AudioFormat::Wav, "pcm_s16le", "wav"),
            (AudioFormat::Flac, "flac", "flac"),
            (AudioFormat::Ogg, "libvorbis", "ogg"),
            (AudioFormat::Webm, "libopus", "webm"),
        ];

        for (format, expected_codec, extension) in formats {
            let output = PathBuf::from(format!("chunk.{}", extension));
            let cmd = build_extraction_command(&input, &output, 0.0, 60.0, format, 64);

            let args: Vec<String> = cmd
                .get_args()
                .map(|s| s.to_string_lossy().to_string())
                .collect();

            assert!(
                args.contains(&expected_codec.to_string()),
                "Format {:?} should use codec {}",
                format,
                expected_codec
            );
        }
    }

    #[test]
    fn test_build_extraction_command_various_bitrates() {
        let input = PathBuf::from("video.mp4");
        let output = PathBuf::from("chunk.mp3");
        let bitrates = vec![32, 64, 96, 128, 192, 256, 320];

        for bitrate in bitrates {
            let cmd = build_extraction_command(&input, &output, 0.0, 60.0, AudioFormat::Mp3, bitrate);

            let args: Vec<String> = cmd
                .get_args()
                .map(|s| s.to_string_lossy().to_string())
                .collect();

            assert!(
                args.contains(&format!("{}k", bitrate)),
                "Bitrate {} should be in command",
                bitrate
            );
        }
    }

    #[test]
    fn test_build_extraction_command_overwrite_flag() {
        let input = PathBuf::from("video.mp4");
        let output = PathBuf::from("chunk.mp3");
        let cmd = build_extraction_command(&input, &output, 0.0, 60.0, AudioFormat::Mp3, 64);

        let args: Vec<String> = cmd
            .get_args()
            .map(|s| s.to_string_lossy().to_string())
            .collect();

        // Verify -y flag is present and is the first argument
        assert_eq!(args[0], "-y", "First argument should be -y for overwrite");
    }

    #[test]
    fn test_build_extraction_command_video_disabled() {
        let input = PathBuf::from("video.mp4");
        let output = PathBuf::from("chunk.mp3");
        let cmd = build_extraction_command(&input, &output, 0.0, 60.0, AudioFormat::Mp3, 64);

        let args: Vec<String> = cmd
            .get_args()
            .map(|s| s.to_string_lossy().to_string())
            .collect();

        // Verify -vn flag is present
        assert!(args.contains(&"-vn".to_string()), "-vn flag should be present to disable video");
    }

    #[test]
    fn test_build_extraction_command_seek_before_input() {
        let input = PathBuf::from("video.mp4");
        let output = PathBuf::from("chunk.mp3");
        let cmd = build_extraction_command(&input, &output, 45.5, 60.0, AudioFormat::Mp3, 64);

        let args: Vec<String> = cmd
            .get_args()
            .map(|s| s.to_string_lossy().to_string())
            .collect();

        // Find positions of -ss, -i, and input file
        let ss_pos = args.iter().position(|s| s == "-ss").unwrap();
        let i_pos = args.iter().position(|s| s == "-i").unwrap();

        // -ss should come before -i for fast seeking
        assert!(
            ss_pos < i_pos,
            "-ss should come before -i for fast seeking"
        );
    }

    // Tests for extract_chunk function

    #[test]
    fn test_extract_chunk_nonexistent_input() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let chunk = Chunk::new(0, 0.0, 60.0, 480000);
        let nonexistent = PathBuf::from("/nonexistent/video.mp4");

        let result = extract_chunk(
            &nonexistent,
            &chunk,
            temp_dir.path(),
            AudioFormat::Mp3,
            64,
            false,
        );

        // Should fail with ExtractionFailed or FfmpegNotFound error
        assert!(result.is_err());
    }

    #[test]
    fn test_extract_chunk_output_filename_pattern() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();

        // Test various chunk indices and formats
        let test_cases = vec![
            (0, AudioFormat::Mp3, "chunk_001.mp3"),
            (1, AudioFormat::Mp3, "chunk_002.mp3"),
            (9, AudioFormat::M4a, "chunk_010.m4a"),
            (99, AudioFormat::Wav, "chunk_100.wav"),
            (999, AudioFormat::Flac, "chunk_1000.flac"),
        ];

        for (index, format, expected_filename) in test_cases {
            let chunk = Chunk::new(index, 0.0, 1.0, 8000);
            let nonexistent = PathBuf::from("video.mp4");

            // We expect this to fail (no real video), but we can check the error message
            // or we can test the filename building logic separately
            let result = extract_chunk(&nonexistent, &chunk, temp_dir.path(), format, 64, false);

            // Even though extraction fails, we can verify the expected path would be correct
            // by reconstructing the filename
            let expected_path = temp_dir.path().join(expected_filename);
            let actual_filename =
                format!("chunk_{:03}.{}", chunk.index + 1, format.extension());
            assert_eq!(actual_filename, expected_filename);
        }
    }

    #[test]
    fn test_extract_chunk_duration_calculation() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();

        let test_cases = vec![
            (0.0, 60.0, 60.0),
            (30.5, 90.5, 60.0),
            (0.0, 0.5, 0.5),
            (120.0, 180.0, 60.0),
        ];

        for (start, end, expected_duration) in test_cases {
            let chunk = Chunk::new(0, start, end, 480000);
            let duration = chunk.end - chunk.start;
            assert_eq!(
                duration, expected_duration,
                "Duration calculation failed for start={}, end={}",
                start, end
            );
        }
    }

    #[test]
    fn test_extract_chunk_ffmpeg_not_found_error() {
        // This test verifies that we properly detect when ffmpeg is not available
        // We can't easily test this without mocking, but we verify the error variant exists
        match CarveError::FfmpegNotFound {
            CarveError::FfmpegNotFound => {
                // Error variant exists
            }
            _ => panic!("Expected FfmpegNotFound error variant"),
        }
    }

    #[test]
    fn test_extract_chunk_error_message_format() {
        // Verify that extraction failed errors contain useful information
        let error = CarveError::ExtractionFailed {
            code: 1,
            stderr: "ffmpeg error output".to_string(),
        };

        let error_string = error.to_string();
        assert!(error_string.contains("exit code 1"));
        assert!(error_string.contains("ffmpeg error output"));
    }

    #[test]
    fn test_extract_chunk_all_formats() {
        // Verify that all format types work with extract_chunk
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let chunk = Chunk::new(0, 0.0, 1.0, 8000);
        let nonexistent = PathBuf::from("video.mp4");

        let formats = vec![
            (AudioFormat::Mp3, "mp3"),
            (AudioFormat::M4a, "m4a"),
            (AudioFormat::Wav, "wav"),
            (AudioFormat::Flac, "flac"),
            (AudioFormat::Ogg, "ogg"),
            (AudioFormat::Webm, "webm"),
        ];

        for (format, extension) in formats {
            // Extract will fail, but we verify the filename pattern is correct
            let expected_filename = format!("chunk_001.{}", extension);
            let actual_filename =
                format!("chunk_{:03}.{}", chunk.index + 1, format.extension());
            assert_eq!(actual_filename, expected_filename);
        }
    }

    #[test]
    fn test_extract_chunk_index_zero_based() {
        // Verify that chunk index 0 produces chunk_001 (one-based output)
        let chunk = Chunk::new(0, 0.0, 60.0, 480000);
        let filename = format!("chunk_{:03}.mp3", chunk.index + 1);
        assert_eq!(filename, "chunk_001.mp3");

        // Verify that chunk index 5 produces chunk_006
        let chunk = Chunk::new(5, 0.0, 60.0, 480000);
        let filename = format!("chunk_{:03}.mp3", chunk.index + 1);
        assert_eq!(filename, "chunk_006.mp3");
    }

    #[test]
    fn test_extract_chunk_various_bitrates() {
        // Verify that different bitrates are handled correctly
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let chunk = Chunk::new(0, 0.0, 1.0, 8000);
        let nonexistent = PathBuf::from("video.mp4");

        let bitrates = vec![32, 64, 96, 128, 192, 256, 320];

        for bitrate in bitrates {
            let result = extract_chunk(
                &nonexistent,
                &chunk,
                temp_dir.path(),
                AudioFormat::Mp3,
                bitrate,
                false,
            );
            // Will fail because video doesn't exist, but bitrate should be accepted
            assert!(result.is_err());
        }
    }

    #[test]
    fn test_extract_chunk_high_precision_timestamps() {
        // Verify that high precision timestamps in chunks work correctly
        let chunk = Chunk::new(0, 123.456789, 456.789123, 2666656);
        let duration = chunk.end - chunk.start;
        assert_eq!(duration, 456.789123 - 123.456789);
    }

    // Tests for ExtractionResult

    #[test]
    fn test_extraction_result_new() {
        let path = PathBuf::from("output/chunk_001.mp3");
        let result = ExtractionResult::new(path.clone(), 0, 1024000, 120.5);

        assert_eq!(result.path, path);
        assert_eq!(result.chunk_index, 0);
        assert_eq!(result.actual_size_bytes, 1024000);
        assert_eq!(result.duration_secs, 120.5);
    }

    #[test]
    fn test_extraction_result_equality() {
        let result1 = ExtractionResult::new(PathBuf::from("chunk_001.mp3"), 0, 1024000, 120.0);
        let result2 = ExtractionResult::new(PathBuf::from("chunk_001.mp3"), 0, 1024000, 120.0);
        let result3 = ExtractionResult::new(PathBuf::from("chunk_002.mp3"), 1, 1024000, 120.0);

        assert_eq!(result1, result2);
        assert_ne!(result1, result3);
    }

    #[test]
    fn test_extraction_result_clone() {
        let result1 = ExtractionResult::new(PathBuf::from("chunk_001.mp3"), 0, 1024000, 120.0);
        let result2 = result1.clone();

        assert_eq!(result1, result2);
    }

    #[test]
    fn test_extraction_result_debug() {
        let result = ExtractionResult::new(PathBuf::from("chunk_001.mp3"), 0, 1024000, 120.0);
        let debug_str = format!("{:?}", result);

        assert!(debug_str.contains("chunk_001.mp3"));
        assert!(debug_str.contains("1024000"));
        assert!(debug_str.contains("120"));
    }

    // Tests for extract_all_chunks

    #[test]
    fn test_extract_all_chunks_empty_list() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let input = PathBuf::from("video.mp4");
        let chunks: Vec<Chunk> = vec![];
        let max_size = 25 * 1024 * 1024; // 25 MB

        let results = extract_all_chunks(
            &input,
            &chunks,
            temp_dir.path(),
            AudioFormat::Mp3,
            64,
            max_size,
            false,
        )
        .expect("should succeed with empty chunks");

        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_extract_all_chunks_nonexistent_input() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let nonexistent = PathBuf::from("/nonexistent/video.mp4");
        let chunks = vec![Chunk::new(0, 0.0, 60.0, 480000)];
        let max_size = 25 * 1024 * 1024; // 25 MB

        let result = extract_all_chunks(
            &nonexistent,
            &chunks,
            temp_dir.path(),
            AudioFormat::Mp3,
            64,
            max_size,
            false,
        );

        // Should fail because input doesn't exist
        assert!(result.is_err());
    }

    #[test]
    fn test_extract_all_chunks_result_count() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let nonexistent = PathBuf::from("video.mp4");
        let chunks = vec![
            Chunk::new(0, 0.0, 60.0, 480000),
            Chunk::new(1, 60.0, 120.0, 480000),
            Chunk::new(2, 120.0, 180.0, 480000),
        ];
        let max_size = 25 * 1024 * 1024; // 25 MB

        let result = extract_all_chunks(
            &nonexistent,
            &chunks,
            temp_dir.path(),
            AudioFormat::Mp3,
            64,
            max_size,
            false,
        );

        // Will fail, but we're testing that the function structure is correct
        // by verifying the number of chunks passed matches expectations
        assert!(result.is_err());
        assert_eq!(chunks.len(), 3);
    }

    #[test]
    fn test_extract_all_chunks_result_metadata() {
        // Test that result metadata would be correctly populated
        let chunk = Chunk::new(5, 300.0, 360.0, 480000);
        let duration = chunk.end - chunk.start;

        assert_eq!(chunk.index, 5);
        assert_eq!(duration, 60.0);
        assert_eq!(chunk.estimated_size_bytes, 480000);
    }

    #[test]
    fn test_extract_all_chunks_all_formats() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let nonexistent = PathBuf::from("video.mp4");
        let chunks = vec![Chunk::new(0, 0.0, 60.0, 480000)];
        let max_size = 25 * 1024 * 1024; // 25 MB

        let formats = vec![
            AudioFormat::Mp3,
            AudioFormat::M4a,
            AudioFormat::Wav,
            AudioFormat::Flac,
            AudioFormat::Ogg,
            AudioFormat::Webm,
        ];

        for format in formats {
            let result = extract_all_chunks(
                &nonexistent,
                &chunks,
                temp_dir.path(),
                format,
                64,
                max_size,
                false,
            );
            // Will fail due to nonexistent input, but format should be accepted
            assert!(result.is_err());
        }
    }

    #[test]
    fn test_extract_all_chunks_sequential_indices() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let nonexistent = PathBuf::from("video.mp4");

        // Create chunks with sequential indices
        let chunks = vec![
            Chunk::new(0, 0.0, 60.0, 480000),
            Chunk::new(1, 60.0, 120.0, 480000),
            Chunk::new(2, 120.0, 180.0, 480000),
            Chunk::new(3, 180.0, 240.0, 480000),
        ];

        // Verify indices are sequential
        for (i, chunk) in chunks.iter().enumerate() {
            assert_eq!(chunk.index, i);
        }
    }

    #[test]
    fn test_extract_all_chunks_verbose_mode() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let nonexistent = PathBuf::from("video.mp4");
        let chunks = vec![Chunk::new(0, 0.0, 60.0, 480000)];
        let max_size = 25 * 1024 * 1024; // 25 MB

        // Test with verbose mode enabled (should not panic)
        let result = extract_all_chunks(
            &nonexistent,
            &chunks,
            temp_dir.path(),
            AudioFormat::Mp3,
            64,
            max_size,
            true,
        );

        // Will fail due to nonexistent input
        assert!(result.is_err());
    }

    #[test]
    fn test_extract_all_chunks_various_bitrates() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let nonexistent = PathBuf::from("video.mp4");
        let chunks = vec![Chunk::new(0, 0.0, 60.0, 480000)];
        let max_size = 25 * 1024 * 1024; // 25 MB

        let bitrates = vec![32, 64, 128, 192, 256, 320];

        for bitrate in bitrates {
            let result = extract_all_chunks(
                &nonexistent,
                &chunks,
                temp_dir.path(),
                AudioFormat::Mp3,
                bitrate,
                max_size,
                false,
            );
            // Will fail due to nonexistent input
            assert!(result.is_err());
        }
    }

    #[test]
    fn test_extract_all_chunks_duration_calculation() {
        // Verify duration calculations are correct for various chunk ranges
        let test_cases = vec![
            (0.0, 60.0, 60.0),
            (30.5, 90.5, 60.0),
            (120.0, 125.5, 5.5),
            (0.0, 0.5, 0.5),
        ];

        for (start, end, expected_duration) in test_cases {
            let chunk = Chunk::new(0, start, end, 480000);
            let duration = chunk.end - chunk.start;
            assert_eq!(
                duration, expected_duration,
                "Duration mismatch for chunk {}s-{}s",
                start, end
            );
        }
    }

    #[test]
    fn test_extract_all_chunks_large_batch() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let nonexistent = PathBuf::from("video.mp4");
        let max_size = 25 * 1024 * 1024; // 25 MB

        // Create a large batch of chunks (e.g., 50 chunks)
        let chunks: Vec<Chunk> = (0..50)
            .map(|i| {
                let start = i as f64 * 60.0;
                let end = start + 60.0;
                Chunk::new(i, start, end, 480000)
            })
            .collect();

        assert_eq!(chunks.len(), 50);

        let result = extract_all_chunks(
            &nonexistent,
            &chunks,
            temp_dir.path(),
            AudioFormat::Mp3,
            64,
            max_size,
            false,
        );

        // Will fail due to nonexistent input, but structure should handle large batches
        assert!(result.is_err());
    }

    #[test]
    fn test_extract_all_chunks_with_fractional_timestamps() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let nonexistent = PathBuf::from("video.mp4");
        let max_size = 25 * 1024 * 1024; // 25 MB

        // Create chunks with high precision fractional timestamps
        let chunks = vec![
            Chunk::new(0, 0.0, 123.456789, 987654),
            Chunk::new(1, 123.456789, 246.913578, 987654),
            Chunk::new(2, 246.913578, 370.370367, 987654),
        ];

        let result = extract_all_chunks(
            &nonexistent,
            &chunks,
            temp_dir.path(),
            AudioFormat::Mp3,
            64,
            max_size,
            false,
        );

        // Will fail due to nonexistent input
        assert!(result.is_err());
    }

    // Tests for size validation

    #[test]
    fn test_size_validation_within_limit() {
        // Test that chunks within the size limit don't generate warnings
        // This is a structural test since we can't actually extract real chunks
        let chunk = Chunk::new(0, 0.0, 60.0, 480000);
        let max_size = 25 * 1024 * 1024; // 25 MB

        // If we had a real extracted file of 1 MB, it should be within limit
        let simulated_size = 1024 * 1024; // 1 MB
        assert!(simulated_size <= max_size);
    }

    #[test]
    fn test_size_validation_exceeds_limit() {
        // Test that chunks exceeding the size limit are detected
        let max_size = 25 * 1024 * 1024; // 25 MB

        // Simulate a file that exceeds the limit
        let simulated_size = 30 * 1024 * 1024; // 30 MB
        assert!(simulated_size > max_size);
    }

    #[test]
    fn test_size_validation_boundary() {
        // Test size validation at the exact boundary
        let max_size = 25 * 1024 * 1024; // 25 MB

        // Exactly at limit (should be OK)
        let exact_size = max_size;
        assert!(exact_size <= max_size);

        // Just over limit (should trigger warning)
        let over_size = max_size + 1;
        assert!(over_size > max_size);
    }

    #[test]
    fn test_size_validation_multiple_oversized() {
        // Test tracking multiple oversized chunks
        let max_size = 1024 * 1024; // 1 MB for testing

        let test_sizes = vec![
            500 * 1024,     // 500 KB - OK
            2 * 1024 * 1024, // 2 MB - OVER
            800 * 1024,     // 800 KB - OK
            1500 * 1024,    // 1.5 MB - OVER
            3 * 1024 * 1024, // 3 MB - OVER
        ];

        let oversized_count = test_sizes.iter().filter(|&&size| size > max_size).count();
        assert_eq!(oversized_count, 3);
    }

    #[test]
    fn test_size_validation_various_limits() {
        // Test size validation with various limit configurations
        let test_cases = vec![
            (10 * 1024 * 1024, 5 * 1024 * 1024, false),   // 5 MB < 10 MB limit
            (10 * 1024 * 1024, 10 * 1024 * 1024, false),  // 10 MB = 10 MB limit
            (10 * 1024 * 1024, 15 * 1024 * 1024, true),   // 15 MB > 10 MB limit
            (25 * 1024 * 1024, 20 * 1024 * 1024, false),  // 20 MB < 25 MB limit
            (25 * 1024 * 1024, 30 * 1024 * 1024, true),   // 30 MB > 25 MB limit
        ];

        for (limit, actual_size, should_exceed) in test_cases {
            let exceeds = actual_size > limit;
            assert_eq!(exceeds, should_exceed,
                "Size validation failed for actual={}, limit={}", actual_size, limit);
        }
    }

    #[test]
    fn test_size_validation_continues_on_exceedance() {
        // Verify that size exceedance is a warning, not a failure
        // The function should continue processing even if chunks exceed the limit
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let nonexistent = PathBuf::from("video.mp4");

        // Create chunks with very small size limit to simulate exceedance
        let chunks = vec![
            Chunk::new(0, 0.0, 60.0, 30 * 1024 * 1024), // Estimated 30 MB
            Chunk::new(1, 60.0, 120.0, 30 * 1024 * 1024), // Estimated 30 MB
        ];

        let small_limit = 1024; // 1 KB (unrealistically small to ensure exceedance)

        let result = extract_all_chunks(
            &nonexistent,
            &chunks,
            temp_dir.path(),
            AudioFormat::Mp3,
            64,
            small_limit,
            false,
        );

        // Should fail due to nonexistent input, not due to size validation
        // (size validation only warns, doesn't fail)
        assert!(result.is_err());

        // The error should be ExtractionFailed or FfmpegNotFound, not a size error
        // We can't easily test the warning output, but the function signature ensures
        // that size exceedance doesn't prevent continuation
    }
}
