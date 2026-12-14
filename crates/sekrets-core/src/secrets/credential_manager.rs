use std::collections::BTreeSet;
use std::fmt;

use zeroize::Zeroize;

use crate::{
    encryption::{self, decryptor, encryptor, format::VaultFormat},
    helpers::directories::get_encrypted_file_path,
    secrets::{
        credential_file_parser::{CredentialFileParser, CredentialHashMap},
        credentials::Credential,
    },
    types::{CredentialError, FileError},
};

#[derive(Clone)]
pub struct CredentialManager {
    master_password: String,
    pub credentials: CredentialHashMap,
    pub needs_migration: bool,
    pub format: VaultFormat,
}

impl fmt::Debug for CredentialManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CredentialManager")
            .field("master_password", &"[REDACTED]")
            .field("credentials_count", &self.credentials.len())
            .field("needs_migration", &self.needs_migration)
            .field("format", &self.format)
            .finish()
    }
}

impl Drop for CredentialManager {
    fn drop(&mut self) {
        self.master_password.zeroize();
    }
}

impl CredentialManager {
    pub fn from_parts(
        master_password: String,
        credentials: CredentialHashMap,
        needs_migration: bool,
        format: VaultFormat,
    ) -> Self {
        Self {
            master_password,
            credentials,
            needs_migration,
            format,
        }
    }

    pub fn new(master_password: String) -> Result<Self, FileError> {
        let encrypted_filepath = get_encrypted_file_path(encryption::encryptor::ENCRYPTED_FILENAME);
        let (decrypted_data, format) =
            decryptor::decrypt_file_with_format(&encrypted_filepath, &master_password)?;
        let parser = CredentialFileParser::new(decrypted_data);
        let needs_migration = parser.is_legacy_format();
        let credentials = parser.parse_all()?;

        Ok(Self {
            master_password,
            credentials,
            needs_migration,
            format,
        })
    }

    pub fn find_creds(&mut self, account: &str, username: &str) -> Option<&mut Credential> {
        self.credentials
            .get_mut(&(account.to_string(), username.to_string()))
    }

    pub fn find_any_creds_with(
        &self,
        username: Option<String>,
        account: String,
    ) -> Result<Vec<Credential>, CredentialError> {
        if let Some(ref uname) = username {
            if let Some(credential) = self.credentials.get(&(account.clone(), uname.clone())) {
                return Ok(vec![credential.clone()]);
            } else {
                return Err(CredentialError::AccountWithUsernameNotFound(
                    account,
                    uname.clone(),
                ));
            }
        }

        let needle = account.to_lowercase();
        let mut matching_credentials: Vec<Credential> = self
            .credentials
            .iter()
            .filter_map(|((acct, _), credential)| {
                if acct.to_lowercase().contains(&needle) {
                    Some(credential.clone())
                } else {
                    None
                }
            })
            .collect();

        if matching_credentials.is_empty() {
            return Err(CredentialError::AccountNotFound(account));
        }

        matching_credentials.sort_by(|a, b| {
            a.account
                .to_lowercase()
                .cmp(&b.account.to_lowercase())
                .then_with(|| a.username.to_lowercase().cmp(&b.username.to_lowercase()))
        });

        Ok(matching_credentials)
    }

    pub fn find_all_by_account(&self, account: &str) -> Vec<String> {
        let needle = account.to_lowercase();
        let unique: BTreeSet<String> = self
            .credentials
            .keys()
            .filter_map(|(a, _)| {
                if a.to_lowercase().contains(&needle) {
                    Some(a.to_string())
                } else {
                    None
                }
            })
            .collect();
        unique.into_iter().collect()
    }

    pub fn save_credentials(&self) -> Result<(), FileError> {
        let updated_data = CredentialFileParser::try_serialize_to_jsonl(&self.credentials)?;
        encryptor::encrypt_text(&updated_data, &self.master_password)?;
        Ok(())
    }

    /// Perform migration: snapshot old file as backup version, save in new JSONL/v2 format.
    pub fn migrate(&self) -> Result<Option<usize>, FileError> {
        use crate::secrets::version_manager;

        let current_path = get_encrypted_file_path(encryption::encryptor::ENCRYPTED_FILENAME);
        let slot = if current_path.exists() {
            Some(version_manager::snapshot_current(&current_path)?)
        } else {
            None
        };

        self.save_credentials()?;
        Ok(slot)
    }

    pub fn master_password(&self) -> &str {
        &self.master_password
    }

    pub fn set_master_password(&mut self, new_password: String) {
        self.master_password.zeroize();
        self.master_password = new_password;
    }
}

#[cfg(test)]
mod tests;
