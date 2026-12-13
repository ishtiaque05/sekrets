use anyhow::Result;
use zeroize::Zeroizing;

use crate::{
    cli::commands::util::{check_and_migrate, open_credential_manager},
    interactive::try_prompt_user_password,
};

pub fn account(account: String) -> Result<()> {
    let master_pass = Zeroizing::new(try_prompt_user_password()?);
    let creds = open_credential_manager(&master_pass)?;
    check_and_migrate(&creds)?;

    let found_matches = creds.find_all_by_account(&account);
    println!("Found `{account}` matches: {}", found_matches.len());

    println!("{:?}", found_matches);

    Ok(())
}
