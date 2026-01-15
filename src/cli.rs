use std::path::PathBuf;

use clap::Parser;

/// Main application struct that loads and runs the CLI.
#[derive(Parser)]
pub struct Cli {
    /// Path to file to process
    file: PathBuf,
}
