use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use bench_improver::{Budget, PromptOptimizer, TraceWriter};
use chrono::Utc;
use serde::Serialize;
use serde_json::json;

/// Result of a single `improve` invocation. The artifact on disk is a frozen
/// candidate system (per `BENCH_ARENA_PLAN.md` §AutoResearch Layer) plus a
/// trace bundle.
#[derive(Debug, Serialize)]
pub struct ImproveResult {
    pub benchmark: String,
    pub output_dir: PathBuf,
    pub steps: u32,
    pub proposals: u32,
    pub trace_path: PathBuf,
    pub manifest_path: PathBuf,
}

/// Run a prompt optimizer against a benchmark for a fixed budget.
///
/// `benchmark_path` must point to a benchmark fixture that conforms to
/// `schemas/benchmark.schema.json`. `prompts_dir` must contain the
/// `01-prompt-optimizer.md` template the crate loads at startup. `output_root`
/// is created if missing.
pub async fn improve(
    benchmark_path: &Path,
    prompts_dir: &Path,
    output_root: &Path,
    budget: Budget,
    seed: u64,
) -> Result<ImproveResult> {
    let bytes = std::fs::read(benchmark_path)
        .with_context(|| format!("reading benchmark {}", benchmark_path.display()))?;
    let benchmark: serde_json::Value = serde_json::from_slice(&bytes)
        .with_context(|| format!("parsing {} as JSON", benchmark_path.display()))?;
    let name = benchmark
        .get("name")
        .or_else(|| benchmark.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or("unnamed-benchmark")
        .to_string();

    // Validate against the benchmark schema early — fail loud if the fixture
    // is malformed before we burn any tokens.
    if let Err(errs) = bench_schema::validate("benchmark", &benchmark) {
        anyhow::bail!(
            "benchmark {} failed schema validation: {}",
            benchmark_path.display(),
            errs
        );
    }

    let stamp = Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
    let output_dir = output_root.join(format!("{name}-{stamp}"));
    std::fs::create_dir_all(&output_dir)?;
    let trace_path = output_dir.join("trace.ndjson");
    let manifest_path = output_dir.join("manifest.json");

    let optimizer = PromptOptimizer::load(prompts_dir)
        .with_context(|| format!("loading prompt optimizer from {}", prompts_dir.display()))?;

    let trace = TraceWriter::open(&trace_path)
        .await
        .with_context(|| format!("opening trace at {}", trace_path.display()))?;
    let proposals = bench_improver::run(
        optimizer,
        format!("seed::benchmark::{name}"),
        seed,
        budget,
        Some(&trace),
    )
    .await?;

    std::fs::write(
        &manifest_path,
        serde_json::to_string_pretty(&json!({
            "benchmark": benchmark_path.display().to_string(),
            "benchmark_name": name,
            "seed": seed,
            "steps_planned": budget.steps,
            "proposals_returned": proposals.len(),
            "generated_at": Utc::now().to_rfc3339(),
            "tool_versions": {
                "bench-arena": env!("CARGO_PKG_VERSION"),
            },
        }))?,
    )?;

    Ok(ImproveResult {
        benchmark: name,
        output_dir,
        steps: budget.steps,
        proposals: proposals.len() as u32,
        trace_path,
        manifest_path,
    })
}
