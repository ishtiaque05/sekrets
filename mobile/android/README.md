# Sekrets for Android

Native Android client built with **Kotlin**, **Jetpack Compose (Material 3)**, and the Rust `sekrets-core` engine via **Mozilla UniFFI** (`crates/sekrets-ffi`).

## Security Architecture

- **Quantum-Hardened v2 Vault Engine (Rust via UniFFI)**: Argon2id key derivation + AES-256-GCM + XChaCha20-Poly1305 encrypted inside app-private storage (`Context.filesDir`).
- **Offline by Design**: No `INTERNET` permission is requested in `AndroidManifest.xml`, and cloud/device backups are disabled (`android:allowBackup="false"`, exclusion rules in `backup_rules.xml` & `data_extraction_rules.xml`).
- **Screen Capture Protection**: `WindowManager.LayoutParams.FLAG_SECURE` blocks screenshots, screen recordings, and OS app-switcher thumbnails.
- **Clipboard Hygiene**: Copied passwords are marked `ClipDescription.EXTRA_IS_SENSITIVE` on Android 13+ and automatically cleared after **25 seconds** (only if the clipboard still holds the copied secret).
- **Idle Auto-Lock**: Unlocked sessions automatically lock and close the native `FfiVaultSession` after **5 minutes** of inactivity.
- **Biometric Quick Unlock**: Optional `BIOMETRIC_STRONG` unlock using an Android Keystore AES-256-GCM key bound to `BiometricPrompt.CryptoObject` (invalidated automatically if device biometric enrollment changes).
- **SAF `.enc` Import & Export**: Import Legacy v1 or Quantum-Hardened v2 `.enc` vaults (`Merge` or `Replace`) and export encrypted `.enc` backups via Android's Storage Access Framework with automatic cleanup of temporary staging files.

## Prerequisites

- **JDK 17**
- **Android SDK** (`compileSdk = 36`, `minSdk = 26`, `targetSdk = 35`) and **Android NDK** (e.g. `27.1.12297006`)
- **Rust** toolchain with Android targets:
  ```sh
  rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
  cargo install cargo-ndk --locked
  ```
- **Gradle 8.13+** (or Android Studio)

## Build & Run

1. **Compile native libraries (`.so`) and generate UniFFI Kotlin bindings**:
   From the repository root:
   ```sh
   ./scripts/build-android-uniffi.sh
   ```
   This builds `crates/sekrets-ffi` for `arm64-v8a`, `armeabi-v7a`, and `x86_64` into:
   - `mobile/android/app/src/main/jniLibs/<abi>/libsekrets_ffi.so`
   and generates `uniffi.sekrets_ffi` Kotlin bindings into:
   - `mobile/android/app/src/main/java/uniffi/sekrets_ffi/sekrets_ffi.kt`

2. **Build the Android APK**:
   ```sh
   cd mobile/android
   gradle assembleDebug
   ```
   Or open `mobile/android` directly in **Android Studio** and run the `app` configuration on an emulator or device.

3. **Run unit tests**:
   ```sh
   cd mobile/android
   gradle testDebugUnitTest
   ```
