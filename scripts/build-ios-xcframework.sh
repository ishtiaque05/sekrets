#!/bin/sh
set -eu

# Cross-compiles `crates/sekrets-ffi` for iOS device + Simulator, generates UniFFI
# Swift bindings + C header/modulemap, and packages `mobile/ios/Frameworks/SekretsFFI.xcframework`.

SCRIPT_DIR=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
ROOT_DIR=$(CDPATH='' cd -- "$SCRIPT_DIR/.." && pwd)

PROFILE="release"
SKIP_X86_64_SIM=0
REQUIRE_X86_64_SIM=0

usage() {
    cat <<EOF
Usage: $0 [OPTIONS]

Builds libsekrets_ffi.a for iOS (aarch64-apple-ios) and iOS Simulator
(aarch64-apple-ios-sim + x86_64-apple-ios lipo when installed), generates
Swift bindings via uniffi-bindgen, and packages SekretsFFI.xcframework.

Options:
  --debug              Build debug profile instead of release
  --skip-x86_64-sim    Do not build or lipo x86_64-apple-ios simulator slice
  --require-x86_64-sim Fail if x86_64-apple-ios Rust target is not installed
  -h, --help           Show this help message
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --debug)
            PROFILE="debug"
            shift
            ;;
        --skip-x86_64-sim)
            SKIP_X86_64_SIM=1
            shift
            ;;
        --require-x86_64-sim)
            REQUIRE_X86_64_SIM=1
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

if [ "$(uname -s)" != "Darwin" ]; then
    echo "Error: scripts/build-ios-xcframework.sh requires macOS (Darwin) with Xcode." >&2
    exit 1
fi

for tool in cargo rustup xcodebuild lipo; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "Error: Required tool '$tool' not found in PATH." >&2
        exit 1
    fi
done

FFI_MANIFEST="$ROOT_DIR/crates/sekrets-ffi/Cargo.toml"
if [ ! -f "$FFI_MANIFEST" ]; then
    echo "Error: Missing $FFI_MANIFEST" >&2
    exit 1
fi

IOS_TARGET="aarch64-apple-ios"
SIM_ARM64_TARGET="aarch64-apple-ios-sim"
SIM_X86_64_TARGET="x86_64-apple-ios"

INSTALLED_TARGETS=$(rustup target list --installed)
for req_target in "$IOS_TARGET" "$SIM_ARM64_TARGET"; do
    case "
$INSTALLED_TARGETS
" in
        *"
$req_target
"*) ;;
        *)
            echo "Error: Rust target '$req_target' is not installed." >&2
            echo "Run: rustup target add $IOS_TARGET $SIM_ARM64_TARGET $SIM_X86_64_TARGET" >&2
            exit 1
            ;;
    esac
done

USE_X86_64_SIM=0
if [ "$SKIP_X86_64_SIM" -eq 0 ]; then
    case "
$INSTALLED_TARGETS
" in
        *"
$SIM_X86_64_TARGET
"*)
            USE_X86_64_SIM=1
            ;;
        *)
            if [ "$REQUIRE_X86_64_SIM" -eq 1 ]; then
                echo "Error: Rust target '$SIM_X86_64_TARGET' is not installed." >&2
                exit 1
            fi
            echo "Warning: '$SIM_X86_64_TARGET' not installed; building arm64 simulator slice only." >&2
            ;;
    esac
fi

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
CARGO_PROFILE_ARGS=""
if [ "$PROFILE" = "release" ]; then
    CARGO_PROFILE_ARGS="--release"
fi

echo "==> Building sekrets-ffi ($PROFILE) for $IOS_TARGET..."
cargo build $CARGO_PROFILE_ARGS -p sekrets-ffi --lib --target "$IOS_TARGET" --manifest-path "$ROOT_DIR/Cargo.toml"

echo "==> Building sekrets-ffi ($PROFILE) for $SIM_ARM64_TARGET..."
cargo build $CARGO_PROFILE_ARGS -p sekrets-ffi --lib --target "$SIM_ARM64_TARGET" --manifest-path "$ROOT_DIR/Cargo.toml"

if [ "$USE_X86_64_SIM" -eq 1 ]; then
    echo "==> Building sekrets-ffi ($PROFILE) for $SIM_X86_64_TARGET..."
    cargo build $CARGO_PROFILE_ARGS -p sekrets-ffi --lib --target "$SIM_X86_64_TARGET" --manifest-path "$ROOT_DIR/Cargo.toml"
fi

IOS_LIB="$TARGET_DIR/$IOS_TARGET/$PROFILE/libsekrets_ffi.a"
SIM_ARM64_LIB="$TARGET_DIR/$SIM_ARM64_TARGET/$PROFILE/libsekrets_ffi.a"
SIM_X86_64_LIB="$TARGET_DIR/$SIM_X86_64_TARGET/$PROFILE/libsekrets_ffi.a"

for lib in "$IOS_LIB" "$SIM_ARM64_LIB"; do
    if [ ! -f "$lib" ]; then
        echo "Error: Expected static library not found at $lib" >&2
        exit 1
    fi
done

