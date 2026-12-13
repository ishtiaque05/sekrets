use super::*;
use googletest::prelude::*;
use std::{
    fs::File,
    io::Write,
    path::{Path, PathBuf},
    vec,
};
use temp_env::{with_var, with_vars};
use tempfile::TempDir;

use crate::{
    cli::commands::*,
    interactive::prompt_user_password,
    tests::helpers::{create_temp_plaintext_file, make_encrypted_file},
};
use sekrets_core::{
    encryption::{
        decryptor::{self, decrypt_file},
        encryptor::{
            encrypt_file, encrypt_text, encrypt_v1_for_test, write_bytes_atomic, ENCRYPTED_FILENAME,
        },
        format::V2_MAGIC_PREFIX,
    },
    helpers::directories::{get_encrypted_file_path, get_versions_path},
    secrets::{password_generator::PasswordGenerationError, version_manager},
    VaultError, VaultFormat,
};

fn with_isolated_dir<F>(extra_vars: Vec<(&str, Option<&str>)>, f: F)
where
    F: Fn(&Path),
{
    let dir = TempDir::new().expect("Failed to create temp dir");
    let dir_str = dir.path().to_str().unwrap().to_string();
    let cfg_str = dir.path().join("xdg_config").to_str().unwrap().to_string();
    let data_str = dir.path().join("xdg_data").to_str().unwrap().to_string();
    let vars = {
        let mut v = vec![
            ("SEKRETS_TEST_DIR", Some(dir_str.as_str())),
            ("XDG_CONFIG_HOME", Some(cfg_str.as_str())),
            ("XDG_DATA_HOME", Some(data_str.as_str())),
        ];
        v.extend(extra_vars);
        v
    };
    let wrapped = std::panic::AssertUnwindSafe(f);
    with_vars(vars, || wrapped(dir.path()));
}

#[googletest::test]
fn test_is_test_mode_allowed_in_test_build() {
    expect_that!(sekrets_core::is_test_mode_allowed(), eq(true));
}

#[googletest::test]
fn test_cli_encrypt_parsing() {
    expect_that!(
        Cli::parse_from(vec!["sekrets", "encrypt", "--file", "../fixtures/foo.txt"]).command,
        eq(&Some(Commands::Encrypt {
            file: "../fixtures/foo.txt".to_string()
        }))
    );
}

#[googletest::test]
fn test_missing_file_encrypt() {
    let result = Cli::try_parse_from(vec!["sekrets", "encrypt"]);

    expect_pred!(result.is_err());
    expect_that!(
        result.unwrap_err().to_string(),
        contains_substring("the following required arguments were not provided:\n  --file <FILE>")
    );
}

#[googletest::test]
fn test_cli_update_exclusive_with_subcommand() {
    let update_only = Cli::try_parse_from(vec!["sekrets", "--update"]);
    expect_pred!(update_only.is_ok());
    let parsed = update_only.unwrap();
    expect_that!(parsed.update, eq(true));
    expect_that!(parsed.command, eq(&None));

    let with_sub_after = Cli::try_parse_from(vec!["sekrets", "--update", "find", "-a", "foo"]);
    expect_pred!(with_sub_after.is_err());

    let with_sub_before = Cli::try_parse_from(vec!["sekrets", "find", "-a", "foo", "--update"]);
    expect_pred!(with_sub_before.is_err());
}

#[googletest::test]
fn test_cli_version_list_conflicts_with_switch() {
    expect_pred!(Cli::try_parse_from(vec!["sekrets", "version", "--list"]).is_ok());
    expect_pred!(Cli::try_parse_from(vec!["sekrets", "version", "--switch", "1"]).is_ok());

    let conflict = Cli::try_parse_from(vec!["sekrets", "version", "--list", "--switch", "1"]);
    expect_pred!(conflict.is_err());
}

#[googletest::test]
fn test_cli_decrypt_parsing() {
    expect_that!(
        Cli::parse_from(vec![
            "sekrets",
            "decrypt",
            "--account",
            "github",
            "--account",
            "bank"
        ])
        .command,
        eq(&Some(Commands::Decrypt {
            accounts: vec!["github".to_string(), "bank".to_string()],
            usernames: vec![],
            history: false,
        }))
    );
}

#[googletest::test]
fn test_cli_decrypt_parsing_with_username() {
    expect_that!(
        Cli::parse_from(vec![
            "sekrets",
            "decrypt",
            "--account",
            "github",
            "--account",
            "bank",
            "--username",
            "foo",
            "-u",
            "bar"
        ])
        .command,
        eq(&Some(Commands::Decrypt {
            accounts: vec!["github".to_string(), "bank".to_string()],
            usernames: vec!["foo".to_string(), "bar".to_string()],
            history: false,
        }))
    );
}

