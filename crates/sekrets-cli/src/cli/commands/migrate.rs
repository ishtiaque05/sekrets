use anyhow::Result;
use sekrets_core::{
    encryption::encryptor::ENCRYPTED_FILENAME, helpers::directories::get_encrypted_file_path,
    Vault, VaultError,
};
use zeroize::Zeroizing;

use super::{import, util::prompt_password};

/// Safely migrates an active vault (or merges/imports an external `.enc` file) to
/// Quantum-Hardened v2 JSONL format, always creating a backup snapshot first.
pub fn handle_migrate(file: Option<&str>) -> Result<()> {
    match file {
        Some(path) => import::merge_or_init_from_enc_with(path, prompt_password, prompt_password),
        None => migrate_active_vault_with(prompt_password),
    }
}

pub(crate) fn migrate_active_vault_with<P>(prompt_pass: P) -> Result<()>
where
    P: FnOnce() -> Result<Zeroizing<String>>,
{
    let Some(vault_path) = Vault::locate() else {
        eprintln!(
            "No active vault found. Pass `sekrets migrate -f <path.enc>` to import and migrate an existing .enc file."
        );
        return Err(VaultError::FileNotFound(get_encrypted_file_path(ENCRYPTED_FILENAME)).into());
    };

    println!("Enter master password for {}:", vault_path.display());
    let password = prompt_pass()?;

    let mut vault = match Vault::unlock(&password) {
        Ok(v) => v,
        Err(VaultError::UnsupportedVersion(ver)) => {
            eprintln!(
                "Version mismatch: {} uses vault format v{}, which is newer than this sekrets binary supports.",
                vault_path.display(),
                ver
            );
            eprintln!(
                "Update sekrets (`sekrets --update` or your package manager) or inspect older backups with `sekrets version --list`."
            );
            return Err(VaultError::UnsupportedVersion(ver).into());
        }
        Err(err) => return Err(err.into()),
    };

    let format_label = vault.format().label();
    let payload_label = if vault.needs_migration() {
        "legacy flat-text payload"
    } else {
        "JSONL payload"
    };

    if !vault.needs_crypto_upgrade() && !vault.needs_migration() {
        println!(
            "Vault is already using {} ({}); no migration needed.",
            format_label, payload_label
        );
        return Ok(());
    }

    println!(
        "Migrating vault from {} ({}) to Quantum-Hardened v2 (JSONL)...",
        format_label, payload_label
    );
    match vault.upgrade_to_v2()? {
        Some(slot) => println!(
            "Migration complete! Backup saved to versions/sekrets.v{}.enc.",
            slot
        ),
        None => println!("Vault is already up to date."),
    }

    Ok(())
}
