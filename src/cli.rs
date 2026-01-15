use std::path::PathBuf;

use clap::Parser;

use crate::app::App;

/// Main application struct that loads and runs the CLI.
#[derive(Parser)]
pub struct Cli {
    /// Path to file to process
    file: PathBuf,
}

impl Cli {
    /// Converts [`Cli`] into [`App`].
    pub fn into_app(self) -> App {
        App::new(self.file)
    }
}
