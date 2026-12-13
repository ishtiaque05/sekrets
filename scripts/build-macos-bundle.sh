#!/bin/sh
set -eu

# Assembles target/macos/Sekrets.app and optionally creates a compressed .dmg
# installer with an /Applications symlink on macOS.

SCRIPT_DIR=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
ROOT_DIR=$(CDPATH='' cd -- "$SCRIPT_DIR/.." && pwd)

APP_NAME="Sekrets"
BIN_NAME="sekrets-gui"
BUNDLE_ID="com.ishtiaque05.sekrets-gui"
BINARY_PATH=""
VERSION=""
ARCH=""
CREATE_DMG=0

usage() {
    cat <<EOF
Usage: $0 [OPTIONS]

Options:
  --binary <path>   Path to sekrets-gui executable (runs cargo build --release if omitted)
  --version <ver>   Bundle version (defaults to crates/sekrets-gui/Cargo.toml)
  --arch <arch>     Target architecture label for .dmg filename (auto-detected if omitted)
  --dmg             Create target/macos/Sekrets-<ver>-<arch>.dmg using hdiutil
  -h, --help        Show this help message
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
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
        --arch)
            if [ $# -lt 2 ]; then
                echo "Error: --arch requires an architecture argument" >&2
                exit 1
            fi
            ARCH="$2"
            shift 2
            ;;
        --arch=*)
            ARCH="${1#*=}"
            shift
            ;;
        --dmg)
            CREATE_DMG=1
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

if [ -z "$BINARY_PATH" ]; then
    cargo build --release -p sekrets-gui --manifest-path "$ROOT_DIR/Cargo.toml"
    BINARY_PATH="$ROOT_DIR/target/release/${BIN_NAME}"
elif [ ! -f "$BINARY_PATH" ]; then
    echo "Error: Binary not found at $BINARY_PATH" >&2
    exit 1
fi

UNAME_S=$(uname -s)

if [ -z "$ARCH" ]; then
    if [ "$UNAME_S" = "Darwin" ] && command -v lipo >/dev/null 2>&1; then
        LIPO_ARCHS=$(lipo -archs "$BINARY_PATH" 2>/dev/null || true)
        case "$LIPO_ARCHS" in
            *"arm64"*"x86_64"*|*"x86_64"*"arm64"*)
                ARCH="universal"
                ;;
            *)
                ARCH=$(uname -m)
                ;;
        esac
    else
        ARCH=$(uname -m)
    fi
fi

ICON_512_SRC="$ROOT_DIR/assets/icons/sekrets-512.png"
if [ ! -f "$ICON_512_SRC" ]; then
    echo "Error: Missing source icon at $ICON_512_SRC" >&2
    exit 1
fi

MACOS_OUT_DIR="$ROOT_DIR/target/macos"
APP_BUNDLE="$MACOS_OUT_DIR/${APP_NAME}.app"
CONTENTS_DIR="$APP_BUNDLE/Contents"
MACOS_DIR="$CONTENTS_DIR/MacOS"
RESOURCES_DIR="$CONTENTS_DIR/Resources"
ICNS_PATH="$RESOURCES_DIR/${APP_NAME}.icns"

rm -rf "$APP_BUNDLE"
mkdir -p "$MACOS_DIR" "$RESOURCES_DIR"

cp "$BINARY_PATH" "$MACOS_DIR/${BIN_NAME}"
chmod 755 "$MACOS_DIR/${BIN_NAME}"

cat > "$CONTENTS_DIR/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>${APP_NAME}</string>
    <key>CFBundleExecutable</key>
    <string>${BIN_NAME}</string>
    <key>CFBundleIconFile</key>
    <string>${APP_NAME}</string>
    <key>CFBundleIdentifier</key>
    <string>${BUNDLE_ID}</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>${APP_NAME}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.utilities</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
EOF

