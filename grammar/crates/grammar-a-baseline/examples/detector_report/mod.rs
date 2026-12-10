//! Read frozen detector reports and compute source-family comparisons.
#[allow(dead_code)]
pub(crate) mod families;

use anyhow::{Context, Result, ensure};
use families::{family_summary, number, read, selected, sha, text};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const SEEDS: [u64; 3] = [17, 29, 41];
const PARTS: [&str; 2] = ["development", "calibration"];
type Predictions = BTreeMap<String, Value>;

pub(crate) fn population(root: &Path, part: &str) -> Result<(Vec<Value>, Value)> {
    ensure!(PARTS.contains(&part), "only Development/CAL are permitted");
    let manifest = read(&root.join("manifest.json"))?;
    ensure!(
        manifest["final_test_opened"] == false && manifest["test_used_for_selection"] == false,
        "Test input or selection forbidden"
    );
    ensure!(
        manifest["contract_file_sha256"] == sha(&root.join("contract.json"))?,
        "contract changed"
    );
    let path = root.join(format!("{part}.jsonl"));
    let input_sha = sha(&path)?;
    let bindings = manifest["splits"].as_array().context("split bindings")?;
    let matches = bindings
        .iter()
        .filter(|b| b["split"] == part)
        .collect::<Vec<_>>();
    ensure!(
        matches.len() == 1 && matches[0]["sha256"] == input_sha,
        "split binding differs"
    );
    let mut ids = BTreeSet::new();
    let mut rows = Vec::new();
    for line in fs::read_to_string(path)?.lines() {
        let mut row: Value = serde_json::from_str(line)?;
        ensure!(
            row["purpose"] == "query" && row["frozen_split"] == part,
            "query partition differs"
        );
        ensure!(
            ids.insert(text(&row, "id")?.to_owned()),
            "duplicate query ID"
        );
        ensure!(
            row["input"]["contract_sha256"] == manifest["contract_sha256"],
            "row contract differs"
        );
        row.as_object_mut().context("row object")?.remove("input");
        rows.push(row);
    }
    ensure!(
        !rows.is_empty() && matches[0]["rows"] == rows.len(),
        "population size differs"
    );
    rows.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    Ok((
        rows,
        json!({"manifest_sha256":sha(&root.join("manifest.json"))?,
        "contract_file_sha256":manifest["contract_file_sha256"], "contract_sha256":manifest["contract_sha256"],
        "numeric_rows_sha256":input_sha}),
    ))
}

pub(crate) fn verify_report(
    report: &Value,
    fit: &Value,
    binding: &Value,
    part: &str,
    weights_sha: &str,
    prediction_sha: &str,
) -> Result<()> {
    ensure!(
        report["split"] == part
            && report["test_used_for_selection"] == false
            && fit["final_test_opened"] == false,
        "report uses Test or wrong split"
    );
    ensure!(
        report["fit"] == *fit
            && fit["weights_sha256"] == weights_sha
            && fit["data_manifest_sha256"] == binding["manifest_sha256"]
            && report["prediction_file_sha256"] == prediction_sha,
        "report/fit/prediction binding differs"
    );
    Ok(())
}

fn initial_check(value: &Value) -> Result<Value> {
    initial_check_population(value, 929)
}
pub(crate) fn initial_check_population(value: &Value, expected_rows: u64) -> Result<Value> {
    ensure!(
        value["passed"] == true
            && value["rows"] == expected_rows
            && number(&value["tolerance"])? == 1e-6,
        "incomplete initial equivalence check"
    );
    let error = number(&value["max_absolute_probability_error"])?;
    ensure!(
        (0.0..=1e-6).contains(&error),
        "initial probability equivalence failed"
    );
    Ok(selected(
        value,
        &[
            "rows",
            "passed",
            "tolerance",
            "max_absolute_probability_error",
            "device",
        ],
    ))
}

