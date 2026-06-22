//! `bench-schema` exposes the JSON Schema definitions that govern the Bench
//! Arena data model and provides a single entry point
//! [`validate`] for checking a JSON document against a named schema.
//!
//! All schemas are embedded into the binary via `include_str!` so the crate
//! has no runtime filesystem dependencies and the schemas are guaranteed to
//! stay in sync with the code that validates against them.

use std::sync::{Arc, OnceLock};

use anyhow::anyhow;
use jsonschema::{Draft, JSONSchema, SchemaResolver, SchemaResolverError};
use serde_json::Value;
use thiserror::Error;
use url::Url;

/// Schemas shipped with this crate, paired with their lookup name.
///
/// The lookup name is the filename of the schema without the `.schema.json`
/// extension, e.g. `"domain"` resolves to `domain.schema.json`.
pub const NAME_TO_SCHEMA: &[(&str, &str)] = &[
    ("common", include_str!("../../../schemas/common.schema.json")),
    ("domain", include_str!("../../../schemas/domain.schema.json")),
    ("benchmark", include_str!("../../../schemas/benchmark.schema.json")),
    (
        "benchmark-version",
        include_str!("../../../schemas/benchmark-version.schema.json"),
    ),
    (
        "benchmark-item",
        include_str!("../../../schemas/benchmark-item.schema.json"),
    ),
    ("designer", include_str!("../../../schemas/designer.schema.json")),
    ("improver", include_str!("../../../schemas/improver.schema.json")),
    (
        "candidate-system",
        include_str!("../../../schemas/candidate-system.schema.json"),
    ),
    ("arena-task", include_str!("../../../schemas/arena-task.schema.json")),
    ("run", include_str!("../../../schemas/run.schema.json")),
    ("response", include_str!("../../../schemas/response.schema.json")),
    ("judgment", include_str!("../../../schemas/judgment.schema.json")),
    ("human-vote", include_str!("../../../schemas/human-vote.schema.json")),
    ("judge-vote", include_str!("../../../schemas/judge-vote.schema.json")),
    ("metric", include_str!("../../../schemas/metric.schema.json")),
    ("diagnostic", include_str!("../../../schemas/diagnostic.schema.json")),
    (
        "leaderboard-snapshot",
        include_str!("../../../schemas/leaderboard-snapshot.schema.json"),
    ),
];

#[derive(Debug, Error)]
pub enum SchemaError {
    #[error("unknown schema name: {0}")]
    UnknownSchema(String),
    #[error("invalid schema source for {name}: {message}")]
    InvalidSchema { name: String, message: String },
    #[error("validation against {schema} failed: {message}")]
    ValidationFailed { schema: String, message: String },
}

/// Resolver that maps the `https://bench-arena.dev/schemas/...` URLs declared
/// inside the embedded schemas to their in-memory source.
struct EmbeddedResolver;

impl SchemaResolver for EmbeddedResolver {
    fn resolve(
        &self,
        _root_schema: &Value,
        url: &Url,
        original_reference: &str,
    ) -> Result<Arc<Value>, SchemaResolverError> {
        let path = url.path().trim_start_matches('/').trim_end_matches(".schema.json");
        for (name, src) in NAME_TO_SCHEMA {
            if *name == path || url.as_str().contains(&format!("/{name}.schema.json")) {
                let value: Value = serde_json::from_str(src)
                    .map_err(|e| anyhow!("embedded schema {name} is not valid JSON: {e}"))?;
                return Ok(Arc::new(value));
            }
        }
        Err(anyhow!(
            "no embedded schema available for {original_reference} (url={url})"
        ))
    }
}

fn compile_schema(name: &str, src: &str) -> Result<JSONSchema, String> {
    let value: Value =
        serde_json::from_str(src).map_err(|e| format!("schema {name} is not valid JSON: {e}"))?;
    JSONSchema::options()
        .with_draft(Draft::Draft202012)
        .with_resolver(EmbeddedResolver)
        .compile(&value)
        .map_err(|e| e.to_string())
}

fn compiled_cache() -> &'static std::collections::HashMap<&'static str, Result<JSONSchema, String>> {
    static CACHE: OnceLock<std::collections::HashMap<&'static str, Result<JSONSchema, String>>> =
        OnceLock::new();
    CACHE.get_or_init(|| {
        let mut map = std::collections::HashMap::new();
        for (name, src) in NAME_TO_SCHEMA {
            map.insert(*name, compile_schema(name, src));
        }
        map
    })
}

