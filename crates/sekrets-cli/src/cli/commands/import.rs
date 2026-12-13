use std::path::Path;

use anyhow::Result;
use sekrets_core::{
    encryption::{decryptor, encryptor},
    helpers::directories::get_encrypted_file_path,
    secrets::{credential_file_parser::CredentialFileParser, version_manager},
    types::FileError,
    ImportMode, Vault, VaultError,
};
use zeroize::Zeroizing;

use super::util::prompt_password;

pub fn handle_import(file: &str, merge: bool) -> Result<()> {
    if merge {
        merge_or_init_from_enc_with(file, prompt_password, prompt_password)
    } else {
        handle_import_with(file, prompt_password, prompt_password)
    }
}

/// Non-destructively imports an existing `.enc` file into the active vault using
/// `ImportMode::Merge` (creating a backup snapshot first and skipping existing entries),
/// or initializes a new v2 JSONL vault when no active vault exists yet.
pub(crate) fn merge_or_init_from_enc_with<P1, P2>(
    file: &str,
    prompt_current_pass: P1,
    prompt_import_pass: P2,
) -> Result<()>
where
    P1: FnOnce() -> Result<Zeroizing<String>>,
    P2: FnOnce() -> Result<Zeroizing<String>>,
{
    let import_path = Path::new(file);
    if !import_path.is_file() {
        return Err(VaultError::FileNotFound(import_path.to_path_buf()).into());
    }

    if Vault::locate().is_some() {
        println!("Enter your current master password:");
        let current_password = prompt_current_pass()?;
        let mut vault = Vault::unlock(&current_password)?;

        println!("Enter the password for the import file:");
        let import_password = prompt_import_pass()?;
        let summary = vault.import_file(import_path, &import_password, ImportMode::Merge)?;

        if let Some(slot) = summary.backup_slot {
            println!("Current file backed up to versions/sekrets.v{}.enc.", slot);
        }
        println!(
            "Merge import complete! Imported {} credential(s) ({} existing kept) from {} vault into Quantum-Hardened v2.",
            summary.imported,
            summary.skipped_existing,
            summary.source_format.short_label()
        );
    } else {
        println!("Enter the password for the import file:");
        let import_password = prompt_import_pass()?;
        let (_vault, summary) = Vault::import_as_new_vault(import_path, &import_password)?;

        println!(
            "Migration import successful! Initialized Quantum-Hardened v2 vault with {} credential(s) from {} vault.",
            summary.imported,
            summary.source_format.short_label()
        );
    }

    Ok(())
}

pub(crate) fn handle_import_with<P1, P2>(
    file: &str,
    prompt_current_pass: P1,
    prompt_import_pass: P2,
) -> Result<()>
where
    P1: FnOnce() -> Result<Zeroizing<String>>,
    P2: FnOnce() -> Result<Zeroizing<String>>,
{
    let import_path = Path::new(file);
    if !import_path.is_file() {
        return Err(VaultError::FileNotFound(import_path.to_path_buf()).into());
    }

    let current_enc_path = get_encrypted_file_path(encryptor::ENCRYPTED_FILENAME);
    let current_password = if current_enc_path.is_file() {
        let existing_len = std::fs::metadata(&current_enc_path)
            .map(|m| m.len())
            .unwrap_or(0);
        if existing_len == 0 {
            eprintln!(
                "Warning: existing vault at {} is empty; it will be backed up before importing.",
                current_enc_path.display()
            );
            None
        } else {
            println!("Enter your current master password:");
            let pass = prompt_current_pass()?;
            match decryptor::decrypt_file_with_format(&current_enc_path, &pass) {
                Ok(_) => Some(pass),
                Err(FileError::AuthenticationFailed(_)) => {
                    return Err(VaultError::WrongPassword.into());
                }
                Err(
                    err @ (FileError::CorruptFile(_)
                    | FileError::InvalidCiphertext(_)
                    | FileError::DecryptionError(_)
                    | FileError::UnsupportedFormatVersion(_)),
                ) => {
                    eprintln!(
                        "Warning: existing vault could not be decrypted ({}). It will be backed up before importing.",
                        VaultError::from(err)
                    );
                    None
                }
                Err(other) => return Err(VaultError::from(other).into()),
            }
        }
    } else {
        None
    };

    println!("Enter the password for the import file:");
    let import_password = prompt_import_pass()?;

    let (import_data, source_format) =
        decryptor::decrypt_file_with_format(import_path, &import_password)
            .map_err(VaultError::from)?;
    let import_data = Zeroizing::new(import_data);

    let parser = CredentialFileParser::new(import_data.to_string());
    let credentials = parser.parse_all().map_err(VaultError::from)?;
    if credentials.is_empty() && !import_data.trim().is_empty() {
        return Err(VaultError::Corrupt(
            "Import file doesn't contain valid sekrets data".to_string(),
        )
        .into());
    }

    let imported_count = credentials.len();
    let final_data = Zeroizing::new(
        CredentialFileParser::try_serialize_to_jsonl(&credentials).map_err(VaultError::from)?,
    );

    if current_enc_path.is_file() {
        let slot =
            version_manager::snapshot_current(&current_enc_path).map_err(VaultError::from)?;
        println!("Current file backed up to versions/sekrets.v{}.enc.", slot);
    }

    let encrypt_password = current_password
        .as_deref()
        .map_or(import_password.as_str(), |v| v.as_str());
    encryptor::encrypt_text(&final_data, encrypt_password).map_err(VaultError::from)?;

    println!(
        "Import successful! Imported {} credential(s) from {} vault.",
        imported_count,
        source_format.short_label()
    );

    Ok(())
}
