/**
 * TypeScript mirror of the Bench Arena data model.
 *
 * Source of truth: `schemas/*.schema.json` (machine-readable shape) and
 * `docs/data-model.md` (narrative meaning). The schemas, docs, and types
 * below should always agree. When a fixture carries richer nested data
 * (e.g. the oracle block on benchmark items) we model the fixture shape
 * directly and reference the schema for the canonical record.
 */

/* ------------------------------------------------------------------ *
 * Primitives (mirrors `schemas/common.schema.json` $defs)
 * ------------------------------------------------------------------ */

export type Identifier = string;
export type NonEmptyString = string;
export type IsoTimestamp = string;
export type Uri = string;
export type SemVer = string;

export type Difficulty = "trivial" | "easy" | "medium" | "hard" | "expert";

export interface Money {
  amount: number;
  currency: string;
}

/* ------------------------------------------------------------------ *
 * Domain
 * ------------------------------------------------------------------ */

export interface Domain {
  id: Identifier;
  name: NonEmptyString;
  slug?: string;
  description?: string;
  intended_construct?: string;
  tags?: string[];
  created_at: IsoTimestamp;
  homepage_uri?: Uri;
}

/* ------------------------------------------------------------------ *
 * Designer
 * ------------------------------------------------------------------ */

export interface Designer {
  id: Identifier;
  kind?: string;
  name?: NonEmptyString;
  description?: string;
  model_id?: string;
  contact_uri?: Uri;
  /** Configuration hash (provenance). */
  config_hash?: string;
  created_at?: IsoTimestamp;
}

/* ------------------------------------------------------------------ *
 * Benchmark + BenchmarkVersion + BenchmarkItem
 * ------------------------------------------------------------------ */

export type ScoringMethod =
  | "exact_match"
  | "rubric"
  | "llm_judge"
  | "execution"
  | "human_preference";

export interface Benchmark {
  id: Identifier;
  domain_id: Identifier;
  designer_id?: Identifier;
  name: NonEmptyString;
  description?: string;
  intended_construct?: string;
  scoring_method?: ScoringMethod;
  tags?: string[];
  license?: string;
  homepage_uri?: Uri;
  repository_uri?: Uri;
  created_at: IsoTimestamp;
}

export interface BenchmarkVersion {
  id: Identifier;
  benchmark_id: Identifier;
  version: SemVer;
  designer_id?: Identifier;
  created_at: IsoTimestamp;
  items?: Identifier[];
  content_hash?: string;
  notes?: string;
  deprecated?: boolean;
  superseded_by?: Identifier;
}

/** A test inside an oracle block. */
export interface OracleTest {
  test_path: string;
  test_body: string;
}

export interface OracleReproducibility {
  python_version?: string;
  deps?: string[];
  network?: boolean;
  filesystem_isolation?: string;
}

export type OracleKind = "fail_to_pass" | "pass_to_pass";

export interface OracleBlock {
  kind: OracleKind;
  hidden_tests?: OracleTest[];
  public_smoke_tests?: OracleTest[];
  reproducibility?: OracleReproducibility;
}

export type BenchmarkTaskType =
  | "bug_fix"
  | "add_feature_with_tests"
  | "refactor_no_behavior_change"
  | "ci_repair"
  | "perf_improvement"
  | "test_writing"
  | "code_review";

export type DifficultyTier = "T1" | "T2" | "T3";
export type PretrainingVisibility = "none" | "low" | "medium" | "high";
export type DiscriminationExpectation = "low" | "medium" | "high";

/** Rich metadata that ships with each benchmark item in the fixtures. */
export interface BenchmarkItemMetadata {
  task_type?: BenchmarkTaskType;
  difficulty_tier?: DifficultyTier;
  language?: string;
  construct_tags?: string[];
  estimated_patch_loc?: number;
  oracle_kind?: OracleKind;
  novelty_statement?: string;
  leak_scan_notes?: string;
  expected_pretraining_visibility?: PretrainingVisibility;
  discrimination_expectation?: DiscriminationExpectation;
  human_reviewed?: boolean;
  oracle?: OracleBlock;
}

export interface BenchmarkItem {
  id: Identifier;
  benchmark_id: Identifier;
  benchmark_version_id: Identifier;
  prompt: string;
  reference_answer?: string;
  verifier_uri?: Uri;
  difficulty: Difficulty;
  tags?: string[];
  content_hash?: string;
  metadata?: BenchmarkItemMetadata;
}

/** A benchmark fixture bundles the benchmark record, its designer, the
 *  prompt that generated it, the version, and the item list. */
