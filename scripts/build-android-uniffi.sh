#!/bin/sh
set -eu

# Builds crates/sekrets-ffi for Android ABIs via cargo-ndk and generates
# UniFFI Kotlin bindings into mobile/android/app/src/main/java/.

SCRIPT_DIR=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
ROOT_DIR=$(CDPATH='' cd -- "$SCRIPT_DIR/.." && pwd)

ANDROID_DIR="$ROOT_DIR/mobile/android"
JNI_LIBS_DIR="$ANDROID_DIR/app/src/main/jniLibs"
JAVA_OUT_DIR="$ANDROID_DIR/app/src/main/java"
FFI_MANIFEST="$ROOT_DIR/crates/sekrets-ffi/Cargo.toml"

ABIS="arm64-v8a,armeabi-v7a,x86_64"
PLATFORM="26"
PROFILE="release"
SKIP_KOTLIN=0

usage() {
    cat <<EOF
Usage: $0 [OPTIONS]

Options:
  --abis <csv>       Comma-separated Android ABIs (default: arm64-v8a,armeabi-v7a,x86_64)
  --platform <api>   Android NDK API level (default: 26)
  --debug            Build debug profile instead of release
  --skip-kotlin      Build .so libraries only without running uniffi-bindgen
  -h, --help         Show this help message
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --abis)
            if [ $# -lt 2 ]; then
                echo "Error: --abis requires a comma-separated list" >&2
                exit 1
            fi
            ABIS="$2"
            shift 2
            ;;
        --abis=*)
            ABIS="${1#*=}"
            shift
            ;;
        --platform)
            if [ $# -lt 2 ]; then
                echo "Error: --platform requires an API level" >&2
                exit 1
            fi
            PLATFORM="$2"
            shift 2
            ;;
        --platform=*)
            PLATFORM="${1#*=}"
            shift
            ;;
        --debug)
            PROFILE="debug"
            shift
            ;;
        --skip-kotlin)
            SKIP_KOTLIN=1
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

if [ ! -f "$FFI_MANIFEST" ]; then
    echo "Error: Cannot find $FFI_MANIFEST" >&2
    exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "Error: cargo is not installed or not on PATH" >&2
    exit 1
fi

if ! command -v cargo-ndk >/dev/null 2>&1; then
    echo "Error: cargo-ndk is required. Install with: cargo install cargo-ndk --locked" >&2
    exit 1
fi

resolve_ndk_home() {
    if [ -n "${ANDROID_NDK_HOME:-}" ] && [ -d "$ANDROID_NDK_HOME" ]; then
        echo "$ANDROID_NDK_HOME"
        return 0
    fi
    if [ -n "${ANDROID_NDK_ROOT:-}" ] && [ -d "$ANDROID_NDK_ROOT" ]; then
        echo "$ANDROID_NDK_ROOT"
        return 0
    fi
    sdk_root="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}"
    if [ -d "$sdk_root/ndk" ]; then
        latest=$(ls -1 "$sdk_root/ndk" 2>/dev/null | sort -V | tail -n 1 || true)
        if [ -n "$latest" ] && [ -d "$sdk_root/ndk/$latest" ]; then
            echo "$sdk_root/ndk/$latest"
            return 0
        fi
    fi
    return 1
}

if ! NDK_HOME=$(resolve_ndk_home); then
    echo "Error: Android NDK not found. Set ANDROID_NDK_HOME or install NDK via Android SDK Manager." >&2
    exit 1
fi
export ANDROID_NDK_HOME="$NDK_HOME"
export ANDROID_NDK_ROOT="$NDK_HOME"
echo "Using ANDROID_NDK_HOME=$ANDROID_NDK_HOME"

rust_target_for_abi() {
    case "$1" in
        arm64-v8a) echo "aarch64-linux-android" ;;
        armeabi-v7a) echo "armv7-linux-androideabi" ;;
        x86_64) echo "x86_64-linux-android" ;;
        x86) echo "i686-linux-android" ;;
        *)
            echo "Error: Unsupported Android ABI '$1'" >&2
            return 1
            ;;
    esac
}

