use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use sekrets_core::encryption::decryptor::detect_file_format;
use sekrets_core::encryption::encryptor::{write_bytes_atomic, ENCRYPTED_FILENAME};
use sekrets_core::helpers::directories::{get_encrypted_file_path, set_custom_data_dir};
use sekrets_core::secrets::analytics::STALE_DAYS_THRESHOLD;
use sekrets_core::types::FileError;
use sekrets_core::{
    analyze_password, Credential, GeneratorOptions, ImportMode, PasswordGenerator, Vault,
    VaultError, VaultFormat,
};
use zeroize::Zeroizing;

uniffi::setup_scaffolding!();

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiError {
    #[error("No sekrets file found at {path}")]
    FileNotFound { path: String },
    #[error("Incorrect master password (or the file's contents have been altered)")]
    WrongPassword,
    #[error("Sekrets file is corrupt: {detail}")]
    Corrupt { detail: String },
    #[error("Unsupported vault format version {version}")]
    UnsupportedVersion { version: u8 },
    #[error("No credentials found for account '{account}'")]
    AccountNotFound { account: String },
    #[error("Credential already exists for '{account}' / '{username}'")]
    AccountAlreadyExists { account: String, username: String },
    #[error("No credentials found for '{account}' / '{username}'")]
    AccountWithUsernameNotFound { account: String, username: String },
    #[error("{detail}")]
    Validation { detail: String },
    #[error("I/O error: {detail}")]
    Io { detail: String },
}

impl From<VaultError> for FfiError {
    fn from(err: VaultError) -> Self {
        match err {
            VaultError::FileNotFound(path) => FfiError::FileNotFound {
                path: path.display().to_string(),
            },
            VaultError::WrongPassword => FfiError::WrongPassword,
            VaultError::Corrupt(detail) => FfiError::Corrupt { detail },
            VaultError::UnsupportedVersion(version) => FfiError::UnsupportedVersion { version },
            VaultError::AccountNotFound { account } => FfiError::AccountNotFound { account },
            VaultError::AccountAlreadyExists { account, username } => {
                FfiError::AccountAlreadyExists { account, username }
            }
            VaultError::AccountWithUsernameNotFound { account, username } => {
                FfiError::AccountWithUsernameNotFound { account, username }
            }
            VaultError::Validation(detail) => FfiError::Validation { detail },
            VaultError::Io(detail) => FfiError::Io { detail },
        }
    }
}

