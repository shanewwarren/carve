# Release Workflow Specification

**Status:** ✅ Complete
**Version:** 1.0
**Last Updated:** 2026-01-19

---

## 1. Overview

### Purpose

The release workflow automates building and publishing carve binaries for multiple platforms. When a version tag is pushed, GitHub Actions builds platform-specific binaries, packages them as tarballs, and publishes them to GitHub Releases.

### Goals

- **Multi-architecture support** - Build for macOS (Intel + Apple Silicon) and Linux x86_64
- **Automated releases** - Tag-triggered workflow with no manual intervention
- **Consistent artifacts** - Predictable naming and packaging for downstream tools

### Non-Goals

- **Windows support** - Not supported at this time
- **Homebrew tap** - Users install via curl script or cargo
- **Continuous deployment** - Only release builds, not nightly/dev builds

---

## 2. Architecture

### Component Structure

```
.github/
└── workflows/
    └── release.yml       # Release workflow definition

scripts/
└── install.sh            # User-facing install script (see installation.md)
```

### Workflow Diagram

```
┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
│   Push v* tag   │────▶│   Build Matrix  │────▶│ GitHub Release  │
└─────────────────┘     └─────────────────┘     └─────────────────┘
                               │
                    ┌──────────┼──────────┐
                    ▼          ▼          ▼
              ┌─────────┐ ┌─────────┐ ┌─────────┐
              │ macOS   │ │ macOS   │ │ Linux   │
              │ x86_64  │ │ ARM64   │ │ x86_64  │
              └─────────┘ └─────────┘ └─────────┘
```

### Data Flow

1. Developer pushes tag matching `v*` pattern (e.g., `v0.2.0`)
2. GitHub Actions triggers release workflow
3. Build job runs in parallel for each target platform
4. Each build produces a tarball artifact
5. Release job aggregates artifacts and creates GitHub Release

---

## 3. Core Types

### 3.1 Build Matrix

The workflow builds for three targets:

| Target Triple | OS | Architecture | Runner |
|--------------|-----|--------------|--------|
| `x86_64-apple-darwin` | macOS | Intel x86_64 | `macos-latest` |
| `aarch64-apple-darwin` | macOS | Apple Silicon | `macos-latest` |
| `x86_64-unknown-linux-gnu` | Linux | x86_64 | `ubuntu-latest` |

### 3.2 Artifact Naming

Pattern: `carve-{version}-{target}.tar.gz`

Examples:
- `carve-v0.2.0-x86_64-apple-darwin.tar.gz`
- `carve-v0.2.0-aarch64-apple-darwin.tar.gz`
- `carve-v0.2.0-x86_64-unknown-linux-gnu.tar.gz`

---

## 4. Behaviors

### 4.1 Build Job

**Purpose:** Compile carve for a specific target platform.

**Steps:**

1. Checkout repository
2. Install Rust toolchain with target
3. Install platform-specific dependencies (Linux only)
4. Build release binary: `cargo build --release --target $TARGET`
5. Package binary: `tar -czvf carve-{version}-{target}.tar.gz -C target/{target}/release carve`
6. Upload artifact for release job

**Linux Dependencies:**

```yaml
- name: Install Linux dependencies
  if: matrix.os == 'ubuntu-latest'
  run: sudo apt-get update && sudo apt-get install -y musl-tools
```

### 4.2 Release Job

**Purpose:** Create GitHub Release with all platform artifacts.

**Dependencies:** Runs after all build jobs complete.

**Steps:**

1. Download all build artifacts
2. Create GitHub Release using `softprops/action-gh-release@v2`
3. Upload all tarballs to release
4. Generate release notes automatically

---

## 5. Configuration

### Workflow File: `.github/workflows/release.yml`

```yaml
name: Release

on:
  push:
    tags:
      - 'v*'

env:
  CARGO_TERM_COLOR: always

jobs:
  build:
    name: Build ${{ matrix.target }}
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        include:
          - target: x86_64-apple-darwin
            os: macos-latest
          - target: aarch64-apple-darwin
            os: macos-latest
          - target: x86_64-unknown-linux-gnu
            os: ubuntu-latest

    steps:
      - uses: actions/checkout@v4

      - name: Install Rust toolchain
        uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{ matrix.target }}

      - name: Install Linux dependencies
        if: matrix.os == 'ubuntu-latest'
        run: sudo apt-get update && sudo apt-get install -y musl-tools

      - name: Build
        run: cargo build --release --target ${{ matrix.target }}

      - name: Package
        run: |
          cd target/${{ matrix.target }}/release
          tar -czvf ../../../carve-${{ github.ref_name }}-${{ matrix.target }}.tar.gz carve

      - name: Upload artifact
        uses: actions/upload-artifact@v4
        with:
          name: carve-${{ matrix.target }}
          path: carve-${{ github.ref_name }}-${{ matrix.target }}.tar.gz

  release:
    name: Create Release
    needs: build
    runs-on: ubuntu-latest
    permissions:
      contents: write

    steps:
      - name: Download artifacts
        uses: actions/download-artifact@v4
        with:
          path: artifacts
          merge-multiple: true

      - name: Create Release
        uses: softprops/action-gh-release@v2
        with:
          files: artifacts/*
          generate_release_notes: true
```

---

## 6. Implementation Phases

| Phase | Description | Dependencies | Complexity |
|-------|-------------|--------------|------------|
| 1 | Create workflow file with single target | None | Low |
| 2 | Add build matrix for all targets | Phase 1 | Low |
| 3 | Add release job with artifact aggregation | Phase 2 | Low |
| 4 | Test end-to-end with test tag | Phase 3 | Low |

---

## 7. Open Questions

- [ ] Should we add checksums (SHA256) for each artifact?
- [ ] Should we sign releases with GPG?
- [ ] Should we add a CHANGELOG.md and include it in releases?
