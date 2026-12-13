use super::*;
use crate::encryption::encryptor::{
    encrypt_v1_for_test, encrypt_v2_bytes_with_params, write_bytes_atomic,
};
use crate::encryption::format::{KdfParams, VaultFormat};
use crate::secrets::analytics::{analyze_password, STALE_DAYS_THRESHOLD};
use crate::tests::helpers::TEST_PASSWORD;
use chrono::{Duration, Utc};
use googletest::prelude::*;

#[googletest::test]
fn test_locate_when_absent() {
    expect_that!(Vault::locate(), none());
}

#[googletest::test]
fn test_create_then_locate_then_unlock_roundtrip() {
    let created = Vault::create(TEST_PASSWORD).expect("create should succeed");
    expect_that!(created.format(), eq(VaultFormat::V2QuantumHardened));
    expect_that!(Vault::locate(), some(anything()));

    let unlocked = Vault::unlock(TEST_PASSWORD).expect("unlock should succeed");
    expect_that!(unlocked.format(), eq(VaultFormat::V2QuantumHardened));
}

#[googletest::test]
fn test_create_empty_password_returns_validation_error() {
    let result = Vault::create("");
    expect_that!(result, err(matches_pattern!(VaultError::Validation(_))));
}

#[googletest::test]
fn test_unlock_missing_file_returns_file_not_found() {
    let result = Vault::unlock(TEST_PASSWORD);
    expect_that!(result, err(matches_pattern!(VaultError::FileNotFound(_))));
}

#[googletest::test]
fn test_unlock_wrong_password_returns_wrong_password() {
    Vault::create(TEST_PASSWORD).expect("create should succeed");

    let result = Vault::unlock("definitely-not-the-password");
    expect_that!(result, err(matches_pattern!(VaultError::WrongPassword)));
}

#[googletest::test]
fn test_needs_migration_false_for_freshly_created_vault() {
    let vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    expect_that!(vault.needs_migration(), eq(false));
    expect_that!(vault.needs_crypto_upgrade(), eq(false));
}

#[googletest::test]
fn test_migrate_legacy_format() {
    use crate::tests::helpers::make_encrypted_file;
    let _ = make_encrypted_file("github - username: foo, password: bar");

    let mut vault = Vault::unlock(TEST_PASSWORD).expect("unlock should succeed");
    expect_that!(vault.needs_migration(), eq(true));

    let migrate_result = vault.migrate();
    expect_pred!(migrate_result.is_ok());
    expect_that!(vault.needs_migration(), eq(false));
    expect_that!(vault.format(), eq(VaultFormat::V2QuantumHardened));
}

#[googletest::test]
fn test_v1_vault_auto_detected_and_upgraded_with_backup_snapshot() {
    use crate::encryption::encryptor::ENCRYPTED_FILENAME;
    use crate::helpers::directories::get_encrypted_file_path;

    let path = get_encrypted_file_path(ENCRYPTED_FILENAME);
    let line = r#"{"account":"github","username":"alice","password":"v1-secret","ts":"2026-01-01T00:00:00Z","history":[]}"#;
    encrypt_v1_for_test(line, TEST_PASSWORD, &path).expect("v1 write should succeed");

    let mut vault = Vault::unlock(TEST_PASSWORD).expect("v1 vault must unlock");
    expect_that!(vault.format(), eq(VaultFormat::V1LegacyAesGcm));
    expect_that!(vault.needs_crypto_upgrade(), eq(true));
    expect_that!(
        vault.get("github", "alice").unwrap().password,
        eq("v1-secret")
    );

    let slot = vault.upgrade_to_v2().expect("upgrade should succeed");
    expect_that!(slot, some(eq(1)));
    expect_that!(vault.format(), eq(VaultFormat::V2QuantumHardened));
    expect_that!(vault.needs_crypto_upgrade(), eq(false));

    // Backup snapshot remains valid v1 decryptable with original password!
    let versions = vault.list_versions().expect("versions should list");
    expect_that!(versions.len(), eq(1));
    expect_that!(versions[0].format, some(eq(VaultFormat::V1LegacyAesGcm)));

    let reopened = Vault::unlock(TEST_PASSWORD).expect("upgraded v2 vault unlocks");
    expect_that!(reopened.format(), eq(VaultFormat::V2QuantumHardened));
    expect_that!(
        reopened.get("github", "alice").unwrap().password,
        eq("v1-secret")
    );
}

