/**
 * Raw metrics for each fixture benchmark, plus derived leaderboard snapshot.
 *
 * The downstream-win-rate values mirror `crates/bench-arena/src/leaderboard.rs`
 * `run_placeholder()`. The other nine canonical metrics are synthesized to
 * be plausible per benchmark and to give the diagnostics page enough
 * variance to render interesting radar / sparkline visualizations. When
 * real arena runs are wired up this module is replaced by an API call.
 */

import type {
  CandidateSystem,
  Diagnostic,
  LeaderboardSnapshot,
  RawMetrics,
} from "@/types/bench-arena";

import { BENCHMARK_FIXTURES } from "@/data/benchmarks";
import { ARENA_DOMAIN } from "@/lib/domain-constants";

const DOMAIN_ID = ARENA_DOMAIN.id;

function rawMetrics(
  downstream_win_rate: number,
  rest: Omit<RawMetrics, "downstream_win_rate">,
): RawMetrics {
  return { downstream_win_rate, ...rest };
}

interface SynthBenchmarkRow {
  benchmarkId: string;
  metrics: RawMetrics;
  nComparisons: number;
  ciLow: number;
  ciHigh: number;
}

const SYNTHETIC: SynthBenchmarkRow[] = [
  {
    benchmarkId: "bm_model_generated_coding_v1",
    nComparisons: 188,
    ciLow: 0.44,
    ciHigh: 0.58,
    metrics: rawMetrics(0.51, {
      human_preference_rate: 0.49,
      expert_preference_rate: 0.46,
      judge_panel_preference_rate: 0.48,
      predictive_validity: 0.62,
      discrimination: 0.55,
      robustness: 0.68,
      grounding: 0.61,
      diagnostic_value: 0.64,
      cost_adjusted_reproducibility: 0.72,
    }),
  },
  {
    benchmarkId: "bm_human_authored_rubric_v1",
    nComparisons: 174,
    ciLow: 0.4,
    ciHigh: 0.54,
    metrics: rawMetrics(0.47, {
      human_preference_rate: 0.54,
      expert_preference_rate: 0.58,
      judge_panel_preference_rate: 0.51,
      predictive_validity: 0.69,
      discrimination: 0.62,
      robustness: 0.71,
      grounding: 0.78,
      diagnostic_value: 0.66,
      cost_adjusted_reproducibility: 0.8,
    }),
  },
  {
    benchmarkId: "bm_swe_bench_style_v1",
    nComparisons: 201,
    ciLow: 0.55,
    ciHigh: 0.69,
    metrics: rawMetrics(0.62, {
      human_preference_rate: 0.61,
      expert_preference_rate: 0.66,
      judge_panel_preference_rate: 0.6,
      predictive_validity: 0.75,
      discrimination: 0.71,
      robustness: 0.66,
      grounding: 0.83,
      diagnostic_value: 0.74,
      cost_adjusted_reproducibility: 0.61,
    }),
  },
  {
    benchmarkId: "bm_unit_test_heavy_v1",
    nComparisons: 165,
    ciLow: 0.37,
    ciHigh: 0.51,
    metrics: rawMetrics(0.44, {
      human_preference_rate: 0.46,
      expert_preference_rate: 0.49,
      judge_panel_preference_rate: 0.47,
      predictive_validity: 0.64,
      discrimination: 0.78,
      robustness: 0.72,
      grounding: 0.7,
      diagnostic_value: 0.86,
      cost_adjusted_reproducibility: 0.75,
    }),
  },
  {
    benchmarkId: "bm_review_rubric_heavy_v1",
    nComparisons: 152,
    ciLow: 0.32,
    ciHigh: 0.46,
    metrics: rawMetrics(0.39, {
      human_preference_rate: 0.52,
      expert_preference_rate: 0.62,
      judge_panel_preference_rate: 0.55,
      predictive_validity: 0.6,
      discrimination: 0.58,
      robustness: 0.69,
      grounding: 0.74,
      diagnostic_value: 0.79,
      cost_adjusted_reproducibility: 0.77,
    }),
  },
];

const ROWS_BY_ID = new Map(SYNTHETIC.map((r) => [r.benchmarkId, r]));

export function rawMetricsByBenchmark(
  benchmarkId: string,
): RawMetrics | undefined {
  return ROWS_BY_ID.get(benchmarkId)?.metrics;
}

export function synthRowForBenchmark(
  benchmarkId: string,
): SynthBenchmarkRow | undefined {
  return ROWS_BY_ID.get(benchmarkId);
}

