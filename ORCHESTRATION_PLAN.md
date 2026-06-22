# Bench Arena — Parallel Subagent Orchestration Plan

Working directory: `/home/diogenes/Projects/benchbench`
Repo state: empty (only `BENCH_ARENA_PLAN.md` present). Subagents must not step on each other's files.

## Execution model

All subagents run non-interactively via:

```bash
crush run --yolo --cwd /home/diogenes/Projects/benchbench --data-dir /home/diogenes/Projects/benchbench/.crush/agents/<name> "<prompt>"
```

Flags used:

- `--yolo`: auto-accept file write/edit/edit-confirm prompts (required for non-interactive).
- `--cwd /home/diogenes/Projects/benchbench`: pin workspace so all agents share the repo.
- `--data-dir /home/diogenes/Projects/benchbench/.crush/agents/<name>`: per-agent state, history, logs. Keeps agent conversations isolated and reproducible.
- `--debug`: optional; omit by default to keep logs small.

Each subagent gets a single self-contained task with:

1. Exact output paths it owns.
2. Explicit "do not touch" list of paths owned by others.
3. A reference to `BENCH_ARENA_PLAN.md` for ground truth (do not modify the plan).
4. The instruction to write only inside its own subdirectory unless explicitly told otherwise.

After all subagents finish, the orchestrator (this session) reconciles and writes the top-level `AGENTS.md`, `Cargo.toml`, `flake.nix`, and `README.md`.

## Repo layout produced

```
/home/diogenes/Projects/benchbench/
├── BENCH_ARENA_PLAN.md              # untouched (read-only for all agents)
├── README.md                        # orchestrator writes last
├── AGENTS.md                        # orchestrator writes last
├── flake.nix                        # orchestrator writes last
├── Cargo.toml                       # orchestrator writes last, after schema agent
├── rust-toolchain.toml              # orchestrator writes last
├── crates/
│   ├── bench-arena/                 # CLI binary (orchestrator)
│   │   └── src/...
│   ├── bench-schema/                # subagent B1 — JSON Schemas
│   ├── bench-scoring/               # subagent B2 — raw metrics + BT trainer
│   ├── bench-improver/              # subagent B3 — improver trait + budget runner
│   └── bench-judge/                 # subagent B4 — LLM judge templates + bias mitigations
├── schemas/                         # subagent S1 — domain/benchmark-card/arena-task schemas (also writes Cargo crate)
├── fixtures/
│   ├── benchmarks/                  # subagent F1 — 3-5 sample coding benchmarks
│   └── arena-tasks/                 # subagent F2 — 30-100 held-out coding tasks
├── prompts/
│   ├── designer/                    # subagent J1 — benchmark-generation prompts
│   ├── judge/                       # subagent J2 — LLM-judge prompts (rivalry/anti-bias)
│   └── improver/                    # subagent J3 — prompt/scaffold optimizer prompts
├── docs/
│   ├── data-model.md                # subagent D1 — narrative data-model doc
│   ├── scoring.md                   # subagent D2 — scoring-model spec
│   ├── reproducibility.md           # subagent D3 — reproducibility checklist
│   └── domain-coding.md             # subagent D4 — MVP coding-domain card
└── .crush/agents/<name>/            # per-agent crush state (not committed)
```

## Parallel groups (dependency-ordered waves)

Subagents within a wave touch disjoint paths and may run concurrently. Waves are sequential.

### Wave 0 — Skeleton (orchestrator only, fast)

The orchestrator creates the directory tree and `.gitignore` so agents have somewhere to write. Done before any subagent starts.

```bash
mkdir -p crates/{bench-arena,bench-schema,bench-scoring,bench-improver,bench-judge}/src
mkdir -p schemas fixtures/benchmarks fixtures/arena-tasks
mkdir -p prompts/{designer,judge,improver}
mkdir -p docs
mkdir -p .crush/agents
echo 'target/' > .gitignore
echo '.crush/' >> .gitignore
```

