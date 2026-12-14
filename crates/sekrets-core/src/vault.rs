use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use tempfile::NamedTempFile;
use thiserror::Error;
use zeroize::Zeroizing;

use crate::encryption::decryptor;
use crate::encryption::encryptor::{self, encrypt_v2_bytes_with_params, ENCRYPTED_FILENAME};
use crate::encryption::format::{KdfParams, VaultFormat};
use crate::helpers::directories::{ensure_parent_dir, get_encrypted_file_path};
use crate::secrets::analytics::{summarize_vault_health, VaultHealth};
use crate::secrets::credential_file_parser::CredentialFileParser;
use crate::secrets::credential_manager::CredentialManager;
use crate::secrets::credentials::{Credential, HistoryEntry};
use crate::secrets::version_manager::{self, VersionInfo, MAX_VERSIONS};
use crate::types::{CredentialError, FileError};

#[derive(Error, Debug, Clone)]
pub enum VaultError {
    #[error("No sekrets file found at {0}")]
    FileNotFound(PathBuf),
    #[error("Incorrect master password (or the file's contents have been altered)")]
    WrongPassword,
    #[error("Sekrets file is corrupt: {0}")]
    Corrupt(String),
    #[error("This vault uses format version {0}, which is newer than this version of sekrets supports. Please update sekrets.")]
    UnsupportedVersion(u8),
    #[error("No credentials found for account: `{account}'")]
    AccountNotFound { account: String },
    #[error("A credential already exists for account `{account}' with username `{username}'")]
    AccountAlreadyExists { account: String, username: String },
    #[error("No credentials found for account: `{account}' with username: `{username}'")]
    AccountWithUsernameNotFound { account: String, username: String },
    #[error("{0}")]
    Validation(String),
    #[error("I/O error: {0}")]
    Io(String),
}

impl From<FileError> for VaultError {
    fn from(err: FileError) -> Self {
        match err {
            FileError::CorruptFile(msg)
            | FileError::InvalidCiphertext(msg)
            | FileError::DecryptionError(msg) => VaultError::Corrupt(msg),
            FileError::UnsupportedFormatVersion(ver) => VaultError::UnsupportedVersion(ver),
            FileError::AuthenticationFailed(_) => VaultError::WrongPassword,
            FileError::EncryptionError(msg)
            | FileError::FileReadError(msg)
            | FileError::FileWriteError(msg)
            | FileError::HashingError(msg)
            | FileError::InvalidHashOutput(msg)
            | FileError::InvalidNonceSize(msg)
            | FileError::KeyGenerationError(msg) => VaultError::Io(msg),
        }
    }
}

