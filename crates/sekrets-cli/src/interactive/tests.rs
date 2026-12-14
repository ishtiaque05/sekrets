use std::io::Cursor;

use super::*;
use googletest::prelude::*;
use temp_env::with_vars;

#[googletest::test]
fn test_interactive_mode_in_test_mode() {
    with_vars(
        vec![
            ("PASSWORD_GENERATOR_CHOICE", Some("4")),
            ("USER_TEST_PASS", Some("A^u4IfqU#PRla8+e")),
        ],
        || {
            let result = interactive_mode();
            expect_that!(result.unwrap(), eq(&"A^u4IfqU#PRla8+e".to_string()));
        },
    );
}

#[googletest::test]
fn test_interactive_mode_weak_pass_opt_4() {
    with_vars(
        vec![
            ("PASSWORD_GENERATOR_CHOICE", Some("4")),
            ("USER_TEST_PASS", Some("foo")),
        ],
        || {
            let result = interactive_mode();
            expect_that!(
                result,
                err(matches_pattern!(PasswordGenerationError::IsWeak))
            );
        },
    );
}

#[googletest::test]
fn test_interactive_mode_weak_invalid_opt() {
    with_vars(
        vec![
            ("PASSWORD_GENERATOR_CHOICE", Some("5")),
            ("USER_TEST_PASS", Some("foo")),
        ],
        || {
            let result = interactive_mode();
            expect_that!(
                result,
                err(matches_pattern!(PasswordGenerationError::NoChoiceSelected))
            );
        },
    );
}

#[googletest::test]
fn test_interactive_validates_choice_before_reading_length() {
    with_vars(
        vec![
            ("TEST_MODE", None::<&str>),
            ("PASSWORD_GENERATOR_CHOICE", None::<&str>),
        ],
        || {
            // Only one line ("5\n") is provided; if length were read before validating choice,
            // it would fail with unexpected EOF instead of NoChoiceSelected.
            let mut reader = Cursor::new(b"5\n".as_slice());
            let result = try_interactive_mode_with(&mut reader, || {
                unreachable!("prompt_password should not be called for invalid choice")
            });
            expect_that!(
                result
                    .unwrap_err()
                    .downcast_ref::<PasswordGenerationError>(),
                some(eq(&PasswordGenerationError::NoChoiceSelected))
            );
        },
    );
}

#[googletest::test]
fn test_interactive_rejects_zero_length_and_generates_for_valid_length() {
    with_vars(
        vec![
            ("TEST_MODE", None::<&str>),
            ("PASSWORD_GENERATOR_CHOICE", None::<&str>),
        ],
        || {
            let mut zero_reader = Cursor::new(b"1\n0\n".as_slice());
            let zero_res = try_interactive_mode_with(&mut zero_reader, || unreachable!());
            expect_that!(
                zero_res.unwrap_err().to_string(),
                contains_substring("greater than 0")
            );

            let mut valid_reader = Cursor::new(b"1\n24\n".as_slice());
            let generated =
                try_interactive_mode_with(&mut valid_reader, || unreachable!()).unwrap();
            expect_that!(generated.chars().count(), eq(24));
        },
    );
}
