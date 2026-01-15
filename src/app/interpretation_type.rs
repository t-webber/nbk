use std::io::{Read as _, Write as _, stdin, stdout};

use color_eyre::eyre::Context as _;

use crate::Res;

/// Type of change to interpret
pub enum InterpretationType {
    /// Reinterpret everything
    All,
    /// Reinterpret only the last cell
    Last,
}

impl InterpretationType {
    /// Prompts the user for the type of change to interpret.
    pub fn prompt() -> Res<Self> {
        print!("last (l) or all (a)? ");
        stdout().flush().context("Failed to flush stdout")?;
        if let Some(this) = Self::try_read()? {
            return Ok(this);
        }
        loop {
            print!("\ninvalid input, try again: last (l) or all (a)?");
            stdout().flush().context("Failed to flush stdout")?;
            if let Some(this) = Self::try_read()? {
                return Ok(this);
            }
        }
    }

    /// Reads a character from stdin and converts it to [`InterpretationType`]
    /// if correct.
    fn try_read() -> Res<Option<Self>> {
        let mut buf = [0; 1];
        stdin().read_exact(&mut buf).context("Failed to read user input")?;
        Ok(match buf[0] {
            b'l' => Some(Self::Last),
            b'a' => Some(Self::All),
            _ => None,
        })
    }
}
