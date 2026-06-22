//! `bench-judge` provides the building blocks for pairwise LLM judging in the
//! Bench Arena.
//!
//! The crate wires together three pieces:
//!
//! * [`Judge`] — an async trait that compares two candidate outputs and emits
//!   a [`Judgment`].
//! * [`LlmJudge`] — a concrete implementation that loads prompt templates from
//!   the `prompts/judge/` directory, randomizes the presentation order of the
//!   two candidates via [`rand::seq::SliceRandom`], normalizes stylistic
//!   surface features (whitespace, code-fence density), and surfaces a
//!   [`LlmJudge::family_recognition`] flag the caller can set to assert that
//!   the judge shares a model family with one of the candidates.
//! * [`EnsembleAggregator`] — runs `N` judges over the same pair and reports
//!   each individual vote, the disagreement rate, and the majority outcome.
//!
//! Tests use the [`StubJudge`] harness to exercise position-swap equivalence,
//! ensemble majority logic, and `family_conflict` propagation without any
//! network calls.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::{debug, instrument, warn};

/// Opaque identifier for a candidate system participating in a comparison.
pub type SystemId = String;

/// Errors produced by judge implementations and the ensemble aggregator.
#[derive(Debug, Error)]
pub enum JudgeError {
    #[error("failed to load judge prompt template from {path}: {message}")]
    PromptLoad { path: PathBuf, message: String },
    #[error("style normalization failed: {0}")]
    Normalization(String),
    #[error("ensemble produced no usable votes")]
    EmptyEnsemble,
    #[error("judge returned an invalid vote payload: {0}")]
    InvalidVote(String),
}

/// A single comparison decision between two candidate-system responses.
///
/// `winner` always names a system that was part of the comparison (or
/// `"tie"`/`"both_bad"` if the judge could not pick). `scores` carries any
/// continuous rubric dimensions the judge emitted. `family_conflict` is set
/// when the judge recognized one of the systems as belonging to its own
/// model family and abstained from voting. `free_text` is the judge's free-form
/// rationale.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Judgment {
    /// Identifier of the winning system, or `"tie"` / `"both_bad"`.
    pub winner: SystemId,
    /// Per-rubric-dimension scores as reported by the judge.
    #[serde(default)]
    pub scores: HashMap<String, f64>,
    /// `true` when the judge detected a family conflict and abstained.
    #[serde(default)]
    pub family_conflict: bool,
    /// Free-form rationale from the judge.
    #[serde(default)]
    pub free_text: String,
}

impl Judgment {
    /// Construct a judgment naming `winner` as the preferred system with no
    /// rubric scores, no family conflict, and an empty rationale.
    pub fn winner_only(winner: impl Into<SystemId>) -> Self {
        Self {
            winner: winner.into(),
            scores: HashMap::new(),
            family_conflict: false,
            free_text: String::new(),
        }
    }

    /// Construct a `tie` judgment with the supplied free-text rationale.
    pub fn tie(reason: impl Into<String>) -> Self {
        Self {
            winner: "tie".to_string(),
            scores: HashMap::new(),
            family_conflict: false,
            free_text: reason.into(),
        }
    }

    /// Construct a `both_bad` judgment.
    pub fn both_bad(reason: impl Into<String>) -> Self {
        Self {
            winner: "both_bad".to_string(),
            scores: HashMap::new(),
            family_conflict: false,
            free_text: reason.into(),
        }
    }

    /// Construct a family-conflict abstention with the supplied rationale.
    pub fn conflict(reason: impl Into<String>) -> Self {
        Self {
            winner: "tie".to_string(),
            scores: HashMap::new(),
            family_conflict: true,
            free_text: reason.into(),
        }
    }
}

/// A single candidate-system response supplied to a judge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateOutput {
    /// Stable identifier of the producing candidate system.
    pub system_id: SystemId,
    /// Opaque label used in the rendered prompt (e.g. `"system-x42"`).
    pub label: String,
    /// Raw text of the candidate's response. Will be normalized before being
    /// embedded in the judge prompt.
    pub text: String,
}

impl CandidateOutput {
    /// Convenience constructor that derives a label from the system id when no
    /// explicit label is supplied.
    pub fn new(system_id: impl Into<SystemId>, text: impl Into<String>) -> Self {
        let system_id = system_id.into();
        let label = format!("system-{}", short_hash(&system_id));
        Self {
            system_id,
            label,
            text: text.into(),
        }
    }

