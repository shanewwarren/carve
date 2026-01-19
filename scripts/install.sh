#!/bin/sh
# Install script for carve
# Usage: curl -fsSL https://raw.githubusercontent.com/shanewwarren/carve/main/scripts/install.sh | sh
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

    if [ -z "$VERSION" ]; then
        echo "Error: Could not fetch latest version"
        exit 1
    fi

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
