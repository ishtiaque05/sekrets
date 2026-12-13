use super::*;
use crate::encryption::decryptor::{decrypt_file_with_format, detect_file_format};
use crate::encryption::format::VaultFormat;
use crate::tests::helpers::create_temp_plaintext_file;
use googletest::prelude::*;

#[googletest::test]
fn test_encrypt_file_success() {
    let result = encrypt_file(
        create_temp_plaintext_file("foo").path().to_str().unwrap(),
        "foo",
    );

    expect_pred!(result.is_ok());
    let output = result.unwrap();

    expect_pred!(output.ends_with(".enc"));
    expect_that!(
        detect_file_format(&output).unwrap(),
        eq(VaultFormat::V2QuantumHardened)
    );
}

#[googletest::test]
fn test_encrypt_file_nonexistent() {
    let result = encrypt_file("non_existent_file.txt", "foo");
    expect_pred!(result.is_err());

    expect_that!(
        result,
        err(matches_pattern!(FileError::FileReadError { .. }))
    );
}

#[googletest::test]
fn test_write_bytes_atomic_creates_missing_parent_directory_and_restrictive_perms() {
    let temp = tempfile::TempDir::new().expect("temp dir");
    let target = temp.path().join("encrypted").join("sekrets.enc");

    let result = write_bytes_atomic(&target, b"ciphertext");

    expect_pred!(result.is_ok());
    expect_that!(target.is_file(), eq(true));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&target).unwrap().permissions().mode() & 0o777;
        expect_that!(mode, eq(0o600));
    }
}

#[googletest::test]
fn test_write_bytes_atomic_reports_error_instead_of_panicking_when_dir_is_blocked() {
    let temp = tempfile::TempDir::new().expect("temp dir");
    let blocker = temp.path().join("encrypted");
    std::fs::write(&blocker, b"not a directory").expect("write blocker");

    let result = write_bytes_atomic(&blocker.join("sekrets.enc"), b"ciphertext");

    expect_that!(result, err(matches_pattern!(FileError::FileWriteError(_))));
}

#[googletest::test]
fn test_read_file_contents_file_not_found() {
    let result = read_file_contents(Path::new("non_existent_file.txt"));

    expect_pred!(result.is_err());

    expect_that!(
        result,
        err(matches_pattern!(FileError::FileReadError { .. }))
    );
}

#[googletest::test]
fn test_production_kdf_roundtrip() {
    let temp = tempfile::TempDir::new().expect("temp dir");
    let target = temp.path().join("prod.enc");
    let encoded = encrypt_v2_bytes_with_params(
        b"github - username: alice, password: s3cret",
        "master-pw",
        KdfParams::PRODUCTION,
    )
    .expect("production encrypt should succeed");
    write_bytes_atomic(&target, &encoded).expect("write should succeed");

    let (decrypted, format) =
        decrypt_file_with_format(&target, "master-pw").expect("production decrypt should succeed");
    expect_that!(format, eq(VaultFormat::V2QuantumHardened));
    expect_that!(decrypted, eq("github - username: alice, password: s3cret"));
}
