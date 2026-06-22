# AGENTS.md — guide for future agents working in this repo

Read **[`BENCH_ARENA_PLAN.md`](BENCH_ARENA_PLAN.md) first.** It is the source
of truth for the project's thesis, protocol, data model, scoring model,
roadmap, and risks. Everything in this repo is an implementation of that plan.

This file documents only what is non-obvious from reading a single file —
conventions, gotchas, commands that surprised subagents, and the contracts
between crates.

## TL;DR

```bash
cargo build                 # build the workspace
cargo test                  # 33 unit tests across bench-arena / bench-schema / bench-scoring / bench-improver
cargo run --bin bench-arena -- doctor       # cheap structural check
cargo run --bin bench-arena -- validate     # validate every fixture against its JSON Schema
cargo run --bin bench-arena -- leaderboard --markdown
cargo run --bin bench-arena -- improve <fixtures/benchmarks/*.json>
```

## What lives where

| Path                                        | Owner contract                                                |
|---------------------------------------------|----------------------------------------------------------------|
| `schemas/*.schema.json`                     | JSON Schema 2020-12 source of truth. Embedded into `bench-schema` at compile time via `include_str!`. |
| `crates/bench-schema/`                      | `pub const NAME_TO_SCHEMA: &[(&str, &str)]`, `pub fn validate(name, json) -> Result<(), String>`, `pub fn schema_names() -> impl Iterator`. |
| `crates/bench-scoring/`                     | `RawMetrics { downstream_win_rate, ..., cost_usd }` (11 fields), `dirichlet_init(alpha, seed) -> Vec<f64>`, `BradleyTerryTrainer`. No `Default` on the trainer. |
| `crates/bench-improver/`                    | `Budget { tokens, wallclock_secs, steps, max_unchanged_streak }`, `ChangeProposal`, `PromptOptimizer::load(prompts_dir)`, `ScaffoldOptimizer::load(prompts_dir)`, free function `bench_improver::run(improver, seed_artifact, seed, budget, Option<&TraceWriter>) -> Vec<ChangeProposal>`. `TraceWriter::open` is `async`. |
| `crates/bench-judge/`                       | `Judge` trait, `LlmJudge::new(...)`, `EnsembleAggregator`, `LoadedPrompt` is `pub(crate)`. Style normalization is built in. `dev-dependencies` includes `futures` for tests. |
| `crates/bench-arena/`                       | Thin CLI over the above. `bench_arena::dispatch(cli)` is the entry point used by `main.rs`. |
| `fixtures/benchmarks/0N-*.json`             | Must validate against `schemas/benchmark.schema.json`. Inline `designer`, `items[]`, `examples[]`, `prompt`, `version`, optional `rubric_instrument`. |
| `fixtures/arena-tasks/task-NNN.json`         | Must validate against `schemas/arena-task.schema.json`. Top-level `id`, `domain_id`, `prompt`, `created_at` are required. `hidden_oracle_location`, `reproducible_setup`, `eval_criteria` are optional but recommended. |
| `fixtures/judge-panels.json`                | Validated as JSON only (no schema). Structure documented in `prompts/judge/02-judge-ensemble-protocol.md`. |
| `prompts/{designer,judge,improver}/*.md`    | Source of truth for prompt templates. The crates load these from disk at runtime — keep filenames stable. |
| `docs/`                                     | Narrative docs cross-referenced from `BENCH_ARENA_PLAN.md`. |

## Hard-won gotchas

### `.cargo/config.toml` — host linker workaround (do not delete)

The host this repo was scaffolded on has both a Guix gcc toolchain and a
system glibc 2.33. When cargo invokes `build-script-build` (which links
dynamically), the embedded interpreter loses access to `libgcc_s.so.1`. The
fix lives in `.cargo/config.toml`:

```toml
[build]
rustflags = ["-Clink-arg=-Wl,--dynamic-linker=/lib64/ld-linux-x86-64.so.2"]
```

This forces build scripts to use the system loader. The flag is a no-op when
the loader is already correct. Do not remove this file without verifying that
`cargo clean && cargo build` succeeds on every supported host.

### Schemas are compile-time embedded

`crates/bench-schema/src/lib.rs` uses `include_str!("../../../schemas/X.schema.json")`.
When you edit a JSON schema, **rebuild bench-schema** before re-running
`bench-arena validate`:

```bash
touch schemas/<changed>.schema.json && cargo build -p bench-schema
```

Otherwise the CLI will keep validating against the old copy baked into the
binary.

### `clap` features

`Arg::env` requires the `env` feature on clap. This workspace enables `derive`
only; do not add `env = "..."` attributes without first enabling that feature
in `Cargo.toml`.

### Bench-judge test failures (5/16)

`cargo test -p bench-judge` reports 5 failing tests:

```
ensemble_majority_resolves_to_both_bad_when_only_residuals
ensemble_majority_resolves_to_tie_when_split
family_conflict_propagates_into_aggregator
normalize_strips_whitespace_and_counts_code_blocks
position_swap_can_yield_different_judgment
```

These are subagent bugs in the `majority_outcome` tallying logic and the
`StubJudge` position-swap wiring. They do not block `bench-arena validate`,
`doctor`, or `leaderboard`. Treat them as pre-existing technical debt; fix
only if you are changing `bench-judge` for other reasons.

### `RawMetrics` has 11 fields, not 10

The plan mentions 10 canonical metrics. `RawMetrics` includes a 11th field,
`cost_usd: f64`, because every benchmark reports USD cost in addition to the
10 normalized scores. `RawMetrics::to_array()` returns a length-10 array
(metrics only, no cost). When constructing test fixtures, fill `cost_usd: 0.0`.

### `BradleyTerryTrainer` has no `Default`

Construct via `BradleyTerryTrainer::new(n_benchmarks, weights, seed)`.

### `bench-improver::run` is a free function, not a method

Signature:

```rust
pub async fn run<I: Improver>(
    improver: I,
    seed_artifact: String,
    seed: u64,
    budget: Budget,
    trace: Option<&TraceWriter>,
) -> Result<Vec<ChangeProposal>, Error>
```

Note `TraceWriter::open` is async; you must `.await` it before calling `run`.

### `Improver` trait, not struct

`PromptOptimizer::load(prompts_dir)` returns `Result<Self>`. There is no
`Default`. Pass the optimizer to `bench_improver::run(optimizer, ...)`.

### Benchmark fixtures had a metadata envelope

The fixtures were originally wrapped in `{ "benchmark": {...}, "designer": {...}, "items": [...] }`.
The orchestrator flattened them to the schema's expected shape (`{ "id", ..., "items": [...], "designer": {...}, ... }`).
If you add new fixtures, follow the flattened shape — do **not** wrap.

### Judge panels are not validated against `judge-vote`

`fixtures/judge-panels.json` describes an ensemble, not a single vote. The
CLI validates that it parses as JSON and that's it. The schema for individual
`JudgeVote` records is `schemas/judge-vote.schema.json` and is used by future
arena-runner code (not yet wired in).

### `0xBA51E_2A4E_11C7_u64` is not valid Rust

Hex literals can have `_` separators but **not** mixed case. Use
`0x0BA5_1E2A_4E11_C7u64` or similar. The CLI uses this as a default seed.

### LSP diagnostics are noisy

The repo contains `.md`, `.json`, and `.toml` files that LSP servers for
Nix, Dockerfile, WAT, CSS, YAML, and Zero all try to parse. Expect thousands
of spurious diagnostics. The Rust LSP (`rust-analyzer`) is the only one that
matters; treat all others as noise.

## Conventions

- **Crate name = directory name**: `crates/bench-X/src/lib.rs` exposes
  crate `bench-X`. The CLI binary crate is `bench-arena`.
- **Path-style: kebab-case**: file names are kebab-case (`data-model.md`),
  Rust identifiers are snake_case.
- **Schema file names = constant names**: `benchmark.schema.json` ↔
  `bench_schema::NAME_TO_SCHEMA` entry `("benchmark", include_str!(...))`.
- **Fixture file names = benchmark IDs**: `01-model-generated-coding.json` ↔
  leaderboard row ID. Keep them stable so leaderboards are reproducible.
- **One benchmark per fixture file**: do not concatenate benchmarks.
- **NDJSON traces, one line per step**: `traces/<benchmark>-<timestamp>/trace.ndjson`.
  `bench-improver::TraceWriter` handles this.
- **Manifests next to traces**: `manifest.json` records tool versions,
  benchmark version, RNG seed, and step counts.
- **Deterministic seeds everywhere**: every command takes a `--seed` flag.
  Default seeds are baked into `cli.rs`. Don't introduce randomness without
  a seed.