### Wave 1 — Schemas & docs (8 parallel agents, no Rust code yet)

These agents write only text/markdown/JSON. Zero overlap.

| ID  | Name            | Owns (writes only here)                                               | Reads                                |
|-----|-----------------|-----------------------------------------------------------------------|--------------------------------------|
| S1  | schema-agent    | `schemas/*.json`, `crates/bench-schema/` (skeleton + `Cargo.toml`)    | `BENCH_ARENA_PLAN.md` §Data Model    |
| D1  | data-model-doc  | `docs/data-model.md`                                                  | §Data Model                          |
| D2  | scoring-spec    | `docs/scoring.md`                                                     | §Scoring Model                       |
| D3  | repro-doc       | `docs/reproducibility.md`                                             | §Reproducibility                     |
| D4  | domain-card     | `docs/domain-coding.md`                                               | §Suggested MVP Domain                |
| J1  | designer-prompts| `prompts/designer/*.md`                                               | §Core Objects, §Main Protocol       |
| J2  | judge-prompts   | `prompts/judge/*.md`                                                  | §LLM Judge Arena, §Judge Bias       |
| J3  | improver-prompts| `prompts/improver/*.md`                                               | §AutoResearch Layer                  |

Wave 1 commands (run in parallel from one bash block):

```bash
crush run --yolo \
  --cwd /home/diogenes/Projects/benchbench \
  --data-dir /home/diogenes/Projects/benchbench/.crush/agents/schema-agent \
  "You are the schema-agent. Read /home/diogenes/Projects/benchbench/BENCH_ARENA_PLAN.md sections 'Core Objects' and 'Data Model'. Write JSON Schema 2020-12 files under /home/diogenes/Projects/benchbench/schemas/ for: domain.schema.json, benchmark.schema.json, benchmark-version.schema.json, benchmark-item.schema.json, designer.schema.json, improver.schema.json, candidate-system.schema.json, arena-task.schema.json, run.schema.json, response.schema.json, judgment.schema.json, human-vote.schema.json, judge-vote.schema.json, metric.schema.json, diagnostic.schema.json, leaderboard-snapshot.schema.json. Also scaffold /home/diogenes/Projects/benchbench/crates/bench-schema/ with Cargo.toml, src/lib.rs that re-exports the schemas as &'static str constants, and a #[test] that validates a minimal example for each schema using jsonschema crate. Do NOT touch any other directory. Do NOT modify BENCH_ARENA_PLAN.md."

crush run --yolo \
  --cwd /home/diogenes/Projects/benchbench \
  --data-dir /home/diogenes/Projects/benchbench/.crush/agents/data-model-doc \
  "You are the data-model-doc agent. Read /home/diogenes/Projects/benchbench/BENCH_ARENA_PLAN.md section 'Data Model'. Write /home/diogenes/Projects/benchbench/docs/data-model.md as a narrative reference covering: every entity, the designer×benchmark and benchmark×item matrices, foreign-key relationships, version semantics, and an ER diagram in Mermaid. Do NOT touch any other path. Do NOT modify BENCH_ARENA_PLAN.md."

crush run --yolo \
  --cwd /home/diogenes/Projects/benchbench \
  --data-dir /home/diogenes/Projects/benchbench/.crush/agents/scoring-spec \
  "You are the scoring-spec agent. Read /home/diogenes/Projects/benchbench/BENCH_ARENA_PLAN.md section 'Scoring Model'. Write /home/diogenes/Projects/benchbench/docs/scoring.md explaining: the 10 canonical raw metrics with formulas, the Dirichlet weight init algorithm in pseudocode, the Bradley-Terry pairwise training loop, the validation-set freeze protocol, the version+seed pinning rules, and the no-leaderboard-if-unstable rule. Include a worked numeric example. Do NOT touch any other path. Do NOT modify BENCH_ARENA_PLAN.md."

crush run --yolo \
  --cwd /home/diogenes/Projects/benchbench \
  --data-dir /home/diogenes/Projects/benchbench/.crush/agents/repro-doc \
  "You are the reproducibility-doc agent. Read /home/diogenes/Projects/benchbench/BENCH_ARENA_PLAN.md section 'Reproducibility'. Write /home/diogenes/Projects/benchbench/docs/reproducibility.md as a checklist: benchmark version, system version, improver version, arena-task version, judge version, runtime env hash, seed, cost budget, time budget, trace bundle path. Include a JSON manifest schema example. Do NOT touch any other path. Do NOT modify BENCH_ARENA_PLAN.md."

crush run --yolo \
  --cwd /home/diogenes/Projects/benchbench \
  --data-dir /home/diogenes/Projects/benchbench/.crush/agents/domain-card \
  "You are the domain-card agent. Read /home/diogenes/Projects/benchbench/BENCH_ARENA_PLAN.md section 'Suggested MVP Domain'. Write /home/diogenes/Projects/benchbench/docs/domain-coding.md as a formal domain card for the coding-agent domain: scope, intended construct, candidate benchmark list with one-paragraph rationale each, arena task list, success metrics, anti-patterns, and an explicit 'narrowness' declaration. Do NOT touch any other path. Do NOT modify BENCH_ARENA_PLAN.md."

crush run --yolo \
  --cwd /home/diogenes/Projects/benchbench \
  --data-dir /home/diogenes/Projects/benchbench/.crush/agents/designer-prompts \
  "You are the designer-prompts agent. Read /home/diogenes/Projects/benchbench/BENCH_ARENA_PLAN.md sections 'Core Objects', 'Main Protocol', and 'Validation'. Write three Markdown prompt templates under /home/diogenes/Projects/benchbench/prompts/designer/: 01-generate-coding-items.md (LLM-generated coding task benchmark), 02-human-authored-rubric.md (rubric-heavy benchmark), 03-swe-bench-style.md (real-issue subset). Each must include role, input contract (JSON schema reference), output contract, hard constraints (no leaked test strings, item must have verifiable oracle, difficulty calibrated), and a self-check checklist. Do NOT touch any other path. Do NOT modify BENCH_ARENA_PLAN.md."

crush run --yolo \
  --cwd /home/diogenes/Projects/benchbench \
  --data-dir /home/diogenes/Projects/benchbench/.crush/agents/judge-prompts \
  "You are the judge-prompts agent. Read /home/diogenes/Projects/benchbench/BENCH_ARENA_PLAN.md sections 'LLM Judge Arena' and 'Judge Bias'. Write /home/diogenes/Projects/benchbench/prompts/judge/01-pairwise-coding.md with: randomized A/B position, anonymized system labels (System X / System Y), explicit anti-bias instructions (ignore verbosity/style/position), structured rubric output (correctness, tests-pass, code-quality, regression-risk on 1-5 scales plus free-text rationale), and required self-disclosure if the judge recognizes its own family. Also write 02-judge-ensemble-protocol.md describing the ≥3-model ensemble, prompt-variant rotation, and disagreement logging. Do NOT touch any other path. Do NOT modify BENCH_ARENA_PLAN.md."

crush run --yolo \
  --cwd /home/diogenes/Projects/benchbench \
  --data-dir /home/diogenes/Projects/benchbench/.crush/agents/improver-prompts \
  "You are the improver-prompts agent. Read /home/diogenes/Projects/benchbench/BENCH_ARENA_PLAN.md section 'AutoResearch Layer'. Write /home/diogenes/Projects/benchbench/prompts/improver/01-prompt-optimizer.md as an autoresearch-loop prompt template with: per-step change proposal format (diff + rationale + predicted benchmark delta), accept/reject criteria, budget enforcement (token + wall-clock + step count), trace logging contract, and a stop condition. Also write 02-scaffold-optimizer.md covering tool/policy changes. Do NOT touch any other path. Do NOT modify BENCH_ARENA_PLAN.md."
```

