# Reproducibility Checklist

Every Bench Arena leaderboard row must reference a `manifest.json` whose contents satisfy this checklist. A row is only reproducible when **every** field below resolves to a concrete, addressable, byte-stable artifact.

## Checklist

- [ ] **Benchmark version** — semver tag (`MAJOR.MINOR.PATCH`) **and** a content-addressable hash (e.g. `sha256:...`) of the canonical benchmark artifact (questions, gold answers, verifiers, rubric files, hashes of any external item sources).
- [ ] **System version** — the frozen candidate system artifact hash (prompt bundle, scaffold config, model checkpoint digest, or compiled binary hash) plus its semver.
- [ ] **Improver version** — semver + content hash of the autoresearch loop / optimizer that produced the system, including the change-proposal prompt templates and acceptance policy.
- [ ] **Arena-task version** — semver + content hash of the held-out task suite the row is scored against (rotating hidden task source).
- [ ] **Judge version** — semver + content hash of the judge (model id + checkpoint hash, or human-rubric version). For ensembles, list every judge with the same fields.
- [ ] **Runtime environment hash** — Nix store path (`/nix/store/...`) **or** OCI container digest (`sha256:...@sha256:...`) **or** Guix system profile path. The hash must resolve to a closed, fully-pinned derivation (no `path:` references, no mutable URLs).
- [ ] **Random seed** — the integer seed **and** the RNG algorithm name (`pcg64`, `philox`, `mt19937`, `xoshiro256**`, etc.) plus the per-stream seed map (prompt sampling, item sampling, judge order, position randomization).
- [ ] **Cost budget** — declared cap in USD **and** a token-count cap split by role (system output, judge input, judge output, retry overhead). Wall-clock and cache-hit counts go in `time_budget` / trace, not here.
- [ ] **Time budget** — wall-clock cap (seconds) covering the full improve→freeze→judge pipeline, plus a per-stage breakdown (improve, evaluate, judge).
- [ ] **Trace bundle path** — absolute filesystem path to an NDJSON file containing one JSON event per line (proposals, accepts, rejects, scores, judge decisions, metrics snapshots, artifacts). Path must be reachable from the manifest; the file must be append-only and content-addressable.

## JSON manifest example

```json
{
  "schema": "bench-arena/reproducibility-manifest@1",
  "row_id": "arena.2026-06-22.sw-eng.swe-bench-lite.v3.mini",
  "benchmark": {
    "name": "swe-bench-lite",
    "version": "1.4.2",
    "content_sha256": "9f1c2b6e4a8d7c0e5b3a2f1d4e6c8b9a0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a"
  },
  "system": {
    "name": "candidate-mini",
    "version": "0.9.0",
    "artifact_sha256": "3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b"
  },
  "improver": {
    "name": "autoresearch-loop",
    "version": "2.1.0",
    "content_sha256": "5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d",
    "prompts_sha256": "6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e"
  },
  "arena_task": {
    "name": "heldout-sw-eng-q3",
    "version": "0.3.1",
    "content_sha256": "7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f",
    "hidden": true
  },
  "judge": {
    "name": "llm-judge-ensemble",
    "version": "1.0.0",
    "members": [
      { "model": "claude-opus-4.7", "revision": "sha256:8f9a0b1c...", "content_sha256": "..." },
      { "model": "gpt-5.1",        "revision": "sha256:9a0b1c2d...", "content_sha256": "..." }
    ]
  },
  "runtime": {
    "kind": "nix",
    "store_path": "/nix/store/1a2b3c4d5e6f7g8h9i0j-kbench-env",
    "nix_sha256": "1a2b3c4d5e6f7g8h9i0j1k2l3m4n5o6p7q8r9s0t1u2v3w4x5y6z7a8b9c0d1e"
  },
  "seed": {
    "master_seed": 1729384756,
    "algorithm": "pcg64",
    "streams": {
      "item_sampling": 1729384757,
      "prompt_sampling": 1729384758,
      "judge_order": 1729384759,
      "position_randomization": 1729384760
    }
  },
  "cost_budget": {
    "usd_cap": 250.00,
    "tokens": {
      "system_output_cap": 5_000_000,
      "judge_input_cap": 10_000_000,
      "judge_output_cap": 1_000_000,
      "retry_overhead_cap": 500_000
    }
  },
  "time_budget": {
    "wall_clock_seconds": 86_400,
    "stages": {
      "improve_seconds": 57_600,
      "evaluate_seconds": 21_600,
      "judge_seconds": 7_200
    }
  },
  "trace_bundle": {
    "format": "ndjson",
    "path": "/var/lib/bench-arena/runs/2026-06-22/sw-eng/swe-bench-lite/candidate-mini/trace.ndjson",
    "sha256": "0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c"
  }
}
```

## Version-pinning graph

```mermaid
flowchart TB
  RT[Runtime env hash<br/>nix store path / container digest]
  BD[Benchmark<br/>semver + sha256]
  IM[Improver<br/>semver + sha256]
  AR[Arena task<br/>semver + sha256]
  JG[Judge<br/>semver + sha256]
  SD[Seed + RNG algo]
  CO[Cost budget<br/>USD + token caps]
  TI[Time budget<br/>wall-clock seconds]
  SY[System<br/>frozen candidate]
  TR[Trace bundle<br/>NDJSON path + sha256]
  MN[manifest.json]
  RW[Leaderboard row]

  RT --> MN
  BD --> MN
  IM --> MN
  AR --> MN
  JG --> MN
  SD --> MN
  CO --> MN
  TI --> MN

  BD -->|guides| IM
  IM -->|produces| SY
  AR -->|evaluates| SY
  JG -->|scores| SY
  RT -->|executes| IM
  RT -->|executes| AR
  RT -->|executes| JG
  SD -->|drives| IM
  CO -->|caps| IM
  CO -->|caps| AR
  CO -->|caps| JG
  TI -->|caps| IM
  TI -->|caps| AR
  TI -->|caps| JG
  SY -->|emits| TR

  MN --> RW
  TR --> RW
  RW -->|points to| MN
```

## Validation rules

1. Every hash must be lowercase `sha256` and must verify against the named artifact at the declared path.
2. Versions must follow [SemVer 2.0.0](https://semver.org/); pre-release tags (`-rc1`, `-exp1`) are allowed only for rows flagged `experimental: true`.
3. The trace bundle NDJSON must contain at minimum one event of each type: `proposal`, `accept` or `reject`, `score`, `judge_decision`, `metric_snapshot`, `artifact`.
4. A row whose manifest fails any check above is downgraded to `unverified` and excluded from the canonical leaderboard ordering.
