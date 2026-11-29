//! Savitzky-Golay smoothing, first and second derivatives, and integral of XY data.

use crate::build::{int, txt, xy_table};
use crate::input::xy_sets;
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_stats::descriptive::mean;
use variance_stats::smooth::{cumulative_integral, derivative, savitzky_golay_xy};

// ------------------------------------------------------------------ smooth / differentiate / integrate
/// The options of the analysis *Curve Smoothing, Derivative and Integral*.
pub(super) fn smooth_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "operation",
            "Operation",
            "Options",
            ParamKind::Choice {
                default: "smooth",
                options: &[
                    ("smooth", "Smooth (Savitzky-Golay)"),
                    ("d1", "First derivative"),
                    ("d2", "Second derivative"),
                    ("integral", "Integral"),
                ],
            },
        ),
        ParamSpec::new(
            "neighbors",
            "Neighbors on each side",
            "Options",
            ParamKind::Integer { default: 2, min: 0, max: 50 },
        ),
        ParamSpec::new(
            "order",
            "Degree of the smoothing polynomial",
            "Options",
            ParamKind::Choice {
                default: "2",
                options: &[
                    ("0", "Zero (moving average)"),
                    ("2", "Second"),
                    ("4", "Fourth"),
                    ("6", "Sixth"),
                ],
            },
        ),
        ParamSpec::new(
            "smooth_first",
            "Smooth before differentiating/integrating",
            "Options",
            ParamKind::Bool(false),
        ),
        ParamSpec::new(
            "y0",
            "Integral: Y value at the first X",
            "Options",
            ParamKind::Number { default: 0.0, min: -1e300, max: 1e300 },
        ),
    ]
}

/// Runs the analysis *Curve Smoothing, Derivative and Integral*.
pub(super) fn run_smooth(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let sets = xy_sets(input.table, &input.datasets, true);
    let op = input.params.str("operation", "smooth");
    let half = input.params.usize("neighbors", 2);
    let order: usize = input.params.str("order", "2").parse().unwrap_or(2);
    let mut results: Vec<(String, Vec<f64>, Vec<f64>)> = Vec::new();
    let smoothed = op == "smooth" || input.params.bool("smooth_first", false);
    for s in &sets {
        let mut idx: Vec<usize> = (0..s.x.len()).collect();
        idx.sort_by(|&a, &b| s.x[a].total_cmp(&s.x[b]));
        let x: Vec<f64> = idx.iter().map(|&i| s.x[i]).collect();
        // The curve minus a common value (its first point): smoothing commutes with adding a
        // constant and a derivative does not depend on it, so that values sharing many leading
        // digits (near 1e9) keep their digits, the means of replicates included (each mean
        // rounded near 1e9 used to carry its rounding into the differences).
        let shift = s.y.first().copied().unwrap_or(0.0);
        let shifted = |i: usize| -> f64 {
            match input.table.row_summary(s.dataset, s.rows[i]) {
                Some(sum) if !sum.values.is_empty() => {
                    mean(&sum.values.iter().map(|v| v - shift).collect::<Vec<_>>())
                }
                _ => s.y[i] - shift,
            }
        };
        let mut yd: Vec<f64> = idx.iter().map(|&i| shifted(i)).collect();
        if smoothed {
            yd = savitzky_golay_xy(&x, &yd, half, order);
        }
        let out = match op {
            "d1" => derivative(&x, &yd),
            "d2" => derivative(&x, &derivative(&x, &yd)),
            "integral" => {
                let y: Vec<f64> = if smoothed {
                    yd.iter().map(|v| v + shift).collect()
                } else {
                    idx.iter().map(|&i| s.y[i]).collect()
                };
                cumulative_integral(&x, &y, input.params.f64("y0", 0.0))
            }
            _ => yd.iter().map(|v| v + shift).collect(),
        };
        results.push((s.name.clone(), x, out));
    }
    // The X values of every data set (they may differ from one data set to another).
    let mut x_common: Vec<f64> = results.iter().flat_map(|r| r.1.iter().copied()).collect();
    x_common.sort_by(f64::total_cmp);
    x_common.dedup();
    let cols: Vec<(String, Vec<f64>)> = results
        .iter()
        .map(|(name, x, out)| {
            let col = x_common
                .iter()
                .map(|xc| x.iter().position(|v| v == xc).map_or(f64::NAN, |i| out[i]))
                .collect();
            (name.clone(), col)
        })
        .collect();
    let (label, short) = match op {
        "d1" => ("First derivative", "First derivative"),
        "d2" => ("Second derivative", "Second derivative"),
        "integral" => ("Integral", "Integral"),
        _ => ("Smooth (Savitzky-Golay)", "Smoothed"),
    };
    let mut tab = ResultTab::new("Summary", vec!["Value".into()]);
    tab.row("Operation", vec![txt(label)]).row("Data sets", vec![int(cols.len())]);
    let x_title = if input.table.x_title.is_empty() { "X" } else { input.table.x_title.as_str() };
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable {
            name: format!("{short} {}", input.input_name),
            table: xy_table(x_title, &x_common, &cols),
        }],
        ..Default::default()
    })
}
