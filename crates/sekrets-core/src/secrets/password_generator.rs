use rand::{rngs::OsRng, seq::SliceRandom};
use thiserror::Error;
use zxcvbn::zxcvbn;

const DEFAULT_PASSWORD_LENGTH: usize = 16;

const UPPER: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWER: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const DIGITS: &[u8] = b"0123456789";
const SYMBOLS: &[u8] = b"!@#$%^&*()-_+=";

#[derive(Error, Debug)]
#[cfg_attr(any(test, feature = "test-utils"), derive(PartialEq, Eq))]
pub enum PasswordGenerationError {
    #[error("Password Cannot be weak entropy < 4")]
    IsWeak,
    #[error("Password generation is not selected")]
    NoChoiceSelected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeneratorOptions {
    pub length: usize,
    pub upper: bool,
    pub lower: bool,
    pub digits: bool,
    pub symbols: bool,
}

impl Default for GeneratorOptions {
    fn default() -> Self {
        Self {
            length: 20,
            upper: true,
            lower: true,
            digits: true,
            symbols: true,
        }
    }
}

pub struct PasswordGenerator {
    length: Option<usize>,
}

impl PasswordGenerator {
    pub fn new(length: Option<usize>) -> Self {
        PasswordGenerator { length }
    }

    pub fn generate_random(&self) -> String {
        let charset: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZ\
                                  abcdefghijklmnopqrstuvwxyz\
                                  0123456789!@#$%^&*()-_+="
            .chars()
            .collect();
        self.generate_from_charset(&charset)
    }

    pub fn generate_letters_symbols(&self) -> String {
        let charset: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZ\
                                  abcdefghijklmnopqrstuvwxyz\
                                  !@#$%^&*()-_+="
            .chars()
            .collect();
        self.generate_from_charset(&charset)
    }

    pub fn generate_letters_numbers(&self) -> String {
        let charset: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZ\
                                  abcdefghijklmnopqrstuvwxyz\
                                  0123456789"
            .chars()
            .collect();
        self.generate_from_charset(&charset)
    }

    pub fn generate_from_charset(&self, charset: &[char]) -> String {
        if charset.is_empty() {
            return String::new();
        }
        let mut rng = OsRng;
        let len = self.length.unwrap_or(DEFAULT_PASSWORD_LENGTH);
        (0..len)
            .filter_map(|_| charset.choose(&mut rng).copied())
            .collect()
    }

    /// Generates a password matching `opts`, guaranteeing at least one character from each
    /// enabled class whenever `opts.length` permits, shuffled via [`OsRng`].
    pub fn generate_with_options(opts: GeneratorOptions) -> String {
        let length = opts.length.clamp(4, 128);
        let mut classes: Vec<&[u8]> = Vec::new();
        if opts.upper {
            classes.push(UPPER);
        }
        if opts.lower {
            classes.push(LOWER);
        }
        if opts.digits {
            classes.push(DIGITS);
        }
        if opts.symbols {
            classes.push(SYMBOLS);
        }
        if classes.is_empty() {
            classes.push(LOWER);
            classes.push(DIGITS);
        }

        let mut combined: Vec<char> = Vec::new();
        for class in &classes {
            combined.extend(class.iter().map(|&b| b as char));
        }

        let mut rng = OsRng;
        let mut chars: Vec<char> = Vec::with_capacity(length);
        for class in &classes {
            if chars.len() < length {
                if let Some(&b) = class.choose(&mut rng) {
                    chars.push(b as char);
                }
            }
        }
        while chars.len() < length {
            if let Some(&c) = combined.choose(&mut rng) {
                chars.push(c);
            }
        }
        chars.shuffle(&mut rng);
        chars.into_iter().collect()
    }
}

/// Checks if a password is strong (entropy >= 4). Advisory only — never blocks a save.
pub fn is_password_strong(password: &str) -> bool {
    match zxcvbn(password, &[]) {
        Ok(result) => result.score() >= 4,
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests;