STAGING_DIR=$(mktemp -d "${TMPDIR:-/tmp}/sekrets-ios-xcframework.XXXXXX")
trap 'rm -rf "$STAGING_DIR"' EXIT INT TERM

BINDINGS_DIR="$STAGING_DIR/bindings"
HEADERS_DIR="$STAGING_DIR/headers"
SIM_DIR="$STAGING_DIR/sim"
mkdir -p "$BINDINGS_DIR" "$HEADERS_DIR" "$SIM_DIR"

SIM_LIB="$SIM_DIR/libsekrets_ffi.a"
if [ "$USE_X86_64_SIM" -eq 1 ]; then
    if [ ! -f "$SIM_X86_64_LIB" ]; then
        echo "Error: Expected static library not found at $SIM_X86_64_LIB" >&2
        exit 1
    fi
    echo "==> Creating universal simulator static library via lipo..."
    lipo -create "$SIM_ARM64_LIB" "$SIM_X86_64_LIB" -output "$SIM_LIB"
else
    cp "$SIM_ARM64_LIB" "$SIM_LIB"
fi

echo "==> Generating UniFFI Swift bindings, header, and modulemap..."
if ! cargo run -p sekrets-ffi --features bindgen-cli --bin uniffi-bindgen --manifest-path "$ROOT_DIR/Cargo.toml" -- \
    generate --library "$IOS_LIB" --language swift --out-dir "$BINDINGS_DIR"
then
    echo "Note: Retrying uniffi-bindgen against unstripped host library..." >&2
    cargo build -p sekrets-ffi --lib --manifest-path "$ROOT_DIR/Cargo.toml"
    HOST_LIB=""
    for candidate in \
        "$TARGET_DIR/debug/libsekrets_ffi.dylib" \
        "$TARGET_DIR/debug/libsekrets_ffi.so" \
        "$TARGET_DIR/debug/libsekrets_ffi.a"
    do
        if [ -f "$candidate" ]; then
            HOST_LIB="$candidate"
            break
        fi
    done
    if [ -z "$HOST_LIB" ]; then
        echo "Error: Failed to locate host sekrets-ffi library for uniffi-bindgen." >&2
        exit 1
    fi
    cargo run -p sekrets-ffi --features bindgen-cli --bin uniffi-bindgen --manifest-path "$ROOT_DIR/Cargo.toml" -- \
        generate --library "$HOST_LIB" --language swift --out-dir "$BINDINGS_DIR"
fi

HEADER_FOUND=0
for header in "$BINDINGS_DIR"/*.h; do
    if [ -f "$header" ]; then
        cp "$header" "$HEADERS_DIR/"
        HEADER_FOUND=1
    fi
done
if [ "$HEADER_FOUND" -eq 0 ]; then
    echo "Error: uniffi-bindgen did not emit a C header (*.h) in $BINDINGS_DIR" >&2
    exit 1
fi

MODULEMAP_SRC=""
for mm in "$BINDINGS_DIR"/*.modulemap; do
    if [ -f "$mm" ]; then
        MODULEMAP_SRC="$mm"
        break
    fi
done
if [ -z "$MODULEMAP_SRC" ]; then
    echo "Error: uniffi-bindgen did not emit a modulemap (*.modulemap) in $BINDINGS_DIR" >&2
    exit 1
fi

# Static-library XCFrameworks require `module <Name>` (not `framework module <Name>`)
# inside Headers/module.modulemap so Clang and SPM resolve imports cleanly.
sed 's/^framework module /module /' "$MODULEMAP_SRC" > "$HEADERS_DIR/module.modulemap"

SWIFT_OUT_DIR="$ROOT_DIR/mobile/ios/Packages/SekretsFFI/Sources"
mkdir -p "$SWIFT_OUT_DIR"
for old_swift in "$SWIFT_OUT_DIR"/*.swift; do
    if [ -f "$old_swift" ] && [ "$(basename -- "$old_swift")" != "SekretsFFIPackageMarker.swift" ]; then
        rm -f "$old_swift"
    fi
done

SWIFT_FOUND=0
for swift_file in "$BINDINGS_DIR"/*.swift; do
    if [ -f "$swift_file" ]; then
        cp "$swift_file" "$SWIFT_OUT_DIR/"
        SWIFT_FOUND=1
    fi
done
if [ "$SWIFT_FOUND" -eq 0 ]; then
    echo "Error: uniffi-bindgen did not emit Swift bindings (*.swift) in $BINDINGS_DIR" >&2
    exit 1
fi

XCFRAMEWORK_OUT="$ROOT_DIR/mobile/ios/Frameworks/SekretsFFI.xcframework"
mkdir -p "$(dirname -- "$XCFRAMEWORK_OUT")"
rm -rf "$XCFRAMEWORK_OUT"

echo "==> Packaging $XCFRAMEWORK_OUT..."
xcodebuild -create-xcframework \
    -library "$IOS_LIB" \
    -headers "$HEADERS_DIR" \
    -library "$SIM_LIB" \
    -headers "$HEADERS_DIR" \
    -output "$XCFRAMEWORK_OUT"

echo "==> Done:"
echo "    XCFramework: $XCFRAMEWORK_OUT"
echo "    Swift FFI:   $SWIFT_OUT_DIR"
