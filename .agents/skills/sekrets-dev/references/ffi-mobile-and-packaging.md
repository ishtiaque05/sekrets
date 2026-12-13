# UniFFI Bridge, Mobile Apps & Cross-Platform Packaging Reference

## UniFFI Bridge (`crates/sekrets-ffi`)

- **Exported Free Functions**:
  - `init_storage_dir(data_dir: String)` (sets app-private sandbox dir on Android/iOS)
  - `vault_exists() -> bool`, `vault_file_path() -> String`, `detect_vault_format(path: String) -> FfiVaultFormat`
  - `analyze_password_ffi(password: String, user_inputs: Vec<String>) -> FfiPasswordAnalysis`
  - `generate_password_ffi(options: FfiGeneratorOptions) -> String`
  - `create_vault`, `unlock_vault`, `import_as_new_vault_ffi` -> `Arc<FfiVaultSession>`
- **`FfiVaultSession` Methods**:
  - `format()`, `needs_crypto_upgrade()`, `needs_migration()`, `count()`, `upgrade_to_v2()`
  - `search(query, filter: FfiHealthFilter)`, `get_credential(account, username)`, `add_credential(...)`, `rename_or_update_credential(...)`, `delete_credential(...)`
  - `health_summary() -> FfiVaultHealth`, `change_master_password(new_password)`
  - `list_versions() -> Vec<FfiVersionInfo>`, `switch_version(number, version_password)`
  - `import_file(import_path, import_password, mode: FfiImportMode) -> FfiImportSummary`, `export_encrypted_vault_copy(dest_path)`
- **`FfiError` Rule**: Keep associated text fields named `detail` (never `message`) so Kotlin `FfiException` subclasses never collide with `Throwable.message`.
- **Generating Bindings Safely**:
  Because root `Cargo.toml` sets `strip = true` under `[profile.release]`, released `.so`/`.a` binaries strip UniFFI metadata symbols. Always allow fallback to an unstripped host debug library:
  ```sh
  cargo build -p sekrets-ffi --lib --locked
  cargo run -p sekrets-ffi --features bindgen-cli --bin uniffi-bindgen -- \
    generate --library target/debug/libsekrets_ffi.so --language kotlin --out-dir <DIR>
  ```

## Native Mobile Clients

### Android (`mobile/android`)
- **Stack**: Kotlin + Jetpack Compose Material 3 (`compileSdk = 36`, `minSdk = 26`, `targetSdk = 35`), `net.java.dev.jna`, `androidx.biometric` (`BIOMETRIC_STRONG`), `androidx.security:security-crypto` (`EncryptedSharedPreferences`).
- **Key files**: `MainActivity.kt` (`FLAG_SECURE`), `data/VaultRepository.kt` (`Mutex`-serialized session wrapper + typed `FfiException` mapping), `data/BiometricCryptoManager.kt`, `data/ClipboardHelper.kt` (`EXTRA_IS_SENSITIVE` + 25s clear), `data/SafFileHelper.kt`, `ui/SekretsViewModel.kt` (5-min auto-lock), `ui/screens/*.kt`.
- **Build & CI**: [`scripts/build-android-uniffi.sh`](../../../../scripts/build-android-uniffi.sh) (`cargo-ndk` + Kotlin bindgen) & [`.github/workflows/android.yml`](../../../../.github/workflows/android.yml). Note `mobile/android/.gitignore` ignores generated `jniLibs/` and `uniffi/`.

### iOS (`mobile/ios`)
- **Stack**: Swift 5.9+ / SwiftUI (`iOS 16.0+`), `NavigationSplitView`, `LocalAuthentication`, `Security` Keychain (`.biometryCurrentSet`), `UIPasteboard` (25s `.localOnly` expiration), `NSFileCoordinator` security-scoped `.enc` copy, `Package.swift` + `XcodeGen` (`project.yml`).
- **Build & CI**: [`scripts/build-ios-xcframework.sh`](../../../../scripts/build-ios-xcframework.sh) & [`.github/workflows/ios.yml`](../../../../.github/workflows/ios.yml).

## Desktop Packaging, Installers & GitHub Releases

- **Linux & macOS Install/Uninstall**:
  - `make install`: builds release CLI + GUI (`--locked`) and installs to `~/.local/bin` (+ `.desktop` & icons under `~/.local/share` on Linux).
  - `make install-debs`: builds `sekrets_*.deb` and `sekrets-gui_*.deb` with `cargo deb --no-build` and installs both via `sudo apt`.
  - [`scripts/install.sh`](../../../../scripts/install.sh) & [`scripts/uninstall.sh`](../../../../scripts/uninstall.sh): verify `SHA256SUMS.txt` on install and preserve vault/config files on uninstall unless `--purge-data` is passed.
  - [`scripts/build-appimage.sh`](../../../../scripts/build-appimage.sh) & [`scripts/build-macos-bundle.sh`](../../../../scripts/build-macos-bundle.sh) (bundles `Sekrets.app` + clickable `Uninstall Sekrets.command` in `.dmg`; both support `DRY_RUN=1` staging tests on Linux).
  - Homebrew templates live in `packaging/homebrew/{sekrets.rb,sekrets-gui.rb}`.
- **Parallel GitHub Releases ([`.github/workflows/release.yml`](../../../../.github/workflows/release.yml))**:
  - Runs `linux-x86_64`, `linux-aarch64`, and `macos` (universal `arm64` + `x86_64`) in parallel on `v*` tag pushes or manual `workflow_dispatch`, then publishes clickable packages, `install.sh`, `uninstall.sh`, and `SHA256SUMS.txt`.
