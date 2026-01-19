// Validated configuration

use crate::cli::SplitArgs;
use crate::error::{CarveError, Result};
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

/// Audio output format options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum AudioFormat {
    Mp3,
    M4a,
    Wav,
    Flac,
    Ogg,
    Webm,
}

impl AudioFormat {
    /// Returns the file extension for this format
    #[allow(dead_code)]
    pub fn extension(&self) -> &'static str {
        match self {
            AudioFormat::Mp3 => "mp3",
            AudioFormat::M4a => "m4a",
            AudioFormat::Wav => "wav",
            AudioFormat::Flac => "flac",
            AudioFormat::Ogg => "ogg",
            AudioFormat::Webm => "webm",
        }
    }

    /// Returns the ffmpeg codec name for this format
    #[allow(dead_code)]
    pub fn codec(&self) -> &'static str {
        match self {
            AudioFormat::Mp3 => "libmp3lame",
            AudioFormat::M4a => "aac",
            AudioFormat::Wav => "pcm_s16le",
            AudioFormat::Flac => "flac",
            AudioFormat::Ogg => "libvorbis",
            AudioFormat::Webm => "libopus",
        }
    }

    /// Returns the default bitrate in kbps for this format
    /// Returns None for lossless/uncompressed formats (WAV, FLAC)
    #[allow(dead_code)]
    pub fn default_bitrate(&self) -> Option<u32> {
        match self {
            AudioFormat::Mp3 => Some(64),
            AudioFormat::M4a => Some(64),
            AudioFormat::Ogg => Some(64),
            AudioFormat::Webm => Some(64),
            AudioFormat::Wav => None,  // Uncompressed
            AudioFormat::Flac => None, // Lossless
        }
    }
}

impl FromStr for AudioFormat {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "mp3" => Ok(AudioFormat::Mp3),
            "m4a" => Ok(AudioFormat::M4a),
            "wav" => Ok(AudioFormat::Wav),
            "flac" => Ok(AudioFormat::Flac),
            "ogg" => Ok(AudioFormat::Ogg),
            "webm" => Ok(AudioFormat::Webm),
            _ => Err(format!("Invalid audio format: {}", s)),
        }
    }
}

impl fmt::Display for AudioFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.extension())
    }
}

/// Validated configuration for Carve processing
#[derive(Debug, Clone)]
#[allow(dead_code)] // Will be used in subsequent tasks
pub struct Config {
    /// Input video/audio file path
    pub input: PathBuf,
    /// Output directory path
    pub output: PathBuf,
    /// Maximum chunk size in bytes
    pub max_chunk_bytes: u64,
    /// Audio output format
    pub format: AudioFormat,
    /// Audio bitrate in kbps
    pub bitrate_kbps: u32,
    /// Silence detection threshold in dB
    pub silence_threshold_db: i32,
    /// Minimum silence duration in seconds
    pub silence_duration_secs: f32,
    /// Whether to use silence detection
    pub use_silence_detection: bool,
    /// Verbose output mode
    pub verbose: bool,
    /// Overwrite output directory if it exists
    pub overwrite: bool,
    /// Dry run mode - preview chunks without creating files
    pub dry_run: bool,
}

