# Installation Specification

**Status:** ✅ Complete
**Version:** 1.0
**Last Updated:** 2026-01-19

---

## 1. Overview

### Purpose

The installation specification defines how users obtain and install carve on their systems. It provides a simple curl-based install script that detects the user's platform and downloads the appropriate binary.

### Goals

- **One-line install** - Users can install with a single curl command
- **Platform detection** - Automatically select correct binary for OS and architecture
- **Sensible defaults** - Install to `~/.local/bin` with proper permissions
- **Clear guidance** - Warn users about PATH configuration if needed

### Non-Goals

- **Package managers** - No Homebrew, apt, or other package manager support
- **System-wide install** - Default to user-local installation
- **Windows support** - Unix-based systems only (macOS, Linux)

---

## 2. Architecture

### Component Structure

```
scripts/
└── install.sh            # Main install script

README.md                  # Updated with installation instructions
```

### Installation Flow

```
┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
│  curl | sh      │────▶│  Detect         │────▶│  Download       │
│                 │     │  Platform       │     │  Tarball        │
└─────────────────┘     └─────────────────┘     └─────────────────┘
                                                        │
                                                        ▼
┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
│  PATH Warning   │◀────│  Set Executable │◀────│  Extract to     │
│  (if needed)    │     │  Permissions    │     │  ~/.local/bin   │
└─────────────────┘     └─────────────────┘     └─────────────────┘
```

---

## 3. Installation Methods

### 3.1 Recommended: Curl Install Script

**Command:**
```bash
curl -fsSL https://raw.githubusercontent.com/shanewwarren/carve/main/install.sh | sh
```

**What it does:**
1. Detects OS (macOS or Linux)
2. Detects architecture (x86_64 or arm64)
3. Downloads appropriate tarball from latest GitHub release
4. Extracts binary to `~/.local/bin/carve`
5. Sets executable permissions
6. Warns if `~/.local/bin` is not in PATH

### 3.2 Alternative: Cargo Install

**Command:**
```bash
cargo install --git https://github.com/shanewwarren/carve.git
```

**Requirements:**
- Rust toolchain installed
- Longer install time (compiles from source)

### 3.3 Alternative: Manual Download