export interface BenchmarkFixture {
  benchmark: Benchmark;
  designer?: Designer;
  prompt?: { id: string };
  version: SemVer;
  /** Short human-friendly pointers to representative items. */
  examples?: Array<{
    id: Identifier;
    summary: string;
    task_type: string;
    difficulty: Difficulty;
  }>;
  items: BenchmarkItem[];
}

/* ------------------------------------------------------------------ *
 * Improver + CandidateSystem
 * ------------------------------------------------------------------ */

export type CandidateSystemKind =
  | "agent_scaffold"
  | "prompt"
  | "tool_policy"
  | "software_package"
  | "compiler_flags"
  | "retrieval_pipeline"
  | "ui_agent"
  | "research_workflow";

export interface Improver {
  id: Identifier;
  kind?: string;
  name?: NonEmptyString;
  description?: string;
  config_hash?: string;
  budget_policy?: {
    tokens: number;
    wallclock_secs: number;
    steps: number;
  };
  created_at?: IsoTimestamp;
}

export interface Budget {
  tokens: number;
  wallclock_secs: number;
  steps: number;
  max_unchanged_streak?: number;
}

export interface ChangeProposal {
  diff: string;
  rationale: string;
  predicted_delta: number;
  accepted: boolean;
}

/** A frozen candidate system that goes into the arena. */
export interface CandidateSystem {
  id: Identifier;
  domain_id: Identifier;
  benchmark_id: Identifier;
  benchmark_version_id: Identifier;
  improver_id: Identifier;
  kind?: CandidateSystemKind;
  name?: NonEmptyString;
  artifact_uri?: Uri;
  improvement_score?: number;
  cost?: Money;
  produced_at: IsoTimestamp;
  frozen?: boolean;
  metadata?: Record<string, unknown>;
  failure_modes?: string[];
}

/* ------------------------------------------------------------------ *
 * ArenaTask + Run + Response
 * ------------------------------------------------------------------ */

/** Eval criteria block on arena task fixtures. */
export interface ArenaEvalCriteria {
  test_pass_rate?: string;
  regression_risk?: string;
  code_quality_rubric?: string[];
}

export interface ArenaTask {
  id: Identifier;
  domain_id: Identifier;
  name?: NonEmptyString;
  prompt: string;
  context_uri?: Uri;
  verifier_uri?: Uri;
  hidden_oracle_location?: string;
  difficulty: Difficulty;
  tags?: string[];
  is_held_out?: boolean;
  created_at: IsoTimestamp;
  reproducible_setup?: string;
  eval_criteria?: ArenaEvalCriteria;
}

export interface Run {
  id: Identifier;
  candidate_system_id: Identifier;
  arena_task_id?: Identifier;
  benchmark_item_id?: Identifier;
  seed?: number;
  cost?: Money;
  wallclock_secs?: number;
  started_at: IsoTimestamp;
  finished_at?: IsoTimestamp;
  trace_uri?: Uri;
  response_id?: Identifier;
}

export interface Response {
  id: Identifier;
  run_id: Identifier;
  body: string;
  artifacts?: Array<{ kind: string; uri: Uri }>;
}

/* ------------------------------------------------------------------ *
 * Judgments
 * ------------------------------------------------------------------ */

export type VoteOutcome = "a_wins" | "b_wins" | "tie" | "both_bad";

export interface Judgment {
  id: Identifier;
  response_id: Identifier;
  rubric_version_id?: Identifier;
  created_at?: IsoTimestamp;
}

export interface HumanVote {
  id: Identifier;
  arena_task_id: Identifier;
  response_a_id: Identifier;
  response_b_id: Identifier;
  voter_id: Identifier;
  outcome: VoteOutcome;
  confidence?: number;
  time_spent_seconds?: number;
  free_text_feedback?: string;
  voted_at: IsoTimestamp;
  device_class?: "desktop" | "mobile" | "tablet" | "other";
}

export interface JudgeVote {
  id: Identifier;
  arena_task_id: Identifier;
  response_a_id: Identifier;
  response_b_id: Identifier;
  judge_id: Identifier;
  judge_model_id?: Identifier;
  judge_prompt_hash?: string;
  outcome: VoteOutcome;
  confidence?: number;
  reasoning?: string;
  self_disclosed_family_recognition?: boolean;
  position_first?: "a" | "b";
  tokens?: number;
  cost?: Money;
  voted_at: IsoTimestamp;
}

/* ------------------------------------------------------------------ *
 * RawMetrics + ScoringModel + LeaderboardSnapshot
 * ------------------------------------------------------------------ */

