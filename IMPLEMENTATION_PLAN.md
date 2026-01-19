# Implementation Plan

**Generated:** 2026-01-18
**Updated:** 2026-01-19 (Added Distribution & Updates specs analysis)
**Based on:** specs/*.md (9 specifications total)
**Status:** Core Features 100% Complete | Distribution Features Not Started

## Executive Summary

The Carve project has **two distinct feature sets**:

1. **Core Features** (6 specs) - **100% Complete** with 206+ tests passing
2. **Distribution & Updates** (3 specs) - **Not Started**

The core audio/video splitting functionality is fully implemented. The distribution features (GitHub Actions release workflow, self-update command, and installation script) are planned but not yet implemented.

---

## Gap Analysis Summary

### Core Features (Complete)

| Component | Spec Status | Implementation Status | Gaps |
|-----------|-------------|----------------------|------|
| CLI Interface | Complete | ✅ Complete | None |
| Video Ingestion | Complete | ✅ Complete | None |
| Silence Detection | Complete | ✅ Complete | None |
| Chunk Planning | Complete | ✅ Complete | None |
| Audio Extraction | Complete | ✅ Complete | None |
| Output Management | Complete | ✅ Complete | None |

### Distribution & Updates (Not Started)

| Component | Spec Status | Implementation Status | Gaps |
|-----------|-------------|----------------------|------|
| Release Workflow | Planned | ❌ Not Started | Full implementation needed |
| Self-Update | Planned | ❌ Not Started | Full implementation needed |
| Installation | Planned | ❌ Not Started | Full implementation needed |

**Specifications Analyzed:** 9 total
- 6 Core Feature specs - All fully implemented
- 3 Distribution specs - None implemented

**Total Gaps Identified:** 3 major feature sets (Release Workflow, Self-Update, Installation)

---

## Priority 1-10: Core Features COMPLETE ✅

All core implementation tasks from the original plan have been completed:

- ✅ **Priority 1:** Project Foundation (Cargo.toml, directory structure, error types)
- ✅ **Priority 2:** CLI and Configuration (AudioFormat, Args, Config validation)
- ✅ **Priority 3:** Video Ingestion (ffprobe subprocess, MediaInfo parsing)
- ✅ **Priority 4:** Silence Detection (SilenceInterval, SilenceDetector)
- ✅ **Priority 5:** Chunk Planning (Chunk, ChunkPlan, greedy algorithm)
- ✅ **Priority 6:** Audio Extraction (ffmpeg extraction, size validation)
- ✅ **Priority 7:** Output Management (OutputManager, Manifest generation)
- ✅ **Priority 8:** Integration (main pipeline, progress reporting, verbose mode)
- ✅ **Priority 9:** Polish and Edge Cases (validation, error handling, test fixes)
- ✅ **Priority 10.1:** `--overwrite` flag implemented

---

## Priority 11: Release Workflow

**Spec:** specs/release-workflow.md
**Status:** NOT STARTED
**Purpose:** GitHub Actions workflow for automated multi-architecture releases

### 11.1 Create basic release workflow file
- **Refs:** specs/release-workflow.md Section 5
- **Dependencies:** None
- **Complexity:** Low
- **Description:** Create `.github/workflows/release.yml` with single target
  - Trigger on `v*` tags
  - Build for one target (e.g., x86_64-unknown-linux-gnu)
  - Package as tarball

### 11.2 Add build matrix for all targets
- **Refs:** specs/release-workflow.md Section 3.1
- **Dependencies:** 11.1
- **Complexity:** Low
- **Description:** Expand workflow to build for all three targets:
  - `x86_64-apple-darwin` (macOS Intel)
  - `aarch64-apple-darwin` (macOS Apple Silicon)
  - `x86_64-unknown-linux-gnu` (Linux)

### 11.3 Add release job with artifact aggregation
- **Refs:** specs/release-workflow.md Section 4.2
- **Dependencies:** 11.2
- **Complexity:** Low
- **Description:** Add release job that:
  - Downloads all build artifacts
  - Creates GitHub Release using `softprops/action-gh-release@v2`
  - Uploads all tarballs to release
  - Auto-generates release notes

### 11.4 Test release workflow end-to-end
- **Refs:** specs/release-workflow.md Section 6
- **Dependencies:** 11.3
- **Complexity:** Low
- **Description:** Create test release tag to verify workflow:
  - Push a test tag (e.g., `v0.1.0-test`)
  - Verify all three binaries build successfully
  - Verify release is created with correct artifacts
  - Delete test release after verification

---

## Priority 12: Self-Update Feature

**Spec:** specs/self-update.md
**Status:** NOT STARTED
**Purpose:** CLI command to check for and install newer versions

### 12.1 Add upgrade dependencies to Cargo.toml
- **Refs:** specs/self-update.md Section 5
- **Dependencies:** 11 (Release Workflow - need releases to test against)
- **Complexity:** Low
- **Description:** Add dependencies:
  ```toml
  ureq = "2"        # HTTP client
  semver = "1"      # Version comparison
  flate2 = "1"      # Gzip decompression
  tar = "0.4"       # Tar extraction
  ```

### 12.2 Create upgrade module structure
- **Refs:** specs/self-update.md Section 2
- **Dependencies:** 12.1
- **Complexity:** Low
- **Description:** Create module files:
  - `src/upgrade/mod.rs` - Module exports
  - `src/upgrade/version.rs` - Version checking logic
  - `src/upgrade/update.rs` - Binary download and replacement
  - Update `src/error.rs` with UpgradeError variants

### 12.3 Implement version checking (`--check`)
- **Refs:** specs/self-update.md Section 4.1, 4.3
- **Dependencies:** 12.2
- **Complexity:** Medium
- **Description:** Implement `check_for_update()`:
  - Fetch latest release from GitHub API
  - Parse release metadata (tag_name, assets)
  - Compare versions using semver
  - Return UpgradeInfo struct
  - Display comparison output

### 12.4 Implement binary download and extraction
- **Refs:** specs/self-update.md Section 4.2
- **Dependencies:** 12.3
- **Complexity:** Medium
- **Description:** Implement download/extraction:
  - Platform detection (`get_platform_target()`)
  - Find matching artifact URL in release
  - Download tarball via HTTPS
  - Decompress gzip with flate2
  - Extract binary from tar archive

### 12.5 Implement atomic binary replacement
- **Refs:** specs/self-update.md Section 4.2, 6
- **Dependencies:** 12.4
- **Complexity:** Medium
- **Description:** Implement `replace_binary()`:
  - Get current executable path
  - Write new binary to `.new` file
  - Set executable permissions (0o755 on Unix)
  - Atomic rename: current → .old, .new → current
  - Clean up .old file

### 12.6 Refactor CLI to subcommands
- **Refs:** specs/self-update.md Section 3.3
- **Dependencies:** 12.5
- **Complexity:** Medium
- **Description:** Restructure CLI:
  - Create `Command` enum with `Split` and `Upgrade` variants
  - `SplitArgs` contains existing args (input, output, format, etc.)
  - `UpgradeArgs` contains `--check` flag
  - Maintain backward compatibility: `carve video.mp4` still works
  - Wire up upgrade command to module

### 12.7 Add error handling and user feedback
- **Refs:** specs/self-update.md Section 4
- **Dependencies:** 12.6
- **Complexity:** Low
- **Description:** Polish user experience:
  - Progress messages ("Downloading...", "Extracting...", "Installing...")
  - Success message with new version
  - Error messages for all failure cases
  - Handle edge case: already at latest version

---

## Priority 13: Installation Script

**Spec:** specs/installation.md
**Status:** NOT STARTED
**Purpose:** One-line install script for end users

### 13.1 Create install.sh script
- **Refs:** specs/installation.md Section 4.5
- **Dependencies:** 11 (Release Workflow - need releases to download)
- **Complexity:** Low
- **Description:** Create `scripts/install.sh` with:
  - Platform detection (macOS/Linux, x86_64/arm64)
  - Latest version fetching from GitHub API
  - Download and extraction to `~/.local/bin`
  - Executable permission setting
  - PATH check with shell-specific suggestions

### 13.2 Test install script on macOS Intel
- **Refs:** specs/installation.md Section 7
- **Dependencies:** 13.1, 11.4 (need actual release)
- **Complexity:** Low
- **Description:** Verify script works on macOS Intel:
  - Correct platform detection
  - Successful download and extraction
  - Binary runs correctly

### 13.3 Test install script on macOS ARM
- **Refs:** specs/installation.md Section 7
- **Dependencies:** 13.1, 11.4
- **Complexity:** Low
- **Description:** Verify script works on macOS Apple Silicon

### 13.4 Test install script on Linux x86_64
- **Refs:** specs/installation.md Section 7
- **Dependencies:** 13.1, 11.4
- **Complexity:** Low
- **Description:** Verify script works on Linux x86_64

### 13.5 Create README.md with installation docs
- **Refs:** specs/installation.md Section 5
- **Dependencies:** 13.1
- **Complexity:** Low
- **Description:** Create project README with:
  - Quick Install section (curl command)
  - Cargo Install alternative
  - Manual Download instructions
  - Updating section (carve upgrade)
  - Usage examples
  - Requirements (ffmpeg dependency)

---

## Priority 14: Optional Core Enhancements

These are features from the original specs' "Open Questions" sections. They are not required but would improve the tool.

### 14.1 Add `--dry-run` flag
- **Status:** NOT STARTED (optional)
- **Refs:** specs/cli-interface.md (Open Questions)
- **Dependencies:** None
- **Complexity:** Low
- **Description:** Preview chunks without creating files:
  - Add `--dry-run` flag to CLI
  - Run pipeline through planning phase
  - Print chunk plan without extracting
  - Skip output directory creation

### 14.2 Integration tests with real media files
- **Status:** NOT STARTED (optional)
- **Refs:** All specs
- **Dependencies:** None
- **Complexity:** Medium
- **Description:** Create end-to-end tests:
  - Generate small test audio/video files
  - Test full pipeline from CLI to manifest
  - Verify actual chunk sizes and durations
  - Could use test fixtures in `tests/` directory

---

## Implementation Order Summary

### Phase 1: Release Automation (Priority 11)
- [x] Task 11.1: Create basic release workflow file
- [x] Task 11.2: Add build matrix for all targets
- [x] Task 11.3: Add release job with artifact aggregation
- [ ] Task 11.4: Test release workflow end-to-end

### Phase 2: Self-Update (Priority 12)
- [x] Task 12.1: Add upgrade dependencies to Cargo.toml
- [x] Task 12.2: Create upgrade module structure
- [x] Task 12.3: Implement version checking (`--check`)
- [x] Task 12.4: Implement binary download and extraction
- [x] Task 12.5: Implement atomic binary replacement
- [ ] Task 12.6: Refactor CLI to subcommands
- [ ] Task 12.7: Add error handling and user feedback

### Phase 3: Installation (Priority 13)
- [ ] Task 13.1: Create install.sh script
- [ ] Task 13.2: Test install script on macOS Intel
- [ ] Task 13.3: Test install script on macOS ARM
- [ ] Task 13.4: Test install script on Linux x86_64
- [ ] Task 13.5: Create README.md with installation docs

### Phase 4: Optional Enhancements (Priority 14)
- [ ] Task 14.1: `--dry-run` flag (optional)
- [ ] Task 14.2: Integration tests (optional)

**Total Remaining Tasks:** 13 (excluding optional enhancements)

---

## Spec Feature Coverage

### Core Features (All Complete)

#### cli-interface.md ✅
| Feature | Status |
|---------|--------|
| Input file argument | ✅ Implemented |
| Output directory option | ✅ Implemented |
| Max size option | ✅ Implemented |
| Format option | ✅ Implemented |
| Bitrate option | ✅ Implemented |
| Silence threshold option | ✅ Implemented |
| Silence duration option | ✅ Implemented |
| No-silence-detection flag | ✅ Implemented |
| Verbose flag | ✅ Implemented |
| Validation (1-500 MB, -60 to 0 dB, 0.1-5.0s) | ✅ Implemented |
| Default output directory from input name | ✅ Implemented |

#### video-ingestion.md ✅
| Feature | Status |
|---------|--------|
| ffprobe subprocess execution | ✅ Implemented |
| MediaInfo struct | ✅ Implemented |
| Duration extraction | ✅ Implemented |
| Audio codec extraction | ✅ Implemented |
| Sample rate extraction | ✅ Implemented |
| Channels extraction | ✅ Implemented |
| Bitrate extraction | ✅ Implemented |
| No audio stream validation | ✅ Implemented |
| Duration > 0 validation | ✅ Implemented |
| Duration estimation for size | ✅ Implemented |

#### silence-detection.md ✅
| Feature | Status |
|---------|--------|
| SilenceInterval struct | ✅ Implemented |
| duration() method | ✅ Implemented |
| midpoint() method | ✅ Implemented |
| contains() method | ✅ Implemented |
| ffmpeg silencedetect filter | ✅ Implemented |
| Parse silence_start/silence_end | ✅ Implemented |
| Handle no silence found | ✅ Implemented |
| Handle silence at start/end | ✅ Implemented |
| Configurable threshold/duration | ✅ Implemented |

#### chunk-planning.md ✅
| Feature | Status |
|---------|--------|
| Chunk struct | ✅ Implemented |
| ChunkPlan struct | ✅ Implemented |
| Greedy algorithm | ✅ Implemented |
| Silence-aware splitting | ✅ Implemented |
| Tolerance window search | ✅ Implemented |
| 15% safety margin | ✅ Implemented |
| Fixed-interval fallback | ✅ Implemented |
| Track silence vs forced splits | ✅ Implemented |
| Merge tiny final chunks (<1s) | ✅ Implemented |

#### audio-extraction.md ✅
| Feature | Status |
|---------|--------|
| ffmpeg command builder | ✅ Implemented |
| All 6 formats (mp3, m4a, wav, flac, ogg, webm) | ✅ Implemented |
| Correct codecs per format | ✅ Implemented |
| Fast seeking (-ss before -i) | ✅ Implemented |
| Disable video (-vn) | ✅ Implemented |
| Extract single chunk | ✅ Implemented |
| Extract all chunks | ✅ Implemented |
| Size validation with warnings | ✅ Implemented |
| Progress reporting | ✅ Implemented |

#### output-management.md ✅
| Feature | Status |
|---------|--------|
| OutputManager struct | ✅ Implemented |
| prepare() method | ✅ Implemented |
| chunk_path() method | ✅ Implemented |
| manifest_path() method | ✅ Implemented |
| Manifest struct | ✅ Implemented |
| ManifestInput struct | ✅ Implemented |
| ManifestConfig struct | ✅ Implemented |
| ManifestChunk struct (with split_type) | ✅ Implemented |
| ManifestSummary struct | ✅ Implemented |
| JSON serialization | ✅ Implemented |
| Filename pattern chunk_{idx:03}.{ext} | ✅ Implemented |
| Overwrite support | ✅ Implemented |

### Distribution Features (Not Implemented)

#### release-workflow.md ❌
| Feature | Status |
|---------|--------|
| .github/workflows/release.yml | ❌ Not Implemented |
| Build matrix (3 targets) | ❌ Not Implemented |
| Artifact packaging (tar.gz) | ❌ Not Implemented |
| GitHub Release creation | ❌ Not Implemented |
| Auto-generated release notes | ❌ Not Implemented |

#### self-update.md 🟡 (Partial)
| Feature | Status |
|---------|--------|
| `carve upgrade` command | ❌ Not Wired (CLI refactor needed) |
| `carve upgrade --check` flag | ❌ Not Wired (CLI refactor needed) |
| GitHub API integration | ✅ Implemented |
| Platform detection | ✅ Implemented |
| Binary download/extraction | ✅ Implemented |
| Atomic binary replacement | ✅ Implemented |
| CLI subcommand structure | ❌ Not Implemented |
| UpgradeError types | ✅ Implemented |

#### installation.md ❌
| Feature | Status |
|---------|--------|
| scripts/install.sh | ❌ Not Implemented |
| Platform detection | ❌ Not Implemented |
| Latest version fetching | ❌ Not Implemented |
| Download and extraction | ❌ Not Implemented |
| PATH check | ❌ Not Implemented |
| README.md with install docs | ❌ Not Implemented |

---

## Test Coverage Summary

| Module | Test Count | Status |
|--------|------------|--------|
| cli.rs | 6 tests | ✅ All passing |
| config.rs | 18 tests | ✅ All passing |
| error.rs | - | (no tests, type definitions only) |
| ingestion/mod.rs | 14 tests | ✅ All passing |
| silence/mod.rs | 30 tests | ✅ All passing |
| planning/mod.rs | 58 tests | ✅ All passing |
| extraction/mod.rs | 50 tests | ✅ All passing |
| output/mod.rs | 44 tests | ✅ All passing |
| main.rs | - | (integration via other modules) |
| upgrade/ | 14 tests | ✅ All passing |
| **Total** | **225 tests** | **All passing** |

---

## Notes

### Architecture Decisions
- The project uses subprocess calls to ffmpeg/ffprobe for maximum portability
- All error handling uses thiserror with the CarveError enum
- The manifest format is versioned ("1.0") for future compatibility
- The 15% safety margin prevents chunks from exceeding Whisper API limits

### Distribution Implementation Notes
- Release workflow should be implemented first (Priority 11) as it provides:
  - Build artifacts needed to test install script
  - GitHub releases needed for self-update to check
- Self-update depends on having actual releases to test against
- Install script depends on having releases available to download
- The CLI refactoring for subcommands (Task 12.6) is the most complex change
  - Must maintain backward compatibility (`carve video.mp4` without `split`)
  - Will touch cli.rs and main.rs significantly

### Dependencies to Add
For self-update feature (Priority 12):
```toml
ureq = "2"        # HTTP client (no async runtime)
semver = "1"      # Version comparison
flate2 = "1"      # Gzip decompression
tar = "0.4"       # Tar archive extraction
```

---

## Conclusion

The Carve project is **100% feature-complete for core functionality**. All 6 core specifications (CLI, video ingestion, silence detection, chunk planning, audio extraction, output management) have been fully implemented with comprehensive test coverage (206+ tests, all passing).

**Remaining work** focuses on **distribution and updates** (3 new specs):
1. **Release Workflow** - GitHub Actions for multi-architecture releases
2. **Self-Update** - `carve upgrade` command
3. **Installation** - curl-based install script and README

**Estimated Implementation Scope:**
- 16 tasks across 3 priorities
- 1 new GitHub workflow file
- 1 new Rust module (upgrade/)
- 1 new shell script (install.sh)
- 1 new README.md file
- CLI restructuring for subcommands
- 4 new dependencies