### Wave 2 — Fixtures (3 parallel agents, depends on Wave 1 schemas)

These depend on the schemas existing. They write fixture files only.

| ID  | Name          | Owns                              | Reads                       |
|-----|---------------|-----------------------------------|-----------------------------|
| F1  | bench-fixtures| `fixtures/benchmarks/*.json` (3-5) | `schemas/*.schema.json`, `prompts/designer/*.md` |
| F2  | arena-fixtures| `fixtures/arena-tasks/*.json` (30-100) | `schemas/arena-task.schema.json`, `docs/domain-coding.md` |
| B1  | judge-panels  | `fixtures/judge-panels.json`       | `prompts/judge/*.md`        |

Wave 2 commands:

```bash
crush run --yolo \
  --cwd /home/diogenes/Projects/benchbench \
  --data-dir /home/diogenes/Projects/benchbench/.crush/agents/bench-fixtures \
  "You are the bench-fixtures agent. Read /home/diogenes/Projects/benchbench/schemas/*.json and /home/diogenes/Projects/benchbench/prompts/designer/*.md. Produce exactly 5 benchmark fixture JSON files under /home/diogenes/Projects/benchbench/fixtures/benchmarks/, each validated by jsonschema-cli or a small rust check you run. Each fixture must have ≥10 items with verifiable oracles (unit tests or golden diff), intended construct, designer metadata, version, and coverage tags from the MVP list (model-generated, human-authored, SWE-bench-style, unit-test-heavy, review/rubric-heavy). Do NOT touch any other path. Do NOT modify BENCH_ARENA_PLAN.md."

crush run --yolo \
  --cwd /home/diogenes/Projects/benchbench \
  --data-dir /home/diogenes/Projects/benchbench/.crush/agents/arena-fixtures \
  "You are the arena-fixtures agent. Read /home/diogenes/Projects/benchbench/schemas/arena-task.schema.json and /home/diogenes/Projects/benchbench/docs/domain-coding.md. Produce exactly 50 arena task JSON files under /home/diogenes/Projects/benchbench/fixtures/arena-tasks/ covering: small bug fixes, focused feature with tests, refactors without behavior change, CI failure triage, and performance improvements with hidden workload. Every task must declare hidden oracle location and difficulty. Do NOT touch any other path. Do NOT modify BENCH_ARENA_PLAN.md."

crush run --yolo \
  --cwd /home/diogenes/Projects/benchbench \
  --data-dir /home/diogenes/Projects/benchbench/.crush/agents/judge-panels \
  "You are the judge-panels agent. Read /home/diogenes/Projects/benchbench/prompts/judge/*.md and /home/diogenes/Projects/benchbench/schemas/judge-vote.schema.json. Produce /home/diogenes/Projects/benchbench/fixtures/judge-panels.json describing a ≥3-model ensemble with explicit model identifiers, prompt-variant rotation seeds, and a position-randomization schedule. Do NOT touch any other path. Do NOT modify BENCH_ARENA_PLAN.md."
```

