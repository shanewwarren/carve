//! Binary download, extraction, and replacement logic.
//!
//! This module handles the actual update process: downloading the new binary,
//! extracting it from the tarball, and atomically replacing the current executable.

use std::io::Read;
use std::path::Path;

use flate2::read::GzDecoder;
use tar::Archive;

use crate::error::{CarveError, Result};

use super::USER_AGENT;

/// Downloads and extracts the carve binary from a tarball URL.
///
/// # Arguments
///
/// * `url` - Direct download URL for the .tar.gz artifact
///
/// # Returns
///
/// The raw bytes of the extracted carve binary.
///
/// # Errors
///
/// Returns an error if:
/// - The download fails
/// - The tarball cannot be decompressed
/// - The carve binary is not found in the archive
pub fn download_and_extract(url: &str) -> Result<Vec<u8>> {
    // Download the tarball
    let response = ureq::get(url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| CarveError::UpgradeHttp(e.to_string()))?;

    let mut bytes = Vec::new();
    response
        .into_reader()
        .read_to_end(&mut bytes)
        .map_err(CarveError::Io)?;

    // Decompress gzip
    let decoder = GzDecoder::new(&bytes[..]);

    // Extract tar archive
    let mut archive = Archive::new(decoder);
    for entry in archive.entries().map_err(CarveError::Io)? {
        let mut entry = entry.map_err(CarveError::Io)?;
        let path = entry.path().map_err(CarveError::Io)?;

        // Look for the carve binary (may be at root or in a subdirectory)
        if path.file_name().map(|n| n == "carve").unwrap_or(false) {
            let mut binary = Vec::new();
            entry.read_to_end(&mut binary).map_err(CarveError::Io)?;
            return Ok(binary);
        }
    }

    Err(CarveError::UpgradeNoBinary {
        os: "unknown".to_string(),
        arch: "unknown".to_string(),
    })
}

/// Atomically replaces the current executable with a new binary.
///
/// The replacement process:
/// 1. Write new binary to `<exe>.new`
/// 2. Set executable permissions (Unix only)
/// 3. Rename current executable to `<exe>.old`
/// 4. Rename new binary to current executable path
/// 5. Delete the `.old` file
///
/// This ensures the binary is never in a partially-written state.
///
/// # Arguments
///
/// * `new_binary` - The raw bytes of the new executable
///
/// # Errors
///
/// Returns an error if:
/// - The current executable path cannot be determined
/// - Any file operation fails
pub fn replace_binary(new_binary: &[u8]) -> Result<()> {
    let current_exe =
        std::env::current_exe().map_err(|_| CarveError::UpgradeNoExecutablePath)?;

    let new_path = current_exe.with_extension("new");
    let old_path = current_exe.with_extension("old");

    // Write new binary to temporary location
    std::fs::write(&new_path, new_binary).map_err(CarveError::Io)?;

    // Set executable permissions on Unix
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&new_path, std::fs::Permissions::from_mode(0o755))
            .map_err(CarveError::Io)?;
    }

    // Atomic replacement
    // First, remove any existing .old file
    if old_path.exists() {
        std::fs::remove_file(&old_path).map_err(CarveError::Io)?;
    }

    // Rename current to .old
    std::fs::rename(&current_exe, &old_path).map_err(CarveError::Io)?;

    // Rename .new to current
    if let Err(e) = std::fs::rename(&new_path, &current_exe) {
        // Try to restore the old binary if rename fails
        let _ = std::fs::rename(&old_path, &current_exe);
        return Err(CarveError::Io(e));
    }

    // Clean up .old file
    let _ = std::fs::remove_file(&old_path);

    Ok(())
}

/// Checks if a path appears to be writable by attempting to create a test file.
///
/// # Arguments
///
/// * `path` - The path to check
///
/// # Returns
///
/// `true` if the path is writable, `false` otherwise.
pub fn is_path_writable(path: &Path) -> bool {
    let test_path = path.with_extension("write_test");
    if std::fs::write(&test_path, b"test").is_ok() {
        let _ = std::fs::remove_file(&test_path);
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_is_path_writable_with_writable_dir() {
        let dir = tempdir().unwrap();
        let test_file = dir.path().join("test");
        fs::write(&test_file, b"content").unwrap();

        assert!(is_path_writable(&test_file));
    }

    #[test]
    fn test_is_path_writable_with_nonexistent_parent() {
        let path = std::path::Path::new("/nonexistent/path/file");
        assert!(!is_path_writable(path));
    }
}