#[googletest::test]
fn test_cli_update_creds() {
    expect_that!(
        Cli::parse_from(vec![
            "sekrets",
            "update",
            "--account",
            "github",
            "-u",
            "foo"
        ])
        .command,
        eq(&Some(Commands::Update {
            account: "github".to_string(),
            username: "foo".to_string()
        }))
    );
}

#[googletest::test]
fn test_cli_password_generate() {
    expect_that!(
        Cli::parse_from(vec!["sekrets", "generate", "-p"]).command,
        eq(&Some(Commands::Generate {
            generate_flag: true
        }))
    );
}

#[googletest::test]
fn test_cli_update_failure() {
    let res = Cli::try_parse_from(vec!["sekrets", "update", "--account", "github"]);

    expect_that!(
        res.unwrap_err().to_string(),
        contains_substring(
            "the following required arguments were not provided:\n  --username <USERNAME>"
        )
    );
}

#[googletest::test]
fn test_decrypt_missing_args() {
    let result = Cli::try_parse_from(vec!["sekrets", "decrypt"]);

    expect_pred!(result.is_err());
    expect_that!(
        result.unwrap_err().to_string(),
        contains_substring("the following required arguments were not provided:\n  --account")
    );
}

#[googletest::test]
fn test_decrypt_account_not_equal_username() {
    with_isolated_dir(vec![], |_| {
        let result = run(Cli::parse_from(vec![
            "sekrets", "decrypt", "-a", "bank", "-u", "foo", "-a", "bar",
        ]));

        expect_pred!(result.is_err());
        expect_that!(
            result.unwrap_err().to_string(),
            contains_substring("Mismatched accounts and usernames")
        );
    });
}

#[googletest::test]
fn test_decrypt_account_equal_username() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let file_path = create_temp_plaintext_file(
            "github - username: foo, password: bar\nbank - username: abc, password: efg",
        );

        let pass = prompt_user_password();
        let _ = encrypt_file(file_path.path(), &pass).expect("Encryption failed");

        let result = run(Cli::parse_from(vec![
            "sekrets", "decrypt", "-a", "bank", "-u", "abc", "-a", "github", "-u", "foo",
        ]));

        expect_pred!(result.is_ok());
    });
}

#[googletest::test]
fn test_run_encrypt_command() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let temp_dir = TempDir::new().expect("Failed to create temporary directory");
        let file_path = temp_dir.path().join("test_input.txt");

        let mut file = File::create(&file_path).expect("Failed to create file");
        writeln!(file, "github - username: foo, password: bar").expect("Failed to write to file");

        expect_pred!(run(Cli::parse_from(vec![
            "sekrets",
            "encrypt",
            "--file",
            file_path.to_str().unwrap()
        ]))
        .is_ok());

        expect_pred!(get_encrypted_file_path(ENCRYPTED_FILENAME).exists());
    });
}

#[googletest::test]
fn test_encrypt_snapshots_existing_vault_before_overwrite() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let first = create_temp_plaintext_file("first - username: u1, password: p1");
        let second = create_temp_plaintext_file("second - username: u2, password: p2");

        expect_pred!(encrypt::handle_encrypt(first.path().to_str().unwrap()).is_ok());
        expect_pred!(!get_versions_path().join("sekrets.v1.enc").exists());

        expect_pred!(encrypt::handle_encrypt(second.path().to_str().unwrap()).is_ok());
        let v1_path = get_versions_path().join("sekrets.v1.enc");
        expect_pred!(v1_path.exists());
        let v1_data = decrypt_file(&v1_path, "foo").unwrap();
        expect_that!(v1_data, contains_substring("first"));

        let active_data = decrypt_file(get_encrypted_file_path(ENCRYPTED_FILENAME), "foo").unwrap();
        expect_that!(active_data, contains_substring("second"));

        // Missing input file must fail before creating another snapshot.
        expect_pred!(encrypt::handle_encrypt("/nonexistent/input.txt").is_err());
        expect_pred!(!get_versions_path().join("sekrets.v2.enc").exists());
    });
}

#[googletest::test]
fn test_run_decrypt_command() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let file_path = create_temp_plaintext_file("github - username: foo, password: bar");

        let pass = prompt_user_password();
        let _ = encrypt_file(file_path.path(), &pass).expect("Encryption failed");

        expect_pred!(run(Cli::parse_from(vec![
            "sekrets",
            "decrypt",
            "--account",
            "github"
        ]))
        .is_ok());
    });
}

#[googletest::test]
fn test_prompt_user_password_mocked() {
    with_var("TEST_MODE", Some("1"), || {
        expect_that!(prompt_user_password(), eq("foo"));
    });
}

