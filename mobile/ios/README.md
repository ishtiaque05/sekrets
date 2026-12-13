# Sekrets for iOS

Native SwiftUI iOS & iPadOS application (iOS 16.0+, Swift 5.9+) powered by the Rust `sekrets-core` engine through Mozilla UniFFI (`crates/sekrets-ffi`).

## Features

- **Quantum-Hardened v2 & Legacy v1 compatibility**: Argon2id + HKDF-SHA-512 + cascaded AES-256-GCM & XChaCha20-Poly1305 + key-committing HMAC-SHA-512/256, with automatic backup snapshots and one-tap v1 -> v2 upgrade.
- **Adaptive iPhone & iPad workspace**: `NavigationSplitView` master-detail layout with live search, overall health score, and `All` / `Weak` / `Reused` / `Stale >90d` filter pills.
- **Live `zxcvbn` strength analytics & password generator**: Configurable length (`12–64`) and character class toggles (`A-Z`, `a-z`, `0-9`, `!@#`), crack-time estimates, reuse warnings, and interactive per-entry password history.
- **iOS security integrations**:
  - Background privacy blur overlay and 5-minute idle / background auto-lock.
  - 25-second local-only clipboard expiration (`UIPasteboard.setItems` with `.expirationDate` and `.localOnly: true`).
  - Optional Face ID / Touch ID quick unlock backed by Keychain (`kSecAttrAccessibleWhenUnlockedThisDeviceOnly`, `.biometryCurrentSet`) and `LAContext`.
  - `.enc` import via Files / AirDrop (`fileImporter` & `onOpenURL` using security-scoped copies) and encrypted `.enc` backup export via `ShareLink`.

## Prerequisites (macOS)

1. **Xcode 15+** (iOS 16.0+ SDK)
2. **Rust toolchain** (`rustup`) with Apple iOS targets:
   ```sh
   rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
   ```
3. **XcodeGen**:
   ```sh
   brew install xcodegen
   ```

## Build & Run

From the repository root:

1. **Build `SekretsFFI.xcframework` and generate UniFFI Swift bindings:**
   ```sh
   ./scripts/build-ios-xcframework.sh
   ```
   This compiles `libsekrets_ffi.a` for `aarch64-apple-ios`, `aarch64-apple-ios-sim`, and `x86_64-apple-ios` (lipo'd into a universal simulator archive), invokes `cargo run -p sekrets-ffi --features bindgen-cli --bin uniffi-bindgen`, writes `sekrets_ffi.swift` into `mobile/ios/Packages/SekretsFFI/Sources/`, and packages `mobile/ios/Frameworks/SekretsFFI.xcframework`.

2. **Generate `Sekrets.xcodeproj` with XcodeGen:**
   ```sh
   cd mobile/ios
   xcodegen generate
   ```

3. **Open in Xcode or build from the CLI:**
   ```sh
   open mobile/ios/Sekrets.xcodeproj
   ```
   Or build unsigned from the terminal:
   ```sh
   xcodebuild \
     -project mobile/ios/Sekrets.xcodeproj \
     -scheme SekretsApp \
     -configuration Debug \
     -destination 'generic/platform=iOS Simulator' \
     CODE_SIGNING_ALLOWED=NO \
     CODE_SIGNING_REQUIRED=NO \
     CODE_SIGN_IDENTITY="" \
     build
   ```

## Architecture

- [`Package.swift`](Package.swift): Local Swift Package wrapping `Frameworks/SekretsFFI.xcframework` (`sekrets_ffiFFI`) and exposing the `SekretsFFI` Swift module.
- [`project.yml`](project.yml): XcodeGen specification for `Sekrets.app` (`com.ishtiaque05.sekrets`), linking `SekretsFFI`, `LocalAuthentication`, `UniformTypeIdentifiers`, and `Security`.
- [`SekretsApp/Sources/App/SekretsApp.swift`](SekretsApp/Sources/App/SekretsApp.swift): App entry point, storage initialization under `Application Support/sekrets`, privacy shield, and `scenePhase` auto-lock.
- [`SekretsApp/Sources/Services/VaultStore.swift`](SekretsApp/Sources/Services/VaultStore.swift): `@MainActor ObservableObject` managing serialized off-main-thread UniFFI execution, security-scoped `.enc` staging, 25s clipboard auto-clear, and Keychain/`LAContext` biometrics.
- [`SekretsApp/Sources/Theme/SekretsTheme.swift`](SekretsApp/Sources/Theme/SekretsTheme.swift): Dark/Light adaptive tokens (`#14161B` background, `#4FD6C0` teal accent, `#F2685B` danger).
- [`SekretsApp/Sources/Views/`](SekretsApp/Sources/Views): `AuthView`, `WorkspaceView`, `CredentialDetailView`, `CredentialEditorView`, `VaultSheets`, and `SharedComponents`.
