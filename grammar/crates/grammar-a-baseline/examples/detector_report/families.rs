//! Metric comparisons with whole-family resampling.
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path};

pub(crate) fn read(p: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(p)?)?)
}
pub(crate) fn sha(p: &Path) -> Result<String> {
    Ok(hex::encode(Sha256::digest(fs::read(p)?)))
}
pub(crate) fn number(v: &Value) -> Result<f64> {
    let n = v.as_f64().context("missing number")?;
    ensure!(n.is_finite(), "nonfinite value");
    Ok(n)
}
pub(crate) fn text<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str().with_context(|| format!("missing {k}"))
}
pub(crate) fn selected(v: &Value, keys: &[&str]) -> Value {
    let mut out = serde_json::Map::new();
    for k in keys {
        if let Some(value) = v.get(*k) {
            out.insert((*k).into(), value.clone());
        }
    }
    Value::Object(out)
}
pub(crate) fn predictions(p: &Path) -> Result<BTreeMap<String, Value>> {
    let mut out = BTreeMap::new();
    for row in read(p)?.as_array().context("predictions")? {
        ensure!(
            out.insert(text(row, "id")?.into(), row["prediction"].clone())
                .is_none(),
            "duplicate prediction"
        );
    }
    Ok(out)
}
pub(crate) fn family_summary(values: &[(String, f64)]) -> Value {
    let mut groups = BTreeMap::<&str, (f64, usize)>::new();
    for (g, v) in values {
        let x = groups.entry(g).or_default();
        x.0 += v;
        x.1 += 1;
    }
    let means = groups
        .values()
        .map(|(s, n)| s / (*n as f64))
        .collect::<Vec<_>>();
    if means.is_empty() {
        return json!({"estimate":null,"ci95":null,"families":0,"documents":0});
    }
    let estimate = means.iter().sum::<f64>() / means.len() as f64;
    let ci = if means.len() < 2 {
        Value::Null
    } else {
        let mut seed = 20261026u64;
        let mut draws = Vec::new();
        for _ in 0..1000 {
            let mut total = 0.;
            for _ in &means {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                total += means[seed as usize % means.len()];
            }
            draws.push(total / means.len() as f64);
        }
        draws.sort_by(f64::total_cmp);
        json!([draws[24], draws[974]])
    };
    json!({"estimate":estimate,"ci95":ci,"families":means.len(),"documents":values.len()})
}
pub(crate) fn difference(
    rows: &[Value],
    a: &BTreeMap<String, Value>,
    b: &BTreeMap<String, Value>,
    kind: &str,
) -> Result<Vec<(String, f64)>> {
    ensure!(
        a.keys().eq(b.keys()) && a.len() == rows.len(),
        "paired population mismatch"
    );
    let mut out = Vec::new();
    for row in rows {
        let id = text(row, "id")?;
        let x = a.get(id).context("prediction missing")?;
        let y = &b[id];
        let value = if kind == "involvement_brier" {
            let target = number(&row["targets"]["origin"])?;
            let t = if target == 0. { 0. } else { 1. };
            (number(&x["ai_confidence_percent"])? / 100. - t).powi(2)
                - (number(&y["ai_confidence_percent"])? / 100. - t).powi(2)
        } else {
            let truth = &row["roles"][kind];
            if truth["present"] != true || truth["known"] != true || !truth["identity"].is_string()
            {
                continue;
            }
            let correct = |p: &Value| -> Result<f64> {
                let scores = p["attribution"][kind]["conditional_named_scores"]
                    .as_object()
                    .context("named scores")?;
                let mut best: Option<(&str, f64)> = None;
                for (name, v) in scores {
                    let score = number(v)?;
                    if best.is_none_or(|(_, b)| score > b) {
                        best = Some((name, score));
                    }
                }
                Ok(f64::from(
                    best.context("empty named scores")?.0 == text(truth, "identity")?,
                ))
            };
            correct(x)? - correct(y)?
        };
        out.push((text(row, "source_group")?.into(), value));
    }
    Ok(out)
}
pub(crate) fn balance_origins(
    rows: &[Value],
    values: &[(String, f64)],
) -> Result<Vec<(String, f64)>> {
    ensure!(
        rows.len() == values.len(),
        "balanced comparison support differs"
    );
    let mut cells = BTreeMap::<(String, u64), (f64, usize)>::new();
    for (row, (family, value)) in rows.iter().zip(values) {
        ensure!(
            text(row, "source_group")? == family,
            "balanced family differs"
        );
        let origin = row["targets"]["origin"]
            .as_u64()
            .context("missing origin")?;
        ensure!(origin < 3, "invalid origin");
        let cell = cells.entry((family.clone(), origin)).or_default();
        cell.0 += value;
        cell.1 += 1;
    }
    Ok(cells
        .into_iter()
        .map(|((g, _), (s, n))| (g, s / n as f64))
        .collect())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paired_family_means_are_not_document_weighted() {
        let result = family_summary(&[("a".into(), 1.), ("a".into(), 1.), ("b".into(), -1.)]);
        assert_eq!(result["estimate"], 0.);
        assert_eq!(result["families"], 2);
        assert!(family_summary(&[])["estimate"].is_null());
    }
    #[test]
    fn paired_balance_uses_equal_origin_mass_and_rejects_missing_labels() {
        let mut rows = vec![json!({"source_group":"work","targets":{"origin":0}})];
        let mut values = vec![("work".into(), 1.)];
        for _ in 0..20 {
            rows.push(json!({"source_group":"work","targets":{"origin":2}}));
            values.push(("work".into(), 0.));
        }
        assert_eq!(
            family_summary(&balance_origins(&rows, &values).unwrap())["estimate"],
            0.5
        );
        rows[0]["targets"]["origin"] = Value::Null;
        assert!(balance_origins(&rows, &values).is_err());
    }
}
