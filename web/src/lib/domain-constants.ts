/**
 * Domain constants derived from the JSON Schemas under `benchbench/schemas/`
 * and the docs under `benchbench/docs/`. Keep this in sync with the schemas.
 */

import type { Difficulty } from "@/types/bench-arena";

export const SCORING_METHODS = [
  "exact_match",
  "rubric",
  "llm_judge",
  "execution",
  "human_preference",
] as const;
export type ScoringMethod = (typeof SCORING_METHODS)[number];

export const SCORING_METHOD_LABEL: Record<ScoringMethod, string> = {
  exact_match: "Exact Match",
  rubric: "Rubric",
  llm_judge: "LLM Judge",
  execution: "Execution",
  human_preference: "Human Preference",
};

export const CANDIDATE_SYSTEM_KINDS = [
  "agent_scaffold",
  "prompt",
  "tool_policy",
  "software_package",
  "compiler_flags",
  "retrieval_pipeline",
  "ui_agent",
  "research_workflow",
] as const;
export type CandidateSystemKind = (typeof CANDIDATE_SYSTEM_KINDS)[number];

export const SYSTEM_KIND_LABEL: Record<CandidateSystemKind, string> = {
  agent_scaffold: "Agent Scaffold",
  prompt: "Prompt",
  tool_policy: "Tool Policy",
  software_package: "Software Package",
  compiler_flags: "Compiler Flags",
  retrieval_pipeline: "Retrieval Pipeline",
  ui_agent: "UI Agent",
  research_workflow: "Research Workflow",
};

export const DESIGNER_KINDS = ["frontier_model", "human", "pipeline", "redteam", "programmatic"] as const;

export const VOTE_OUTCOMES = ["a_wins", "b_wins", "tie", "both_bad"] as const;
export type VoteOutcome = (typeof VOTE_OUTCOMES)[number];

export const VOTE_OUTCOME_LABEL: Record<VoteOutcome, string> = {
  a_wins: "A wins",
  b_wins: "B wins",
  tie: "Tie",
  both_bad: "Both bad",
};

export const DIFFICULTY_ORDER: Difficulty[] = [
  "trivial",
  "easy",
  "medium",
  "hard",
  "expert",
];

export const DIFFICULTY_LABEL: Record<Difficulty, string> = {
  trivial: "Trivial",
  easy: "Easy",
  medium: "Medium",
  hard: "Hard",
  expert: "Expert",
};

/** Confidence interval / heat tone for a 1-5 difficulty value. */
export function difficultyTone(d: Difficulty): {
  text: string;
  bg: string;
  border: string;
} {
  switch (d) {
    case "trivial":
      return { text: "text-ink-300", bg: "bg-ink-700/60", border: "border-ink-600/60" };
    case "easy":
      return { text: "text-success-300", bg: "bg-success-500/10", border: "border-success-500/30" };
    case "medium":
      return { text: "text-accent-300", bg: "bg-accent-500/10", border: "border-accent-500/30" };
    case "hard":
      return { text: "text-warn-300", bg: "bg-warn-500/10", border: "border-warn-500/30" };
    case "expert":
      return { text: "text-danger-300", bg: "bg-danger-500/10", border: "border-danger-500/30" };
  }
}

/** Names and short descriptions of the 10 canonical raw metrics. */
export const METRIC_DEFS = [
  { key: "downstream_win_rate", label: "Downstream Win Rate", short: "Win", desc: "How often systems built on this benchmark beat others in blind arena matches." },
  { key: "human_preference_rate", label: "Human Preference", short: "Hum", desc: "Fraction of human A/B votes preferring systems trained on this benchmark." },
  { key: "expert_preference_rate", label: "Expert Preference", short: "Exp", desc: "Fraction of expert-review A/B votes preferring this benchmark's systems." },
  { key: "judge_panel_preference_rate", label: "Judge Panel", short: "Judge", desc: "Multi-judge ensemble preference rate." },
  { key: "predictive_validity", label: "Predictive Validity", short: "Pred", desc: "Pearson correlation between benchmark score and downstream arena outcome." },
  { key: "discrimination", label: "Discrimination", short: "Disc", desc: "Ability to separate weak, medium, and strong systems (inverted Kendall's tau)." },
  { key: "robustness", label: "Robustness", short: "Rob", desc: "Stability under adversarial perturbations (prompt, seed, judge, env)." },
  { key: "grounding", label: "Grounding", short: "Grnd", desc: "Mean verifier-agreement across items with independent oracles." },
  { key: "diagnostic_value", label: "Diagnostic Value", short: "Diag", desc: "Mutual information between item signal and failure mode." },
  { key: "cost_adjusted_reproducibility", label: "Cost-Adj Repro", short: "Cost", desc: "Reproduction success rate weighted by cost overrun." },
] as const;

export type MetricKey = (typeof METRIC_DEFS)[number]["key"];

/** Group benchmarks we feature in fixtures into friendly labels. */
export const BENCHMARK_LABELS: Record<string, { short: string; full: string }> = {
  "01-model-generated-coding": {
    short: "Model-Gen",
    full: "Model-Generated Coding Task Benchmark",
  },
  "02-human-authored-rubric": {
    short: "Human-Rubric",
    full: "Human-Authored Small Coding Benchmark",
  },
  "03-swe-bench-style": {
    short: "SWE-bench",
    full: "SWE-bench-style Real Issue Subset",
  },
  "04-unit-test-heavy": {
    short: "Unit-Test",
    full: "Unit-Test Heavy Benchmark",
  },
  "05-review-rubric-heavy": {
    short: "Review-Rubric",
    full: "Review / Rubric-Heavy Benchmark",
  },
};

export const ARENA_DOMAIN = {
  id: "dom_coding_agent_v1",
  name: "Coding Agent",
  slug: "coding-agent",
  description:
    "Software-engineering agents that edit repositories and run tests.",
  intendedConstruct: "Real-world software engineering competence.",
  tags: ["code", "agent"],
  createdAt: "2026-01-01T00:00:00Z",
} as const;
