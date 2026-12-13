use anyhow::Result;
use sekrets_core::secrets::password_generator::PasswordGenerationError;
use zeroize::Zeroizing;

use crate::interactive::try_interactive_mode;

pub fn generate_strong_password(flag: bool) -> Result<()> {
    if flag {
        let _generated = Zeroizing::new(try_interactive_mode()?);
        Ok(())
    } else {
        Err(PasswordGenerationError::NoChoiceSelected.into())
    }
}
