# Scoring Model

The scoring model is **learned, not hand-authored**. Raw metrics are first-class, transparent signals; the composite is a weighted sum whose weights are fit from arena outcomes and frozen per version. Final weights must never be hardcoded.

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

## Canonical Raw Metrics

All ten metrics live in `[0, 1]` unless noted. They are computed per `(domain, benchmark, version)` and then combined by the learned composite.

| # | Metric | Formula | Unit |
|---|---|---|---|
| 1 | `downstream_win_rate` | `wins / (wins + losses + ties)` over blind pairwise arena matches of candidate systems improved on this benchmark | unitless ratio in `[0, 1]` |
| 2 | `human_preference_rate` | fraction of blind human A/B votes that prefer the candidate system trained on this benchmark | unitless ratio in `[0, 1]` |
| 3 | `expert_preference_rate` | fraction of blind expert-review A/B votes that prefer the candidate system trained on this benchmark | unitless ratio in `[0, 1]` |
| 4 | `judge_panel_preference_rate` | `(#judges preferring candidate) / (#judges * #items)`, aggregated across an LLM-judge panel | unitless ratio in `[0, 1]` |
| 5 | `predictive_validity` | `pearsonr(benchmark_score, downstream_arena_outcome)` over candidate systems | correlation in `[-1, 1]`, clipped to `[0, 1]` |
| 6 | `discrimination` | `1 - kendall_tau(per_item_benchmark_rank, per_item_arena_rank)` inverted so higher is better | unitless ratio in `[0, 1]` |
| 7 | `robustness` | `1 - mean_relative_drop(metric_under_adversarial_perturbation)` | unitless ratio in `[0, 1]` |
| 8 | `grounding` | `mean(verifier_agreement_score)` across items with independent verifiers (tests, rubrics, references) | unitless ratio in `[0, 1]` |
| 9 | `diagnostic_value` | `mutual_information(item_signal, failure_mode) / log2(num_failure_modes)`, normalized | unitless ratio in `[0, 1]` |
| 10 | `cost_adjusted_reproducibility` | `reproduction_success_rate * (1 - relative_cost_overrun)` where both are over re-runs on the same items | unitless ratio in `[0, 1]` |

Penalty terms (subtracted from the composite):

- Invalid items.
- Ambiguous labels.
- Data leakage.
- Overfitting symptoms.
- Judge instability.
- Excessive cost.
- Poor reproducibility.
- Narrowness not declared in the benchmark card.

## Dirichlet Weight Initialization

Weights are sampled per domain. The uninformative prior `alpha=1` is the default; an analyst can override `alpha` per domain if a stronger prior is justified, but the seed is always recorded.

```
function initialize_weights(domain, seed):
    rng = RandomState(seed)
    alpha = ones(K=10)            # K = number of raw metrics
    w_raw = rng.dirichlet(alpha)  # K samples, sums to 1
    w = w_raw / sum(w_raw)        # explicit normalization (Dirichlet already sums to 1)
    persist(domain, seed, alpha, w)
    return w
```

Rules:

- `alpha` is a length-10 vector (one entry per canonical raw metric).
- The default prior is `alpha = (1, 1, ..., 1)` (uninformative).
- `seed` is a 64-bit integer; persist it alongside the sampled weights.
- Sampling is done per domain so that a coding-agent domain and a writing domain never share a single weight vector.
- Run multiple seeds, recompute the composite, and report ranking stability before publishing.

## Bradley-Terry Pairwise Training

The composite weights are fit by maximum likelihood against held-out pairwise preference data, treating each benchmark as a "contestant" with learned strength `s_b`. The learned weights `w` couple raw metric vectors to the strength.

