use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm, Nonce as AesNonce,
};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use hmac::{Hmac, Mac};
use rand::{rngs::OsRng, RngCore};
use sha2::Sha512;
use tempfile::NamedTempFile;
use zeroize::Zeroizing;

use crate::{
    helpers::directories::{ensure_parent_dir, get_encrypted_file_path},
    types::FileError,
};

use super::format::{
    derive_v2_subkeys, KdfParams, V2Header, V2_AES_NONCE_LEN, V2_MAC_LEN, V2_SALT_LEN,
    V2_XCHACHA_NONCE_LEN,
};

pub const ENCRYPTED_FILENAME: &str = "sekrets.enc";

type HmacSha512 = Hmac<Sha512>;

fn read_file_contents(path: &Path) -> Result<Zeroizing<Vec<u8>>, FileError> {
    let mut file = File::open(path).map_err(|err| FileError::FileReadError(err.to_string()))?;
    let mut buffer = Zeroizing::new(Vec::new());

    file.read_to_end(&mut buffer)
        .map_err(|err| FileError::FileReadError(err.to_string()))?;

    Ok(buffer)
}

/// Encrypts `plaintext` into the quantum-hardened v2 wire format using explicit `kdf`
/// parameters:
/// - 256-bit salt + Argon2id -> 512-bit master key -> HKDF-SHA-512 subkeys
/// - Inner AES-256-GCM (AAD = header)
/// - Outer XChaCha20-Poly1305 (AAD = header)
/// - 256-bit key-committing HMAC-SHA-512/256 tag over `header || outer_ciphertext`
pub fn encrypt_v2_bytes_with_params(
    plaintext: &[u8],
    password: &str,
    kdf: KdfParams,
) -> Result<Vec<u8>, FileError> {
    let mut salt = [0u8; V2_SALT_LEN];
    let mut aes_nonce = [0u8; V2_AES_NONCE_LEN];
    let mut xchacha_nonce = [0u8; V2_XCHACHA_NONCE_LEN];

    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut aes_nonce);
    OsRng.fill_bytes(&mut xchacha_nonce);

    let header = V2Header {
        kdf,
        ext_len: 0,
        salt,
        aes_nonce,
        xchacha_nonce,
    };
    let header_bytes = header.encode();
    let subkeys = derive_v2_subkeys(password, &header.salt, header.kdf)?;

    let aes_cipher = Aes256Gcm::new_from_slice(&*subkeys.aes_key)
        .map_err(|_| FileError::KeyGenerationError("Failed to create AES-256-GCM key".into()))?;
    let inner_ciphertext = Zeroizing::new(
        aes_cipher
            .encrypt(
                AesNonce::from_slice(&header.aes_nonce),
                Payload {
                    msg: plaintext,
                    aad: &header_bytes,
                },
            )
            .map_err(|err| FileError::EncryptionError(err.to_string()))?,
    );

    let xchacha_cipher =
        XChaCha20Poly1305::new_from_slice(&*subkeys.xchacha_key).map_err(|_| {
            FileError::KeyGenerationError("Failed to create XChaCha20-Poly1305 key".into())
        })?;
    let outer_ciphertext = xchacha_cipher
        .encrypt(
            XNonce::from_slice(&header.xchacha_nonce),
            Payload {
                msg: &inner_ciphertext,
                aad: &header_bytes,
            },
        )
        .map_err(|err| FileError::EncryptionError(err.to_string()))?;

    let mut mac = <HmacSha512 as Mac>::new_from_slice(&*subkeys.mac_key)
        .map_err(|err| FileError::KeyGenerationError(err.to_string()))?;
    mac.update(&header_bytes);
    mac.update(&outer_ciphertext);
    let mac_full = mac.finalize().into_bytes();

    let mut output = Vec::with_capacity(header_bytes.len() + outer_ciphertext.len() + V2_MAC_LEN);
    output.extend_from_slice(&header_bytes);
    output.extend_from_slice(&outer_ciphertext);
    output.extend_from_slice(&mac_full[..V2_MAC_LEN]);
    Ok(output)
}

