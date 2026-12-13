use clap::{Parser, Subcommand};

use anyhow::Result;
pub mod commands;

#[derive(Parser)]
#[command(author, version, about, args_conflicts_with_subcommands = true)]
#[cfg_attr(test, derive(Debug))]
pub struct Cli {
    /// Update sekrets to the latest version
    #[arg(long = "update", exclusive = true)]
    update: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
#[cfg_attr(test, derive(PartialEq, Eq, Debug))]
pub enum Commands {
    /// Encrypt a file
    Encrypt {
        /// File to encrypt
        #[arg(short, long)]
        file: String,
    },

    /// Decrypt a file and retrieve credentials
    Decrypt {
        /// Account(s) for which to retrieve credentials
        #[arg(short, long = "account", required = true)]
        accounts: Vec<String>,

        #[arg(short, long = "username", required = false)]
        usernames: Vec<String>,

        /// Show password change history
        #[arg(long, default_value_t = false)]
        history: bool,
    },

    /// Copy the encrypted file to a new location
    Copy {
        /// Destination directory
        #[arg(short, long)]
        dest: String,
    },

    /// Append new credentials to the encrypted file
    Append {
        /// Account names
        #[arg(short, long = "account", required = true)]
        accounts: Vec<String>,

        /// Corresponding usernames
        #[arg(short, long = "username", required = true)]
        usernames: Vec<String>,
    },

    Update {
        #[arg(short, long = "account", required = true)]
        account: String,
        #[arg(short, long = "username", required = true)]
        username: String,
    },

    Generate {
        #[arg(short = 'p', long = "password", default_value_t = false)]
        generate_flag: bool,
    },

    Find {
        #[arg(short = 'a', long = "account", required = true)]
        account: String,
    },

    /// Export decrypted secrets to a file
    Export {
        /// Output file path
        #[arg(short, long)]
        output: String,
    },

    /// Import an encrypted file into the active sekrets vault
    Import {
        /// Path to the .enc file to import
        #[arg(short, long)]
        file: String,

        /// Merge imported credentials into the existing vault without overwriting matches
        #[arg(long, default_value_t = false)]
        merge: bool,
    },

    /// Safely migrate an older v1 / flat-text vault (or .enc file) to Quantum-Hardened v2 JSONL with a backup snapshot
    Migrate {
        /// Optional external .enc file to migrate and merge into the active vault (or initialize if none exists)
        #[arg(short, long)]
        file: Option<String>,
    },

    /// Manage file-level versions
    Version {
        /// List all stored versions
        #[arg(long, default_value_t = false, conflicts_with = "switch")]
        list: bool,

        /// Switch to a specific version number
        #[arg(long, conflicts_with = "list")]
        switch: Option<usize>,
    },
}

pub fn run(cli: Cli) -> Result<()> {
    if cli.update {
        if cli.command.is_some() {
            return Err(anyhow::anyhow!(
                "--update cannot be combined with a subcommand"
            ));
        }
        return commands::self_update::handle_self_update();
    }

    sekrets_core::helpers::directories::ensure_dirs()?;

    match cli.command {
        Some(cmd) => commands::handle_command(cmd),
        None => {
            println!("No command provided. Use --help for usage.");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests;
