use std::io::Write;

use anyhow::Result;
use sekrets_core::{
    secrets::credential_manager::CredentialManager, types::FileError, VaultError, VaultFormat,
};
use zeroize::Zeroizing;

pub fn is_yes(input: &str) -> bool {
    matches!(input.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

/// Converts [`FileError`] into user-facing [`VaultError`] for auth/corruption/format
/// errors while preserving [`FileError::FileReadError`] and other I/O errors directly.
pub fn map_file_error(err: FileError) -> anyhow::Error {
    match err {
        FileError::AuthenticationFailed(_) => VaultError::WrongPassword.into(),
        FileError::CorruptFile(msg)
        | FileError::InvalidCiphertext(msg)
        | FileError::DecryptionError(msg) => VaultError::Corrupt(msg).into(),
        FileError::UnsupportedFormatVersion(ver) => VaultError::UnsupportedVersion(ver).into(),
        other => anyhow::Error::from(other),
    }
}

pub fn open_credential_manager(master_password: &str) -> Result<CredentialManager> {
    CredentialManager::new(master_password.to_string()).map_err(map_file_error)
}

pub fn needs_upgrade(manager: &CredentialManager) -> bool {
    manager.needs_migration || manager.format == VaultFormat::V1LegacyAesGcm
}

/// Prompt for a password, returning it wrapped in [`Zeroizing`].
/// Test-mode environment overrides are gated behind [`sekrets_core::is_test_mode_allowed()`].
pub fn prompt_password() -> Result<Zeroizing<String>> {
    if sekrets_core::is_test_mode_allowed()
        && (cfg!(test)
            || std::env::var("TEST_MODE").is_ok()
            || std::env::var("USER_TEST_PASS").is_ok())
    {
        return Ok(Zeroizing::new(
            std::env::var("USER_TEST_PASS").unwrap_or_else(|_| "foo".to_string()),
        ));
    }

    std::io::stdout().flush()?;
    Ok(Zeroizing::new(rpassword::read_password()?))
}

/// Check if payload migration or v1 -> v2 crypto upgrade is needed and prompt user.
/// Returns `Ok(true)` if migration was performed, `Ok(false)` if not needed or declined.
pub fn check_and_migrate(manager: &CredentialManager) -> Result<bool> {
    check_and_migrate_with(manager, || {
        if sekrets_core::is_test_mode_allowed()
            && (cfg!(test) || std::env::var("TEST_MODE").is_ok())
        {
            return Ok("y".to_string());
        }

        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        Ok(input)
    })
}

pub(crate) fn check_and_migrate_with<F>(
    manager: &CredentialManager,
    read_response: F,
) -> Result<bool>
where
    F: FnOnce() -> Result<String>,
{
    let needs_payload_migration = manager.needs_migration;
    let needs_crypto_upgrade = manager.format == VaultFormat::V1LegacyAesGcm;
    if !needs_payload_migration && !needs_crypto_upgrade {
        return Ok(false);
    }

    match (needs_payload_migration, needs_crypto_upgrade) {
        (true, true) => println!(
            "Your sekrets vault uses legacy flat-text credentials and {} encryption. \
             It will be upgraded to JSONL format with {} encryption.",
            VaultFormat::V1LegacyAesGcm.label(),
            VaultFormat::V2QuantumHardened.label(),
        ),
        (false, true) => println!(
            "Your sekrets vault uses {} encryption. It will be upgraded to {} encryption.",
            VaultFormat::V1LegacyAesGcm.label(),
            VaultFormat::V2QuantumHardened.label(),
        ),
        (true, false) => println!(
            "Your sekrets file uses legacy flat-text format. It will be upgraded to JSONL format."
        ),
        (false, false) => unreachable!(),
    }

    println!("A backup of your current file will be saved before migrating.");
    print!("Proceed? (y/n): ");
    std::io::stdout().flush()?;

    let response = read_response()?;
    if is_yes(&response) {
        let slot = manager.migrate().map_err(map_file_error)?;
        match slot {
            Some(n) => println!(
                "Migration complete. Backup saved to versions/sekrets.v{}.enc",
                n
            ),
            None => println!("Migration complete."),
        }
        Ok(true)
    } else {
        println!("Migration cancelled. Some features may not work correctly.");
        Ok(false)
    }
}

pub fn confirm_interactive_pass_mode() -> Result<String> {
    if sekrets_core::is_test_mode_allowed() {
        if let Ok(val) = std::env::var("TEST_PASSWORD_INTERACTIVE") {
            return Ok(val.trim().to_lowercase());
        }
    }

    let mut response = String::new();
    std::io::stdin().read_line(&mut response)?;
    Ok(response.trim().to_lowercase())
}

pub fn confirm_overwrite(path: &str) -> bool {
    if sekrets_core::is_test_mode_allowed() {
        if let Ok(response) = std::env::var("TEST_CONFIRM_OVERWRITE") {
            return is_yes(&response);
        }
    }

    print!("File '{}' already exists. Overwrite? [y/N]: ", path);
    let _ = std::io::stdout().flush();
    let mut response = String::new();
    if std::io::stdin().read_line(&mut response).is_err() {
        return false;
    }
    is_yes(&response)
}
