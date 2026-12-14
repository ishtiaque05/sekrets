use anyhow::Result;
use sekrets_core::{
    encryption::{decryptor, encryptor},
    helpers::directories::get_encrypted_file_path,
    secrets::{
        credential_file_parser::CredentialFileParser,
        version_manager::{self, MAX_VERSIONS},
    },
    VaultError, VaultFormat,
};
use zeroize::Zeroizing;

use super::util::prompt_password;

pub fn handle_version(list: bool, switch: Option<usize>) -> Result<()> {
    if list {
        return list_versions();
    }

    if let Some(n) = switch {
        return switch_version(n);
    }

    Err(anyhow::anyhow!(
        "Use --list to show versions or --switch <n> to restore a version"
    ))
}

fn list_versions() -> Result<()> {
    let versions = version_manager::list_versions().map_err(VaultError::from)?;

    if versions.is_empty() {
        println!("No versions found.");
        return Ok(());
    }

    println!("Versions:");
    for v in &versions {
        let badge = match v.format {
            Some(fmt) => format!("[{}]", fmt.short_label()),
            None => "[unknown]".to_string(),
        };
        println!("  v{}  {}  {}", v.number, badge, v.format_modified_local());
    }

    Ok(())
}

fn switch_version(n: usize) -> Result<()> {
    switch_version_with(n, prompt_password, prompt_password)
}

pub(crate) fn switch_version_with<P1, P2>(
    n: usize,
    prompt_version_pass: P1,
    prompt_current_pass: P2,
) -> Result<()>
where
    P1: FnOnce() -> Result<Zeroizing<String>>,
    P2: FnOnce() -> Result<Zeroizing<String>>,
{
    if !(1..=MAX_VERSIONS).contains(&n) {
        return Err(VaultError::Validation(format!(
            "Version number must be between 1 and {}.",
            MAX_VERSIONS
        ))
        .into());
    }

    let version_path = version_manager::get_version_file_path(n);
    if !version_path.is_file() {
        return Err(anyhow::anyhow!("Version v{} does not exist", n));
    }

    // Decrypt, verify, and parse target snapshot BEFORE mutating anything on disk.
    println!("Enter the password for version v{}:", n);
    let version_password = prompt_version_pass()?;

    let (version_data, source_format) =
        decryptor::decrypt_file_with_format(&version_path, &version_password)
            .map_err(VaultError::from)?;
    let version_data = Zeroizing::new(version_data);

    let parser = CredentialFileParser::new(version_data.to_string());
    let restored_creds = parser.parse_all().map_err(VaultError::from)?;
    if restored_creds.is_empty() && !version_data.trim().is_empty() {
        return Err(VaultError::Corrupt(format!(
            "Version v{} does not contain valid sekrets credential data",
            n
        ))
        .into());
    }

    let normalized_jsonl = Zeroizing::new(
        CredentialFileParser::try_serialize_to_jsonl(&restored_creds).map_err(VaultError::from)?,
    );

    // Verify current master password against the existing vault (if one exists) BEFORE snapshotting.
    let current_path = get_encrypted_file_path(encryptor::ENCRYPTED_FILENAME);
    let current_password = if current_path.is_file() {
        println!("Enter your current master password (to re-encrypt):");
        let pass = prompt_current_pass()?;
        decryptor::decrypt_file_with_format(&current_path, &pass).map_err(VaultError::from)?;
        pass
    } else {
        println!("Enter a master password to encrypt the restored vault:");
        let pass = prompt_current_pass()?;
        if pass.is_empty() {
            return Err(
                VaultError::Validation("Master password cannot be empty.".to_string()).into(),
            );
        }
        pass
    };

    if current_path.is_file() {
        println!("Backing up current file...");
        let slot = version_manager::snapshot_current(&current_path).map_err(VaultError::from)?;
        println!("Current vault backed up to versions/sekrets.v{}.enc.", slot);
    }

    encryptor::encrypt_text(&normalized_jsonl, &current_password).map_err(VaultError::from)?;

    println!(
        "Switched to version v{} (restored from {} as {}).",
        n,
        source_format.short_label(),
        VaultFormat::V2QuantumHardened.label()
    );

    Ok(())
}
