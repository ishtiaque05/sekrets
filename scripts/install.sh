#!/bin/sh
set -eu

# Universal user-space installer for Sekrets (CLI + GUI) on Linux and macOS.
# Downloads release tarballs and verifies SHA-256 checksums without requiring sudo.

REPO="ishtiaque05/sekrets"
PREFIX="${PREFIX:-$HOME/.local}"
SEKRETS_VERSION="${SEKRETS_VERSION:-}"
INSTALL_CLI=1
INSTALL_GUI=1

usage() {
    cat <<EOF
Usage: $0 [OPTIONS]

Install Sekrets CLI and/or GUI from GitHub Releases into \$PREFIX/bin (no sudo).

Options:
  --no-gui           Install only the sekrets CLI binary
  --gui-only         Install only the sekrets-gui binary and desktop assets
  --version <ver>    Install a specific version (e.g. 0.3.1 or v0.3.1)
  --prefix <dir>     Installation prefix (default: \$HOME/.local)
  -h, --help         Show this help message

Environment variables:
  SEKRETS_VERSION    Same as --version (defaults to latest GitHub release)
  PREFIX             Same as --prefix (default: \$HOME/.local)
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --no-gui)
            INSTALL_GUI=0
            shift
            ;;
        --gui-only)
            INSTALL_CLI=0
            shift
            ;;
        --version)
            if [ $# -lt 2 ]; then
                echo "Error: --version requires an argument" >&2
                exit 1
            fi
            SEKRETS_VERSION="$2"
            shift 2
            ;;
        --version=*)
            SEKRETS_VERSION="${1#*=}"
            shift
            ;;
        --prefix)
            if [ $# -lt 2 ]; then
                echo "Error: --prefix requires an argument" >&2
                exit 1
            fi
            PREFIX="$2"
            shift 2
            ;;
        --prefix=*)
            PREFIX="${1#*=}"
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "Error: Unknown option '$1'" >&2
            usage >&2
            exit 1
            ;;
    esac
done

if [ "$INSTALL_CLI" = "0" ] && [ "$INSTALL_GUI" = "0" ]; then
    echo "Error: --no-gui and --gui-only cannot be used together" >&2
    exit 1
fi

RAW_OS=$(uname -s)
case "$RAW_OS" in
    Linux)
        OS="linux"
        ;;
    Darwin)
        OS="macos"
        ;;
    *)
        echo "Error: Unsupported OS '$RAW_OS' (expected Linux or Darwin)" >&2
        exit 1
        ;;
esac

RAW_ARCH=$(uname -m)
case "$RAW_ARCH" in
    x86_64|amd64)
        ARCH="x86_64"
        ;;
    aarch64|arm64)
        ARCH="aarch64"
        ;;
    *)
        echo "Error: Unsupported architecture '$RAW_ARCH' (expected x86_64 or aarch64)" >&2
        exit 1
        ;;
esac

fetch_url() {
    url="$1"
    dest="$2"
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$url" -o "$dest"
    elif command -v wget >/dev/null 2>&1; then
        wget -q -O "$dest" "$url"
    else
        echo "Error: curl or wget is required to download Sekrets" >&2
        exit 1
    fi
}

fetch_stdout() {
    url="$1"
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$url"
    elif command -v wget >/dev/null 2>&1; then
        wget -q -O - "$url"
    else
        echo "Error: curl or wget is required to download Sekrets" >&2
        exit 1
    fi
}

sha256_file() {
    target="$1"
    if [ "$OS" = "linux" ] && command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$target" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$target" | awk '{print $1}'
    elif command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$target" | awk '{print $1}'
    elif command -v openssl >/dev/null 2>&1; then
        openssl dgst -sha256 "$target" | awk '{print $NF}'
    else
        echo "Error: sha256sum or shasum is required for checksum verification" >&2
        exit 1
    fi
}

if [ -z "$SEKRETS_VERSION" ]; then
    API_URL="https://api.github.com/repos/${REPO}/releases/latest"
    echo "Fetching latest release metadata..."
    TAG=$(fetch_stdout "$API_URL" | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)
    if [ -z "$TAG" ]; then
        echo "Error: Failed to resolve latest release tag from GitHub API" >&2
        exit 1
    fi
else
    case "$SEKRETS_VERSION" in
        v*) TAG="$SEKRETS_VERSION" ;;
        *)  TAG="v$SEKRETS_VERSION" ;;
    esac
fi

TARBALL="sekrets-${OS}-${ARCH}.tar.gz"
BASE_URL="https://github.com/${REPO}/releases/download/${TAG}"

TMP_DIR=$(mktemp -d 2>/dev/null || mktemp -d -t sekrets-install)
trap 'rm -rf "$TMP_DIR"' EXIT INT TERM

echo "Downloading ${TARBALL} (${TAG})..."
fetch_url "${BASE_URL}/${TARBALL}" "${TMP_DIR}/${TARBALL}"
fetch_url "${BASE_URL}/SHA256SUMS.txt" "${TMP_DIR}/SHA256SUMS.txt"