pub(crate) fn evaluation_metrics(report: &Value) -> Value {
    // Deliberately omit per-identity scores, gallery membership and query diagnostics.
    let mut attribution = serde_json::Map::new();
    let mut retrieval = serde_json::Map::new();
    for role in ["human", "ai"] {
        attribution.insert(
            role.into(),
            selected(
                &report["attribution"][role],
                &[
                    "training_status",
                    "conditional_accuracy",
                    "conditional_ce",
                    "conditional_mrr",
                    "conditional_top3",
                    "open_set",
                    "threshold",
                    "documented_present",
                    "documented_absent_not_scored",
                    "present_identity_unspecified_not_scored",
                    "presence_unspecified_not_scored",
                    "presence_cutoff",
                    "fallback_asserts_role_presence_or_gallery_absence",
                ],
            ),
        );
        retrieval.insert(
            role.into(),
            selected(
                &report["reference_matching"]["metrics"][role],
                &[
                    "diagnostic_only",
                    "gallery_identities",
                    "top1",
                    "top3",
                    "mrr",
                    "head_known_top1",
                    "head_withheld_top1",
                    "target_not_in_gallery",
                    "query_encoding_missing",
                    "zero_norm_queries",
                ],
            ),
        );
    }
    json!({"model":selected(&report["model"], &[
        "documents", "origin_labelled_documents", "source_families", "origin_order", "origin_counts",
        "origin_accuracy", "origin_brier_sum3", "involvement_brier", "involvement_brier_95ci", "ece10",
        "calibration_bins", "confusion_counts_truth_by_predicted", "human_fpr_at_0_5", "human_false_positive_rates",
        "false_positive_guarantee", "share"]),
        "family_origin_balanced":report["family_origin_balanced"],
        "uniform_origin_prior_balanced":report["uniform_origin_prior_balanced"],
        "attribution":attribution, "reference_matching":retrieval,
        "reference_contract":selected(&report["reference_matching"]["contract"], &[
            "schema", "reference_rows", "reference_used_for_training_or_normalization",
            "identity_authentication", "open_set_threshold_calibrated", "evaluation_partition"]),
        "weighting":"equal_source_family_within_each_metric_eligible_rows"})
}

pub(crate) fn pangram_metrics(pg: &Value) -> Value {
    let mut out = selected(
        pg,
        &[
            "split",
            "requested",
            "paired",
            "calibration_requested",
            "calibration_paired",
            "pangram",
            "slop_ninja_paired",
            "family_origin_balanced",
            "paired_brier_gap_slop_minus_pangram",
            "paired_brier_gap_95ci",
            "by_realized_share",
            "parity_established",
        ],
    );
    out["calibration"] = selected(
        &pg["calibration"],
        &[
            "method",
            "algorithm",
            "fit_split",
            "objective",
            "weighting",
            "weighted_CAL_brier_in_sample",
            "native_pangram_confidence",
            "meaning",
        ],
    );
    out
}

pub(crate) fn share_difference(
    rows: &[Value],
    a: &Predictions,
    b: &Predictions,
) -> Result<Vec<(String, f64)>> {
    ensure!(
        a.keys().eq(b.keys()) && a.len() == rows.len(),
        "paired share population differs"
    );
    rows.iter()
        .map(|row| {
            let id = text(row, "id")?;
            let truth = number(&row["targets"]["share"])?;
            ensure!((0.0..=1.0).contains(&truth), "invalid share target");
            let left = number(&a.get(id).context("left prediction missing")?["ai_share_percent"])?;
            let right =
                number(&b.get(id).context("right prediction missing")?["ai_share_percent"])?;
            ensure!(
                (0.0..=100.000001).contains(&left) && (0.0..=100.000001).contains(&right),
                "invalid share prediction"
            );
            Ok((
                text(row, "source_group")?.to_owned(),
                (left - truth * 100.).abs() - (right - truth * 100.).abs(),
            ))
        })
        .collect()
}