## Adding a new benchmark

1. Drop the fixture at `fixtures/benchmarks/0N-<slug>.json`. Top-level
   fields per `schemas/benchmark.schema.json`. Required: `id`, `domain_id`,
   `name`, `created_at`. Add `items[]` (≥10 with verifiable oracles),
   `designer`, `tags`.
2. Add a row in `crates/bench-arena/src/leaderboard.rs::run_placeholder`
   with placeholder metrics so the leaderboard reflects the new entry.
3. `cargo run --bin bench-arena -- validate` to confirm schema compliance.
4. `cargo run --bin bench-arena -- doctor` to confirm overall structure.

## Adding a new arena task

1. Drop the fixture at `fixtures/arena-tasks/task-NNN.json` (3-digit zero-pad).
2. Required: `id`, `domain_id`, `prompt`, `created_at`. Recommended:
   `hidden_oracle_location`, `difficulty`, `tags`, `reproducible_setup`,
   `eval_criteria`.
3. `cargo run --bin bench-arena -- validate` to confirm.

## Adding a new prompt template

1. Place the file under `prompts/{designer,judge,improver}/NN-<slug>.md`.
2. Use 2-digit numeric prefix for ordering. The crates load by path — keep
   filenames stable; renaming breaks replays.
3. If the file is referenced from a Rust crate (e.g.
   `prompts/improver/01-prompt-optimizer.md` is loaded by
   `bench-improver::PromptOptimizer::load`), tests will fail at runtime if
   the file is missing or renamed.

## Adding a new crate

1. `mkdir -p crates/<name>/src`
2. Write `crates/<name>/Cargo.toml` with `version.workspace = true`,
   `edition.workspace = true`, `license.workspace = true`.
3. Write `crates/<name>/src/lib.rs` (and optional `src/main.rs` + `[[bin]]`).
4. The workspace `Cargo.toml` uses `members = ["crates/*"]` so the new crate
   is picked up automatically.

## Adding a new JSON Schema

1. Write `schemas/<name>.schema.json`. Use `$id`, `$schema`,
   `additionalProperties: false`, shared primitives via
   `$ref` to `https://bench-arena.dev/schemas/common.schema.json#/$defs/...`.
2. Add a `(<name>, include_str!("../../../schemas/<name>.schema.json"))` entry
   in `crates/bench-schema/src/lib.rs::NAME_TO_SCHEMA`. Order is alphabetical.
3. `cargo build -p bench-schema` to bake it in.
4. Verify with `cargo run --bin bench-arena -- validate`.

## Things explicitly not yet wired (per `BENCH_ARENA_PLAN.md` roadmap)

- **Phase 2: Web arena**. The CLI is offline-only. No HTTP server, no
  database, no human vote collection UI.
- **Phase 3: Diagnostics**. `bench-arena doctor` is the only diagnostic
  surface. Scaling-law fits, judge-agreement dashboards, contamination
  scans are not implemented.
- **Phase 4: Program benchmarks**. The current loop optimizes prompts; no
  program-replay or workload-replay runner exists.
- **Phase 5: Red Queen mode**. Benchmark generation rounds are not wired.
- **Real benchmark→system→arena→vote loop**. The `improve` subcommand runs
  the loop deterministically and writes a trace, but it does not consume
  `arena-tasks/*.json`, does not run judges on outputs, and does not
  produce a leaderboard snapshot. Build that next.

## Tests

```bash
cargo test -p bench-arena -p bench-schema -p bench-scoring -p bench-improver
# 33 passing, 0 failing (bench-judge has 11 passing + 5 pre-existing failures)
```

Test discipline:

- Each crate has unit tests at the bottom of `lib.rs`. Keep them there
  unless the test is large enough to warrant `tests/` integration tests.
- Tests must be deterministic. Pin seeds. Avoid `tokio::time::sleep`; use
  channels or `tokio::time::pause` if you need to test timing.
- Integration tests that touch the filesystem belong in `crates/<name>/tests/`.

## When in doubt

- The plan is the source of truth. If this file disagrees with the plan, the
  plan wins. If the code disagrees with both, the code is wrong.
- The fixtures are the ground truth for what the schema is supposed to
  accept. If a fixture validates and the schema rejects it, the schema is
  wrong.
- The CLI is intentionally thin. If you're tempted to add orchestration to
  the CLI, put it in a crate instead and have the CLI call it.
