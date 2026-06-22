# Data Model

This document is the narrative reference for the Bench Arena data model. It expands the entity list in [`BENCH_ARENA_PLAN.md`](../BENCH_ARENA_PLAN.md) § *Data Model* into a complete picture: every entity, the foreign-key relationships between them, the matrices that drive analysis, and the version semantics that make the leaderboard reproducible.

The canonical machine-readable form of these entities lives as JSON Schemas under [`../schemas/`](../schemas/) (currently empty; schemas are referenced by name where useful). The prose here is the source of truth for meaning and intent; the schemas only formalize shape.

## Design principles

1. **Versions are immutable.** A `BenchmarkVersion` is a frozen snapshot of a benchmark's contents. Editing a benchmark produces a new version; nothing is ever mutated in place.
2. **Content-hash identifiers.** Every artifact whose semantics matter for reproducibility — benchmark versions, items, candidate systems, runs, and judgments — is identified by a content hash of its canonical serialization. The hash *is* the identity: if two byte streams hash the same, they are the same artifact.
3. **Raw traces are first-class scientific artifacts.** Prompts, model outputs, tool traces, code-execution logs, judge prompts, and human vote records are stored verbatim, not just as summaries. The raw trace is part of the scientific value of any result; derived metrics are a view on top of it.
4. **Matrices are first-class.** The interesting questions in Bench Arena are matrix-shaped (e.g., did this benchmark produce a system that wins on these arena tasks?). The data model represents those matrices explicitly rather than forcing them to be reconstructed by joins.
5. **Provenance is recorded at write time.** Every entity carries the version of every other entity that produced it, so any leaderboard row can be replayed bit-for-bit.

## Entity overview

The minimum schema has fifteen entities, grouped by role:

| Group | Entities |
|---|---|
| Benchmark authoring | `Domain`, `Benchmark`, `BenchmarkVersion`, `BenchmarkItem`, `Designer` |
| System improvement | `Improver`, `CandidateSystem` |
| Evaluation | `ArenaTask`, `Run`, `Response` |
| Judgment | `Judgment`, `HumanVote`, `JudgeVote` |
| Analysis | `Metric`, `Diagnostic`, `LeaderboardSnapshot` |

## Entities

### Domain

