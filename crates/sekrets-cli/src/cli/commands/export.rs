use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use anyhow::Result;
use sekrets_core::encryption::decryptor::decrypt_file;
use sekrets_core::encryption::encryptor::ENCRYPTED_FILENAME;
use sekrets_core::helpers::directories::get_encrypted_file_path;
use sekrets_core::VaultError;
use zeroize::Zeroizing;

use crate::interactive::try_prompt_user_password;

use super::util::{confirm_overwrite, map_file_error};

pub fn handle_export(output: &str) -> Result<()> {
    let encrypted_path = get_encrypted_file_path(ENCRYPTED_FILENAME);
    if !encrypted_path.is_file() {
        return Err(VaultError::FileNotFound(encrypted_path).into());
    }

    let output_path = Path::new(output);
    if output_path.exists() && !confirm_overwrite(output) {
        println!("Export cancelled.");
        return Ok(());
    }

    let password = Zeroizing::new(try_prompt_user_password()?);
    let plaintext =
        Zeroizing::new(decrypt_file(&encrypted_path, &password).map_err(map_file_error)?);

    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    let mut file = options.open(output_path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    file.write_all(plaintext.as_bytes())?;
    file.sync_all()?;

    println!("Exported secrets to {}", output);
    Ok(())
}