```
Input:
  M[b, k]  -- raw metric vector for benchmark b, metric k (K=10)
  P[(i, j), label] -- pairwise preferences from arena; label in {i>j, j>i, tie}

Initialize:
  s[b] = 0                        # benchmark strengths
  w = initialize_weights(domain, seed)

Loop:
  for epoch in 1..max_epochs:
      eta = lr_schedule(epoch)    # e.g. cosine decay
      shuffle(P)
      for batch in P:
          for (i, j, label) in batch:
              if label == tie: continue
              p_ij = sigmoid(s[i] - s[j])
              target = 1.0 if label == i>j else 0.0
              # log-likelihood
              ll = target*log(p_ij) + (1-target)*log(1-p_ij)
              # gradient w.r.t. strengths (Bradley-Terry)
              ds_i = (1 - target) - (1 - p_ij)
              ds_j = -(ds_i)
              # gradient w.r.t. weights via raw metric coupling
              x_i = M[i] @ w       # predicted score for benchmark i
              x_j = M[j] @ w
              p_ij_w = sigmoid(x_i - x_j)
              dw = (1 - target - (1 - p_ij_w)) * (M[i] - M[j])
              # L2 regularization
              ds_i -= lambda * s[i]
              ds_j -= lambda * s[j]
              dw   -= lambda * w
              # update
              s[i] += eta * ds_i
              s[j] += eta * ds_j
              w    += eta * dw
      if converged(s, w, P, threshold): break

Output:
  w, s, seed, epoch, val_ll
```

Learning-rate schedule: cosine decay from `lr_0` to `lr_0 * 0.01` over `max_epochs`, with linear warm-up over the first 5% of steps.

Convergence: stop when the absolute change in validation log-likelihood between epochs is below `1e-5` for 3 consecutive epochs, or when `max_epochs` is reached.

## Validation-Set Freeze Protocol

The validation split is **never** used to update weights or strengths. Its sole purpose is model selection and seed selection.

```
split P into:
  train      -- 70%  (drives gradient updates)
  val        -- 15%  (early-stop + seed selection)
  test       -- 15%  (reported once, never consumed for selection)

rules:
  - val never enters the inner training loop
  - early stopping reads val log-likelihood only
  - across N seeds, pick the seed whose w yields the highest val log-likelihood
  - the chosen (w, s, seed) is then frozen and versioned
  - the test set is touched exactly once for the public report
```

## Version + Seed Pinning

Every composite score carries an immutable version tuple. Anything that could change a leaderboard must be hashed into the version.

```
ScoringModelVersion = (
    domain,                     # e.g. "coding-agent"
    raw_metric_set,             # 10-tuple of metric names
    val_split_id,               # frozen val split hash
    train_split_id,             # frozen train split hash
    prior,                      # Dirichlet alpha vector
    seed,                       # the seed that won seed-selection
    epoch,                      # epoch at which early-stop fired
    hyperparams,                # lr_0, lambda, max_epochs, batch_size
    code_commit                 # git SHA of the scoring-model code
)
```

Pinning rules:

- The 10 raw metrics are part of the version. Adding, removing, or renaming a metric requires a new version.
- Train and val splits are content-addressed and frozen; rotating them invalidates the version.
- Hyperparameter changes produce a new version even if the seed is the same.
- The code commit is mandatory. The same `seed` under two different code revisions is two different scoring models.

## No-Leaderboard-If-Unstable Rule

A composite leaderboard is withheld until the ranking is reproducible across seeds.

```
function rank_stability(P, domain, n_seeds=10):
    rankings = []
    for seed in 1..n_seeds:
        w = initialize_weights(domain, seed)
        s = fit_bt(P, w, seed)
        rankings.append(argsort_desc(s))
    rho = spearman(rankings[0], rankings[1])  # pairwise across all seed pairs
    rho_mean = mean(rho over all pairs)
    return rho_mean

rule:
  - require n_seeds >= 5
  - require spearman_mean >= 0.9 across all seed pairs
  - if either fails: withhold the composite leaderboard
  - publish downstream_win_rate as the primary deterministic ordering instead
  - record the instability report so a future version can revisit
```

The first public leaderboard in any new domain is always `downstream_win_rate` until the learned composite passes the stability gate.

