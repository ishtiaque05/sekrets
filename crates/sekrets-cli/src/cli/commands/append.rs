use anyhow::Result;
use sekrets_core::{
    encryption::encryptor::ENCRYPTED_FILENAME,
    helpers::directories::get_encrypted_file_path,
    secrets::{
        credential_file_parser::CredentialHashMap, credential_manager::CredentialManager,
        credentials::Credential,
    },
};
use zeroize::Zeroizing;

use crate::{
    cli::commands::util::{
        check_and_migrate, confirm_interactive_pass_mode, is_yes, map_file_error, needs_upgrade,
        open_credential_manager,
    },
    interactive::{try_interactive_mode, try_prompt_user_password},
};

pub fn handle_append(accounts: &[String], usernames: &[String]) -> Result<()> {
    handle_append_with(accounts, usernames, check_and_migrate)
}

pub(crate) fn handle_append_with<F>(
    accounts: &[String],
    usernames: &[String],
    migrate_fn: F,
) -> Result<()>
where
    F: FnOnce(&CredentialManager) -> Result<bool>,
{
    if accounts.len() != usernames.len() {
        return Err(anyhow::anyhow!("Mismatched accounts and usernames"));
    }

    let encrypted_filepath = get_encrypted_file_path(ENCRYPTED_FILENAME);
    if !encrypted_filepath.is_file() {
        return Err(anyhow::anyhow!(
            "{} does not exist! Encrypt file first",
            encrypted_filepath.display()
        ));
    }

    let master_pass = Zeroizing::new(try_prompt_user_password()?);
    let mut credential_manager = open_credential_manager(&master_pass)?;

    let upgrade_required = needs_upgrade(&credential_manager);
    let migrated = migrate_fn(&credential_manager)?;
    if upgrade_required && !migrated {
        return Err(anyhow::anyhow!(
            "Migration declined; vault was not modified."
        ));
    }

    let mut changed = false;
    for (account, username) in accounts.iter().zip(usernames.iter()) {
        let key = (account.clone(), username.clone());

        if let Some(existing_cred) = credential_manager.credentials.get_mut(&key) {
            println!(
                "Credential already exists for account: {}, username: {}",
                account, username
            );
            println!("Do you want to update the password? (y/n): ");

            let response = confirm_interactive_pass_mode()?;
            if is_yes(&response) {
                println!(
                    "Enter new password for account: {}, username: {}",
                    account, username
                );

                let new_pass = Zeroizing::new(try_interactive_mode()?);
                existing_cred.update_pass(new_pass.to_string());
                changed = true;

                println!("✅ Password updated successfully!");
            } else {
                println!(
                    "Password update skipped for account {}, username: {}",
                    account, username
                );
            }
        } else {
            add_new_creds(account, username, &mut credential_manager.credentials)?;
            changed = true;
        }
    }

    if changed {
        credential_manager
            .save_credentials()
            .map_err(map_file_error)?;
        println!("✅ Changes successfully saved!");
    } else {
        println!("No changes made.");
    }

    Ok(())
}

fn add_new_creds(
    account: &str,
    username: &str,
    new_credentials: &mut CredentialHashMap,
) -> Result<()> {
    println!(
        "Adding new credential for account: {}, username: {}",
        account, username
    );
    let password = Zeroizing::new(try_interactive_mode()?);

    new_credentials.insert(
        (account.to_string(), username.to_string()),
        Credential::new(
            account.to_string(),
            username.to_string(),
            password.to_string(),
        ),
    );
    Ok(())
}
