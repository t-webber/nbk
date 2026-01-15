use std::path::PathBuf;

/// Main application struct.
pub struct App {
    /// Path to file to process.
    file: PathBuf,
}

impl App {
    /// Creates a new [`App`].
    pub const fn new(file: PathBuf) -> Self {
        Self { file }
    }

    /// Runs the server: waits for changes and interprets them.
    pub const fn run(&mut self) {}
}
