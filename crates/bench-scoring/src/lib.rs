use ndarray::Array1;
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use thiserror::Error;

pub const NUM_METRICS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RawMetrics {
    pub downstream_win_rate: f64,
    pub human_preference_rate: f64,
    pub expert_preference_rate: f64,
    pub judge_panel_preference_rate: f64,
    pub predictive_validity: f64,
    pub discrimination: f64,
    pub robustness: f64,
    pub grounding: f64,
    pub diagnostic_value: f64,
    pub cost_adjusted_reproducibility: f64,
    pub cost_usd: f64,
}

impl RawMetrics {
    pub fn to_array(&self) -> Array1<f64> {
        Array1::from(vec![
            self.downstream_win_rate,
            self.human_preference_rate,
            self.expert_preference_rate,
            self.judge_panel_preference_rate,
            self.predictive_validity,
            self.discrimination,
            self.robustness,
            self.grounding,
            self.diagnostic_value,
            self.cost_adjusted_reproducibility,
        ])
    }
}

#[derive(Debug, Error)]
pub enum ScoringError {
    #[error("weight vector length {0} does not match expected {1}")]
    InvalidWeightLength(usize, usize),
}

fn normal_sample(rng: &mut SmallRng) -> f64 {
    let u1 = loop {
        let x = rng.gen::<f64>();
        if x > 0.0 {
            break x;
        }
    };
    let u2 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

fn sample_gamma(rng: &mut SmallRng, shape: f64) -> f64 {
    if shape < 1.0 {
        let mut r = rng.gen::<f64>().powf(1.0 / shape);
        while r == 0.0 {
            r = rng.gen::<f64>().powf(1.0 / shape);
        }
        return sample_gamma(rng, shape + 1.0) * r;
    }
    let d = shape - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    loop {
        let x = normal_sample(rng);
        let mut v = 1.0 + c * x;
        while v <= 0.0 {
            v = 1.0 + c * normal_sample(rng);
        }
        v = v * v * v;
        let u = rng.gen::<f64>();
        let x_sq = x * x;
        if u < 1.0 - 0.0331 * x_sq * x_sq {
            return d * v;
        }
        if u.ln() < 0.5 * x_sq + d * (1.0 - v + v.ln()) {
            return d * v;
        }
    }
}

pub fn dirichlet_init(alpha: f64, seed: u64) -> Vec<f64> {
    let mut rng = SmallRng::seed_from_u64(seed);
    let gammas: Vec<f64> = (0..NUM_METRICS)
        .map(|_| sample_gamma(&mut rng, alpha))
        .collect();
    let sum: f64 = gammas.iter().sum();
    if sum == 0.0 {
        let equal = 1.0 / NUM_METRICS as f64;
        return vec![equal; NUM_METRICS];
    }
    gammas.iter().map(|g| g / sum).collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BradleyTerryTrainer {
    pub strengths: Array1<f64>,
    weights: Vec<f64>,
    seed: u64,
    train_data_hash: u64,
    version: String,
}

impl BradleyTerryTrainer {
    pub fn new(n_benchmarks: usize, weights: Vec<f64>, seed: u64) -> Self {
        assert_eq!(
            weights.len(),
            NUM_METRICS,
            "weights must have length {}",
            NUM_METRICS
        );
        Self {
            strengths: Array1::zeros(n_benchmarks),
            weights,
            seed,
            train_data_hash: 0,
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }

    pub fn weights(&self) -> Array1<f64> {
        Array1::from(self.weights.clone())
    }

    pub fn fit(
        &mut self,
        pairwise_outcomes: &[(usize, usize, f64)],
        metrics: &[RawMetrics],
        lr: f64,
        epochs: usize,
        l2: f64,
    ) {
        assert_eq!(
            metrics.len(),
            self.strengths.len(),
            "metrics length must match number of benchmarks"
        );
        let metric_matrix: Vec<Array1<f64>> = metrics.iter().map(|m| m.to_array()).collect();

        let total_steps = (epochs * pairwise_outcomes.len()).max(1);
        let warmup_steps = (total_steps / 20).max(1);
        let mut step = 0usize;

        for epoch in 0..epochs {
            let progress = epoch as f64 / epochs.max(1) as f64;
            let cosine = 0.5 * (1.0 + (std::f64::consts::PI * progress).cos());
            let decayed = lr * (1.0 - 0.99) + lr * 0.99 * (1.0 - cosine);
            let warmup = if step < warmup_steps {
                step as f64 / warmup_steps as f64
            } else {
                1.0
            };
            let eta = decayed * warmup;

            let mut order: Vec<usize> = (0..pairwise_outcomes.len()).collect();
            let mut rng = SmallRng::seed_from_u64(self.seed.wrapping_add(epoch as u64));
            for i in (1..order.len()).rev() {
                let j = rng.gen_range(0..=i);
                order.swap(i, j);
            }

            let weights_arr = Array1::from(self.weights.clone());

            for &idx in &order {
                let (i, j, label) = pairwise_outcomes[idx];
                if label == 0.5 {
                    step += 1;
                    continue;
                }
                let target = if label > 0.5 { 1.0 } else { 0.0 };

                let s_i = self.strengths[i];
                let s_j = self.strengths[j];
                let p_ij = sigmoid(s_i - s_j);
                let ds_i = target - p_ij;
                let ds_j = -ds_i;

                let x_i = metric_matrix[i].dot(&weights_arr);
                let x_j = metric_matrix[j].dot(&weights_arr);
                let p_ij_w = sigmoid(x_i - x_j);
                let dw_grad = target - p_ij_w;
                let diff = &metric_matrix[i] - &metric_matrix[j];

                let ds_i_reg = ds_i - l2 * s_i;
                let ds_j_reg = ds_j - l2 * s_j;

                self.strengths[i] += eta * ds_i_reg;
                self.strengths[j] += eta * ds_j_reg;

                for k in 0..self.weights.len() {
                    let dw = dw_grad * diff[k] - l2 * self.weights[k];
                    self.weights[k] += eta * dw;
                }

                step += 1;
            }
        }

        self.train_data_hash = hash_pairwise(pairwise_outcomes);
    }

    pub fn predict_proba(&self, i: usize, j: usize) -> f64 {
        let s_i = self.strengths[i];
        let s_j = self.strengths[j];
        sigmoid(s_i - s_j)
    }

    pub fn reproducibility_manifest(&self) -> serde_json::Value {
        serde_json::json!({
            "version": self.version,
            "seed": self.seed,
            "train_data_hash": self.train_data_hash,
            "num_benchmarks": self.strengths.len(),
            "weights": self.weights,
        })
    }
}

fn sigmoid(x: f64) -> f64 {
    if x >= 0.0 {
        let z = (-x).exp();
        1.0 / (1.0 + z)
    } else {
        let z = x.exp();
        z / (1.0 + z)
    }
}

fn hash_pairwise(data: &[(usize, usize, f64)]) -> u64 {
    let mut hasher = DefaultHasher::new();
    for (i, j, l) in data {
        i.hash(&mut hasher);
        j.hash(&mut hasher);
        l.to_bits().hash(&mut hasher);
    }
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirichlet_weights_sum_to_one() {
        let w = dirichlet_init(1.0, 42);
        assert_eq!(w.len(), NUM_METRICS);
        let sum: f64 = w.iter().sum();
        assert!(
            (sum - 1.0).abs() < 1e-6,
            "weights should sum to 1, got {}",
            sum
        );
        for &x in &w {
            assert!(x > 0.0, "weights must be positive, got {}", x);
        }
    }

    #[test]
    fn bt_trainer_converges_on_synthetic_preferences() {
        let n = 3;
        let weights = dirichlet_init(1.0, 1);
        let mut trainer = BradleyTerryTrainer::new(n, weights, 7);

        let metrics = vec![
            RawMetrics {
                downstream_win_rate: 0.9,
                human_preference_rate: 0.9,
                expert_preference_rate: 0.9,
                judge_panel_preference_rate: 0.9,
                predictive_validity: 0.9,
                discrimination: 0.9,
                robustness: 0.9,
                grounding: 0.9,
                diagnostic_value: 0.9,
                cost_adjusted_reproducibility: 0.9,
                cost_usd: 1.0,
            },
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
                cost_usd: 1.0,
            },
            RawMetrics {
                downstream_win_rate: 0.1,
                human_preference_rate: 0.1,
                expert_preference_rate: 0.1,
                judge_panel_preference_rate: 0.1,
                predictive_validity: 0.1,
                discrimination: 0.1,
                robustness: 0.1,
                grounding: 0.1,
                diagnostic_value: 0.1,
                cost_adjusted_reproducibility: 0.1,
                cost_usd: 1.0,
            },
        ];

        let mut pairs: Vec<(usize, usize, f64)> = Vec::new();
        for _ in 0..50 {
            pairs.push((0, 1, 1.0));
            pairs.push((0, 2, 1.0));
            pairs.push((1, 2, 1.0));
        }

        trainer.fit(&pairs, &metrics, 0.5, 500, 0.001);

        let s = trainer.strengths.as_slice().unwrap();
        assert!(
            s[0] > s[1] && s[1] > s[2],
            "strengths should be ordered 0 > 1 > 2, got {:?}",
            s
        );
        let p = trainer.predict_proba(0, 2);
        assert!(p > 0.9, "predict_proba(0,2) should be high, got {}", p);
    }

    #[test]
    fn weight_serialization_roundtrip() {
        let weights = dirichlet_init(1.0, 123);
        let trainer = BradleyTerryTrainer::new(5, weights.clone(), 99);
        let json = serde_json::to_string(&trainer).expect("serialize");
        let back: BradleyTerryTrainer = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back.weights.len(), weights.len());
        for (a, b) in back.weights.iter().zip(weights.iter()) {
            assert!((a - b).abs() < 1e-12, "weight drift: {} vs {}", a, b);
        }
        assert_eq!(back.seed, 99);
        assert_eq!(back.strengths.len(), 5);
    }
}