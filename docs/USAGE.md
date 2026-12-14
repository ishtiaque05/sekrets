# Usage Guide for Sekrets (CLI & GUI)

Sekrets provides both a **CLI (`sekrets`)** and a **native desktop GUI (`sekrets-gui`)** operating on the same encrypted `sekrets.enc` vault.

---

## Part 1: Command-Line Interface (`sekrets`)

### Encrypt a File

Create or overwrite your vault from a plaintext file:

```sh
sekrets encrypt -f secret.txt
```

- Prompts for a master password and encrypts the contents to `sekrets.enc` using Quantum-Hardened v2 encryption.

### Decrypt Credentials

Retrieve credentials for one or more accounts:

```sh
sekrets decrypt -a github
sekrets decrypt -a github -u myusername
```

#### View Password History

Include `--history` to inspect when the current and previous (up to 5) passwords were set in your local timezone:

```sh
sekrets decrypt -a github -u myusername --history
```

### Append New Credentials

```sh
sekrets append -a github -u myusername
```

*(You will be prompted to enter or generate a password.)*

### Update Existing Credentials

```sh
sekrets update -a github -u myusername
```

- Prompts for the new password and preserves the old password in the credential's history (up to 5 entries).

### Find Account Names

Case-insensitive substring search across account names:

```sh
sekrets find -a git
```

### Generate a Strong Password

Interactive password generator with strength feedback:

```sh
sekrets generate -p
```

### Export Credentials

Export decrypted secrets to a plaintext file (prompts before overwriting an existing file):

```sh
sekrets export -o secrets.txt
```

### Copy the Encrypted Vault

Copy `sekrets.enc` to a backup directory:

```sh
sekrets copy -d /backup/location
```

### Import an Encrypted `.enc` File

Import a v1 or v2 `.enc` vault from another machine or backup:

```sh
# Initialize or replace active vault (snapshots existing vault to versions/ first)
sekrets import -f /path/to/backup.enc

# Non-destructively merge missing entries while keeping existing credentials untouched
sekrets import -f /path/to/backup.enc --merge
```

- Prompts for your current master password (if a vault already exists) and the import file's password.
- Automatically snapshots any existing vault into `versions/` before writing.
- Automatically upgrades v1 containers and legacy flat-text payloads to Quantum-Hardened v2 JSONL.

### Migrate Existing Vaults (Format / Version Upgrades)

Upgrade your active vault in place to **Quantum-Hardened v2 (JSONL)** with an automatic backup snapshot:

```sh
sekrets migrate
```

Or import and merge an older `.enc` backup cleanly without overwriting existing entries (or initialize a new v2 vault if none exists yet):

```sh
sekrets migrate -f /path/to/legacy.enc
```

If an opened `.enc` file has a newer container version than your current CLI supports, `sekrets migrate` detects the mismatch cleanly and preserves the file unmodified until you update (`sekrets --update`) or restore a snapshot (`sekrets version --list`).

### Version Snapshots

List up to 5 saved vault snapshots:

```sh
sekrets version --list
```

Restore a previous snapshot (prompts for *that snapshot's* password and your current master password):

```sh
sekrets version --switch 2
```

### Self-Update

Check GitHub Releases and update the `sekrets` binary:

```sh
sekrets --update
```

---

## Part 2: Desktop GUI (`sekrets-gui`)

### Launching

- **Linux:** Launch **Sekrets** from your desktop application menu, run `sekrets-gui`, or execute `./sekrets-gui-*.AppImage`.
- **macOS:** Open `Sekrets.app` from `/Applications`.
- **From source:** `cargo run -p sekrets-gui --release`.

### Creating, Unlocking, or Importing a Vault

- **First run (no vault found):** Set a master password to create a new Quantum-Hardened v2 vault, or **import an existing `.enc` file** (v1 or v2) directly from the setup screen before unlocking.
- **Existing vault:** Enter your master password to unlock. If your vault is in legacy v1 / flat-text format, you can upgrade it to Quantum-Hardened v2 (with an automatic backup snapshot saved first). You can also **import an `.enc` file** from the lock screen (safely backing up any existing vault first) or after unlocking in **Merge** or **Replace** mode.

### Split Master-Detail Workspace

Once unlocked, the main window uses a split master-detail layout:

- **Left Pane (Vault List & Filters):**
  - Live instant search by account name or username (searches decrypted in-memory entries with zero disk re-reads).
  - **Vault Health Bar & Filter Chips:** Displays your overall **Vault Health score (`0–100`)** across password strength, uniqueness, and freshness, with quick filters for **All**, **Weak**, **Reused**, and **Stale** (>90 days old) credentials.
- **Right Pane (Detail & Analytics):**
  - Shows account, username, last-modified timestamp, masked/revealed password toggle, and one-click copy.
  - **Password Strength & Crack-Time Analytics:** Live `zxcvbn` strength score (`Very Weak` to `Very Strong`), character composition indicators, reuse warnings, and offline slow-hashing crack-time estimates.
  - **Interactive Password History:** Expandable/scrollable list of up to 5 previous passwords with local timestamps, per-entry reveal toggle, and one-click copy.

### Adding, Editing, and Deleting Credentials

- **Add / Edit Form:** Validates required fields inline without discarding input on errors.
- **Configurable Password Generator:** Customize password length and toggle uppercase, lowercase, digits, and symbols, then insert directly into the form with live strength feedback.
- **Delete:** Requires explicit confirmation before removing a credential.

### Vault Management, Theme & Security Controls

- **Change Master Password:** Re-encrypts the vault under a new master password after automatically saving a snapshot of the previous vault.
- **File Versions:** View saved snapshots (`v1`–`v5`), their timestamps and format, and restore any snapshot using that snapshot's password.
- **Light / Dark Theme Toggle:** Switch between Sekrets' default dark charcoal/cyan-teal palette and light mode at any time.
- **Lock Now & Auto-Lock:** Click **Lock Now** to drop the decrypted vault from memory immediately. For safety, Sekrets also auto-locks after **5 minutes** of inactivity.
- **Clipboard Auto-Clear:** Copied passwords are automatically wiped from the clipboard after **~25 seconds** (unless you have already copied something else in the meantime).

### Keyboard Shortcuts

The desktop GUI supports keyboard-driven navigation and actions (including submitting unlock/save forms, focusing search, creating credentials, locking the vault, and cancelling active modals/forms with `Esc`). Check the in-app button tooltips and controls for the platform-appropriate keybindings (`Ctrl` on Linux, `Cmd` on macOS).