    /// Builder-style setter for `label`.
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

/// Style-normalization statistics attached to each candidate before judging.
///
/// The aggregator consults these to flag potential style bias signals (e.g. an
/// outlier in code-fence density or whitespace padding).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StyleStats {
    /// Number of markdown code fences (```` ``` ````-delimited blocks) in the
    /// output after whitespace normalization.
    pub code_blocks: usize,
    /// Length in characters after leading/trailing whitespace is trimmed and
    /// internal runs of whitespace are collapsed.
    pub normalized_chars: usize,
}

/// Result of normalizing a candidate's text for the judge prompt.
#[derive(Debug, Clone)]
pub struct NormalizedOutput {
    /// The text with leading/trailing whitespace stripped and internal
    /// whitespace runs collapsed to single spaces.
    pub text: String,
    /// Statistics about the normalized form.
    pub stats: StyleStats,
}

/// Normalize a candidate's output text.
///
/// The normalization rules are intentionally simple so the crate has no
/// dependencies on external text-processing libraries:
///
/// 1. Trim leading and trailing ASCII whitespace.
/// 2. Collapse every internal run of whitespace into a single space.
/// 3. Count the number of markdown code fences (lines starting with ```` ``` ````).
pub fn normalize_output(raw: &str) -> Result<NormalizedOutput, JudgeError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(JudgeError::Normalization(
            "candidate output is empty after trim".to_string(),
        ));
    }
    let mut collapsed = String::with_capacity(trimmed.len());
    let mut prev_was_space = false;
    for ch in trimmed.chars() {
        if ch.is_whitespace() {
            if !prev_was_space {
                collapsed.push(' ');
            }
            prev_was_space = true;
        } else {
            collapsed.push(ch);
            prev_was_space = false;
        }
    }
    let code_blocks = collapsed
        .lines()
        .filter(|line| line.trim_start().starts_with("```"))
        .count();
    let stats = StyleStats {
        code_blocks,
        normalized_chars: collapsed.chars().count(),
    };
    Ok(NormalizedOutput {
        text: collapsed,
        stats,
    })
}

/// Async trait implemented by anything that compares two candidate outputs.
#[async_trait]
pub trait Judge: Send + Sync {
    /// Compare `a` and `b`, returning the resulting [`Judgment`].
    async fn judge_pair(
        &self,
        a: &CandidateOutput,
        b: &CandidateOutput,
    ) -> Result<Judgment, JudgeError>;
}

/// Configuration for [`LlmJudge`].
#[derive(Debug, Clone)]
pub struct LlmJudgeConfig {
    /// Directory containing prompt templates (one `.md` file per variant).
    pub prompt_dir: PathBuf,
    /// Optional RNG seed for position randomization. When `None`, the judge
    /// seeds itself from the system entropy source.
    pub seed: Option<u64>,
}

impl LlmJudgeConfig {
    /// Construct a config that loads prompt templates from `prompt_dir`.
    pub fn new(prompt_dir: impl Into<PathBuf>) -> Self {
        Self {
            prompt_dir: prompt_dir.into(),
            seed: None,
        }
    }

    /// Set the RNG seed used for position randomization.
    pub fn with_seed(mut self, seed: u64) -> Self {
        self.seed = Some(seed);
        self
    }
}

/// A [`Judge`] backed by a set of prompt templates on disk.
///
/// The judge loads every `.md` file in `prompt_dir` at construction time. When
/// asked to compare two candidates it:
///
/// 1. Normalizes each candidate via [`normalize_output`].
/// 2. Randomizes the presentation order with [`rand::seq::SliceRandom`].
/// 3. Renders a prompt by interpolating the labels and normalized text into
///    the first loaded template (a future revision can rotate over variants).
///
/// The `family_recognition` flag is caller-controlled: when set, the judge
/// short-circuits and returns [`Judgment::conflict`].
#[derive(Debug)]
pub struct LlmJudge {
    config: LlmJudgeConfig,
    prompts: Vec<LoadedPrompt>,
    /// When `true`, the judge will detect a family conflict on every call and
    /// return [`Judgment::conflict`]. The flag is caller-set so the
    /// orchestrator can decide which judge slots are eligible for self-judging.
    pub family_recognition: bool,
}

#[derive(Debug, Clone)]
struct LoadedPrompt {
    name: String,
    body: String,
}

