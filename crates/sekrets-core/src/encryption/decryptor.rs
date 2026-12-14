use std::fs::File;
use std::io::Read;
use std::path::Path;

use aes_gcm::{
    aead::{Aead, AeadInPlace, KeyInit, Payload},
    Aes256Gcm, Nonce as AesNonce,
};
use argon2::{
    password_hash::{PasswordHasher, SaltString},
    Algorithm, Argon2, Params, Version,
};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use hmac::{Hmac, Mac};
use sha2::Sha512;
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

use crate::types::FileError;

use super::format::{
    derive_v2_subkeys, detect_format_from_bytes, V2Header, VaultFormat, V2_MAC_LEN, V2_MAGIC_PREFIX,
};

type HmacSha512 = Hmac<Sha512>;

fn read_all_bytes(path: &Path) -> Result<Vec<u8>, FileError> {
    let mut file = File::open(path).map_err(|err| FileError::FileReadError(err.to_string()))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|err| FileError::FileReadError(err.to_string()))?;
    Ok(bytes)
}

/// Detects the cryptographic format of an existing `.enc` file without decrypting it.
pub fn detect_file_format<P: AsRef<Path>>(path: P) -> Result<VaultFormat, FileError> {
    let mut file =
        File::open(path.as_ref()).map_err(|err| FileError::FileReadError(err.to_string()))?;
    let mut prefix = [0u8; 128];
    let n = file
        .read(&mut prefix)
        .map_err(|err| FileError::FileReadError(err.to_string()))?;
    let slice = &prefix[..n];
    if slice.starts_with(&V2_MAGIC_PREFIX) {
        // Parse the full header if v2 so truncated or future-version headers are reported accurately.
        let full = read_all_bytes(path.as_ref())?;
        detect_format_from_bytes(&full)
    } else {
        Ok(VaultFormat::V1LegacyAesGcm)
    }
}

fn decrypt_v2_bytes(raw: &[u8], password: &str) -> Result<String, FileError> {
    let header = V2Header::parse(raw)?;
    let header_end = header.total_len();
    let mac_start = raw.len() - V2_MAC_LEN;
    let header_bytes = &raw[..header_end];
    let outer_ciphertext = &raw[header_end..mac_start];
    let expected_mac = &raw[mac_start..];

    let subkeys = derive_v2_subkeys(password, &header.salt, header.kdf)?;

    // Verify the 256-bit key-committing HMAC before attempting AEAD decryption.
    let mut mac = <HmacSha512 as Mac>::new_from_slice(&*subkeys.mac_key)
        .map_err(|err| FileError::KeyGenerationError(err.to_string()))?;
    mac.update(header_bytes);
    mac.update(outer_ciphertext);
    let computed_mac = mac.finalize().into_bytes();
    if computed_mac[..V2_MAC_LEN].ct_eq(expected_mac).unwrap_u8() != 1 {
        return Err(FileError::AuthenticationFailed(
            "MAC verification failed".to_string(),
        ));
    }

    let xchacha_cipher =
        XChaCha20Poly1305::new_from_slice(&*subkeys.xchacha_key).map_err(|_| {
            FileError::KeyGenerationError("Failed to create XChaCha20-Poly1305 key".into())
        })?;
    let inner_ciphertext = Zeroizing::new(
        xchacha_cipher
            .decrypt(
                XNonce::from_slice(&header.xchacha_nonce),
                Payload {
                    msg: outer_ciphertext,
                    aad: header_bytes,
                },
            )
            .map_err(|err| FileError::AuthenticationFailed(err.to_string()))?,
    );

    let aes_cipher = Aes256Gcm::new_from_slice(&*subkeys.aes_key)
        .map_err(|_| FileError::KeyGenerationError("Failed to create AES-256-GCM key".into()))?;
    let plaintext = Zeroizing::new(
        aes_cipher
            .decrypt(
                AesNonce::from_slice(&header.aes_nonce),
                Payload {
                    msg: &inner_ciphertext,
                    aad: header_bytes,
                },
            )
            .map_err(|err| FileError::AuthenticationFailed(err.to_string()))?,
    );

    String::from_utf8(plaintext.to_vec()).map_err(|err| {
        FileError::DecryptionError(format!(
            "contents decrypted and authenticated successfully but are not valid UTF-8: {}",
            err
        ))
    })
}

