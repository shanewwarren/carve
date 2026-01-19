// Directory and manifest management

use crate::config::AudioFormat;
use crate::error::{CarveError, Result};
use std::path::PathBuf;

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
/// let manager = OutputManager::new(PathBuf::from("./chunks"));
/// manager.prepare()?;
/// let chunk_path = manager.chunk_path(0, &AudioFormat::Mp3);
/// // Returns: "./chunks/chunk_001.mp3"
/// ```
#[derive(Debug, Clone)]
#[allow(dead_code)] // Will be used in Task 8.1 (main pipeline)
pub struct OutputManager {
    /// The output directory path where chunks and manifest will be stored
    output_dir: PathBuf,
}

#[allow(dead_code)] // Will be used in Task 8.1 (main pipeline)
impl OutputManager {
    /// Creates a new OutputManager for the specified output directory.
    ///
    /// # Arguments
    ///
    /// * `output_dir` - Path to the directory where chunks will be stored
    ///
    /// # Example
    ///
    /// ```ignore
    /// let manager = OutputManager::new(PathBuf::from("./output"));
    /// ```
    pub fn new(output_dir: PathBuf) -> Self {
        Self { output_dir }
    }

    /// Prepares the output directory for chunk storage.
    ///
    /// This method checks if the output directory exists:
    /// - If it exists, returns an error (no overwrite support initially)
    /// - If it doesn't exist, creates the directory and any parent directories
    ///
    /// # Errors
    ///
    /// Returns `CarveError::OutputDirectoryExists` if the directory already exists.
    /// Returns `CarveError::Io` if directory creation fails.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let manager = OutputManager::new(PathBuf::from("./new_output"));
    /// manager.prepare()?;
    /// ```
    pub fn prepare(&self) -> Result<()> {
        if self.output_dir.exists() {
            return Err(CarveError::OutputDirectoryExists(self.output_dir.clone()));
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
        let manager = OutputManager::new(path.clone());
        assert_eq!(manager.output_dir, path);
    }

    #[test]
    fn test_output_manager_new_relative_path() {
        let path = PathBuf::from("relative/path");
        let manager = OutputManager::new(path.clone());
        assert_eq!(manager.output_dir, path);
    }

    #[test]
    fn test_output_manager_clone() {
        let manager = OutputManager::new(PathBuf::from("/test/path"));
        let cloned = manager.clone();
        assert_eq!(manager.output_dir, cloned.output_dir);
    }

    #[test]
    fn test_output_manager_debug() {
        let manager = OutputManager::new(PathBuf::from("/test/path"));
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

        let manager = OutputManager::new(output_path.clone());
        let result = manager.prepare();

        assert!(result.is_ok());
        assert!(output_path.exists());
        assert!(output_path.is_dir());
    }

    #[test]
    fn test_prepare_creates_nested_directories() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("deep/nested/output/dir");

        let manager = OutputManager::new(output_path.clone());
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

        let manager = OutputManager::new(output_path.clone());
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

        let manager = OutputManager::new(output_path.clone());
        let result = manager.prepare();

        // Should error because the path exists (even though it's a file)
        assert!(result.is_err());
    }

    // ============================================
    // OutputManager::chunk_path tests
    // ============================================

    #[test]
    fn test_chunk_path_mp3() {
        let manager = OutputManager::new(PathBuf::from("/output"));
        let path = manager.chunk_path(0, &AudioFormat::Mp3);
        assert_eq!(path, PathBuf::from("/output/chunk_001.mp3"));
    }

    #[test]
    fn test_chunk_path_all_formats() {
        let manager = OutputManager::new(PathBuf::from("/output"));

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
        let manager = OutputManager::new(PathBuf::from("/output"));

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
        let manager = OutputManager::new(PathBuf::from("relative/output"));
        let path = manager.chunk_path(0, &AudioFormat::Mp3);
        assert_eq!(path, PathBuf::from("relative/output/chunk_001.mp3"));
    }

    #[test]
    fn test_chunk_path_current_directory() {
        let manager = OutputManager::new(PathBuf::from("."));
        let path = manager.chunk_path(0, &AudioFormat::Mp3);
        assert_eq!(path, PathBuf::from("./chunk_001.mp3"));
    }

    // ============================================
    // OutputManager::manifest_path tests
    // ============================================

    #[test]
    fn test_manifest_path() {
        let manager = OutputManager::new(PathBuf::from("/output"));
        let path = manager.manifest_path();
        assert_eq!(path, PathBuf::from("/output/manifest.json"));
    }

    #[test]
    fn test_manifest_path_relative() {
        let manager = OutputManager::new(PathBuf::from("relative/output"));
        let path = manager.manifest_path();
        assert_eq!(path, PathBuf::from("relative/output/manifest.json"));
    }

    // ============================================
    // OutputManager::output_dir tests
    // ============================================

    #[test]
    fn test_output_dir_getter() {
        let path = PathBuf::from("/test/output");
        let manager = OutputManager::new(path.clone());
        assert_eq!(manager.output_dir(), &path);
    }

    // ============================================
    // Integration-style tests
    // ============================================

    #[test]
    fn test_full_workflow() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("workflow_test");

        let manager = OutputManager::new(output_path.clone());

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

        let manager = OutputManager::new(output_path.clone());

        // First prepare should succeed
        manager.prepare().unwrap();

        // Second prepare should fail
        let result = manager.prepare();
        assert!(matches!(result, Err(CarveError::OutputDirectoryExists(_))));
    }
}