pub(crate) fn fixed_seed_summary(samples: &[Vec<(String, f64)>]) -> Result<Value> {
    ensure!(
        samples.len() == SEEDS.len() && !samples[0].is_empty(),
        "fixed three-seed support required"
    );
    ensure!(
        samples.iter().all(|s| s.len() == samples[0].len()),
        "seed support differs"
    );
    let averaged = (0..samples[0].len())
        .map(|i| {
            ensure!(
                samples.iter().all(|s| s[i].0 == samples[0][i].0),
                "seed family differs"
            );
            Ok((
                samples[0][i].0.clone(),
                samples.iter().map(|s| s[i].1).sum::<f64>() / SEEDS.len() as f64,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(family_summary(&averaged))
}

pub(crate) fn public_boundary(value: &Value) -> Result<()> {
    // Additional fail-closed guard on the intentionally selected aggregate fields.
    match value {
        Value::Object(map) => {
            for (key, v) in map {
                ensure!(
                    ![
                        "id",
                        "identity",
                        "profile",
                        "profiles",
                        "source_group",
                        "root",
                        "path",
                        "records",
                        "predictions",
                        "query_diagnostics",
                        "conditional_top1_by_identity",
                        "per_identity_reference_rows",
                        "input_binding"
                    ]
                    .contains(&key.as_str()),
                    "private output field: {key}"
                );
                ensure!(key != "text" || !v.is_string(), "prose output field");
                public_boundary(v)?;
            }
        }
        Value::Array(values) => {
            for v in values {
                public_boundary(v)?;
            }
        }
        Value::String(v) => ensure!(
            !v.starts_with('/')
                && !v.contains("/home/")
                && !v.contains("grammar-private/")
                && !v.contains("author-pg")
                && !v.contains("author_work_v2:")
                && !v.starts_with("local-"),
            "private output string"
        ),
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paired_share_is_percentage_point_mae_and_preserves_family_weights() {
        let rows = vec![
            json!({"id":"x", "source_group":"a", "targets":{"share":0.5}}),
            json!({"id":"y", "source_group":"b", "targets":{"share":0.0}}),
        ];
        let a = BTreeMap::from([
            ("x".into(), json!({"ai_share_percent":40.})),
            ("y".into(), json!({"ai_share_percent":10.})),
        ]);
        let b = BTreeMap::from([
            ("x".into(), json!({"ai_share_percent":30.})),
            ("y".into(), json!({"ai_share_percent":5.})),
        ]);
        let values = share_difference(&rows, &a, &b).unwrap();
        assert_eq!(family_summary(&values)["estimate"], -2.5);
        assert!(share_difference(&rows, &a, &BTreeMap::new()).is_err());
    }
    #[test]
    fn fixed_seed_averaging_does_not_treat_seeds_as_independent_families() {
        let samples = vec![
            vec![("a".into(), 1.), ("b".into(), -1.)],
            vec![("a".into(), 0.), ("b".into(), -2.)],
            vec![("a".into(), 2.), ("b".into(), 0.)],
        ];
        let result = fixed_seed_summary(&samples).unwrap();
        assert_eq!(result["estimate"], 0.);
        assert_eq!(result["families"], 2);
        assert_eq!(result["documents"], 2);
        assert_eq!(
            result,
            family_summary(&[("a".into(), 1.), ("b".into(), -1.)])
        );
        assert!(fixed_seed_summary(&samples[..2]).is_err());
    }
    #[test]
    fn projection_excludes_identity_diagnostics_paths_and_calibration_knots() {
        let private = json!({"model":{"documents":1}, "fit":{"path":"/fixture/private"},
            "attribution":{"human":{"conditional_accuracy":{"estimate":0.5}, "conditional_top1_by_identity":{"private_writer":1}}},
            "reference_matching":{"contract":{"per_identity_reference_rows":{"private_writer":2}},
                "metrics":{"human":{"top1":{"estimate":0.5}, "query_diagnostics":[{"id":"private_row"}]}}}});
        let public = evaluation_metrics(&private);
        public_boundary(&public).unwrap();
        assert!(!public.to_string().contains("private"));
        let pg = pangram_metrics(
            &json!({"records":[{"id":"private_row"}], "calibration":{"method":"isotonic_v1", "provenance":{"path":"/fixture/private"}, "knots":[0.1]}}),
        );
        public_boundary(&pg).unwrap();
        assert!(!pg.to_string().contains("private"));
        assert!(public_boundary(&json!({"id":"private_row"})).is_err());
        assert!(public_boundary(&json!({"value":"/fixture/private/file"})).is_err());
    }
    #[test]
    fn initial_gate_and_evaluation_bindings_fail_closed() {
        assert!(initial_check(&json!({"rows":928,"passed":true,"tolerance":1e-6,"max_absolute_probability_error":0.})).is_err());
        assert!(initial_check(&json!({"rows":929,"passed":true,"tolerance":1e-6,"max_absolute_probability_error":2e-6})).is_err());
        let extended = json!({"rows":1978,"passed":true,"tolerance":1e-6,"max_absolute_probability_error":1e-7});
        initial_check_population(&extended, 1978).unwrap();
        assert!(initial_check(&extended).is_err());
        assert!(initial_check_population(&extended, 1977).is_err());
        let fit =
            json!({"weights_sha256":"w", "data_manifest_sha256":"m", "final_test_opened":false});
        let mut report = json!({"fit":fit, "split":"development", "test_used_for_selection":false, "prediction_file_sha256":"p"});
        let binding = json!({"manifest_sha256":"m"});
        verify_report(&report, &fit, &binding, "development", "w", "p").unwrap();
        report["prediction_file_sha256"] = json!("changed");
        assert!(verify_report(&report, &fit, &binding, "development", "w", "p").is_err());
    }
}
