use std::path::Path;

use anyhow::Result;
use sekrets_core::{
    encryption::encryptor::{self, ENCRYPTED_FILENAME},
    helpers::directories::get_encrypted_file_path,
    secrets::version_manager,
};
use zeroize::Zeroizing;

use crate::{cli::commands::util::map_file_error, interactive::try_prompt_user_password};

pub fn handle_encrypt(file: &str) -> Result<()> {
    println!("Encrypting file: {}", file);

    let input_path = Path::new(file);
    if !input_path.is_file() {
        return Err(anyhow::anyhow!(
            "Failed to read file: {} (does not exist or is not a regular file)",
            file
        ));
    }
    // Verify readability before prompting or snapshotting the existing vault.
    std::fs::File::open(input_path)
        .map_err(|e| anyhow::anyhow!("Failed to read file: {}: {}", file, e))?;

    let password = Zeroizing::new(try_prompt_user_password()?);
    if password.is_empty() {
        return Err(anyhow::anyhow!("Master password cannot be empty."));
    }

    let current_path = get_encrypted_file_path(ENCRYPTED_FILENAME);
    if current_path.is_file() {
        let slot = version_manager::snapshot_current(&current_path).map_err(map_file_error)?;
        println!("Existing vault backed up to versions/sekrets.v{}.enc", slot);
    }

    let encrypted_file = encryptor::encrypt_file(input_path, &password).map_err(map_file_error)?;

    println!("Encrypted file created: {}", encrypted_file);
    Ok(())
}
