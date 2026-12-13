use std::collections::HashMap;
use std::fmt;

use zeroize::Zeroize;

use crate::secrets::credentials::Credential;
use crate::types::FileError;

pub type CredentialHashMap = HashMap<(String, String), Credential>;

#[derive(Default)]
pub struct CredentialFileParser {
    pub decrypted_data: String,
}

impl fmt::Debug for CredentialFileParser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CredentialFileParser")
            .field("decrypted_data_len", &self.decrypted_data.len())
            .finish()
    }
}

impl Drop for CredentialFileParser {
    fn drop(&mut self) {
        self.decrypted_data.zeroize();
    }
}

impl CredentialFileParser {
    pub fn new(decrypted_data: String) -> Self {
        Self { decrypted_data }
    }

    /// Returns true if the data is in the old flat-text format.
    /// JSONL format starts with '{', legacy format does not.
    pub fn is_legacy_format(&self) -> bool {
        let trimmed = self.decrypted_data.trim();
        if trimmed.is_empty() {
            return false;
        }
        !trimmed.starts_with('{')
    }

    /// Parses credentials strictly for JSONL payloads (returning [`FileError::CorruptFile`]
    /// if a non-empty JSONL line fails to deserialize so corrupt records are never silently
    /// dropped on save) and permissively for legacy flat-text payloads.
    pub fn parse_all(&self) -> Result<CredentialHashMap, FileError> {
        if self.decrypted_data.trim().is_empty() {
            return Ok(HashMap::new());
        }

        if self.is_legacy_format() {
            Ok(self.parse_legacy())
        } else {
            self.parse_jsonl_strict()
        }
    }

    pub fn get_all_credentials(&self) -> CredentialHashMap {
        if self.decrypted_data.trim().is_empty() {
            return HashMap::new();
        }

        if self.is_legacy_format() {
            self.parse_legacy()
        } else {
            self.parse_jsonl_strict().unwrap_or_default()
        }
    }

    fn parse_jsonl_strict(&self) -> Result<CredentialHashMap, FileError> {
        let mut credentials_map: CredentialHashMap = HashMap::new();

        for (idx, line) in self.decrypted_data.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let cred = serde_json::from_str::<Credential>(line).map_err(|err| {
                FileError::CorruptFile(format!(
                    "malformed credential record on line {}: {}",
                    idx + 1,
                    err
                ))
            })?;
            credentials_map.insert((cred.account.clone(), cred.username.clone()), cred);
        }

        Ok(credentials_map)
    }

    fn parse_legacy(&self) -> CredentialHashMap {
        let mut credentials_map: CredentialHashMap = HashMap::new();

        for line in self.decrypted_data.lines() {
            let line = line.trim();
            if let Some((account, credentials_part)) = line.split_once(" - ") {
                let (username, password) = if let Some((user_part, pass_part)) =
                    credentials_part.split_once(", password:")
                {
                    let uname = user_part
                        .strip_prefix("username:")
                        .map(|s| s.trim())
                        .unwrap_or("")
                        .to_string();
                    let pass = pass_part.trim().to_string();
                    (uname, pass)
                } else {
                    (String::new(), String::new())
                };

                if !account.is_empty() && !username.is_empty() && !password.is_empty() {
                    credentials_map.insert(
                        (account.to_string(), username.to_string()),
                        Credential::new(account.to_string(), username, password),
                    );
                }
            }
        }

        credentials_map
    }

    /// Deterministically serializes credentials to JSONL format (one JSON object per line),
    /// returning an error instead of panicking on failure.
    pub fn try_serialize_to_jsonl(credentials: &CredentialHashMap) -> Result<String, FileError> {
        let mut sorted: Vec<&Credential> = credentials.values().collect();
        sorted.sort_by(|a, b| {
            a.account
                .to_lowercase()
                .cmp(&b.account.to_lowercase())
                .then_with(|| a.username.to_lowercase().cmp(&b.username.to_lowercase()))
                .then_with(|| a.account.cmp(&b.account))
                .then_with(|| a.username.cmp(&b.username))
        });

        let mut lines = Vec::with_capacity(sorted.len());
        for cred in sorted {
            let json = serde_json::to_string(cred).map_err(|err| {
                FileError::FileWriteError(format!("Failed to serialize credential: {}", err))
            })?;
            lines.push(json);
        }
        Ok(lines.join("\n"))
    }

    /// Serialize a `CredentialHashMap` to deterministically ordered JSONL format.
    pub fn serialize_to_jsonl(credentials: &CredentialHashMap) -> String {
        Self::try_serialize_to_jsonl(credentials).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