#[googletest::test]
fn test_get_exact_match_avoids_prefix_collision() {
    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    vault.add("github-enterprise", "alice", "ent-pw").unwrap();
    vault.add("github", "alice", "personal-pw").unwrap();

    expect_that!(
        vault.get("github", "alice").map(|c| c.password.as_str()),
        some(eq("personal-pw"))
    );
    expect_that!(
        vault
            .get("github-enterprise", "alice")
            .map(|c| c.password.as_str()),
        some(eq("ent-pw"))
    );
}

#[googletest::test]
fn test_search_returns_deterministic_sorted_order() {
    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    vault.add("Zeta", "zoe", "p1").unwrap();
    vault.add("alpha", "bob", "p2").unwrap();
    vault.add("Alpha", "alice", "p3").unwrap();

    let results = vault.search("");
    let accounts: Vec<(&str, &str)> = results
        .iter()
        .map(|c| (c.account.as_str(), c.username.as_str()))
        .collect();
    expect_that!(
        accounts,
        eq(&vec![("Alpha", "alice"), ("alpha", "bob"), ("Zeta", "zoe"),])
    );
}

#[googletest::test]
fn test_add_then_search_finds_by_account_or_username() {
    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    vault
        .add("github", "alice", "hunter2")
        .expect("add should succeed");

    expect_that!(vault.search("git").len(), eq(1));
    expect_that!(vault.search("alice").len(), eq(1));
    expect_that!(vault.search("nonexistent").len(), eq(0));
    expect_that!(vault.search("").len(), eq(1));
}

#[googletest::test]
fn test_add_duplicate_returns_already_exists() {
    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    vault
        .add("github", "alice", "hunter2")
        .expect("first add should succeed");

    let result = vault.add("github", "alice", "different");
    expect_that!(
        result,
        err(matches_pattern!(VaultError::AccountAlreadyExists { .. }))
    );
}

#[googletest::test]
fn test_rename_or_update_preserves_password_history() {
    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    vault.add("github", "alice", "pass-v1").unwrap();
    vault.update("github", "alice", "pass-v2").unwrap();

    // Rename account + username with same password: history stays intact (1 entry)
    vault
        .rename_or_update("github", "alice", "gitlab", "alice2", "pass-v2")
        .expect("rename should succeed");
    let renamed = vault.get("gitlab", "alice2").expect("renamed exists");
    expect_that!(renamed.password, eq("pass-v2"));
    expect_that!(renamed.history.len(), eq(1));
    expect_that!(renamed.history[0].password, eq("pass-v1"));
    expect_that!(vault.get("github", "alice"), none());

    // Rename again while also changing password: pushes pass-v2 to history
    vault
        .rename_or_update("gitlab", "alice2", "codeberg", "alice3", "pass-v3")
        .expect("rename + password change should succeed");
    let updated = vault.get("codeberg", "alice3").unwrap();
    expect_that!(updated.password, eq("pass-v3"));
    expect_that!(updated.history.len(), eq(2));
    expect_that!(updated.history[0].password, eq("pass-v2"));
    expect_that!(updated.history[1].password, eq("pass-v1"));
}

#[googletest::test]
fn test_update_missing_returns_not_found() {
    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    let result = vault.update("github", "alice", "new-password");
    expect_that!(
        result,
        err(matches_pattern!(
            VaultError::AccountWithUsernameNotFound { .. }
        ))
    );
}

#[googletest::test]
fn test_update_existing_changes_password_and_records_history() {
    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    vault
        .add("github", "alice", "old-password")
        .expect("add should succeed");

    vault
        .update("github", "alice", "new-password")
        .expect("update should succeed");

    let creds = vault.search("github");
    expect_that!(creds[0].password, eq("new-password"));
    expect_that!(creds[0].history.len(), eq(1));
    expect_that!(creds[0].history[0].password, eq("old-password"));
}