export interface RawMetrics {
  downstream_win_rate: number;
  human_preference_rate: number;
  expert_preference_rate: number;
  judge_panel_preference_rate: number;
  predictive_validity: number;
  discrimination: number;
  robustness: number;
  grounding: number;
  diagnostic_value: number;
  cost_adjusted_reproducibility: number;
}

export interface ScoringModelVersion {
  domain: string;
  raw_metric_set: string[];
  val_split_id: string;
  train_split_id: string;
  prior: number[];
  seed: number;
  epoch: number;
  hyperparams: Record<string, number | string>;
  code_commit: string;
}

export interface ScoringModel {
  weights: number[];
  strengths: number[];
  version: ScoringModelVersion;
  val_log_likelihood: number;
}

export interface LeaderboardRow {
  rank: number;
  benchmark_id: Identifier;
  benchmark_version_id?: Identifier;
  designer_id?: Identifier;
  score: number;
  ci_low?: number;
  ci_high?: number;
  n_comparisons?: number;
  diagnostic_id?: Identifier;
  /** Optional rich payload carrying the 10 raw metrics for the row. */
  raw_metrics?: RawMetrics;
}

export interface LeaderboardSnapshot {
  id: Identifier;
  domain_id: Identifier;
  captured_at: IsoTimestamp;
  metric_name?: string;
  rows: LeaderboardRow[];
  filters?: Record<string, unknown>;
  notes?: string;
  /** Friendly display joined from benchmark fixtures. */
  title?: string;
  seed?: number;
}

/* ------------------------------------------------------------------ *
 * Metric + Diagnostic
 * ------------------------------------------------------------------ */

export interface Metric {
  id: Identifier;
  formula: string;
  slice: Record<string, unknown>;
  value: number;
  ci_low?: number;
  ci_high?: number;
  input_entity_versions: Identifier[];
}

export interface DiagnosticFailureMode {
  label: string;
  description: string;
  affected_item_ids?: Identifier[];
}

export interface Diagnostic {
  id: Identifier;
  benchmark_id: Identifier;
  benchmark_version_id?: Identifier;
  domain_id?: Identifier;
  scaling_fit?: {
    slope: number;
    intercept: number;
    r_squared: number;
    n_points: number;
  };
  item_discrimination?: {
    mean_point_biserial: number;
    low_discrimination_item_ids: Identifier[];
  };
  judge_agreement?: {
    kappa: number;
    human_judge_correlation: number;
  };
  coverage?: {
    dimensions: NonEmptyString[];
    matrix_uri?: Uri;
  };
  contamination_risk?: {
    score: number;
    evidence_uris?: Uri[];
  };
  failure_modes?: DiagnosticFailureMode[];
  produced_at: IsoTimestamp;
}

/* ------------------------------------------------------------------ *
 * Judge panel fixture (fixtures/judge-panels.json)
 * ------------------------------------------------------------------ */

export interface JudgeDefinition {
  judge_id: string;
  seat: "primary" | "standby";
  provider: string;
  model: string;
  api_key_env?: string;
  temperature: number;
  prompt_variant: string;
  family_tag: string;
  vendor_tag: string;
  designer_kinship: boolean;
  standby_priority?: number;
}

export interface PromptVariant {
  name: string;
  description: string;
  prompt_path: string;
  rubric_anchor_style: string;
}

export interface HumanCalibrationItem {
  item_id: Identifier;
  known_correct_outcome: VoteOutcome;
  gold_author: string;
  rationale: string;
  expected_correctness_a: number;
  expected_correctness_b: number;
  expected_tests_pass_a: string;
  expected_tests_pass_b: string;
}

export interface JudgePanel {
  panel_name: string;
  domain: string;
  panel_version: SemVer;
  judges: JudgeDefinition[];
  prompt_variants: Record<string, PromptVariant>;
  rotation_schedule: Record<string, string>;
  rotation_strategy: string;
  position_randomization_seed: {
    scheme: string;
    construction: string;
    default_seed_root: string;
    deterministic: boolean;
    balance_constraint: string;
  };
  human_calibration_set?: HumanCalibrationItem[];
  human_calibration_metadata?: {
    krippendorff_alpha_minimum: number;
    calibration_size: number;
    reviewers_per_item: number;
    tiebreaker_reviewer_count: number;
    reviewer_blind_to_judge_identity: boolean;
    cadence: Record<string, string>;
    alignment_thresholds: Record<string, number | boolean>;
  };
  aggregation_rule?: Record<string, unknown>;
  disagreement_log_path?: string;
}
