# Sekrets — Quantum-Hardened Local Password Manager

![Build](https://github.com/ishtiaque05/sekrets/actions/workflows/rust.yml/badge.svg)

Sekrets is a local-first, zero-cloud password manager and encrypted secret store written in Rust, available as both a **CLI (`sekrets`)** and a **native desktop GUI (`sekrets-gui`)** for **Linux** and **macOS**.

Both interfaces share the exact same encrypted vault (`sekrets.enc`), so you can switch seamlessly between terminal workflows and the desktop app.

---

## Features

- **Quantum-Hardened v2 Encryption** — Cascaded **AES-256-GCM + XChaCha20-Poly1305** authenticated encryption, **Argon2id** key derivation, **HKDF-SHA-512** domain-separated subkeys, and a **256-bit key-committing HMAC-SHA-512/256** tag.
- **Automatic v1 Backward Compatibility** — Automatically detects and decrypts legacy v1 (`sekrets.enc`) vaults and saves an automatic backup snapshot before upgrading to v2.
- **Native Desktop GUI (`sekrets-gui`)** — Split master-detail interface with Vault Health scoring, weak/reused/stale filters, crack-time analytics, interactive password history, configurable password generator, `.enc` import before or after unlock, Light/Dark theme, keyboard shortcuts, Lock Now, 5-minute idle auto-lock, and ~25-second clipboard auto-clear.
- **Full-Featured CLI (`sekrets`)** — Encrypt, decrypt, search, append, update, export, import, manage version snapshots, generate strong passwords, and self-update (`sekrets --update`).
- **Versioning & History** — Tracks up to 5 historical passwords per credential and up to 5 encrypted vault snapshots (`sekrets.v1.enc`–`sekrets.v5.enc`).

---

## Security & Cryptography

### Quantum-Hardened v2 Container

Every new or upgraded `sekrets.enc` vault uses the binary v2 container format (`\x89SKR\x00\x02\x00\x00` magic header):

- **Salt:** 256-bit (32-byte) cryptographic random salt (`OsRng`).
- **Key Derivation:** **Argon2id** (`v0x13`) with **64 MiB** memory (`m=65536`), **3 iterations** (`t=3`), and **4 parallel lanes** (`p=4`) producing a 512-bit master key.
- **Subkey Expansion:** **HKDF-SHA-512** derives three independent, domain-separated 256-bit keys (for AES-256-GCM, XChaCha20-Poly1305, and HMAC-SHA-512).
- **Cascaded Dual-AEAD:** Plaintext is encrypted first with **AES-256-GCM** (96-bit random nonce) and then with **XChaCha20-Poly1305** (192-bit random nonce), with the full 94-byte container header bound as Authenticated Associated Data (AAD) in both layers.
- **Key-Committing MAC:** A **256-bit HMAC-SHA-512/256** tag authenticates `header || outer_ciphertext` and is verified in constant time before AEAD decryption.
- **Memory & File Hygiene:** Sensitive material (master password, derived subkeys, plaintext buffers, decrypted credentials, and history entries) is zeroized on drop (`zeroize`). Vault writes are staged to a temporary file with `0600` permissions, fsynced, and atomically persisted into `0700` directories.

### Automatic Legacy v1 Compatibility

If you already have a legacy v1 `sekrets.enc` file (base64 salt + Argon2id 19 MiB / `t=2` / `p=1` + AES-256-GCM), Sekrets automatically detects the format on unlock or import, decrypts it transparently, and creates a backup snapshot in the `versions/` directory before upgrading the vault to Quantum-Hardened v2.

---

## Quick Installation

See the full [Installation Guide](./docs/INSTALLATION.md) for checksum verification, Homebrew templates, and building from source.

### Universal Installer (Linux & macOS, No `sudo`)

Installs `sekrets` and `sekrets-gui` into `~/.local/bin` (plus desktop entry and icons on Linux) after verifying `SHA256SUMS.txt`:

```sh
curl -fsSL https://raw.githubusercontent.com/ishtiaque05/sekrets/main/scripts/install.sh | sh
```

Install CLI only or GUI only:

```sh
curl -fsSL https://raw.githubusercontent.com/ishtiaque05/sekrets/main/scripts/install.sh | sh -s -- --no-gui
curl -fsSL https://raw.githubusercontent.com/ishtiaque05/sekrets/main/scripts/install.sh | sh -s -- --gui-only
```

### Linux

- **Debian / Ubuntu (`.deb`):** Download `sekrets_<VERSION>_<ARCH>.deb` and `sekrets-gui_<VERSION>_<ARCH>.deb` (`amd64` or `arm64`) from [Releases](https://github.com/ishtiaque05/sekrets/releases):
  ```sh
  sudo apt install ./sekrets_<VERSION>_amd64.deb ./sekrets-gui_<VERSION>_amd64.deb
  ```
- **AppImage (`x86_64`):** Download `sekrets-gui-<VERSION>-x86_64.AppImage` from [Releases](https://github.com/ishtiaque05/sekrets/releases):
  ```sh
  chmod +x sekrets-gui-<VERSION>-x86_64.AppImage
  ./sekrets-gui-<VERSION>-x86_64.AppImage
  ```

### macOS

- **DMG (Universal Apple Silicon + Intel):** Download `Sekrets-<VERSION>-universal.dmg` from [Releases](https://github.com/ishtiaque05/sekrets/releases), open it, and drag `Sekrets.app` into `/Applications`.
- **Homebrew Templates:** Formula and Cask definitions are included in [`packaging/homebrew/`](./packaging/homebrew) (see [Installation Guide](./docs/INSTALLATION.md#homebrew-macos--linux)).

### Run or Build From Source

Requires a stable Rust toolchain (`https://rustup.rs`):

```sh
git clone https://github.com/ishtiaque05/sekrets.git
cd sekrets

# Run GUI or CLI directly
cargo run -p sekrets-gui
cargo run -p sekrets-cli -- --help

# Or build release binaries and install to ~/.local/bin
make install
```

---

## Desktop GUI (`sekrets-gui`)

Launch `sekrets-gui` from your application menu (Linux), `Sekrets.app` (macOS), AppImage, or terminal:

- **Split Master-Detail Workspace:** Browse and filter credentials on the left while inspecting, revealing, copying, editing, or reviewing history on the right.
- **Vault Health & Filters:** Live Vault Health score (`0–100`) summarizing password strength, uniqueness, and freshness, with one-click filter chips for **Weak**, **Reused**, and **Stale** (>90 days) entries.
- **Strength & Crack-Time Analytics:** Real-time `zxcvbn` strength scoring and offline crack-time estimates for stored and edited passwords.
- **Interactive Password History:** View up to 5 previous passwords per entry with timestamps, reveal toggle, and one-click copy.
- **Configurable Generator:** Generate random passwords with customizable length and character sets (uppercase, lowercase, digits, symbols).
- **`.enc` Import Anywhere:** Import an `.enc` backup before unlocking (to initialize or replace a vault) or after unlocking (merge or replace with automatic snapshot backup).
- **Security & Convenience Controls:** **Lock Now** button, 5-minute idle auto-lock, ~25-second clipboard auto-clear, **Light / Dark** theme toggle, and keyboard shortcuts.

---

## Updating

Update the CLI binary in place from GitHub Releases:

```sh
sekrets --update
```

If installed to a system-owned directory (for example via `.deb`), update via your package manager or `sudo sekrets --update`.

---

## Uninstallation

Removing Sekrets binaries or packages **preserves your encrypted vault and configuration** so your passwords are never accidentally deleted.

- **Universal Uninstaller (Linux & macOS, preserves vault):**
  ```sh
  curl -fsSL https://raw.githubusercontent.com/ishtiaque05/sekrets/main/scripts/uninstall.sh | sh
  ```
- **Debian / Ubuntu (`.deb`):**
  ```sh
  sudo apt remove sekrets sekrets-gui
  # Or remove package configuration files too:
  sudo apt purge sekrets sekrets-gui
  ```
- **macOS (`Sekrets.app`):** Double-click **Uninstall Sekrets.command** inside the release `.dmg`, drag `Sekrets.app` from `/Applications` to Trash, or run `scripts/uninstall.sh`.
- **AppImage:** Delete the `sekrets-gui-*.AppImage` file.
- **Source / `make install`:** Run `make uninstall` from the repository directory (prompts before touching any vault data; defaults to **No**).

If you permanently want to delete your encrypted vault and config as well, remove them manually (or pass `--purge-data` to `scripts/uninstall.sh`):
- **Linux:** `~/.local/share/sekrets` and `~/.config/sekrets`
- **macOS:** `~/Library/Application Support/sekrets`

---

## Documentation

- [Installation Guide](./docs/INSTALLATION.md)
- [Usage Guide (CLI & GUI)](./docs/USAGE.md)
- [Configuration & Storage Layout](./docs/CONFIGURATION.md)
- [Android App (Kotlin + Jetpack Compose + UniFFI)](./mobile/android/README.md)
- [iOS App (SwiftUI + UniFFI)](./mobile/ios/README.md)

## Versioning

This project follows [Semantic Versioning](https://semver.org/).