#[googletest::test]
fn test_delete_missing_returns_not_found() {
    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    let result = vault.delete("github", "alice");
    expect_that!(
        result,
        err(matches_pattern!(
            VaultError::AccountWithUsernameNotFound { .. }
        ))
    );
}

#[googletest::test]
fn test_delete_existing_removes_it() {
    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    vault
        .add("github", "alice", "hunter2")
        .expect("add should succeed");

    vault
        .delete("github", "alice")
        .expect("delete should succeed");
    expect_that!(vault.search("github").len(), eq(0));
}

#[googletest::test]
fn test_history_missing_returns_not_found() {
    let vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    let result = vault.history("github", "alice");
    expect_that!(
        result,
        err(matches_pattern!(
            VaultError::AccountWithUsernameNotFound { .. }
        ))
    );
}

#[googletest::test]
fn test_history_reflects_password_changes() {
    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    vault
        .add("github", "alice", "v1")
        .expect("add should succeed");
    vault
        .update("github", "alice", "v2")
        .expect("update should succeed");
    vault
        .update("github", "alice", "v3")
        .expect("update should succeed");

    let history = vault
        .history("github", "alice")
        .expect("history should succeed");
    expect_that!(history.len(), eq(2));
    expect_that!(history[0].password, eq("v2"));
    expect_that!(history[1].password, eq("v1"));
}

#[googletest::test]
fn test_change_master_password_then_old_password_fails_to_unlock() {
    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    vault
        .add("github", "alice", "hunter2")
        .expect("add should succeed");

    vault
        .change_master_password("new-master-password")
        .expect("change should succeed");

    let old_unlock = Vault::unlock(TEST_PASSWORD);
    expect_that!(old_unlock, err(matches_pattern!(VaultError::WrongPassword)));

    let new_unlock = Vault::unlock("new-master-password");
    expect_pred!(new_unlock.is_ok());
    expect_that!(new_unlock.unwrap().search("github").len(), eq(1));
}

#[googletest::test]
fn test_list_versions_empty_for_fresh_vault() {
    let vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    let versions = vault.list_versions().expect("list_versions should succeed");
    expect_that!(versions.len(), eq(0));
}

#[googletest::test]
fn test_switch_version_missing_returns_file_not_found() {
    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    let result = vault.switch_version(1, TEST_PASSWORD);
    expect_that!(result, err(matches_pattern!(VaultError::FileNotFound(_))));
}

#[googletest::test]
fn test_switch_version_roundtrip() {
    use crate::encryption::encryptor::ENCRYPTED_FILENAME;
    use crate::helpers::directories::get_encrypted_file_path;
    use crate::secrets::version_manager::snapshot_current;

    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    vault
        .add("old-account", "alice", "hunter2")
        .expect("add should succeed");

    let current_path = get_encrypted_file_path(ENCRYPTED_FILENAME);
    snapshot_current(&current_path).expect("snapshot should succeed");

    vault
        .delete("old-account", "alice")
        .expect("delete should succeed");
    vault
        .add("new-account", "bob", "swordfish")
        .expect("add should succeed");

    vault
        .switch_version(1, TEST_PASSWORD)
        .expect("switch_version should succeed");

    expect_that!(vault.search("old-account").len(), eq(1));
    expect_that!(vault.search("new-account").len(), eq(0));

    let reunlocked = Vault::unlock(TEST_PASSWORD);
    expect_pred!(reunlocked.is_ok());
}

#[googletest::test]
fn test_switch_version_wrong_version_password() {
    use crate::encryption::encryptor::ENCRYPTED_FILENAME;
    use crate::helpers::directories::get_encrypted_file_path;
    use crate::secrets::version_manager::snapshot_current;

    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    let current_path = get_encrypted_file_path(ENCRYPTED_FILENAME);
    snapshot_current(&current_path).expect("snapshot should succeed");

    let result = vault.switch_version(1, "wrong-version-password");
    expect_that!(result, err(matches_pattern!(VaultError::WrongPassword)));
}

