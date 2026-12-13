use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

use tempfile::NamedTempFile;

use crate::encryption::decryptor::detect_file_format;
use crate::encryption::format::VaultFormat;
use crate::helpers::directories::{ensure_dir, get_versions_path};
use crate::secrets::credentials::format_system_time_local;
use crate::types::FileError;

pub const MAX_VERSIONS: usize = 5;

#[derive(Debug, Clone)]
pub struct VersionInfo {
    pub number: usize,
    pub path: PathBuf,
    pub modified: std::time::SystemTime,
    pub format: Option<VaultFormat>,
}

impl VersionInfo {
    /// The snapshot's modified time in the viewer's local timezone.
    pub fn format_modified_local(&self) -> String {
        format_system_time_local(self.modified)
    }
}

/// Get the path to a specific version file.
pub fn get_version_file_path(n: usize) -> PathBuf {
    get_versions_path().join(format!("sekrets.v{}.enc", n))
}

/// Snapshot the current encrypted file into the versions directory.
/// Stages into a `0600` temp file with `sync_all` BEFORE rotating so a failed copy never
/// deletes `v1`. Returns the version slot (`1..=MAX_VERSIONS`) written.
pub fn snapshot_current(current_file: &std::path::Path) -> Result<usize, FileError> {
    let versions_dir = get_versions_path();
    ensure_dir(&versions_dir)?;

    let bytes = fs::read(current_file).map_err(|e| FileError::FileReadError(e.to_string()))?;

    let mut temp = NamedTempFile::new_in(&versions_dir)
        .map_err(|e| FileError::FileWriteError(e.to_string()))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o600))
            .map_err(|e| FileError::FileWriteError(e.to_string()))?;
    }

    temp.write_all(&bytes)
        .map_err(|e| FileError::FileWriteError(e.to_string()))?;
    temp.as_file()
        .sync_all()
        .map_err(|e| FileError::FileWriteError(e.to_string()))?;

    let existing: Vec<usize> = (1..=MAX_VERSIONS)
        .filter(|i| versions_dir.join(format!("sekrets.v{}.enc", i)).exists())
        .collect();

    let target_slot = if existing.len() < MAX_VERSIONS {
        // Place newest snapshot strictly after the highest existing slot (compacting any gaps).
        if existing.is_empty() {
            1
        } else {
            let mut next_idx = 1;
            for slot in existing {
                if slot != next_idx {
                    let from = versions_dir.join(format!("sekrets.v{}.enc", slot));
                    let to = versions_dir.join(format!("sekrets.v{}.enc", next_idx));
                    fs::rename(&from, &to).map_err(|e| FileError::FileWriteError(e.to_string()))?;
                }
                next_idx += 1;
            }
            next_idx
        }
    } else {
        // Full: shift v2->v1 .. v5->v4 atomically via rename (never unlinks v1 before stage).
        for i in 2..=MAX_VERSIONS {
            let from = versions_dir.join(format!("sekrets.v{}.enc", i));
            let to = versions_dir.join(format!("sekrets.v{}.enc", i - 1));
            if from.exists() {
                fs::rename(&from, &to).map_err(|e| FileError::FileWriteError(e.to_string()))?;
            }
        }
        MAX_VERSIONS
    };

    let dest = versions_dir.join(format!("sekrets.v{}.enc", target_slot));
    temp.persist(&dest)
        .map_err(|e| FileError::FileWriteError(e.error.to_string()))?;

    #[cfg(unix)]
    {
        if let Ok(dir) = File::open(&versions_dir) {
            let _ = dir.sync_all();
        }
    }

    Ok(target_slot)
}

/// List all existing versions with their metadata and detected container format.
pub fn list_versions() -> Result<Vec<VersionInfo>, FileError> {
    let versions_dir = get_versions_path();
    let mut versions = Vec::new();

    for i in 1..=MAX_VERSIONS {
        let path = versions_dir.join(format!("sekrets.v{}.enc", i));
        match fs::metadata(&path) {
            Ok(metadata) => {
                let modified = metadata.modified().unwrap_or(std::time::UNIX_EPOCH);
                let format = detect_file_format(&path).ok();
                versions.push(VersionInfo {
                    number: i,
                    path,
                    modified,
                    format,
                });
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(FileError::FileReadError(err.to_string())),
        }
    }

    Ok(versions)
}

#[cfg(test)]
mod tests;
