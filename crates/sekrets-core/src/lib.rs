pub mod encryption;
pub mod helpers;
pub mod secrets;
pub mod types;
mod vault;

pub use encryption::format::VaultFormat;
pub use secrets::analytics::{analyze_password, PasswordAnalysis, VaultHealth};
pub use secrets::credentials::{Credential, HistoryEntry};
pub use secrets::password_generator::{GeneratorOptions, PasswordGenerator};
pub use secrets::version_manager::VersionInfo;
pub use vault::{ImportMode, ImportSummary, Vault, VaultError};

/// Returns `true` only in test builds or when the `test-utils` feature is enabled.
/// Production release binaries always evaluate this to `false`, preventing environment
/// variables such as `TEST_MODE` from bypassing interactive password prompts.
pub const fn is_test_mode_allowed() -> bool {
    cfg!(any(test, feature = "test-utils"))
}

#[cfg(test)]
mod tests;
