# Bench Arena

Rank benchmarks by the downstream systems they create.

Most benchmark leaderboards answer: *which model scores highest on this benchmark?*
**Bench Arena** answers a different recursive-improvement question:

> Which benchmark produces the best real-world improvements when systems are
> optimized against it?

A benchmark is treated as a candidate training, selection, tuning, or research
signal. If optimizing against a benchmark produces systems that users prefer,
trust more, or find more useful on held-out real work, that benchmark is
valuable. If it only produces benchmark-specific tricks, it is Goodharted and
ranks lower.

See [`BENCH_ARENA_PLAN.md`](BENCH_ARENA_PLAN.md) for the full thesis,
protocol, scoring model, data model, and roadmap.

## Status

This is the **Phase 0 + Phase 1 MVP** scaffold:

- Project definition complete (`docs/domain-coding.md`).
- Offline prototype complete: 5 coding benchmark fixtures, 50 held-out arena
  tasks, 1 judge panel, and a deterministic autoresearch loop wired to a Rust
  CLI.
- Web arena, diagnostics, program-benchmarks, and Red Queen modes are not yet
  implemented (see the plan's roadmap).

## Layout

```
bench-arena/
├── BENCH_ARENA_PLAN.md          # the design doc — read this first
├── ORCHESTRATION_PLAN.md        # how subagents were spawned to scaffold this
├── README.md                    # this file
├── AGENTS.md                    # guide for future agents
├── Cargo.toml                   # workspace root
├── rust-toolchain.toml
├── .cargo/config.toml           # host-specific linker workaround (see AGENTS.md)
├── crates/
│   ├── bench-arena/             # CLI binary (`bench-arena` subcommands)
│   ├── bench-schema/            # JSON Schemas + validator (embedded at compile time)
│   ├── bench-scoring/           # RawMetrics + Dirichlet + Bradley-Terry
│   ├── bench-improver/          # Auto-research loop (prompt + scaffold optimizers)
│   └── bench-judge/             # LLM judge ensemble + style normalization
├── schemas/                     # JSON Schemas 2020-12 (source of truth)
├── fixtures/
│   ├── benchmarks/              # 5 coding benchmark fixtures
│   ├── arena-tasks/             # 50 held-out real-world coding tasks
│   └── judge-panels.json        # ≥3-judge ensemble + calibration set
├── prompts/
│   ├── designer/                # benchmark-generation prompt templates
│   ├── judge/                   # pairwise-judge + ensemble protocol
│   └── improver/                # prompt/scaffold optimizer loop
├── docs/
│   ├── data-model.md
│   ├── scoring.md
│   ├── reproducibility.md
│   └── domain-coding.md
└── scripts/
    └── validate_fixtures.py     # cross-ref-aware Python validator
```

## Build, test, run

```bash
cargo build                 # compile the workspace
cargo test                  # run every crate's unit tests
cargo run --bin bench-arena -- --help
```

Subcommands:

```bash
bench-arena doctor                              # cheap structural check
bench-arena validate                            # validate every JSON file
bench-arena schemas                             # list known JSON Schemas
bench-arena leaderboard --markdown              # MVP leaderboard
bench-arena improve <benchmark.json>            # run autoresearch loop
```

Run `cargo run --bin bench-arena -- <subcommand> --help` for full flags.

## Environment quirk: `.cargo/config.toml`

`crates/bench-schema/Cargo.toml`'s `jsonschema` 0.17 + transitive
`icu_normalizer` build scripts need a glibc that exposes `libgcc_s.so.1` at the
right dynamic-loader path. On some hosts (the one this project was scaffolded
on, with both a Guix gcc and a system glibc 2.33) the build script's embedded
interpreter can't resolve `libgcc_s`. The `.cargo/config.toml` at the workspace
root forces `-Clink-arg=-Wl,--dynamic-linker=/lib64/ld-linux-x86-64.so.2` so
`build-script-build` binaries link against the system loader. This is harmless
on hosts where the loader is already correct. See `.cargo/config.toml` for the
comment.

## License

MIT OR Apache-2.0
