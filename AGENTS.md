# Repository Agent Instructions (`AGENTS.md`)

Guidance for coding agents working in `/home/jitu/code/sekrets`. For deep architecture, crypto specs, FFI details, and playbooks, read [`.agents/skills/sekrets-dev/SKILL.md`](./.agents/skills/sekrets-dev/SKILL.md).

## Strict Safety & Compatibility Rules (Never Violate)

1. **Never touch real user vault or config files**: Do not read, modify, overwrite, or delete `~/.local/share/sekrets`, `~/.config/sekrets`, or `~/Library/Application Support/sekrets`. Always isolate tests and CLI runs using `TempDir` with `SEKRETS_TEST_DIR` or `sekrets_core::helpers::directories::set_custom_data_dir`.
2. **Preserve full backward compatibility**: Existing legacy v1 `sekrets.enc` vaults (`19 MiB` Argon2id + AES-256-GCM) and flat-text credential payloads must always decrypt cleanly across CLI, Desktop GUI, Android, and iOS.
3. **Always support non-destructive `.enc` import**: Never silently overwrite or drop existing user credentials or `sekrets.enc` files. Imports and upgrades must snapshot any existing vault into `versions/sekrets.vN.enc` first (`ImportMode::Merge` preserves existing keys; `Replace` creates a backup snapshot first).
4. **Provide safe version-mismatch migration**: Format or payload upgrades must go through idempotent migration paths (`sekrets migrate`, `sekrets migrate -f <path.enc>`, GUI/mobile upgrade banners) with backup snapshots, and newer unknown format versions must fail loudly (`UnsupportedVersion`) without mutating disk state.
5. **No AI attribution in git history**: Follow [`CLAUDE.md`](./CLAUDE.md) — never add `Co-Authored-By: Claude` or similar trailers/banners.

## Workspace & App Map

| Path | Purpose |
|---|---|
| `crates/sekrets-core` | Vault API, Quantum-Hardened v2 & legacy v1 crypto, JSONL parser + 5-entry history, `zxcvbn` analytics, versioning |
| `crates/sekrets-cli` | `sekrets` CLI binary (`encrypt`, `decrypt`, `append`, `update`, `find`, `generate`, `export`, `import`, `migrate`, `version`, `--update`) |
| `crates/sekrets-gui` | Native Rust desktop app (`iced 0.13.1`, `rfd 0.15` file picker, split master-detail UI, Dark/Light themes) |
| `crates/sekrets-ffi` | Mozilla UniFFI `0.33` bindings + `uniffi-bindgen` (`--features bindgen-cli`) for mobile apps |
| `mobile/android` | Native Android app (Kotlin, Jetpack Compose Material 3, `BIOMETRIC_STRONG`, `EncryptedSharedPreferences`, `FLAG_SECURE`, SAF) |
| `mobile/ios` | Native iOS/iPadOS 16+ app (`SwiftUI`, `NavigationSplitView`, Face ID/Touch ID Keychain, `UIPasteboard` TTL, `XcodeGen`) |
| `scripts/`, `debian*/`, `packaging/` | Universal `install.sh` / `uninstall.sh`, `.deb`/AppImage/DMG/Android/iOS build scripts, Homebrew templates |
| `.github/workflows/` | `rust.yml` (CI), `release.yml` (parallel Linux x86_64/arm64 + macOS universal), `android.yml`, `ios.yml` |

## Local Linux Build, Install, Migration & Verification

```sh
# Local build & install on Linux without sudo (~/.local/bin + desktop icon/entry)
make install              # or: make install-linux

# Build and install Debian/Ubuntu .deb packages system-wide
make install-debs         # builds & runs sudo apt install for sekrets + sekrets-gui

# Migrate an active vault (or legacy .enc file) to v2 JSONL with backup snapshot
make migrate              # or: sekrets migrate [-f /path/to/legacy.enc]

# Uninstall binaries safely (keeps ~/.local/share/sekrets & ~/.config/sekrets by default)
make uninstall
```

### Required Pre-Completion Verification Gate

Run all workspace checks with `--locked` after final edits:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked -- --test-threads=4
cargo build --release --workspace --locked
```

## Critical Engineering Gotchas

- **Lockfile Pin (`--locked`)**: Always pass `--locked` and avoid unconstrained `cargo update`. `Cargo.lock` pins `zbus_macros 5.6.0` so `rfd 0.15.4 -> ashpd 0.11.1 -> zbus 5.6.0` compiles cleanly.
- **UniFFI + `strip = true`**: `[profile.release]` in root `Cargo.toml` strips symbols, which removes UniFFI metadata (`No UniFFI metadata found`). Generate Kotlin/Swift bindings from an unstripped debug lib (`cargo build -p sekrets-ffi --lib`) via `cargo run -p sekrets-ffi --features bindgen-cli --bin uniffi-bindgen -- generate ...`. Both `scripts/build-android-uniffi.sh` and `scripts/build-ios-xcframework.sh` handle this fallback.
- **UniFFI Kotlin `FfiError` Rule**: Never name a field `message` on `#[derive(uniffi::Error)]` enums; it collides with `kotlin.Exception.message` during Kotlin compilation. Use `detail` (`Corrupt { detail }`, `Validation { detail }`, `Io { detail }`).
- **KDF & `TEST_MODE` Gating**: Normal builds derive keys with production Argon2id (`64 MiB`, `t=3`, `p=4`); `cfg(any(test, feature = "test-utils"))` uses `TEST_FAST` (`1 MiB`, `t=1`, `p=1`). `TEST_MODE` env bypasses are gated by `sekrets_core::is_test_mode_allowed()` and inert in release binaries.
- **Desktop & Mobile Hygiene**: In `crates/sekrets-gui`, run blocking vault work via `run_blocking` and keep the 25s clipboard auto-clear timer at top-level state so it still fires after Lock Now or 5-minute auto-lock. Note `cargo-deb --no-build` relies on prebuilt `target/release/{sekrets,sekrets-gui}`.
