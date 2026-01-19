# Self-Update Specification

**Status:** ✅ Complete
**Version:** 1.0
**Last Updated:** 2026-01-19

---

## 1. Overview

### Purpose

The self-update feature allows users to check for and install newer versions of carve directly from the command line. This eliminates the need to manually download releases or re-run install scripts.

### Goals

- **Version awareness** - Check current version against latest GitHub release
- **One-command update** - Download and replace binary with `carve upgrade`
- **Platform detection** - Automatically select correct binary for user's system
- **Safe replacement** - Atomic binary replacement without corrupting installation

### Non-Goals

- **Automatic updates** - Updates only when user explicitly requests
- **Rollback support** - No built-in downgrade mechanism
- **Update notifications** - No startup version checks or reminders

---

## 2. Architecture

### Component Structure

```
src/
├── main.rs              # CLI entry point (modified for subcommands)
├── cli.rs               # Argument definitions (modified for subcommands)
├── upgrade/
│   ├── mod.rs           # Module exports
│   ├── version.rs       # Version checking logic
│   └── update.rs        # Binary download and replacement
└── error.rs             # Extended with upgrade errors
```

### Component Diagram

```
┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
│  carve upgrade  │────▶│  GitHub API     │────▶│  Compare        │
│    --check      │     │  /releases      │     │  Versions       │
└─────────────────┘     └─────────────────┘     └─────────────────┘
                                                        │
                                                        ▼
┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
│  Replace Binary │◀────│  Extract tar.gz │◀────│  Download       │
│  (atomic)       │     │                 │     │  Artifact       │
└─────────────────┘     └─────────────────┘     └─────────────────┘
```

### Data Flow

1. User runs `carve upgrade` or `carve upgrade --check`
2. Fetch latest release metadata from GitHub API
3. Compare current version with latest using semver
4. If `--check`: display comparison and exit
5. If upgrading: detect platform, download artifact, extract, replace binary

---

## 3. Core Types

### 3.1 UpgradeInfo

Information about available updates.

```rust
pub struct UpgradeInfo {
    pub current_version: Version,
    pub latest_version: Version,
    pub is_update_available: bool,
    pub download_url: Option<String>,
}
```

| Field | Type | Description |
|-------|------|-------------|
| current_version | semver::Version | Currently installed version |
| latest_version | semver::Version | Latest version on GitHub |
| is_update_available | bool | True if latest > current |
| download_url | Option<String> | URL to download artifact (if update available) |

### 3.2 UpgradeError

Errors specific to the upgrade process.

```rust
#[derive(Error, Debug)]
pub enum UpgradeError {
    #[error("HTTP request failed: {0}")]
    Http(String),

    #[error("Failed to parse JSON response: {0}")]
    Json(String),

    #[error("Invalid version format: {0}")]
    InvalidVersion(String),

    #[error("No releases found on GitHub")]
    NoRelease,

    #[error("No binary available for platform: {os}-{arch}")]
    NoBinary { os: String, arch: String },

    #[error("Cannot determine executable path")]
    NoExecutablePath,

    #[error("IO error during upgrade: {0}")]
    Io(#[from] std::io::Error),
}
```

### 3.3 CLI Structure Change

The CLI must change from flat arguments to subcommands:

```rust
#[derive(Parser, Debug)]
#[command(name = "carve")]
#[command(about = "Split video files into transcription-ready audio chunks")]
#[command(version)]
pub enum Command {
    /// Split a video file into audio chunks (default behavior)
    Split(SplitArgs),

    /// Check for and install updates
    Upgrade(UpgradeArgs),
}

#[derive(Args, Debug)]
pub struct SplitArgs {
    /// Input video file path
    #[arg(value_name = "INPUT")]
    pub input: PathBuf,

    // ... existing args ...
}

#[derive(Args, Debug)]
pub struct UpgradeArgs {
    /// Only check for updates, don't install
    #[arg(long)]
    pub check: bool,
}
```

**Backward Compatibility:** To maintain `carve video.mp4` usage without explicit `split` subcommand:

```rust
#[derive(Parser, Debug)]
#[command(name = "carve")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    // Fallback: if no subcommand, treat positional arg as input file
    #[arg(value_name = "INPUT")]
    pub input: Option<PathBuf>,

    // ... other args with defaults ...
}
```

---

## 4. Behaviors

### 4.1 Check for Updates

**Command:** `carve upgrade --check`

**Purpose:** Display version comparison without making changes.

**Output (update available):**
```
Current version: v0.1.0
Latest version:  v0.2.0
Update available! Run 'carve upgrade' to install.
```

**Output (up to date):**
```
Current version: v0.2.0
Latest version:  v0.2.0
You're running the latest version.
```

**Implementation:**

```rust
pub fn check_for_update() -> Result<UpgradeInfo, UpgradeError> {
    let current = Version::parse(env!("CARGO_PKG_VERSION"))
        .map_err(|e| UpgradeError::InvalidVersion(e.to_string()))?;

    let release = fetch_latest_release()?;
    let latest = parse_version(&release.tag_name)?;

    let is_update_available = latest > current;
    let download_url = if is_update_available {
        find_artifact_url(&release, get_platform_target())?
    } else {
        None
    };

    Ok(UpgradeInfo {
        current_version: current,
        latest_version: latest,
        is_update_available,
        download_url,
    })
}
```