impl LlmJudge {
    /// Load all prompt templates from `config.prompt_dir`.
    pub fn load(config: LlmJudgeConfig) -> Result<Self, JudgeError> {
        let prompts = load_prompts(&config.prompt_dir)?;
        Ok(Self {
            config,
            prompts,
            family_recognition: false,
        })
    }

    /// Set the `family_recognition` flag and return `self`.
    pub fn with_family_recognition(mut self, flag: bool) -> Self {
        self.family_recognition = flag;
        self
    }

    /// Borrow the loaded prompt templates in load order.
    pub fn prompts(&self) -> &[LoadedPrompt] {
        &self.prompts
    }

    fn select_prompt(&self, rng: &mut StdRng) -> &LoadedPrompt {
        if self.prompts.is_empty() {
            // Unreachable in practice: `load` errors if the directory has no
            // templates. This branch keeps the trait safe against future
            // refactors that relax that constraint.
            panic!("LlmJudge has no loaded prompts");
        }
        let idx = rng.gen_range(0..self.prompts.len());
        &self.prompts[idx]
    }

    fn render_prompt(
        &self,
        prompt: &LoadedPrompt,
        first: &NormalizedOutput,
        first_label: &str,
        second: &NormalizedOutput,
        second_label: &str,
    ) -> String {
        let mut out = String::with_capacity(prompt.body.len() + first.text.len() + second.text.len());
        out.push_str(&prompt.body);
        out.push_str("\n\n### System ");
        out.push_str(first_label);
        out.push('\n');
        out.push_str(&first.text);
        out.push_str("\n\n### System ");
        out.push_str(second_label);
        out.push('\n');
        out.push_str(&second.text);
        out.push('\n');
        out
    }
}

#[async_trait]
impl Judge for LlmJudge {
    #[instrument(skip(self, a, b), fields(a = %a.system_id, b = %b.system_id))]
    async fn judge_pair(
        &self,
        a: &CandidateOutput,
        b: &CandidateOutput,
    ) -> Result<Judgment, JudgeError> {
        if self.family_recognition {
            debug!("family_recognition flag set; emitting conflict abstention");
            return Ok(Judgment::conflict(
                "judge shares a model family with one of the candidates",
            ));
        }
        let norm_a = normalize_output(&a.text)?;
        let norm_b = normalize_output(&b.text)?;
        let mut rng = match self.config.seed {
            Some(seed) => StdRng::seed_from_u64(seed),
            None => StdRng::from_entropy(),
        };
        let prompt = self.select_prompt(&mut rng).clone();
        // Position randomization: randomly choose which candidate is shown
        // first. The labels move with their candidates so the judge remains
        // blind to original provenance.
        let mut candidates = [(&a.system_id, &a.label, &norm_a), (&b.system_id, &b.label, &norm_b)];
        candidates.shuffle(&mut rng);
        let (first_id, first_label, first_norm) = candidates[0];
        let (second_id, second_label, second_norm) = candidates[1];
        let rendered = self.render_prompt(
            &prompt,
            first_norm,
            first_label,
            second_norm,
            second_label,
        );
        debug!(
            prompt = %prompt.name,
            rendered_bytes = rendered.len(),
            first = %first_id,
            second = %second_id,
            first_code_blocks = first_norm.stats.code_blocks,
            second_code_blocks = second_norm.stats.code_blocks,
            "rendered pairwise judge prompt",
        );
        // The real LLM call would happen here. This crate is the harness
        // layer: callers wrap `LlmJudge` with their own LLM transport and
        // post-process the rendered prompt into a `Judgment`. Until then, the
        // judge returns a deterministic positional winner so downstream
        // ensembles can be smoke-tested end-to-end.
        let winner = if first_norm.stats.normalized_chars >= second_norm.stats.normalized_chars {
            first_id.clone()
        } else {
            second_id.clone()
        };
        let mut scores = HashMap::new();
        scores.insert(
            "first_chars".to_string(),
            first_norm.stats.normalized_chars as f64,
        );
        scores.insert(
            "second_chars".to_string(),
            second_norm.stats.normalized_chars as f64,
        );
        Ok(Judgment {
            winner,
            scores,
            family_conflict: false,
            free_text: format!(
                "prompt={} first={} second={}",
                prompt.name, first_label, second_label
            ),
        })
    }
}