#[googletest::test]
fn test_run_copy_command() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let dest_dir = TempDir::new().expect("Failed to create destination directory");
        let file_path = create_temp_plaintext_file("hello rust");

        let pass = prompt_user_password();
        let _ = encrypt_file(file_path.path(), &pass).expect("Failed to encrypt file");

        expect_pred!(run(Cli::parse_from(vec![
            "sekrets",
            "copy",
            "--dest",
            dest_dir.path().to_str().unwrap(),
        ]))
        .is_ok());

        expect_pred!(dest_dir.path().join(ENCRYPTED_FILENAME).exists());
    });
}

#[googletest::test]
fn test_copy_validates_source_and_dest() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |dir| {
        let dest_dir = TempDir::new().expect("Failed to create destination directory");
        let no_vault = copy::handle_copy(dest_dir.path().to_str().unwrap());
        expect_that!(
            no_vault.unwrap_err().downcast_ref::<VaultError>(),
            some(matches_pattern!(VaultError::FileNotFound(_)))
        );

        let _ = make_encrypted_file("github - username: foo, password: bar");
        let missing_dest = copy::handle_copy("/nonexistent/copy/dest");
        expect_pred!(missing_dest.is_err());

        let file_dest = dir.join("not_a_dir");
        std::fs::write(&file_dest, b"x").unwrap();
        expect_pred!(copy::handle_copy(file_dest.to_str().unwrap()).is_err());
    });
}

#[googletest::test]
fn test_run_append_command() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let file_path = create_temp_plaintext_file("github - username: foo, password: bar");
        let _ = encrypt_file(file_path.path(), "foo").expect("Failed to encrypt file");

        expect_pred!(run(Cli::parse_from(vec![
            "sekrets",
            "append",
            "--account",
            "bank",
            "--username",
            "john_doe",
        ]))
        .is_ok());

        let decrypted_data =
            decryptor::decrypt_file(get_encrypted_file_path(ENCRYPTED_FILENAME), "foo")
                .expect("Failed to decrypt file");

        expect_that!(decrypted_data, contains_substring("bank"));
        expect_that!(decrypted_data, contains_substring("john_doe"));
    });
}

#[googletest::test]
fn test_run_append_mismatched_accounts_usernames() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let file_path = create_temp_plaintext_file("github - username: foo, password: bar");
        let pass = prompt_user_password();
        let _ = encrypt_file(file_path.path(), &pass).expect("Failed to encrypt file");

        let result = run(Cli::parse_from(vec![
            "sekrets",
            "append",
            "--account",
            "bank",
            "--username",
            "john_doe",
            "--account",
            "email",
        ]));

        expect_pred!(result.is_err());
        expect_that!(
            result.unwrap_err().to_string(),
            contains_substring("Mismatched accounts and usernames")
        );
    });
}

#[googletest::test]
fn test_run_append_no_encrypted_file() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let result = run(Cli::parse_from(vec![
            "sekrets",
            "append",
            "--account",
            "bank",
            "--username",
            "john_doe",
        ]));

        expect_pred!(result.is_err());
        expect_that!(
            result.unwrap_err().to_string(),
            contains_substring("does not exist! Encrypt file first")
        );
    });
}

#[googletest::test]
fn test_append_accepts_y_and_refuses_save_when_migration_declined() {
    with_isolated_dir(
        vec![
            ("TEST_MODE", Some("1")),
            ("TEST_PASSWORD_INTERACTIVE", Some("y")),
        ],
        |_| {
            // Legacy flat-text vault requiring migration: declining must abort without overwriting!
            let enc_path = make_encrypted_file("bank - username: foo, password: oldpass");
            let before_bytes = std::fs::read(&enc_path).unwrap();

            let declined =
                append::handle_append_with(&["github".to_string()], &["alice".to_string()], |_| {
                    Ok(false)
                });
            expect_pred!(declined.is_err());
            expect_that!(std::fs::read(&enc_path).unwrap(), eq(&before_bytes));
            expect_pred!(!get_versions_path().join("sekrets.v1.enc").exists());

            // Now allow migration and test "y" confirmation on existing credential.
            let accepted = append::handle_append(&["bank".to_string()], &["foo".to_string()]);
            expect_pred!(accepted.is_ok());
            let data = decrypt_file(&enc_path, "foo").unwrap();
            expect_that!(data, contains_substring("bar"));
        },
    );
}

#[googletest::test]
fn test_handle_update() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let pass = prompt_user_password();
        let _ = make_encrypted_file("github - username: git, password: change_me");
        let _ = run(Cli::parse_from(vec![
            "sekrets",
            "update",
            "--account",
            "github",
            "--username",
            "git",
        ]));

        let decrypted_data =
            decryptor::decrypt_file(get_encrypted_file_path(ENCRYPTED_FILENAME), &pass)
                .expect("Failed to decrypt file");

        expect_that!(decrypted_data, contains_substring("github"));
        expect_that!(decrypted_data, contains_substring("git"));
        expect_that!(decrypted_data, contains_substring("bar"));
    });
}