### Wave 3 — Rust crates (4 parallel agents, depends on Wave 1 schemas)

Each writes one crate only. No overlap.

| ID  | Name        | Owns                                  | Reads                              |
|-----|-------------|---------------------------------------|------------------------------------|
| C1  | schema-crate| `crates/bench-schema/`               | (already scaffolded by S1)         |
| C2  | scoring-crate| `crates/bench-scoring/`             | `docs/scoring.md`                  |
| C3  | improver-crate| `crates/bench-improver/`           | `prompts/improver/*.md`            |
| C4  | judge-crate | `crates/bench-judge/`                 | `prompts/judge/*.md`               |

Wave 3 commands:

```bash
crush run --yolo \
  --cwd /home/diogenes/Projects/benchbench \
  --data-dir /home/diogenes/Projects/benchbench/.crush/agents/scoring-crate \
  "You are the scoring-crate agent. Write /home/diogenes/Projects/benchbench/crates/bench-scoring/Cargo.toml (depends on serde, serde_json, rand, ndarray, thiserror) and src/lib.rs with: RawMetrics struct (the 10 canonical metrics from docs/scoring.md), Dirichlet init with seeded rng, BradleyTerryTrainer with pairwise loss + L2 reg, weight-versioning + reproducibility manifest emission, and unit tests for: monotonic weight sums to 1, BT trainer converges on synthetic preferences, weight serialization round-trip. Do NOT touch any other path. Do NOT modify BENCH_ARENA_PLAN.md."

crush run --yolo \
  --cwd /home/diogenes/Projects/benchbench \
  --data-dir /home/diogenes/Projects/benchbench/.crush/agents/improver-crate \
  "You are the improver-crate agent. Write /home/diogenes/Projects/benchbench/crates/bench-improver/Cargo.toml (depends on serde, tokio, async-trait, thiserror) and src/lib.rs with: Improver trait (async fn propose, async fn evaluate, fn accept), Budget struct (tokens, wallclock, steps), PromptOptimizer and ScaffoldOptimizer implementations that emit and accept ChangeProposal records, trace logger writing NDJSON, and a deterministic replay test. Do NOT touch any other path. Do NOT modify BENCH_ARENA_PLAN.md."

crush run --yolo \
  --cwd /home/diogenes/Projects/benchbench \
  --data-dir /home/diogenes/Projects/benchbench/.crush/agents/judge-crate \
  "You are the judge-crate agent. Write /home/diogenes/Projects/benchbench/crates/bench-judge/Cargo.toml (depends on serde, serde_json, rand, thiserror) and src/lib.rs with: Judge trait (async fn judge_pair returns Judgment), LlmJudge impl that loads prompts from /home/diogenes/Projects/benchbench/prompts/judge/, position randomization, style normalization hook, family-recognition self-disclosure flag, ensemble aggregator reporting disagreement rate, and a test using a stub judge. Do NOT touch any other path. Do NOT modify BENCH_ARENA_PLAN.md."
```

