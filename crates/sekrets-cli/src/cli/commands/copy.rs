use std::{fs, path::Path};

use anyhow::{Context, Result};
use sekrets_core::{
    encryption::encryptor::ENCRYPTED_FILENAME, helpers::directories::get_encrypted_file_path,
    VaultError,
};

pub fn handle_copy(dest_dir: &str) -> Result<()> {
    let encrypted_filepath = get_encrypted_file_path(ENCRYPTED_FILENAME);
    if !encrypted_filepath.is_file() {
        return Err(VaultError::FileNotFound(encrypted_filepath).into());
    }

    let dest = Path::new(dest_dir);
    if dest_dir.trim().is_empty() || !dest.exists() || !dest.is_dir() {
        return Err(anyhow::anyhow!(
            "Destination directory does not exist or is not a directory: {}",
            dest_dir
        ));
    }

    let destination_path = dest.join(ENCRYPTED_FILENAME);
    fs::copy(&encrypted_filepath, &destination_path)
        .context("Failed to copy the encrypted file")?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&destination_path, fs::Permissions::from_mode(0o600))
            .context("Failed to set permissions on copied vault file")?;
    }

    println!("Encrypted file copied to: {}", destination_path.display());
    Ok(())
}
