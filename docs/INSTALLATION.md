# Installation Guide

Sekrets ships both a command-line tool (`sekrets`) and a desktop GUI (`sekrets-gui`) for **Linux** and **macOS**.

---

## 1. Universal Installer Script (Linux & macOS, No `sudo`)

The `scripts/install.sh` script detects your OS (`Linux` / `Darwin`) and CPU architecture (`x86_64` / `aarch64`), downloads the matching release tarball and `SHA256SUMS.txt` from GitHub Releases, verifies the SHA-256 digest, and installs into `$PREFIX/bin` (default: `~/.local/bin`):

```sh
curl -fsSL https://raw.githubusercontent.com/ishtiaque05/sekrets/main/scripts/install.sh | sh
```

### Installer Options & Environment Variables

```sh
# Install only the CLI
./scripts/install.sh --no-gui

# Install only the GUI (and desktop entry/icons on Linux)
./scripts/install.sh --gui-only

# Pin a specific release version and custom prefix
SEKRETS_VERSION=0.3.1 PREFIX="$HOME/.local" ./scripts/install.sh
```

On Linux, the installer also places `sekrets-gui.desktop` in `${XDG_DATA_HOME:-$HOME/.local/share}/applications/` and icons in `${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/`. Ensure `~/.local/bin` is on your `PATH`:

```sh
export PATH="$HOME/.local/bin:$PATH"
```

---

## 2. Linux Packages

### Debian / Ubuntu (`.deb`)

