# Configuration & Storage Layout

Sekrets stores your encrypted vault, automatic backup snapshots, and configuration in standard OS-specific user directories with restrictive permissions (`0700` on newly created directories, `0600` on vault and snapshot files).

---

## File Paths by Operating System

### Linux

- **Configuration directory:** `~/.config/sekrets/`
- **Encrypted vault file:** `~/.local/share/sekrets/encrypted/sekrets.enc`
- **Version snapshots directory:** `~/.local/share/sekrets/versions/`

*(Respects `$XDG_CONFIG_HOME` and `$XDG_DATA_HOME` when set.)*

### macOS

- **Configuration directory:** `~/Library/Application Support/sekrets/`
- **Encrypted vault file:** `~/Library/Application Support/sekrets/encrypted/sekrets.enc`
- **Version snapshots directory:** `~/Library/Application Support/sekrets/versions/`

Both the `sekrets` CLI and `sekrets-gui` read and write the exact same `sekrets.enc` vault file and `versions/` directory on each platform.

---

## Cryptographic Container Format

### Quantum-Hardened v2 (Default)

New vaults and upgraded vaults are written in the binary **Quantum-Hardened v2** format:

- **Header (`94` bytes):** Magic prefix `\x89SKR\x00\x02\x00\x00`, cipher/KDF identifiers, Argon2id parameters (`64 MiB`, `t=3`, `p=4`), 256-bit random salt, 96-bit AES-GCM nonce, and 192-bit XChaCha20-Poly1305 nonce.
- **Key Derivation & Expansion:** Argon2id (`v0x13`) derives a 512-bit master key, expanded via **HKDF-SHA-512** into separate 256-bit subkeys for inner AES-256-GCM, outer XChaCha20-Poly1305, and key-committing HMAC-SHA-512/256.
- **Authenticated Encryption:** Inner **AES-256-GCM** wrapped by outer **XChaCha20-Poly1305** (both binding the full binary header as AAD), followed by a 256-bit **HMAC-SHA-512/256** tag verified in constant time before decryption.
- **Atomic Writes:** Updates are written to a temporary `0600` file, synced with `fsync`/`sync_all`, and atomically renamed over `sekrets.enc`.

### Legacy v1 Compatibility & Automatic Upgrade

Legacy v1 vaults (base64 salt line followed by AES-256-GCM ciphertext using Argon2id `19 MiB`, `t=2`, `p=1`) remain fully readable:

- Unlocking or importing a v1 `.enc` file automatically detects the container format and decrypts it.
- Before upgrading a v1 container (or legacy flat-text payload) to Quantum-Hardened v2, Sekrets automatically saves a snapshot of the original file in the `versions/` directory.

---

## Versions Directory

Whenever you import an `.enc` file, switch snapshots, change your master password, or upgrade a v1/legacy vault, Sekrets saves a snapshot of the active `sekrets.enc` file first:

```
<data-dir>/sekrets/versions/
  ├── sekrets.v1.enc   # oldest
  ├── sekrets.v2.enc
  ├── sekrets.v3.enc
  ├── sekrets.v4.enc
  └── sekrets.v5.enc   # newest
```

- Up to **5** snapshots are retained. When a 6th snapshot is saved, the oldest snapshot is rotated out only after the new snapshot is safely staged and synced.
- Each snapshot preserves the master password and container format active at the time it was taken.

---

## Payload Data Format

Inside the encrypted container, Sekrets stores credentials as **JSONL** (one JSON object per line). Each record includes:

- `account` — Service or site name
- `username` — Account username or email
- `password` — Current password
- `ts` — UTC RFC 3339 timestamp of the last password change
- `history` — Up to 5 prior `{ password, ts }` entries

### Migration From Legacy Flat-Text Payloads

If your vault uses the older flat-text format (`<account> - username:<user>, password:<pass>`):

- **CLI:** Prompts once to upgrade after backing up the current file to `versions/sekrets.v1.enc`.
- **GUI:** Displays a migration prompt offering **Upgrade now** (with automatic snapshot backup) or **Not now**.
