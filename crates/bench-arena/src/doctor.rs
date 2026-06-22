use anyhow::Result;
use serde::Serialize;

use crate::fixtures::FixtureReport;
use crate::paths::Paths;

#[derive(Debug, Serialize)]
pub struct DoctorReport {
    pub workspace_ok: bool,
    pub schemas: SchemaSummary,
    pub fixtures: FixtureReport,
    pub prompts: PromptSummary,
    pub crates: Vec<CrateStatus>,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct SchemaSummary {
    pub count: usize,
    pub names: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct PromptSummary {
    pub designer: Vec<String>,
    pub judge: Vec<String>,
    pub improver: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct CrateStatus {
    pub name: String,
    pub has_cargo_toml: bool,
    pub has_lib_rs: bool,
    pub extra: Option<String>,
}

/// `doctor` subcommand: cheap structural check that prints a report and
/// returns non-zero if anything looks broken. Used in CI and pre-flight.
pub fn run(paths: &Paths) -> Result<DoctorReport> {
    let mut notes = Vec::new();
    let workspace_ok = paths.root.join("Cargo.toml").is_file();
    if !workspace_ok {
        notes.push(format!("missing workspace Cargo.toml at {}", paths.root.display()));
    }

    let schemas: Vec<&'static str> = bench_schema::schema_names().collect();
    let schema_summary = SchemaSummary {
        count: schemas.len(),
        names: schemas,
    };

    let fixtures = crate::fixtures::validate_all(
        &paths.fixtures_benchmarks,
        &paths.fixtures_arena_tasks,
        &paths.fixtures_judge_panels,
    )?;
    let failed: usize = fixtures
        .benchmarks
        .iter()
        .chain(fixtures.arena_tasks.iter())
        .chain(fixtures.judge_panels.iter())
        .filter(|r| !r.ok)
        .count();
    if failed > 0 {
        notes.push(format!("{failed} fixture(s) failed validation"));
    }

    let prompt_summary = PromptSummary {
        designer: list_md(&paths.prompts_designer)?,
        judge: list_md(&paths.prompts_judge)?,
        improver: list_md(&paths.prompts_improver)?,
    };
    for (kind, files) in [
        ("designer", &prompt_summary.designer),
        ("judge", &prompt_summary.judge),
        ("improver", &prompt_summary.improver),
    ] {
        if files.is_empty() {
            notes.push(format!("no prompt templates found for {kind}"));
        }
    }

    let mut crates = Vec::new();
    for entry in std::fs::read_dir(&paths.crates)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let cargo = entry.path().join("Cargo.toml").is_file();
        let lib = entry.path().join("src/lib.rs").is_file();
        let extra = entry
            .path()
            .read_dir()
            .ok()
            .and_then(|rd| {
                rd.filter_map(|x| x.ok())
                    .find(|x| x.file_name().to_string_lossy() == "main.rs")
                    .map(|_| "main.rs".to_string())
            });
        crates.push(CrateStatus {
            name,
            has_cargo_toml: cargo,
            has_lib_rs: lib,
            extra,
        });
    }

    Ok(DoctorReport {
        workspace_ok,
        schemas: schema_summary,
        fixtures,
        prompts: prompt_summary,
        crates,
        notes,
    })
}

pub fn print_report(r: &DoctorReport) {
    println!("== doctor ==");
    println!(
        "workspace: {}",
        if r.workspace_ok { "ok" } else { "FAIL" }
    );
    println!("schemas: {} known", r.schemas.count);
    println!("fixtures:");
    crate::fixtures::print_report(&r.fixtures);
    println!("prompts:");
    println!("  designer: {:?}", r.prompts.designer);
    println!("  judge:    {:?}", r.prompts.judge);
    println!("  improver: {:?}", r.prompts.improver);
    println!("crates:");
    for c in &r.crates {
        let mut parts = Vec::new();
        if c.has_cargo_toml {
            parts.push("Cargo.toml");
        }
        if c.has_lib_rs {
            parts.push("lib.rs");
        }
        if let Some(extra) = &c.extra {
            parts.push(extra.as_str());
        }
        let joined = parts.join(", ");
        let label = if parts.is_empty() { "(empty)" } else { joined.as_str() };
        println!("  {}: {}", c.name, label);
    }
    if !r.notes.is_empty() {
        println!("notes:");
        for n in &r.notes {
            println!("  - {n}");
        }
    }
}

fn list_md(dir: &std::path::Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    if !dir.exists() {
        return Ok(out);
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().map(|x| x == "md").unwrap_or(false) {
            out.push(path.file_name().unwrap().to_string_lossy().to_string());
        }
    }
    out.sort();
    Ok(out)
}