#[googletest::test]
fn test_handle_update_username_not_found() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let file_path = create_temp_plaintext_file("github - username: me, password: change_me");
        let pass = prompt_user_password();
        let _ = encrypt_file(file_path.path(), &pass).expect("Failed to encrypt file");

        let _ = update::handle_update("github".to_string(), "unknown".to_string());

        let decrypted_data =
            decryptor::decrypt_file(get_encrypted_file_path(ENCRYPTED_FILENAME), &pass)
                .expect("Failed to decrypt file");

        expect_that!(decrypted_data, contains_substring("github"));
        expect_that!(decrypted_data, contains_substring("me"));
        expect_that!(decrypted_data, contains_substring("change_me"));
    });
}

#[googletest::test]
fn test_handle_update_failure() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let res = update::handle_update("github".to_string(), "unknown".to_string());

        expect_that!(
            res.unwrap_err().to_string(),
            contains_substring("Failed to read file: No such file or directory")
        );
    });
}

#[googletest::test]
fn test_generate_strong_password() {
    with_var("TEST_MODE", Some("1"), || {
        expect_that!(generate::generate_strong_password(true), ok(()));
        expect_that!(
            generate::generate_strong_password(false)
                .unwrap_err()
                .downcast_ref::<PasswordGenerationError>(),
            some(eq(&PasswordGenerationError::NoChoiceSelected))
        );
    });
}

#[googletest::test]
fn test_print_credentials_fail() {
    with_isolated_dir(vec![], |_| {
        make_encrypted_file("bank - username: foo, password: bar");

        let res = decrypt::print_credentials(&["git".to_string()], vec![], false);

        expect_that!(res, ok(()));
    });
}

#[googletest::test]
fn test_handle_append_success_nonexisting_acc() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let encrypted_file_path = make_encrypted_file("bank - username: foo, password: bar");
        let _ = append::handle_append(&["github".to_string()], &["git".to_string()]);

        let data = decrypt_file(&encrypted_file_path, &prompt_user_password()).unwrap();

        expect_that!(data, contains_substring("github"));
        expect_that!(data, contains_substring("git"));
        expect_that!(data, contains_substring("bar"));
    });
}

#[googletest::test]
fn test_handle_append_success_existing_acc_pass_update() {
    with_isolated_dir(
        vec![
            ("TEST_PASSWORD_INTERACTIVE", Some("yes")),
            ("TEST_MODE", Some("1")),
        ],
        |_| {
            let encrypted_file_path =
                make_encrypted_file("bank - username: foo, password: willbechanged");
            let _ = append::handle_append(&["bank".to_string()], &["foo".to_string()]);

            let data = decrypt_file(&encrypted_file_path, &prompt_user_password()).unwrap();

            expect_that!(data, contains_substring("bank"));
            expect_that!(data, contains_substring("foo"));
            expect_that!(data, contains_substring("bar"));
        },
    );
}

#[googletest::test]
fn test_confirm_interactive_pass_mode() {
    with_var("TEST_PASSWORD_INTERACTIVE", Some("no"), || {
        expect_that!(util::confirm_interactive_pass_mode().unwrap(), eq("no"));
    });

    with_var("TEST_PASSWORD_INTERACTIVE", Some("yes"), || {
        expect_that!(util::confirm_interactive_pass_mode().unwrap(), eq("yes"));
    });
}

#[googletest::test]
fn find_account_cmd() {
    expect_that!(
        Cli::parse_from(vec!["sekrets", "find", "--account", "foo"]).command,
        eq(&Some(Commands::Find {
            account: "foo".to_string(),
        }))
    );
}

#[googletest::test]
fn find_account_cmd_err() {
    let result = Cli::try_parse_from(vec!["sekrets", "find"]);

    expect_pred!(result.is_err());
    expect_that!(
        result.unwrap_err().to_string(),
        contains_substring(
            "the following required arguments were not provided:\n  --account <ACCOUNT>"
        )
    );
}

#[googletest::test]
fn find_account_cmd_success() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let _ = make_encrypted_file("bank - username: foo, password: bar");
        let res = run(Cli::parse_from(vec!["sekrets", "find", "--account", "foo"]));

        expect_pred!(res.is_ok());
    });
}

#[googletest::test]
fn test_cli_export_parsing() {
    expect_that!(
        Cli::parse_from(vec!["sekrets", "export", "--output", "/tmp/out.txt"]).command,
        eq(&Some(Commands::Export {
            output: "/tmp/out.txt".to_string()
        }))
    );
}