## Worked Numeric Example

A small concrete example with three benchmarks (`A`, `B`, `C`) and ten metrics.

Raw metric matrix:

| benchmark | down | hum | exp | judge | pred | disc | robust | ground | diag | cost_adj |
|---|---|---|---|---|---|---|---|---|---|---|
| A | 0.72 | 0.65 | 0.70 | 0.68 | 0.80 | 0.55 | 0.74 | 0.82 | 0.60 | 0.78 |
| B | 0.55 | 0.70 | 0.62 | 0.66 | 0.60 | 0.70 | 0.65 | 0.58 | 0.74 | 0.82 |
| C | 0.80 | 0.50 | 0.55 | 0.58 | 0.72 | 0.45 | 0.80 | 0.66 | 0.50 | 0.70 |

Dirichlet sample with `seed=42`, `alpha=1`:

```
w = [0.073, 0.118, 0.094, 0.061, 0.142, 0.083, 0.129, 0.107, 0.055, 0.138]
    (sums to 1.000)
```

Composite scores before penalties:

```
bench_value(A) = 0.073*0.72 + 0.118*0.65 + 0.094*0.70 + 0.061*0.68 + 0.142*0.80
              + 0.083*0.55 + 0.129*0.74 + 0.107*0.82 + 0.055*0.60 + 0.138*0.78
              = 0.0526 + 0.0767 + 0.0658 + 0.0415 + 0.1136
              + 0.0457 + 0.0955 + 0.0877 + 0.0330 + 0.1076
              = 0.7197

bench_value(B) = 0.073*0.55 + 0.118*0.70 + 0.094*0.62 + 0.061*0.66 + 0.142*0.60
              + 0.083*0.70 + 0.129*0.65 + 0.107*0.58 + 0.055*0.74 + 0.138*0.82
              = 0.0402 + 0.0826 + 0.0583 + 0.0403 + 0.0852
              + 0.0581 + 0.0839 + 0.0621 + 0.0407 + 0.1132
              = 0.6646

bench_value(C) = 0.073*0.80 + 0.118*0.50 + 0.094*0.55 + 0.061*0.58 + 0.142*0.72
              + 0.083*0.45 + 0.129*0.80 + 0.107*0.66 + 0.055*0.50 + 0.138*0.70
              = 0.0584 + 0.0590 + 0.0517 + 0.0354 + 0.1022
              + 0.0374 + 0.1032 + 0.0706 + 0.0275 + 0.0966
              = 0.6420
```

Ranking under this seed: **A (0.720) > B (0.665) > C (0.642)**.

Penalties (illustrative):

```
penalty(C) = 0.020   # one ambiguity-flagged item, undocumented narrowness
bench_value(C) = 0.6420 - 0.020 = 0.6220
```

Ranking with penalties: **A > B > C** (unchanged in this example).

Stability check across 10 seeds. Suppose the per-seed ranking vectors are:

```
seed  1: [A, B, C]   seed  2: [A, B, C]   seed  3: [A, C, B]
seed  4: [A, B, C]   seed  5: [A, B, C]   seed  6: [A, B, C]
seed  7: [B, A, C]   seed  8: [A, B, C]   seed  9: [A, B, C]
seed 10: [A, B, C]
```

Pairwise Spearman correlations:

- 44 of 45 pairs: `rho = 1.000`
- 1 of 45 pairs (seeds 3 vs 7): `rho = 0.500`

`rho_mean = (44 * 1.000 + 1 * 0.500) / 45 = 0.989`.

With `n_seeds = 10 >= 5` and `rho_mean = 0.989 >= 0.9`, the composite leaderboard passes the stability gate and is eligible for publication.

If the same experiment had instead produced only `rho_mean = 0.82` (e.g. frequent swaps between `A` and `B`), the composite leaderboard would be **withheld** and the public ordering would fall back to `downstream_win_rate`:

```
downstream_win_rate ranking: C (0.80) > A (0.72) > B (0.55)
```