/// Look up the raw schema source by its short name.
///
/// Returns `None` if no schema is registered under `name`.
pub fn schema_source(name: &str) -> Option<&'static str> {
    NAME_TO_SCHEMA
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, src)| *src)
}

/// Validate a JSON value against the named schema.
///
/// `name` must be one of the entries in [`NAME_TO_SCHEMA`]. On success the
/// returned `Ok(())` means the document conforms to the schema; on failure a
/// human-readable diagnostic is returned.
pub fn validate(name: &str, json: &Value) -> Result<(), String> {
    let compiled = compiled_cache();
    let schema = compiled
        .get(name)
        .ok_or_else(|| format!("unknown schema: {name}"))?
        .as_ref()
        .map_err(|message| format!("invalid schema source for {name}: {message}"))?;
    let result = schema.validate(json);
    if let Err(errors) = result {
        let details: Vec<String> = errors.map(|e| e.to_string()).collect();
        return Err(format!(
            "validation against {name} failed: {}",
            details.join("; ")
        ));
    }
    Ok(())
}

/// Validate a JSON value, returning a structured [`SchemaError`] instead of a
/// flattened `String`. Convenient for callers that want to pattern-match on
/// the failure mode.
pub fn validate_typed(name: &str, json: &Value) -> Result<(), SchemaError> {
    let compiled = compiled_cache();
    let schema = compiled
        .get(name)
        .ok_or_else(|| SchemaError::UnknownSchema(name.to_string()))?
        .as_ref()
        .map_err(|message| SchemaError::InvalidSchema {
            name: name.to_string(),
            message: message.clone(),
        })?;
    if let Err(errors) = schema.validate(json) {
        let details: Vec<String> = errors.map(|e| e.to_string()).collect();
        return Err(SchemaError::ValidationFailed {
            schema: name.to_string(),
            message: details.join("; "),
        });
    }
    Ok(())
}

