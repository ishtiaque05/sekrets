# Cryptography, Vault Storage & Migration Reference

## Container Formats (`crates/sekrets-core/src/encryption/format.rs`)

### Quantum-Hardened v2 (Default for all new, migrated, and re-encrypted vaults)
- **Header (`V2_HEADER_LEN = 94` bytes)**:
  - Magic (`8B`): `V2_MAGIC = b"\x89SKR\x00\x02\x00\x00"` (`V2_MAGIC_PREFIX = b"\x89SKR\x00"`)
  - Version (`1B`): `2` (`V2_VERSION`)
  - Cipher suite (`1B`): `1` (`V2_CIPHER_SUITE_PQ_CASCADED`)
  - KDF ID (`1B`): `1` (`V2_KDF_ARGON2ID`)
  - Argon2id parameters: `m_cost`, `t_cost`, `p_cost` (`u32` little-endian), validated strictly on read (`m_cost` in `64..=1_048_576`, `t_cost` in `1..=32`, `p_cost` in `1..=16`, `m_cost >= 8 * p_cost`) to block memory-DoS headers
  - Salt (`32B`, `V2_SALT_LEN`): generated with `OsRng`
  - Nonces: AES-256-GCM (`12B`, `V2_AES_NONCE_LEN`), XChaCha20-Poly1305 (`24B`, `V2_XCHACHA_NONCE_LEN`)
- **Key Derivation & Separation**:
  - `KdfParams::PRODUCTION`: `m = 65_536` (64 MiB), `t = 3`, `p = 4`
  - `KdfParams::TEST_FAST` (only under `cfg(any(test, feature = "test-utils"))`): `m = 1_024`, `t = 1`, `p = 1`
  - HKDF-SHA-512 expands the 64-byte Argon2id master output into three domain-separated 256-bit keys (`AES-256-GCM`, `XChaCha20-Poly1305`, `HMAC-SHA-512`).
- **Cascaded Dual-AEAD + Key-Committing MAC**:
  - Plaintext -> `AES-256-GCM(AAD = 94B header)` -> `XChaCha20-Poly1305(AAD = 94B header)` -> `HMAC-SHA-512/256(header || outer_ciphertext)` (`V2_MAC_LEN = 32B`).
  - On decrypt, HMAC is verified in constant time (`subtle::ConstantTimeEq`) *before* AEAD decryption. Wrong password -> `FileError::AuthenticationFailed` (`VaultError::WrongPassword`); malformed header / truncated body / invalid UTF-8 -> `FileError::CorruptFile` (`VaultError::Corrupt`); newer version byte -> `FileError::UnsupportedFormatVersion(v)` (`VaultError::UnsupportedVersion(v)`).

### Legacy v1 (`VaultFormat::V1LegacyAesGcm`)
- Format: `<22-char base64 salt>\n<AES-256-GCM ciphertext || 16B tag>`, pinned Argon2id (`19 MiB`, `t=2`, `p=1`).
- Automatically detected by `decryptor::detect_file_format(path)` and decrypted transparently without changing any user data until an explicit write or migration.
- Test-only helper `encrypt_v1_for_test` creates authentic v1 fixtures for CLI/Core/FFI tests.

## Vault Storage, JSONL, History & Analytics

- **Default paths** (`helpers/directories.rs`):
  - Override order: `set_custom_data_dir(PathBuf)` (Android/iOS app sandbox) -> `SEKRETS_TEST_DIR` (if non-empty) -> OS `dirs::data_dir()/sekrets` & `dirs::config_dir()/sekrets` (`~/.local/share/sekrets` & `~/.config/sekrets` on Linux, `~/Library/Application Support/sekrets` on macOS).
  - Directories are created with `0o700` permissions; encrypted and exported files use atomic temp-file writes (`write_bytes_atomic`) with `0o600` permissions.
- **Credential Schema & Sorting (`secrets/credentials.rs`, `credential_file_parser.rs`)**:
  - Strict JSONL (`parse_all()` rejects corrupted lines rather than silently skipping); deterministic sorted order; `Vault::get(account, username)` performs exact tuple lookup to prevent prefix collisions.
  - Up to `5` historical `HistoryEntry { password, ts }` entries preserved across `update` and `rename_or_update`.
- **Password Analytics (`secrets/analytics.rs`)**:
  - `analyze_password(password, user_inputs)` computes `zxcvbn` score (`0..=4`), label (`Very Weak`..`Very Strong`), offline slow-hashing crack time (`1e4/s`), warnings/suggestions, and character flags.
  - `VaultHealth` tracks `weak_keys`, `reused_keys`, `reused_group_count`, `stale_keys` (`> STALE_DAYS_THRESHOLD = 90` days), and `health_score` (`0..=100`).
- **Versioning & Migration (`secrets/version_manager.rs`, `vault.rs`)**:
  - Up to `5` encrypted backup snapshots (`versions/sekrets.v1.enc`..`sekrets.v5.enc`), compacted chronologically when rotating.
  - `persist_with_v1_backup()` / `upgrade_to_v2()` / `import_file()` snapshot existing `sekrets.enc` automatically before saving in v2 JSONL.
  - CLI command `sekrets migrate [-f <path.enc>]` and `sekrets import -f <path.enc> --merge` perform non-destructive migration and merge cleanly from the terminal.
