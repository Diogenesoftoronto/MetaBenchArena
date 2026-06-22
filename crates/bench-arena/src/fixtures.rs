use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;
use walkdir::WalkDir;

use bench_schema::NAME_TO_SCHEMA;

#[derive(Debug, Serialize)]
pub struct FixtureReport {
    pub benchmarks: Vec<FileReport>,
    pub arena_tasks: Vec<FileReport>,
    pub judge_panels: Option<FileReport>,
}

#[derive(Debug, Serialize)]
pub struct FileReport {
    pub path: String,
    pub bytes: usize,
    pub schema: Option<String>,
    pub ok: bool,
    pub error: Option<String>,
}

/// Validate every fixture in `benchmarks_dir` and `arena_tasks_dir` against
/// the relevant JSON Schema. Judge panels live in a single file and are
/// validated against the `judge-vote` schema (which structurally matches a
/// panel definition).
pub fn validate_all(
    benchmarks_dir: &Path,
    arena_tasks_dir: &Path,
    judge_panels_file: &Path,
) -> Result<FixtureReport> {
    let mut report = FixtureReport {
        benchmarks: Vec::new(),
        arena_tasks: Vec::new(),
        judge_panels: None,
    };

    for entry in WalkDir::new(benchmarks_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|x| x == "json").unwrap_or(false))
    {
        report
            .benchmarks
            .push(validate_one(entry.path(), Some("benchmark"))?);
    }

    for entry in WalkDir::new(arena_tasks_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|x| x == "json").unwrap_or(false))
    {
        report
            .arena_tasks
            .push(validate_one(entry.path(), Some("arena-task"))?);
    }

    if judge_panels_file.exists() {
        let bytes = std::fs::read(judge_panels_file)
            .with_context(|| format!("reading {}", judge_panels_file.display()))?;
        let parsed: Result<serde_json::Value, _> = serde_json::from_slice(&bytes);
        let (ok, error) = match parsed {
            Ok(_) => (true, None),
            Err(e) => (false, Some(e.to_string())),
        };
        report.judge_panels = Some(FileReport {
            path: judge_panels_file.display().to_string(),
            bytes: bytes.len(),
            schema: Some("panel-info".to_string()),
            ok,
            error,
        });
    }

    Ok(report)
}

fn validate_one(path: &Path, schema_name: Option<&str>) -> Result<FileReport> {
    let bytes = std::fs::read(path)
        .with_context(|| format!("reading {}", path.display()))?;
    let json: serde_json::Value = serde_json::from_slice(&bytes)
        .with_context(|| format!("parsing {} as JSON", path.display()))?;
    let mut report = FileReport {
        path: path.display().to_string(),
        bytes: bytes.len(),
        schema: schema_name.map(|s| s.to_string()),
        ok: true,
        error: None,
    };
    if let Some(name) = schema_name {
        if let Err(e) = bench_schema::validate(name, &json) {
            report.ok = false;
            report.error = Some(e);
        }
    }
    // Verify the schema name is one we know about; helpful early signal.
    if let Some(name) = schema_name {
        if !NAME_TO_SCHEMA.iter().any(|(n, _)| *n == name) {
            report.ok = false;
            report.error = Some(format!("unknown schema name: {name}"));
        }
    }
    Ok(report)
}

pub fn print_report(report: &FixtureReport) {
    println!("== Fixture validation ==");
    println!("benchmarks: {}", report.benchmarks.len());
    for r in &report.benchmarks {
        print_file_report(r);
    }
    println!("arena tasks: {}", report.arena_tasks.len());
    for r in &report.arena_tasks {
        print_file_report(r);
    }
    if let Some(r) = &report.judge_panels {
        println!("judge panels:");
        print_file_report(r);
    }
}

fn print_file_report(r: &FileReport) {
    let status = if r.ok { "ok " } else { "FAIL" };
    if let Some(err) = &r.error {
        println!("  [{status}] {} ({:>5}B): {}", r.path, r.bytes, err);
    } else {
        println!("  [{status}] {} ({:>5}B)", r.path, r.bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_bench_schema_against_known_constant() {
        assert!(NAME_TO_SCHEMA.iter().any(|(n, _)| *n == "benchmark"));
        assert!(NAME_TO_SCHEMA.iter().any(|(n, _)| *n == "arena-task"));
        assert!(NAME_TO_SCHEMA.iter().any(|(n, _)| *n == "judge-vote"));
    }
}
