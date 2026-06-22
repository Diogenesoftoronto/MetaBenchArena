use std::collections::BTreeMap;

use anyhow::Result;
use bench_scoring::{RawMetrics, dirichlet_init};
use rand::SeedableRng;
use serde::Serialize;

/// Render a deterministic leaderboard for the supplied
/// (benchmark_id, raw metrics) pairs.
///
/// The MVP leaderboard uses **downstream win rate** as the primary sort key
/// (per `BENCH_ARENA_PLAN.md` §Initial MVP). Composite scoring is disabled by
/// default because the learned weights are not stable across seeds yet.
pub fn render(
    name: &str,
    entries: &[(String, RawMetrics)],
    seed: u64,
    use_composite: bool,
) -> Result<Leaderboard> {
    let mut sorted = entries.to_vec();
    sorted.sort_by(|a, b| {
        b.1.downstream_win_rate
            .partial_cmp(&a.1.downstream_win_rate)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });

    let mut composite = BTreeMap::new();
    if use_composite {
        let mut rng = rand::rngs::SmallRng::seed_from_u64(seed);
        let weights = dirichlet_init(1.0, seed);
        for (name, m) in &sorted {
            let arr = m.to_array();
            let score: f64 = arr.iter().zip(weights.iter()).map(|(a, w)| a * w).sum();
            composite.insert(name.clone(), score);
        }
        let _ = rng; // intentionally unused after dirichlet_init
    }

    Ok(Leaderboard {
        title: name.to_string(),
        seed,
        use_composite,
        entries: sorted
            .iter()
            .map(|(n, m)| LeaderboardEntry {
                benchmark: n.clone(),
                rank: 0,
                downstream_win_rate: m.downstream_win_rate,
                composite: composite.get(n).copied(),
                components: m.clone(),
            })
            .collect(),
    })
}

#[derive(Debug, Serialize)]
pub struct Leaderboard {
    pub title: String,
    pub seed: u64,
    pub use_composite: bool,
    pub entries: Vec<LeaderboardEntry>,
}

#[derive(Debug, Serialize)]
pub struct LeaderboardEntry {
    pub benchmark: String,
    pub rank: u32,
    pub downstream_win_rate: f64,
    pub composite: Option<f64>,
    pub components: RawMetrics,
}

impl Leaderboard {
    pub fn assign_ranks(&mut self) {
        let mut last_value: Option<f64> = None;
        let mut last_rank: u32 = 0;
        for (i, entry) in self.entries.iter_mut().enumerate() {
            let cur = entry.downstream_win_rate;
            if last_value == Some(cur) {
                entry.rank = last_rank;
            } else {
                entry.rank = (i as u32) + 1;
                last_rank = entry.rank;
                last_value = Some(cur);
            }
        }
    }

    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("# {}\n\n", self.title));
        out.push_str("| rank | benchmark | downstream win rate | composite |\n");
        out.push_str("|---:|:---|---:|---:|\n");
        for e in &self.entries {
            let composite = e
                .composite
                .map(|c| format!("{c:.3}"))
                .unwrap_or_else(|| "—".to_string());
            out.push_str(&format!(
                "| {} | {} | {:.3} | {} |\n",
                e.rank,
                e.benchmark,
                e.downstream_win_rate,
                composite
            ));
        }
        out
    }
}

/// `leaderboard` subcommand: produce a placeholder leaderboard from the
/// 5 fixture benchmarks using uniform weights, demonstrating the wiring.
/// Replace with real run data once the runner is implemented.
pub fn run_placeholder(seed: u64) -> Result<Leaderboard> {
    let pairs = vec![
        (
            "01-model-generated-coding".to_string(),
            RawMetrics {
                downstream_win_rate: 0.51,
                ..sample_metrics()
            },
        ),
        (
            "02-human-authored-rubric".to_string(),
            RawMetrics {
                downstream_win_rate: 0.47,
                ..sample_metrics()
            },
        ),
        (
            "03-swe-bench-style".to_string(),
            RawMetrics {
                downstream_win_rate: 0.62,
                ..sample_metrics()
            },
        ),
        (
            "04-unit-test-heavy".to_string(),
            RawMetrics {
                downstream_win_rate: 0.44,
                ..sample_metrics()
            },
        ),
        (
            "05-review-rubric-heavy".to_string(),
            RawMetrics {
                downstream_win_rate: 0.39,
                ..sample_metrics()
            },
        ),
    ];
    let mut lb = render("Bench Arena MVP leaderboard (placeholder)", &pairs, seed, false)?;
    lb.assign_ranks();
    Ok(lb)
}

fn sample_metrics() -> RawMetrics {
    RawMetrics {
        downstream_win_rate: 0.5,
        human_preference_rate: 0.5,
        expert_preference_rate: 0.5,
        judge_panel_preference_rate: 0.5,
        predictive_validity: 0.5,
        discrimination: 0.5,
        robustness: 0.5,
        grounding: 0.5,
        diagnostic_value: 0.5,
        cost_adjusted_reproducibility: 0.5,
        cost_usd: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_by_downstream_win_rate() {
        let mut lb = run_placeholder(7).unwrap();
        lb.assign_ranks();
        assert_eq!(lb.entries.first().unwrap().benchmark, "03-swe-bench-style");
    }

    #[test]
    fn ties_get_same_rank() {
        let entries = vec![("a".into(), sample_metrics()), ("b".into(), sample_metrics())];
        let mut lb = render("t", &entries, 0, false).unwrap();
        lb.assign_ranks();
        assert_eq!(lb.entries[0].rank, lb.entries[1].rank);
    }
}
