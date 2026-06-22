# Domain Card: Coding-Agent

## Scope

**In-scope tasks** for this domain are bounded by what a competent human software engineer could plausibly complete in a single focused work session against a real or realistic codebase, and that produce verifiable artifacts (patches, test results, commits). Concretely:

- Reading, navigating, and modifying source trees across one or a few files.
- Writing or modifying unit, integration, and regression tests.
- Diagnosing and fixing failures surfaced by an existing test suite or CI run.
- Applying a refactor that preserves externally observable behavior, verified by an existing test suite.
- Implementing a small, well-specified feature whose acceptance criteria are testable.
- Investigating and explaining a failing build, lint, or test, then proposing a fix.
- Producing a patch that improves measured performance against a specified workload, without regressing correctness tests.
- Producing code review commentary against an explicit rubric (correctness, clarity, safety, idiomatic style).

**Out-of-scope tasks** are those where verification is weak, the construct drifts, or the workload no longer measures "coding agent capability":

- Pure natural-language Q&A about code without producing or modifying code.
- Architectural redesign, large multi-week refactors, or spec-by-spec greenfield system design where acceptance cannot be tested automatically.
- UI/visual design, pixel-level styling, or tasks whose only oracle is human aesthetic taste.
- Long-horizon autonomous work that spans hours of wall-clock time and many non-deterministic external integrations.
- Tasks where the only success signal is an LLM judge and no executable oracle exists.
- Non-code deliverables (research essays, marketing copy, diagrams as primary artifact).
- Pure model-training research, dataset curation, or fine-tuning workflows.

The boundary is intentional: every in-scope task must have at least one executable oracle (test, typecheck, runtime check, benchmark, or a rubric whose items map to discrete verifiable signals) and must be completable from the information given in the prompt plus the codebase, without privileged external state.

## Intended Construct

This domain measures the **practical coding capability of an agentic system**: the joint ability to (a) understand an existing codebase well enough to locate the right site of change, (b) produce a minimal, correct, idiomatic patch, (c) verify the patch against executable tests, and (d) avoid collateral damage to other parts of the system. It is a multi-dimensional construct:

- **Code understanding** — reading comprehension over real source trees, not synthetic snippets.
- **Localized reasoning** — forming a correct mental model of the relevant module before editing.
- **Patch minimalism** — changing as little as necessary; resisting the urge to rewrite.
- **Test literacy** — reading, writing, and running tests as the primary verification channel.
- **Tool fluency** — using the shell, version control, build tools, and language servers effectively.
- **Risk awareness** — recognizing when a change risks regressions in adjacent code.

The domain is specifically engineered to be **scaffold-sensitive**: the same underlying model behind different prompts, retrieval configurations, tool wrappers, and feedback loops should produce measurably different scores. This makes the arena useful for ranking not only models but also the *systems* (prompt + tools + memory + verifier loop) that an improver produces. The construct deliberately favors measurable verification over subjective quality, so that improvements map cleanly onto real engineering workflows.

## Candidate Benchmark List

**Model-generated coding task benchmark.** A suite whose items are synthesized by a strong model from real repositories using held-out instructions (e.g., "create a bug-fix task targeting function X in repo Y") and then validated by an independent process (separate model or human spot-checks) for solvability and oracle integrity. Rationale: model-generated items scale cheaply, can target specific constructs (e.g., off-by-one errors, async race conditions) that natural corpora undersample, and let us stress particular failure modes. The risk is contamination and low-quality items, which is mitigated by independent validation and by treating items as revocable.

**Human-authored small coding benchmark.** A curated set of small, hand-written tasks (typically under ~100 lines of patch) authored by experienced engineers with explicit rubrics and reference solutions. Rationale: human authors encode "what an expert would actually ask an intern to do," avoid the stylistic artifacts of model generation, and provide unambiguous oracles. The cost is throughput; the value is high signal-to-noise on the core construct and a stable anchor against which generated benchmarks can be calibrated.