#[googletest::test]
fn test_cli_export_missing_output() {
    let result = Cli::try_parse_from(vec!["sekrets", "export"]);

    expect_pred!(result.is_err());
    expect_that!(
        result.unwrap_err().to_string(),
        contains_substring(
            "the following required arguments were not provided:\n  --output <OUTPUT>"
        )
    );
}

#[googletest::test]
fn test_confirm_overwrite_yes() {
    with_var("TEST_CONFIRM_OVERWRITE", Some("yes"), || {
        expect_that!(util::confirm_overwrite("/tmp/test.txt"), eq(true));
    });
    with_var("TEST_CONFIRM_OVERWRITE", Some("y"), || {
        expect_that!(util::confirm_overwrite("/tmp/test.txt"), eq(true));
    });
}

#[googletest::test]
fn test_confirm_overwrite_no() {
    with_var("TEST_CONFIRM_OVERWRITE", Some("no"), || {
        expect_that!(util::confirm_overwrite("/tmp/test.txt"), eq(false));
    });
}

#[googletest::test]
fn test_export_writes_decrypted_file() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let original_content =
            "github - username: foo, password: bar\nbank - username: abc, password: efg";
        let _ = make_encrypted_file(original_content);

        let output_dir = TempDir::new().expect("Failed to create temp dir");
        let output_path = output_dir.path().join("exported.txt");

        let result = run(Cli::parse_from(vec![
            "sekrets",
            "export",
            "--output",
            output_path.to_str().unwrap(),
        ]));

        expect_pred!(result.is_ok());
        let exported = std::fs::read_to_string(&output_path).expect("Failed to read exported file");
        expect_that!(exported, eq(original_content));

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&output_path)
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            expect_that!(mode, eq(0o600));
        }
    });
}

#[googletest::test]
fn test_export_skips_when_overwrite_declined() {
    with_isolated_dir(
        vec![
            ("TEST_MODE", Some("1")),
            ("TEST_CONFIRM_OVERWRITE", Some("no")),
        ],
        |_| {
            let _ = make_encrypted_file("github - username: foo, password: bar");

            let output_dir = TempDir::new().expect("Failed to create temp dir");
            let output_path = output_dir.path().join("existing.txt");
            std::fs::write(&output_path, "original content").expect("Failed to write");

            let result = run(Cli::parse_from(vec![
                "sekrets",
                "export",
                "--output",
                output_path.to_str().unwrap(),
            ]));

            expect_pred!(result.is_ok());
            let content = std::fs::read_to_string(&output_path).expect("Failed to read");
            expect_that!(content, eq("original content"));
        },
    );
}

#[googletest::test]
fn test_export_overwrites_when_confirmed() {
    with_isolated_dir(
        vec![
            ("TEST_MODE", Some("1")),
            ("TEST_CONFIRM_OVERWRITE", Some("yes")),
        ],
        |_| {
            let original_content = "github - username: foo, password: bar";
            let _ = make_encrypted_file(original_content);

            let output_dir = TempDir::new().expect("Failed to create temp dir");
            let output_path = output_dir.path().join("existing.txt");
            std::fs::write(&output_path, "old content").expect("Failed to write");

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&output_path, std::fs::Permissions::from_mode(0o644))
                    .unwrap();
            }

            let result = run(Cli::parse_from(vec![
                "sekrets",
                "export",
                "--output",
                output_path.to_str().unwrap(),
            ]));

            expect_pred!(result.is_ok());
            let content = std::fs::read_to_string(&output_path).expect("Failed to read");
            expect_that!(content, eq(original_content));

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = std::fs::metadata(&output_path)
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777;
                expect_that!(mode, eq(0o600));
            }
        },
    );
}

#[googletest::test]
fn test_export_fails_with_wrong_password() {
    with_isolated_dir(
        vec![
            ("TEST_MODE", Some("1")),
            ("USER_TEST_PASS", Some("wrong_password")),
        ],
        |_| {
            let file_path = create_temp_plaintext_file("github - username: foo, password: bar");
            let _ = encrypt_file(file_path.path(), "correct_password").expect("Encryption failed");

            let output_dir = TempDir::new().expect("Failed to create temp dir");
            let output_path = output_dir.path().join("exported.txt");

            let result = run(Cli::parse_from(vec![
                "sekrets",
                "export",
                "--output",
                output_path.to_str().unwrap(),
            ]));

            expect_pred!(result.is_err());
            expect_that!(
                result.unwrap_err().downcast_ref::<VaultError>(),
                some(matches_pattern!(VaultError::WrongPassword))
            );
            expect_pred!(!output_path.exists());
        },
    );
}

