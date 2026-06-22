use std::path::PathBuf;

use anyhow::Result;
use bench_improver::Budget;
use clap::{Parser, Subcommand};

use crate::paths::Paths;

/// `bench-arena` CLI: rank benchmarks by the downstream systems they create.
#[derive(Debug, Parser)]
#[command(
    name = "bench-arena",
    version,
    about = "Bench Arena: rank benchmarks by the downstream systems they produce."
)]
pub struct Cli {
    /// Workspace root. Defaults to the directory containing the workspace
    /// `Cargo.toml` discovered by walking up from the current directory.
    #[arg(long, global = true)]
    pub root: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Validate every JSON Schema and every fixture, print a summary.
    Validate,

    /// Cheap structural check: workspace, schemas, fixtures, prompts, crates.
    Doctor,

    /// Run an autoresearch loop against one benchmark, write trace + manifest.
    Improve {
        /// Path to the benchmark fixture (must match schemas/benchmark.schema.json).
        benchmark: PathBuf,
        /// Where to write the frozen candidate system + trace.
        #[arg(long, default_value = "traces/")]
        output: PathBuf,
        /// Token budget for the loop.
        #[arg(long, default_value_t = 50_000)]
        token_budget: u64,
        /// Wall-clock budget in seconds.
        #[arg(long, default_value_t = 900)]
        wallclock_secs: u64,
        /// Maximum number of steps before stopping.
        #[arg(long, default_value_t = 30)]
        max_steps: u32,
        /// RNG seed for the autoresearch loop.
        #[arg(long, default_value_t = 0x0BA5_1E2A_4E11_C7u64)]
        seed: u64,
    },

    /// Render the leaderboard from fixture-derived metrics.
    Leaderboard {
        /// RNG seed (deterministic leaderboard).
        #[arg(long, default_value_t = 0xBA51E_2A4E_11C7_u64)]
        seed: u64,
        /// Print as a Markdown table.
        #[arg(long)]
        markdown: bool,
    },

    /// List every JSON Schema shipped with the workspace.
    Schemas,
}

impl Cli {
    pub fn paths(&self) -> Result<Paths> {
        match &self.root {
            Some(r) => Paths::from_root(r.clone()),
            None => Paths::discover(std::env::current_dir()?),
        }
    }
}

pub async fn dispatch(cli: Cli) -> Result<()> {
    let paths = cli.paths()?;
    match cli.command {
        Command::Validate => {
            let report = crate::fixtures::validate_all(
                &paths.fixtures_benchmarks,
                &paths.fixtures_arena_tasks,
                &paths.fixtures_judge_panels,
            )?;
            crate::fixtures::print_report(&report);
        }
        Command::Doctor => {
            let report = crate::doctor::run(&paths)?;
            crate::doctor::print_report(&report);
        }
        Command::Improve {
            benchmark,
            output,
            token_budget,
            wallclock_secs,
            max_steps,
            seed,
        } => {
            let budget = Budget {
                tokens: token_budget,
                wallclock_secs,
                steps: max_steps,
                max_unchanged_streak: 5,
            };
            let result =
                crate::run::improve(&benchmark, &paths.prompts_improver, &output, budget, seed)
                    .await?;
            println!("{result:#?}");
        }
        Command::Leaderboard { seed, markdown } => {
            let mut lb = crate::leaderboard::run_placeholder(seed)?;
            lb.assign_ranks();
            if markdown {
                print!("{}", lb.to_markdown());
            } else {
                println!("{lb:#?}");
            }
        }
        Command::Schemas => {
            for name in bench_schema::schema_names() {
                println!("{name}");
            }
        }
    }
    Ok(())
}