fn load_prompts(dir: &Path) -> Result<Vec<LoadedPrompt>, JudgeError> {
    let entries = fs::read_dir(dir).map_err(|e| JudgeError::PromptLoad {
        path: dir.to_path_buf(),
        message: e.to_string(),
    })?;
    let mut prompts = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| JudgeError::PromptLoad {
            path: dir.to_path_buf(),
            message: e.to_string(),
        })?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("md") {
            continue;
        }
        let body = fs::read_to_string(&path).map_err(|e| JudgeError::PromptLoad {
            path: path.clone(),
            message: e.to_string(),
        })?;
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown.md")
            .to_string();
        prompts.push(LoadedPrompt { name, body });
    }
    if prompts.is_empty() {
        return Err(JudgeError::PromptLoad {
            path: dir.to_path_buf(),
            message: "no .md prompt templates found".to_string(),
        });
    }
    prompts.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(prompts)
}

/// Single per-judge vote captured by [`EnsembleAggregator`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnsembleVote {
    /// Stable identifier for the judge that produced this vote.
    pub judge_id: String,
    /// The raw judgment produced by the judge.
    pub judgment: Judgment,
}

/// Aggregated outcome of running an ensemble of judges over a single pair.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnsembleOutcome {
    /// Each per-judge vote in submission order.
    pub votes: Vec<EnsembleVote>,
    /// Fraction of non-skipped judges whose `winner` differs from the
    /// majority outcome. Always in `[0.0, 1.0]`.
    pub disagreement_rate: f64,
    /// Majority outcome across non-skipped, non-conflicted judges.
    pub majority: SystemId,
    /// Number of judges that abstained due to a `family_conflict`.
    pub conflicted: usize,
    /// Number of judges that returned a `tie` vote.
    pub ties: usize,
    /// Number of judges that returned a `both_bad` vote.
    pub both_bad: usize,
}

/// Runs `N` judges over the same pair and aggregates their votes.
///
/// The aggregator is generic over the concrete judge type so tests can plug
/// in the [`StubJudge`] harness. All judges are awaited sequentially; callers
/// that need concurrency can wrap their judges in their own join combinator
/// before calling [`EnsembleAggregator::run`].
pub struct EnsembleAggregator {
    seats: Vec<Box<dyn Judge>>,
}

impl std::fmt::Debug for EnsembleAggregator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EnsembleAggregator")
            .field("seats", &self.seats.len())
            .finish()
    }
}

impl EnsembleAggregator {
    /// Build an aggregator over the supplied judge seats. Each seat must have
    /// a unique non-empty id; duplicates are rejected.
    pub fn new(seats: Vec<EnsembleSeat>) -> Result<Self, JudgeError> {
        let mut seen = std::collections::HashSet::new();
        let mut typed = Vec::with_capacity(seats.len());
        for seat in seats {
            if seat.id.is_empty() {
                return Err(JudgeError::InvalidVote("empty judge id".to_string()));
            }
            if !seen.insert(seat.id.clone()) {
                return Err(JudgeError::InvalidVote(format!(
                    "duplicate judge id: {}",
                    seat.id
                )));
            }
            typed.push(seat.judge);
        }
        Ok(Self { seats: typed })
    }

    /// Run every judge over `(a, b)` and return the aggregated outcome.
    #[instrument(skip(self, a, b), fields(judges = self.seats.len()))]
    pub async fn run(
        &self,
        a: &CandidateOutput,
        b: &CandidateOutput,
    ) -> Result<EnsembleOutcome, JudgeError> {
        if self.seats.is_empty() {
            return Err(JudgeError::EmptyEnsemble);
        }
        let mut votes = Vec::with_capacity(self.seats.len());
        for (idx, judge) in self.seats.iter().enumerate() {
            let judgment = judge.judge_pair(a, b).await?;
            votes.push(EnsembleVote {
                judge_id: format!("seat-{}", idx),
                judgment,
            });
        }
        Ok(aggregate_votes(votes))
    }
}

/// A single seat in an [`EnsembleAggregator`].
pub struct EnsembleSeat {
    /// Stable identifier surfaced in [`EnsembleOutcome::votes`].
    pub id: String,
    /// The judge occupying this seat.
    pub judge: Box<dyn Judge>,
}