impl From<FileError> for FfiError {
    fn from(err: FileError) -> Self {
        VaultError::from(err).into()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiVaultFormat {
    V1LegacyAesGcm,
    V2QuantumHardened,
}

impl From<VaultFormat> for FfiVaultFormat {
    fn from(fmt: VaultFormat) -> Self {
        match fmt {
            VaultFormat::V1LegacyAesGcm => FfiVaultFormat::V1LegacyAesGcm,
            VaultFormat::V2QuantumHardened => FfiVaultFormat::V2QuantumHardened,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiImportMode {
    Merge,
    Replace,
}

impl From<FfiImportMode> for ImportMode {
    fn from(mode: FfiImportMode) -> Self {
        match mode {
            FfiImportMode::Merge => ImportMode::Merge,
            FfiImportMode::Replace => ImportMode::Replace,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiHealthFilter {
    All,
    Weak,
    Reused,
    Stale,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiHistoryEntry {
    pub password: String,
    pub ts_utc: String,
    pub formatted_local: String,
    pub relative_age: String,
    pub strength_score: u8,
    pub strength_label: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiCredential {
    pub account: String,
    pub username: String,
    pub password: String,
    pub ts_utc: String,
    pub formatted_local: String,
    pub relative_age: String,
    pub change_count: u32,
    pub history: Vec<FfiHistoryEntry>,
    pub strength_score: u8,
    pub strength_label: String,
    pub crack_time_display: String,
    pub reuse_count: u32,
    pub is_stale: bool,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiPasswordAnalysis {
    pub score: u8,
    pub label: String,
    pub crack_time_display: String,
    pub warning: Option<String>,
    pub suggestions: Vec<String>,
    pub length: u32,
    pub has_upper: bool,
    pub has_lower: bool,
    pub has_digit: bool,
    pub has_symbol: bool,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiVaultHealth {
    pub total: u32,
    pub strong_count: u32,
    pub fair_count: u32,
    pub weak_count: u32,
    pub reused_count: u32,
    pub reused_group_count: u32,
    pub stale_count: u32,
    pub health_score: u8,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiVersionInfo {
    pub number: u32,
    pub path: String,
    pub formatted_local: String,
    pub format: Option<FfiVaultFormat>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiImportSummary {
    pub imported: u32,
    pub skipped_existing: u32,
    pub backup_slot: Option<u32>,
    pub source_format: FfiVaultFormat,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiGeneratorOptions {
    pub length: u32,
    pub upper: bool,
    pub lower: bool,
    pub digits: bool,
    pub symbols: bool,
}

fn map_credential(vault: &Vault, cred: &Credential) -> FfiCredential {
    let analysis = analyze_password(&cred.password, &[&cred.account, &cred.username]);
    let reuse_count = vault.reuse_count_for(&cred.account, &cred.username) as u32;
    let is_stale = cred
        .age_days()
        .is_some_and(|days| days > STALE_DAYS_THRESHOLD);

    let history = cred
        .history
        .iter()
        .map(|entry| {
            let entry_analysis =
                analyze_password(&entry.password, &[&cred.account, &cred.username]);
            FfiHistoryEntry {
                password: entry.password.clone(),
                ts_utc: entry.ts.clone(),
                formatted_local: entry.format_ts_local(),
                relative_age: entry.format_relative_age(),
                strength_score: entry_analysis.score,
                strength_label: entry_analysis.label.to_string(),
            }
        })
        .collect();

    FfiCredential {
        account: cred.account.clone(),
        username: cred.username.clone(),
        password: cred.password.clone(),
        ts_utc: cred.ts.clone(),
        formatted_local: cred.format_ts_local(),
        relative_age: cred.format_relative_age(),
        change_count: cred.change_count() as u32,
        history,
        strength_score: analysis.score,
        strength_label: analysis.label.to_string(),
        crack_time_display: analysis.crack_time_display,
        reuse_count,
        is_stale,
    }
}

#[uniffi::export]
pub fn init_storage_dir(data_dir: String) -> Result<(), FfiError> {
    if data_dir.trim().is_empty() {
        return Err(FfiError::Validation {
            detail: "Storage directory cannot be empty.".to_string(),
        });
    }
    set_custom_data_dir(PathBuf::from(data_dir)).map_err(FfiError::from)
}

#[uniffi::export]
pub fn vault_exists() -> bool {
    Vault::locate().is_some()
}

#[uniffi::export]
pub fn vault_file_path() -> String {
    get_encrypted_file_path(ENCRYPTED_FILENAME)
        .display()
        .to_string()
}

#[uniffi::export]
pub fn detect_vault_format(path: String) -> Result<FfiVaultFormat, FfiError> {
    let fmt = detect_file_format(Path::new(&path))?;
    Ok(fmt.into())
}

#[uniffi::export]
pub fn analyze_password_ffi(password: String, user_inputs: Vec<String>) -> FfiPasswordAnalysis {
    let refs: Vec<&str> = user_inputs.iter().map(String::as_str).collect();
    let res = analyze_password(&password, &refs);
    FfiPasswordAnalysis {
        score: res.score,
        label: res.label.to_string(),
        crack_time_display: res.crack_time_display,
        warning: res.warning,
        suggestions: res.suggestions,
        length: res.length as u32,
        has_upper: res.has_upper,
        has_lower: res.has_lower,
        has_digit: res.has_digit,
        has_symbol: res.has_symbol,
    }
}

#[uniffi::export]
pub fn generate_password_ffi(options: FfiGeneratorOptions) -> String {
    PasswordGenerator::generate_with_options(GeneratorOptions {
        length: options.length as usize,
        upper: options.upper,
        lower: options.lower,
        digits: options.digits,
        symbols: options.symbols,
    })
}

#[uniffi::export]
pub fn create_vault(master_password: String) -> Result<Arc<FfiVaultSession>, FfiError> {
    let pw = Zeroizing::new(master_password);
    let vault = Vault::create(&pw)?;
    Ok(Arc::new(FfiVaultSession {
        vault: Mutex::new(vault),
    }))
}

#[uniffi::export]
pub fn unlock_vault(master_password: String) -> Result<Arc<FfiVaultSession>, FfiError> {
    let pw = Zeroizing::new(master_password);
    let vault = Vault::unlock(&pw)?;
    Ok(Arc::new(FfiVaultSession {
        vault: Mutex::new(vault),
    }))
}

#[uniffi::export]
pub fn import_as_new_vault_ffi(
    import_path: String,
    import_password: String,
) -> Result<Arc<FfiVaultSession>, FfiError> {
    let pw = Zeroizing::new(import_password);
    let (vault, _) = Vault::import_as_new_vault(Path::new(&import_path), &pw)?;
    Ok(Arc::new(FfiVaultSession {
        vault: Mutex::new(vault),
    }))
}

#[derive(uniffi::Object)]
pub struct FfiVaultSession {
    vault: Mutex<Vault>,
}

impl FfiVaultSession {
    fn lock_vault(&self) -> Result<std::sync::MutexGuard<'_, Vault>, FfiError> {
        self.vault.lock().map_err(|_| FfiError::Io {
            detail: "Vault session lock poisoned".to_string(),
        })
    }
}

#[uniffi::export]
impl FfiVaultSession {
    pub fn format(&self) -> FfiVaultFormat {
        self.vault
            .lock()
            .map(|v| v.format().into())
            .unwrap_or(FfiVaultFormat::V2QuantumHardened)
    }

    pub fn needs_crypto_upgrade(&self) -> bool {
        self.vault
            .lock()
            .map(|v| v.needs_crypto_upgrade())
            .unwrap_or(false)
    }

    pub fn needs_migration(&self) -> bool {
        self.vault
            .lock()
            .map(|v| v.needs_migration())
            .unwrap_or(false)
    }

    pub fn count(&self) -> u32 {
        self.vault.lock().map(|v| v.count() as u32).unwrap_or(0)
    }

    pub fn upgrade_to_v2(&self) -> Result<Option<u32>, FfiError> {
        let mut vault = self.lock_vault()?;
        let slot = vault.upgrade_to_v2()?;
        Ok(slot.map(|n| n as u32))
    }

    pub fn search(&self, query: String, filter: FfiHealthFilter) -> Vec<FfiCredential> {
        let Ok(vault) = self.vault.lock() else {
            return Vec::new();
        };
        let health = if filter == FfiHealthFilter::All {
            None
        } else {
            Some(vault.health_summary())
        };

        vault
            .search(&query)
            .into_iter()
            .filter(|cred| {
                let Some(ref h) = health else {
                    return true;
                };
                let key = (cred.account.clone(), cred.username.clone());
                match filter {
                    FfiHealthFilter::All => true,
                    FfiHealthFilter::Weak => h.weak_keys.contains(&key),
                    FfiHealthFilter::Reused => h.reused_keys.contains(&key),
                    FfiHealthFilter::Stale => h.stale_keys.contains(&key),
                }
            })
            .map(|cred| map_credential(&vault, cred))
            .collect()
    }

    pub fn get_credential(&self, account: String, username: String) -> Option<FfiCredential> {
        let vault = self.vault.lock().ok()?;
        vault
            .get(&account, &username)
            .map(|cred| map_credential(&vault, cred))
    }

    pub fn add_credential(
        &self,
        account: String,
        username: String,
        password: String,
    ) -> Result<(), FfiError> {
        let mut vault = self.lock_vault()?;
        let pw = Zeroizing::new(password);
        vault.add(&account, &username, &pw).map_err(FfiError::from)
    }

    pub fn rename_or_update_credential(
        &self,
        old_account: String,
        old_username: String,
        new_account: String,
        new_username: String,
        new_password: String,
    ) -> Result<(), FfiError> {
        let mut vault = self.lock_vault()?;
        let pw = Zeroizing::new(new_password);
        vault
            .rename_or_update(
                &old_account,
                &old_username,
                &new_account,
                &new_username,
                &pw,
            )
            .map_err(FfiError::from)
    }

    pub fn delete_credential(&self, account: String, username: String) -> Result<(), FfiError> {
        let mut vault = self.lock_vault()?;
        vault.delete(&account, &username).map_err(FfiError::from)
    }

    pub fn health_summary(&self) -> FfiVaultHealth {
        let Ok(vault) = self.vault.lock() else {
            return FfiVaultHealth {
                total: 0,
                strong_count: 0,
                fair_count: 0,
                weak_count: 0,
                reused_count: 0,
                reused_group_count: 0,
                stale_count: 0,
                health_score: 100,
            };
        };
        let h = vault.health_summary();
        FfiVaultHealth {
            total: h.total as u32,
            strong_count: h.strong_count as u32,
            fair_count: h.fair_count as u32,
            weak_count: h.weak_count as u32,
            reused_count: h.reused_keys.len() as u32,
            reused_group_count: h.reused_group_count as u32,
            stale_count: h.stale_keys.len() as u32,
            health_score: h.health_score,
        }
    }

    pub fn change_master_password(&self, new_password: String) -> Result<(), FfiError> {
        let mut vault = self.lock_vault()?;
        let pw = Zeroizing::new(new_password);
        vault.change_master_password(&pw).map_err(FfiError::from)
    }

    pub fn list_versions(&self) -> Result<Vec<FfiVersionInfo>, FfiError> {
        let vault = self.lock_vault()?;
        let versions = vault.list_versions()?;
        Ok(versions
            .into_iter()
            .map(|v| FfiVersionInfo {
                number: v.number as u32,
                path: v.path.display().to_string(),
                formatted_local: v.format_modified_local(),
                format: v.format.map(Into::into),
            })
            .collect())
    }

    pub fn switch_version(&self, number: u32, version_password: String) -> Result<(), FfiError> {
        let mut vault = self.lock_vault()?;
        let pw = Zeroizing::new(version_password);
        vault
            .switch_version(number as usize, &pw)
            .map_err(FfiError::from)
    }

    pub fn import_file(
        &self,
        import_path: String,
        import_password: String,
        mode: FfiImportMode,
    ) -> Result<FfiImportSummary, FfiError> {
        let mut vault = self.lock_vault()?;
        let pw = Zeroizing::new(import_password);
        let summary = vault.import_file(Path::new(&import_path), &pw, mode.into())?;
        Ok(FfiImportSummary {
            imported: summary.imported as u32,
            skipped_existing: summary.skipped_existing as u32,
            backup_slot: summary.backup_slot.map(|n| n as u32),
            source_format: summary.source_format.into(),
        })
    }

    pub fn export_encrypted_vault_copy(&self, dest_path: String) -> Result<(), FfiError> {
        let _vault = self.lock_vault()?;
        let current = get_encrypted_file_path(ENCRYPTED_FILENAME);
        if !current.is_file() {
            return Err(FfiError::FileNotFound {
                path: current.display().to_string(),
            });
        }
        let bytes = fs::read(&current).map_err(|e| FfiError::Io {
            detail: e.to_string(),
        })?;
        write_bytes_atomic(Path::new(&dest_path), &bytes).map_err(FfiError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sekrets_core::encryption::encryptor::encrypt_v1_for_test;
    use sekrets_core::helpers::directories::clear_custom_data_dir;
    use std::sync::Mutex as StdMutex;
    use tempfile::TempDir;

    static TEST_GUARD: StdMutex<()> = StdMutex::new(());

    #[test]
    fn ffi_session_full_lifecycle_including_v1_import_analytics_and_history() {
        let _guard = TEST_GUARD.lock().unwrap();
        let dir = TempDir::new().unwrap();
        init_storage_dir(dir.path().to_string_lossy().into_owned()).unwrap();

        assert!(!vault_exists());
        assert!(vault_file_path().contains("sekrets.enc"));

        let session = create_vault("StrongM@ster!123".to_string()).unwrap();
        assert!(vault_exists());
        assert_eq!(session.format(), FfiVaultFormat::V2QuantumHardened);
        assert_eq!(session.count(), 0);

        let generated = generate_password_ffi(FfiGeneratorOptions {
            length: 20,
            upper: true,
            lower: true,
            digits: true,
            symbols: true,
        });
        assert_eq!(generated.len(), 20);
        let analysis = analyze_password_ffi(generated.clone(), vec![]);
        assert!(analysis.score >= 3);

        session
            .add_credential("github".into(), "alice".into(), "weak".into())
            .unwrap();
        session
            .rename_or_update_credential(
                "github".into(),
                "alice".into(),
                "github".into(),
                "alice".into(),
                generated.clone(),
            )
            .unwrap();

        let cred = session
            .get_credential("github".into(), "alice".into())
            .unwrap();
        assert_eq!(cred.password, generated);
        assert_eq!(cred.change_count, 1);
        assert_eq!(cred.history.len(), 1);
        assert_eq!(cred.history[0].password, "weak");

        // Import a v1 .enc file via UniFFI
        let v1_dir = TempDir::new().unwrap();
        let v1_path = v1_dir.path().join("legacy.enc");
        encrypt_v1_for_test(
            "bank - username: bob, password: password",
            "old-v1-pw",
            &v1_path,
        )
        .unwrap();
        assert_eq!(
            detect_vault_format(v1_path.to_string_lossy().into_owned()).unwrap(),
            FfiVaultFormat::V1LegacyAesGcm
        );

        let summary = session
            .import_file(
                v1_path.to_string_lossy().into_owned(),
                "old-v1-pw".into(),
                FfiImportMode::Merge,
            )
            .unwrap();
        assert_eq!(summary.imported, 1);
        assert_eq!(summary.source_format, FfiVaultFormat::V1LegacyAesGcm);
        assert_eq!(session.count(), 2);

        let weak_only = session.search(String::new(), FfiHealthFilter::Weak);
        assert_eq!(weak_only.len(), 1);
        assert_eq!(weak_only[0].account, "bank");

        let health = session.health_summary();
        assert_eq!(health.total, 2);
        assert_eq!(health.weak_count, 1);

        let versions = session.list_versions().unwrap();
        assert_eq!(versions.len(), 1);

        let export_copy = v1_dir.path().join("exported.enc");
        session
            .export_encrypted_vault_copy(export_copy.to_string_lossy().into_owned())
            .unwrap();
        assert!(export_copy.is_file());

        drop(session);
        let unlocked = unlock_vault("StrongM@ster!123".to_string()).unwrap();
        assert_eq!(unlocked.count(), 2);

        clear_custom_data_dir();
    }
}