#[googletest::test]
fn test_import_v1_file_into_unlocked_vault_merge_and_replace() {
    let temp = tempfile::TempDir::new().expect("temp dir");
    let external_v1 = temp.path().join("backup.enc");
    let payload = concat!(
        r#"{"account":"bank","username":"alice","password":"bank-pw","ts":"2026-01-01T00:00:00Z","history":[{"password":"old-bank","ts":"2025-01-01T00:00:00Z"}]}"#,
        "\n",
        r#"{"account":"github","username":"alice","password":"imported-gh","ts":"2026-01-01T00:00:00Z","history":[]}"#,
    );
    encrypt_v1_for_test(payload, "external-pass", &external_v1).expect("v1 import source");

    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    vault.add("github", "alice", "existing-gh").unwrap();

    // Merge keeps existing github/alice and adds bank/alice with its history
    let merge_summary = vault
        .import_file(&external_v1, "external-pass", ImportMode::Merge)
        .expect("merge import should succeed");
    expect_that!(merge_summary.imported, eq(1));
    expect_that!(merge_summary.skipped_existing, eq(1));
    expect_that!(merge_summary.source_format, eq(VaultFormat::V1LegacyAesGcm));
    expect_that!(merge_summary.backup_slot, some(eq(1)));
    expect_that!(
        vault.get("github", "alice").unwrap().password,
        eq("existing-gh")
    );
    let bank = vault.get("bank", "alice").unwrap();
    expect_that!(bank.password, eq("bank-pw"));
    expect_that!(bank.history.len(), eq(1));

    // Replace overwrites with imported set while keeping a backup snapshot
    let replace_summary = vault
        .import_file(&external_v1, "external-pass", ImportMode::Replace)
        .expect("replace import should succeed");
    expect_that!(replace_summary.imported, eq(2));
    expect_that!(
        vault.get("github", "alice").unwrap().password,
        eq("imported-gh")
    );
}

#[googletest::test]
fn test_import_as_new_vault_from_v1_file_decrypts_and_upgrades_to_v2() {
    let temp = tempfile::TempDir::new().expect("temp dir");
    let external_v1 = temp.path().join("legacy_secrets.enc");
    encrypt_v1_for_test(
        "email - username: me@example.com, password: my-old-password",
        "same-master-pw",
        &external_v1,
    )
    .expect("v1 source");

    let (vault, summary) =
        Vault::import_as_new_vault(&external_v1, "same-master-pw").expect("import as new vault");
    expect_that!(summary.imported, eq(1));
    expect_that!(summary.source_format, eq(VaultFormat::V1LegacyAesGcm));
    expect_that!(vault.format(), eq(VaultFormat::V2QuantumHardened));
    expect_that!(
        vault.get("email", "me@example.com").unwrap().password,
        eq("my-old-password")
    );

    let reopened = Vault::unlock("same-master-pw").expect("reopen with same password");
    expect_that!(reopened.count(), eq(1));
}

#[googletest::test]
fn test_vault_health_and_password_analytics() {
    let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
    vault.add("site1", "u1", "password").unwrap(); // weak & reused
    vault.add("site2", "u2", "password").unwrap(); // weak & reused
    vault.add("site3", "u3", "K9#mPx2!vQz8@Lw4$nRt").unwrap(); // strong & unique

    // Make site1 artificially stale (> 90 days)
    if let Some(cred) = vault
        .manager
        .credentials
        .get_mut(&("site1".into(), "u1".into()))
    {
        cred.ts = (Utc::now() - Duration::days(120)).to_rfc3339();
    }

    let health = vault.health_summary();
    expect_that!(health.total, eq(3));
    expect_that!(health.weak_count, eq(2));
    expect_that!(health.strong_count, eq(1));
    expect_that!(health.reused_group_count, eq(1));
    expect_that!(health.reused_keys.len(), eq(2));
    expect_that!(health.stale_keys.len(), eq(1));
    expect_that!(vault.reuse_count_for("site1", "u1"), eq(1));
    expect_that!(vault.reuse_count_for("site3", "u3"), eq(0));

    let weak_analysis = analyze_password("password", &["site1", "u1"]);
    expect_that!(weak_analysis.is_weak(), eq(true));
    let strong_analysis = analyze_password("K9#mPx2!vQz8@Lw4$nRt", &[]);
    expect_that!(strong_analysis.is_strong(), eq(true));
}

