---
name: sekrets-dev
description: >-
  Navigate, modify, build, package, or extend Sekrets (Rust core crypto, CLI,
  iced GUI, UniFFI bridge, Android Compose, iOS SwiftUI, or Linux/macOS
  releases). Use for any architecture lookup, bugfix, migration, or FFI task.
---

# Sekrets Engineering Skill

## Non-Negotiable Constraints

1. **Preserve user data**: Never inspect, overwrite, or remove `~/.local/share/sekrets`, `~/.config/sekrets`, or `~/Library/Application Support/sekrets`. Isolate tests with `TempDir` + `SEKRETS_TEST_DIR` or `set_custom_data_dir`.
2. **Guarantee backward compatibility**: Always decrypt legacy v1 `sekrets.enc` vaults and flat-text credential payloads.
3. **Non-destructive `.enc` imports & migrations**: Snapshot any active vault into `versions/sekrets.vN.enc` before replacing or upgrading; support `ImportMode::Merge` and `sekrets migrate [-f <path.enc>]` without losing existing secrets. Never silently migrate or mutate unrecognized future format versions (`UnsupportedVersion`).

## Architecture Overview

```text
                +------------------------------+
                |    crates/sekrets-core       |
                |  v2/v1 crypto, Vault, JSONL, |
                |  zxcvbn analytics, versions  |
                +------+--------+--------+-----+
                       |        |        |
         +-------------+        |        +------------------+
         v                      v                           v
+-----------------+    +-----------------+         +--------------------+
| crates/         |    | crates/         |         | crates/sekrets-ffi |
| sekrets-cli     |    | sekrets-gui     |         | (UniFFI 0.33 +     |
| (`sekrets`)     |    | (`iced 0.13`)   |         |  `bindgen-cli`)    |
+-----------------+    +-----------------+         +----+----------+----+
                                                        |          |
                                                        v          v
                                              mobile/android   mobile/ios
                                            (Kotlin/Compose)   (SwiftUI)
```

## Reference Map

| Topic | Reference |
|---|---|
| v2/v1 container formats, key derivation, JSONL, history, analytics, versions | [`references/crypto-and-vault.md`](./references/crypto-and-vault.md) |
| UniFFI contract, Kotlin/Swift gotchas, Android/iOS builds, Linux/macOS packaging & CI | [`references/ffi-mobile-and-packaging.md`](./references/ffi-mobile-and-packaging.md) |

## Task Playbooks

### 1. Core / Crypto / Vault Changes (`crates/sekrets-core`)
- Vault operations go through `Vault` ([`crates/sekrets-core/src/vault.rs`](../../../crates/sekrets-core/src/vault.rs)) with `Zeroizing` secrets, atomic `0o600` temp-file writes (`write_bytes_atomic`), and `persist_with_v1_backup()` before upgrading v1 or legacy payloads.
- Do not add `test-utils` defaults to production builds; KDF `TEST_FAST` and `is_test_mode_allowed()` exist strictly behind `cfg(any(test, feature = "test-utils"))`.
- **Check**: `cargo test -p sekrets-core --locked -- --test-threads=4` exits `0`.

### 2. CLI Changes (`crates/sekrets-cli`)
- Commands live in [`crates/sekrets-cli/src/cli/mod.rs`](../../../crates/sekrets-cli/src/cli/mod.rs) and `commands/*.rs`. Use `sekrets migrate [-f <path.enc>]` and `sekrets import -f <path.enc> [--merge]` patterns with `Vault::unlock` / `Vault::import_file` / `Vault::import_as_new_vault`.
- **Check**: `cargo test -p sekrets-cli --locked -- --test-threads=4` exits `0`; check `TEST_MODE=1` does nothing in `--release`.

### 3. Desktop GUI Changes (`crates/sekrets-gui`)
- App state lives in `screen.rs` and renders via `views/*.rs`, `style.rs`, and `icons.rs`. Offload crypto/file I/O via `run_blocking`; keep the 25s clipboard clear state top-level so auto-lock / Lock Now never cancels an active clear timer.
- Keep `Cargo.lock` `zbus_macros 5.6.0` pin untouched (`--locked` only).
- **Check**: `cargo test -p sekrets-gui --locked` exits `0`.

### 4. UniFFI & Mobile Apps (`crates/sekrets-ffi`, `mobile/android`, `mobile/ios`)
- Never add a field named `message` to `FfiError` (`#[derive(uniffi::Error)]` collides with `kotlin.Exception.message`; use `detail`).
- Because `[profile.release]` enables `strip = true`, generate bindings from an unstripped debug build (`cargo build -p sekrets-ffi --lib`) with `--features bindgen-cli`.
- **Check**: `cargo test -p sekrets-ffi --locked` exits `0`. Verify Android compilation when SDK/JDK are installed by generating `sekrets_ffi.kt` into a scratch copy of `mobile/android` (or running `./scripts/build-android-uniffi.sh` if `cargo-ndk` targets exist) and running `gradle testDebugUnitTest assembleDebug`. Verify iOS build metadata (`plistlib` / `XcodeGen` YAML / asset JSON) on non-macOS hosts or `./scripts/build-ios-xcframework.sh` on macOS.

### 5. Local Linux Install, Packaging & Releases
- **User local install (no sudo)**: `make install` (builds `--release --locked`, installs `sekrets` + `sekrets-gui` to `~/.local/bin` plus `.desktop`/icons to `~/.local/share`).
- **System `.deb` install**: `make install-debs` (builds `.deb`s via `cargo deb --no-build` and installs via `sudo apt install`).
- **Uninstall safely**: `make uninstall` or `scripts/uninstall.sh` (preserves user vault data by default).
- **Check**: `sh -n` on modified scripts, `yaml.safe_load` on `.github/workflows/*.yml`, `dpkg-deb -I`/`-c`, and `DRY_RUN=1 ./scripts/build-appimage.sh --binary target/release/sekrets-gui`.

## Final Verification Gate Before Finishing Any Task

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`
3. `cargo test --workspace --locked -- --test-threads=4`
4. `cargo build --release --workspace --locked`
