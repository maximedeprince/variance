//! Area under a curve: the total area and the peaks above (or below) a baseline.

use crate::build::{int, num};
use crate::input::xy_sets;
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{ResultBook, ResultTab, ResultValue};
use variance_stats::descriptive::mean;
use variance_stats::smooth::area_under_curve;

// ------------------------------------------------------------------ AUC
/// The options of the analysis *Area Under Curve*.
pub(super) fn auc_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "baseline",
            "Baseline",
            "Options",
            ParamKind::Choice {
                default: "value",
                options: &[
                    ("value", "Y = value below"),
                    ("first", "Mean of the first N points"),
                    ("last", "Mean of the last N points"),
                ],
            },
        ),
        ParamSpec::new(
            "value",
            "Baseline Y",
            "Options",
            ParamKind::Number { default: 0.0, min: -1e300, max: 1e300 },
        ),
        ParamSpec::new(
            "n",
            "N points",
            "Options",
            ParamKind::Integer { default: 3, min: 1, max: 10000 },
        ),
        ParamSpec::new(
            "min_height",
            "Ignore peaks smaller than (% of the largest peak)",
            "Options",
            ParamKind::Number { default: 10.0, min: 0.0, max: 100.0 },
        ),
        ParamSpec::new(
            "min_points",
            "Ignore peaks defined by fewer than N points",
            "Options",
            ParamKind::Integer { default: 1, min: 1, max: 1000 },
        ),
        ParamSpec::new(
            "below",
            "Include peaks below the baseline",
            "Options",
            ParamKind::Bool(false),
        ),
    ]
}

/// Runs the analysis *Area Under Curve*.
pub(super) fn run_auc(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let sets = xy_sets(input.table, &input.datasets, true);
    let mut tab = ResultTab::new("Area under curve", sets.iter().map(|s| s.name.clone()).collect());
    let mut peaks_tab = ResultTab::new(
        "Peaks",
        vec![
            "Start X".into(),
            "End X".into(),
            "Peak X".into(),
            "Peak height".into(),
            "Area".into(),
        ],
    );
    let results: Vec<_> = sets
        .iter()
        .map(|s| {
            let mut idx: Vec<usize> = (0..s.x.len()).collect();
            idx.sort_by(|&a, &b| s.x[a].total_cmp(&s.x[b]));
            let x: Vec<f64> = idx.iter().map(|&i| s.x[i]).collect();
            let y: Vec<f64> = idx.iter().map(|&i| s.y[i]).collect();
            let n = input.params.usize("n", 3).min(y.len()).max(1);
            let base = match input.params.str("baseline", "value") {
                "first" => mean(&y[..n]),
                "last" => mean(&y[y.len() - n..]),
                _ => input.params.f64("value", 0.0),
            };
            (
                base,
                area_under_curve(
                    &x,
                    &y,
                    base,
                    input.params.f64("min_height", 10.0) / 100.0,
                    input.params.usize("min_points", 1),
                    input.params.bool("below", false),
                )
                .ok(),
            )
        })
        .collect();
    tab.row("Baseline", results.iter().map(|r| num(r.0)).collect());
    tab.row(
        "Total Area",
        results
            .iter()
            .map(|r| r.1.as_ref().map_or(ResultValue::Empty, |a| num(a.total_area)))
            .collect(),
    );
    tab.row(
        "Positive area",
        results
            .iter()
            .map(|r| r.1.as_ref().map_or(ResultValue::Empty, |a| num(a.positive_area)))
            .collect(),
    );
    tab.row(
        "Negative area",
        results
            .iter()
            .map(|r| r.1.as_ref().map_or(ResultValue::Empty, |a| num(a.negative_area)))
            .collect(),
    );
    tab.row(
        "Number of peaks",
        results
            .iter()
            .map(|r| r.1.as_ref().map_or(ResultValue::Empty, |a| int(a.peaks.len())))
            .collect(),
    );
    for (s, r) in sets.iter().zip(&results) {
        if let Some(a) = &r.1 {
            peaks_tab.header(s.name.clone());
            for pk in &a.peaks {
                peaks_tab.row(
                    if pk.below { "Peak (below baseline)" } else { "Peak" },
                    vec![
                        num(pk.x_start),
                        num(pk.x_end),
                        num(pk.x_peak),
                        num(pk.height),
                        num(pk.area),
                    ],
                );
            }
        }
    }
    Ok(ResultBook { tabs: vec![tab, peaks_tab], ..Default::default() })
}