#[googletest::test]
fn test_export_fails_with_invalid_output_path() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let _ = make_encrypted_file("github - username: foo, password: bar");

        let result = run(Cli::parse_from(vec![
            "sekrets",
            "export",
            "--output",
            "/nonexistent/directory/output.txt",
        ]));

        expect_pred!(result.is_err());
    });
}

#[googletest::test]
fn test_export_fails_no_encrypted_file() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        let output_dir = TempDir::new().expect("Failed to create temp dir");
        let output_path = output_dir.path().join("exported.txt");

        let result = run(Cli::parse_from(vec![
            "sekrets",
            "export",
            "--output",
            output_path.to_str().unwrap(),
        ]));

        expect_pred!(result.is_err());
        let err = result.unwrap_err();
        expect_that!(
            err.downcast_ref::<VaultError>(),
            some(matches_pattern!(VaultError::FileNotFound(_)))
        );
        expect_that!(err.to_string(), contains_substring("No sekrets file found"));
    });
}

#[googletest::test]
fn test_version_switch_restores_v1_snapshot_and_validates_passwords() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |dir| {
        // Active vault uses v2 with password "current-pw".
        encrypt_text(
            r#"{"account":"active","username":"u2","password":"p2","ts":"2026-01-01T00:00:00Z","history":[]}"#,
            "current-pw",
        )
        .unwrap();

        // Snapshot v1 uses legacy v1 crypto + flat-text payload with password "v1-pw".
        let v1_path = version_manager::get_version_file_path(1);
        encrypt_v1_for_test("legacy - username: u1, password: p1", "v1-pw", &v1_path).unwrap();

        // Out-of-range version fails validation.
        let bad_num = version::handle_version(false, Some(6));
        expect_that!(
            bad_num.unwrap_err().downcast_ref::<VaultError>(),
            some(matches_pattern!(VaultError::Validation(_)))
        );
        let zero_num = version::handle_version(false, Some(0));
        expect_that!(
            zero_num.unwrap_err().downcast_ref::<VaultError>(),
            some(matches_pattern!(VaultError::Validation(_)))
        );

        // Wrong version password fails with WrongPassword and leaves active vault intact.
        let wrong_ver_pw = version::switch_version_with(
            1,
            || Ok(zeroize::Zeroizing::new("wrong-v1-pw".to_string())),
            || Ok(zeroize::Zeroizing::new("current-pw".to_string())),
        );
        expect_that!(
            wrong_ver_pw.unwrap_err().downcast_ref::<VaultError>(),
            some(matches_pattern!(VaultError::WrongPassword))
        );
        expect_pred!(!get_versions_path().join("sekrets.v2.enc").exists());

        // Wrong current password fails BEFORE snapshotting or modifying active vault!
        let wrong_cur_pw = version::switch_version_with(
            1,
            || Ok(zeroize::Zeroizing::new("v1-pw".to_string())),
            || Ok(zeroize::Zeroizing::new("typo-pw".to_string())),
        );
        expect_that!(
            wrong_cur_pw.unwrap_err().downcast_ref::<VaultError>(),
            some(matches_pattern!(VaultError::WrongPassword))
        );
        expect_pred!(!get_versions_path().join("sekrets.v2.enc").exists());
        let still_active =
            decrypt_file(get_encrypted_file_path(ENCRYPTED_FILENAME), "current-pw").unwrap();
        expect_that!(still_active, contains_substring("active"));

        // Valid switch: restores v1 legacy payload normalized to JSONL and saved as v2!
        let ok_res = version::switch_version_with(
            1,
            || Ok(zeroize::Zeroizing::new("v1-pw".to_string())),
            || Ok(zeroize::Zeroizing::new("current-pw".to_string())),
        );
        expect_pred!(ok_res.is_ok());

        let active_path = get_encrypted_file_path(ENCRYPTED_FILENAME);
        expect_that!(
            decryptor::detect_file_format(&active_path).unwrap(),
            eq(VaultFormat::V2QuantumHardened)
        );
        let (restored_text, _) =
            decryptor::decrypt_file_with_format(&active_path, "current-pw").unwrap();
        expect_that!(restored_text, contains_substring("\"account\":\"legacy\""));
        expect_that!(restored_text, contains_substring("\"username\":\"u1\""));
        expect_that!(restored_text, contains_substring("\"password\":\"p1\""));

        // Previous active vault was backed up to v2.
        let v2_path = get_versions_path().join("sekrets.v2.enc");
        expect_pred!(v2_path.exists());
        expect_that!(
            decrypt_file(&v2_path, "current-pw").unwrap(),
            contains_substring("active")
        );

        // Corrupt and unsupported version files report distinct errors.
        let corrupt_v3 = version_manager::get_version_file_path(3);
        write_bytes_atomic(&corrupt_v3, b"not-base64-at-all").unwrap();
        let corrupt_res = version::switch_version_with(
            3,
            || Ok(zeroize::Zeroizing::new("pw".to_string())),
            || Ok(zeroize::Zeroizing::new("current-pw".to_string())),
        );
        expect_that!(
            corrupt_res.unwrap_err().downcast_ref::<VaultError>(),
            some(matches_pattern!(VaultError::Corrupt(_)))
        );

        let future_v4 = version_manager::get_version_file_path(4);
        let mut future_bytes = vec![0u8; 100];
        future_bytes[..5].copy_from_slice(&V2_MAGIC_PREFIX);
        future_bytes[5] = 99;
        write_bytes_atomic(&future_v4, &future_bytes).unwrap();
        let future_res = version::switch_version_with(
            4,
            || Ok(zeroize::Zeroizing::new("pw".to_string())),
            || Ok(zeroize::Zeroizing::new("current-pw".to_string())),
        );
        expect_pred!(matches!(
            future_res.unwrap_err().downcast_ref::<VaultError>(),
            Some(VaultError::UnsupportedVersion(99))
        ));

        let _ = dir;
    });
}