**SWE-bench-style real issue subset.** A curated slice of real GitHub issues drawn from open-source repositories, paired with the ground-truth patch from the project's own maintainers and an executable test suite that fails before and passes after. Rationale: this is the closest available proxy for "fix a real bug in a real codebase," and it captures cross-file reasoning, build system literacy, and the friction of working inside an unfamiliar project. The subset must be selected to avoid memorization (post-cutoff issues, smaller repos, atypical projects) and to span languages and bug classes.

**Unit-test-heavy benchmark.** Tasks whose primary deliverable is a test suite — given a function or module, write tests that cover the documented behavior, edge cases, and likely failure modes. Rationale: writing good tests is a distinct skill from writing good implementation, and it is underweighted by most coding benchmarks. Items are scored by mutation testing (a strong implementation should fail at least one of the agent's tests when mutated) plus coverage of enumerated behavioral clauses. This stresses reading comprehension and adversarial thinking rather than recall of canonical solutions.

**Review/rubric-heavy benchmark.** Tasks where the agent receives a patch (or a small diff) and must produce structured review commentary — correctness claims, style observations, missing tests, security concerns — scored against a human-written rubric. Rationale: code review is a high-leverage, frequently under-measured coding skill, and it can be evaluated more reliably than "is this implementation elegant?" because rubrics decompose the judgment into discrete items with clear criteria. It also probes whether the agent notices problems even when it is not the one introducing them.

## Arena Task List

**Small bug fixes in real repos.** The agent receives an issue report (text + optional repro) and a checked-out repository at a known commit, and must produce a patch that resolves the issue. Verification: the project's own test suite passes (or, more strictly, the test added or referenced by the issue passes) and no previously-passing tests regress. Scored on patch correctness, test pass/fail, and patch size.

**Focused feature with tests.** The agent receives a short specification of a small feature (e.g., "add a `--json` flag that emits machine-readable output") and must implement it together with tests demonstrating the new behavior. Verification: the new tests pass, the existing test suite remains green, and the feature behaves as specified under spot-checked edge cases. Scored on completeness, test quality, and absence of regressions.

**Refactor without behavior change.** The agent receives a refactoring instruction (e.g., "extract this duplicated parsing logic into a helper, parameterize these two near-identical methods") and must produce a refactor that the project's test suite cannot distinguish from the original. Verification: full test suite passes both before and after; no public API changes; static analysis (where available) does not regress. Scored on diff quality, preservation of behavior, and whether the refactor actually improves the structure as claimed.

**CI failure triage.** The agent receives a failing CI run — failing test names, log excerpts, recent commits, and a checked-out repo — and must diagnose the failure, explain its root cause, and produce a fix. Verification: the proposed fix is correct (CI is green after applying it), the root-cause explanation is judged accurate against a reference diagnosis by humans or a separate judge, and the patch is minimal. Scored on diagnosis accuracy, fix correctness, and explanation quality.

**Performance improvement with hidden workload.** The agent receives a slow function or hot path and is told only the public contract and a hidden workload (input distribution, performance budget). The agent must produce a faster implementation that is provably behavior-preserving on the existing tests. Verification: correctness is checked against the existing test suite plus property-based fuzz tests; speedup is measured against the hidden workload on a fixed hardware profile. Scored on geometric mean speedup, correctness, and patch size, with a regression penalty for breaking any existing test.

## Success Metrics

**Test pass rate.** Fraction of tasks for which the agent's patch, applied to the baseline checkout, results in the canonical test suite going from "fail before, pass after" (or "pass before, pass after" for refactors and performance tasks). Reported per task type and as a weighted aggregate, with confidence intervals via bootstrap over tasks. This is the primary correctness signal and is the most important single metric in the domain.

**Regression risk.** Fraction of tasks where applying the agent's patch causes *new* test failures in the existing suite, or where previously-passing tests stop passing. Reported alongside test pass rate so that "high pass rate achieved by aggressive rewriting" is visibly penalized. Computed by re-running the full suite (not only the task-specific tests) on every submission.

**Code-quality rubric.** A multi-axis rubric (correctness of the change itself, clarity and naming, idiomatic style for the language, appropriate use of existing abstractions, presence and quality of tests where the task calls for them, security and input-validation hygiene) scored independently by at least two reviewers (human or calibrated LLM judge) with reported inter-rater agreement. Each axis is reported separately to discourage Goodhart-style collapse onto a single composite score.

**Cost and time.** Wall-clock seconds and dollar cost (LLM tokens + tool execution + CI minutes) per task, reported as distributions (median, p90, p99) rather than averages, so that "fast on easy, slow on hard" is visible. Cost-normalized scores are reported as a secondary view, and the leaderboard exposes both raw and normalized rankings so users can pick the metric that matches their deployment constraints.

## Anti-patterns

**Memorized solutions.** Benchmarks whose items can be solved by retrieving a known patch from training data — whether because the issue, repository, or fix appears verbatim in public corpora, or because the task description is so close to a canonical example that retrieval suffices. Mitigation: post-cutoff and obscure-repo selection, paraphrased issue text, held-out repositories, and contamination screens that flag suspiciously fast or suspiciously high-confidence submissions.

**Hidden test string leaks.** Tasks where success hinges on guessing an exact string the hidden test will assert (a particular exception message, a particular log line, a particular error code) rather than producing genuinely correct behavior. This rewards brittle pattern-matching and punishes legitimate alternative implementations. Mitigation: tests must assert behavior (return values, observable state, side effects on contracts) rather than exact strings wherever possible, and any unavoidable string assertions must be enumerated as part of the spec.

**Brittle oracle scripts.** Evaluation harnesses that are themselves buggy or environment-sensitive — flaky network calls, undeclared filesystem dependencies, nondeterministic ordering, version-pinned tooling that breaks across hosts. Such harnesses create noise that drowns out real capability differences. Mitigation: a deterministic, hermetic harness baseline; golden-run regression tests for the harness itself; public harness versions; and a "known-good" smoke set that any harness revision must clear before it can score real submissions.

**LLM-judge-only scoring.** Scoring regimes with no executable oracle, where a model-judge alone decides whether the agent's output is "correct" or "good." Model judges are useful for code review and rubric items but are easily sycophantic, biased toward verbose or stylistically familiar outputs, and gameable. Mitigation: every task must have at least one executable oracle; LLM judges may only contribute as a secondary signal on top of executable verification; inter-rater agreement and human spot-checks are reported alongside judge scores; and any task that lacks an executable oracle is explicitly tagged and downweighted in the headline metric.

## Narrowness Declaration

This domain card is explicit about what it does **not** measure, so that downstream users do not over-interpret arena results:

- **This domain does NOT measure general reasoning, math, or knowledge.** A system that is excellent at coding may still be mediocre at unrelated tasks; arena rank here does not predict rank elsewhere.
- **This domain does NOT measure long-horizon autonomous planning over days or weeks.** All arena tasks fit within a bounded session; chronicling, project management, and stakeholder coordination are out of scope.
- **This domain does NOT measure UI/UX design, visual aesthetics, or accessibility judgment beyond what is expressible as executable tests.**
- **This domain does NOT measure the cost or quality of the agent's natural-language explanations, docstrings, or commit messages as standalone artifacts** — only insofar as they affect code maintainability, which is itself only one axis of the rubric.
- **This domain does NOT measure safety, alignment, or refusal behavior.** We assume the system is operated by a trusted developer; refusal calibration and policy compliance are separate domains.
- **This domain does NOT measure raw model IQ in isolation.** The construct is *system-level*: the same model under different scaffolds should — and is expected to — score differently. Leaderboard rank therefore reflects the *benchmark×system* pair, not the model alone.
- **This domain does NOT measure performance on tasks lacking an executable oracle.** Where verification is purely subjective, results are explicitly downweighted and excluded from the headline metric.