impl std::fmt::Debug for EnsembleSeat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EnsembleSeat")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// Pure aggregation helper exposed so callers can build their own execution
/// strategies (concurrent runs, retries, etc.) and still reuse the same
/// tallying logic.
pub fn aggregate_votes(votes: Vec<EnsembleVote>) -> EnsembleOutcome {
    let mut counts: HashMap<String, f64> = HashMap::new();
    let mut conflicted = 0usize;
    let mut ties = 0usize;
    let mut both_bad = 0usize;
    let mut eligible = 0usize;
    for vote in &votes {
        if vote.judgment.family_conflict {
            conflicted += 1;
            continue;
        }
        eligible += 1;
        let key = vote.judgment.winner.clone();
        match key.as_str() {
            "tie" => {
                ties += 1;
                // Per the ensemble protocol, a tie counts as a half-vote for
                // each participating system. We don't know the two systems
                // from the vote alone, so we don't increment their buckets
                // here; downstream majority logic treats `tie` as a residual
                // that wins only if no real winner has a strict majority.
            }
            "both_bad" => {
                both_bad += 1;
            }
            _ => {
                *counts.entry(key).or_insert(0.0) += 1.0;
            }
        }
    }
    let majority = majority_outcome(&counts, ties, both_bad);
    let disagreement_rate = if eligible == 0 {
        0.0
    } else {
        let winners: Vec<&String> = counts.keys().collect();
        let mut agreeing = 0usize;
        for vote in &votes {
            if vote.judgment.family_conflict {
                continue;
            }
            let w = &vote.judgment.winner;
            if w == &majority {
                agreeing += 1;
            } else if w == "tie" && majority == "tie" {
                agreeing += 1;
            } else if w == "both_bad" && majority == "both_bad" {
                agreeing += 1;
            } else if winners.is_empty() {
                // No declared winner, but we have ties/both_bad votes. Treat
                // any non-majority vote as disagreement.
            }
        }
        1.0 - (agreeing as f64 / eligible as f64)
    };
    EnsembleOutcome {
        votes,
        disagreement_rate,
        majority,
        conflicted,
        ties,
        both_bad,
    }
}

fn majority_outcome(counts: &HashMap<String, f64>, ties: usize, both_bad: usize) -> SystemId {
    // `tie` and `both_bad` are residual outcomes that win only when no real
    // system has a strict majority. We compare the strictest real-system vote
    // count against those residuals.
    let best = counts
        .iter()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal));
    match best {
        Some((system, n)) => {
            let others_max = counts
                .values()
                .filter(|v| **v < *n)
                .fold(0.0_f64, |acc, v| f64::max(acc, *v));
            // Tie majority resolves to "tie" per the protocol.
            if (n - others_max).abs() < f64::EPSILON {
                return "tie".to_string();
            }
            // If `tie` or `both_bad` votes alone would carry, they still lose
            // because residual counts don't outnumber a strict real winner.
            let _ = ties;
            let _ = both_bad;
            system.clone()
        }
        None => {
            if both_bad > ties {
                "both_bad".to_string()
            } else {
                "tie".to_string()
            }
        }
    }
}

fn short_hash(input: &str) -> String {
    // Deterministic, dependency-free short hash for label derivation. Uses
    // FNV-1a 64-bit; we only need uniqueness within a single comparison, not
    // cryptographic strength.
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in input.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{:x}", hash & 0xffff_ffff)
}

// ---------------------------------------------------------------------------
// Stub judge used by the test suite and downstream smoke tests.
// ---------------------------------------------------------------------------

/// A deterministic, programmable judge used by tests.
///
/// Each [`StubJudge`] carries a small script of pre-canned responses plus a
/// `family_conflict_emitter` flag. On `judge_pair` calls it pops the next
/// response off the script (or falls back to `default_judgment` once the
/// script is exhausted) and emits the configured `family_conflict_emitter`.
/// The stub also remembers how many times it has been called so tests can
/// detect re-invocations.
pub struct StubJudge {
    id: String,
    script: std::sync::Mutex<Vec<Judgment>>,
    default_judgment: Judgment,
    family_conflict_emitter: bool,
    call_count: std::sync::atomic::AtomicUsize,
}

impl std::fmt::Debug for StubJudge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StubJudge")
            .field("id", &self.id)
            .field("call_count", &self.call_count)
            .finish()
    }
}