Download the `sekrets` CLI and/or `sekrets-gui` `.deb` packages for your architecture (`amd64` or `arm64`) from [GitHub Releases](https://github.com/ishtiaque05/sekrets/releases) and install using `apt` so dependencies are resolved automatically:

```sh
# Verify checksums first
sha256sum -c SHA256SUMS.txt --ignore-missing

# Install CLI and GUI (x86_64 / amd64)
sudo apt install ./sekrets_<VERSION>_amd64.deb ./sekrets-gui_<VERSION>_amd64.deb

# Verify CLI installation
sekrets --version
```

*(On ARM64 Linux, use the `*_arm64.deb` packages.)*

### AppImage (Other Linux Distros, `x86_64`)

Download `sekrets-gui-<VERSION>-x86_64.AppImage` from [GitHub Releases](https://github.com/ishtiaque05/sekrets/releases):

```sh
chmod +x sekrets-gui-<VERSION>-x86_64.AppImage
./sekrets-gui-<VERSION>-x86_64.AppImage
```

To build an AppImage locally from source (requires [`appimagetool`](https://github.com/AppImage/AppImageKit/releases) on `PATH`):

```sh
./scripts/build-appimage.sh
```

---

## 3. macOS Packages

### Universal `.dmg` (Apple Silicon & Intel)

Download `Sekrets-<VERSION>-universal.dmg` from [GitHub Releases](https://github.com/ishtiaque05/sekrets/releases):

1. Verify its checksum (`shasum -a 256 -c SHA256SUMS.txt --ignore-missing`).
2. Open the `.dmg` and drag `Sekrets.app` into `/Applications`.

To build `Sekrets.app` or the `.dmg` locally from source on macOS:

```sh
make bundle-macos   # Builds target/macos/Sekrets.app
make dmg-macos      # Builds target/macos/Sekrets-<VERSION>-<ARCH>.dmg
```

### Homebrew (macOS & Linux)

Ready-to-use Homebrew templates are provided under [`packaging/homebrew/`](../packaging/homebrew):

- [`packaging/homebrew/sekrets.rb`](../packaging/homebrew/sekrets.rb) — Homebrew Formula supporting macOS (`arm64` / `x86_64`) and Linux (`arm64` / `x86_64`) release tarballs.
- [`packaging/homebrew/sekrets-gui.rb`](../packaging/homebrew/sekrets-gui.rb) — Homebrew Cask installing `Sekrets.app` from the universal `.dmg`.

If using a local or custom tap, populate the release `sha256` values from `SHA256SUMS.txt` and run:

```sh
brew install --formula ./packaging/homebrew/sekrets.rb
# macOS desktop app:
brew install --cask ./packaging/homebrew/sekrets-gui.rb
```

---

## 4. Building & Running From Source

### Prerequisites

Install the Rust toolchain via [rustup](https://rustup.rs/):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Clone, Test, and Run

```sh
git clone https://github.com/ishtiaque05/sekrets.git
cd sekrets

# Run all workspace tests
make test

# Run the CLI from source (for example, encrypting a file)
cargo run -p sekrets-cli -- encrypt -f secret.txt

# Run the native GUI from source
cargo run -p sekrets-gui --release
```

### Install Locally via `Makefile`

```sh
make install
```

This builds the workspace in release mode (`sekrets` and `sekrets-gui`) and installs both binaries to `~/.local/bin` without `sudo`. On Linux it also installs `sekrets-gui.desktop` and icons into `~/.local/share/`.

*(On Debian/Ubuntu, you can also build and install local `.deb` packages directly with `make install-deb` and `make install-deb-gui`.)*

---

## 5. Updating

### CLI Self-Update

If `sekrets` was installed in `~/.local/bin` or another user-writable location:

```sh
sekrets --update
```

This checks GitHub Releases for the latest version, downloads the matching platform archive (`sekrets-linux-<arch>.tar.gz` or `sekrets-macos-<arch>.tar.gz`, falling back to `sekrets-linux.tar.gz` / `sekrets-macos.tar.gz`), verifies `SHA256SUMS.txt` when present, and replaces the `sekrets` binary atomically (along with a sibling `sekrets-gui` if installed in the same directory). If installed to a system path, upgrade via `apt` / Homebrew or run `sudo sekrets --update`.

---

## 6. Uninstallation

Uninstalling Sekrets binaries or packages **does not delete your encrypted vault or config files**.

- **Universal Uninstaller (Linux & macOS):**
  ```sh
  curl -fsSL https://raw.githubusercontent.com/ishtiaque05/sekrets/main/scripts/uninstall.sh | sh
  ```
- **Linux `.deb`:** `sudo apt remove sekrets sekrets-gui` (or `sudo apt purge sekrets sekrets-gui`)
- **Linux AppImage:** Remove the `.AppImage` file
- **macOS `.dmg` / `.app`:** Double-click **Uninstall Sekrets.command** inside `Sekrets-<VERSION>-universal.dmg` or move `/Applications/Sekrets.app` to Trash
- **Source / `make install`:** Run `make uninstall` (prompts before removing vault data; defaults to keeping it)

To permanently erase your vault and settings manually (or pass `--purge-data` to `scripts/uninstall.sh`):
- **Linux:** `rm -rf ~/.local/share/sekrets ~/.config/sekrets`
- **macOS:** `rm -rf "$HOME/Library/Application Support/sekrets"`

---

## 7. Automated GitHub Releases (Mac & Linux in Parallel)

The [Release Sekrets](../.github/workflows/release.yml) workflow builds **Linux x86_64**, **Linux aarch64**, and **macOS Universal (arm64 + x86_64)** installers in parallel:

- **On tag push (`v*`):** Automatically publishes a GitHub Release with `.deb`, `.AppImage`, `.dmg`, tarballs, `install.sh`, `uninstall.sh`, and `SHA256SUMS.txt`.
- **Manual trigger (`workflow_dispatch`):** Run from the **Actions** tab in GitHub — leave `release_tag` empty to download the parallel build artifacts from the run summary, or enter a tag (e.g. `v0.4.0`) to publish a clickable GitHub Release directly.

---

## 8. Mobile Apps (Android & iOS via UniFFI)

Native mobile apps share the Rust `sekrets-core` engine through [`crates/sekrets-ffi`](../crates/sekrets-ffi/Cargo.toml) (`uniffi`):

- **Android (Kotlin + Jetpack Compose):** See [`mobile/android/README.md`](../mobile/android/README.md) and [`scripts/build-android-uniffi.sh`](../scripts/build-android-uniffi.sh) (CI: [Android workflow](../.github/workflows/android.yml)).
- **iOS (SwiftUI + XCFramework):** See [`mobile/ios/README.md`](../mobile/ios/README.md) and [`scripts/build-ios-xcframework.sh`](../scripts/build-ios-xcframework.sh) (CI: [iOS workflow](../.github/workflows/ios.yml)).
