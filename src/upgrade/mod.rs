//! Self-update functionality for carve.
//!
//! This module provides the ability to check for and install newer versions
//! of carve directly from the command line.
//!
//! # Components
//!
//! - [`version`] - Version checking and comparison logic
//! - [`update`] - Binary download, extraction, and replacement

mod update;
mod version;

pub use update::{download_and_extract, replace_binary};
pub use version::{check_for_update, fetch_latest_release, get_platform_target, UpgradeInfo};

/// GitHub repository owner for carve releases.
pub const GITHUB_OWNER: &str = "shanewwarren";

/// GitHub repository name for carve releases.
pub const GITHUB_REPO: &str = "carve";

/// User agent string for GitHub API requests.
pub const USER_AGENT: &str = "carve-upgrade";
