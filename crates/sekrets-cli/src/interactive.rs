use std::io::{self, BufRead, Write};

use sekrets_core::analyze_password;
use sekrets_core::secrets::password_generator::{
    is_password_strong, PasswordGenerationError, PasswordGenerator,
};
use zeroize::Zeroizing;

/// Prompts for a password without echoing input, returning an error on I/O failure.
///
/// Test environment overrides (`TEST_MODE`, `USER_TEST_PASS`) are strictly gated behind
/// [`sekrets_core::is_test_mode_allowed()`] so release binaries never bypass interactive entry.
pub fn try_prompt_user_password() -> anyhow::Result<String> {
    if sekrets_core::is_test_mode_allowed() {
        #[cfg(test)]
        {
            if std::env::var("TEST_MODE").is_ok() || std::env::var("USER_TEST_PASS").is_ok() {
                return Ok(std::env::var("USER_TEST_PASS").unwrap_or_else(|_| "foo".to_string()));
            }
            return Ok("foo".to_string());
        }

        #[cfg(not(test))]
        {
            if std::env::var("TEST_MODE").is_ok() {
                return Ok("foo".to_string());
            }
            if let Ok(pass) = std::env::var("USER_TEST_PASS") {
                return Ok(pass);
            }
        }
    }

    print!("Enter your password: ");
    io::stdout().flush()?;
    Ok(rpassword::read_password()?)
}

#[cfg(test)]
pub fn prompt_user_password() -> String {
    try_prompt_user_password().unwrap_or_default()
}

enum NumericInput {
    Number(usize),
    Invalid,
    Eof,
}

fn read_usize_from<R: BufRead>(reader: &mut R) -> io::Result<NumericInput> {
    let mut input = String::new();
    let bytes = reader.read_line(&mut input)?;
    if bytes == 0 {
        return Ok(NumericInput::Eof);
    }
    match input.trim().parse::<usize>() {
        Ok(n) => Ok(NumericInput::Number(n)),
        Err(_) => Ok(NumericInput::Invalid),
    }
}

fn read_choice_from<R: BufRead>(reader: &mut R) -> anyhow::Result<usize> {
    if sekrets_core::is_test_mode_allowed() {
        if let Ok(val) = std::env::var("PASSWORD_GENERATOR_CHOICE") {
            return Ok(val.trim().parse::<usize>().unwrap_or(0));
        }
    }

    match read_usize_from(reader)? {
        NumericInput::Number(n) => Ok(n),
        NumericInput::Invalid => Ok(0),
        NumericInput::Eof => Err(anyhow::anyhow!(
            "Unexpected end of input while reading choice"
        )),
    }
}

fn read_length_from<R: BufRead>(reader: &mut R) -> anyhow::Result<usize> {
    match read_usize_from(reader)? {
        NumericInput::Number(n) if n > 0 => Ok(n),
        NumericInput::Number(_) => Err(anyhow::anyhow!("Password length must be greater than 0")),
        NumericInput::Invalid => Err(anyhow::anyhow!("Invalid password length")),
        NumericInput::Eof => Err(anyhow::anyhow!(
            "Unexpected end of input while reading password length"
        )),
    }
}

/// Interactive password creation/entry mode returning `Result<String, anyhow::Error>`.
///
/// Propagates I/O failures instead of panicking and surfaces [`PasswordGenerationError`]
/// (which callers can downcast if needed).
pub fn try_interactive_mode() -> anyhow::Result<String> {
    #[cfg(test)]
    {
        // Unit tests invoke `interactive_mode()` without piped stdin; provide default length 16.
        let mut fallback = io::Cursor::new(b"16\n".as_slice());
        try_interactive_mode_with(&mut fallback, try_prompt_user_password)
    }
    #[cfg(not(test))]
    {
        let stdin = io::stdin();
        let mut handle = stdin.lock();
        try_interactive_mode_with(&mut handle, try_prompt_user_password)
    }
}

fn try_interactive_mode_with<R, P>(reader: &mut R, prompt_password: P) -> anyhow::Result<String>
where
    R: BufRead,
    P: FnOnce() -> anyhow::Result<String>,
{
    if sekrets_core::is_test_mode_allowed() && std::env::var("TEST_MODE").is_ok() {
        return Ok("bar".to_string());
    }

    println!("\nChoose password type:");
    println!("1) Random password (letters, numbers, symbols)");
    println!("2) Random letters & symbols only");
    println!("3) Random letters & numbers only");
    println!("4) Enter your own password");

    print!("Enter choice (1-4): ");
    io::stdout().flush()?;

    let choice = read_choice_from(reader)?;
    if !(1..=4).contains(&choice) {
        println!("Invalid choice! Exiting.");
        return Err(PasswordGenerationError::NoChoiceSelected.into());
    }

    let password = Zeroizing::new(if choice == 4 {
        prompt_password()?
    } else {
        print!("Enter password length: ");
        io::stdout().flush()?;
        let length = read_length_from(reader)?;
        let password_generator = PasswordGenerator::new(Some(length));
        let generated = match choice {
            1 => password_generator.generate_random(),
            2 => password_generator.generate_letters_symbols(),
            3 => password_generator.generate_letters_numbers(),
            _ => unreachable!(),
        };
        eprintln!("\nGenerated Password: {}", generated);
        generated
    });

    let analysis = analyze_password(&password, &[]);
    if is_password_strong(&password) {
        eprintln!("✅ Your password is strong! ({})", analysis.label);
        Ok(password.to_string())
    } else {
        eprintln!(
            "⚠️ Warning: Your password is {} (score {}/4). Consider making it longer or more complex.",
            analysis.label, analysis.score
        );
        if let Some(warning) = analysis.warning {
            eprintln!("   {}", warning);
        }
        Err(PasswordGenerationError::IsWeak.into())
    }
}

#[cfg(test)]
pub fn interactive_mode() -> Result<String, PasswordGenerationError> {
    match try_interactive_mode() {
        Ok(password) => Ok(password),
        Err(err) => match err.downcast::<PasswordGenerationError>() {
            Ok(pge) => Err(pge),
            Err(_) => Err(PasswordGenerationError::NoChoiceSelected),
        },
    }
}

#[cfg(test)]
mod tests;
