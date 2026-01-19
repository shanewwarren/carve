// Audio extraction with ffmpeg

use crate::config::AudioFormat;
use std::path::Path;
use std::process::Command;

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
}