/// Atomically writes `data` to `target_path` with `0o600` permissions on Unix and `sync_all`.
pub fn write_bytes_atomic(target_path: &Path, data: &[u8]) -> Result<(), FileError> {
    ensure_parent_dir(target_path)?;

    let parent = match target_path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };

    let mut temp =
        NamedTempFile::new_in(parent).map_err(|err| FileError::FileWriteError(err.to_string()))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o600))
            .map_err(|err| FileError::FileWriteError(err.to_string()))?;
    }

    temp.write_all(data)
        .map_err(|err| FileError::FileWriteError(err.to_string()))?;
    temp.as_file()
        .sync_all()
        .map_err(|err| FileError::FileWriteError(err.to_string()))?;

    temp.persist(target_path)
        .map_err(|err| FileError::FileWriteError(err.error.to_string()))?;

    #[cfg(unix)]
    {
        if let Ok(dir) = File::open(parent) {
            let _ = dir.sync_all();
        }
    }

    Ok(())
}

fn save_encrypted_bytes(data_bytes: &[u8], password: &str) -> Result<String, FileError> {
    let encoded =
        encrypt_v2_bytes_with_params(data_bytes, password, KdfParams::default_for_build())?;
    let encrypted_path = get_encrypted_file_path(ENCRYPTED_FILENAME);
    write_bytes_atomic(&encrypted_path, &encoded)?;
    Ok(encrypted_path.to_string_lossy().into_owned())
}

/// Encrypts a file with the provided password and stores it as `sekrets.enc`.
pub fn encrypt_file<P: AsRef<Path>>(filename: P, password: &str) -> Result<String, FileError> {
    let file_contents = read_file_contents(filename.as_ref())?;
    save_encrypted_bytes(&file_contents, password)
}

pub fn encrypt_text(data: &str, password: &str) -> Result<String, FileError> {
    save_encrypted_bytes(data.as_bytes(), password)
}

/// Encrypts `data` to an explicit `target` path using the quantum-hardened v2 format.
pub fn encrypt_text_to_path(data: &str, password: &str, target: &Path) -> Result<(), FileError> {
    let encoded =
        encrypt_v2_bytes_with_params(data.as_bytes(), password, KdfParams::default_for_build())?;
    write_bytes_atomic(target, &encoded)
}

/// Writes an authentic legacy v1 file (for testing backward compatibility and v1->v2 upgrade).
#[cfg(any(test, feature = "test-utils"))]
pub fn encrypt_v1_for_test(data: &str, password: &str, target: &Path) -> Result<(), FileError> {
    use aes_gcm::aead::AeadInPlace;
    use argon2::{
        password_hash::{PasswordHasher, SaltString},
        Algorithm, Argon2, Params, Version,
    };

    let salt = SaltString::generate(&mut OsRng);
    let params = Params::new(19 * 1024, 2, 1, None)
        .map_err(|err| FileError::HashingError(err.to_string()))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|err| FileError::HashingError(err.to_string()))?;
    let hash_output = password_hash
        .hash
        .ok_or_else(|| FileError::InvalidHashOutput("Hash output is empty".to_string()))?;
    let key_bytes = &hash_output.as_bytes()[..32];
    let key = Aes256Gcm::new_from_slice(key_bytes)
        .map_err(|_| FileError::KeyGenerationError("Failed to create key from hash".to_string()))?;
    let nonce: [u8; 12] = key_bytes[..12]
        .try_into()
        .map_err(|_| FileError::InvalidNonceSize("Invalid nonce size".to_string()))?;

    let mut buffer = data.as_bytes().to_vec();
    let tag = key
        .encrypt_in_place_detached(AesNonce::from_slice(&nonce), b"", &mut buffer)
        .map_err(|err| FileError::EncryptionError(err.to_string()))?;
    buffer.extend_from_slice(tag.as_slice());

    let mut raw = format!("{}\n", salt.as_str()).into_bytes();
    raw.extend_from_slice(&buffer);
    write_bytes_atomic(target, &raw)
}

#[cfg(test)]
mod tests;