#[googletest::test]
fn test_import_v1_to_v2_and_error_discrimination_and_corrupt_recovery() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |dir| {
        let v1_import_path = PathBuf::from(dir).join("legacy_v1.enc");
        encrypt_v1_for_test(
            "github - username: alice, password: secret-v1-password",
            "import-pw",
            &v1_import_path,
        )
        .unwrap();

        // 1. Import when no existing vault exists yet -> creates v2 JSONL active vault.
        let first_import = import::handle_import_with(
            v1_import_path.to_str().unwrap(),
            || unreachable!("should not prompt current password when no vault exists"),
            || Ok(zeroize::Zeroizing::new("import-pw".to_string())),
        );
        expect_pred!(first_import.is_ok());

        let active_path = get_encrypted_file_path(ENCRYPTED_FILENAME);
        expect_that!(
            decryptor::detect_file_format(&active_path).unwrap(),
            eq(VaultFormat::V2QuantumHardened)
        );
        let active_data = decrypt_file(&active_path, "import-pw").unwrap();
        expect_that!(active_data, contains_substring("\"account\":\"github\""));
        expect_that!(active_data, contains_substring("\"username\":\"alice\""));

        // 2. Wrong import password -> WrongPassword, active vault unchanged.
        let wrong_pw_import = import::handle_import_with(
            v1_import_path.to_str().unwrap(),
            || Ok(zeroize::Zeroizing::new("import-pw".to_string())),
            || Ok(zeroize::Zeroizing::new("wrong-import-pw".to_string())),
        );
        expect_that!(
            wrong_pw_import.unwrap_err().downcast_ref::<VaultError>(),
            some(matches_pattern!(VaultError::WrongPassword))
        );

        // 3. Corrupt import file -> Corrupt (not WrongPassword).
        let corrupt_import_path = dir.join("corrupt.enc");
        std::fs::write(&corrupt_import_path, b"truncated-garbage").unwrap();
        let corrupt_import = import::handle_import_with(
            corrupt_import_path.to_str().unwrap(),
            || Ok(zeroize::Zeroizing::new("import-pw".to_string())),
            || Ok(zeroize::Zeroizing::new("import-pw".to_string())),
        );
        expect_that!(
            corrupt_import.unwrap_err().downcast_ref::<VaultError>(),
            some(matches_pattern!(VaultError::Corrupt(_)))
        );

        // 4. Unsupported future format import -> UnsupportedVersion.
        let future_import_path = dir.join("future.enc");
        let mut future_bytes = vec![0u8; 100];
        future_bytes[..5].copy_from_slice(&V2_MAGIC_PREFIX);
        future_bytes[5] = 42;
        std::fs::write(&future_import_path, &future_bytes).unwrap();
        let future_import = import::handle_import_with(
            future_import_path.to_str().unwrap(),
            || Ok(zeroize::Zeroizing::new("import-pw".to_string())),
            || Ok(zeroize::Zeroizing::new("import-pw".to_string())),
        );
        expect_pred!(matches!(
            future_import.unwrap_err().downcast_ref::<VaultError>(),
            Some(VaultError::UnsupportedVersion(42))
        ));

        // 5. Corrupt/unreadable current vault -> backs it up and recovers cleanly!
        write_bytes_atomic(&active_path, b"corrupted-vault-bytes").unwrap();
        let recovered = import::handle_import_with(
            v1_import_path.to_str().unwrap(),
            || Ok(zeroize::Zeroizing::new("anything".to_string())),
            || Ok(zeroize::Zeroizing::new("import-pw".to_string())),
        );
        expect_pred!(recovered.is_ok());
        expect_pred!(get_versions_path().join("sekrets.v1.enc").exists());
        let recovered_data = decrypt_file(&active_path, "import-pw").unwrap();
        expect_that!(recovered_data, contains_substring("alice"));
    });
}

