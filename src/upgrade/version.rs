//! Version checking logic for self-update functionality.
//!
//! This module handles fetching release information from GitHub
//! and comparing versions to determine if an update is available.

use semver::Version;
use serde::Deserialize;

use crate::error::{CarveError, Result};

use super::{GITHUB_OWNER, GITHUB_REPO, USER_AGENT};

/// Information about available updates.
#[derive(Debug, Clone)]
pub struct UpgradeInfo {
    /// Currently installed version of carve.
    pub current_version: Version,
    /// Latest version available on GitHub.
    pub latest_version: Version,
    /// Whether an update is available (latest > current).
    pub is_update_available: bool,
    /// URL to download the artifact for the current platform (if update available).
    pub download_url: Option<String>,
}

impl UpgradeInfo {
    /// Creates a new UpgradeInfo.
    pub fn new(
        current_version: Version,
        latest_version: Version,
        download_url: Option<String>,
    ) -> Self {
        let is_update_available = latest_version > current_version;
        Self {
            current_version,
            latest_version,
            is_update_available,
            download_url,
        }
    }

    /// Prints the version check result to stdout.
    ///
    /// Displays current and latest versions, and whether an update is available.
    pub fn print_check_result(&self) {
        println!("Current version: v{}", self.current_version);
        println!("Latest version:  v{}", self.latest_version);

        if self.is_update_available {
            println!("Update available! Run 'carve upgrade' to install.");
        } else if self.current_version > self.latest_version {
            println!("You're running a development version ahead of the latest release.");
        } else {
            println!("You're running the latest version.");
        }
    }
}

/// GitHub release metadata from the API.
#[derive(Debug, Deserialize)]
pub struct Release {
    /// The release tag name (e.g., "v0.1.0").
    pub tag_name: String,
    /// Assets attached to this release.
    pub assets: Vec<Asset>,
}

/// A release asset (binary artifact).
#[derive(Debug, Deserialize)]
pub struct Asset {
    /// Filename of the asset.
    pub name: String,
    /// Direct download URL for the asset.
    pub browser_download_url: String,
}

/// Returns the platform target string for the current system.
///
/// This is used to find the matching binary artifact for download.
///
/// # Returns
///
/// A target triple string like "x86_64-apple-darwin" or "aarch64-unknown-linux-gnu".
pub fn get_platform_target() -> String {
    let arch = if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "unknown"
    };

    let os = if cfg!(target_os = "macos") {
        "apple-darwin"
    } else if cfg!(target_os = "linux") {
        "unknown-linux-gnu"
    } else {
        "unknown"
    };

    format!("{}-{}", arch, os)
}

/// Fetches the latest release metadata from GitHub.
///
/// # Errors
///
/// Returns an error if:
/// - The HTTP request fails
/// - The response cannot be parsed as JSON
/// - No releases are found
pub fn fetch_latest_release() -> Result<Release> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/releases/latest",
        GITHUB_OWNER, GITHUB_REPO
    );

    let response = ureq::get(&url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| CarveError::UpgradeHttp(e.to_string()))?;

    response
        .into_json::<Release>()
        .map_err(|e| CarveError::UpgradeJson(e.to_string()))
}

/// Parses a version string, stripping any leading 'v' prefix.
///
/// # Arguments
///
/// * `version_str` - Version string like "v0.1.0" or "0.1.0"
///
/// # Errors
///
/// Returns an error if the version string is not valid semver.
fn parse_version(version_str: &str) -> Result<Version> {
    let cleaned = version_str.strip_prefix('v').unwrap_or(version_str);
    Version::parse(cleaned).map_err(|e| CarveError::UpgradeInvalidVersion(e.to_string()))
}

/// Finds the download URL for the artifact matching the given target.
///
/// # Arguments
///
/// * `release` - The GitHub release metadata
/// * `target` - The platform target string (e.g., "x86_64-apple-darwin")
///
/// # Returns
///
/// The download URL if a matching artifact is found, or None otherwise.
fn find_artifact_url(release: &Release, target: &str) -> Option<String> {
    let expected_name = format!("carve-{}-{}.tar.gz", release.tag_name, target);
    release
        .assets
        .iter()
        .find(|a| a.name == expected_name)
        .map(|a| a.browser_download_url.clone())
}

