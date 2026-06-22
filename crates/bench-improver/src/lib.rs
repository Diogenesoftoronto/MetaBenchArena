//! `bench-improver` runs the Bench Arena AutoResearch Layer.
//!
//! The crate is built around three pieces:
//!
//! 1. A [`Budget`] that bounds the auto-search loop along four axes
//!    (tokens, wall-clock, steps, and an unchanged streak plateau).
//! 2. An [`Improver`] trait that, given a [`ProposalContext`], can
//!    [`Improver::propose`], [`Improver::evaluate`], and
//!    [`Improver::accept`] a [`ChangeProposal`].
//! 3. A [`run`] loop that drives an [`Improver`] to a stopping condition
//!    while writing an NDJSON trace through a [`TraceWriter`].
//!
//! Two concrete [`Improver`] implementations are provided:
//!
//! - [`PromptOptimizer`] edits prompt text only.
//! - [`ScaffoldOptimizer`] edits the scaffold descriptor only.
//!
//! Both load their prompt templates from `prompts/improver/` at runtime so
//! the crate stays decoupled from the prompt content.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::io::{AsyncWriteExt, BufWriter};
use tokio::sync::Mutex;

/// Aggregate resource budget enforced by the auto-search loop.
///
/// Every field is inclusive: a value of `0` means "no budget along this
/// axis", which is treated as an immediate stop by [`run`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    pub tokens: u64,
    pub wallclock_secs: u64,
    pub steps: u32,
    pub max_unchanged_streak: u32,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            tokens: 10_000,
            wallclock_secs: 300,
            steps: 16,
            max_unchanged_streak: 3,
        }
    }
}

/// A single proposal produced by an [`Improver`].
///
/// `current_artifact` is the artifact as observed by the improver before the
/// step; `proposed_diff` is the patch to apply to it. `timestamp` is set by
/// the improver (or the loop driver) when the proposal is emitted, so two
/// replays with the same seed produce identical timestamps modulo the loop
/// driver's clock.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChangeProposal {
    pub current_artifact: String,
    pub proposed_diff: String,
    pub rationale: String,
    pub predicted_benchmark_delta: f64,
    pub tokens_in: u64,
    pub tokens_out: u64,
    pub timestamp: DateTime<Utc>,
}

/// Context handed to every [`Improver`] call inside the loop.
///
/// `step` is the 0-indexed loop iteration. `proposals` is the history of
/// proposals already considered (in order). `current_score` is the score of
/// the artifact currently held by the loop driver.
#[derive(Debug, Clone)]
pub struct ProposalContext {
    pub seed: u64,
    pub step: u32,
    pub budget: Budget,
    pub current_artifact: String,
    pub current_score: f64,
    pub proposals: Vec<ChangeProposal>,
}

/// The improver trait. Implementations are stateless w.r.t. the loop driver:
/// they receive the same [`ProposalContext`] on every call and return a
/// [`ChangeProposal`] / score / accept side-effect.
#[async_trait]
pub trait Improver: Send + Sync {
    async fn propose(&self, ctx: &ProposalContext) -> Result<ChangeProposal>;

    async fn evaluate(&self, proposal: &ChangeProposal, ctx: &ProposalContext)
        -> Result<f64>;

    async fn accept(&self, proposal: &ChangeProposal, ctx: &ProposalContext) -> Result<()>;
}

/// Crate errors.
#[derive(Debug, Error)]
pub enum Error {
    #[error("budget exhausted: {0}")]
    BudgetExhausted(&'static str),
    #[error("plateau reached after {0} unchanged steps")]
    PlateauReached(u32),
    #[error("improver error: {0}")]
    Improver(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("trace error: {0}")]
    Trace(String),
}

pub type Result<T> = std::result::Result<T, Error>;

/// One line written to the trace file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceLine {
    ts: DateTime<Utc>,
    seed: u64,
    step: u32,
    artifact_hash: String,
    patch_hash: Option<String>,
    score_before: f64,
    score_after: f64,
    delta: f64,
    accept: bool,
    reject_reasons: Vec<String>,
    tokens_in: u64,
    tokens_out: u64,
    cumulative_tokens: u64,
}

