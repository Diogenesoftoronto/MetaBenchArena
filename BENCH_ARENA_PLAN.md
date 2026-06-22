# Bench Arena Plan

Working name: **Bench Arena**.

The old name, `benchbench`, collides with IBM's BenchBench benchmark-agreement project and a separate 2026 BenchBench paper on automated benchmark generation. This project should keep the useful premise but position itself more broadly: an arena for ranking benchmarks by the downstream systems they produce.

## Thesis

Most benchmark leaderboards answer a narrow question:

> Which model, agent, or program scores highest on this benchmark?

Bench Arena answers a more important recursive-improvement question:

> Which benchmark produces the best real-world improvements when systems are optimized against it?

A benchmark is treated as a candidate training, selection, tuning, or research signal. If optimizing against a benchmark produces systems that users prefer, trust more, or find more useful on held-out real work, that benchmark is valuable. If it only produces benchmark-specific tricks, it is Goodharted and should rank lower.

## Name Direction

Recommended name: **Bench Arena**.

Why:

- Short and literal.
- Works for both AI-agent benchmarks and program/system benchmarks.
- Evokes Chatbot Arena / Code Arena without being limited to chat or code.
- Avoids the direct `BenchBench` collision.

Other viable names:

- Eval Arena
- Signal Arena
- Measure Arena
- Benchmark Arena
- EvalForge
- RedQueen Arena

Use **Bench Arena** in planning until a trademark/domain check suggests otherwise.

## Core Objects

### Benchmark

A benchmark is any structured evaluation signal that can guide system improvement.

Examples:

- LLM question set with verifiers.
- Agent task suite with hidden evaluators.
- Coding benchmark with tests.
- Software-performance workload.
- UI task suite.
- Security challenge suite.
- Research-agent task environment.
- Human preference rubric.

### Designer

The system that creates or edits a benchmark.

Examples:

- A frontier model prompted to design evals.
- A human benchmark author.
- A multi-agent benchmark-generation pipeline.
- A red-team process.
- A programmatic generator.

### Improver

The system that uses a benchmark to improve a target.

Examples:

- Prompt optimizer.
- Agent-scaffold optimizer.
- Auto-research loop.
- Fine-tuning pipeline.
- Program optimizer.
- Search/evolution loop.
- Human developer using benchmark diagnostics.

### AutoResearch Layer

The default improver for AI systems should be an **autoresearch layer**: a bounded loop that takes one benchmark as its research signal, proposes changes, tests them against that benchmark, keeps improvements, and emits a frozen candidate system for the arena.

The autoresearch layer can improve:

- Prompt templates.
- Agent instructions.
- Tool choices.
- Retrieval policies.
- Planning strategies.
- Test-generation policies.
- Code patches.
- Evaluation rubrics.

It must log every proposed change, accepted change, rejected change, benchmark score, cost, and final artifact. Bench Arena is not only scoring the final system; it is also auditing whether the benchmark created useful search pressure.

### Candidate System

The thing being improved.

Examples:

- Agent scaffold.
- Model prompt.
- Tool policy.
- Software package.
- Compiler flag set.
- Retrieval pipeline.
- UI agent.
- Research workflow.

### Arena Judge

The evaluator of the resulting candidate systems.

Examples:

- Human A/B user preference.
- Expert review.
- LLM-as-judge panel.
- Hidden execution tests.
- Real-world workload replay.
- Cost/latency/reliability measurements.

## Main Protocol

Bench Arena should run benchmark competitions as a causal loop:

1. **Set a target domain.**
   Example: software-engineering agents, research agents, long-context assistants, SQL agents, GPU-kernel generators, UI agents, or database systems.

2. **Collect benchmark candidates.**
   Designers submit benchmarks or models generate them from a domain card.

3. **Validate the benchmarks.**
   Filter invalid, ambiguous, leaked, trivial, impossible, or malformed items before using them as optimization pressure.

4. **Improve systems against each benchmark.**
   Each benchmark is given equal improvement budget. An improver uses the benchmark to tune prompts, tools, scaffolds, code, heuristics, or program implementations.

   Default loop:

   ```text
   benchmark seed -> autoresearch layer -> improved candidate system -> frozen arena entrant
   ```