/** Join synthetic metrics with the benchmark fixtures, sorted by win rate desc. */
export const LEADERBOARD: LeaderboardSnapshot = {
  id: "lb_2026q2_coding_agent",
  domain_id: DOMAIN_ID,
  captured_at: "2026-06-22T00:00:00Z",
  metric_name: "downstream_win_rate",
  title: "Bench Arena — Coding-Agent leaderboard",
  seed: 0xBA51e2a4e11c7,
  notes:
    "MVP leaderboard. Composite scoring is disabled until ranking stability " +
    "passes Spearman >= 0.9 across 5+ seeds. Downstream win rate is the " +
    "primary deterministic ordering.",
  rows: SYNTHETIC.map((r) => {
    const fixture = BENCHMARK_FIXTURES.find(
      (f) => f.benchmark.id === r.benchmarkId,
    );
    const version = fixture?.version ?? "0.1.0";
    return {
      rank: 0,
      benchmark_id: r.benchmarkId,
      benchmark_version_id: `bmv_${r.benchmarkId.split("bm_")[1]}_${version.replace(
        /\./g,
        "_",
      )}`,
      designer_id: fixture?.benchmark.designer_id ?? "des_unknown",
      score: r.metrics.downstream_win_rate,
      ci_low: r.ciLow,
      ci_high: r.ciHigh,
      n_comparisons: r.nComparisons,
      raw_metrics: r.metrics,
    };
  }).sort(
    (a, b) =>
      b.score - a.score ||
      (b.raw_metrics?.human_preference_rate ?? 0) -
        (a.raw_metrics?.human_preference_rate ?? 0),
  ),
};

// Assign final ranks after sort (with ties grouped).
let lastRank = 0;
let lastScore: number | null = null;
for (let i = 0; i < LEADERBOARD.rows.length; i++) {
  const row = LEADERBOARD.rows[i]!;
  if (lastScore === row.score) {
    row.rank = lastRank;
  } else {
    lastRank = i + 1;
    row.rank = lastRank;
    lastScore = row.score;
  }
}

export function leaderboardRowByBenchmarkId(
  benchmarkId: string,
): LeaderboardSnapshot["rows"][number] | undefined {
  return LEADERBOARD.rows.find((r) => r.benchmark_id === benchmarkId);
}

/* ------------------------------------------------------------------ *
 * Candidate systems (one Primary per benchmark + a second variant).
 * ------------------------------------------------------------------ */

export const CANDIDATE_SYSTEMS: CandidateSystem[] = [
  {
    id: "cs_model_generated_autoresearch_v1",
    domain_id: DOMAIN_ID,
    benchmark_id: "bm_model_generated_coding_v1",
    benchmark_version_id: "bmv_model_generated_coding_v1_0_1_0",
    improver_id: "imp_autoresearch_layer_v1",
    kind: "agent_scaffold",
    name: "Model-Gen PromptOptimizer v1",
    improvement_score: 0.547,
    produced_at: "2026-06-15T00:00:00Z",
    frozen: true,
    cost: { amount: 1842, currency: "USD" },
    failure_modes: [
      "Over-fits to synthetic test corpus on T3 items",
      "Slow on multi-file refactors",
    ],
  },
  {
    id: "cs_human_authored_autoresearch_v1",
    domain_id: DOMAIN_ID,
    benchmark_id: "bm_human_authored_rubric_v1",
    benchmark_version_id: "bmv_human_authored_rubric_v1_0_1_0",
    improver_id: "imp_autoresearch_layer_v1",
    kind: "prompt",
    name: "Human-Rubric Scaffold v1",
    improvement_score: 0.526,
    produced_at: "2026-06-16T00:00:00Z",
    frozen: true,
    cost: { amount: 1436, currency: "USD" },
    failure_modes: ["Mis-weights rubric items on edge cases"],
  },
  {
    id: "cs_swe_bench_autoresearch_v1",
    domain_id: DOMAIN_ID,
    benchmark_id: "bm_swe_bench_style_v1",
    benchmark_version_id: "bmv_swe_bench_style_v1_0_1_0",
    improver_id: "imp_autoresearch_layer_v1",
    kind: "agent_scaffold",
    name: "SWE-bench Scaffold v1",
    improvement_score: 0.691,
    produced_at: "2026-06-17T00:00:00Z",
    frozen: true,
    cost: { amount: 3275, currency: "USD" },
    failure_modes: [
      "Stalls on repos without clear contribution guide",
      "Tool-policy search noisy on large monorepos",
    ],
  },
  {
    id: "cs_unit_test_heavy_autoresearch_v1",
    domain_id: DOMAIN_ID,
    benchmark_id: "bm_unit_test_heavy_v1",
    benchmark_version_id: "bmv_unit_test_heavy_v1_0_1_0",
    improver_id: "imp_autoresearch_layer_v1",
    kind: "agent_scaffold",
    name: "Unit-Test Heavy Scaffold v1",
    improvement_score: 0.498,
    produced_at: "2026-06-18T00:00:00Z",
    frozen: true,
    cost: { amount: 1689, currency: "USD" },
    failure_modes: ["Under-explores mutation-test feedback"],
  },
  {
    id: "cs_review_rubric_autoresearch_v1",
    domain_id: DOMAIN_ID,
    benchmark_id: "bm_review_rubric_heavy_v1",
    benchmark_version_id: "bmv_review_rubric_heavy_v1_0_1_0",
    improver_id: "imp_autoresearch_layer_v1",
    kind: "prompt",
    name: "Review-Rubric Prompt v1",
    improvement_score: 0.431,
    produced_at: "2026-06-19T00:00:00Z",
    frozen: true,
    cost: { amount: 1152, currency: "USD" },
    failure_modes: ["Over-explains; verbose reviews preferred by LLM judges"],
  },
];