if command -v rustup >/dev/null 2>&1; then
    INSTALLED_TARGETS=$(rustup target list --installed)
    OLD_IFS=$IFS
    IFS=','
    for abi in $ABIS; do
        target=$(rust_target_for_abi "$abi")
        if ! printf '%s\n' "$INSTALLED_TARGETS" | grep -qx "$target"; then
            IFS=$OLD_IFS
            echo "Error: Missing Rust target '$target' for ABI '$abi'." >&2
            echo "Run: rustup target add $target" >&2
            exit 1
        fi
    done
    IFS=$OLD_IFS
fi

mkdir -p "$JNI_LIBS_DIR"

OLD_IFS=$IFS
IFS=','
for abi in $ABIS; do
    echo "Building sekrets-ffi for Android ABI '$abi' (API $PLATFORM, $PROFILE)..."
    if [ "$PROFILE" = "release" ]; then
        cargo ndk -t "$abi" --platform "$PLATFORM" -o "$JNI_LIBS_DIR" \
            build --locked --manifest-path "$ROOT_DIR/Cargo.toml" --package sekrets-ffi --release
    else
        cargo ndk -t "$abi" --platform "$PLATFORM" -o "$JNI_LIBS_DIR" \
            build --locked --manifest-path "$ROOT_DIR/Cargo.toml" --package sekrets-ffi
    fi
done
IFS=$OLD_IFS

if [ "$SKIP_KOTLIN" -eq 0 ]; then
    SAMPLE_LIB=""
    OLD_IFS=$IFS
    IFS=','
    for abi in $ABIS; do
        candidate="$JNI_LIBS_DIR/$abi/libsekrets_ffi.so"
        if [ -f "$candidate" ]; then
            SAMPLE_LIB="$candidate"
            break
        fi
    done
    IFS=$OLD_IFS

    if [ -z "$SAMPLE_LIB" ]; then
        echo "Error: Built libsekrets_ffi.so not found in $JNI_LIBS_DIR" >&2
        exit 1
    fi

    echo "Generating UniFFI Kotlin bindings from $SAMPLE_LIB..."
    rm -rf "$JAVA_OUT_DIR/uniffi"
    mkdir -p "$JAVA_OUT_DIR"

    if ! cargo run --locked --manifest-path "$ROOT_DIR/Cargo.toml" -p sekrets-ffi --features bindgen-cli --bin uniffi-bindgen -- \
        generate --library "$SAMPLE_LIB" --language kotlin --out-dir "$JAVA_OUT_DIR"
    then
        echo "Note: Retrying uniffi-bindgen against unstripped host debug library..." >&2
        cargo build --locked --manifest-path "$ROOT_DIR/Cargo.toml" -p sekrets-ffi --lib
        TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
        HOST_LIB=""
        for candidate in \
            "$TARGET_DIR/debug/libsekrets_ffi.so" \
            "$TARGET_DIR/debug/libsekrets_ffi.dylib" \
            "$TARGET_DIR/debug/libsekrets_ffi.a"
        do
            if [ -f "$candidate" ]; then
                HOST_LIB="$candidate"
                break
            fi
        done
        if [ -z "$HOST_LIB" ]; then
            echo "Error: Failed to locate unstripped host sekrets-ffi library for uniffi-bindgen." >&2
            exit 1
        fi
        cargo run --locked --manifest-path "$ROOT_DIR/Cargo.toml" -p sekrets-ffi --features bindgen-cli --bin uniffi-bindgen -- \
            generate --library "$HOST_LIB" --language kotlin --out-dir "$JAVA_OUT_DIR"
    fi

    if [ ! -f "$JAVA_OUT_DIR/uniffi/sekrets_ffi/sekrets_ffi.kt" ]; then
        echo "Error: Expected UniFFI Kotlin output missing at $JAVA_OUT_DIR/uniffi/sekrets_ffi/sekrets_ffi.kt" >&2
        exit 1
    fi
fi

echo "Android UniFFI build completed:"
ls -lh "$JNI_LIBS_DIR"/*/*.so 2>/dev/null || true
if [ -f "$JAVA_OUT_DIR/uniffi/sekrets_ffi/sekrets_ffi.kt" ]; then
    ls -lh "$JAVA_OUT_DIR/uniffi/sekrets_ffi/sekrets_ffi.kt"
fi
