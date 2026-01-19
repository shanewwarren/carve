// Directory and manifest management

use crate::config::AudioFormat;
use crate::error::{CarveError, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// ============================================
// Manifest Types
// ============================================

/// Root manifest structure containing all metadata about the extraction.
///
/// The manifest is written as `manifest.json` in the output directory after
/// all chunks are extracted. It provides complete metadata for downstream
/// processing and automation.
///
/// # Example JSON
///
/// ```json
/// {
///   "version": "1.0",
///   "created_at": "2026-01-19T10:30:00Z",
///   "input": { ... },
///   "config": { ... },
///   "chunks": [ ... ],
///   "summary": { ... }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(dead_code)] // Will be used in Task 7.4 (manifest generation)
pub struct Manifest {
    /// Manifest format version (currently "1.0")
    pub version: String,

    /// ISO 8601 timestamp of when the manifest was created
    pub created_at: String,

    /// Metadata about the input file
    pub input: ManifestInput,

    /// Configuration used for extraction
    pub config: ManifestConfig,

    /// List of all extracted chunks
    pub chunks: Vec<ManifestChunk>,

    /// Summary statistics for the extraction
    pub summary: ManifestSummary,
}

/// Metadata about the input file that was processed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(dead_code)] // Will be used in Task 7.4 (manifest generation)
pub struct ManifestInput {
    /// Path to the original input file
    pub path: String,

    /// Total duration of the input file in seconds
    pub duration_secs: f64,

    /// Format/container of the input file (e.g., "mp4", "mov", "wav")
    pub format: String,
}

/// Configuration parameters used for the extraction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(dead_code)] // Will be used in Task 7.4 (manifest generation)
pub struct ManifestConfig {
    /// Maximum chunk size limit in megabytes
    pub max_size_mb: u32,

    /// Output audio format (e.g., "mp3", "m4a", "wav")
    pub format: String,

    /// Audio bitrate in kbps (None for lossless formats)
    pub bitrate_kbps: Option<u32>,

    /// Whether silence detection was enabled
    pub silence_detection: bool,
}

/// Metadata for a single extracted chunk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(dead_code)] // Will be used in Task 7.4 (manifest generation)
pub struct ManifestChunk {
    /// Zero-based index of the chunk in the sequence
    pub index: usize,

    /// Filename of the chunk (e.g., "chunk_001.mp3")
    pub filename: String,

    /// Start time in the source file (seconds)
    pub start_secs: f64,

    /// End time in the source file (seconds)
    pub end_secs: f64,

    /// Duration of the chunk (seconds)
    pub duration_secs: f64,

    /// Actual file size in bytes
    pub size_bytes: u64,

    /// Type of split: "silence" or "forced"
    pub split_type: String,
}

/// Summary statistics for the extraction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(dead_code)] // Will be used in Task 7.4 (manifest generation)
pub struct ManifestSummary {
    /// Total number of chunks extracted
    pub total_chunks: usize,

    /// Total size of all chunks in bytes
    pub total_size_bytes: u64,

    /// Number of splits that occurred at silence intervals
    pub silence_splits: usize,

    /// Number of forced splits (no suitable silence found)
    pub forced_splits: usize,

    /// Size of the largest chunk in bytes
    pub largest_chunk_bytes: u64,

    /// Size of the smallest chunk in bytes
    pub smallest_chunk_bytes: u64,
}

// ============================================
// Manifest Constructors
// ============================================

#[allow(dead_code)] // Will be used in Task 7.4 (manifest generation)
impl Manifest {
    /// Creates a new Manifest with all fields.
    pub fn new(
        version: String,
        created_at: String,
        input: ManifestInput,
        config: ManifestConfig,
        chunks: Vec<ManifestChunk>,
        summary: ManifestSummary,
    ) -> Self {
        Self {
            version,
            created_at,
            input,
            config,
            chunks,
            summary,
        }
    }

    /// Creates a new Manifest with the current version ("1.0").
    pub fn with_current_version(
        created_at: String,
        input: ManifestInput,
        config: ManifestConfig,
        chunks: Vec<ManifestChunk>,
        summary: ManifestSummary,
    ) -> Self {
        Self::new("1.0".to_string(), created_at, input, config, chunks, summary)
    }
}

#[allow(dead_code)] // Will be used in Task 7.4 (manifest generation)
impl ManifestInput {
    /// Creates a new ManifestInput.
    pub fn new(path: String, duration_secs: f64, format: String) -> Self {
        Self {
            path,
            duration_secs,
            format,
        }
    }
}

#[allow(dead_code)] // Will be used in Task 7.4 (manifest generation)
impl ManifestConfig {
    /// Creates a new ManifestConfig.
    pub fn new(
        max_size_mb: u32,
        format: String,
        bitrate_kbps: Option<u32>,
        silence_detection: bool,
    ) -> Self {
        Self {
            max_size_mb,
            format,
            bitrate_kbps,
            silence_detection,
        }
    }
}

#[allow(dead_code)] // Will be used in Task 7.4 (manifest generation)
impl ManifestChunk {
    /// Creates a new ManifestChunk.
    pub fn new(
        index: usize,
        filename: String,
        start_secs: f64,
        end_secs: f64,
        size_bytes: u64,
        split_type: String,
    ) -> Self {
        Self {
            index,
            filename,
            start_secs,
            end_secs,
            duration_secs: end_secs - start_secs,
            size_bytes,
            split_type,
        }
    }
}

#[allow(dead_code)] // Will be used in Task 7.4 (manifest generation)
impl ManifestSummary {
    /// Creates a new ManifestSummary.
    pub fn new(
        total_chunks: usize,
        total_size_bytes: u64,
        silence_splits: usize,
        forced_splits: usize,
        largest_chunk_bytes: u64,
        smallest_chunk_bytes: u64,
    ) -> Self {
        Self {
            total_chunks,
            total_size_bytes,
            silence_splits,
            forced_splits,
            largest_chunk_bytes,
            smallest_chunk_bytes,
        }
    }

    /// Creates a ManifestSummary from a list of chunk sizes and split counts.
    ///
    /// # Arguments
    ///
    /// * `chunk_sizes` - Vector of chunk sizes in bytes
    /// * `silence_splits` - Number of splits at silence intervals
    /// * `forced_splits` - Number of forced splits
    pub fn from_chunk_sizes(
        chunk_sizes: &[u64],
        silence_splits: usize,
        forced_splits: usize,
    ) -> Self {
        let total_chunks = chunk_sizes.len();
        let total_size_bytes: u64 = chunk_sizes.iter().sum();
        let largest_chunk_bytes = chunk_sizes.iter().copied().max().unwrap_or(0);
        let smallest_chunk_bytes = chunk_sizes.iter().copied().min().unwrap_or(0);

        Self {
            total_chunks,
            total_size_bytes,
            silence_splits,
            forced_splits,
            largest_chunk_bytes,
            smallest_chunk_bytes,
        }
    }
}

// ============================================
// OutputManager
// ============================================

/// Manages output directory and file generation for extracted audio chunks.
///
/// The OutputManager handles:
/// - Creating the output directory structure
/// - Generating consistent chunk filenames
/// - Providing paths for manifest file storage
///
/// # Example
///
/// ```ignore
/// use carve::output::OutputManager;
/// use carve::config::AudioFormat;
/// use std::path::PathBuf;
///
/// let manager = OutputManager::new(PathBuf::from("./chunks"), false);
/// manager.prepare()?;
/// let chunk_path = manager.chunk_path(0, &AudioFormat::Mp3);
/// // Returns: "./chunks/chunk_001.mp3"
/// ```
#[derive(Debug, Clone)]
#[allow(dead_code)] // Will be used in Task 8.1 (main pipeline)
pub struct OutputManager {
    /// The output directory path where chunks and manifest will be stored
    output_dir: PathBuf,
    /// Whether to overwrite existing output directory
    overwrite: bool,
}

#[allow(dead_code)] // Will be used in Task 8.1 (main pipeline)
impl OutputManager {
    /// Creates a new OutputManager for the specified output directory.
    ///
    /// # Arguments
    ///
    /// * `output_dir` - Path to the directory where chunks will be stored
    /// * `overwrite` - Whether to overwrite the directory if it exists
    ///
    /// # Example
    ///
    /// ```ignore
    /// let manager = OutputManager::new(PathBuf::from("./output"), false);
    /// ```
    pub fn new(output_dir: PathBuf, overwrite: bool) -> Self {
        Self { output_dir, overwrite }
    }

    /// Prepares the output directory for chunk storage.
    ///
    /// This method checks if the output directory exists:
    /// - If it exists and overwrite is false, returns an error
    /// - If it exists and overwrite is true, removes the existing directory first
    /// - If it doesn't exist, creates the directory and any parent directories
    ///
    /// # Errors
    ///
    /// Returns `CarveError::OutputDirectoryExists` if the directory already exists
    /// and overwrite is false.
    /// Returns `CarveError::Io` if directory creation or removal fails.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let manager = OutputManager::new(PathBuf::from("./new_output"), false);
    /// manager.prepare()?;
    /// ```
    pub fn prepare(&self) -> Result<()> {
        if self.output_dir.exists() {
            if self.overwrite {
                std::fs::remove_dir_all(&self.output_dir)?;
            } else {
                return Err(CarveError::OutputDirectoryExists(self.output_dir.clone()));
            }
        }
        std::fs::create_dir_all(&self.output_dir)?;
        Ok(())
    }

    /// Generates the path for a chunk file at the given index.
    ///
    /// Chunk filenames follow the pattern: `chunk_{index+1:03}.{extension}`
    /// where index is 0-based but the filename number is 1-based with 3-digit zero-padding.
    ///
    /// # Arguments
    ///
    /// * `index` - Zero-based index of the chunk
    /// * `format` - Audio format determining the file extension
    ///
    /// # Examples
    ///
    /// | Index | Format | Filename |
    /// |-------|--------|----------|
    /// | 0 | mp3 | chunk_001.mp3 |
    /// | 1 | mp3 | chunk_002.mp3 |
    /// | 9 | m4a | chunk_010.m4a |
    /// | 99 | wav | chunk_100.wav |
    pub fn chunk_path(&self, index: usize, format: &AudioFormat) -> PathBuf {
        let filename = format!("chunk_{:03}.{}", index + 1, format.extension());
        self.output_dir.join(filename)
    }

    /// Returns the path for the manifest.json file.
    ///
    /// The manifest is always stored in the output directory as `manifest.json`.
    pub fn manifest_path(&self) -> PathBuf {
        self.output_dir.join("manifest.json")
    }

    /// Returns a reference to the output directory path.
    pub fn output_dir(&self) -> &PathBuf {
        &self.output_dir
    }

    /// Writes the manifest to the output directory as `manifest.json`.
    ///
    /// This method serializes the manifest to pretty-printed JSON and writes it
    /// to the manifest path within the output directory.
    ///
    /// # Arguments
    ///
    /// * `manifest` - The manifest to write
    ///
    /// # Errors
    ///
    /// Returns `CarveError::JsonError` if JSON serialization fails.
    /// Returns `CarveError::Io` if writing the file fails.
    ///
    /// # Example
    ///
    /// ```ignore
    /// use carve::output::{OutputManager, Manifest, ManifestInput, ManifestConfig, ManifestSummary};
    /// use std::path::PathBuf;
    ///
    /// let manager = OutputManager::new(PathBuf::from("./output"), false);
    /// manager.prepare()?;
    ///
    /// let manifest = Manifest::with_current_version(
    ///     "2026-01-19T10:00:00Z".to_string(),
    ///     ManifestInput::new("/input.mp4".to_string(), 3600.0, "mp4".to_string()),
    ///     ManifestConfig::new(25, "mp3".to_string(), Some(64), true),
    ///     vec![],
    ///     ManifestSummary::new(0, 0, 0, 0, 0, 0),
    /// );
    ///
    /// manager.write_manifest(&manifest)?;
    /// // Creates ./output/manifest.json with pretty-printed JSON
    /// ```
    pub fn write_manifest(&self, manifest: &Manifest) -> Result<()> {
        let path = self.manifest_path();
        let json = serde_json::to_string_pretty(manifest)?;
        std::fs::write(path, json)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    // ============================================
    // OutputManager::new tests
    // ============================================

    #[test]
    fn test_output_manager_new() {
        let path = PathBuf::from("/some/path");
        let manager = OutputManager::new(path.clone(), false);
        assert_eq!(manager.output_dir, path);
        assert!(!manager.overwrite);
    }

    #[test]
    fn test_output_manager_new_with_overwrite() {
        let path = PathBuf::from("/some/path");
        let manager = OutputManager::new(path.clone(), true);
        assert_eq!(manager.output_dir, path);
        assert!(manager.overwrite);
    }

    #[test]
    fn test_output_manager_new_relative_path() {
        let path = PathBuf::from("relative/path");
        let manager = OutputManager::new(path.clone(), false);
        assert_eq!(manager.output_dir, path);
    }

    #[test]
    fn test_output_manager_clone() {
        let manager = OutputManager::new(PathBuf::from("/test/path"), false);
        let cloned = manager.clone();
        assert_eq!(manager.output_dir, cloned.output_dir);
    }

    #[test]
    fn test_output_manager_debug() {
        let manager = OutputManager::new(PathBuf::from("/test/path"), false);
        let debug_str = format!("{:?}", manager);
        assert!(debug_str.contains("OutputManager"));
        assert!(debug_str.contains("/test/path"));
    }

    // ============================================
    // OutputManager::prepare tests
    // ============================================

    #[test]
    fn test_prepare_creates_directory() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("new_output");

        let manager = OutputManager::new(output_path.clone(), false);
        let result = manager.prepare();

        assert!(result.is_ok());
        assert!(output_path.exists());
        assert!(output_path.is_dir());
    }

    #[test]
    fn test_prepare_creates_nested_directories() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("deep/nested/output/dir");

        let manager = OutputManager::new(output_path.clone(), false);
        let result = manager.prepare();

        assert!(result.is_ok());
        assert!(output_path.exists());
        assert!(output_path.is_dir());
    }

    #[test]
    fn test_prepare_errors_if_directory_exists() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("existing_dir");
        std::fs::create_dir(&output_path).unwrap();

        let manager = OutputManager::new(output_path.clone(), false);
        let result = manager.prepare();

        assert!(result.is_err());
        if let Err(CarveError::OutputDirectoryExists(path)) = result {
            assert_eq!(path, output_path);
        } else {
            panic!("Expected OutputDirectoryExists error");
        }
    }

    #[test]
    fn test_prepare_errors_if_file_exists_at_path() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("file_not_dir");
        std::fs::write(&output_path, "content").unwrap();

        let manager = OutputManager::new(output_path.clone(), false);
        let result = manager.prepare();

        // Should error because the path exists (even though it's a file)
        assert!(result.is_err());
    }

    // ============================================
    // OutputManager::chunk_path tests
    // ============================================

    #[test]
    fn test_chunk_path_mp3() {
        let manager = OutputManager::new(PathBuf::from("/output"), false);
        let path = manager.chunk_path(0, &AudioFormat::Mp3);
        assert_eq!(path, PathBuf::from("/output/chunk_001.mp3"));
    }

    #[test]
    fn test_chunk_path_all_formats() {
        let manager = OutputManager::new(PathBuf::from("/output"), false);

        let formats = vec![
            (AudioFormat::Mp3, "chunk_001.mp3"),
            (AudioFormat::M4a, "chunk_001.m4a"),
            (AudioFormat::Wav, "chunk_001.wav"),
            (AudioFormat::Flac, "chunk_001.flac"),
            (AudioFormat::Ogg, "chunk_001.ogg"),
            (AudioFormat::Webm, "chunk_001.webm"),
        ];

        for (format, expected_filename) in formats {
            let path = manager.chunk_path(0, &format);
            assert_eq!(path, PathBuf::from(format!("/output/{}", expected_filename)));
        }
    }

    #[test]
    fn test_chunk_path_index_padding() {
        let manager = OutputManager::new(PathBuf::from("/output"), false);

        // Test various indices for proper zero-padding
        let test_cases = vec![
            (0, "chunk_001.mp3"),   // First chunk
            (1, "chunk_002.mp3"),   // Second chunk
            (8, "chunk_009.mp3"),   // Single digit
            (9, "chunk_010.mp3"),   // Two digits
            (98, "chunk_099.mp3"),  // Two digits
            (99, "chunk_100.mp3"),  // Three digits
            (998, "chunk_999.mp3"), // Max three digits
            (999, "chunk_1000.mp3"), // Overflow (still works, just not padded)
        ];

        for (index, expected_filename) in test_cases {
            let path = manager.chunk_path(index, &AudioFormat::Mp3);
            assert_eq!(
                path,
                PathBuf::from(format!("/output/{}", expected_filename)),
                "Index {} should produce filename {}",
                index,
                expected_filename
            );
        }
    }

    #[test]
    fn test_chunk_path_relative_directory() {
        let manager = OutputManager::new(PathBuf::from("relative/output"), false);
        let path = manager.chunk_path(0, &AudioFormat::Mp3);
        assert_eq!(path, PathBuf::from("relative/output/chunk_001.mp3"));
    }

    #[test]
    fn test_chunk_path_current_directory() {
        let manager = OutputManager::new(PathBuf::from("."), false);
        let path = manager.chunk_path(0, &AudioFormat::Mp3);
        assert_eq!(path, PathBuf::from("./chunk_001.mp3"));
    }

    // ============================================
    // OutputManager::manifest_path tests
    // ============================================

    #[test]
    fn test_manifest_path() {
        let manager = OutputManager::new(PathBuf::from("/output"), false);
        let path = manager.manifest_path();
        assert_eq!(path, PathBuf::from("/output/manifest.json"));
    }

    #[test]
    fn test_manifest_path_relative() {
        let manager = OutputManager::new(PathBuf::from("relative/output"), false);
        let path = manager.manifest_path();
        assert_eq!(path, PathBuf::from("relative/output/manifest.json"));
    }

    // ============================================
    // OutputManager::output_dir tests
    // ============================================

    #[test]
    fn test_output_dir_getter() {
        let path = PathBuf::from("/test/output");
        let manager = OutputManager::new(path.clone(), false);
        assert_eq!(manager.output_dir(), &path);
    }

    // ============================================
    // Integration-style tests
    // ============================================

    #[test]
    fn test_full_workflow() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("workflow_test");

        let manager = OutputManager::new(output_path.clone(), false);

        // Prepare should create the directory
        manager.prepare().unwrap();
        assert!(output_path.exists());

        // Generate paths for multiple chunks
        let chunk1 = manager.chunk_path(0, &AudioFormat::Mp3);
        let chunk2 = manager.chunk_path(1, &AudioFormat::Mp3);
        let chunk3 = manager.chunk_path(2, &AudioFormat::Mp3);

        assert_eq!(chunk1.file_name().unwrap(), "chunk_001.mp3");
        assert_eq!(chunk2.file_name().unwrap(), "chunk_002.mp3");
        assert_eq!(chunk3.file_name().unwrap(), "chunk_003.mp3");

        // Manifest path should be correct
        let manifest = manager.manifest_path();
        assert_eq!(manifest.file_name().unwrap(), "manifest.json");
        assert_eq!(manifest.parent().unwrap(), output_path);
    }

    #[test]
    fn test_cannot_prepare_twice() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("double_prepare");

        let manager = OutputManager::new(output_path.clone(), false);

        // First prepare should succeed
        manager.prepare().unwrap();

        // Second prepare should fail
        let result = manager.prepare();
        assert!(matches!(result, Err(CarveError::OutputDirectoryExists(_))));
    }

    #[test]
    fn test_prepare_overwrite_removes_existing_directory() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("overwrite_test");

        // Create the directory and add a file
        std::fs::create_dir(&output_path).unwrap();
        let test_file = output_path.join("old_file.txt");
        std::fs::write(&test_file, "old content").unwrap();
        assert!(test_file.exists());

        // Create manager with overwrite=true
        let manager = OutputManager::new(output_path.clone(), true);
        let result = manager.prepare();

        assert!(result.is_ok());
        assert!(output_path.exists());
        assert!(output_path.is_dir());
        // Old file should be gone
        assert!(!test_file.exists());
    }

    #[test]
    fn test_prepare_overwrite_allows_second_prepare() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("double_overwrite");

        let manager = OutputManager::new(output_path.clone(), true);

        // First prepare should succeed
        manager.prepare().unwrap();

        // Add a file to the directory
        let test_file = output_path.join("test_file.txt");
        std::fs::write(&test_file, "test content").unwrap();
        assert!(test_file.exists());

        // Second prepare should also succeed with overwrite=true
        let result = manager.prepare();
        assert!(result.is_ok());
        assert!(output_path.exists());
        // Old file should be gone after overwrite
        assert!(!test_file.exists());
    }

    #[test]
    fn test_prepare_overwrite_false_fails_on_existing() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("no_overwrite_test");

        // Create the directory
        std::fs::create_dir(&output_path).unwrap();

        // Create manager with overwrite=false
        let manager = OutputManager::new(output_path.clone(), false);
        let result = manager.prepare();

        // Should fail because directory exists
        assert!(result.is_err());
        if let Err(CarveError::OutputDirectoryExists(path)) = result {
            assert_eq!(path, output_path);
        } else {
            panic!("Expected OutputDirectoryExists error");
        }
    }

    // ============================================
    // Manifest type tests
    // ============================================

    #[test]
    fn test_manifest_input_new() {
        let input = ManifestInput::new(
            "/path/to/video.mp4".to_string(),
            3600.5,
            "mp4".to_string(),
        );

        assert_eq!(input.path, "/path/to/video.mp4");
        assert_eq!(input.duration_secs, 3600.5);
        assert_eq!(input.format, "mp4");
    }

    #[test]
    fn test_manifest_config_new() {
        let config = ManifestConfig::new(25, "mp3".to_string(), Some(64), true);

        assert_eq!(config.max_size_mb, 25);
        assert_eq!(config.format, "mp3");
        assert_eq!(config.bitrate_kbps, Some(64));
        assert!(config.silence_detection);
    }

    #[test]
    fn test_manifest_config_no_bitrate() {
        let config = ManifestConfig::new(50, "wav".to_string(), None, false);

        assert_eq!(config.max_size_mb, 50);
        assert_eq!(config.format, "wav");
        assert_eq!(config.bitrate_kbps, None);
        assert!(!config.silence_detection);
    }

    #[test]
    fn test_manifest_chunk_new() {
        let chunk = ManifestChunk::new(
            0,
            "chunk_001.mp3".to_string(),
            0.0,
            890.5,
            7124000,
            "silence".to_string(),
        );

        assert_eq!(chunk.index, 0);
        assert_eq!(chunk.filename, "chunk_001.mp3");
        assert_eq!(chunk.start_secs, 0.0);
        assert_eq!(chunk.end_secs, 890.5);
        assert_eq!(chunk.duration_secs, 890.5); // Automatically calculated
        assert_eq!(chunk.size_bytes, 7124000);
        assert_eq!(chunk.split_type, "silence");
    }

    #[test]
    fn test_manifest_chunk_duration_calculation() {
        let chunk = ManifestChunk::new(
            5,
            "chunk_006.mp3".to_string(),
            100.5,
            250.75,
            5000000,
            "forced".to_string(),
        );

        // duration_secs should be calculated as end - start
        assert!((chunk.duration_secs - 150.25).abs() < 0.001);
    }

    #[test]
    fn test_manifest_summary_new() {
        let summary = ManifestSummary::new(4, 28500000, 3, 1, 7200000, 7050000);

        assert_eq!(summary.total_chunks, 4);
        assert_eq!(summary.total_size_bytes, 28500000);
        assert_eq!(summary.silence_splits, 3);
        assert_eq!(summary.forced_splits, 1);
        assert_eq!(summary.largest_chunk_bytes, 7200000);
        assert_eq!(summary.smallest_chunk_bytes, 7050000);
    }

    #[test]
    fn test_manifest_summary_from_chunk_sizes() {
        let chunk_sizes = vec![7000000, 7200000, 6800000, 7100000];
        let summary = ManifestSummary::from_chunk_sizes(&chunk_sizes, 3, 0);

        assert_eq!(summary.total_chunks, 4);
        assert_eq!(summary.total_size_bytes, 28100000);
        assert_eq!(summary.silence_splits, 3);
        assert_eq!(summary.forced_splits, 0);
        assert_eq!(summary.largest_chunk_bytes, 7200000);
        assert_eq!(summary.smallest_chunk_bytes, 6800000);
    }

    #[test]
    fn test_manifest_summary_from_empty_chunks() {
        let chunk_sizes: Vec<u64> = vec![];
        let summary = ManifestSummary::from_chunk_sizes(&chunk_sizes, 0, 0);

        assert_eq!(summary.total_chunks, 0);
        assert_eq!(summary.total_size_bytes, 0);
        assert_eq!(summary.largest_chunk_bytes, 0);
        assert_eq!(summary.smallest_chunk_bytes, 0);
    }

    #[test]
    fn test_manifest_summary_from_single_chunk() {
        let chunk_sizes = vec![5000000];
        let summary = ManifestSummary::from_chunk_sizes(&chunk_sizes, 0, 0);

        assert_eq!(summary.total_chunks, 1);
        assert_eq!(summary.total_size_bytes, 5000000);
        assert_eq!(summary.largest_chunk_bytes, 5000000);
        assert_eq!(summary.smallest_chunk_bytes, 5000000);
    }

    #[test]
    fn test_manifest_new() {
        let input = ManifestInput::new("/path/video.mp4".to_string(), 3600.0, "mp4".to_string());
        let config = ManifestConfig::new(25, "mp3".to_string(), Some(64), true);
        let chunks = vec![ManifestChunk::new(
            0,
            "chunk_001.mp3".to_string(),
            0.0,
            900.0,
            7000000,
            "silence".to_string(),
        )];
        let summary = ManifestSummary::new(1, 7000000, 1, 0, 7000000, 7000000);

        let manifest = Manifest::new(
            "1.0".to_string(),
            "2026-01-19T10:30:00Z".to_string(),
            input.clone(),
            config.clone(),
            chunks.clone(),
            summary.clone(),
        );

        assert_eq!(manifest.version, "1.0");
        assert_eq!(manifest.created_at, "2026-01-19T10:30:00Z");
        assert_eq!(manifest.input, input);
        assert_eq!(manifest.config, config);
        assert_eq!(manifest.chunks, chunks);
        assert_eq!(manifest.summary, summary);
    }

    #[test]
    fn test_manifest_with_current_version() {
        let input = ManifestInput::new("/path/video.mp4".to_string(), 1800.0, "mp4".to_string());
        let config = ManifestConfig::new(20, "m4a".to_string(), Some(128), false);
        let chunks = vec![];
        let summary = ManifestSummary::new(0, 0, 0, 0, 0, 0);

        let manifest = Manifest::with_current_version(
            "2026-01-19T12:00:00Z".to_string(),
            input,
            config,
            chunks,
            summary,
        );

        // Version should be automatically set to "1.0"
        assert_eq!(manifest.version, "1.0");
        assert_eq!(manifest.created_at, "2026-01-19T12:00:00Z");
    }

    #[test]
    fn test_manifest_serialization() {
        let input = ManifestInput::new("/test/video.mp4".to_string(), 1000.0, "mp4".to_string());
        let config = ManifestConfig::new(25, "mp3".to_string(), Some(64), true);
        let chunks = vec![ManifestChunk::new(
            0,
            "chunk_001.mp3".to_string(),
            0.0,
            500.0,
            4000000,
            "silence".to_string(),
        )];
        let summary = ManifestSummary::new(1, 4000000, 1, 0, 4000000, 4000000);
        let manifest = Manifest::with_current_version(
            "2026-01-19T10:00:00Z".to_string(),
            input,
            config,
            chunks,
            summary,
        );

        // Serialize to JSON
        let json = serde_json::to_string_pretty(&manifest).unwrap();

        // Verify key fields are in the JSON
        assert!(json.contains("\"version\": \"1.0\""));
        assert!(json.contains("\"created_at\": \"2026-01-19T10:00:00Z\""));
        assert!(json.contains("\"path\": \"/test/video.mp4\""));
        assert!(json.contains("\"max_size_mb\": 25"));
        assert!(json.contains("\"silence_detection\": true"));
        assert!(json.contains("\"chunk_001.mp3\""));
        assert!(json.contains("\"split_type\": \"silence\""));
        assert!(json.contains("\"total_chunks\": 1"));
    }

    #[test]
    fn test_manifest_deserialization() {
        let json = r#"{
            "version": "1.0",
            "created_at": "2026-01-19T15:00:00Z",
            "input": {
                "path": "/input/movie.mov",
                "duration_secs": 7200.0,
                "format": "mov"
            },
            "config": {
                "max_size_mb": 30,
                "format": "flac",
                "bitrate_kbps": null,
                "silence_detection": false
            },
            "chunks": [
                {
                    "index": 0,
                    "filename": "chunk_001.flac",
                    "start_secs": 0.0,
                    "end_secs": 1800.0,
                    "duration_secs": 1800.0,
                    "size_bytes": 25000000,
                    "split_type": "forced"
                }
            ],
            "summary": {
                "total_chunks": 1,
                "total_size_bytes": 25000000,
                "silence_splits": 0,
                "forced_splits": 1,
                "largest_chunk_bytes": 25000000,
                "smallest_chunk_bytes": 25000000
            }
        }"#;

        let manifest: Manifest = serde_json::from_str(json).unwrap();

        assert_eq!(manifest.version, "1.0");
        assert_eq!(manifest.created_at, "2026-01-19T15:00:00Z");
        assert_eq!(manifest.input.path, "/input/movie.mov");
        assert_eq!(manifest.input.duration_secs, 7200.0);
        assert_eq!(manifest.config.max_size_mb, 30);
        assert_eq!(manifest.config.bitrate_kbps, None);
        assert!(!manifest.config.silence_detection);
        assert_eq!(manifest.chunks.len(), 1);
        assert_eq!(manifest.chunks[0].split_type, "forced");
        assert_eq!(manifest.summary.forced_splits, 1);
    }

    #[test]
    fn test_manifest_roundtrip() {
        let input = ManifestInput::new("/roundtrip/test.mp4".to_string(), 500.0, "mp4".to_string());
        let config = ManifestConfig::new(10, "ogg".to_string(), Some(96), true);
        let chunks = vec![
            ManifestChunk::new(
                0,
                "chunk_001.ogg".to_string(),
                0.0,
                250.0,
                3000000,
                "silence".to_string(),
            ),
            ManifestChunk::new(
                1,
                "chunk_002.ogg".to_string(),
                250.0,
                500.0,
                3100000,
                "forced".to_string(),
            ),
        ];
        let summary = ManifestSummary::new(2, 6100000, 1, 1, 3100000, 3000000);
        let original =
            Manifest::with_current_version("2026-01-19T00:00:00Z".to_string(), input, config, chunks, summary);

        // Serialize and deserialize
        let json = serde_json::to_string(&original).unwrap();
        let deserialized: Manifest = serde_json::from_str(&json).unwrap();

        // Should be exactly equal
        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_manifest_clone() {
        let input = ManifestInput::new("/clone/test.mp4".to_string(), 100.0, "mp4".to_string());
        let config = ManifestConfig::new(25, "mp3".to_string(), Some(64), true);
        let chunks = vec![];
        let summary = ManifestSummary::new(0, 0, 0, 0, 0, 0);
        let manifest =
            Manifest::with_current_version("2026-01-19T00:00:00Z".to_string(), input, config, chunks, summary);

        let cloned = manifest.clone();
        assert_eq!(manifest, cloned);
    }

    #[test]
    fn test_manifest_debug() {
        let input = ManifestInput::new("/debug/test.mp4".to_string(), 100.0, "mp4".to_string());
        let config = ManifestConfig::new(25, "mp3".to_string(), Some(64), true);
        let chunks = vec![];
        let summary = ManifestSummary::new(0, 0, 0, 0, 0, 0);
        let manifest =
            Manifest::with_current_version("2026-01-19T00:00:00Z".to_string(), input, config, chunks, summary);

        let debug_str = format!("{:?}", manifest);
        assert!(debug_str.contains("Manifest"));
        assert!(debug_str.contains("1.0"));
    }

    #[test]
    fn test_manifest_example_from_spec() {
        // Test based on the example in specs/output-management.md Section 5
        let input = ManifestInput::new(
            "/path/to/video.mp4".to_string(),
            3600.5,
            "mp4".to_string(),
        );
        let config = ManifestConfig::new(25, "mp3".to_string(), Some(64), true);
        let chunks = vec![
            ManifestChunk::new(
                0,
                "chunk_001.mp3".to_string(),
                0.0,
                890.5,
                7124000,
                "silence".to_string(),
            ),
            ManifestChunk::new(
                1,
                "chunk_002.mp3".to_string(),
                890.5,
                1785.2,
                7157600,
                "silence".to_string(),
            ),
        ];
        let summary = ManifestSummary::new(4, 28500000, 3, 0, 7200000, 7050000);

        let manifest = Manifest::with_current_version(
            "2026-01-18T10:30:00Z".to_string(),
            input,
            config,
            chunks,
            summary,
        );

        // Verify structure matches spec example
        assert_eq!(manifest.version, "1.0");
        assert_eq!(manifest.input.duration_secs, 3600.5);
        assert_eq!(manifest.config.max_size_mb, 25);
        assert_eq!(manifest.config.bitrate_kbps, Some(64));
        assert!(manifest.config.silence_detection);
        assert_eq!(manifest.chunks.len(), 2);
        assert_eq!(manifest.chunks[0].filename, "chunk_001.mp3");
        assert_eq!(manifest.chunks[1].start_secs, 890.5);

        // Serialize and verify JSON structure
        let json = serde_json::to_string_pretty(&manifest).unwrap();
        assert!(json.contains("\"version\""));
        assert!(json.contains("\"created_at\""));
        assert!(json.contains("\"input\""));
        assert!(json.contains("\"config\""));
        assert!(json.contains("\"chunks\""));
        assert!(json.contains("\"summary\""));
    }

    // ============================================
    // OutputManager::write_manifest tests
    // ============================================

    #[test]
    fn test_write_manifest_creates_file() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("manifest_test");

        let manager = OutputManager::new(output_path.clone(), false);
        manager.prepare().unwrap();

        let input = ManifestInput::new("/test/video.mp4".to_string(), 1000.0, "mp4".to_string());
        let config = ManifestConfig::new(25, "mp3".to_string(), Some(64), true);
        let chunks = vec![];
        let summary = ManifestSummary::new(0, 0, 0, 0, 0, 0);
        let manifest = Manifest::with_current_version(
            "2026-01-19T10:00:00Z".to_string(),
            input,
            config,
            chunks,
            summary,
        );

        let result = manager.write_manifest(&manifest);
        assert!(result.is_ok());

        // Verify file was created
        let manifest_path = output_path.join("manifest.json");
        assert!(manifest_path.exists());
        assert!(manifest_path.is_file());
    }

    #[test]
    fn test_write_manifest_content_is_valid_json() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("json_content_test");

        let manager = OutputManager::new(output_path.clone(), false);
        manager.prepare().unwrap();

        let input = ManifestInput::new("/path/to/input.mov".to_string(), 3600.5, "mov".to_string());
        let config = ManifestConfig::new(20, "m4a".to_string(), Some(128), false);
        let chunks = vec![
            ManifestChunk::new(
                0,
                "chunk_001.m4a".to_string(),
                0.0,
                900.0,
                7200000,
                "forced".to_string(),
            ),
        ];
        let summary = ManifestSummary::new(1, 7200000, 0, 1, 7200000, 7200000);
        let manifest = Manifest::with_current_version(
            "2026-01-19T12:00:00Z".to_string(),
            input,
            config,
            chunks,
            summary,
        );

        manager.write_manifest(&manifest).unwrap();

        // Read the file and verify it's valid JSON
        let manifest_path = output_path.join("manifest.json");
        let content = std::fs::read_to_string(&manifest_path).unwrap();
        let parsed: Manifest = serde_json::from_str(&content).unwrap();

        assert_eq!(parsed.version, "1.0");
        assert_eq!(parsed.input.path, "/path/to/input.mov");
        assert_eq!(parsed.config.max_size_mb, 20);
        assert_eq!(parsed.chunks.len(), 1);
        assert_eq!(parsed.summary.total_chunks, 1);
    }

    #[test]
    fn test_write_manifest_pretty_printed() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("pretty_print_test");

        let manager = OutputManager::new(output_path.clone(), false);
        manager.prepare().unwrap();

        let input = ManifestInput::new("/test.mp4".to_string(), 100.0, "mp4".to_string());
        let config = ManifestConfig::new(25, "mp3".to_string(), Some(64), true);
        let chunks = vec![];
        let summary = ManifestSummary::new(0, 0, 0, 0, 0, 0);
        let manifest = Manifest::with_current_version(
            "2026-01-19T00:00:00Z".to_string(),
            input,
            config,
            chunks,
            summary,
        );

        manager.write_manifest(&manifest).unwrap();

        // Verify the file is pretty-printed (contains newlines and indentation)
        let manifest_path = output_path.join("manifest.json");
        let content = std::fs::read_to_string(&manifest_path).unwrap();

        // Pretty-printed JSON has multiple lines
        assert!(content.contains('\n'));
        // Pretty-printed JSON has indentation (spaces at start of lines)
        assert!(content.contains("  \"version\""));
    }

    #[test]
    fn test_write_manifest_full_example() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("full_example_test");

        let manager = OutputManager::new(output_path.clone(), false);
        manager.prepare().unwrap();

        // Create a manifest matching the spec example
        let input = ManifestInput::new(
            "/path/to/video.mp4".to_string(),
            3600.5,
            "mp4".to_string(),
        );
        let config = ManifestConfig::new(25, "mp3".to_string(), Some(64), true);
        let chunks = vec![
            ManifestChunk::new(
                0,
                "chunk_001.mp3".to_string(),
                0.0,
                890.5,
                7124000,
                "silence".to_string(),
            ),
            ManifestChunk::new(
                1,
                "chunk_002.mp3".to_string(),
                890.5,
                1785.2,
                7157600,
                "silence".to_string(),
            ),
        ];
        let summary = ManifestSummary::new(4, 28500000, 3, 0, 7200000, 7050000);
        let manifest = Manifest::with_current_version(
            "2026-01-18T10:30:00Z".to_string(),
            input,
            config,
            chunks,
            summary,
        );

        manager.write_manifest(&manifest).unwrap();

        // Read back and verify
        let manifest_path = output_path.join("manifest.json");
        let content = std::fs::read_to_string(&manifest_path).unwrap();
        let parsed: Manifest = serde_json::from_str(&content).unwrap();

        // Verify all fields
        assert_eq!(parsed.version, "1.0");
        assert_eq!(parsed.created_at, "2026-01-18T10:30:00Z");
        assert_eq!(parsed.input.path, "/path/to/video.mp4");
        assert_eq!(parsed.input.duration_secs, 3600.5);
        assert_eq!(parsed.input.format, "mp4");
        assert_eq!(parsed.config.max_size_mb, 25);
        assert_eq!(parsed.config.format, "mp3");
        assert_eq!(parsed.config.bitrate_kbps, Some(64));
        assert!(parsed.config.silence_detection);
        assert_eq!(parsed.chunks.len(), 2);
        assert_eq!(parsed.chunks[0].index, 0);
        assert_eq!(parsed.chunks[0].filename, "chunk_001.mp3");
        assert_eq!(parsed.chunks[0].start_secs, 0.0);
        assert_eq!(parsed.chunks[0].end_secs, 890.5);
        assert_eq!(parsed.chunks[0].split_type, "silence");
        assert_eq!(parsed.chunks[1].index, 1);
        assert_eq!(parsed.summary.total_chunks, 4);
        assert_eq!(parsed.summary.total_size_bytes, 28500000);
        assert_eq!(parsed.summary.silence_splits, 3);
        assert_eq!(parsed.summary.forced_splits, 0);
    }

    #[test]
    fn test_write_manifest_overwrites_existing() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("overwrite_test");

        let manager = OutputManager::new(output_path.clone(), false);
        manager.prepare().unwrap();

        // Write first manifest
        let input1 = ManifestInput::new("/first.mp4".to_string(), 100.0, "mp4".to_string());
        let config1 = ManifestConfig::new(25, "mp3".to_string(), Some(64), true);
        let manifest1 = Manifest::with_current_version(
            "2026-01-19T00:00:00Z".to_string(),
            input1,
            config1,
            vec![],
            ManifestSummary::new(0, 0, 0, 0, 0, 0),
        );
        manager.write_manifest(&manifest1).unwrap();

        // Write second manifest (should overwrite)
        let input2 = ManifestInput::new("/second.mp4".to_string(), 200.0, "mp4".to_string());
        let config2 = ManifestConfig::new(30, "m4a".to_string(), Some(128), false);
        let manifest2 = Manifest::with_current_version(
            "2026-01-19T12:00:00Z".to_string(),
            input2,
            config2,
            vec![],
            ManifestSummary::new(0, 0, 0, 0, 0, 0),
        );
        manager.write_manifest(&manifest2).unwrap();

        // Verify second manifest was written
        let manifest_path = output_path.join("manifest.json");
        let content = std::fs::read_to_string(&manifest_path).unwrap();
        let parsed: Manifest = serde_json::from_str(&content).unwrap();

        assert_eq!(parsed.input.path, "/second.mp4");
        assert_eq!(parsed.config.max_size_mb, 30);
        assert_eq!(parsed.config.format, "m4a");
    }

    #[test]
    fn test_write_manifest_error_nonexistent_directory() {
        let manager = OutputManager::new(PathBuf::from("/nonexistent/path/that/doesnt/exist"), false);

        let input = ManifestInput::new("/test.mp4".to_string(), 100.0, "mp4".to_string());
        let config = ManifestConfig::new(25, "mp3".to_string(), Some(64), true);
        let manifest = Manifest::with_current_version(
            "2026-01-19T00:00:00Z".to_string(),
            input,
            config,
            vec![],
            ManifestSummary::new(0, 0, 0, 0, 0, 0),
        );

        let result = manager.write_manifest(&manifest);
        assert!(result.is_err());

        // Should be an IO error
        if let Err(CarveError::Io(_)) = result {
            // Expected
        } else {
            panic!("Expected Io error, got {:?}", result);
        }
    }

    #[test]
    fn test_write_manifest_with_empty_chunks() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("empty_chunks_test");

        let manager = OutputManager::new(output_path.clone(), false);
        manager.prepare().unwrap();

        let input = ManifestInput::new("/small.mp4".to_string(), 10.0, "mp4".to_string());
        let config = ManifestConfig::new(25, "mp3".to_string(), Some(64), true);
        let chunks: Vec<ManifestChunk> = vec![];
        let summary = ManifestSummary::new(0, 0, 0, 0, 0, 0);
        let manifest = Manifest::with_current_version(
            "2026-01-19T00:00:00Z".to_string(),
            input,
            config,
            chunks,
            summary,
        );

        manager.write_manifest(&manifest).unwrap();

        let manifest_path = output_path.join("manifest.json");
        let content = std::fs::read_to_string(&manifest_path).unwrap();
        let parsed: Manifest = serde_json::from_str(&content).unwrap();

        assert!(parsed.chunks.is_empty());
        assert_eq!(parsed.summary.total_chunks, 0);
    }

    #[test]
    fn test_write_manifest_with_many_chunks() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("many_chunks_test");

        let manager = OutputManager::new(output_path.clone(), false);
        manager.prepare().unwrap();

        // Create 100 chunks
        let chunks: Vec<ManifestChunk> = (0..100)
            .map(|i| {
                ManifestChunk::new(
                    i,
                    format!("chunk_{:03}.mp3", i + 1),
                    i as f64 * 100.0,
                    (i + 1) as f64 * 100.0,
                    7000000,
                    if i % 2 == 0 { "silence" } else { "forced" }.to_string(),
                )
            })
            .collect();

        let input = ManifestInput::new("/long.mp4".to_string(), 10000.0, "mp4".to_string());
        let config = ManifestConfig::new(25, "mp3".to_string(), Some(64), true);
        let summary = ManifestSummary::new(100, 700000000, 50, 50, 7000000, 7000000);
        let manifest = Manifest::with_current_version(
            "2026-01-19T00:00:00Z".to_string(),
            input,
            config,
            chunks,
            summary,
        );

        manager.write_manifest(&manifest).unwrap();

        let manifest_path = output_path.join("manifest.json");
        let content = std::fs::read_to_string(&manifest_path).unwrap();
        let parsed: Manifest = serde_json::from_str(&content).unwrap();

        assert_eq!(parsed.chunks.len(), 100);
        assert_eq!(parsed.summary.total_chunks, 100);
        assert_eq!(parsed.chunks[0].filename, "chunk_001.mp3");
        assert_eq!(parsed.chunks[99].filename, "chunk_100.mp3");
    }

    #[test]
    fn test_write_manifest_with_no_bitrate() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("no_bitrate_test");

        let manager = OutputManager::new(output_path.clone(), false);
        manager.prepare().unwrap();

        let input = ManifestInput::new("/audio.wav".to_string(), 100.0, "wav".to_string());
        let config = ManifestConfig::new(50, "wav".to_string(), None, false); // No bitrate for WAV
        let summary = ManifestSummary::new(1, 10000000, 0, 0, 10000000, 10000000);
        let manifest = Manifest::with_current_version(
            "2026-01-19T00:00:00Z".to_string(),
            input,
            config,
            vec![],
            summary,
        );

        manager.write_manifest(&manifest).unwrap();

        let manifest_path = output_path.join("manifest.json");
        let content = std::fs::read_to_string(&manifest_path).unwrap();
        let parsed: Manifest = serde_json::from_str(&content).unwrap();

        assert_eq!(parsed.config.format, "wav");
        assert_eq!(parsed.config.bitrate_kbps, None);

        // Verify JSON has null for bitrate
        assert!(content.contains("\"bitrate_kbps\": null"));
    }
}