5. **Freeze the resulting systems.**
   Each benchmark produces one or more candidate systems. These systems are now evaluated outside the benchmark that produced them.

6. **Run blind arena comparisons.**
   Humans or judge panels compare outputs, traces, artifacts, and task results from candidate systems on held-out real-world tasks.

7. **Rank benchmarks by downstream value.**
   The main score is not benchmark accuracy. It is the win rate or utility gain of systems improved using that benchmark.

8. **Publish diagnostics.**
   Show why a benchmark helped or failed: scaling fit, item discrimination, judge stability, coverage, failure modes, contamination risk, and cost.

## Product Modes

### Human Arena

Users compare two systems produced by different benchmarks.

Good for:

- General assistants.
- Coding agents.
- Writing agents.
- Research assistants.
- UI agents.
- Tool-using workflows.

Pairwise prompts:

- "Which result would you rather use?"
- "Which system better completed the task?"
- "Which result is more trustworthy?"
- "Which result required less cleanup?"
- "Which system produced the better evidence trail?"

### Expert Arena

Domain experts compare systems on specialized tasks.

Good for:

- Medicine.
- Law.
- Cybersecurity.
- Science.
- Finance.
- Infrastructure.

Expert review should use structured rubrics, confidence ratings, and optional free-text failure analysis.

### LLM Judge Arena

Multiple judge models score candidate systems using explicit rubrics.

Requirements:

- Use at least three judge models where possible.
- Randomize answer order.
- Include judge-prompt variants.
- Track position, verbosity, style, and self/family bias.
- Calibrate judge panels against human votes.
- Do not let a benchmark be judged only by the same model family that designed it.

### Program Arena

Benchmarks compete by improving programs or systems.

Examples:

- Different performance benchmarks guide optimization of the same library.
- Different test suites guide repair of the same buggy program.
- Different regression suites guide model-generated code improvements.
- Different workload traces guide database/cache/server tuning.

Primary outcomes:

- Hidden test pass rate.
- Real workload performance.
- Regression detection rate.
- Reliability under repeated runs.
- Cost and resource use.
- Maintainability or simplicity of resulting code.

### Red Queen Arena

Benchmarks and systems co-evolve.

Use when static benchmarks saturate. Designers generate new tasks to expose weaknesses in current systems. Improvers adapt. The arena keeps historical frozen tasks and frozen systems so the process does not drift into unmeasurable novelty.

## Benchmark Quality Metrics

### Primary Metric

**Downstream win rate**:

> How often do systems improved using this benchmark beat systems improved using other benchmarks on held-out arena tasks?

This is the central leaderboard metric.

### Secondary Metrics

**Construct validity**

Does the benchmark measure the capability it claims to measure?

Evidence:

- Expert review.
- Clear capability definition.
- Task-to-construct mapping.
- Negative controls.
- Failure-mode analysis.

**Predictive validity**

Does the benchmark predict real-world or held-out performance?

Evidence:

- Correlation with human arena votes.
- Correlation with expert outcomes.
- Correlation with established benchmarks.
- Out-of-distribution prediction across domains or model families.

**Scaling-law fit**

Do stronger systems improve in a plausible curve?

Useful checks:

- Smooth monotonic improvement across known model tiers.
- Non-saturated score distribution.
- No excessive random-chance plateau unless intentionally frontier-hard.
- No suspicious inversion where weak systems beat broadly stronger systems without an explainable niche reason.

**Discrimination**

Can the benchmark separate weak, medium, and strong systems?

Evidence:

- Item response theory.
- Item difficulty distribution.
- Item discrimination.
- Suite-level reliability.
- Low rate of all-pass/all-fail items.

**Robustness**

Are benchmark rankings stable?

Perturbations:

- Prompt wording.
- Answer order.
- Judge model.
- Random seed.
- Tool/runtime version.
- Hardware environment.
- Time budget.

**Grounding**

Does the benchmark resemble real usage?

Evidence:

- Real user tasks.
- Real codebases.
- Real logs/workloads.
- Expert-authored cases.
- Human task-time calibration.
- Economic or operational value.

**Coverage**