### Wave 4 — CLI binary (orchestrator only, depends on Wave 3)

Orchestrator writes `crates/bench-arena/` (the `crush`-style CLI: `init`, `validate`, `improve`, `arena`, `judge`, `score`, `leaderboard`, `doctor`) plus the workspace `Cargo.toml`, top-level `flake.nix`, `rust-toolchain.toml`, `README.md`, `AGENTS.md`.

## Safety rails

- Per-agent `--data-dir` keeps state isolated; sessions don't bleed.
- Each prompt names exactly the files it owns and forbids the rest.
- All agents are told never to modify `BENCH_ARENA_PLAN.md`.
- The orchestrator does not start Wave N+1 until Wave N's `job_output` returns success.

## Failure handling

- If an agent times out, re-run with `--session <id>` to continue where it stopped.
- If files collide, the orchestrator inspects `.crush/agents/<name>/logs/` and arbitrates manually.
- No agent is given `sudo`-equivalent access; all writes stay inside `/home/diogenes/Projects/benchbench/`.

## Wall-clock estimate

- Wave 0: seconds.
- Wave 1: 8 agents in parallel, ~3-6 min each. Total wall: ~6 min.
- Wave 2: 3 agents in parallel, ~4-8 min each. Total wall: ~8 min.
- Wave 3: 3 agents in parallel, ~5-10 min each (Rust compile on first run). Total wall: ~10 min.
- Wave 4: orchestrator, ~5-15 min (cargo build --workspace).

Estimated end-to-end: ~35-45 min for a fully scaffolded, compilable, fixture-populated Phase 0+1 MVP.

## Status

Wave 0 not yet started. Awaiting orchestrator approval to begin.
