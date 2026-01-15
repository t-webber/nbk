/// Module for prompting the user to determine what change needs to be
/// interpreted.
mod interpretation_type;

use std::io::{Write as _, stdout};
use std::path::PathBuf;
use std::process::Command;

use color_eyre::eyre::{Context as _, bail};
use interpretation_type::InterpretationType;

use crate::Res;

/// Main application struct.
pub struct App {
    /// Path to file to process.
    file: PathBuf,
}

impl App {
    /// Reinterpret the whole file.
    fn interpret_all(&self) -> Res<()> {
        Command::new("python")
            .arg(&self.file)
            .spawn()
            .context("Failed to run 'python'")?
            .wait()
            .with_context(|| {
                format!("Failed to run '{}'", self.file.display())
            })?;
        Ok(())
    }

    /// Reinterpret only the last cell.
    fn interpret_last(&self) -> Res<()> {
        bail!("Failed to interpret {}: not implemented", self.file.display())
    }

    /// Creates a new [`App`].
    pub const fn new(file: PathBuf) -> Self {
        Self { file }
    }

    /// Runs the server: waits for changes and interprets them.
    pub fn run(&self) -> Res<()> {
        loop {
            let interpretation_type = InterpretationType::prompt()?;
            print!("\x1bc");
            stdout().flush().context("Failed to flush stdout")?;
            match interpretation_type {
                InterpretationType::All => self.interpret_all()?,
                InterpretationType::Last => self.interpret_last()?,
            }
        }
    }
}
