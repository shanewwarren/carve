use std::io;
use std::path::PathBuf;
use thiserror::Error;

/// Main error type for Carve operations
#[derive(Error, Debug)]
#[allow(dead_code)] // Will be used in subsequent implementations
pub enum CarveError {
    // Input validation errors
    #[error("Input file not found: {0}")]
    InputFileNotFound(PathBuf),

    #[error("Unsupported audio format: '{0}'. Valid formats are: mp3, m4a, wav, flac, ogg, webm")]
    UnsupportedFormat(String),

    #[error("max-size must be between 1 and 500 MB, got {0}")]
    InvalidMaxSize(u32),

    #[error("silence-threshold must be between -60 and 0 dB, got {0}")]
    InvalidSilenceThreshold(i32),

    #[error("silence-duration must be between 0.1 and 5.0 seconds, got {0}")]
    InvalidSilenceDuration(f32),

    // Video ingestion errors
    #[error("ffprobe not found - please install ffmpeg (https://ffmpeg.org/download.html)")]
    FfprobeNotFound,

    #[error("ffprobe command failed with exit code {code}: {stderr}")]
    FfprobeExecutionFailed { code: i32, stderr: String },

    #[error("Failed to parse ffprobe output: {0}")]
    FfprobeParseError(String),

    #[error("Failed to parse ffprobe output: {0}")]
    FfprobeParsingFailed(String),

    #[error("No audio stream found in: {0}")]
    NoAudioStream(PathBuf),

    #[error("Invalid media file '{path}': {reason}")]
    InvalidMediaFile { path: PathBuf, reason: String },

    #[error("Invalid duration metadata: duration must be > 0, got {0}")]
    InvalidDuration(f64),

    #[error("Invalid sample rate: sample rate must be > 0, got {0}")]
    InvalidSampleRate(u32),

    // Silence detection errors
    #[error("ffmpeg not found - please install ffmpeg (https://ffmpeg.org/download.html)")]
    FfmpegNotFound,

    #[error("Silence detection failed: {0}")]
    SilenceDetectionFailed(String),

    #[error("ffmpeg command failed with exit code {code}: {stderr}")]
    FfmpegExecutionFailed { code: i32, stderr: String },

    #[error("Failed to parse silence detection output: {0}")]
    SilenceParseError(String),

    #[error("Failed to parse silence intervals: {0}")]
    SilenceParsingFailed(String),

    // Audio extraction errors
    #[error("Audio extraction failed with exit code {code}: {stderr}")]
    ExtractionFailed { code: i32, stderr: String },

    #[error("Extracted chunk size {actual} bytes exceeds limit of {limit} bytes")]
    ChunkSizeExceeded { actual: u64, limit: u64 },

    // Output management errors
    #[error("Output directory already exists: {0}")]
    OutputDirectoryExists(PathBuf),

    #[error("Failed to create output directory: {0}")]
    OutputDirectoryCreationFailed(PathBuf),

    #[error("Failed to write manifest file: {0}")]
    ManifestWriteFailed(PathBuf),

    // IO errors
    #[error("IO error: {0}")]
    Io(#[from] io::Error),

    // JSON errors
    #[error("JSON serialization error: {0}")]
    JsonError(#[from] serde_json::Error),

    // Upgrade errors
    #[error("HTTP request failed: {0}")]
    UpgradeHttp(String),

    #[error("Failed to parse JSON response: {0}")]
    UpgradeJson(String),

    #[error("Invalid version format: {0}")]
    UpgradeInvalidVersion(String),

    #[error("No releases found on GitHub")]
    UpgradeNoRelease,

    #[error("No binary available for platform: {os}-{arch}")]
    UpgradeNoBinary { os: String, arch: String },

    #[error("Cannot determine executable path")]
    UpgradeNoExecutablePath,
}

/// Specialized result type for Carve operations
#[allow(dead_code)] // Will be used in subsequent implementations
pub type Result<T> = std::result::Result<T, CarveError>;
