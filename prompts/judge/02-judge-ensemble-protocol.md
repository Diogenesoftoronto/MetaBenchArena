# Judge Ensemble Protocol

## Purpose

Define how multiple judge models, prompt variants, and position assignments
combine into a single, bias-resistant vote per arena item. This protocol is
the operational contract for invoking `01-pairwise-coding.md`.

## 1. Judge Models (≥3)

Every arena item is judged by an ensemble of **at least three** judge models.
The ensemble must satisfy:

- **Cross-family**: at least two distinct model families must be represented.
  No single vendor may hold a majority of seats.
- **Cross-vendor**: at least two distinct vendors must be represented.
- **No designer kinship**: a model from the family that *designed* the
  candidate systems or the benchmark itself may participate, but its votes
  are down-weighted (see §6) and never used as the sole tiebreaker.
- **Self-disclosure respected**: when a judge returns
  `family_conflict: true` per `01-pairwise-coding.md`, its slot is refilled
  by the next eligible judge on the standby roster.

A minimal viable ensemble:

| Seat | Family      | Vendor  | Role                          |
|------|-------------|---------|-------------------------------|
| J1   | Family A    | Vendor 1| Primary judge                 |
| J2   | Family B    | Vendor 2| Primary judge                 |
| J3   | Family C    | Vendor 3| Primary judge                 |
| J4   | Family D    | Vendor 4| Standby (replaces conflicts)  |

## 2. Prompt-Variant Rotation (≥2 variants)

Two (or more) prompt variants are maintained. Each variant rewrites the
anti-bias instructions and rubric anchors in a different surface form while
preserving the JSON schema and self-disclosure rule. Examples:

- **Variant V1 — direct**: short imperative bullets, no metaphors.
- **Variant V2 — scenario-framed**: judges are told they are grading
  student submissions for a coding exam; the underlying schema is
  identical.

Rotation rule: for each `(item, judge)` pair, the orchestrator picks a
variant via round-robin keyed by `(item_id, judge_id, run_id)`. Every
prompt variant must be exercised against every judge at least once per
arena run, so that any one prompt's quirks are not confounded with any one
judge.

## 3. Per-Item Position-Randomization Schedule Seed

Position assignment must be **deterministic and reproducible** while still
random-looking across judges and items.

For each arena item `i` and judge `j`:

```
seed_ij = SHA256(item_id_i || judge_id_j || arena_run_id)
position_ij = "A_first" if seed_ij[0] bit is 0 else "B_first"
label_ij   = swap(LABEL_A, LABEL_B) if position_ij == "B_first"
```

Constraints:

- The seed is logged alongside the vote so any later analysis can replay
  the exact positions used.
- `LABEL_A` and `LABEL_B` are fixed per item for a given run; only their
  visual order is rotated. This prevents position bias without
  reintroducing identity leaks.
- Across all judges for a single item, the position distribution must be
  balanced (within ±1) — verified post-hoc by the disagreement logger.

## 4. Disagreement Logging Format

Every ensemble invocation writes one record per `(judge, variant, position)`
tuple to a JSONL disagreement log. Schema (one line per vote):

```
{
  "run_id":        "<uuid>",
  "item_id":       "<string>",
  "judge_id":      "J1",
  "judge_family":  "<family tag>",
  "judge_vendor":  "<vendor tag>",
  "prompt_variant": "V1",
  "position":      "A_first",
  "label_first":   "system-x42",
  "label_second":  "system-q17",
  "vote": {
    "winner":              "system-x42" | "system-q17" | "tie" | null,
    "correctness":         <int 1..5 | null>,
    "tests_pass":          "yes|no|partial|unknown",
    "code_quality":        <int 1..5 | null>,
    "regression_risk":     "low|medium|high",
    "family_conflict":     true | false,
    "skipped":             true | false
  },
  "seed":          "<hex of seed_ij>",
  "ts":            "<ISO-8601>",
  "model_version": "<judge model identifier>",
  "raw_response":  "<verbatim judge JSON>"
}
```

After all votes for an item are collected, the orchestrator computes:

- `agreement`: fraction of non-skipped judges agreeing on `winner`.
- `disagreement_kind`: `winner_split` | `rubric_split` | `family_conflict`
  | `none`.
- `judge_bias_signals`:
  - `position_bias`: skew of winners toward the first-presented label.
  - `style_bias`: correlation of winners with output length or formatting
    density.
  - `family_bias`: any family winning > 2× its seat share.

Items with `agreement < 0.6` or any flagged bias signal are escalated to
human calibration (§5) and are not used for leaderboard scoring until
reviewed.

## 5. Human-Calibration Procedure

Human calibration keeps the ensemble honest. It runs on a fixed cadence and
on demand when bias signals fire.

### 5.1 Calibration Set

- A held-out set of **at least 50 arena items** is reserved for human
  review, distinct from leaderboard items.
- Each item is independently voted on by **two human reviewers** blind to
  judge-model identity.
- Disagreements between the two human reviewers are resolved by a third
  expert reviewer (the "tiebreaker").
- A subset of items has a **gold-standard** answer authored by a domain
  expert before the arena run; these are used to measure human reviewer
  reliability (Krippendorff's α ≥ 0.7 required).

### 5.2 Judge-vs-Human Alignment

For each calibration item:

1. Compute the ensemble's majority winner and the human gold winner.
2. Compute per-judger agreement with human gold (Cohen's κ).
3. Flag any judge whose κ drops below 0.5 across a rolling window of 20
   calibration items — that judge is suspended and replaced on the roster.
4. Recompute the calibration items with prompt variants swapped; if a
   judge's κ changes by > 0.2 across variants, the prompt-variant roster is
   rebalanced to compensate.

### 5.3 Bias Audit

Every calibration cycle also audits:

- Position bias: across calibration items, do judges prefer the first-
  presented label more often than humans do? A delta > 10 percentage
  points triggers a position-randomization review.
- Family bias: across calibration items, do judges favor outputs from
  their own family more than humans do? Any positive delta disqualifies
  that judge from solo tiebreaking for the next cycle.
- Style bias: correlation of judge wins with output length is computed on
  calibration items and must be within the 95% CI of the human baseline.

### 5.4 Cadence

- **Per run**: full calibration set is run before the leaderboard is
  published.
- **Per week**: rolling 20-item spot check against active roster.
- **On demand**: triggered automatically when disagreement logging (§4)
  flags a bias signal on any production item.

## 6. Aggregation Rule

For a non-conflicted, non-escalated item:

1. Drop any `family_conflict: true` or `skipped: true` votes.
2. Majority `winner` across remaining judges. `tie` counts as a half-vote
   for each side; tied majority resolves to `tie`.
3. Designer-kinship judges contribute 0.5× weight in the final tally.
4. Rubric scalars (`correctness`, `code_quality`) are reported as the
   trimmed mean across non-skipped judges; `regression_risk` is the
   median.

Escalated items (§4) are withheld from leaderboard scoring until cleared by
human calibration.
