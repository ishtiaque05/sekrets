use dirs::{config_dir, data_dir, home_dir};
#[cfg(any(test, feature = "test-utils"))]
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

#[cfg(any(test, feature = "test-utils"))]
use tempfile::TempDir;

use crate::types::FileError;

static CUSTOM_DATA_DIR: RwLock<Option<PathBuf>> = RwLock::new(None);

/// Configures an explicit application data directory (for sandboxed mobile targets such
/// as Android `filesDir` or iOS `Application Support`) where `encrypted/` and `versions/`
/// will be stored.
pub fn set_custom_data_dir(dir: PathBuf) -> Result<(), FileError> {
    ensure_dir(&dir)?;
    let mut guard = CUSTOM_DATA_DIR
        .write()
        .map_err(|_| FileError::FileWriteError("Failed to lock custom data dir".to_string()))?;
    *guard = Some(dir);
    Ok(())
}

fn custom_data_dir() -> Option<PathBuf> {
    CUSTOM_DATA_DIR.read().ok().and_then(|g| g.clone())
}

#[cfg(any(test, feature = "test-utils"))]
pub fn clear_custom_data_dir() {
    if let Ok(mut guard) = CUSTOM_DATA_DIR.write() {
        *guard = None;
    }
}

#[cfg(any(test, feature = "test-utils"))]
thread_local! {
    static TEST_TEMP_DIR: RefCell<TempDir> = RefCell::new(TempDir::new()
        .expect("Failed to create a test temp directory"));
}

/// Resolves a base directory, preferring the platform-specific location, then
/// `$HOME/<relative>`, then `<relative>` under the process working directory.
fn resolve_base_dir(
    platform_dir: Option<PathBuf>,
    home: Option<PathBuf>,
    relative: &str,
) -> PathBuf {
    platform_dir
        .or_else(|| home.map(|h| h.join(relative)))
        .unwrap_or_else(|| PathBuf::from(relative))
}

pub fn get_config_path() -> PathBuf {
    resolve_base_dir(config_dir(), home_dir(), ".config").join("sekrets")
}

pub fn get_data_path() -> PathBuf {
    if let Some(custom) = custom_data_dir() {
        return custom;
    }
    resolve_base_dir(data_dir(), home_dir(), ".local/share").join("sekrets")
}

#[cfg(any(test, feature = "test-utils"))]
fn get_test_temp_dir() -> PathBuf {
    TEST_TEMP_DIR.with(|temp_dir| temp_dir.borrow().path().to_path_buf())
}

/// Creates `path` and any missing parents, setting private `0700` permissions on newly
/// created directories on Unix, and reporting failure as a typed [`FileError`] rather
/// than panicking.
pub fn ensure_dir(path: &Path) -> Result<(), FileError> {
    if !path.exists() {
        fs::create_dir_all(path).map_err(|err| {
            FileError::FileWriteError(format!(
                "could not create directory {}: {}",
                path.display(),
                err
            ))
        })?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o700));
        }
    } else if !path.is_dir() {
        return Err(FileError::FileWriteError(format!(
            "could not create directory {}: path exists and is not a directory",
            path.display()
        )));
    }
    Ok(())
}

/// Creates the parent directory of `path`, if it has a non-empty one.
pub fn ensure_parent_dir(path: &Path) -> Result<(), FileError> {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => ensure_dir(parent),
        _ => Ok(()),
    }
}

/// Pure path query for the active `sekrets.enc` file (never creates directories).
pub fn get_encrypted_file_path(file_name: &str) -> PathBuf {
    if let Ok(test_dir) = std::env::var("SEKRETS_TEST_DIR") {
        if !test_dir.is_empty() {
            return PathBuf::from(test_dir).join(file_name);
        }
    }

    if let Some(custom) = custom_data_dir() {
        return custom.join("encrypted").join(file_name);
    }

    get_encrypted_file_path_default(file_name)
}

#[cfg(not(any(test, feature = "test-utils")))]
fn get_encrypted_file_path_default(file_name: &str) -> PathBuf {
    get_data_path().join("encrypted").join(file_name)
}

#[cfg(any(test, feature = "test-utils"))]
fn get_encrypted_file_path_default(file_name: &str) -> PathBuf {
    get_test_temp_dir().join("encrypted").join(file_name)
}

/// Pure path query for the versions directory (never creates directories).
pub fn get_versions_path() -> PathBuf {
    if let Ok(test_dir) = std::env::var("SEKRETS_TEST_DIR") {
        if !test_dir.is_empty() {
            return PathBuf::from(test_dir).join("versions");
        }
    }

    if let Some(custom) = custom_data_dir() {
        return custom.join("versions");
    }

    get_versions_path_default()
}

#[cfg(not(any(test, feature = "test-utils")))]
fn get_versions_path_default() -> PathBuf {
    get_data_path().join("versions")
}

#[cfg(any(test, feature = "test-utils"))]
fn get_versions_path_default() -> PathBuf {
    get_test_temp_dir().join("versions")
}

/// Creates the config and data directories up front (used by the CLI at startup).
pub fn ensure_dirs() -> Result<(), FileError> {
    ensure_dirs_at(&[get_config_path(), get_data_path()])
}

fn ensure_dirs_at(paths: &[PathBuf]) -> Result<(), FileError> {
    for path in paths {
        ensure_dir(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
