/// Module for prompting the user to determine what change needs to be
/// interpreted.
mod interpretation_type;

use std::path::PathBuf;

use interpretation_type::InterpretationType;

use crate::Res;

/// Main application struct.
pub struct App {
    /// Path to file to process.
    file: PathBuf,
}

impl App {
    /// Reinterpret the whole file.
    const fn interpret_all(&self) {}

    /// Reinterpret only the last cell.
    const fn interpret_last(&self) {}

    /// Creates a new [`App`].
    pub const fn new(file: PathBuf) -> Self {
        Self { file }
    }

    /// Runs the server: waits for changes and interprets them.
    pub fn run(&self) -> Res<()> {
        loop {
            match InterpretationType::prompt()? {
                InterpretationType::All => self.interpret_all(),
                InterpretationType::Last => self.interpret_last(),
            }
        }
    }
}
