//! Cases from the NIST Statistical Reference Datasets (StRD), with their certified values:
//! a second reference independent of R. Files: `validation/nist/*.dat` (one-way analysis of
//! variance: `SiRstv`, `SmLs01` to `SmLs09`, `AtmWtAg`; linear regression: Norris, and `NoInt1`, `NoInt2`
//! through the origin).

use crate::case::{Case, TableSpec};
use crate::num::Num;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// Numbers of a line (in order).
fn numbers(line: &str) -> Vec<f64> {
    line.split_whitespace().filter_map(|w| w.parse::<f64>().ok()).collect()
}

/// `(first, last)` line numbers (1-based) announced in the header, e.g. "Data (lines 61 to 85)".
fn line_range(lines: &[&str], what: &str) -> Option<(usize, usize)> {
    let l = lines.iter().find(|l| l.trim_start().starts_with(what) && l.contains("(lines"))?;
    let inside = l.split("(lines").nth(1)?;
    let v: Vec<usize> = inside
        .split(|c: char| !c.is_ascii_digit())
        .filter(|w| !w.is_empty())
        .filter_map(|w| w.parse().ok())
        .collect();
    (v.len() >= 2).then(|| (v[0], v[1]))
}

/// Lines belonging to the `Certified Values` block of a NIST StRD file.
fn certified_block<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    match line_range(lines, "Certified Values") {
        Some((a, b)) => lines[a - 1..b.min(lines.len())].to_vec(),
        None => Vec::new(),
    }
}

/// Lines belonging to the `Data` block of a NIST StRD file.
fn data_block<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    match line_range(lines, "Data") {
        Some((a, b)) => lines[a - 1..b.min(lines.len())].to_vec(),
        None => Vec::new(),
    }
}

/// Builds a parameter map from static `(key, value)` pairs.
fn params(items: &[(&str, Value)]) -> BTreeMap<String, Value> {
    items.iter().map(|(k, v)| ((*k).to_string(), v.clone())).collect()
}

/// Parses a one-way ANOVA NIST StRD dataset and its certified F-table quantities.
fn anova_case(name: &str, text: &str) -> Option<Case> {
    let lines: Vec<&str> = text.lines().collect();
    let cert = certified_block(&lines);
    let between =
        cert.iter().find(|l| l.trim_start().starts_with("Between")).map(|l| numbers(l))?;
    let within = cert.iter().find(|l| l.trim_start().starts_with("Within")).map(|l| numbers(l))?;
    let r2 =
        cert.iter().find(|l| l.contains("R-Squared")).and_then(|l| numbers(l).last().copied())?;
    if between.len() < 4 || within.len() < 3 {
        return None;
    }
    let mut groups: BTreeMap<i64, Vec<Option<f64>>> = BTreeMap::new();
    for l in data_block(&lines) {
        let v = numbers(l);
        if v.len() >= 2 {
            groups.entry(v[0] as i64).or_default().push(Some(v[1]));
        }
    }
    let columns: Vec<Vec<Option<f64>>> = groups.into_values().collect();
    let n = between.len();
    let certified: BTreeMap<String, Num> = [
        ("df.between", between[n - 4]),
        ("ss.between", between[n - 3]),
        ("ms.between", between[n - 2]),
        ("f", between[n - 1]),
        ("df.within", within[within.len() - 3]),
        ("ss.within", within[within.len() - 2]),
        ("ms.within", within[within.len() - 1]),
        ("r2", r2),
    ]
    .iter()
    .map(|(k, v)| ((*k).to_string(), Num::Value(*v)))
    .collect();
    Some(Case {
        id: format!("nist-{name}"),
        analysis: "anova1".into(),
        variant: "ordinary (NIST StRD)".into(),
        shape: "certified".into(),
        seed: 0,
        source: format!("NIST:{name}"),
        table: TableSpec::Column { columns, titles: Vec::new() },
        params: params(&[
            ("design", "unpaired".into()),
            ("distribution", "normal".into()),
            ("sd", "equal".into()),
            ("rm_method", "auto".into()),
            ("sphericity", "gg".into()),
            ("comparisons", "none".into()),
            ("control", 0.0.into()),
            ("mc_test", "tukey".into()),
            ("letters", false.into()),
            ("confidence", 95.0.into()),
            ("alpha", 0.05.into()),
        ]),
        certified,
    })
}