build_icns_macos() {
    ICONSET_DIR="$MACOS_OUT_DIR/${APP_NAME}.iconset"
    rm -rf "$ICONSET_DIR"
    mkdir -p "$ICONSET_DIR"

    sips -z 16 16     "$ICON_512_SRC" --out "$ICONSET_DIR/icon_16x16.png" >/dev/null
    sips -z 32 32     "$ICON_512_SRC" --out "$ICONSET_DIR/icon_16x16@2x.png" >/dev/null
    sips -z 32 32     "$ICON_512_SRC" --out "$ICONSET_DIR/icon_32x32.png" >/dev/null
    sips -z 64 64     "$ICON_512_SRC" --out "$ICONSET_DIR/icon_32x32@2x.png" >/dev/null
    sips -z 128 128   "$ICON_512_SRC" --out "$ICONSET_DIR/icon_128x128.png" >/dev/null
    sips -z 256 256   "$ICON_512_SRC" --out "$ICONSET_DIR/icon_128x128@2x.png" >/dev/null
    sips -z 256 256   "$ICON_512_SRC" --out "$ICONSET_DIR/icon_256x256.png" >/dev/null
    cp "$ICON_512_SRC" "$ICONSET_DIR/icon_256x256@2x.png"
    cp "$ICON_512_SRC" "$ICONSET_DIR/icon_512x512.png"
    sips -z 1024 1024 "$ICON_512_SRC" --out "$ICONSET_DIR/icon_512x512@2x.png" >/dev/null

    iconutil -c icns "$ICONSET_DIR" -o "$ICNS_PATH"
    rm -rf "$ICONSET_DIR"
}

build_icns_fallback() {
    if command -v python3 >/dev/null 2>&1; then
        python3 - "$ICON_512_SRC" "$ICNS_PATH" <<'PYEOF'
import struct
import sys
from pathlib import Path

png_bytes = Path(sys.argv[1]).read_bytes()
icon_chunk = b"ic09" + struct.pack(">I", 8 + len(png_bytes)) + png_bytes
icns = b"icns" + struct.pack(">I", 8 + len(icon_chunk)) + icon_chunk
Path(sys.argv[2]).write_bytes(icns)
PYEOF
    else
        cp "$ICON_512_SRC" "$ICNS_PATH"
    fi
}

if [ "$UNAME_S" = "Darwin" ] && command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
    build_icns_macos
else
    echo "Note: sips/iconutil not available (non-macOS); writing fallback ${ICNS_PATH}"
    build_icns_fallback
fi

if [ "$UNAME_S" = "Darwin" ] && command -v codesign >/dev/null 2>&1; then
    codesign --force --deep --sign - "$APP_BUNDLE"
fi

echo "Built $APP_BUNDLE"

if [ "$CREATE_DMG" = "1" ]; then
    DMG_PATH="$MACOS_OUT_DIR/${APP_NAME}-${VERSION}-${ARCH}.dmg"
    STAGING_DIR="$MACOS_OUT_DIR/dmg-staging"

    rm -rf "$STAGING_DIR" "$DMG_PATH"
    mkdir -p "$STAGING_DIR"
    cp -R "$APP_BUNDLE" "$STAGING_DIR/${APP_NAME}.app"
    ln -s /Applications "$STAGING_DIR/Applications"

    cat > "$STAGING_DIR/Uninstall Sekrets.command" <<'UNINST_EOF'
#!/bin/sh
set -eu

echo "Uninstalling Sekrets from macOS..."

for app_bundle in "/Applications/Sekrets.app" "$HOME/Applications/Sekrets.app"; do
    if [ -d "$app_bundle" ]; then
        if rm -rf "$app_bundle" 2>/dev/null; then
            echo "Removed $app_bundle"
        else
            echo "Administrator privileges needed to remove $app_bundle:"
            sudo rm -rf "$app_bundle"
        fi
    fi
done

for bin_path in "$HOME/.local/bin/sekrets" "$HOME/.local/bin/sekrets-gui"; do
    if [ -e "$bin_path" ] || [ -L "$bin_path" ]; then
        rm -f "$bin_path"
        echo "Removed $bin_path"
    fi
done

echo ""
echo "Sekrets application files removed."
echo "Your encrypted vault was preserved at:"
echo "  $HOME/Library/Application Support/sekrets/encrypted/sekrets.enc"
echo "Delete '$HOME/Library/Application Support/sekrets' manually only if you no longer need your backups."
UNINST_EOF
    chmod 755 "$STAGING_DIR/Uninstall Sekrets.command"

    if [ "$UNAME_S" = "Darwin" ] && command -v hdiutil >/dev/null 2>&1; then
        hdiutil create \
            -volname "$APP_NAME" \
            -srcfolder "$STAGING_DIR" \
            -ov \
            -format UDZO \
            "$DMG_PATH"
        rm -rf "$STAGING_DIR"
        echo "Built $DMG_PATH"
    elif [ "${DRY_RUN:-0}" = "1" ]; then
        echo "Note: hdiutil requires macOS; prepared staging directory at $STAGING_DIR (target DMG: $DMG_PATH)"
    else
        echo "Error: hdiutil is required to create .dmg images (must be run on macOS)" >&2
        exit 1
    fi
fi
