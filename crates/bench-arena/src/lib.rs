//! Bench Arena — library API shared between the CLI binary and downstream tools.
//!
//! The CLI binary in `src/main.rs` is a thin clap wrapper around the functions
//! in this module. The library API is intentionally small: load fixtures,
//! validate them, run an improver, score candidate systems, render a
//! leaderboard. Heavy lifting lives in the sibling crates
//! (`bench-schema`, `bench-scoring`, `bench-improver`, `bench-judge`).

pub mod cli;
pub mod doctor;
pub mod fixtures;
pub mod leaderboard;
pub mod paths;
pub mod run;

pub use cli::{dispatch, Cli, Command};
pub use paths::Paths;