EXPECTED_SHA=$(awk -v f="$TARBALL" '{
    name=$2
    sub(/^\.\//, "", name)
    sub(/^\*/, "", name)
    if (name == f) {
        print tolower($1)
        exit
    }
}' "${TMP_DIR}/SHA256SUMS.txt")

if [ -z "$EXPECTED_SHA" ]; then
    echo "Error: Checksum for ${TARBALL} not found in SHA256SUMS.txt" >&2
    exit 1
fi

ACTUAL_SHA=$(sha256_file "${TMP_DIR}/${TARBALL}" | tr '[:upper:]' '[:lower:]')
if [ "$EXPECTED_SHA" != "$ACTUAL_SHA" ]; then
    echo "Error: SHA-256 checksum mismatch for ${TARBALL}!" >&2
    echo "  Expected: $EXPECTED_SHA" >&2
    echo "  Actual:   $ACTUAL_SHA" >&2
    exit 1
fi

echo "Verified SHA-256 checksum: ${ACTUAL_SHA}"

EXTRACT_DIR="${TMP_DIR}/extract"
mkdir -p "$EXTRACT_DIR"
tar -xzf "${TMP_DIR}/${TARBALL}" -C "$EXTRACT_DIR"

BIN_DIR="${PREFIX}/bin"
mkdir -p "$BIN_DIR"

if [ "$INSTALL_CLI" = "1" ]; then
    CLI_BIN=$(find "$EXTRACT_DIR" -type f -name "sekrets" | head -n 1)
    if [ -z "$CLI_BIN" ]; then
        echo "Error: 'sekrets' binary not found inside ${TARBALL}" >&2
        exit 1
    fi
    cp "$CLI_BIN" "${BIN_DIR}/sekrets"
    chmod 755 "${BIN_DIR}/sekrets"
    echo "Installed sekrets -> ${BIN_DIR}/sekrets"
fi

if [ "$INSTALL_GUI" = "1" ]; then
    GUI_BIN=$(find "$EXTRACT_DIR" -type f -name "sekrets-gui" | head -n 1)
    if [ -n "$GUI_BIN" ]; then
        cp "$GUI_BIN" "${BIN_DIR}/sekrets-gui"
        chmod 755 "${BIN_DIR}/sekrets-gui"
        echo "Installed sekrets-gui -> ${BIN_DIR}/sekrets-gui"
    else
        echo "Note: 'sekrets-gui' binary was not found in ${TARBALL}" >&2
    fi

    if [ "$OS" = "linux" ]; then
        DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
        APP_DIR="${DATA_HOME}/applications"
        ICON_BASE="${DATA_HOME}/icons/hicolor"

        DESKTOP_FILE=$(find "$EXTRACT_DIR" -type f -name "sekrets-gui.desktop" | head -n 1)
        if [ -n "$DESKTOP_FILE" ]; then
            mkdir -p "$APP_DIR"
            cp "$DESKTOP_FILE" "${APP_DIR}/sekrets-gui.desktop"
            chmod 644 "${APP_DIR}/sekrets-gui.desktop"
            echo "Installed desktop entry -> ${APP_DIR}/sekrets-gui.desktop"
        fi

        ICON_SVG=$(find "$EXTRACT_DIR" -type f -name "sekrets.svg" | head -n 1)
        if [ -n "$ICON_SVG" ]; then
            mkdir -p "${ICON_BASE}/scalable/apps"
            cp "$ICON_SVG" "${ICON_BASE}/scalable/apps/sekrets-gui.svg"
            chmod 644 "${ICON_BASE}/scalable/apps/sekrets-gui.svg"
        fi

        for sz in 64 256 512; do
            ICON_PNG=$(find "$EXTRACT_DIR" -type f -name "sekrets-${sz}.png" | head -n 1)
            if [ -n "$ICON_PNG" ]; then
                mkdir -p "${ICON_BASE}/${sz}x${sz}/apps"
                cp "$ICON_PNG" "${ICON_BASE}/${sz}x${sz}/apps/sekrets-gui.png"
                chmod 644 "${ICON_BASE}/${sz}x${sz}/apps/sekrets-gui.png"
            fi
        done

        if command -v update-desktop-database >/dev/null 2>&1; then
            update-desktop-database -q "$APP_DIR" >/dev/null 2>&1 || true
        fi
        if command -v gtk-update-icon-cache >/dev/null 2>&1; then
            gtk-update-icon-cache -q -f -t "$ICON_BASE" >/dev/null 2>&1 || true
        fi
    elif [ "$OS" = "macos" ]; then
        APP_BUNDLE=$(find "$EXTRACT_DIR" -maxdepth 3 -type d -name "Sekrets.app" | head -n 1)
        if [ -n "$APP_BUNDLE" ]; then
            if [ -w "/Applications" ]; then
                DEST_APP="/Applications/Sekrets.app"
            else
                mkdir -p "$HOME/Applications"
                DEST_APP="$HOME/Applications/Sekrets.app"
            fi
            rm -rf "$DEST_APP"
            cp -R "$APP_BUNDLE" "$DEST_APP"
            echo "Installed Sekrets.app -> ${DEST_APP}"
        else
            echo "Tip: For a native macOS .app bundle in /Applications, download Sekrets-<ver>-universal.dmg from Releases or run: brew install --cask sekrets-gui"
        fi
    fi
fi

case ":${PATH:-}:" in
    *":${BIN_DIR}:"*)
        ;;
    *)
        echo ""
        echo "Note: ${BIN_DIR} is not currently in your PATH."
        echo "Add it to your shell profile:"
        echo "  export PATH=\"${BIN_DIR}:\$PATH\""
        ;;
esac

echo "Sekrets ${TAG} installation complete."