### 4.2 Perform Upgrade

**Command:** `carve upgrade`

**Purpose:** Download and install the latest version.

**Output:**
```
Current version: v0.1.0
Latest version:  v0.2.0

Downloading carve-v0.2.0-aarch64-apple-darwin.tar.gz...
Extracting...
Installing...

Successfully upgraded to v0.2.0!
```

**Implementation Steps:**

1. **Fetch release metadata:**
   ```rust
   let release = fetch_latest_release()?;
   ```

2. **Detect platform:**
   ```rust
   fn get_platform_target() -> String {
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
   ```

3. **Find matching artifact:**
   ```rust
   fn find_artifact_url(release: &Release, target: &str) -> Result<String, UpgradeError> {
       let expected_name = format!("carve-{}-{}.tar.gz", release.tag_name, target);
       release.assets
           .iter()
           .find(|a| a.name == expected_name)
           .map(|a| a.browser_download_url.clone())
           .ok_or_else(|| UpgradeError::NoBinary {
               os: target.to_string(),
               arch: target.to_string(),
           })
   }
   ```

4. **Download and extract:**
   ```rust
   fn download_and_extract(url: &str) -> Result<Vec<u8>, UpgradeError> {
       let response = ureq::get(url).call()?;
       let mut bytes = Vec::new();
       response.into_reader().read_to_end(&mut bytes)?;

       // Decompress gzip
       let decoder = GzDecoder::new(&bytes[..]);

       // Extract tar
       let mut archive = Archive::new(decoder);
       for entry in archive.entries()? {
           let mut entry = entry?;
           if entry.path()?.ends_with("carve") {
               let mut binary = Vec::new();
               entry.read_to_end(&mut binary)?;
               return Ok(binary);
           }
       }
       Err(UpgradeError::NoBinary { ... })
   }
   ```

5. **Replace binary (Unix):**
   ```rust
   fn replace_binary(new_binary: &[u8]) -> Result<(), UpgradeError> {
       let current_exe = std::env::current_exe()?;
       let new_path = current_exe.with_extension("new");
       let old_path = current_exe.with_extension("old");

       // Write new binary
       std::fs::write(&new_path, new_binary)?;

       // Set executable permission
       #[cfg(unix)]
       {
           use std::os::unix::fs::PermissionsExt;
           std::fs::set_permissions(&new_path, std::fs::Permissions::from_mode(0o755))?;
       }

       // Atomic replacement
       if old_path.exists() {
           std::fs::remove_file(&old_path)?;
       }
       std::fs::rename(&current_exe, &old_path)?;
       std::fs::rename(&new_path, &current_exe)?;
       std::fs::remove_file(&old_path)?;

       Ok(())
   }
   ```

### 4.3 GitHub API Integration

**Endpoint:** `https://api.github.com/repos/{owner}/{repo}/releases/latest`

**Response Structure:**

```rust
#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}
```

**Request:**

```rust
fn fetch_latest_release() -> Result<Release, UpgradeError> {
    let url = "https://api.github.com/repos/shanewwarren/carve/releases/latest";
    let response = ureq::get(url)
        .set("User-Agent", "carve-upgrade")
        .call()
        .map_err(|e| UpgradeError::Http(e.to_string()))?;

    response.into_json::<Release>()
        .map_err(|e| UpgradeError::Json(e.to_string()))
}
```

---

## 5. Dependencies

New dependencies required:

```toml
[dependencies]
# HTTP client (minimal, no async runtime)
ureq = "2"

# Version comparison
semver = "1"

# Gzip decompression
flate2 = "1"

# Tar archive extraction
tar = "0.4"
```

---

## 6. Security Considerations

### Binary Verification

Currently, binaries are downloaded over HTTPS from GitHub. For additional security:
- GitHub's TLS ensures transport security
- Future: Add SHA256 checksum verification

### Executable Permissions

On Unix systems, the new binary is explicitly set to mode `0o755` before replacement.

### Atomic Replacement

The rename-based replacement ensures the binary is never in a partially-written state:
1. Write new binary to `.new` file
2. Rename current to `.old`
3. Rename `.new` to current
4. Delete `.old`

If any step fails, the original binary remains intact.

---

## 7. Implementation Phases

| Phase | Description | Dependencies | Complexity |
|-------|-------------|--------------|------------|
| 1 | Add new dependencies to Cargo.toml | None | Low |
| 2 | Create upgrade module structure | Phase 1 | Low |
| 3 | Implement version checking (`--check`) | Phase 2 | Medium |
| 4 | Implement binary download and extraction | Phase 3 | Medium |
| 5 | Implement atomic binary replacement | Phase 4 | Medium |
| 6 | Refactor CLI to subcommands | Phase 5 | Medium |
| 7 | Add error handling and user feedback | Phase 6 | Low |

---

## 8. Open Questions

- [ ] Should we verify checksums before installing?
- [ ] Should we support `carve upgrade --version v0.1.5` for specific versions?
- [ ] Should upgrade require confirmation prompt before replacing?
