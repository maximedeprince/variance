//! Thinning out rows: keeping a range of X, or averaging groups of consecutive rows.

use crate::build::{int, xy_table};
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_stats::descriptive::mean;

// ------------------------------------------------------------------ prune
/// The options of the analysis *Thin Out Rows*.
pub(super) fn prune_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "mode",
            "Method",
            "Options",
            ParamKind::Choice {
                default: "range",
                options: &[
                    ("range", "Exclude rows outside a range of X"),
                    ("average", "Sort by X and average every K rows"),
                ],
            },
        ),
        ParamSpec::new("x_min", "Keep rows with X ≥", "Options", ParamKind::Text("")),
        ParamSpec::new("x_max", "Keep rows with X ≤", "Options", ParamKind::Text("")),
        ParamSpec::new(
            "k",
            "K (rows to average)",
            "Options",
            ParamKind::Integer { default: 2, min: 2, max: 1000 },
        ),
    ]
}

/// Runs the analysis *Thin Out Rows*.
pub(super) fn run_prune(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let sets = crate::input::xy_sets(t, &input.datasets, true);
    let mut rows: Vec<usize> = (0..t.n_rows).filter(|&r| t.x_value(r).is_some()).collect();
    rows.sort_by(|&a, &b| t.x_value(a).unwrap_or(0.0).total_cmp(&t.x_value(b).unwrap_or(0.0)));
    let (x, cols): (Vec<f64>, Vec<(String, Vec<f64>)>) =
        if input.params.str("mode", "range") == "average" {
            let k = input.params.usize("k", 2).max(2);
            let chunks: Vec<&[usize]> = rows.chunks(k).collect();
            let x: Vec<f64> = chunks
                .iter()
                .map(|c| mean(&c.iter().filter_map(|&r| t.x_value(r)).collect::<Vec<_>>()))
                .collect();
            let cols = sets
                .iter()
                .map(|s| {
                    (
                        s.name.clone(),
                        chunks
                            .iter()
                            .map(|c| {
                                let v: Vec<f64> = c
                                    .iter()
                                    .filter_map(|&r| crate::input::row_value(t, s.dataset, r))
                                    .collect();
                                if v.is_empty() { f64::NAN } else { mean(&v) }
                            })
                            .collect(),
                    )
                })
                .collect();
            (x, cols)
        } else {
            let lo = variance_core::table::parse_number(input.params.str("x_min", ""))
                .unwrap_or(f64::NEG_INFINITY);
            let hi = variance_core::table::parse_number(input.params.str("x_max", ""))
                .unwrap_or(f64::INFINITY);
            let kept: Vec<usize> = rows
                .into_iter()
                .filter(|&r| t.x_value(r).is_some_and(|x| x >= lo && x <= hi))
                .collect();
            let x = kept.iter().filter_map(|&r| t.x_value(r)).collect();
            let cols = sets
                .iter()
                .map(|s| {
                    (
                        s.name.clone(),
                        kept.iter()
                            .map(|&r| crate::input::row_value(t, s.dataset, r).unwrap_or(f64::NAN))
                            .collect(),
                    )
                })
                .collect();
            (x, cols)
        };
    let mut tab = ResultTab::new("Thin out rows", vec!["Value".into()]);
    tab.row("Rows in result", vec![int(x.len())]);
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable {
            name: format!("Pruned {}", input.input_name),
            table: xy_table(&t.x_title, &x, &cols),
        }],
        ..Default::default()
    })
}