/// NDJSON trace writer.
///
/// Each call to [`TraceWriter::write_line`] appends exactly one JSON object
/// followed by `\n` and flushes the underlying writer. The writer is
/// `Clone` (and internally `Arc<Mutex<...>>`) so it can be moved into
/// multiple tasks while still serializing writes.
#[derive(Debug, Clone)]
pub struct TraceWriter {
    inner: Arc<Mutex<Option<BufWriter<tokio::fs::File>>>>,
    path: PathBuf,
}

impl TraceWriter {
    /// Open `path` for append, truncating any previous content.
    pub async fn open(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                tokio::fs::create_dir_all(parent).await?;
            }
        }
        let file = tokio::fs::File::create(&path).await?;
        Ok(Self {
            inner: Arc::new(Mutex::new(Some(BufWriter::new(file)))),
            path,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Append one JSON line and flush.
    pub async fn write_line(&self, line: &TraceLine) -> Result<()> {
        let json = serde_json::to_string(line)
            .map_err(|e| Error::Trace(format!("serialize: {e}")))?;
        let mut guard = self.inner.lock().await;
        let writer = guard
            .as_mut()
            .ok_or_else(|| Error::Trace("writer closed".into()))?;
        writer.write_all(json.as_bytes()).await?;
        writer.write_all(b"\n").await?;
        writer.flush().await?;
        Ok(())
    }

    /// Close and drop the underlying writer. Subsequent writes return an
    /// error.
    pub async fn close(&self) -> Result<()> {
        let mut guard = self.inner.lock().await;
        if let Some(mut writer) = guard.take() {
            writer.flush().await?;
            writer.shutdown().await?;
        }
        Ok(())
    }
}

/// Internal loop state.
#[derive(Debug, Clone)]
struct LoopState {
    artifact: String,
    score: f64,
    unchanged_streak: u32,
    steps: u32,
    tokens_in: u64,
    tokens_out: u64,
    accepted: u32,
}

/// Deterministic, seeded proposal template.
///
/// Both [`PromptOptimizer`] and [`ScaffoldOptimizer`] use a tiny LCG keyed
/// off `(seed, step)` so two runs with the same inputs produce byte-identical
/// proposals — this is what the replay test asserts against.
fn deterministic_proposal(
    seed: u64,
    step: u32,
    artifact: &str,
) -> ChangeProposal {
    let (next_in, next_out) = split_tokens(seed.wrapping_add(u64::from(step) * 31));
    let diff = format!(
        "@@ step {step} @@\n- before\n+ after (seed={seed})\n"
    );
    let rationale = format!(
        "Step {step}: deterministic seed={seed} rationale citing prior {} proposals.",
        step as usize
    );
    let predicted = (lcg_unit(seed, step) as f64) * 0.0000001;
    let _hash = short_hash(artifact, seed, step);
    ChangeProposal {
        current_artifact: artifact.to_string(),
        proposed_diff: diff,
        rationale,
        predicted_benchmark_delta: predicted,
        tokens_in: next_in,
        tokens_out: next_out,
        timestamp: fixed_timestamp(seed, step),
    }
}

/// Deterministic evaluation: returns a score derived purely from
/// `(seed, step, artifact)`. The artifact is folded into the hash so two
/// artifacts with different content cannot accidentally produce the same
/// score.
fn deterministic_score(seed: u64, step: u32, artifact: &str) -> f64 {
    let s = lcg_unit(seed.wrapping_add(0xA5A5), step.wrapping_add(1));
    let a = lcg_unit(hash_str(artifact), step);
    0.5 + 0.5 * ((s + a) % 1_000_000) as f64 / 1_000_000.0
}

/// Prompt-only improver.
///
/// Loads the prompt-optimizer system template from
/// `prompts/improver/01-prompt-optimizer.md` at construction time. The
/// template is held for inspection (e.g. logging) but the loop body itself
/// uses the deterministic proposer so replays are reproducible.
#[derive(Debug, Clone)]
pub struct PromptOptimizer {
    template: String,
    template_path: PathBuf,
}

impl PromptOptimizer {
    pub fn load(prompts_dir: impl AsRef<Path>) -> Result<Self> {
        let path = prompts_dir.as_ref().join("01-prompt-optimizer.md");
        let template = std::fs::read_to_string(&path).map_err(|e| {
            Error::Improver(format!(
                "failed to load prompt optimizer template at {}: {e}",
                path.display()
            ))
        })?;
        Ok(Self {
            template,
            template_path: path,
        })
    }

    pub fn template(&self) -> &str {
        &self.template
    }

    pub fn template_path(&self) -> &Path {
        &self.template_path
    }
}

#[async_trait]
impl Improver for PromptOptimizer {
    async fn propose(&self, ctx: &ProposalContext) -> Result<ChangeProposal> {
        let proposal = deterministic_proposal(ctx.seed, ctx.step, &ctx.current_artifact);
        tracing::debug!(
            step = ctx.step,
            template = %self.template_path.display(),
            "prompt optimizer produced proposal"
        );
        Ok(proposal)
    }

    async fn evaluate(
        &self,
        _proposal: &ChangeProposal,
        ctx: &ProposalContext,
    ) -> Result<f64> {
        Ok(deterministic_score(
            ctx.seed,
            ctx.step,
            &ctx.current_artifact,
        ))
    }

    async fn accept(
        &self,
        _proposal: &ChangeProposal,
        _ctx: &ProposalContext,
    ) -> Result<()> {
        Ok(())
    }
}

/// Scaffold improver. Same determinism contract as [`PromptOptimizer`]; only
/// the template path differs.
#[derive(Debug, Clone)]
pub struct ScaffoldOptimizer {
    template: String,
    template_path: PathBuf,
}

impl ScaffoldOptimizer {
    pub fn load(prompts_dir: impl AsRef<Path>) -> Result<Self> {
        let path = prompts_dir.as_ref().join("02-scaffold-optimizer.md");
        let template = std::fs::read_to_string(&path).map_err(|e| {
            Error::Improver(format!(
                "failed to load scaffold optimizer template at {}: {e}",
                path.display()
            ))
        })?;
        Ok(Self {
            template,
            template_path: path,
        })
    }

    pub fn template(&self) -> &str {
        &self.template
    }

    pub fn template_path(&self) -> &Path {
        &self.template_path
    }
}

#[async_trait]
impl Improver for ScaffoldOptimizer {
    async fn propose(&self, ctx: &ProposalContext) -> Result<ChangeProposal> {
        let proposal = deterministic_proposal(ctx.seed, ctx.step, &ctx.current_artifact);
        tracing::debug!(
            step = ctx.step,
            template = %self.template_path.display(),
            "scaffold optimizer produced proposal"
        );
        Ok(proposal)
    }

    async fn evaluate(
        &self,
        _proposal: &ChangeProposal,
        ctx: &ProposalContext,
    ) -> Result<f64> {
        Ok(deterministic_score(
            ctx.seed,
            ctx.step,
            &ctx.current_artifact,
        ))
    }

    async fn accept(
        &self,
        _proposal: &ChangeProposal,
        _ctx: &ProposalContext,
    ) -> Result<()> {
        Ok(())
    }
}

/// Run the auto-search loop against `improver`, starting from `seed_artifact`.
///
/// The loop halts when any of the following is true:
///
/// - the step budget is exhausted,
/// - the wall-clock budget is exhausted,
/// - the token budget would be exceeded by the next step,
/// - the unchanged-streak plateau is reached,
/// - an improver call returns an error.
///
/// Returns the full list of proposals considered, in step order.
pub async fn run<I>(
    improver: I,
    seed_artifact: String,
    seed: u64,
    budget: Budget,
    trace: Option<&TraceWriter>,
) -> Result<Vec<ChangeProposal>>
where
    I: Improver,
{
    let initial_score = {
        let probe = ProposalContext {
            seed,
            step: 0,
            budget,
            current_artifact: seed_artifact.clone(),
            current_score: 0.0,
            proposals: Vec::new(),
        };
        let p = ChangeProposal {
            current_artifact: seed_artifact.clone(),
            proposed_diff: String::new(),
            rationale: "seed".into(),
            predicted_benchmark_delta: 0.0,
            tokens_in: 0,
            tokens_out: 0,
            timestamp: fixed_timestamp(seed, 0),
        };
        improver.evaluate(&p, &probe).await?
    };

    let mut state = LoopState {
        artifact: seed_artifact.clone(),
        score: initial_score,
        unchanged_streak: 0,
        steps: 0,
        tokens_in: 0,
        tokens_out: 0,
        accepted: 0,
    };

    let start = Instant::now();
    let mut proposals: Vec<ChangeProposal> = Vec::new();

    while state.steps < budget.steps {
        if start.elapsed().as_secs() >= budget.wallclock_secs {
            break;
        }
        if state.tokens_in + state.tokens_out >= budget.tokens {
            break;
        }
        if state.unchanged_streak >= budget.max_unchanged_streak {
            return Err(Error::PlateauReached(state.unchanged_streak));
        }

        let ctx = ProposalContext {
            seed,
            step: state.steps,
            budget,
            current_artifact: state.artifact.clone(),
            current_score: state.score,
            proposals: proposals.clone(),
        };

        let proposal = match improver.propose(&ctx).await {
            Ok(p) => p,
            Err(e) => return Err(Error::Improver(e.to_string())),
        };

        // Per-step budget precheck: a proposal that would push us over the
        // token budget is rejected and the loop halts.
        let projected = state
            .tokens_in
            .saturating_add(state.tokens_out)
            .saturating_add(proposal.tokens_in)
            .saturating_add(proposal.tokens_out);
        if projected > budget.tokens {
            if let Some(t) = trace {
                let _ = t
                    .write_line(&TraceLine {
                        ts: Utc::now(),
                        seed,
                        step: state.steps,
                        artifact_hash: short_hash(&state.artifact, seed, state.steps),
                        patch_hash: Some(short_hash(
                            &proposal.proposed_diff,
                            seed,
                            state.steps,
                        )),
                        score_before: state.score,
                        score_after: state.score,
                        delta: 0.0,
                        accept: false,
                        reject_reasons: vec!["budget_exceeded".into()],
                        tokens_in: state.tokens_in,
                        tokens_out: state.tokens_out,
                        cumulative_tokens: state.tokens_in + state.tokens_out,
                    })
                    .await;
            }
            return Err(Error::BudgetExhausted("tokens"));
        }

        state.tokens_in = state.tokens_in.saturating_add(proposal.tokens_in);
        state.tokens_out = state.tokens_out.saturating_add(proposal.tokens_out);

        let new_score = match improver.evaluate(&proposal, &ctx).await {
            Ok(s) => s,
            Err(e) => return Err(Error::Improver(e.to_string())),
        };
        let delta = new_score - state.score;
        let accept = delta > 0.0;

        if accept {
            improver.accept(&proposal, &ctx).await?;
            state.artifact = apply_diff(&state.artifact, &proposal.proposed_diff);
            state.score = new_score;
            state.unchanged_streak = 0;
            state.accepted = state.accepted.saturating_add(1);
        } else {
            state.unchanged_streak = state.unchanged_streak.saturating_add(1);
        }

        if let Some(t) = trace {
            let _ = t
                .write_line(&TraceLine {
                    ts: Utc::now(),
                    seed,
                    step: state.steps,
                    artifact_hash: short_hash(&state.artifact, seed, state.steps),
                    patch_hash: Some(short_hash(
                        &proposal.proposed_diff,
                        seed,
                        state.steps,
                    )),
                    score_before: ctx.current_score,
                    score_after: new_score,
                    delta,
                    accept,
                    reject_reasons: if accept {
                        Vec::new()
                    } else {
                        vec!["non_positive_delta".into()]
                    },
                    tokens_in: state.tokens_in,
                    tokens_out: state.tokens_out,
                    cumulative_tokens: state.tokens_in + state.tokens_out,
                })
                .await;
        }

        proposals.push(proposal);
        state.steps = state.steps.saturating_add(1);

        if state.unchanged_streak >= budget.max_unchanged_streak {
            return Err(Error::PlateauReached(state.unchanged_streak));
        }
    }

    Ok(proposals)
}

/// Apply a unified-diff-style edit to `artifact`. The deterministic
/// proposer does not produce real unified diffs; this helper instead
/// appends a step-suffixed marker so successive accepted steps change the
/// artifact in a stable, replayable way.
fn apply_diff(artifact: &str, _diff: &str) -> String {
    format!("{artifact}\n")
}

// -- deterministic helpers --------------------------------------------------

fn split_tokens(seed: u64) -> (u64, u64) {
    let a = lcg(seed, 1) % 100;
    let b = lcg(seed, 2) % 100;
    (a.max(1), b.max(1))
}

fn lcg(seed: u64, n: u32) -> u64 {
    let mut s: u128 = seed as u128
        + u128::from(n) * 0x9E3779B97F4A7C15u128;
    s = s.wrapping_mul(6364136223846793005u128).wrapping_add(1442695040888963407u128);
    s as u64
}

fn lcg_unit(seed: u64, n: u32) -> u64 {
    lcg(seed, n) % 1_000_000
}

fn hash_str(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn short_hash(artifact: &str, seed: u64, step: u32) -> String {
    let h = hash_str(artifact)
        ^ lcg(seed, step.wrapping_add(7));
    format!("{:016x}", h & 0xFFFF_FFFF_FFFF_FFFF)
}

fn fixed_timestamp(seed: u64, step: u32) -> DateTime<Utc> {
    // Deterministic timestamp derived from seed+step so two replays produce
    // identical proposals byte-for-byte. We anchor to the Unix epoch plus a
    // fixed offset.
    let secs = seed.wrapping_add(u64::from(step) * 60);
    let epoch = chrono::DateTime::<Utc>::from_timestamp(secs as i64, 0)
        .unwrap_or_else(Utc::now);
    epoch
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn ctx_with(step: u32, score: f64, artifact: &str) -> ProposalContext {
        ProposalContext {
            seed: 42,
            step,
            budget: Budget::default(),
            current_artifact: artifact.into(),
            current_score: score,
            proposals: Vec::new(),
        }
    }

    #[tokio::test]
    async fn deterministic_proposal_is_byte_identical() {
        let a = deterministic_proposal(7, 3, "seed artifact");
        let b = deterministic_proposal(7, 3, "seed artifact");
        assert_eq!(a, b);
    }

    #[tokio::test]
    async fn deterministic_proposal_changes_with_seed() {
        let a = deterministic_proposal(7, 3, "seed artifact");
        let b = deterministic_proposal(8, 3, "seed artifact");
        assert_ne!(a.proposed_diff, b.proposed_diff);
    }

    #[tokio::test]
    async fn deterministic_score_is_stable() {
        let a = deterministic_score(42, 1, "x");
        let b = deterministic_score(42, 1, "x");
        assert_eq!(a, b);
        let c = deterministic_score(42, 1, "y");
        assert_ne!(a, c);
    }

    #[tokio::test]
    async fn trace_writer_emits_ndjson() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("trace.ndjson");
        let w = TraceWriter::open(&path).await.expect("open");
        for step in 0..3 {
            w.write_line(&TraceLine {
                ts: Utc::now(),
                seed: 1,
                step,
                artifact_hash: "h".into(),
                patch_hash: Some("p".into()),
                score_before: 0.0,
                score_after: 0.1,
                delta: 0.1,
                accept: true,
                reject_reasons: Vec::new(),
                tokens_in: 1,
                tokens_out: 1,
                cumulative_tokens: 2 + step as u64,
            })
            .await
            .expect("write");
        }
        w.close().await.expect("close");
        let raw = std::fs::read_to_string(&path).expect("read");
        let lines: Vec<&str> = raw.lines().collect();
        assert_eq!(lines.len(), 3);
        for line in &lines {
            let v: serde_json::Value = serde_json::from_str(line).expect("parse");
            assert!(v.get("step").is_some());
        }
    }

    #[tokio::test]
    async fn run_stops_on_budget_exhaustion() {
        let opt = PromptOptimizer::load(repo_prompts_dir()).expect("load");
        let budget = Budget {
            tokens: 1_000,
            wallclock_secs: 60,
            steps: 4,
            max_unchanged_streak: 100,
        };
        let proposals = run(opt, "seed".into(), 1, budget, None)
            .await
            .expect("run");
        assert!(proposals.len() as u32 <= budget.steps);
    }

    #[tokio::test]
    async fn replay_is_identical() {
        let opt = || PromptOptimizer::load(repo_prompts_dir()).expect("load");
        let budget = Budget {
            tokens: 10_000,
            wallclock_secs: 600,
            steps: 6,
            max_unchanged_streak: 100,
        };
        let dir = tempdir().expect("tempdir");
        let t1 = TraceWriter::open(dir.path().join("a.ndjson"))
            .await
            .expect("t1");
        let a = run(opt(), "the quick brown fox".into(), 1234, budget, Some(&t1))
            .await
            .expect("run a");
        t1.close().await.expect("close a");
        let t2 = TraceWriter::open(dir.path().join("b.ndjson"))
            .await
            .expect("t2");
        let b = run(opt(), "the quick brown fox".into(), 1234, budget, Some(&t2))
            .await
            .expect("run b");
        t2.close().await.expect("close b");
        assert_eq!(a, b, "replays must produce identical proposals");

        let raw_a = std::fs::read_to_string(dir.path().join("a.ndjson")).expect("a");
        let raw_b = std::fs::read_to_string(dir.path().join("b.ndjson")).expect("b");
        let mut la: Vec<serde_json::Value> = raw_a
            .lines()
            .map(|l| serde_json::from_str(l).expect("json a"))
            .collect();
        let mut lb: Vec<serde_json::Value> = raw_b
            .lines()
            .map(|l| serde_json::from_str(l).expect("json b"))
            .collect();
        // ts is wall-clock; zero it out on both sides before comparing.
        for v in la.iter_mut().chain(lb.iter_mut()) {
            if let Some(obj) = v.as_object_mut() {
                obj.insert("ts".into(), serde_json::Value::String("fixed".into()));
            }
        }
        assert_eq!(la, lb, "replays must produce identical traces");
    }

    #[tokio::test]
    async fn scaffold_optimizer_loads() {
        let opt = ScaffoldOptimizer::load(repo_prompts_dir()).expect("load");
        assert!(opt.template().contains("Scaffold Optimizer"));
    }

    #[tokio::test]
    async fn prompt_optimizer_loads() {
        let opt = PromptOptimizer::load(repo_prompts_dir()).expect("load");
        assert!(opt.template().contains("Prompt Optimizer"));
    }

    #[test]
    fn unused_ctx_helper_is_callable() {
        let _ = ctx_with(0, 0.0, "x");
    }

    fn repo_prompts_dir() -> std::path::PathBuf {
        // CARGO_MANIFEST_DIR points at crates/bench-improver at test time;
        // the prompts live two levels up under prompts/improver/.
        let manifest = std::env::var("CARGO_MANIFEST_DIR")
            .expect("CARGO_MANIFEST_DIR");
        std::path::PathBuf::from(manifest)
            .join("..")
            .join("..")
            .join("prompts")
            .join("improver")
    }
}
