#!/bin/sh
set -eu

# Universal uninstaller for Sekrets (CLI + GUI) on Linux and macOS.
# Removes installed binaries and desktop integration assets while preserving
# the user's encrypted vault by default unless --purge-data is passed and confirmed.

PREFIX="${PREFIX:-$HOME/.local}"
PURGE_DATA=0

usage() {
    cat <<EOF
Usage: $0 [OPTIONS]

Uninstall Sekrets CLI and GUI binaries (and desktop/app bundles) without touching
your encrypted vault unless --purge-data is explicitly passed and confirmed.

Options:
  --prefix <dir>   Installation prefix used during install (default: \$HOME/.local)
  --purge-data     Prompt to permanently erase encrypted vault and config directories
  -h, --help       Show this help message
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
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
        --purge-data)
            PURGE_DATA=1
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

RAW_OS=$(uname -s)
BIN_DIR="${PREFIX}/bin"

remove_file_if_present() {
    target="$1"
    if [ -e "$target" ] || [ -L "$target" ]; then
        rm -f "$target"
        echo "Removed $target"
    fi
}

remove_file_if_present "${BIN_DIR}/sekrets"
remove_file_if_present "${BIN_DIR}/sekrets-gui"

case "$RAW_OS" in
    Linux)
        DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
        CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
        VAULT_DATA_DIR="${DATA_HOME}/sekrets"
        VAULT_CONFIG_DIR="${CONFIG_HOME}/sekrets"

        remove_file_if_present "${DATA_HOME}/applications/sekrets-gui.desktop"
        remove_file_if_present "${DATA_HOME}/icons/hicolor/scalable/apps/sekrets-gui.svg"
        for sz in 64 256 512; do
            remove_file_if_present "${DATA_HOME}/icons/hicolor/${sz}x${sz}/apps/sekrets-gui.png"
        done

        if command -v update-desktop-database >/dev/null 2>&1; then
            update-desktop-database -q "${DATA_HOME}/applications" >/dev/null 2>&1 || true
        fi
        if command -v gtk-update-icon-cache >/dev/null 2>&1; then
            gtk-update-icon-cache -q -f -t "${DATA_HOME}/icons/hicolor" >/dev/null 2>&1 || true
        fi

        if [ -f "/usr/bin/sekrets" ] || [ -f "/usr/bin/sekrets-gui" ] || [ -f "/usr/local/bin/sekrets" ] || [ -f "/usr/local/bin/sekrets-gui" ]; then
            echo ""
            echo "Note: System-wide Debian/Ubuntu package binaries detected."
            echo "To uninstall .deb packages, run:"
            echo "  sudo apt remove sekrets sekrets-gui"
        fi
        ;;
    Darwin)
        VAULT_DATA_DIR="${HOME}/Library/Application Support/sekrets"
        VAULT_CONFIG_DIR=""

        for app_bundle in "/Applications/Sekrets.app" "${HOME}/Applications/Sekrets.app"; do
            if [ -d "$app_bundle" ]; then
                if [ -w "$app_bundle" ] || [ -w "$(dirname "$app_bundle")" ]; then
                    rm -rf "$app_bundle"
                    echo "Removed $app_bundle"
                else
                    echo "Note: $app_bundle requires administrator privileges to remove:"
                    echo "  sudo rm -rf \"$app_bundle\""
                fi
            fi
        done

        if command -v brew >/dev/null 2>&1; then
            echo ""
            echo "If installed via Homebrew, you can also run:"
            echo "  brew uninstall sekrets sekrets-gui"
        fi
        ;;
    *)
        VAULT_DATA_DIR=""
        VAULT_CONFIG_DIR=""
        ;;
esac

if [ "$PURGE_DATA" = "1" ] && [ -n "$VAULT_DATA_DIR" ]; then
    echo ""
    echo "WARNING: This will permanently delete your encrypted vault and backups:"
    echo "  $VAULT_DATA_DIR"
    if [ -n "$VAULT_CONFIG_DIR" ]; then
        echo "  $VAULT_CONFIG_DIR"
    fi
    printf "Type 'DELETE' to permanently erase vault data, or press Enter to keep it: "
    if read -r confirm && [ "$confirm" = "DELETE" ]; then
        rm -rf "$VAULT_DATA_DIR"
        if [ -n "$VAULT_CONFIG_DIR" ]; then
            rm -rf "$VAULT_CONFIG_DIR"
        fi
        echo "Erased vault and configuration directories."
    else
        echo "Vault data preserved."
    fi
elif [ -n "$VAULT_DATA_DIR" ]; then
    echo ""
    echo "Your encrypted vault was preserved at:"
    echo "  $VAULT_DATA_DIR"
    if [ -n "$VAULT_CONFIG_DIR" ]; then
        echo "  $VAULT_CONFIG_DIR"
    fi
    echo "Re-run with --purge-data if you want to erase it."
fi

echo "Sekrets uninstallation complete."