impl Config {
    /// Create and validate a Config from CLI SplitArgs
    #[allow(dead_code)] // Will be used in subsequent tasks
    pub fn from_args(args: SplitArgs) -> Result<Self> {
        // Validate input file exists
        if !args.input.exists() {
            return Err(CarveError::InputFileNotFound(args.input));
        }

        // Validate max_size (1-500 MB)
        if args.max_size < 1 || args.max_size > 500 {
            return Err(CarveError::InvalidMaxSize(args.max_size));
        }

        // Validate silence_threshold (-60 to 0 dB)
        if args.silence_threshold < -60 || args.silence_threshold > 0 {
            return Err(CarveError::InvalidSilenceThreshold(args.silence_threshold));
        }

        // Validate silence_duration (0.1-5.0 seconds)
        if args.silence_duration < 0.1 || args.silence_duration > 5.0 {
            return Err(CarveError::InvalidSilenceDuration(args.silence_duration));
        }

        // Parse format string to AudioFormat enum
        let format = args.format.parse::<AudioFormat>()
            .map_err(|_| CarveError::UnsupportedFormat(args.format.clone()))?;

        // Determine bitrate: use provided or format default
        let bitrate_kbps = args.bitrate.unwrap_or_else(|| {
            format.default_bitrate().unwrap_or(128)
        });

        // Resolve output directory path
        // Default: input filename without extension
        let output = if let Some(output_path) = args.output {
            output_path
        } else {
            // Get input file name without extension
            let input_stem = args.input
                .file_stem()
                .ok_or_else(|| CarveError::InputFileNotFound(args.input.clone()))?;

            // If input has a parent directory, use it; otherwise use current directory
            let parent = args.input.parent().unwrap_or_else(|| std::path::Path::new("."));
            parent.join(input_stem)
        };

        // Convert max_size from MB to bytes
        let max_chunk_bytes = (args.max_size as u64) * 1024 * 1024;

        Ok(Config {
            input: args.input,
            output,
            max_chunk_bytes,
            format,
            bitrate_kbps,
            silence_threshold_db: args.silence_threshold,
            silence_duration_secs: args.silence_duration,
            use_silence_detection: !args.no_silence_detection,
            verbose: args.verbose,
            overwrite: args.overwrite,
            dry_run: args.dry_run,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::TempDir;

    fn create_test_file(dir: &TempDir, filename: &str) -> PathBuf {
        let path = dir.path().join(filename);
        let mut file = File::create(&path).unwrap();
        writeln!(file, "test").unwrap();
        path
    }

    #[test]
    fn test_config_from_args_valid() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = create_test_file(&temp_dir, "video.mp4");

        let args = SplitArgs {
            input: input_path.clone(),
            output: None,
            max_size: 25,
            format: "mp3".to_string(),
            bitrate: None,
            silence_threshold: -30,
            silence_duration: 0.5,
            no_silence_detection: false,
            verbose: false,
            overwrite: false,
            dry_run: false,
        };

        let config = Config::from_args(args).unwrap();

        assert_eq!(config.input, input_path);
        assert_eq!(config.output, temp_dir.path().join("video"));
        assert_eq!(config.max_chunk_bytes, 25 * 1024 * 1024);
        assert_eq!(config.format, AudioFormat::Mp3);
        assert_eq!(config.bitrate_kbps, 64); // Default for mp3
        assert_eq!(config.silence_threshold_db, -30);
        assert_eq!(config.silence_duration_secs, 0.5);
        assert_eq!(config.use_silence_detection, true);
        assert_eq!(config.verbose, false);
        assert_eq!(config.overwrite, false);
        assert_eq!(config.dry_run, false);
    }

    #[test]
    fn test_config_custom_output() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = create_test_file(&temp_dir, "video.mp4");
        let output_path = temp_dir.path().join("custom_output");

        let args = SplitArgs {
            input: input_path.clone(),
            output: Some(output_path.clone()),
            max_size: 25,
            format: "mp3".to_string(),
            bitrate: None,
            silence_threshold: -30,
            silence_duration: 0.5,
            no_silence_detection: false,
            verbose: false,
            overwrite: false,
            dry_run: false,
        };

        let config = Config::from_args(args).unwrap();
        assert_eq!(config.output, output_path);
    }

    #[test]
    fn test_config_custom_bitrate() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = create_test_file(&temp_dir, "video.mp4");

        let args = SplitArgs {
            input: input_path,
            output: None,
            max_size: 25,
            format: "mp3".to_string(),
            bitrate: Some(128),
            silence_threshold: -30,
            silence_duration: 0.5,
            no_silence_detection: false,
            verbose: false,
            overwrite: false,
            dry_run: false,
        };

        let config = Config::from_args(args).unwrap();
        assert_eq!(config.bitrate_kbps, 128);
    }

    #[test]
    fn test_config_no_silence_detection() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = create_test_file(&temp_dir, "video.mp4");

        let args = SplitArgs {
            input: input_path,
            output: None,
            max_size: 25,
            format: "mp3".to_string(),
            bitrate: None,
            silence_threshold: -30,
            silence_duration: 0.5,
            no_silence_detection: true,
            verbose: false,
            overwrite: false,
            dry_run: false,
        };

