use anyhow::Result;
use sekrets_core::{secrets::credential_manager::CredentialManager, VaultError};
use zeroize::Zeroizing;

use crate::{
    cli::commands::util::{
        check_and_migrate, map_file_error, needs_upgrade, open_credential_manager,
    },
    interactive::{try_interactive_mode, try_prompt_user_password},
};

pub fn handle_update(account: String, username: String) -> Result<()> {
    handle_update_with(account, username, check_and_migrate)
}

pub(crate) fn handle_update_with<F>(account: String, username: String, migrate_fn: F) -> Result<()>
where
    F: FnOnce(&CredentialManager) -> Result<bool>,
{
    let password = Zeroizing::new(try_prompt_user_password()?);
    let mut credential_manager = open_credential_manager(&password)?;

    let upgrade_required = needs_upgrade(&credential_manager);
    let migrated = migrate_fn(&credential_manager)?;
    if upgrade_required && !migrated {
        return Err(anyhow::anyhow!(
            "Migration declined; vault was not modified."
        ));
    }

    if let Some(cred) = credential_manager.find_creds(&account, &username) {
        println!(
            "Enter new password for account: {}, username: {}",
            account, username
        );

        let new_password = Zeroizing::new(try_interactive_mode()?);
        cred.update_pass(new_password.to_string());
        credential_manager
            .save_credentials()
            .map_err(map_file_error)?;
        println!("Password updated successfully!");
    } else {
        return Err(VaultError::AccountWithUsernameNotFound { account, username }.into());
    }

    Ok(())
}
