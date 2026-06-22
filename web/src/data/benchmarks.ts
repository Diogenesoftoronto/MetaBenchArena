/**
 * Benchmark fixture loader.
 *
 * Imports the 5 benchmark fixtures shipped with the Rust workspace
 * (`benchbench/fixtures/benchmarks/*.json`) and exposes them as
 * typed `BenchmarkFixture` records. Keep this loader in sync with the
 * `crates/bench-arena/src/fixtures.rs` validator on the Rust side.
 */

import type { BenchmarkFixture, Identifier } from "@/types/bench-arena";

import fixture01 from "@bench/fixtures/benchmarks/01-model-generated-coding.json";
import fixture02 from "@bench/fixtures/benchmarks/02-human-authored-rubric.json";
import fixture03 from "@bench/fixtures/benchmarks/03-swe-bench-style.json";
import fixture04 from "@bench/fixtures/benchmarks/04-unit-test-heavy.json";
import fixture05 from "@bench/fixtures/benchmarks/05-review-rubric-heavy.json";

const RAW_FIXTURES: BenchmarkFixture[] = [
  fixture01 as unknown as BenchmarkFixture,
  fixture02 as unknown as BenchmarkFixture,
  fixture03 as unknown as BenchmarkFixture,
  fixture04 as unknown as BenchmarkFixture,
  fixture05 as unknown as BenchmarkFixture,
];

export interface BenchmarkSummary {
  slug: string;
  fixture: BenchmarkFixture;
  itemCount: number;
  domainId: Identifier;
  createdAt: string;
  shortLabel: string;
}

const SHORT_LABELS: Record<string, string> = {
  "bm_model_generated_coding_v1": "Model-Gen",
  "bm_human_authored_rubric_v1": "Human-Rubric",
  "bm_swe_bench_style_v1": "SWE-bench",
  "bm_unit_test_heavy_v1": "Unit-Test",
  "bm_review_rubric_heavy_v1": "Review-Rubric",
};

/** Filename slug <- the fixture file name (without extension). */
function slugFromFile(name: string): string {
  return name.replace(/\.json$/, "");
}

const FILE_NAMES = [
  "01-model-generated-coding.json",
  "02-human-authored-rubric.json",
  "03-swe-bench-style.json",
  "04-unit-test-heavy.json",
  "05-review-rubric-heavy.json",
];

/** Build a derived summary indexed by id. */
export const BENCHMARK_SUMMARIES: BenchmarkSummary[] = RAW_FIXTURES.map(
  (fixture, i) => ({
    slug: slugFromFile(FILE_NAMES[i]!),
    fixture,
    itemCount: fixture.items.length,
    domainId: fixture.benchmark.domain_id,
    createdAt: fixture.benchmark.created_at,
    shortLabel:
      SHORT_LABELS[fixture.benchmark.id] ?? fixture.benchmark.name.split(" ")[0]!,
  }),
);

export const BENCHMARK_FIXTURES: BenchmarkFixture[] = RAW_FIXTURES;

export function fixtureByBenchmarkId(id: Identifier): BenchmarkFixture | undefined {
  return RAW_FIXTURES.find((f) => f.benchmark.id === id);
}

export function fixtureBySlug(slug: string): BenchmarkFixture | undefined {
  return BENCHMARK_SUMMARIES.find((s) => s.slug === slug)?.fixture;
}

export function fixtureByIndex(i: number): BenchmarkFixture | undefined {
  return RAW_FIXTURES[i];
}

export function summaryByBenchmarkId(
  id: Identifier,
): BenchmarkSummary | undefined {
  return BENCHMARK_SUMMARIES.find((s) => s.fixture.benchmark.id === id);
}

export function summaryBySlug(slug: string): BenchmarkSummary | undefined {
  return BENCHMARK_SUMMARIES.find((s) => s.slug === slug);
}
