#!/bin/sh
set -eu

# Builds an AppImage for sekrets-gui using assets/linux/sekrets-gui.desktop and
# assets/icons/sekrets-256.png (no ImageMagick dependency).
# Requires appimagetool on PATH unless --no-pack or DRY_RUN=1 is set.

SCRIPT_DIR=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
ROOT_DIR=$(CDPATH='' cd -- "$SCRIPT_DIR/.." && pwd)

APP_NAME="sekrets-gui"
VERSION=""
BINARY_PATH=""
NO_PACK=0

usage() {
    cat <<EOF
Usage: $0 [OPTIONS] [VERSION]

Options:
  --version <ver>   Package version (defaults to crates/sekrets-gui/Cargo.toml)
  --binary <path>   Use an existing release binary instead of running cargo build
  --no-pack         Assemble the AppDir without invoking appimagetool
  -h, --help        Show this help message

Environment:
  DRY_RUN=1         Same as --no-pack (skips invoking appimagetool)
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --no-pack)
            NO_PACK=1
            shift
            ;;
        --binary)
            if [ $# -lt 2 ]; then
                echo "Error: --binary requires a path argument" >&2
                exit 1
            fi
            BINARY_PATH="$2"
            shift 2
            ;;
        --binary=*)
            BINARY_PATH="${1#*=}"
            shift
            ;;
        --version)
            if [ $# -lt 2 ]; then
                echo "Error: --version requires a version argument" >&2
                exit 1
            fi
            VERSION="$2"
            shift 2
            ;;
        --version=*)
            VERSION="${1#*=}"
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        -*)
            echo "Error: Unknown option '$1'" >&2
            usage >&2
            exit 1
            ;;
        *)
            if [ -z "$VERSION" ]; then
                VERSION="$1"
            else
                echo "Error: Unexpected positional argument '$1'" >&2
                exit 1
            fi
            shift
            ;;
    esac
done

if [ -z "$VERSION" ]; then
    CARGO_TOML="$ROOT_DIR/crates/sekrets-gui/Cargo.toml"
    if [ ! -f "$CARGO_TOML" ]; then
        echo "Error: Cannot find $CARGO_TOML" >&2
        exit 1
    fi
    VERSION=$(awk -F'"' '/^version[[:space:]]*=/{print $2; exit}' "$CARGO_TOML")
fi

if [ -z "$VERSION" ]; then
    echo "Error: Unable to determine version from crates/sekrets-gui/Cargo.toml" >&2
    exit 1
fi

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

DESKTOP_SRC="$ROOT_DIR/assets/linux/sekrets-gui.desktop"
ICON_256_SRC="$ROOT_DIR/assets/icons/sekrets-256.png"
ICON_SVG_SRC="$ROOT_DIR/assets/icons/sekrets.svg"

if [ ! -f "$DESKTOP_SRC" ]; then
    echo "Error: Missing desktop entry at $DESKTOP_SRC" >&2
    exit 1
fi

if [ ! -f "$ICON_256_SRC" ]; then
    echo "Error: Missing icon at $ICON_256_SRC" >&2
    exit 1
fi

if [ -z "$BINARY_PATH" ]; then
    cargo build --release -p sekrets-gui --manifest-path "$ROOT_DIR/Cargo.toml"
    BINARY_PATH="$ROOT_DIR/target/release/${APP_NAME}"
elif [ ! -f "$BINARY_PATH" ]; then
    echo "Error: Binary not found at $BINARY_PATH" >&2
    exit 1
fi

APPIMAGE_DIR="$ROOT_DIR/target/appimage"
APPDIR="$APPIMAGE_DIR/${APP_NAME}.AppDir"
OUT_APPIMAGE="${APP_NAME}-${VERSION}-${ARCH}.AppImage"

rm -rf "$APPDIR"
mkdir -p \
    "$APPDIR/usr/bin" \
    "$APPDIR/usr/share/applications" \
    "$APPDIR/usr/share/icons/hicolor/256x256/apps" \
    "$APPDIR/usr/share/icons/hicolor/scalable/apps"

cp "$BINARY_PATH" "$APPDIR/usr/bin/${APP_NAME}"
chmod 755 "$APPDIR/usr/bin/${APP_NAME}"

ln -sf "usr/bin/${APP_NAME}" "$APPDIR/AppRun"

cp "$DESKTOP_SRC" "$APPDIR/${APP_NAME}.desktop"
cp "$DESKTOP_SRC" "$APPDIR/usr/share/applications/${APP_NAME}.desktop"

cp "$ICON_256_SRC" "$APPDIR/${APP_NAME}.png"
cp "$ICON_256_SRC" "$APPDIR/usr/share/icons/hicolor/256x256/apps/${APP_NAME}.png"
ln -sf "${APP_NAME}.png" "$APPDIR/.DirIcon"

if [ -f "$ICON_SVG_SRC" ]; then
    cp "$ICON_SVG_SRC" "$APPDIR/usr/share/icons/hicolor/scalable/apps/${APP_NAME}.svg"
fi

if [ "$NO_PACK" = "1" ] || [ "${DRY_RUN:-0}" = "1" ]; then
    echo "Prepared AppDir at $APPDIR (skipping appimagetool; target would be $APPIMAGE_DIR/$OUT_APPIMAGE)"
    exit 0
fi

if ! command -v appimagetool >/dev/null 2>&1; then
    echo "Error: 'appimagetool' not found on PATH. Install it from https://github.com/AppImage/AppImageKit/releases or pass --no-pack." >&2
    exit 1
fi

cd "$APPIMAGE_DIR"
ARCH="$ARCH" appimagetool "${APP_NAME}.AppDir" "$OUT_APPIMAGE"
chmod 755 "$APPIMAGE_DIR/$OUT_APPIMAGE"

echo "Built $APPIMAGE_DIR/$OUT_APPIMAGE"