#[googletest::test]
fn test_check_and_migrate_upgrades_v1_crypto_and_reports_actual_slot() {
    with_isolated_dir(vec![("TEST_MODE", Some("1"))], |_| {
        // Pre-populate slot v1 so the next migration writes to slot v2.
        let existing_v1 = version_manager::get_version_file_path(1);
        write_bytes_atomic(&existing_v1, b"prior-snapshot").unwrap();

        let active_path = get_encrypted_file_path(ENCRYPTED_FILENAME);
        let jsonl = r#"{"account":"github","username":"u","password":"p","ts":"2026-01-01T00:00:00Z","history":[]}"#;
        encrypt_v1_for_test(jsonl, "foo", &active_path).unwrap();

        let manager = util::open_credential_manager("foo").unwrap();
        expect_that!(manager.format, eq(VaultFormat::V1LegacyAesGcm));
        expect_that!(manager.needs_migration, eq(false));
        expect_that!(util::needs_upgrade(&manager), eq(true));

        let migrated = util::check_and_migrate(&manager).unwrap();
        expect_that!(migrated, eq(true));
        expect_that!(
            decryptor::detect_file_format(&active_path).unwrap(),
            eq(VaultFormat::V2QuantumHardened)
        );
        expect_pred!(version_manager::get_version_file_path(2).exists());
    });
}

#[googletest::test]
fn test_cli_migrate_and_import_merge_parsing() {
    let cli_migrate = Cli::try_parse_from(["sekrets", "migrate"]).unwrap();
    expect_that!(
        cli_migrate.command,
        eq(&Some(Commands::Migrate { file: None }))
    );

    let cli_migrate_file =
        Cli::try_parse_from(["sekrets", "migrate", "-f", "/tmp/old.enc"]).unwrap();
    expect_that!(
        cli_migrate_file.command,
        eq(&Some(Commands::Migrate {
            file: Some("/tmp/old.enc".to_string())
        }))
    );

    let cli_import_merge =
        Cli::try_parse_from(["sekrets", "import", "-f", "/tmp/old.enc", "--merge"]).unwrap();
    expect_that!(
        cli_import_merge.command,
        eq(&Some(Commands::Import {
            file: "/tmp/old.enc".to_string(),
            merge: true
        }))
    );
}

#[googletest::test]
fn test_migrate_upgrades_v1_flat_text_with_backup_and_merges_external_enc() {
    with_isolated_dir(vec![], |dir| {
        let active_path = get_encrypted_file_path(ENCRYPTED_FILENAME);
        encrypt_v1_for_test(
            "github - username: alice, password: existing-password",
            "master-pw",
            &active_path,
        )
        .unwrap();

        migrate::migrate_active_vault_with(|| Ok(zeroize::Zeroizing::new("master-pw".into())))
            .unwrap();

        expect_that!(
            decryptor::detect_file_format(&active_path).unwrap(),
            eq(VaultFormat::V2QuantumHardened)
        );
        expect_pred!(version_manager::get_version_file_path(1).exists());

        // Second external legacy .enc with an existing conflict and a new entry -> Merge keeps alice intact.
        let external_v1 = dir.join("external_v1.enc");
        encrypt_v1_for_test(
            "github - username: alice, password: should-not-overwrite\nbank - username: bob, password: bank-password",
            "external-pw",
            &external_v1,
        )
        .unwrap();

        import::merge_or_init_from_enc_with(
            external_v1.to_str().unwrap(),
            || Ok(zeroize::Zeroizing::new("master-pw".into())),
            || Ok(zeroize::Zeroizing::new("external-pw".into())),
        )
        .unwrap();

        let decrypted = decrypt_file(&active_path, "master-pw").unwrap();
        expect_that!(decrypted, contains_substring("existing-password"));
        expect_that!(decrypted, not(contains_substring("should-not-overwrite")));
        expect_that!(decrypted, contains_substring("bank-password"));

        // Unsupported future version header -> explicit UnsupportedVersion mismatch error.
        let mut future_bytes = vec![0u8; 100];
        future_bytes[..5].copy_from_slice(&V2_MAGIC_PREFIX);
        future_bytes[5] = 99;
        write_bytes_atomic(&active_path, &future_bytes).unwrap();
        let mismatch =
            migrate::migrate_active_vault_with(|| Ok(zeroize::Zeroizing::new("master-pw".into())));
        expect_pred!(matches!(
            mismatch.unwrap_err().downcast_ref::<VaultError>(),
            Some(VaultError::UnsupportedVersion(99))
        ));
    });
}