fn decrypt_v1_bytes(raw: &[u8], password: &str) -> Result<String, FileError> {
    let search_limit = raw.len().min(128);
    let newline_pos = raw[..search_limit]
        .iter()
        .position(|&b| b == b'\n')
        .ok_or_else(|| {
            FileError::CorruptFile(
                "the salt line is missing or is not valid base64 — the file is damaged, not \
                 locked by a different password"
                    .to_string(),
            )
        })?;

    let salt_line_bytes = raw[..newline_pos]
        .strip_suffix(b"\r")
        .unwrap_or(&raw[..newline_pos]);
    let salt_line = std::str::from_utf8(salt_line_bytes).map_err(|_| {
        FileError::CorruptFile(
            "the salt line is missing or is not valid base64 — the file is damaged, not \
             locked by a different password"
                .to_string(),
        )
    })?;

    // A salt line that doesn't decode is structural damage to the file, detectable before
    // any key is derived — it can never be caused by typing the wrong master password.
    let salt = SaltString::from_b64(salt_line.trim()).map_err(|_| {
        FileError::CorruptFile(
            "the salt line is missing or is not valid base64 — the file is damaged, not \
             locked by a different password"
                .to_string(),
        )
    })?;

    let mut encrypted_data = raw[newline_pos + 1..].to_vec();

    // Too short to even contain the 16-byte authentication tag: the file was truncated.
    if encrypted_data.len() < 16 {
        return Err(FileError::CorruptFile(format!(
            "the encrypted body is {} bytes, shorter than the 16-byte authentication tag — \
             the file is truncated",
            encrypted_data.len()
        )));
    }

    // Pin exact v1 Argon2id defaults (19 MiB, t=2, p=1) so legacy vaults remain decryptable
    // across future argon2 crate updates.
    let params = Params::new(19 * 1024, 2, 1, None)
        .map_err(|err| FileError::HashingError(err.to_string()))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|err| FileError::HashingError(err.to_string()))?;

    let hash_output = password_hash
        .hash
        .ok_or_else(|| FileError::InvalidHashOutput("Hash output is empty".to_string()))?;
    let hash_bytes = hash_output.as_bytes();
    if hash_bytes.len() < 32 {
        return Err(FileError::InvalidHashOutput(
            "Hash output shorter than 32 bytes".to_string(),
        ));
    }

    let mut key_bytes = Zeroizing::new([0u8; 32]);
    key_bytes.copy_from_slice(&hash_bytes[..32]);

    let key = Aes256Gcm::new_from_slice(&*key_bytes)
        .map_err(|_| FileError::KeyGenerationError("Failed to create key from hash".to_string()))?;
    let nonce: [u8; 12] = key_bytes[..12]
        .try_into()
        .map_err(|_| FileError::InvalidNonceSize("Invalid nonce size".to_string()))?;

    let tag_start = encrypted_data.len() - 16;
    let tag_bytes: [u8; 16] = encrypted_data[tag_start..]
        .try_into()
        .map_err(|_| FileError::InvalidCiphertext("Invalid tag size".to_string()))?;

    let ciphertext = &mut encrypted_data[..tag_start];

    key.decrypt_in_place_detached(
        AesNonce::from_slice(&nonce),
        b"",
        ciphertext,
        &tag_bytes.into(),
    )
    .map_err(|err| FileError::AuthenticationFailed(err.to_string()))?;

    let mut decrypted = Zeroizing::new(ciphertext.to_vec());
    let text = String::from_utf8(std::mem::take(&mut *decrypted)).map_err(|err| {
        FileError::DecryptionError(format!(
            "contents decrypted and authenticated successfully but are not valid UTF-8: {}",
            err
        ))
    })?;

    Ok(text)
}

/// Decrypts either a v2 quantum-hardened vault or a legacy v1 vault, returning `(plaintext, format)`.
pub fn decrypt_file_with_format<P: AsRef<Path>>(
    filename: P,
    password: &str,
) -> Result<(String, VaultFormat), FileError> {
    let raw = read_all_bytes(filename.as_ref())?;
    let format = detect_format_from_bytes(&raw)?;
    let plaintext = match format {
        VaultFormat::V2QuantumHardened => decrypt_v2_bytes(&raw, password)?,
        VaultFormat::V1LegacyAesGcm => decrypt_v1_bytes(&raw, password)?,
    };
    Ok((plaintext, format))
}

pub fn decrypt_file<P: AsRef<Path>>(filename: P, password: &str) -> Result<String, FileError> {
    let (plaintext, _) = decrypt_file_with_format(filename, password)?;
    Ok(plaintext)
}

#[cfg(test)]
mod tests;
