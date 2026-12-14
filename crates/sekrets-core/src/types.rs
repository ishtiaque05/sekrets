use thiserror::Error;

#[derive(Error, Debug)]
pub enum FileError {
    #[error("Hashing failed: {0}")]
    HashingError(String),
    #[error("Invalid hash output: {0}")]
    InvalidHashOutput(String),
    #[error("Nonce generation error: {0}")]
    InvalidNonceSize(String),
    #[error("Failed to write to file: {0}")]
    FileWriteError(String),
    #[error("Failed to read file: {0}")]
    FileReadError(String),
    #[error("Encryption error: {0}")]
    EncryptionError(String),
    #[error("Authentication failed: {0}")]
    AuthenticationFailed(String),
    #[error("Failed to generate key: {0}")]
    KeyGenerationError(String),
    #[error("Invalid Ciphertext: {0}")]
    InvalidCiphertext(String),
    #[error("Decryption Error: {0}")]
    DecryptionError(String),
    #[error("Unsupported vault format version {0}")]
    UnsupportedFormatVersion(u8),
    /// Structural damage to the sekrets file that is detectable *without* a correct key —
    /// e.g. a salt line that isn't valid base64, malformed v2 header, or a body too short
    /// to contain the authentication tag. Unlike an authentication-tag mismatch, these
    /// are unambiguously NOT "wrong password" conditions, so they must not be reported as one.
    #[error("Corrupt sekrets file: {0}")]
    CorruptFile(String),
}

#[derive(Debug, thiserror::Error)]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub enum CredentialError {
    #[error("No credentials found for account: `{0}'")]
    AccountNotFound(String),

    #[error("No credentials found for account: `{0}' with username: `{1}'")]
    AccountWithUsernameNotFound(String, String),
}