/// Return the list of all schema names registered with this crate.
pub fn schema_names() -> impl Iterator<Item = &'static str> {
    NAME_TO_SCHEMA.iter().map(|(name, _)| *name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn assert_valid(name: &str, value: Value) {
        if let Err(err) = validate(name, &value) {
            panic!("expected {name} to be valid, got: {err}\npayload: {value}");
        }
    }

    fn assert_invalid(name: &str, value: Value) {
        if validate(name, &value).is_ok() {
            panic!("expected {name} to be invalid, but validation succeeded\npayload: {value}");
        }
    }

    #[test]
    fn schema_names_is_complete() {
        let names: Vec<&str> = schema_names().collect();
        assert_eq!(names.len(), NAME_TO_SCHEMA.len());
        assert!(names.contains(&"domain"));
        assert!(names.contains(&"benchmark"));
        assert!(names.contains(&"leaderboard-snapshot"));
    }

    #[test]
    fn unknown_schema_name_errors() {
        let err = validate("not-a-schema", &json!({})).unwrap_err();
        assert!(err.contains("unknown schema"), "{err}");
    }

    #[test]
    fn domain_valid_and_invalid() {
        assert_valid(
            "domain",
            json!({
                "id": "dom_coding_agent_v1",
                "name": "Coding Agent",
                "created_at": "2026-01-01T00:00:00Z",
            }),
        );
        // Missing required `name` and `created_at`.
        assert_invalid(
            "domain",
            json!({ "id": "dom_only" }),
        );
    }

    #[test]
    fn benchmark_valid_and_invalid() {
        assert_valid(
            "benchmark",
            json!({
                "id": "bm_x",
                "domain_id": "dom_x",
                "name": "Sample",
                "created_at": "2026-02-01T00:00:00Z",
            }),
        );
        // Bad scoring method enum.
        assert_invalid(
            "benchmark",
            json!({
                "id": "bm_x",
                "domain_id": "dom_x",
                "name": "Sample",
                "scoring_method": "vibes",
                "created_at": "2026-02-01T00:00:00Z",
            }),
        );
    }

    #[test]
    fn benchmark_version_valid_and_invalid() {
        assert_valid(
            "benchmark-version",
            json!({
                "id": "bmv_1",
                "benchmark_id": "bm_x",
                "version": "1.0.0",
                "released_at": "2026-02-15T12:00:00Z",
            }),
        );
        // Invalid SemVer.
        assert_invalid(
            "benchmark-version",
            json!({
                "id": "bmv_1",
                "benchmark_id": "bm_x",
                "version": "v1",
                "released_at": "2026-02-15T12:00:00Z",
            }),
        );
    }

    #[test]
    fn benchmark_item_valid_and_invalid() {
        assert_valid(
            "benchmark-item",
            json!({
                "id": "bi_1",
                "benchmark_id": "bm_x",
                "benchmark_version_id": "bmv_1",
                "prompt": "Solve x.",
            }),
        );
        // Difficulty not in enum.
        assert_invalid(
            "benchmark-item",
            json!({
                "id": "bi_1",
                "benchmark_id": "bm_x",
                "benchmark_version_id": "bmv_1",
                "prompt": "Solve x.",
                "difficulty": "impossible",
            }),
        );
    }

    #[test]
    fn designer_valid_and_invalid() {
        assert_valid(
            "designer",
            json!({
                "id": "des_1",
                "kind": "frontier_model",
                "name": "GPT Designer",
            }),
        );
        // Unknown kind.
        assert_invalid(
            "designer",
            json!({
                "id": "des_1",
                "kind": "oracle",
                "name": "Oracle",
            }),
        );
    }

    #[test]
    fn improver_valid_and_invalid() {
        assert_valid(
            "improver",
            json!({
                "id": "imp_1",
                "kind": "autoresearch_layer",
                "name": "ARL",
                "budget": { "kind": "iterations", "amount": 50 },
            }),
        );
        // Negative budget.
        assert_invalid(
            "improver",
            json!({
                "id": "imp_1",
                "kind": "autoresearch_layer",
                "name": "ARL",
                "budget": { "kind": "iterations", "amount": -1 },
            }),
        );
    }

    #[test]
    fn candidate_system_valid_and_invalid() {
        assert_valid(
            "candidate-system",
            json!({
                "id": "cs_1",
                "domain_id": "dom_x",
                "benchmark_id": "bm_x",
                "benchmark_version_id": "bmv_1",
                "improver_id": "imp_1",
                "produced_at": "2026-03-01T00:00:00Z",
            }),
        );
        // Missing required produced_at.
        assert_invalid(
            "candidate-system",
            json!({
                "id": "cs_1",
                "domain_id": "dom_x",
                "benchmark_id": "bm_x",
                "benchmark_version_id": "bmv_1",
                "improver_id": "imp_1",
            }),
        );
    }

    #[test]
    fn arena_task_valid_and_invalid() {
        assert_valid(
            "arena-task",
            json!({
                "id": "at_1",
                "domain_id": "dom_x",
                "prompt": "Fix bug.",
                "created_at": "2026-03-10T00:00:00Z",
            }),
        );
        // Missing `prompt`.
        assert_invalid(
            "arena-task",
            json!({
                "id": "at_1",
                "domain_id": "dom_x",
                "created_at": "2026-03-10T00:00:00Z",
            }),
        );
    }

    #[test]
    fn run_valid_and_invalid() {
        assert_valid(
            "run",
            json!({
                "id": "run_1",
                "arena_task_id": "at_1",
                "candidate_system_id": "cs_1",
                "started_at": "2026-03-10T12:00:00Z",
                "status": "succeeded",
            }),
        );
        // Invalid status enum.
        assert_invalid(
            "run",
            json!({
                "id": "run_1",
                "arena_task_id": "at_1",
                "candidate_system_id": "cs_1",
                "started_at": "2026-03-10T12:00:00Z",
                "status": "exploded",
            }),
        );
    }

    #[test]
    fn response_valid_and_invalid() {
        assert_valid(
            "response",
            json!({
                "id": "resp_1",
                "run_id": "run_1",
                "arena_task_id": "at_1",
                "candidate_system_id": "cs_1",
                "submitted_at": "2026-03-10T12:01:30Z",
                "verifier_score": 0.9,
            }),
        );
        // Verifier score out of [0, 1].
        assert_invalid(
            "response",
            json!({
                "id": "resp_1",
                "run_id": "run_1",
                "arena_task_id": "at_1",
                "candidate_system_id": "cs_1",
                "submitted_at": "2026-03-10T12:01:30Z",
                "verifier_score": 1.5,
            }),
        );
    }

    #[test]
    fn judgment_valid_and_invalid() {
        assert_valid(
            "judgment",
            json!({
                "id": "jmt_1",
                "arena_task_id": "at_1",
                "response_a_id": "resp_a",
                "response_b_id": "resp_b",
                "judge_kind": "llm_judge",
                "outcome": "a_wins",
                "decided_at": "2026-03-10T13:00:00Z",
            }),
        );
        // Invalid outcome.
        assert_invalid(
            "judgment",
            json!({
                "id": "jmt_1",
                "arena_task_id": "at_1",
                "response_a_id": "resp_a",
                "response_b_id": "resp_b",
                "judge_kind": "llm_judge",
                "outcome": "c_wins",
                "decided_at": "2026-03-10T13:00:00Z",
            }),
        );
    }

    #[test]
    fn human_vote_valid_and_invalid() {
        assert_valid(
            "human-vote",
            json!({
                "id": "hv_1",
                "arena_task_id": "at_1",
                "response_a_id": "resp_a",
                "response_b_id": "resp_b",
                "voter_id": "voter_1",
                "outcome": "tie",
                "voted_at": "2026-03-10T14:00:00Z",
            }),
        );
        // Confidence out of 1-5 range.
        assert_invalid(
            "human-vote",
            json!({
                "id": "hv_1",
                "arena_task_id": "at_1",
                "response_a_id": "resp_a",
                "response_b_id": "resp_b",
                "voter_id": "voter_1",
                "outcome": "tie",
                "confidence": 9,
                "voted_at": "2026-03-10T14:00:00Z",
            }),
        );
    }

    #[test]
    fn judge_vote_valid_and_invalid() {
        assert_valid(
            "judge-vote",
            json!({
                "id": "jv_1",
                "arena_task_id": "at_1",
                "response_a_id": "resp_a",
                "response_b_id": "resp_b",
                "judge_model_id": "openai/gpt-5",
                "outcome": "b_wins",
                "voted_at": "2026-03-10T14:05:00Z",
            }),
        );
        // Missing required judge_model_id.
        assert_invalid(
            "judge-vote",
            json!({
                "id": "jv_1",
                "arena_task_id": "at_1",
                "response_a_id": "resp_a",
                "response_b_id": "resp_b",
                "outcome": "b_wins",
                "voted_at": "2026-03-10T14:05:00Z",
            }),
        );
    }

    #[test]
    fn metric_valid_and_invalid() {
        assert_valid(
            "metric",
            json!({
                "id": "m_1",
                "name": "downstream_win_rate",
                "value": 0.62,
                "computed_at": "2026-03-15T00:00:00Z",
            }),
        );
        // Negative sample_size.
        assert_invalid(
            "metric",
            json!({
                "id": "m_1",
                "name": "downstream_win_rate",
                "value": 0.62,
                "sample_size": -5,
                "computed_at": "2026-03-15T00:00:00Z",
            }),
        );
    }

    #[test]
    fn diagnostic_valid_and_invalid() {
        assert_valid(
            "diagnostic",
            json!({
                "id": "diag_1",
                "benchmark_id": "bm_x",
                "produced_at": "2026-03-20T00:00:00Z",
            }),
        );
        // R-squared out of [0, 1].
        assert_invalid(
            "diagnostic",
            json!({
                "id": "diag_1",
                "benchmark_id": "bm_x",
                "scaling_fit": {
                    "r_squared": 2.0,
                },
                "produced_at": "2026-03-20T00:00:00Z",
            }),
        );
    }

    #[test]
    fn leaderboard_snapshot_valid_and_invalid() {
        assert_valid(
            "leaderboard-snapshot",
            json!({
                "id": "lb_1",
                "domain_id": "dom_x",
                "captured_at": "2026-03-20T00:00:00Z",
                "rows": [
                    {
                        "rank": 1,
                        "benchmark_id": "bm_x",
                        "score": 0.62,
                    }
                ],
            }),
        );
        // Rank must be >= 1.
        assert_invalid(
            "leaderboard-snapshot",
            json!({
                "id": "lb_1",
                "domain_id": "dom_x",
                "captured_at": "2026-03-20T00:00:00Z",
                "rows": [
                    {
                        "rank": 0,
                        "benchmark_id": "bm_x",
                        "score": 0.62,
                    }
                ],
            }),
        );
    }
}