        let config = Config::from_args(args).unwrap();
        assert_eq!(config.use_silence_detection, false);
    }

    #[test]
    fn test_config_overwrite_enabled() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = create_test_file(&temp_dir, "video.mp4");

        let args = SplitArgs {
            input: input_path,
            output: None,
            max_size: 25,
            format: "mp3".to_string(),
            bitrate: None,
            silence_threshold: -30,
            silence_duration: 0.5,
            no_silence_detection: false,
            verbose: false,
            overwrite: true,
            dry_run: false,
        };

        let config = Config::from_args(args).unwrap();
        assert!(config.overwrite);
    }

    #[test]
    fn test_config_dry_run_enabled() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = create_test_file(&temp_dir, "video.mp4");

        let args = SplitArgs {
            input: input_path,
            output: None,
            max_size: 25,
            format: "mp3".to_string(),
            bitrate: None,
            silence_threshold: -30,
            silence_duration: 0.5,
            no_silence_detection: false,
            verbose: false,
            overwrite: false,
            dry_run: true,
        };

        let config = Config::from_args(args).unwrap();
        assert!(config.dry_run);
    }

    #[test]
    fn test_config_all_formats() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = create_test_file(&temp_dir, "video.mp4");

        let formats = vec![
            ("mp3", AudioFormat::Mp3, 64),
            ("m4a", AudioFormat::M4a, 64),
            ("wav", AudioFormat::Wav, 128), // No default, uses fallback
            ("flac", AudioFormat::Flac, 128), // No default, uses fallback
            ("ogg", AudioFormat::Ogg, 64),
            ("webm", AudioFormat::Webm, 64),
        ];

        for (format_str, expected_format, expected_bitrate) in formats {
            let args = SplitArgs {
                input: input_path.clone(),
                output: None,
                max_size: 25,
                format: format_str.to_string(),
                bitrate: None,
                silence_threshold: -30,
                silence_duration: 0.5,
                no_silence_detection: false,
                verbose: false,
                overwrite: false,
                dry_run: false,
            };

            let config = Config::from_args(args).unwrap();
            assert_eq!(config.format, expected_format);
            assert_eq!(config.bitrate_kbps, expected_bitrate);
        }
    }

    #[test]
    fn test_config_input_not_found() {
        let args = SplitArgs {
            input: PathBuf::from("/nonexistent/file.mp4"),
            output: None,
            max_size: 25,
            format: "mp3".to_string(),
            bitrate: None,
            silence_threshold: -30,
            silence_duration: 0.5,
            no_silence_detection: false,
            verbose: false,
            overwrite: false,
            dry_run: false,
        };

        let result = Config::from_args(args);
        assert!(matches!(result, Err(CarveError::InputFileNotFound(_))));
    }

    #[test]
    fn test_config_invalid_max_size_too_small() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = create_test_file(&temp_dir, "video.mp4");

        let args = SplitArgs {
            input: input_path,
            output: None,
            max_size: 0,
            format: "mp3".to_string(),
            bitrate: None,
            silence_threshold: -30,
            silence_duration: 0.5,
            no_silence_detection: false,
            verbose: false,
            overwrite: false,
            dry_run: false,
        };

        let result = Config::from_args(args);
        assert!(matches!(result, Err(CarveError::InvalidMaxSize(0))));
    }

    #[test]
    fn test_config_invalid_max_size_too_large() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = create_test_file(&temp_dir, "video.mp4");

        let args = SplitArgs {
            input: input_path,
            output: None,
            max_size: 501,
            format: "mp3".to_string(),
            bitrate: None,
            silence_threshold: -30,
            silence_duration: 0.5,
            no_silence_detection: false,
            verbose: false,
            overwrite: false,
            dry_run: false,
        };

        let result = Config::from_args(args);
        assert!(matches!(result, Err(CarveError::InvalidMaxSize(501))));
    }

    #[test]
    fn test_config_invalid_silence_threshold_too_low() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = create_test_file(&temp_dir, "video.mp4");

        let args = SplitArgs {
            input: input_path,
            output: None,
            max_size: 25,
            format: "mp3".to_string(),
            bitrate: None,
            silence_threshold: -61,
            silence_duration: 0.5,
            no_silence_detection: false,
            verbose: false,
            overwrite: false,
            dry_run: false,
        };

        let result = Config::from_args(args);
        assert!(matches!(result, Err(CarveError::InvalidSilenceThreshold(-61))));
    }

    #[test]
    fn test_config_invalid_silence_threshold_too_high() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = create_test_file(&temp_dir, "video.mp4");

        let args = SplitArgs {
            input: input_path,
            output: None,
            max_size: 25,
            format: "mp3".to_string(),
            bitrate: None,
            silence_threshold: 1,
            silence_duration: 0.5,
            no_silence_detection: false,
            verbose: false,
            overwrite: false,
            dry_run: false,
        };

        let result = Config::from_args(args);
        assert!(matches!(result, Err(CarveError::InvalidSilenceThreshold(1))));
    }

    #[test]
    fn test_config_invalid_silence_duration_too_short() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = create_test_file(&temp_dir, "video.mp4");

        let args = SplitArgs {
            input: input_path,
            output: None,
            max_size: 25,
            format: "mp3".to_string(),
            bitrate: None,
            silence_threshold: -30,
            silence_duration: 0.05,
            no_silence_detection: false,
            verbose: false,
            overwrite: false,
            dry_run: false,
        };

        let result = Config::from_args(args);
        assert!(result.is_err());
        if let Err(CarveError::InvalidSilenceDuration(dur)) = result {
            assert_eq!(dur, 0.05);
        } else {
            panic!("Expected InvalidSilenceDuration error");
        }
    }

    #[test]
    fn test_config_invalid_silence_duration_too_long() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = create_test_file(&temp_dir, "video.mp4");

        let args = SplitArgs {
            input: input_path,
            output: None,
            max_size: 25,
            format: "mp3".to_string(),
            bitrate: None,
            silence_threshold: -30,
            silence_duration: 5.1,
            no_silence_detection: false,
            verbose: false,
            overwrite: false,
            dry_run: false,
        };

        let result = Config::from_args(args);
        assert!(result.is_err());
        if let Err(CarveError::InvalidSilenceDuration(dur)) = result {
            assert_eq!(dur, 5.1);
        } else {
            panic!("Expected InvalidSilenceDuration error");
        }
    }

    #[test]
    fn test_config_invalid_format() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = create_test_file(&temp_dir, "video.mp4");

        let args = SplitArgs {
            input: input_path,
            output: None,
            max_size: 25,
            format: "invalid".to_string(),
            bitrate: None,
            silence_threshold: -30,
            silence_duration: 0.5,
            no_silence_detection: false,
            verbose: false,
            overwrite: false,
            dry_run: false,
        };

        let result = Config::from_args(args);
        assert!(matches!(result, Err(CarveError::UnsupportedFormat(ref s)) if s == "invalid"));
    }

    #[test]
    fn test_extension() {
        assert_eq!(AudioFormat::Mp3.extension(), "mp3");
        assert_eq!(AudioFormat::M4a.extension(), "m4a");
        assert_eq!(AudioFormat::Wav.extension(), "wav");
        assert_eq!(AudioFormat::Flac.extension(), "flac");
        assert_eq!(AudioFormat::Ogg.extension(), "ogg");
        assert_eq!(AudioFormat::Webm.extension(), "webm");
    }

    #[test]
    fn test_codec() {
        assert_eq!(AudioFormat::Mp3.codec(), "libmp3lame");
        assert_eq!(AudioFormat::M4a.codec(), "aac");
        assert_eq!(AudioFormat::Wav.codec(), "pcm_s16le");
        assert_eq!(AudioFormat::Flac.codec(), "flac");
        assert_eq!(AudioFormat::Ogg.codec(), "libvorbis");
        assert_eq!(AudioFormat::Webm.codec(), "libopus");
    }

    #[test]
    fn test_default_bitrate() {
        assert_eq!(AudioFormat::Mp3.default_bitrate(), Some(64));
        assert_eq!(AudioFormat::M4a.default_bitrate(), Some(64));
        assert_eq!(AudioFormat::Ogg.default_bitrate(), Some(64));
        assert_eq!(AudioFormat::Webm.default_bitrate(), Some(64));
        assert_eq!(AudioFormat::Wav.default_bitrate(), None);
        assert_eq!(AudioFormat::Flac.default_bitrate(), None);
    }

    #[test]
    fn test_from_str() {
        assert_eq!("mp3".parse::<AudioFormat>().unwrap(), AudioFormat::Mp3);
        assert_eq!("m4a".parse::<AudioFormat>().unwrap(), AudioFormat::M4a);
        assert_eq!("wav".parse::<AudioFormat>().unwrap(), AudioFormat::Wav);
        assert_eq!("flac".parse::<AudioFormat>().unwrap(), AudioFormat::Flac);
        assert_eq!("ogg".parse::<AudioFormat>().unwrap(), AudioFormat::Ogg);
        assert_eq!("webm".parse::<AudioFormat>().unwrap(), AudioFormat::Webm);

        // Case insensitive
        assert_eq!("MP3".parse::<AudioFormat>().unwrap(), AudioFormat::Mp3);
        assert_eq!("M4A".parse::<AudioFormat>().unwrap(), AudioFormat::M4a);

        // Invalid format
        assert!("invalid".parse::<AudioFormat>().is_err());
    }

    #[test]
    fn test_display() {
        assert_eq!(AudioFormat::Mp3.to_string(), "mp3");
        assert_eq!(AudioFormat::M4a.to_string(), "m4a");
        assert_eq!(AudioFormat::Wav.to_string(), "wav");
        assert_eq!(AudioFormat::Flac.to_string(), "flac");
        assert_eq!(AudioFormat::Ogg.to_string(), "ogg");
        assert_eq!(AudioFormat::Webm.to_string(), "webm");
    }
}
