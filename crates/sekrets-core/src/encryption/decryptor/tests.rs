use super::*;
use crate::encryption::encryptor::{encrypt_file, encrypt_v1_for_test};
use crate::encryption::format::{VaultFormat, V2_HEADER_LEN, V2_MAGIC_PREFIX};
use crate::tests::helpers::create_temp_plaintext_file;
use crate::types::FileError;
use googletest::prelude::*;

#[googletest::test]
fn test_successful_encryption_and_decryption() {
    let password = "secure_password";
    let temp_file = create_temp_plaintext_file("Hello Rust!");

    let encrypted_filename =
        encrypt_file(temp_file.path().to_str().unwrap(), password).expect("Encryption failed");

    let (decrypted_content, format) =
        decrypt_file_with_format(&encrypted_filename, password).expect("Decryption failed");

    expect_that!(format, eq(VaultFormat::V2QuantumHardened));
    expect_that!(decrypted_content, eq("Hello Rust!"));
}

#[googletest::test]
fn test_decryption_with_wrong_password_fails() {
    let temp_file = create_temp_plaintext_file("Sensitive Data");
    let encrypted_filename = encrypt_file(temp_file.path().to_str().unwrap(), "correct_password")
        .expect("Encryption failed");

    let result = decrypt_file(&encrypted_filename, "wrong pass");
    expect_that!(
        result,
        err(matches_pattern!(FileError::AuthenticationFailed(_)))
    );
}

#[googletest::test]
fn test_decryption_of_nonexistent_file_fails() {
    let result = decrypt_file("nonexistent.enc", "password");

    expect_pred!(result.is_err());
    expect_that!(result, err(matches_pattern!(FileError::FileReadError(_))));
}

#[googletest::test]
fn test_decryption_fails_with_invalid_salt() {
    let password = "secure_pass";

    let temp_file = create_temp_plaintext_file("%%%%%%%INVALID_SALT%%%%%%%");

    let result = decrypt_file(temp_file.path().to_str().unwrap(), password);

    expect_pred!(result.is_err());
    expect_that!(result, err(matches_pattern!(FileError::CorruptFile(_))));
}

#[googletest::test]
fn test_decryption_of_truncated_v1_body_reports_corruption_not_wrong_password() {
    let temp = tempfile::TempDir::new().expect("temp dir");
    let v1_path = temp.path().join("legacy.enc");
    encrypt_v1_for_test("Hello v1!", "secure_password", &v1_path).expect("v1 encrypt");

    let contents = std::fs::read(&v1_path).expect("read v1 file");
    let newline = contents
        .iter()
        .position(|b| *b == b'\n')
        .expect("salt line");
    let mut truncated = contents[..=newline].to_vec();
    truncated.extend_from_slice(b"short");
    std::fs::write(&v1_path, truncated).expect("truncate");

    let result = decrypt_file(&v1_path, "secure_password");
    expect_that!(result, err(matches_pattern!(FileError::CorruptFile(_))));
}

#[googletest::test]
fn test_v1_backward_compatibility_decrypts_cleanly() {
    let temp = tempfile::TempDir::new().expect("temp dir");
    let v1_path = temp.path().join("v1.enc");
    let payload = "github - username: alice, password: secret123";
    encrypt_v1_for_test(payload, "legacy-pass", &v1_path).expect("v1 encrypt");

    expect_that!(
        detect_file_format(&v1_path).unwrap(),
        eq(VaultFormat::V1LegacyAesGcm)
    );

    let (decrypted, format) =
        decrypt_file_with_format(&v1_path, "legacy-pass").expect("v1 decrypt should succeed");
    expect_that!(format, eq(VaultFormat::V1LegacyAesGcm));
    expect_that!(decrypted, eq(payload));

    let wrong = decrypt_file(&v1_path, "wrong");
    expect_that!(
        wrong,
        err(matches_pattern!(FileError::AuthenticationFailed(_)))
    );
}

#[googletest::test]
fn test_v2_tampered_header_fails_authentication() {
    let temp_file = create_temp_plaintext_file("Top Secret");
    let encrypted_filename =
        encrypt_file(temp_file.path(), "correct_password").expect("Encryption failed");

    let mut bytes = std::fs::read(&encrypted_filename).expect("read v2 file");
    // Flip a bit in the non-payload AES nonce inside the authenticated header.
    bytes[60] ^= 0x01;
    std::fs::write(&encrypted_filename, &bytes).expect("write tampered header");

    let result = decrypt_file(&encrypted_filename, "correct_password");
    expect_that!(
        result,
        err(matches_pattern!(FileError::AuthenticationFailed(_)))
    );
}

#[googletest::test]
fn test_v2_tampered_ciphertext_and_mac_fail_authentication() {
    let temp_file = create_temp_plaintext_file("Top Secret");
    let encrypted_filename =
        encrypt_file(temp_file.path(), "correct_password").expect("Encryption failed");

    let original = std::fs::read(&encrypted_filename).expect("read v2 file");

    let mut bad_ct = original.clone();
    bad_ct[V2_HEADER_LEN] ^= 0x80;
    std::fs::write(&encrypted_filename, &bad_ct).expect("write tampered ct");
    expect_that!(
        decrypt_file(&encrypted_filename, "correct_password"),
        err(matches_pattern!(FileError::AuthenticationFailed(_)))
    );

    let mut bad_mac = original;
    let last = bad_mac.len() - 1;
    bad_mac[last] ^= 0x40;
    std::fs::write(&encrypted_filename, &bad_mac).expect("write tampered mac");
    expect_that!(
        decrypt_file(&encrypted_filename, "correct_password"),
        err(matches_pattern!(FileError::AuthenticationFailed(_)))
    );
}

#[googletest::test]
fn test_v2_truncated_and_unsupported_version_and_invalid_kdf_params() {
    let temp = tempfile::TempDir::new().expect("temp dir");
    let bad_path = temp.path().join("bad.enc");

    // Truncated v2 header
    std::fs::write(&bad_path, b"\x89SKR\x00\x02\x00\x00short").unwrap();
    expect_that!(
        decrypt_file(&bad_path, "pw"),
        err(matches_pattern!(FileError::CorruptFile(_)))
    );

    // Future v99 header
    let mut future = vec![0u8; 160];
    future[..5].copy_from_slice(&V2_MAGIC_PREFIX);
    future[5] = 99;
    future[8] = 99;
    std::fs::write(&bad_path, &future).unwrap();
    assert!(matches!(
        decrypt_file(&bad_path, "pw"),
        Err(FileError::UnsupportedFormatVersion(99))
    ));

    // Out-of-bounds KDF params (e.g. malicious 4 GiB m_cost DoS attempt)
    let temp_file = create_temp_plaintext_file("Hello");
    let valid_path = encrypt_file(temp_file.path(), "pw").unwrap();
    let mut dos = std::fs::read(&valid_path).unwrap();
    dos[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
    std::fs::write(&bad_path, &dos).unwrap();
    expect_that!(
        decrypt_file(&bad_path, "pw"),
        err(matches_pattern!(FileError::CorruptFile(_)))
    );
}