export function candidateSystemsForBenchmark(
  benchmarkId: string,
): CandidateSystem[] {
  return CANDIDATE_SYSTEMS.filter((c) => c.benchmark_id === benchmarkId);
}

export function candidateSystemById(id: string): CandidateSystem | undefined {
  return CANDIDATE_SYSTEMS.find((c) => c.id === id);
}

/* ------------------------------------------------------------------ *
 * Diagnostics (one per benchmark).
 * ------------------------------------------------------------------ */

function diagnosticFor(
  benchmarkId: string,
  metrics: RawMetrics,
  fixtureItemCount: number,
): Diagnostic {
  return {
    id: `diag_${benchmarkId}`,
    benchmark_id: benchmarkId,
    benchmark_version_id: `bmv_${benchmarkId.split("bm_")[1]}_0_1_0`,
    domain_id: DOMAIN_ID,
    scaling_fit: {
      slope: 0.18 + metrics.discrimination * 0.12,
      intercept: -0.55,
      r_squared: 0.78 + metrics.robustness * 0.12,
      n_points: Math.min(8, Math.max(3, Math.round(metrics.predictive_validity * 9))),
    },
    item_discrimination: {
      mean_point_biserial: 0.34 + metrics.discrimination * 0.28,
      low_discrimination_item_ids:
        metrics.discrimination < 0.6 ? ["bi_low_discrim_001", "bi_low_discrim_002"] : [],
    },
    judge_agreement: {
      kappa: 0.55 + metrics.judge_panel_preference_rate * 0.25,
      human_judge_correlation: 0.6 + metrics.human_preference_rate * 0.2,
    },
    coverage: {
      dimensions: ["difficulty", "language", "task_type", "construct_tags"],
      matrix_uri: `https://bench-arena.dev/coverage/${benchmarkId}.html`,
    },
    contamination_risk: {
      score: Math.max(0.05, 0.4 - metrics.grounding * 0.35),
      evidence_uris: [`https://bench-arena.dev/leak-scan/${benchmarkId}.html`],
    },
    failure_modes: [
      {
        label: "Style over correctness",
        description:
          "Systems optimized against this benchmark occasionally prefer stylistic edits over verified patches.",
        affected_item_ids: [],
      },
      ...(metrics.cost_adjusted_reproducibility < 0.7
        ? [
            {
              label: "Reproduction flake",
              description:
                "Roughly 1 in 7 runs require a retry due to environment drift in the oracle harness.",
              affected_item_ids: [],
            },
          ]
        : []),
    ],
    produced_at: "2026-06-22T00:00:00Z",
  };
}

export const DIAGNOSTICS: Diagnostic[] = SYNTHETIC.map((r) => {
  const fixture = BENCHMARK_FIXTURES.find(
    (f) => f.benchmark.id === r.benchmarkId,
  );
  return diagnosticFor(r.benchmarkId, r.metrics, fixture?.items.length ?? 0);
});

export function diagnosticByBenchmark(
  benchmarkId: string,
): Diagnostic | undefined {
  return DIAGNOSTICS.find((d) => d.benchmark_id === benchmarkId);
}