/// Parses a simple linear regression NIST StRD dataset and its certified estimates.
fn regression_case(name: &str, text: &str) -> Option<Case> {
    let lines: Vec<&str> = text.lines().collect();
    let cert = certified_block(&lines);
    let coef = |label: &str| -> Option<(f64, f64)> {
        let l = cert.iter().find(|l| l.split_whitespace().next() == Some(label))?;
        let v = numbers(l);
        (v.len() >= 2).then(|| (v[v.len() - 2], v[v.len() - 1]))
    };
    let resid_sd =
        cert.iter().position(|l| l.trim_start().starts_with("Residual")).and_then(|i| {
            cert[i..(i + 2).min(cert.len())].iter().find_map(|l| numbers(l).last().copied())
        })?;
    let r2 = cert.iter().find(|l| l.contains("R-Squared")).and_then(|l| numbers(l).last().copied());
    let (mut x, mut y) = (Vec::new(), Vec::new());
    for l in data_block(&lines) {
        let v = numbers(l);
        if v.len() >= 2 {
            y.push(v[0]);
            x.push(v[1]);
        }
    }
    let b1 = coef("B1")?;
    let b0 = coef("B0");
    let mut certified: BTreeMap<String, Num> = BTreeMap::new();
    certified.insert("slope.A".into(), Num::Value(b1.0));
    certified.insert("se_slope.A".into(), Num::Value(b1.1));
    certified.insert("syx.A".into(), Num::Value(resid_sd));
    let through_origin = b0.is_none();
    if let Some((b, se)) = b0 {
        certified.insert("intercept.A".into(), Num::Value(b));
        certified.insert("se_intercept.A".into(), Num::Value(se));
        // NIST's R² of a model without constant is the uncentered one; Variance's (and the
        // usual) definition is centered: compared only for the model with a constant.
        if let Some(r2) = r2 {
            certified.insert("r2.A".into(), Num::Value(r2));
        }
    }
    let force = if through_origin { "point" } else { "none" };
    Some(Case {
        id: format!("nist-{name}"),
        analysis: "linear".into(),
        variant: if through_origin { "through the origin (NIST StRD)" } else { "free (NIST StRD)" }
            .into(),
        shape: "certified".into(),
        seed: 0,
        source: format!("NIST:{name}"),
        table: TableSpec::Xy {
            x: x.into_iter().map(Some).collect(),
            y: vec![y.into_iter().map(|v| vec![Some(v)]).collect()],
            titles: Vec::new(),
        },
        params: params(&[
            ("interpolate", false.into()),
            ("compare", false.into()),
            ("force", force.into()),
            ("x0", 0.0.into()),
            ("y0", 0.0.into()),
            ("replicates", "each".into()),
            ("runs_test", false.into()),
            ("bands", "none".into()),
            ("residuals_table", false.into()),
            ("confidence", 95.0.into()),
            ("alpha", 0.05.into()),
        ]),
        certified,
    })
}

/// All NIST cases of a folder (files whose procedure is an analysis of variance or a linear
/// least squares regression with one predictor).
pub fn cases(dir: &Path) -> Vec<Case> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map(|r| r.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    files.retain(|p: &std::path::PathBuf| p.extension().is_some_and(|e| e == "dat"));
    files.sort();
    let mut out = Vec::new();
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        let name = f.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let case = if text.contains("Analysis of Variance") && text.contains("Between") {
            anova_case(&name, &text)
        } else {
            regression_case(&name, &text)
        };
        out.extend(case);
    }
    out
}
