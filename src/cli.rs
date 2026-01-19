// CLI argument definitions

use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

/// Top-level CLI struct that supports both subcommands and backward-compatible usage.
///
/// Supports:
/// - `carve split video.mp4` (explicit subcommand)
/// - `carve video.mp4` (backward compatible, treated as split)
/// - `carve upgrade` (check for and install updates)
/// - `carve upgrade --check` (check for updates only)
#[derive(Parser, Debug)]
#[command(name = "carve")]
#[command(about = "Split video files into transcription-ready audio chunks")]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Input video file path (backward compatibility: used when no subcommand specified)
    #[arg(value_name = "INPUT")]
    pub input: Option<PathBuf>,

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

    /// Preview chunks without creating files
    #[arg(long)]
    pub dry_run: bool,
}

/// Available subcommands.
#[derive(Subcommand, Debug)]
pub enum Command {
    /// Split a video file into audio chunks
    Split(SplitArgs),

    /// Check for and install updates
    Upgrade(UpgradeArgs),
}

/// Arguments for the split subcommand.
#[derive(Args, Debug)]
pub struct SplitArgs {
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

    /// Preview chunks without creating files
    #[arg(long)]
    pub dry_run: bool,
}

/// Arguments for the upgrade subcommand.
#[derive(Args, Debug)]
pub struct UpgradeArgs {
    /// Only check for updates, don't install
    #[arg(long)]
    pub check: bool,
}

impl Cli {
    /// Resolves the CLI arguments into a concrete command.
    ///
    /// If a subcommand was specified, returns it directly.
    /// If no subcommand but an input file was provided, constructs a Split command.
    /// Returns None if neither subcommand nor input file was provided.
    pub fn resolve_command(self) -> Option<Command> {
        match self.command {
            Some(cmd) => Some(cmd),
            None => {
                // Backward compatibility: treat positional arg as split input
                self.input.map(|input| {
                    Command::Split(SplitArgs {
                        input,
                        output: self.output,
                        max_size: self.max_size,
                        format: self.format,
                        bitrate: self.bitrate,
                        silence_threshold: self.silence_threshold,
                        silence_duration: self.silence_duration,
                        no_silence_detection: self.no_silence_detection,
                        verbose: self.verbose,
                        overwrite: self.overwrite,
                        dry_run: self.dry_run,
                    })
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn test_cli_help() {
        // Verify that the help message can be generated without panicking
        Cli::command().debug_assert();
    }

    #[test]
    fn test_cli_backward_compat_defaults() {
        // Test parsing with only input file (backward compatible)
        let cli = Cli::try_parse_from(&["carve", "video.mp4"]).unwrap();
        let cmd = cli.resolve_command().unwrap();

        match cmd {
            Command::Split(args) => {
                assert_eq!(args.input, PathBuf::from("video.mp4"));
                assert_eq!(args.output, None);
                assert_eq!(args.max_size, 25);
                assert_eq!(args.format, "mp3");
                assert_eq!(args.bitrate, None);
                assert_eq!(args.silence_threshold, -30);
                assert_eq!(args.silence_duration, 0.5);
                assert!(!args.no_silence_detection);
                assert!(!args.verbose);
                assert!(!args.overwrite);
                assert!(!args.dry_run);
            }
            _ => panic!("Expected Split command"),
        }
    }

    #[test]
    fn test_cli_backward_compat_custom_values() {
        // Test parsing with all custom arguments (backward compatible)
        let cli = Cli::try_parse_from(&[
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
        let cmd = cli.resolve_command().unwrap();

        match cmd {
            Command::Split(args) => {
                assert_eq!(args.input, PathBuf::from("video.mp4"));
                assert_eq!(args.output, Some(PathBuf::from("chunks")));
                assert_eq!(args.max_size, 20);
                assert_eq!(args.format, "m4a");
                assert_eq!(args.bitrate, Some(128));
                assert_eq!(args.silence_threshold, -25);
                assert_eq!(args.silence_duration, 0.3);
                assert!(args.no_silence_detection);
                assert!(args.verbose);
                assert!(args.overwrite);
            }
            _ => panic!("Expected Split command"),
        }
    }

    #[test]
    fn test_cli_split_subcommand() {
        // Test explicit split subcommand
        let cli = Cli::try_parse_from(&[
            "carve",
            "split",
            "video.mp4",
            "-o", "chunks",
            "-s", "20",
        ]).unwrap();
        let cmd = cli.resolve_command().unwrap();

        match cmd {
            Command::Split(args) => {
                assert_eq!(args.input, PathBuf::from("video.mp4"));
                assert_eq!(args.output, Some(PathBuf::from("chunks")));
                assert_eq!(args.max_size, 20);
            }
            _ => panic!("Expected Split command"),
        }
    }

    #[test]
    fn test_cli_upgrade_subcommand() {
        // Test upgrade subcommand
        let cli = Cli::try_parse_from(&["carve", "upgrade"]).unwrap();
        let cmd = cli.resolve_command().unwrap();

        match cmd {
            Command::Upgrade(args) => {
                assert!(!args.check);
            }
            _ => panic!("Expected Upgrade command"),
        }
    }

    #[test]
    fn test_cli_upgrade_check() {
        // Test upgrade --check
        let cli = Cli::try_parse_from(&["carve", "upgrade", "--check"]).unwrap();
        let cmd = cli.resolve_command().unwrap();

        match cmd {
            Command::Upgrade(args) => {
                assert!(args.check);
            }
            _ => panic!("Expected Upgrade command"),
        }
    }

    #[test]
    fn test_cli_no_command_no_input() {
        // Test with no subcommand and no input file
        let cli = Cli::try_parse_from(&["carve"]).unwrap();
        let cmd = cli.resolve_command();
        assert!(cmd.is_none());
    }

    #[test]
    fn test_cli_invalid_format() {
        // Test that invalid format is rejected (backward compat)
        let result = Cli::try_parse_from(&[
            "carve",
            "video.mp4",
            "--format", "invalid",
        ]);
        assert!(result.is_err());
    }

    #[test]
    fn test_cli_all_valid_formats() {
        // Test all valid formats (backward compat)
        let formats = vec!["mp3", "m4a", "wav", "flac", "ogg", "webm"];
        for format in formats {
            let cli = Cli::try_parse_from(&[
                "carve",
                "video.mp4",
                "--format", format,
            ]).unwrap();
            let cmd = cli.resolve_command().unwrap();
            match cmd {
                Command::Split(args) => {
                    assert_eq!(args.format, format);
                }
                _ => panic!("Expected Split command"),
            }
        }
    }

    #[test]
    fn test_cli_dry_run_flag() {
        // Test --dry-run flag (backward compat)
        let cli = Cli::try_parse_from(&[
            "carve",
            "video.mp4",
            "--dry-run",
        ]).unwrap();
        let cmd = cli.resolve_command().unwrap();

        match cmd {
            Command::Split(args) => {
                assert!(args.dry_run);
            }
            _ => panic!("Expected Split command"),
        }
    }

    #[test]
    fn test_cli_split_subcommand_dry_run() {
        // Test --dry-run flag with split subcommand
        let cli = Cli::try_parse_from(&[
            "carve",
            "split",
            "video.mp4",
            "--dry-run",
        ]).unwrap();
        let cmd = cli.resolve_command().unwrap();

        match cmd {
            Command::Split(args) => {
                assert!(args.dry_run);
            }
            _ => panic!("Expected Split command"),
        }
    }
}