#[googletest::test]
fn test_unlock_corrupt_salt_line_reports_corrupt_not_wrong_password() {
    use crate::encryption::encryptor::ENCRYPTED_FILENAME;
    use crate::helpers::directories::get_encrypted_file_path;

    Vault::create(TEST_PASSWORD).expect("create should succeed");
    let path = get_encrypted_file_path(ENCRYPTED_FILENAME);
    std::fs::write(&path, b"%%%not-a-valid-salt%%%\nsome ciphertext bytes here")
        .expect("corrupt the vault file");

    let result = Vault::unlock(TEST_PASSWORD);
    expect_that!(result, err(matches_pattern!(VaultError::Corrupt(_))));
}

#[googletest::test]
fn test_unlock_truncated_file_reports_corrupt_not_wrong_password() {
    use crate::encryption::encryptor::ENCRYPTED_FILENAME;
    use crate::helpers::directories::get_encrypted_file_path;

    let temp = tempfile::TempDir::new().expect("temp");
    let v1 = temp.path().join("v1.enc");
    encrypt_v1_for_test("hello", TEST_PASSWORD, &v1).unwrap();
    let contents = std::fs::read(&v1).expect("read vault file");
    let newline = contents
        .iter()
        .position(|b| *b == b'\n')
        .expect("salt line");
    let mut truncated = contents[..=newline].to_vec();
    truncated.extend_from_slice(b"short");

    let path = get_encrypted_file_path(ENCRYPTED_FILENAME);
    write_bytes_atomic(&path, &truncated).expect("write truncated file");

    let result = Vault::unlock(TEST_PASSWORD);
    expect_that!(result, err(matches_pattern!(VaultError::Corrupt(_))));
}

#[googletest::test]
fn test_unlock_future_version_reports_unsupported_version() {
    use crate::encryption::encryptor::ENCRYPTED_FILENAME;
    use crate::helpers::directories::get_encrypted_file_path;

    Vault::create(TEST_PASSWORD).expect("create should succeed");
    let path = get_encrypted_file_path(ENCRYPTED_FILENAME);
    let mut future =
        encrypt_v2_bytes_with_params(b"", TEST_PASSWORD, KdfParams::TEST_FAST).unwrap();
    future[5] = 7;
    future[8] = 7;
    write_bytes_atomic(&path, &future).unwrap();

    let result = Vault::unlock(TEST_PASSWORD);
    assert!(matches!(result, Err(VaultError::UnsupportedVersion(7))));
}

#[googletest::test]
fn test_file_error_mapping_separates_corruption_from_wrong_password() {
    use crate::types::FileError;

    expect_that!(
        VaultError::from(FileError::CorruptFile("damaged".to_string())),
        matches_pattern!(VaultError::Corrupt(_))
    );
    expect_that!(
        VaultError::from(FileError::InvalidCiphertext("bad tag".to_string())),
        matches_pattern!(VaultError::Corrupt(_))
    );
    expect_that!(
        VaultError::from(FileError::DecryptionError("not utf-8".to_string())),
        matches_pattern!(VaultError::Corrupt(_))
    );
    assert!(matches!(
        VaultError::from(FileError::UnsupportedFormatVersion(9)),
        VaultError::UnsupportedVersion(9)
    ));
    expect_that!(
        VaultError::from(FileError::AuthenticationFailed("tag mismatch".to_string())),
        matches_pattern!(VaultError::WrongPassword)
    );
    expect_that!(
        VaultError::from(FileError::EncryptionError("cipher error".to_string())),
        matches_pattern!(VaultError::Io(_))
    );
    expect_that!(
        VaultError::from(FileError::KeyGenerationError("kdf".to_string())),
        matches_pattern!(VaultError::Io(_))
    );
    expect_that!(
        VaultError::from(FileError::FileReadError("io".to_string())),
        matches_pattern!(VaultError::Io(_))
    );
}

#[googletest::test]
fn test_unused_warning_threshold_constant_consistent() {
    expect_that!(STALE_DAYS_THRESHOLD, eq(90));
}
