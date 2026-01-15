use std::io::{Write as _, stdout};
use std::process::exit;

use color_eyre::eyre::Context as _;
use crossterm::event::{self, KeyCode, KeyEvent, KeyModifiers};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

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
        enable_raw_mode().context("Failed to enter terminal raw mode.")?;
        let res = Self::raw_mode_prompt();
        disable_raw_mode().context("Failed to enter terminal raw mode.")?;
        res
    }

    /// Same as [`Self::prompt`] but with terminal raw mode activated.
    fn raw_mode_prompt() -> Res<Self> {
        print!("last (l) or all (a)? ");
        stdout().flush().context("Failed to flush stdout")?;
        loop {
            if let Some(this) = Self::try_read()? {
                return Ok(this);
            }
            print!("\ninvalid key pressed, last (l) or all (a)?");
            stdout().flush().context("Failed to reflush stdout")?;
        }
    }

    /// Reads a character from stdin and converts it to [`InterpretationType`]
    /// if correct.
    fn try_read() -> Res<Option<Self>> {
        Ok(
            match event::read()
                .context("Failed to read keypress")?
                .as_key_press_event()
            {
                Some(KeyEvent {
                    code: KeyCode::Char(ch), modifiers, ..
                }) => match ch {
                    'a' => Some(Self::All),
                    'l' => Some(Self::Last),
                    'c' if modifiers & KeyModifiers::CONTROL
                        == KeyModifiers::CONTROL =>
                        exit(1),
                    _ => None,
                },
                _ => None,
            },
        )
    }
}