Does it include broad and niche slices?

Coverage axes:

- Capability.
- Domain.
- Difficulty.
- Modality.
- Language.
- Tool use.
- Time horizon.
- Failure risk.
- User type.

**Diagnostic value**

Does it explain how to improve?

Good diagnostic output:

- Capability-level scores.
- Failure clusters.
- Item-level traces.
- Suggested missing skills.
- Cost/latency/reliability breakdowns.
- Examples of successful and failed trajectories.

**Contamination resistance**

Can systems train on the answers or memorize benchmark artifacts?

Mitigations:

- Private held-out split.
- Live updates.
- Canary strings.
- Generated variants.
- Temporal separation.
- Search/leakage scans.
- Use of real tasks released after model cutoff where relevant.

**Cost effectiveness**

Can the benchmark be run often enough to guide improvement?

Track:

- Dollars per run.
- Wall-clock time.
- Tokens.
- Human review time.
- Hardware requirements.
- Flake rate.

## Scoring Model

Do not hardcode final metric weights.

Start with transparent raw metrics, then use a randomly initialized scoring model whose weights are learned from arena outcomes. The composite score should be treated as a model, not a hand-authored truth.

Canonical raw metrics:

- Downstream win rate.
- Human preference rate.
- Expert preference rate.
- LLM-judge panel preference rate.
- Predictive validity.
- Discrimination.
- Robustness.
- Grounding.
- Diagnostic value.
- Cost-adjusted reproducibility.

Learned composite form:

```text
bench_value =
  w_1 * downstream_win_rate
+ w_2 * human_preference_rate
+ w_3 * expert_preference_rate
+ w_4 * judge_panel_preference_rate
+ w_5 * predictive_validity
+ w_6 * discrimination
+ w_7 * robustness
+ w_8 * grounding
+ w_9 * diagnostic_value
+ w_10 * cost_adjusted_reproducibility
- learned_penalties
```

Initialization:

- Initialize weights randomly per domain, using a saved seed for reproducibility.
- Sample initial non-negative weights from a Dirichlet distribution or equivalent normalized random vector.
- Run multiple seeds and report ranking stability.
- Do not publish a composite leaderboard if benchmark rankings change wildly across seeds.

Training signal:

- Fit weights to predict held-out human/expert arena preferences.
- Use LLM-judge outcomes as auxiliary labels, not as the only target.
- Use pairwise ranking losses, Bradley-Terry/Elo-style models, or Bayesian preference models.
- Keep a frozen validation set for scoring-model selection.
- Version every scoring model.

The first public leaderboard can use downstream win rate as the primary deterministic ordering while the learned composite is still unstable.

Penalties:

- Invalid items.
- Ambiguous labels.
- Data leakage.
- Overfitting symptoms.
- Judge instability.
- Excessive cost.
- Poor reproducibility.
- Narrowness not declared in the benchmark card.

The score should be versioned per domain. A cybersecurity benchmark and a writing benchmark should not be collapsed into one universal score without clear normalization.

## Data Model

Minimum schema:

```text
Domain
Benchmark
BenchmarkVersion
BenchmarkItem
Designer
Improver
CandidateSystem
ArenaTask
Run
Response
Judgment
HumanVote
JudgeVote
Metric
Diagnostic
LeaderboardSnapshot
```

Important matrices:

- `designer x benchmark`
- `benchmark x item`
- `candidate_system x arena_task`
- `benchmark_used_for_improvement x resulting_system`
- `resulting_system x human_vote`
- `benchmark x downstream_win_rate`
- `item x answerer_model`
- `judge x decision`

## Initial MVP

Build the smallest version that proves the idea:

1. Pick one target domain: coding-agent prompts or research-assistant prompts.
2. Use 3-5 benchmark candidates.
3. Use one simple improver: prompt/scaffold optimizer with fixed budget.
4. Produce 3-5 candidate systems.
5. Run blind pairwise comparisons on 30-100 held-out tasks.
6. Collect human votes and LLM judge votes.
7. Publish benchmark cards and a leaderboard ranked by downstream win rate.

Avoid fine-tuning in MVP. Prompt/scaffold optimization is cheaper, faster, and easier to inspect.

