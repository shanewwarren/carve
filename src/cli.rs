// CLI argument definitions

use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "carve")]
#[command(about = "Split video files into transcription-ready audio chunks")]
#[command(version)]
pub struct Args {
    /// Input video file path
    #[arg(value_name = "INPUT")]
    pub input: PathBuf,

    /// Output directory (default: input filename without extension)
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Maximum chunk size in MB (default: 25 for Whisper API)
    #[arg(short = 's', long, default_value = "25")]
    pub max_size: u32,

    /// Output audio format
    #[arg(short, long, default_value = "mp3", value_parser = ["mp3", "m4a", "wav", "flac", "ogg", "webm"])]
    pub format: String,

    /// Audio bitrate in kbps (default: 64 for mp3, ignored for wav)
    #[arg(short, long)]
    pub bitrate: Option<u32>,

    /// Silence detection noise threshold in dB (default: -30)
    #[arg(long, default_value = "-30", allow_negative_numbers = true)]
    pub silence_threshold: i32,

    /// Minimum silence duration in seconds (default: 0.5)
    #[arg(long, default_value = "0.5")]
    pub silence_duration: f32,

    /// Disable silence detection (use fixed-interval splitting)
    #[arg(long)]
    pub no_silence_detection: bool,

    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,

    /// Overwrite output directory if it exists
    #[arg(long)]
    pub overwrite: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn test_args_help() {
        // Verify that the help message can be generated without panicking
        Args::command().debug_assert();
    }

    #[test]
    fn test_args_defaults() {
        // Test parsing with only required argument
        let args = Args::try_parse_from(&["carve", "video.mp4"]).unwrap();
        assert_eq!(args.input, PathBuf::from("video.mp4"));
        assert_eq!(args.output, None);
        assert_eq!(args.max_size, 25);
        assert_eq!(args.format, "mp3");
        assert_eq!(args.bitrate, None);
        assert_eq!(args.silence_threshold, -30);
        assert_eq!(args.silence_duration, 0.5);
        assert_eq!(args.no_silence_detection, false);
        assert_eq!(args.verbose, false);
        assert_eq!(args.overwrite, false);
    }

    #[test]
    fn test_args_custom_values() {
        // Test parsing with all custom arguments
        let args = Args::try_parse_from(&[
            "carve",
            "video.mp4",
            "--output", "chunks",
            "--max-size", "20",
            "--format", "m4a",
            "--bitrate", "128",
            "--silence-threshold", "-25",
            "--silence-duration", "0.3",
            "--no-silence-detection",
            "--verbose",
            "--overwrite",
        ]).unwrap();

        assert_eq!(args.input, PathBuf::from("video.mp4"));
        assert_eq!(args.output, Some(PathBuf::from("chunks")));
        assert_eq!(args.max_size, 20);
        assert_eq!(args.format, "m4a");
        assert_eq!(args.bitrate, Some(128));
        assert_eq!(args.silence_threshold, -25);
        assert_eq!(args.silence_duration, 0.3);
        assert_eq!(args.no_silence_detection, true);
        assert_eq!(args.verbose, true);
        assert_eq!(args.overwrite, true);
    }

    #[test]
    fn test_args_short_flags() {
        // Test short form flags
        let args = Args::try_parse_from(&[
            "carve",
            "video.mp4",
            "-o", "chunks",
            "-s", "20",
            "-f", "m4a",
            "-b", "128",
            "-v",
        ]).unwrap();

        assert_eq!(args.output, Some(PathBuf::from("chunks")));
        assert_eq!(args.max_size, 20);
        assert_eq!(args.format, "m4a");
        assert_eq!(args.bitrate, Some(128));
        assert_eq!(args.verbose, true);
    }

    #[test]
    fn test_args_invalid_format() {
        // Test that invalid format is rejected
        let result = Args::try_parse_from(&[
            "carve",
            "video.mp4",
            "--format", "invalid",
        ]);
        assert!(result.is_err());
    }

    #[test]
    fn test_args_all_valid_formats() {
        // Test all valid formats
        let formats = vec!["mp3", "m4a", "wav", "flac", "ogg", "webm"];
        for format in formats {
            let args = Args::try_parse_from(&[
                "carve",
                "video.mp4",
                "--format", format,
            ]).unwrap();
            assert_eq!(args.format, format);
        }
    }
}
