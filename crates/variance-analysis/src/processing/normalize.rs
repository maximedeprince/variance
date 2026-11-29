//! Each data set expressed as a percentage or a fraction of its range.

use super::summary_affine;
use crate::build::num;
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_core::table::CellValue;
use variance_stats::descriptive::mean;

// ------------------------------------------------------------------ normalize
/// The options of the analysis *Normalize*.
pub(super) fn normalize_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec {
            help: "With 100% defined as the sum or the average of all values, 0% is zero: each value becomes a percentage of the total or of the average.",
            ..ParamSpec::new(
                "zero",
                "Define 0% as",
                "Options",
                ParamKind::Choice {
                    default: "smallest",
                    options: &[
                        ("smallest", "Minimum of the data set"),
                        ("first", "First value of the data set"),
                        ("value", "Y = value below"),
                    ],
                },
            )
        }
        .disabled_when(&[("hundred", &["sum", "mean"])]),
        ParamSpec::new(
            "zero_value",
            "0% value",
            "Options",
            ParamKind::Number { default: 0.0, min: -1e300, max: 1e300 },
        )
        .disabled_when(&[("hundred", &["sum", "mean"]), ("zero", &["smallest", "first"])]),
        ParamSpec::new(
            "hundred",
            "Define 100% as",
            "Options",
            ParamKind::Choice {
                default: "largest",
                options: &[
                    ("largest", "Maximum of the data set"),
                    ("last", "Last value of the data set"),
                    ("value", "Y = value below"),
                    ("sum", "Total of the data set"),
                    ("mean", "Mean of the data set"),
                ],
            },
        ),
        ParamSpec::new(
            "hundred_value",
            "100% value",
            "Options",
            ParamKind::Number { default: 100.0, min: -1e300, max: 1e300 },
        )
        .disabled_when(&[("hundred", &["largest", "last", "sum", "mean"])]),
        ParamSpec::new(
            "as_fraction",
            "Present results as fractions (otherwise percentages)",
            "Options",
            ParamKind::Bool(false),
        ),
    ]
}

/// Runs the analysis *Normalize*.
pub(super) fn run_normalize(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let mut out = t.clone();
    out.datasets = input.datasets.iter().map(|&d| t.datasets[d].clone()).collect();
    let scale = if input.params.bool("as_fraction", false) { 1.0 } else { 100.0 };
    let mut tab =
        ResultTab::new("Normalization", out.datasets.iter().map(|d| d.title.clone()).collect());
    let mut zeros = Vec::new();
    let mut hundreds = Vec::new();
    let summary = t.is_summary_format();
    for ds in &mut out.datasets {
        // Values of each row: the mean of a row entered as mean and error, otherwise every
        // replicate.
        let rows: Vec<Vec<f64>> = (0..t.n_rows)
            .map(|r| -> Vec<f64> {
                if summary {
                    ds.subcolumns.first().and_then(|c| c[r].num()).into_iter().collect()
                } else {
                    ds.subcolumns.iter().filter_map(|s| s[r].num()).collect()
                }
            })
            .filter(|v| !v.is_empty())
            .collect();
        let vals: Vec<f64> = rows.iter().flatten().copied().collect();
        let first = rows.first().map_or(f64::NAN, |v| mean(v));
        let last = rows.last().map_or(f64::NAN, |v| mean(v));
        if vals.is_empty() {
            zeros.push(f64::NAN);
            hundreds.push(f64::NAN);
            continue;
        }
        let z = match input.params.str("zero", "smallest") {
            "first" => first,
            "value" => input.params.f64("zero_value", 0.0),
            _ => vals.iter().copied().fold(f64::INFINITY, f64::min),
        };
        let h = match input.params.str("hundred", "largest") {
            "last" => last,
            "value" => input.params.f64("hundred_value", 100.0),
            "sum" => vals.iter().sum::<f64>(),
            "mean" => mean(&vals),
            _ => vals.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        };
        let all_raw = vals.clone();
        let sum_mode = matches!(input.params.str("hundred", "largest"), "sum" | "mean");
        let (z, h) = if sum_mode {
            (
                0.0,
                if input.params.str("hundred", "") == "sum" {
                    all_raw.iter().sum()
                } else {
                    mean(&all_raw)
                },
            )
        } else {
            (z, h)
        };
        if summary {
            let a = scale / (h - z);
            summary_affine(ds, t.y_format, t.n_rows, |_| (a, -z * a));
        } else {
            for sc in &mut ds.subcolumns {
                for c in sc.iter_mut() {
                    if let Some(v) = c.num() {
                        c.value = CellValue::Number(scale * (v - z) / (h - z));
                    }
                }
            }
        }
        zeros.push(z);
        hundreds.push(h);
    }
    tab.row("Zero (0%)", zeros.iter().map(|v| num(*v)).collect());
    tab.row("One hundred (100%)", hundreds.iter().map(|v| num(*v)).collect());
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable { name: format!("Normalized {}", input.input_name), table: out }],
        ..Default::default()
    })
}