impl From<CredentialError> for VaultError {
    fn from(err: CredentialError) -> Self {
        match err {
            CredentialError::AccountNotFound(account) => VaultError::AccountNotFound { account },
            CredentialError::AccountWithUsernameNotFound(account, username) => {
                VaultError::AccountWithUsernameNotFound { account, username }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportMode {
    Merge,
    Replace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportSummary {
    pub imported: usize,
    pub skipped_existing: usize,
    pub backup_slot: Option<usize>,
    pub source_format: VaultFormat,
}

#[derive(Debug, Clone)]
pub struct Vault {
    manager: CredentialManager,
}

fn sort_credentials_deterministically(creds: &mut Vec<&Credential>) {
    creds.sort_by(|a, b| {
        a.account
            .to_lowercase()
            .cmp(&b.account.to_lowercase())
            .then_with(|| a.username.to_lowercase().cmp(&b.username.to_lowercase()))
            .then_with(|| a.account.cmp(&b.account))
            .then_with(|| a.username.cmp(&b.username))
    });
}

impl Vault {
    pub fn locate() -> Option<PathBuf> {
        let path = get_encrypted_file_path(ENCRYPTED_FILENAME);
        if path.is_file() {
            Some(path)
        } else {
            None
        }
    }

    pub fn format(&self) -> VaultFormat {
        self.manager.format
    }

    pub fn needs_crypto_upgrade(&self) -> bool {
        self.manager.format == VaultFormat::V1LegacyAesGcm
    }

    pub fn count(&self) -> usize {
        self.manager.credentials.len()
    }

    pub fn unlock(master_password: &str) -> Result<Vault, VaultError> {
        let path = get_encrypted_file_path(ENCRYPTED_FILENAME);
        match path.try_exists() {
            Ok(true) => {}
            Ok(false) => return Err(VaultError::FileNotFound(path)),
            Err(err) => return Err(VaultError::Io(err.to_string())),
        }

        let manager = CredentialManager::new(master_password.to_string())?;
        Ok(Vault { manager })
    }

    pub fn create(master_password: &str) -> Result<Vault, VaultError> {
        if master_password.is_empty() {
            return Err(VaultError::Validation(
                "Master password cannot be empty.".to_string(),
            ));
        }

        let path = get_encrypted_file_path(ENCRYPTED_FILENAME);
        match path.try_exists() {
            Ok(true) => return Err(VaultError::Io(format!("{} already exists", path.display()))),
            Ok(false) => {}
            Err(err) => return Err(VaultError::Io(err.to_string())),
        }

        let encoded =
            encrypt_v2_bytes_with_params(b"", master_password, KdfParams::default_for_build())?;
        ensure_parent_dir(&path)?;
        let parent = match path.parent() {
            Some(p) if !p.as_os_str().is_empty() => p,
            _ => Path::new("."),
        };

        let mut temp = NamedTempFile::new_in(parent).map_err(|e| VaultError::Io(e.to_string()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o600))
                .map_err(|e| VaultError::Io(e.to_string()))?;
        }
        temp.write_all(&encoded)
            .map_err(|e| VaultError::Io(e.to_string()))?;
        temp.as_file()
            .sync_all()
            .map_err(|e| VaultError::Io(e.to_string()))?;

        temp.persist_noclobber(&path).map_err(|err| {
            if err.error.kind() == std::io::ErrorKind::AlreadyExists {
                VaultError::Io(format!("{} already exists", path.display()))
            } else {
                VaultError::Io(err.error.to_string())
            }
        })?;

        #[cfg(unix)]
        {
            if let Ok(dir) = File::open(parent) {
                let _ = dir.sync_all();
            }
        }

        Ok(Vault {
            manager: CredentialManager::from_parts(
                master_password.to_string(),
                HashMap::new(),
                false,
                VaultFormat::V2QuantumHardened,
            ),
        })
    }

    pub fn needs_migration(&self) -> bool {
        self.manager.needs_migration
    }

    /// Snapshots any v1 (or legacy-payload) file on disk before saving as v2 JSONL.
    fn persist_with_v1_backup(&mut self) -> Result<Option<usize>, VaultError> {
        let current_path = get_encrypted_file_path(ENCRYPTED_FILENAME);
        let should_backup =
            self.manager.format == VaultFormat::V1LegacyAesGcm || self.manager.needs_migration;
        let slot = if should_backup && current_path.is_file() {
            Some(version_manager::snapshot_current(&current_path)?)
        } else {
            None
        };

        self.manager.save_credentials()?;
        self.manager.format = VaultFormat::V2QuantumHardened;
        self.manager.needs_migration = false;
        Ok(slot)
    }

    /// Migrates legacy flat-text credentials to JSONL (and upgrades v1 crypto to v2).
    /// Idempotent when neither payload migration nor v2 upgrade is needed.
    pub fn migrate(&mut self) -> Result<(), VaultError> {
        if !self.manager.needs_migration && self.manager.format == VaultFormat::V2QuantumHardened {
            return Ok(());
        }
        let _ = self.persist_with_v1_backup()?;
        Ok(())
    }

    /// Upgrades a v1 vault container to Quantum-Hardened v2 after saving an automatic
    /// version snapshot. Returns the backup version slot if a snapshot was written.
    pub fn upgrade_to_v2(&mut self) -> Result<Option<usize>, VaultError> {
        if self.manager.format == VaultFormat::V2QuantumHardened && !self.manager.needs_migration {
            return Ok(None);
        }
        self.persist_with_v1_backup()
    }

    /// Exact `(account, username)` lookup (safe when account names share prefixes like
    /// `github` and `github-enterprise`).
    pub fn get(&self, account: &str, username: &str) -> Option<&Credential> {
        self.manager
            .credentials
            .get(&(account.to_string(), username.to_string()))
    }

    pub fn all_credentials(&self) -> Vec<&Credential> {
        self.search("")
    }

    pub fn search(&self, query: &str) -> Vec<&Credential> {
        let mut results: Vec<&Credential> = if query.is_empty() {
            self.manager.credentials.values().collect()
        } else {
            let q = query.to_lowercase();
            self.manager
                .credentials
                .values()
                .filter(|c| {
                    c.account.to_lowercase().contains(&q) || c.username.to_lowercase().contains(&q)
                })
                .collect()
        };
        sort_credentials_deterministically(&mut results);
        results
    }

    pub fn health_summary(&self) -> VaultHealth {
        summarize_vault_health(&self.manager.credentials)
    }

    /// Number of *other* credentials in this vault that share the exact same password.
    pub fn reuse_count_for(&self, account: &str, username: &str) -> usize {
        let Some(target) = self.get(account, username) else {
            return 0;
        };
        self.manager
            .credentials
            .iter()
            .filter(|((a, u), c)| {
                (a.as_str(), u.as_str()) != (account, username) && c.password == target.password
            })
            .count()
    }

    pub fn add(&mut self, account: &str, username: &str, password: &str) -> Result<(), VaultError> {
        if account.trim().is_empty() {
            return Err(VaultError::Validation(
                "Account name cannot be empty.".to_string(),
            ));
        }
        if username.trim().is_empty() {
            return Err(VaultError::Validation(
                "Username cannot be empty.".to_string(),
            ));
        }
        if password.is_empty() {
            return Err(VaultError::Validation(
                "Password cannot be empty.".to_string(),
            ));
        }

        let key = (account.to_string(), username.to_string());
        if self.manager.credentials.contains_key(&key) {
            return Err(VaultError::AccountAlreadyExists {
                account: account.to_string(),
                username: username.to_string(),
            });
        }

        self.manager.credentials.insert(
            key.clone(),
            Credential::new(
                account.to_string(),
                username.to_string(),
                password.to_string(),
            ),
        );

        if let Err(err) = self.persist_with_v1_backup() {
            self.manager.credentials.remove(&key);
            return Err(err);
        }
        Ok(())
    }

    pub fn update(
        &mut self,
        account: &str,
        username: &str,
        new_password: &str,
    ) -> Result<(), VaultError> {
        if new_password.is_empty() {
            return Err(VaultError::Validation(
                "Password cannot be empty.".to_string(),
            ));
        }

        let key = (account.to_string(), username.to_string());
        let previous = self.manager.credentials.get(&key).cloned().ok_or_else(|| {
            VaultError::AccountWithUsernameNotFound {
                account: account.to_string(),
                username: username.to_string(),
            }
        })?;

        if let Some(cred) = self.manager.credentials.get_mut(&key) {
            cred.update_pass(new_password.to_string());
        }

        if let Err(err) = self.persist_with_v1_backup() {
            self.manager.credentials.insert(key, previous);
            return Err(err);
        }
        Ok(())
    }

    /// Atomically updates or renames a credential while preserving its password history and
    /// timestamp (only appending to history when the password value actually changes).
    pub fn rename_or_update(
        &mut self,
        old_account: &str,
        old_username: &str,
        new_account: &str,
        new_username: &str,
        new_password: &str,
    ) -> Result<(), VaultError> {
        if new_account.trim().is_empty() {
            return Err(VaultError::Validation(
                "Account name cannot be empty.".to_string(),
            ));
        }
        if new_username.trim().is_empty() {
            return Err(VaultError::Validation(
                "Username cannot be empty.".to_string(),
            ));
        }
        if new_password.is_empty() {
            return Err(VaultError::Validation(
                "Password cannot be empty.".to_string(),
            ));
        }

        let old_key = (old_account.to_string(), old_username.to_string());
        let new_key = (new_account.to_string(), new_username.to_string());

        let old_cred = self
            .manager
            .credentials
            .get(&old_key)
            .cloned()
            .ok_or_else(|| VaultError::AccountWithUsernameNotFound {
                account: old_account.to_string(),
                username: old_username.to_string(),
            })?;

        if old_key != new_key && self.manager.credentials.contains_key(&new_key) {
            return Err(VaultError::AccountAlreadyExists {
                account: new_account.to_string(),
                username: new_username.to_string(),
            });
        }

        let mut updated = old_cred.clone();
        updated.account = new_account.to_string();
        updated.username = new_username.to_string();
        if updated.password != new_password {
            updated.update_pass(new_password.to_string());
        }

        if old_key != new_key {
            self.manager.credentials.remove(&old_key);
        }
        self.manager.credentials.insert(new_key.clone(), updated);

        if let Err(err) = self.persist_with_v1_backup() {
            if old_key != new_key {
                self.manager.credentials.remove(&new_key);
            }
            self.manager.credentials.insert(old_key, old_cred);
            return Err(err);
        }

        Ok(())
    }

    pub fn delete(&mut self, account: &str, username: &str) -> Result<(), VaultError> {
        let key = (account.to_string(), username.to_string());
        let removed = self.manager.credentials.remove(&key).ok_or_else(|| {
            VaultError::AccountWithUsernameNotFound {
                account: account.to_string(),
                username: username.to_string(),
            }
        })?;

        if let Err(err) = self.persist_with_v1_backup() {
            self.manager.credentials.insert(key, removed);
            return Err(err);
        }
        Ok(())
    }

    pub fn save(&self) -> Result<(), VaultError> {
        self.manager.save_credentials().map_err(VaultError::from)
    }

    pub fn history(&self, account: &str, username: &str) -> Result<&[HistoryEntry], VaultError> {
        self.manager
            .credentials
            .get(&(account.to_string(), username.to_string()))
            .map(|c| c.history.as_slice())
            .ok_or_else(|| VaultError::AccountWithUsernameNotFound {
                account: account.to_string(),
                username: username.to_string(),
            })
    }

    pub fn change_master_password(&mut self, new_password: &str) -> Result<(), VaultError> {
        if new_password.is_empty() {
            return Err(VaultError::Validation(
                "New master password cannot be empty.".to_string(),
            ));
        }

        let current_path = get_encrypted_file_path(ENCRYPTED_FILENAME);
        if current_path.is_file() {
            version_manager::snapshot_current(&current_path)?;
        }

        let old_password = Zeroizing::new(self.manager.master_password().to_string());
        self.manager.set_master_password(new_password.to_string());

        if let Err(err) = self.manager.save_credentials() {
            self.manager.set_master_password(old_password.to_string());
            return Err(VaultError::from(err));
        }

        self.manager.format = VaultFormat::V2QuantumHardened;
        self.manager.needs_migration = false;
        Ok(())
    }

    pub fn list_versions(&self) -> Result<Vec<VersionInfo>, VaultError> {
        version_manager::list_versions().map_err(VaultError::from)
    }

    pub fn switch_version(&mut self, n: usize, version_password: &str) -> Result<(), VaultError> {
        if !(1..=MAX_VERSIONS).contains(&n) {
            return Err(VaultError::Validation(format!(
                "Version number must be between 1 and {}.",
                MAX_VERSIONS
            )));
        }

        let version_path = version_manager::get_version_file_path(n);
        if !version_path.is_file() {
            return Err(VaultError::FileNotFound(version_path));
        }

        // Validate and parse the target snapshot BEFORE modifying or snapshotting the live vault.
        let version_data = decryptor::decrypt_file(&version_path, version_password)?;
        let parser = CredentialFileParser::new(version_data.clone());
        let restored_creds = parser.parse_all()?;
        if restored_creds.is_empty() && !version_data.trim().is_empty() {
            return Err(VaultError::Corrupt(
                "Snapshot does not contain valid sekrets credential data".to_string(),
            ));
        }

        let normalized_jsonl = CredentialFileParser::try_serialize_to_jsonl(&restored_creds)?;

        let current_path = get_encrypted_file_path(ENCRYPTED_FILENAME);
        if current_path.is_file() {
            version_manager::snapshot_current(&current_path)?;
        }

        let current_master_password = self.manager.master_password().to_string();
        encryptor::encrypt_text(&normalized_jsonl, &current_master_password)?;

        self.manager = CredentialManager::from_parts(
            current_master_password,
            restored_creds,
            false,
            VaultFormat::V2QuantumHardened,
        );
        Ok(())
    }

    /// Decrypts an external `.enc` file (v1 or v2, legacy or JSONL) and imports its
    /// credentials into this unlocked vault in `Merge` or `Replace` mode, backing up the
    /// current vault first and preserving all credential timestamps & password history.
    pub fn import_file(
        &mut self,
        import_path: &Path,
        import_password: &str,
        mode: ImportMode,
    ) -> Result<ImportSummary, VaultError> {
        if !import_path.is_file() {
            return Err(VaultError::FileNotFound(import_path.to_path_buf()));
        }

        let (plaintext, source_format) =
            decryptor::decrypt_file_with_format(import_path, import_password)?;
        let parser = CredentialFileParser::new(plaintext.clone());
        let imported_map = parser.parse_all()?;
        if imported_map.is_empty() && !plaintext.trim().is_empty() {
            return Err(VaultError::Corrupt(
                "Import file doesn't contain valid sekrets data".to_string(),
            ));
        }

        let current_path = get_encrypted_file_path(ENCRYPTED_FILENAME);
        let backup_slot = if current_path.is_file() {
            Some(version_manager::snapshot_current(&current_path)?)
        } else {
            None
        };

        let previous_creds = self.manager.credentials.clone();
        let (imported, skipped_existing) = match mode {
            ImportMode::Merge => {
                let mut added = 0usize;
                let mut skipped = 0usize;
                for (key, cred) in imported_map {
                    if let std::collections::hash_map::Entry::Vacant(entry) =
                        self.manager.credentials.entry(key)
                    {
                        entry.insert(cred);
                        added += 1;
                    } else {
                        skipped += 1;
                    }
                }
                (added, skipped)
            }
            ImportMode::Replace => {
                let count = imported_map.len();
                self.manager.credentials = imported_map;
                (count, 0)
            }
        };

        if let Err(err) = self.manager.save_credentials() {
            self.manager.credentials = previous_creds;
            return Err(VaultError::from(err));
        }

        self.manager.format = VaultFormat::V2QuantumHardened;
        self.manager.needs_migration = false;

        Ok(ImportSummary {
            imported,
            skipped_existing,
            backup_slot,
            source_format,
        })
    }

    /// Imports an `.enc` file (v1 or v2) as the active vault (used before unlock when no
    /// vault exists yet or when replacing an existing vault file directly). Any existing
    /// `sekrets.enc` on disk is safely snapshotted to `versions/` first.
    pub fn import_as_new_vault(
        import_path: &Path,
        import_password: &str,
    ) -> Result<(Vault, ImportSummary), VaultError> {
        if !import_path.is_file() {
            return Err(VaultError::FileNotFound(import_path.to_path_buf()));
        }

        let (plaintext, source_format) =
            decryptor::decrypt_file_with_format(import_path, import_password)?;
        let parser = CredentialFileParser::new(plaintext.clone());
        let imported_map = parser.parse_all()?;
        if imported_map.is_empty() && !plaintext.trim().is_empty() {
            return Err(VaultError::Corrupt(
                "Import file doesn't contain valid sekrets data".to_string(),
            ));
        }

        let current_path = get_encrypted_file_path(ENCRYPTED_FILENAME);
        let backup_slot = if current_path.is_file() {
            Some(version_manager::snapshot_current(&current_path)?)
        } else {
            None
        };

        let imported = imported_map.len();
        let manager = CredentialManager::from_parts(
            import_password.to_string(),
            imported_map,
            false,
            VaultFormat::V2QuantumHardened,
        );
        manager.save_credentials()?;

        Ok((
            Vault { manager },
            ImportSummary {
                imported,
                skipped_existing: 0,
                backup_slot,
                source_format,
            },
        ))
    }

    /// Helper returning all keys affected by reuse (for quick UI highlight lookups).
    pub fn reused_keys(&self) -> HashSet<(String, String)> {
        self.health_summary().reused_keys
    }
}

#[cfg(test)]
mod tests;