/// Checks for available updates by comparing the current version with GitHub releases.
///
/// # Returns
///
/// An `UpgradeInfo` struct containing version comparison results.
///
/// # Errors
///
/// Returns an error if:
/// - The current version cannot be parsed
/// - The GitHub API request fails
/// - The release version cannot be parsed
pub fn check_for_update() -> Result<UpgradeInfo> {
    // Parse current version from Cargo.toml (embedded at compile time)
    let current = parse_version(env!("CARGO_PKG_VERSION"))?;

    // Fetch latest release from GitHub
    let release = fetch_latest_release()?;
    let latest = parse_version(&release.tag_name)?;

    // Find download URL only if update is available
    let download_url = if latest > current {
        let target = get_platform_target();
        find_artifact_url(&release, &target)
    } else {
        None
    };

    Ok(UpgradeInfo::new(current, latest, download_url))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_version_with_prefix() {
        let version = parse_version("v1.2.3").unwrap();
        assert_eq!(version, Version::new(1, 2, 3));
    }

    #[test]
    fn test_parse_version_without_prefix() {
        let version = parse_version("1.2.3").unwrap();
        assert_eq!(version, Version::new(1, 2, 3));
    }

    #[test]
    fn test_parse_version_invalid() {
        let result = parse_version("not-a-version");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_platform_target_format() {
        let target = get_platform_target();
        // Should contain a hyphen separating arch and os
        assert!(target.contains('-'));
        // Should not contain "unknown-unknown"
        assert_ne!(target, "unknown-unknown");
    }

    #[test]
    fn test_upgrade_info_new_update_available() {
        let current = Version::new(0, 1, 0);
        let latest = Version::new(0, 2, 0);
        let info = UpgradeInfo::new(current, latest, Some("http://example.com".to_string()));

        assert!(info.is_update_available);
        assert!(info.download_url.is_some());
    }

    #[test]
    fn test_upgrade_info_new_up_to_date() {
        let current = Version::new(0, 2, 0);
        let latest = Version::new(0, 2, 0);
        let info = UpgradeInfo::new(current, latest, None);

        assert!(!info.is_update_available);
        assert!(info.download_url.is_none());
    }

    #[test]
    fn test_upgrade_info_new_ahead_of_latest() {
        // Edge case: local version is newer (e.g., dev build)
        let current = Version::new(0, 3, 0);
        let latest = Version::new(0, 2, 0);
        let info = UpgradeInfo::new(current, latest, None);

        assert!(!info.is_update_available);
    }

    #[test]
    fn test_find_artifact_url_matching() {
        let release = Release {
            tag_name: "v0.1.0".to_string(),
            assets: vec![
                Asset {
                    name: "carve-v0.1.0-x86_64-apple-darwin.tar.gz".to_string(),
                    browser_download_url: "https://example.com/darwin.tar.gz".to_string(),
                },
                Asset {
                    name: "carve-v0.1.0-x86_64-unknown-linux-gnu.tar.gz".to_string(),
                    browser_download_url: "https://example.com/linux.tar.gz".to_string(),
                },
            ],
        };

        let url = find_artifact_url(&release, "x86_64-apple-darwin");
        assert_eq!(url, Some("https://example.com/darwin.tar.gz".to_string()));
    }

    #[test]
    fn test_find_artifact_url_no_match() {
        let release = Release {
            tag_name: "v0.1.0".to_string(),
            assets: vec![Asset {
                name: "carve-v0.1.0-x86_64-apple-darwin.tar.gz".to_string(),
                browser_download_url: "https://example.com/darwin.tar.gz".to_string(),
            }],
        };

        let url = find_artifact_url(&release, "aarch64-unknown-linux-gnu");
        assert!(url.is_none());
    }

    #[test]
    fn test_upgrade_info_print_check_result_update_available() {
        // This test verifies the method doesn't panic
        // Actual output verification would require capturing stdout
        let current = Version::new(0, 1, 0);
        let latest = Version::new(0, 2, 0);
        let info = UpgradeInfo::new(current, latest, Some("http://example.com".to_string()));

        // Should not panic
        info.print_check_result();
    }

    #[test]
    fn test_upgrade_info_print_check_result_up_to_date() {
        let current = Version::new(0, 2, 0);
        let latest = Version::new(0, 2, 0);
        let info = UpgradeInfo::new(current, latest, None);

        // Should not panic
        info.print_check_result();
    }

    #[test]
    fn test_upgrade_info_print_check_result_dev_version() {
        // Edge case: local version is newer (e.g., dev build)
        let current = Version::new(0, 3, 0);
        let latest = Version::new(0, 2, 0);
        let info = UpgradeInfo::new(current, latest, None);

        // Should not panic
        info.print_check_result();
    }
}
