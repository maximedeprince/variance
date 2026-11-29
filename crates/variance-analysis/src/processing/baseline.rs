//! Subtracting (or dividing by) a baseline column or rows.

use super::{choice_label, summary_affine};
use crate::build::{num, txt};
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_core::table::CellValue;
use variance_stats::descriptive::mean;

// ------------------------------------------------------------------ baseline
/// The options of the analysis *Baseline Subtraction and Column Arithmetic*.
pub(super) fn baseline_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "baseline",
            "Baseline",
            "Options",
            ParamKind::Choice {
                default: "column",
                options: &[
                    ("column", "A data set (column) is the baseline"),
                    ("first_row", "First row"),
                    ("last_row", "Last row"),
                    ("first_rows", "Mean of the first N rows"),
                    ("last_rows", "Mean of the last N rows"),
                ],
            },
        ),
        ParamSpec::new("column", "Baseline data set", "Options", ParamKind::Dataset(0)),
        ParamSpec::new(
            "n_rows",
            "N rows",
            "Options",
            ParamKind::Integer { default: 3, min: 1, max: 10000 },
        ),
        ParamSpec::new(
            "calc",
            "Calculate",
            "Options",
            ParamKind::Choice {
                default: "difference",
                options: &[
                    ("difference", "Difference (value - baseline)"),
                    ("ratio", "Ratio (value / baseline)"),
                    ("percent", "Percentage (100 * value / baseline)"),
                    ("percent_diff", "Percent change (100 × (value − baseline) / baseline)"),
                    ("sum", "Sum (value + baseline)"),
                    ("product", "Product"),
                ],
            },
        ),
    ]
}

/// Runs the analysis *Baseline Subtraction and Column Arithmetic*.
pub(super) fn run_baseline(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let mode = input.params.str("baseline", "column");
    let calc = input.params.str("calc", "difference");
    let base_ds = crate::input::dataset_param(input, "column", 0);
    let n = input.params.usize("n_rows", 3).max(1);
    let used = t.used_rows();
    let mut out = t.clone();
    let targets: Vec<usize> =
        input.datasets.iter().copied().filter(|&d| mode != "column" || d != base_ds).collect();
    out.datasets = targets.iter().map(|&d| t.datasets[d].clone()).collect();
    let mut bases: Vec<(String, f64)> = Vec::new();
    for (i, &d) in targets.iter().enumerate() {
        let row_base: f64 = match mode {
            "first_row" => crate::input::row_value(t, d, 0).unwrap_or(f64::NAN),
            "last_row" => crate::input::row_value(t, d, used.saturating_sub(1)).unwrap_or(f64::NAN),
            "first_rows" => mean(
                &(0..n.min(used))
                    .filter_map(|r| crate::input::row_value(t, d, r))
                    .collect::<Vec<_>>(),
            ),
            "last_rows" => mean(
                &(used.saturating_sub(n)..used)
                    .filter_map(|r| crate::input::row_value(t, d, r))
                    .collect::<Vec<_>>(),
            ),
            _ => f64::NAN,
        };
        if mode != "column" {
            bases.push((t.datasets[d].title.clone(), row_base));
        }
        if t.is_summary_format() {
            // Means and errors: the baseline (a mean) is treated as a constant.
            summary_affine(&mut out.datasets[i], t.y_format, t.n_rows, |r| {
                let b = if mode == "column" {
                    crate::input::row_value(t, base_ds, r).unwrap_or(f64::NAN)
                } else {
                    row_base
                };
                match calc {
                    "ratio" => (1.0 / b, 0.0),
                    "percent" => (100.0 / b, 0.0),
                    "percent_diff" => (100.0 / b, -100.0),
                    "sum" => (1.0, b),
                    "product" => (b, 0.0),
                    _ => (1.0, -b),
                }
            });
            continue;
        }
        for (s, sc) in out.datasets[i].subcolumns.iter_mut().enumerate() {
            for r in 0..t.n_rows {
                let Some(v) = sc[r].num() else { continue };
                let b = if mode == "column" {
                    t.value(base_ds, s.min(t.datasets[base_ds].subcolumns.len() - 1), r)
                        .or_else(|| crate::input::row_value(t, base_ds, r))
                        .unwrap_or(f64::NAN)
                } else {
                    row_base
                };
                let res = match calc {
                    "ratio" => v / b,
                    "percent" => 100.0 * v / b,
                    "percent_diff" => 100.0 * (v - b) / b,
                    "sum" => v + b,
                    "product" => v * b,
                    _ => v - b,
                };
                sc[r].value =
                    if res.is_finite() { CellValue::Number(res) } else { CellValue::Empty };
            }
        }
    }
    let specs = baseline_params();
    let mut tab = ResultTab::new("Baseline", vec!["Value".into()]);
    tab.row("Baseline", vec![txt(choice_label(&specs, "baseline", mode))])
        .row("Calculation", vec![txt(choice_label(&specs, "calc", calc))]);
    if mode == "column" {
        tab.row("Baseline data set", vec![txt(t.datasets[base_ds].title.clone())]);
    } else {
        for (name, b) in &bases {
            tab.row(format!("Baseline of {name}"), vec![num(*b)]);
        }
    }
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable {
            name: format!("Baseline-corrected {}", input.input_name),
            table: out,
        }],
        ..Default::default()
    })
}