A `Domain` is the high-level capability area that a benchmark targets — for example *coding-agent prompts* or *research-assistant prompts*. Domains are how users filter the leaderboard, and they are also the unit of "intended scope" used to mitigate benchmark narrowness (see the plan's *Key Risks*).

A domain carries:

- A stable identifier (slug) and human-readable name.
- A short description of the intended construct.
- The list of construct facets the domain claims to cover (used to build coverage maps).
- A versioned taxonomy of task types within the domain (e.g., for coding: bug fix, feature add, refactor, CI repair, performance).

### Benchmark

A `Benchmark` is the durable, named idea of a measurement instrument. It has its own identity across time and across versions. A `Benchmark` is *not* a frozen set of items — that is what `BenchmarkVersion` is for.

A benchmark records:

- The owning `Designer` (or design team).
- The `Domain` it targets.
- An intended construct statement.
- A list of `BenchmarkVersion`s, each pinned to a content hash.
- Metadata: license, intended use, known weaknesses, and reproducibility notes.

### BenchmarkVersion

A `BenchmarkVersion` is an immutable, content-hash-identified snapshot of a benchmark's items, scoring rules, and configuration. Two rules follow from immutability:

- A version's identifier is `hash(canonical_serialize(items, scoring, config))`. If you change the items, the scoring, or the configuration, the hash changes and you have a new version.
- Old versions are never edited or deleted. A benchmark may be superseded by a newer version, but the old one remains queryable forever so historical leaderboards stay reproducible.

A `BenchmarkVersion` also records:

- Its parent benchmark.
- The designer version that produced it (see `Designer`).
- The full item set (by reference to `BenchmarkItem` content hashes).
- Scoring rules: the function that turns raw responses into scores.
- A red-team/validation report.

### BenchmarkItem

A `BenchmarkItem` is a single, content-hash-identified task within a benchmark. It holds:

- The task prompt and any required input artifacts (code repos, documents, images).
- Reference solutions and reference test suites where applicable.
- Construct tags (which construct facet this item exercises).
- Difficulty and discrimination priors, filled in by `Diagnostic` once enough `Response`s exist.
- Provenance: where the item came from (human-authored, model-generated, mined from real issues) and licensing.

Items are also content-hash identified so that an item appearing in multiple benchmark versions still has a single canonical identity.

### Designer

A `Designer` is the entity (human team, automated agent, or hybrid pipeline) that produces benchmark versions. Designers themselves are versioned: a given `Designer` may be used to produce many `BenchmarkVersion`s, and the designer's own configuration (prompts, seeds, generation policy) is tracked.

A designer record holds:

- Identity and authorship.
- Versioned configuration: prompts, models, sampling parameters, and any human-in-the-loop policy.
- A log of every `BenchmarkVersion` it produced.

The **designer × benchmark matrix** records every pair `(designer_version, benchmark_version)` and lets us attribute benchmark quality to a specific design process, not just an abstract name.

### Improver

An `Improver` takes a baseline system plus a benchmark version and produces a new `CandidateSystem`. Like designers, improvers are versioned; the improver's configuration (its own prompts, optimizer algorithm, scaffold, search procedure, budget policy) is part of the data model because improvement-budget confounds are a primary concern.

A improver record holds:

- Identity, version, and authorship.
- Configuration: algorithm, hyperparameters, model used for prompt/scaffold search, tooling.
- Budget policy: how cost, time, and iterations are allocated.
- A log of every `(benchmark_version, baseline_system) -> candidate_system` it produced.

### CandidateSystem

A `CandidateSystem` is the artifact an improver emits: a versioned, runnable system. It is content-hash identified by its full definition — prompts, scaffold code, tool wiring, and any weights or checkpoints referenced by hash.

A candidate system carries:

- The `Improver` version that produced it.
- The `BenchmarkVersion` it was improved against (and, optionally, earlier benchmarks in a curriculum).
- The baseline system it started from.
- A `SystemCard` with cost, latency, and known failure modes.
- A log of every `Run` produced by evaluating this system.

### ArenaTask

An `ArenaTask` is a held-out, real-world task used to measure whether improvements transfer. Arena tasks are deliberately *outside* any benchmark: this is what makes downstream win rate meaningful.

An arena task holds:

- The task prompt and any required environment setup.
- A versioned, content-hash-identified scoring rubric (for LLM judges) and any automated checks.
- Construct tags for coverage analysis.
- Provenance and licensing.
- A history of which `Run`s evaluated it.

Arena tasks are versioned for the same reason benchmark versions are: a held-out set must stay held-out and unchanged for prior results to remain comparable.

### Run

A `Run` is a single execution of a `CandidateSystem` on a single `ArenaTask` (or, for benchmark evaluation, on a single `BenchmarkItem`). It is the unit at which traces are written.

A run records:

- The candidate system version, arena task (or item) version, and runtime environment version.
- Random seed, cost budget, and time budget consumed.
- The raw trace: every prompt sent, every model output, every tool call, every code-execution log. The trace is stored verbatim.
- A pointer to the `Response` produced (the run's final answer for the task).

### Response

A `Response` is the artifact extracted from a run for judging: the final answer, patch, or output that the candidate system produced for the task. Responses are stored separately from runs so multiple judges can evaluate the same response without re-running the system.

A response holds:

- The `Run` it came from.
- The answer/patch/output body.
- Any intermediate artifacts (test results, screenshots) that the task rubric requires.

### Judgment

A `Judgment` is the result of evaluating a `Response` against the task's rubric. It is the parent type of the two concrete judgment kinds below; queries can aggregate over all judgments of either kind.

### HumanVote

A `HumanVote` is a judgment cast by a human rater. Because human votes are noisier and gameable than machine judgments, they carry extra metadata:

- The rater (anonymized, but stable across votes for reliability scoring).
- The vote form (Likert rating, pairwise preference, rubric score).
- Position randomization settings (for pairwise).
- Gold-standard check item results for this rater on this vote.
- Timestamp and session metadata.

### JudgeVote

A `JudgeVote` is a judgment cast by an LLM judge. It carries:

- The judge model identifier and version (its prompt template and configuration are content-hash identified).
- The judge prompt and the judge's full output (verbatim — biases and reasoning traces are evidence).
- Position randomization settings (for pairwise) and style-normalization settings.
- Token and cost usage.

### Metric

A `Metric` is a derived quantity computed from a set of runs and judgments. Metrics are stored as named, versioned formulas so that "win rate against X" or "cost-adjusted score" always means the same thing across snapshots.

A metric record holds:

- The formula definition (expression over runs, responses, judgments, costs).
- The slice it is computed over (e.g., a specific benchmark version × system version × arena task version triple).
- The numeric value and confidence interval.
- The list of input entity versions used in the computation, for reproducibility.

### Diagnostic

A `Diagnostic` is a meta-analysis result about a benchmark, a system, or a judge. Examples include item-level difficulty and discrimination, scaling curves, judge agreement, human/judge correlation, contamination risk, and robustness perturbations.

A diagnostic holds:

- The diagnostic kind and version of the algorithm that produced it.
- The slice of entities it covers.
- The structured findings (tables, distributions, anomaly flags).
- A pointer back to the underlying runs and judgments so the diagnostic can be re-derived.

### LeaderboardSnapshot

A `LeaderboardSnapshot` is a frozen view of the leaderboard at a point in time. It exists so that "what was the ranking on date X?" is answerable forever.

A snapshot records:

- The generation timestamp and the versions of all upstream entities in force at that moment.
- The metric(s) used to rank.
- The ordered rows: benchmark version, derived systems, downstream win rate, cost-adjusted score, judge agreement, human/judge correlation, and any filters applied.
- A pointer to the `Diagnostic`s that justify the ranking (e.g., judge-agreement report).

## Foreign-key relationships

Arrows below are "is referenced by" (the head entity holds a foreign key to the tail). Identifiers are content hashes unless noted.

```
Domain                       (no upstream refs)
  ↑
Benchmark                     → Domain
  ↑
BenchmarkVersion              → Benchmark, Designer (versioned), BenchmarkItem[]
  ↑
BenchmarkItem                 (self-contained; identified by content hash)

Designer (versioned)          → (no upstream refs)
  ↑
BenchmarkVersion              (see above)

Improver (versioned)          → (no upstream refs)
  ↑
CandidateSystem               → Improver, BenchmarkVersion, CandidateSystem (baseline)

CandidateSystem               → Run[]
Run                           → CandidateSystem, ArenaTask, RuntimeEnvironment
Run                           → Response
Response                      → Run

ArenaTask (versioned)         → (no upstream refs)
  ↑
Run                           (see above)

Response                      → Judgment[]
Judgment                      → Response, RubricVersion
  ├── HumanVote               → Judgment
  └── JudgeVote               → Judgment, JudgeModel (versioned)

BenchmarkVersion / CandidateSystem / ArenaTask / JudgeModel
                              → Metric[]    (derived over slices of these)
Metric                        → Diagnostic[]
BenchmarkVersion / CandidateSystem
                              → LeaderboardSnapshot[]
```

A few notes on the shape of these relationships:

- `BenchmarkVersion` references items **by content hash**, not by inclusion. The same item may appear in many versions; the benchmark version simply lists which hashes it includes.
- `CandidateSystem` records the `BenchmarkVersion` it was improved *against* as a foreign key. This is the field the `benchmark_used_for_improvement × resulting_system` matrix indexes.
- `Run` is the join entity that makes the `candidate_system × arena_task` matrix queryable as a table rather than as a cross-product.
- `Judgment` is a parent type; concrete `HumanVote` and `JudgeVote` rows inherit the judgment's foreign key to `Response`. Aggregations over "all votes on response R" should query over both child tables.
- `Metric` references its input entities by version so that recomputation is possible even after upstream versions are superseded.

## Important matrices

The plan enumerates the matrix-shaped questions the data model has to support. Each is materialised as an explicit query shape, not as a reconstructed join:

| Matrix | Rows | Columns | Source of cells |
|---|---|---|---|
| `designer × benchmark` | designer version | benchmark version | row exists if the designer produced that benchmark version; cells carry validation report and intended construct |
| `benchmark × item` | benchmark version | item content hash | row exists if the item is included in that version; cells carry per-version position and weighting |
| `candidate_system × arena_task` | candidate system version | arena task version | run records; cells carry raw trace pointers and response hashes |
| `benchmark_used_for_improvement × resulting_system` | benchmark version | candidate system version | rows link systems back to the benchmark they were improved against |
| `resulting_system × human_vote` | candidate system version | human vote | votes on responses produced by that system in blind A/B |
| `benchmark × downstream_win_rate` | benchmark version | (derived scalar) | computed from the systems produced under that benchmark and their arena win rates |
| `item × answerer_model` | benchmark item content hash | model identifier | benchmark evaluation runs; cells carry per-model score |
| `judge × decision` | judge (human or model) | response pair or rubric dimension | vote records; cells carry decision, confidence, and disagreement metadata |

These are the primary analytical surfaces of the leaderboard and diagnostics pages.

## Version semantics

The version model is the load-bearing piece of the data model. Every entity whose semantics affect reproducibility is versioned, and the rules are uniform across entity types:

- **Identifiers are content hashes.** The id of a `BenchmarkVersion`, `BenchmarkItem`, `CandidateSystem`, `ArenaTask`, `Run` config, `JudgeModel`, or `RuntimeEnvironment` is `hash(canonical_serialization)`. If you change anything that affects what runs would produce, the id changes.
- **Versions are immutable.** Once a version exists, it cannot be edited. Fixing a typo in a benchmark item produces a new version with a new content hash; the old version remains queryable so old leaderboard rows stay reproducible.
- **Provenance is recorded at write time.** When a `BenchmarkVersion` is created, it records which `Designer` version produced it. When a `CandidateSystem` is created, it records which `Improver` version and `BenchmarkVersion` produced it. When a `Run` is created, it records candidate system, arena task, judge, and runtime versions. When a `Metric` is computed, it records which versions of which entities it sliced over.
- **Leaderboard rows are reproducible.** Every `LeaderboardSnapshot` row points to the version of every entity used to produce it: benchmark version, system version, improver version, arena task version, judge version, runtime environment, random seed, cost budget, and time budget. A reader can replay a row bit-for-bit from those pointers and the stored raw traces.

The consequence is that "the leaderboard changed because we re-ran things" and "the leaderboard changed because we re-defined things" are distinguishable: the former updates scores against the same entity versions, the latter produces a new entity version and the old leaderboard snapshots stay valid as historical record.

## Raw traces as first-class artifacts

The plan states it plainly: *"The raw trace is part of the scientific value. Summaries are not enough."* The data model reflects this in three ways:

1. **`Run` stores the raw trace verbatim.** Every prompt sent, every model output, every tool call, every code-execution log is recorded as it happened, not as a post-hoc summary.
2. **`Response` is separated from `Run` so that the same trace can be re-judged.** Storing only a final score would force re-evaluation whenever we want a new metric; storing the trace and the response separately means a new judge or a new rubric can be applied to existing data.
3. **`JudgeVote` stores the judge prompt and the judge's full output.** Judge biases and reasoning are evidence, not noise to be filtered out, so they are preserved alongside the decision.

Diagnostics, metrics, and leaderboard snapshots are all views derived from these raw artifacts. They are useful for navigation, but the raw traces underneath are what make any result auditable and re-derivable.

## ER diagram

```mermaid
erDiagram
    Domain ||--o{ Benchmark : "groups"
    Designer ||--o{ BenchmarkVersion : "produces"
    Benchmark ||--o{ BenchmarkVersion : "versions"
    BenchmarkVersion ||--o{ BenchmarkItem : "includes"
    BenchmarkItem }o--o{ BenchmarkVersion : "appears in"

    Improver ||--o{ CandidateSystem : "produces"
    BenchmarkVersion ||--o{ CandidateSystem : "improved against"
    CandidateSystem }o--o| CandidateSystem : "baseline"
    CandidateSystem ||--o{ Run : "executes"

    ArenaTask ||--o{ Run : "evaluated by"
    Run ||--|| Response : "produces"
    Response ||--o{ Judgment : "evaluated by"
    Judgment ||--o| HumanVote : "human"
    Judgment ||--o| JudgeVote : "llm"

    CandidateSystem ||--o{ Metric : "sliced over"
    BenchmarkVersion ||--o{ Metric : "sliced over"
    ArenaTask ||--o{ Metric : "sliced over"
    Metric ||--o{ Diagnostic : "feeds"
    Diagnostic ||--o{ LeaderboardSnapshot : "supports"
    BenchmarkVersion ||--o{ LeaderboardSnapshot : "ranks"
    CandidateSystem ||--o{ LeaderboardSnapshot : "ranks"
```

## Cross-references

- Plan section: [`BENCH_ARENA_PLAN.md`](../BENCH_ARENA_PLAN.md) § *Data Model* (the schema list and matrix enumeration that this document expands).
- Storage section: [`BENCH_ARENA_PLAN.md`](../BENCH_ARENA_PLAN.md) § *Storage* (the rule that raw traces are stored verbatim).
- Reproducibility section: [`BENCH_ARENA_PLAN.md`](../BENCH_ARENA_PLAN.md) § *Reproducibility* (the version pointers every leaderboard row must carry).
- JSON Schemas: [`../schemas/`](../schemas/) — referenced by entity name (e.g., `benchmark.schema.json`, `candidate-system.schema.json`). The schemas formalize the shape of the entities above; this document defines their meaning. Schemas may not yet be present in the repository; the data model itself does not depend on them.
