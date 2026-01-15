#![doc = include_str!("../README.md")]
#![deny(
    missing_docs,
    warnings,
    deprecated_safe,
    future_incompatible,
    keyword_idents,
    let_underscore,
    nonstandard_style,
    refining_impl_trait,
    rust_2018_compatibility,
    rust_2018_idioms,
    rust_2021_compatibility,
    rust_2024_compatibility,
    unused,
    clippy::all,
    clippy::pedantic,
    clippy::style,
    clippy::perf,
    clippy::complexity,
    clippy::correctness,
    clippy::restriction,
    clippy::nursery
)]
#![expect(clippy::doc_include_without_cfg, reason = "see issue #13918")]
#![expect(clippy::blanket_clippy_restriction_lints, reason = "I want them all")]
#![expect(clippy::mod_module_files, reason = "chosen style")]
#![expect(
    clippy::question_mark_used,
    clippy::implicit_return,
    clippy::single_call_fn,
    reason = "bad lints"
)]
#![expect(clippy::print_stdout, reason = "goal of a cli")]

/// Main logic of the application
mod app;
/// Cli interactions
mod cli;

/// Result type alias for this crate.
pub type Res<T = (), E = color_eyre::Report> = color_eyre::Result<T, E>;

fn main() -> Res {
    color_eyre::install()?;
    <cli::Cli as clap::Parser>::parse().into_app().run()?;
    Ok(())
}