## Suggested MVP Domain

Start with **coding-agent benchmark design**.

Why:

- Easy to verify with tests.
- Strong existing baselines.
- Real-world usefulness is obvious.
- Agents can improve prompts/tools/scaffolds without needing model weights.
- Human users can judge final patches and test results.

MVP benchmark candidates:

- Model-generated coding task benchmark.
- Human-authored small coding benchmark.
- SWE-bench-style real issue subset.
- Unit-test-heavy benchmark.
- Review/rubric-heavy benchmark.

MVP arena tasks:

- Small bug fixes in real repos.
- Add focused feature with tests.
- Refactor without behavior change.
- Explain and fix failing CI.
- Improve performance with hidden workload.

MVP outputs to compare:

- Patch correctness.
- Test pass/fail.
- Human preference.
- Code quality rubric.
- Time/cost.
- Regression risk.

## Site Plan

### Public Pages

**Home**

- Short explanation: "Rank benchmarks by the systems they create."
- Current top benchmarks.
- Active arena domains.

**Arena**

- Blind A/B comparisons.
- Human vote flow.
- Optional expert-review flow.
- Task context, outputs, traces, and artifacts.

**Survey**

- Structured questionnaires for users after they try a candidate system.
- Likert ratings for usefulness, trust, correctness, effort saved, and willingness to use again.
- Optional pairwise questions when the same user tried two systems.
- Separate human survey results from LLM-judge survey results.

**Leaderboard**

- Benchmarks ranked by downstream win rate.
- Filters by domain, cost, task type, judge type, and date.

**Benchmark Card**

- Description.
- Designer.
- Intended construct.
- Item examples.
- Coverage map.
- Validation report.
- Downstream systems produced.
- Arena win rate.
- Known weaknesses.
- Reproducibility instructions.

**System Card**

- Which benchmark improved it.
- Improver used.
- Budget.
- Arena performance.
- Failure modes.
- Cost and latency.

**Diagnostics**

- Scaling curve.
- Item difficulty/discrimination.
- Judge agreement.
- Human/judge correlation.
- Contamination risk.
- Robustness perturbation results.

### Internal/Admin Pages

- Benchmark submission review.
- Invalid item triage.
- Judge calibration.
- Human vote quality checks.
- Arena task creation.
- Experiment run monitor.

## Technical Architecture

### Backend

Core services:

- Benchmark registry.
- Experiment orchestrator.
- Improver runner.
- Arena task runner.
- Judgment collector.
- Metrics pipeline.
- Leaderboard generator.

Use durable job queues because runs may be long and expensive.

### Evaluation Runners

Runner types:

- LLM call runner.
- Agent environment runner.
- Code execution runner.
- Browser/computer-use runner.
- Program performance runner.
- Human review queue.

Every runner should write structured traces.

### Storage

Store:

- Benchmark definitions.
- Item metadata.
- Run configs.
- Raw prompts.
- Raw model outputs.
- Tool traces.
- Human votes.
- Judge decisions.
- Metrics snapshots.
- Artifacts.

The raw trace is part of the scientific value. Summaries are not enough.

### Reproducibility

Every leaderboard row should point to:

- Benchmark version.
- System version.
- Improver version.
- Arena task version.
- Judge version.
- Runtime environment.
- Random seed.
- Cost budget.
- Time budget.

## Research Backing

Useful prior work to cite and learn from:

