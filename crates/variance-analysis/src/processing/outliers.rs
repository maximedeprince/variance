//! Outlier detection: ROUT, Grubbs or iterative Grubbs.

use super::choice_label;
use crate::build::{column_table, int, num, txt};
use crate::input::groups;
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue};
use variance_core::table::Cell;
use variance_stats::outliers::{RoutColumn, grubbs, iterative_grubbs, rout_column_detail};

// ------------------------------------------------------------------ outliers
/// The options of the analysis *Outlier Detection*.
pub(super) fn outlier_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "method",
            "Method",
            "Options",
            ParamKind::Choice {
                default: "rout",
                options: &[
                    ("rout", "ROUT (default)"),
                    ("grubbs", "Grubbs (one outlier)"),
                    ("iterative", "Iterative Grubbs"),
                ],
            },
        ),
        ParamSpec::new(
            "q",
            "ROUT coefficient Q (%)",
            "Options",
            ParamKind::Number { default: 1.0, min: 0.0001, max: 10.0 },
        )
        .disabled_when(&[("method", &["grubbs", "iterative"])]),
        ParamSpec::new(
            "alpha",
            "Grubbs alpha",
            "Options",
            ParamKind::Number { default: 0.05, min: 0.0001, max: 0.5 },
        )
        .disabled_when(&[("method", &["rout"])]),
    ]
}

/// Runs the analysis *Outlier Detection*.
pub(super) fn run_outliers(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let gs = groups(input);
    let method = input.params.str("method", "rout");
    let alpha = input.params.f64("alpha", 0.05);
    let mut tab = ResultTab::new("Outliers", gs.iter().map(|g| g.name.clone()).collect());
    let mut removed: Vec<Vec<usize>> = Vec::new();
    let mut outs = Vec::new();
    let mut tests = Vec::new();
    let mut routs: Vec<Option<RoutColumn>> = Vec::new();
    for g in &gs {
        let (idx, test) = match method {
            "grubbs" => {
                let r = grubbs(&g.values, alpha);
                (r.as_ref().filter(|r| r.is_outlier).map(|r| vec![r.index]).unwrap_or_default(), r)
            }
            "iterative" => (iterative_grubbs(&g.values, alpha), None),
            _ => {
                let r = rout_column_detail(&g.values, input.params.f64("q", 1.0) / 100.0);
                let idx = r.as_ref().map(|r| r.outliers.clone()).unwrap_or_default();
                routs.push(r);
                (idx, None)
            }
        };
        outs.push((g.name.clone(), idx.iter().map(|&i| g.values[i]).collect::<Vec<_>>()));
        removed.push(idx);
        tests.push(test);
    }
    let specs = outlier_params();
    tab.row("Method", gs.iter().map(|_| txt(choice_label(&specs, "method", method))).collect());
    tab.row("Number of values", gs.iter().map(|g| int(g.values.len())).collect());
    tab.row("Outliers found", removed.iter().map(|c| int(c.len())).collect());
    tab.row(
        "Outlier values",
        outs.iter()
            .map(|(_, v)| {
                txt(v
                    .iter()
                    .map(|x| variance_core::format::format_general(*x))
                    .collect::<Vec<_>>()
                    .join(", "))
            })
            .collect(),
    );
    if !routs.is_empty() {
        // The quantities of the ROUT decision: the residuals are the distances to the robust
        // center, the most extreme one has the smallest P.
        let detail = |f: &dyn Fn(&RoutColumn) -> Option<ResultValue>| -> Vec<ResultValue> {
            routs.iter().map(|r| r.as_ref().and_then(f).unwrap_or(ResultValue::Empty)).collect()
        };
        tab.row("Robust center", detail(&|r| Some(num(r.center))));
        tab.row(
            "RSDR (robust SD of residuals)",
            detail(&|r| (r.decision.rsdr > 0.0).then(|| num(r.decision.rsdr))),
        );
        tab.row(
            "P (most extreme value)",
            detail(&|r| {
                let p =
                    r.decision.p.iter().copied().filter(|p| p.is_finite()).fold(f64::NAN, f64::min);
                p.is_finite().then_some(ResultValue::P(p))
            }),
        );
    }
    if method == "grubbs" {
        tab.row(
            "G (most extreme value)",
            tests.iter().map(|r| r.as_ref().map_or(ResultValue::Empty, |r| num(r.g))).collect(),
        );
        tab.row(
            format!("Critical G (alpha = {alpha})"),
            tests
                .iter()
                .map(|r| r.as_ref().map_or(ResultValue::Empty, |r| num(r.critical)))
                .collect(),
        );
    }
    // Cleaned data: the data sets with the outliers removed, every value staying in its row
    // (values are numbered row by row, as in `dataset_values`).
    let mut cleaned = t.clone();
    cleaned.datasets = gs.iter().map(|g| t.datasets[g.dataset].clone()).collect();
    for (ds, idx) in cleaned.datasets.iter_mut().zip(&removed) {
        let mut k = 0;
        for r in 0..t.n_rows {
            for sc in &mut ds.subcolumns {
                if sc[r].num().is_some() {
                    if idx.contains(&k) {
                        sc[r] = Cell::default();
                    }
                    k += 1;
                }
            }
        }
    }
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![
            OutputTable { name: "Cleaned data".into(), table: cleaned },
            OutputTable { name: "Outliers".into(), table: column_table(&outs) },
        ],
        ..Default::default()
    })
}