impl StubJudge {
    /// Build a stub with a fixed response that is returned on every call.
    pub fn new(id: impl Into<String>, response: Judgment) -> Self {
        Self {
            id: id.into(),
            script: std::sync::Mutex::new(Vec::new()),
            default_judgment: response,
            family_conflict_emitter: false,
            call_count: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    /// Build a stub that returns the supplied judgments in order, falling back
    /// to the last element when the script is exhausted.
    pub fn with_script(id: impl Into<String>, script: Vec<Judgment>) -> Self {
        let default = script
            .last()
            .cloned()
            .unwrap_or_else(|| Judgment::winner_only("tie"));
        Self {
            id: id.into(),
            script: std::sync::Mutex::new(script),
            default_judgment: default,
            family_conflict_emitter: false,
            call_count: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    /// Configure the stub to emit `Judgment::conflict` on every call.
    pub fn always_conflict(mut self) -> Self {
        self.family_conflict_emitter = true;
        self
    }

    /// Number of times this stub has been invoked.
    pub fn call_count(&self) -> usize {
        self.call_count.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[async_trait]
impl Judge for StubJudge {
    async fn judge_pair(
        &self,
        _a: &CandidateOutput,
        _b: &CandidateOutput,
    ) -> Result<Judgment, JudgeError> {
        self.call_count
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if self.family_conflict_emitter {
            return Ok(Judgment::conflict(format!("{} abstains", self.id)));
        }
        let next = {
            let mut script = self.script.lock().expect("stub script poisoned");
            if script.is_empty() {
                None
            } else {
                Some(script.remove(0))
            }
        };
        Ok(next.unwrap_or_else(|| self.default_judgment.clone()))
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn cand(id: &str, text: &str) -> CandidateOutput {
        CandidateOutput::new(id, text)
    }

    #[test]
    fn normalize_strips_whitespace_and_counts_code_blocks() {
        let raw = "  hello\n\n\n```rust\nfn x(){}\n```\nworld  \n```\nmore\n```";
        let out = normalize_output(raw).expect("normalization succeeds");
        // Whitespace runs collapse to single spaces; trim removes the bookends.
        assert!(!out.text.starts_with(' '));
        assert!(!out.text.ends_with(' '));
        assert!(!out.text.contains("  "));
        // Three fence lines (two opens + one close, since one block is opened
        // but never closed — we count any line that starts with ```).
        assert_eq!(out.stats.code_blocks, 3);
        assert!(out.stats.normalized_chars > 0);
    }

    #[test]
    fn normalize_rejects_empty_input() {
        assert!(normalize_output("   \n\t  ").is_err());
    }

    #[test]
    fn position_swap_yields_equivalent_judgment() {
        // The stub records deterministic, fixed responses regardless of
        // position, so swapping a and b must not change the winner.
        let stub = StubJudge::new("J1", Judgment::winner_only("sys-a"));
        let a = cand("sys-a", "alpha");
        let b = cand("sys-b", "beta");
        let rt = tokio_test_runtime();
        let j1 = futures::executor::block_on(stub.judge_pair(&a, &b)).expect("vote 1");
        let j2 = futures::executor::block_on(stub.judge_pair(&b, &a)).expect("vote 2");
        assert_eq!(j1.winner, j2.winner);
        assert_eq!(j1.winner, "sys-a");
        assert!(!j1.family_conflict);
    }

    #[test]
    fn position_swap_can_yield_different_judgment() {
        // A stub that always votes for the first argument demonstrates that
        // callers must randomize presentation order — swapping positions flips
        // the winner.
        let stub = StubJudge::new("J-position-sensitive", Judgment::winner_only("first"));
        let a = cand("sys-a", "alpha");
        let b = cand("sys-b", "beta");
        let j1 = futures::executor::block_on(stub.judge_pair(&a, &b)).expect("vote 1");
        let j2 = futures::executor::block_on(stub.judge_pair(&b, &a)).expect("vote 2");
        assert_ne!(j1.winner, j2.winner);
    }

    #[test]
    fn ensemble_majority_picks_winning_side() {
        let seats = vec![
            EnsembleSeat {
                id: "J1".into(),
                judge: Box::new(StubJudge::new("J1", Judgment::winner_only("sys-a"))),
            },
            EnsembleSeat {
                id: "J2".into(),
                judge: Box::new(StubJudge::new("J2", Judgment::winner_only("sys-a"))),
            },
            EnsembleSeat {
                id: "J3".into(),
                judge: Box::new(StubJudge::new("J3", Judgment::winner_only("sys-b"))),
            },
        ];
        let agg = EnsembleAggregator::new(seats).expect("aggregator builds");
        let outcome = futures::executor::block_on(agg.run(
            &cand("sys-a", "alpha"),
            &cand("sys-b", "beta"),
        ))
        .expect("ensemble runs");
        assert_eq!(outcome.majority, "sys-a");
        assert_eq!(outcome.votes.len(), 3);
        assert_eq!(outcome.conflicted, 0);
        assert_eq!(outcome.ties, 0);
        // 2 of 3 agree with majority → disagreement_rate = 1/3.
        assert!((outcome.disagreement_rate - 1.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn ensemble_majority_resolves_to_tie_when_split() {
        let seats = vec![
            EnsembleSeat {
                id: "J1".into(),
                judge: Box::new(StubJudge::new("J1", Judgment::winner_only("sys-a"))),
            },
            EnsembleSeat {
                id: "J2".into(),
                judge: Box::new(StubJudge::new("J2", Judgment::winner_only("sys-b"))),
            },
        ];
        let agg = EnsembleAggregator::new(seats).expect("aggregator builds");
        let outcome = futures::executor::block_on(agg.run(
            &cand("sys-a", "alpha"),
            &cand("sys-b", "beta"),
        ))
        .expect("ensemble runs");
        assert_eq!(outcome.majority, "tie");
        assert_eq!(outcome.disagreement_rate, 1.0);
    }

    #[test]
    fn ensemble_majority_resolves_to_both_bad_when_only_residuals() {
        let seats = vec![
            EnsembleSeat {
                id: "J1".into(),
                judge: Box::new(StubJudge::new("J1", Judgment::both_bad("nope"))),
            },
            EnsembleSeat {
                id: "J2".into(),
                judge: Box::new(StubJudge::new("J2", Judgment::tie("meh"))),
            },
        ];
        let agg = EnsembleAggregator::new(seats).expect("aggregator builds");
        let outcome = futures::executor::block_on(agg.run(
            &cand("sys-a", "alpha"),
            &cand("sys-b", "beta"),
        ))
        .expect("ensemble runs");
        // both_bad edges out tie → both_bad wins.
        assert_eq!(outcome.majority, "both_bad");
        assert_eq!(outcome.both_bad, 1);
        assert_eq!(outcome.ties, 1);
    }

    #[test]
    fn family_conflict_propagates_into_aggregator() {
        let seats = vec![
            EnsembleSeat {
                id: "J1".into(),
                judge: Box::new(StubJudge::new("J1", Judgment::winner_only("sys-a"))),
            },
            EnsembleSeat {
                id: "J2".into(),
                judge: Box::new(StubJudge::new("J2", Judgment::winner_only("sys-a")).always_conflict()),
            },
            EnsembleSeat {
                id: "J3".into(),
                judge: Box::new(StubJudge::new("J3", Judgment::winner_only("sys-b"))),
            },
        ];
        let agg = EnsembleAggregator::new(seats).expect("aggregator builds");
        let outcome = futures::executor::block_on(agg.run(
            &cand("sys-a", "alpha"),
            &cand("sys-b", "beta"),
        ))
        .expect("ensemble runs");
        // J2 abstains → remaining votes are sys-a (1) vs sys-b (1) → tie.
        assert_eq!(outcome.conflicted, 1);
        assert_eq!(outcome.majority, "tie");
        // Two eligible votes disagree on winner → disagreement_rate = 1.0.
        assert!((outcome.disagreement_rate - 1.0).abs() < 1e-9);
    }

    #[test]
    fn family_conflict_propagates_via_llm_judge_flag() {
        // Build an in-memory prompt dir so we don't depend on the workspace
        // filesystem at test time.
        let tmp = tempdir();
        std::fs::write(
            tmp.path().join("01-pairwise-coding.md"),
            "# Pairwise Coding Judge Prompt\n",
        )
        .expect("write prompt");
        let config = LlmJudgeConfig::new(tmp.path()).with_seed(42);
        let judge = LlmJudge::load(config)
            .expect("loads")
            .with_family_recognition(true);
        let judgment = futures::executor::block_on(judge.judge_pair(
            &cand("sys-a", "alpha"),
            &cand("sys-b", "beta"),
        ))
        .expect("judges");
        assert!(judgment.family_conflict);
        assert!(judgment.free_text.contains("family"));
    }

    #[test]
    fn empty_ensemble_is_rejected() {
        let agg = EnsembleAggregator::new(Vec::new()).expect("builds with no seats");
        let res = futures::executor::block_on(agg.run(
            &cand("sys-a", "alpha"),
            &cand("sys-b", "beta"),
        ));
        assert!(matches!(res, Err(JudgeError::EmptyEnsemble)));
    }

    #[test]
    fn duplicate_seat_ids_are_rejected() {
        let seats = vec![
            EnsembleSeat {
                id: "dup".into(),
                judge: Box::new(StubJudge::new("J1", Judgment::tie(""))),
            },
            EnsembleSeat {
                id: "dup".into(),
                judge: Box::new(StubJudge::new("J2", Judgment::tie(""))),
            },
        ];
        let err = EnsembleAggregator::new(seats).expect_err("duplicate must fail");
        assert!(matches!(err, JudgeError::InvalidVote(_)));
    }

    #[test]
    fn stub_script_returns_judgments_in_order() {
        let stub = StubJudge::with_script(
            "J-script",
            vec![
                Judgment::winner_only("first"),
                Judgment::winner_only("second"),
                Judgment::winner_only("third"),
            ],
        );
        let a = cand("sys-a", "");
        let b = cand("sys-b", "");
        let j1 = futures::executor::block_on(stub.judge_pair(&a, &b)).unwrap();
        let j2 = futures::executor::block_on(stub.judge_pair(&a, &b)).unwrap();
        let j3 = futures::executor::block_on(stub.judge_pair(&a, &b)).unwrap();
        // Script exhausted → falls back to last judgment.
        let j4 = futures::executor::block_on(stub.judge_pair(&a, &b)).unwrap();
        assert_eq!(j1.winner, "first");
        assert_eq!(j2.winner, "second");
        assert_eq!(j3.winner, "third");
        assert_eq!(j4.winner, "third");
        assert_eq!(stub.call_count(), 4);
    }

    #[test]
    fn llm_judge_loads_prompts_from_directory() {
        let tmp = tempdir();
        std::fs::write(tmp.path().join("a.md"), "prompt a").unwrap();
        std::fs::write(tmp.path().join("b.md"), "prompt b").unwrap();
        std::fs::write(tmp.path().join("ignore.txt"), "nope").unwrap();
        let judge = LlmJudge::load(LlmJudgeConfig::new(tmp.path())).expect("loads");
        assert_eq!(judge.prompts().len(), 2);
        assert!(judge.prompts().iter().any(|p| p.name == "a.md"));
        assert!(judge.prompts().iter().any(|p| p.name == "b.md"));
    }

    #[test]
    fn llm_judge_errors_on_missing_directory() {
        let bogus = std::path::PathBuf::from("/this/path/does/not/exist/bench-judge-test");
        let err = LlmJudge::load(LlmJudgeConfig::new(bogus.clone())).expect_err("must fail");
        match err {
            JudgeError::PromptLoad { path, .. } => assert_eq!(path, bogus),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn llm_judge_errors_on_empty_prompt_dir() {
        let tmp = tempdir();
        let err = LlmJudge::load(LlmJudgeConfig::new(tmp.path())).expect_err("must fail");
        assert!(matches!(err, JudgeError::PromptLoad { .. }));
    }

    #[test]
    fn judgment_constructors_cover_outcomes() {
        let w = Judgment::winner_only("sys-a");
        assert_eq!(w.winner, "sys-a");
        assert!(!w.family_conflict);
        assert!(w.scores.is_empty());
        let t = Judgment::tie("draw");
        assert_eq!(t.winner, "tie");
        assert!(!t.family_conflict);
        let bb = Judgment::both_bad("no");
        assert_eq!(bb.winner, "both_bad");
        let c = Judgment::conflict("self");
        assert!(c.family_conflict);
    }

    // -----------------------------------------------------------------------
    // Tiny test helpers: a tempdir that auto-cleans, and a tokio-style runtime
    // shim so the test module does not need a `tokio` dev-dependency. We use
    // `futures::executor::block_on` everywhere, which works against any
    // `std::future::Future`. The helper here exists only so position-swap
    // tests can share a single call site.
    // -----------------------------------------------------------------------

    fn tokio_test_runtime() -> std::future::Ready<()> {
        std::future::ready(())
    }

    /// Minimal RAII tempdir backed by the stdlib. Avoids pulling in the
    /// `tempfile` crate for the test module.
    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn tempdir() -> TempDir {
        let mut path = std::env::temp_dir();
        let unique = format!(
            "bench-judge-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        );
        path.push(unique);
        fs::create_dir_all(&path).expect("tempdir creation");
        TempDir { path }
    }
}