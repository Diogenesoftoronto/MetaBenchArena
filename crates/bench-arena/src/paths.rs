use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PathsError {
    #[error("workspace root not found; expected a Cargo.toml at the root")]
    NoWorkspaceRoot,
    #[error("required directory missing: {0}")]
    MissingDir(PathBuf),
}

/// Resolved paths to every directory the CLI cares about.
///
/// Constructed once from a workspace root via [`Paths::discover`]. All other
/// CLI commands take a `&Paths` so they don't have to redo the discovery.
#[derive(Debug, Clone)]
pub struct Paths {
    pub root: PathBuf,
    pub schemas: PathBuf,
    pub fixtures_benchmarks: PathBuf,
    pub fixtures_arena_tasks: PathBuf,
    pub fixtures_judge_panels: PathBuf,
    pub prompts_designer: PathBuf,
    pub prompts_judge: PathBuf,
    pub prompts_improver: PathBuf,
    pub docs: PathBuf,
    pub crates: PathBuf,
    pub traces: PathBuf,
}

impl Paths {
    /// Walk up from `start` until a `Cargo.toml` workspace root is found.
    pub fn discover(start: impl AsRef<Path>) -> Result<Self> {
        let start = start.as_ref();
        let root = find_workspace_root(start).ok_or(PathsError::NoWorkspaceRoot)?;
        Self::from_root(root)
    }

    pub fn from_root(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        let mut p = Paths {
            schemas: root.join("schemas"),
            fixtures_benchmarks: root.join("fixtures/benchmarks"),
            fixtures_arena_tasks: root.join("fixtures/arena-tasks"),
            fixtures_judge_panels: root.join("fixtures/judge-panels.json"),
            prompts_designer: root.join("prompts/designer"),
            prompts_judge: root.join("prompts/judge"),
            prompts_improver: root.join("prompts/improver"),
            docs: root.join("docs"),
            crates: root.join("crates"),
            traces: root.join("traces"),
            root,
        };
        for required in [
            &p.schemas,
            &p.fixtures_benchmarks,
            &p.fixtures_arena_tasks,
            &p.prompts_designer,
            &p.prompts_judge,
            &p.prompts_improver,
        ] {
            if !required.exists() {
                return Err(PathsError::MissingDir(required.clone()).into());
            }
        }
        std::fs::create_dir_all(&p.traces).with_context(|| {
            format!("creating traces directory at {}", p.traces.display())
        })?;
        // Normalize away the ./traces alias to a real PathBuf.
        p.traces = std::fs::canonicalize(&p.traces).unwrap_or(p.traces);
        Ok(p)
    }
}

fn find_workspace_root(start: &Path) -> Option<PathBuf> {
    let mut cur = start.to_path_buf();
    loop {
        if cur.join("Cargo.toml").is_file() {
            // Verify it's a workspace by looking for [workspace] in the file.
            if let Ok(text) = std::fs::read_to_string(cur.join("Cargo.toml")) {
                if text.contains("[workspace]") {
                    return Some(cur);
                }
            }
        }
        if !cur.pop() {
            return None;
        }
    }
}