- IBM BenchBench: benchmark agreement testing and benchmark-agreement robustness. https://arxiv.org/abs/2407.13696
- BenchBench automated benchmark generation: designer/answerer matrices and psychometric diagnostics. https://arxiv.org/abs/2603.20807
- BetterBench: benchmark best-practice lifecycle checklist. https://arxiv.org/abs/2411.12990
- Construct validity in LLM benchmarks. https://arxiv.org/abs/2511.04703
- Quantifying construct validity with structured capabilities. https://arxiv.org/abs/2602.15532
- HELM: holistic, multi-metric model evaluation. https://arxiv.org/abs/2211.09110
- LiveBench: contamination-resistant live benchmark updates. https://arxiv.org/abs/2406.19314
- Agentic Benchmark Checklist. https://arxiv.org/abs/2507.02825
- AgentBench. https://arxiv.org/abs/2308.03688
- SWE-bench. https://arxiv.org/abs/2310.06770
- GAIA. https://arxiv.org/abs/2311.12983
- OSWorld. https://arxiv.org/abs/2404.07972
- RE-Bench. https://arxiv.org/abs/2411.15114
- Measuring AI Ability to Complete Long Tasks. https://arxiv.org/abs/2503.14499
- HCAST. https://arxiv.org/abs/2503.17354
- SWE-Lancer. https://arxiv.org/abs/2502.12115
- Darwin Godel Machine. https://arxiv.org/abs/2505.22954
- POET. https://arxiv.org/abs/1901.01753
- Digital Red Queen. https://arxiv.org/abs/2601.03335
- LLM-as-judge with MT-Bench and Chatbot Arena. https://arxiv.org/abs/2306.05685
- G-Eval. https://arxiv.org/abs/2303.16634
- Scaling Laws for Neural Language Models. https://arxiv.org/abs/2001.08361
- Observational Scaling Laws. https://arxiv.org/abs/2405.10938

## Key Risks

### Goodharting the Arena

Risk: benchmark designers optimize for Bench Arena scoring quirks.

Mitigations:

- Hidden arena tasks.
- Rotating task sources.
- Human and judge split.
- Frozen historical systems.
- Periodic external audits.
- Domain-specific expert panels.

### Judge Bias

Risk: LLM judges prefer certain styles, lengths, model families, or answer positions.

Mitigations:

- Judge ensembles.
- Position randomization.
- Style normalization.
- Human calibration.
- Judge prompt perturbation.
- Report judge disagreement.

### Improvement Budget Confounds

Risk: a benchmark appears better because the improver used more compute or stronger tooling.

Mitigations:

- Fixed budgets.
- Logged budgets.
- Multiple improvers.
- Cost-adjusted scores.
- Paired experiments.

### Benchmark Narrowness

Risk: niche benchmarks get punished by broad metrics, or broad benchmarks hide important niche failures.

Mitigations:

- Declare intended scope.
- Score within domain.
- Publish coverage map.
- Separate broad and niche leaderboards.

### Human Vote Quality

Risk: arena votes are noisy or gamed.

Mitigations:

- Blind pairwise comparisons.
- Rater reliability checks.
- Gold-standard review items.
- Expert-only tracks.
- Vote weighting by consistency.

## Roadmap

### Phase 0: Project Definition

- Pick final name.
- Define benchmark-card schema.
- Define arena-task schema.
- Select MVP domain.
- Decide initial human-vs-LLM judging mix.

### Phase 1: Offline Prototype

- Create 3-5 benchmark candidates.
- Create one improver.
- Run fixed-budget improvements.
- Evaluate on held-out tasks.
- Generate a static leaderboard report.

### Phase 2: Web Arena MVP

- Build blind A/B voting UI.
- Add benchmark cards.
- Add leaderboard.
- Store votes and judgments.
- Add basic fraud/noise checks.

### Phase 3: Diagnostics

- Add item-level quality reports.
- Add scaling-law checks.
- Add judge agreement dashboards.
- Add benchmark agreement testing.
- Add contamination and saturation reports.

### Phase 4: Program Benchmarks

- Add program/system benchmark track.
- Support workload replay.
- Support performance statistics.
- Support hidden regression tests.
- Rank benchmarks by real program improvements.

### Phase 5: Red Queen Mode

- Add benchmark generation rounds.
- Add historical frozen baselines.
- Add adaptive task generation.
- Add co-evolution visualizations.

## Near-Term Decisions

1. Finalize name: `Bench Arena` unless there is a reason to prefer `Eval Arena`.
2. Pick the MVP domain.
3. Decide whether first improver optimizes prompts, agent scaffold, or code.
4. Decide whether human votes are required for launch or whether LLM judge arena can bootstrap.
5. Choose whether this repo starts as a research spec, web app, or experiment runner.

## One-Sentence Pitch

Bench Arena ranks benchmarks by asking whether systems improved against them actually win on held-out real-world tasks.