**Steps:**
1. Visit [GitHub Releases](https://github.com/shanewwarren/carve/releases)
2. Download tarball for your platform
3. Extract: `tar -xzf carve-*.tar.gz`
4. Move to PATH: `mv carve ~/.local/bin/` or `/usr/local/bin/`
5. Set permissions: `chmod +x ~/.local/bin/carve`

---

## 4. Install Script Implementation

### 4.1 Platform Detection

```bash
detect_platform() {
    local os arch

    # Detect OS
    case "$(uname -s)" in
        Darwin) os="apple-darwin" ;;
        Linux)  os="unknown-linux-gnu" ;;
        *)
            echo "Error: Unsupported operating system: $(uname -s)"
            exit 1
            ;;
    esac

    # Detect architecture
    case "$(uname -m)" in
        x86_64|amd64)   arch="x86_64" ;;
        arm64|aarch64)  arch="aarch64" ;;
        *)
            echo "Error: Unsupported architecture: $(uname -m)"
            exit 1
            ;;
    esac

    echo "${arch}-${os}"
}
```

### 4.2 Version Fetching

```bash
get_latest_version() {
    curl -fsSL "https://api.github.com/repos/shanewwarren/carve/releases/latest" \
        | grep '"tag_name"' \
        | sed -E 's/.*"tag_name": *"([^"]+)".*/\1/'
}
```

### 4.3 Download and Install

```bash
install_carve() {
    local platform version url install_dir

    platform=$(detect_platform)
    version=$(get_latest_version)
    url="https://github.com/shanewwarren/carve/releases/download/${version}/carve-${version}-${platform}.tar.gz"
    install_dir="${HOME}/.local/bin"

    echo "Detected platform: ${platform}"
    echo "Latest version: ${version}"
    echo "Installing to: ${install_dir}"
    echo ""

    # Create install directory
    mkdir -p "${install_dir}"

    # Download and extract
    echo "Downloading carve-${version}-${platform}.tar.gz..."
    curl -fsSL "${url}" | tar -xzf - -C "${install_dir}"

    # Set executable permission
    chmod +x "${install_dir}/carve"

    echo ""
    echo "Successfully installed carve ${version} to ${install_dir}/carve"

    # Check if install_dir is in PATH
    check_path "${install_dir}"
}
```

### 4.4 PATH Check

```bash
check_path() {
    local install_dir="$1"

    if [[ ":$PATH:" != *":${install_dir}:"* ]]; then
        echo ""
        echo "WARNING: ${install_dir} is not in your PATH."
        echo ""
        echo "Add it to your shell configuration:"
        echo ""

        # Detect shell and suggest appropriate config file
        case "$SHELL" in
            */zsh)
                echo "  echo 'export PATH=\"\$HOME/.local/bin:\$PATH\"' >> ~/.zshrc"
                echo "  source ~/.zshrc"
                ;;
            */bash)
                echo "  echo 'export PATH=\"\$HOME/.local/bin:\$PATH\"' >> ~/.bashrc"
                echo "  source ~/.bashrc"
                ;;
            *)
                echo "  export PATH=\"\$HOME/.local/bin:\$PATH\""
                ;;
        esac
        echo ""
    fi
}
```

### 4.5 Complete Script

```bash
#!/bin/sh
set -e

REPO="shanewwarren/carve"
INSTALL_DIR="${HOME}/.local/bin"

main() {
    echo "Installing carve..."
    echo ""

    # Detect platform
    OS=$(uname -s)
    ARCH=$(uname -m)

    case "$OS" in
        Darwin) TARGET_OS="apple-darwin" ;;
        Linux)  TARGET_OS="unknown-linux-gnu" ;;
        *)
            echo "Error: Unsupported OS: $OS"
            exit 1
            ;;
    esac

    case "$ARCH" in
        x86_64|amd64)  TARGET_ARCH="x86_64" ;;
        arm64|aarch64) TARGET_ARCH="aarch64" ;;
        *)
            echo "Error: Unsupported architecture: $ARCH"
            exit 1
            ;;
    esac

    TARGET="${TARGET_ARCH}-${TARGET_OS}"
    echo "Detected platform: ${TARGET}"

    # Get latest version
    VERSION=$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | grep '"tag_name"' | sed -E 's/.*"([^"]+)".*/\1/')
    echo "Latest version: ${VERSION}"

    # Download URL
    URL="https://github.com/${REPO}/releases/download/${VERSION}/carve-${VERSION}-${TARGET}.tar.gz"

    # Create install directory
    mkdir -p "${INSTALL_DIR}"

    # Download and extract
    echo "Downloading..."
    curl -fsSL "${URL}" | tar -xzf - -C "${INSTALL_DIR}"

    # Set permissions
    chmod +x "${INSTALL_DIR}/carve"

    echo ""
    echo "Successfully installed carve ${VERSION} to ${INSTALL_DIR}/carve"

    # Check PATH
    case ":$PATH:" in
        *":${INSTALL_DIR}:"*) ;;
        *)
            echo ""
            echo "NOTE: Add ${INSTALL_DIR} to your PATH:"
            echo ""
            echo "  export PATH=\"\$HOME/.local/bin:\$PATH\""
            echo ""
            ;;
    esac

    echo "Run 'carve --help' to get started."
}

main
```

---

## 5. README Updates

Add installation section to project README:

```markdown
## Installation

### Quick Install (Recommended)

```bash
curl -fsSL https://raw.githubusercontent.com/shanewwarren/carve/main/install.sh | sh
```

### Using Cargo

```bash
cargo install --git https://github.com/shanewwarren/carve.git
```

### Manual Download

Download the latest release for your platform from
[GitHub Releases](https://github.com/shanewwarren/carve/releases).

### Updating

To update to the latest version:

```bash
carve upgrade
```

Or check for updates without installing:

```bash
carve upgrade --check
```
```

---

## 6. Supported Platforms

| Platform | Architecture | Target Triple | Status |
|----------|--------------|---------------|--------|
| macOS | Intel | x86_64-apple-darwin | Supported |
| macOS | Apple Silicon | aarch64-apple-darwin | Supported |
| Linux | x86_64 | x86_64-unknown-linux-gnu | Supported |
| Linux | ARM64 | aarch64-unknown-linux-gnu | Not supported |
| Windows | Any | - | Not supported |

---

## 7. Implementation Phases

| Phase | Description | Dependencies | Complexity |
|-------|-------------|--------------|------------|
| 1 | Create install.sh script | release-workflow.md | Low |
| 2 | Test on macOS Intel | Phase 1 | Low |
| 3 | Test on macOS ARM | Phase 1 | Low |
| 4 | Test on Linux x86_64 | Phase 1 | Low |
| 5 | Update README with installation docs | Phase 1 | Low |
| 6 | Host script in repository | Phase 1 | Low |

---

## 8. Open Questions

- [ ] Should we support a custom install directory via environment variable?
- [ ] Should we add uninstall instructions or script?
- [ ] Should we verify checksums during installation?
