//! Smoothing curves through XY data: cubic, Akima or smoothing splines, LOWESS, or point to
//! point.

use crate::build::{int, txt, xy_table};
use crate::input::{XySet, xy_sets};
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{Curve, OutputTable, ResultBook, ResultTab};
use variance_core::table::DataTable;
use variance_stats::smooth::{CubicSpline, RegressionSpline, akima, linear_interp, lowess};

// ------------------------------------------------------------------ spline / lowess
/// The options of the analysis *Smoothing Curve (Spline, LOWESS)*.
pub(super) fn spline_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "method",
            "Method",
            "Options",
            ParamKind::Choice {
                default: "cubic",
                options: &[
                    ("cubic", "Cubic spline (natural)"),
                    ("akima", "Akima spline"),
                    ("smoothing", "Smoothing spline (regression spline)"),
                    ("lowess", "LOWESS"),
                    ("segments", "Point to point (straight segments)"),
                ],
            },
        ),
        ParamSpec::new(
            "knots",
            "Number of knots (smoothing spline)",
            "Options",
            ParamKind::Integer { default: 4, min: 1, max: 50 },
        ),
        ParamSpec::new(
            "smoothing",
            "LOWESS smoothing (fraction of points)",
            "Options",
            ParamKind::Number { default: 0.33, min: 0.05, max: 1.0 },
        ),
        ParamSpec::new(
            "points",
            "Points defining the curve",
            "Options",
            ParamKind::Integer { default: 200, min: 10, max: 5000 },
        ),
        ParamSpec::new("table", "Create a table of the curve", "Options", ParamKind::Bool(true)),
    ]
}

/// Runs the analysis *Smoothing Curve (Spline, LOWESS)*.
pub(super) fn run_spline(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let method = input.params.str("method", "cubic").to_string();
    // The smoothing methods use every replicate; the interpolating splines go through the
    // mean of each X.
    let smoothing = method == "lowess" || method == "smoothing";
    let sets = xy_sets(input.table, &input.datasets, !smoothing);
    let n = input.params.usize("points", 200).clamp(10, 5000);
    let mut book = ResultBook::default();
    let asked = input.params.usize("knots", 4);
    let mut tab = ResultTab::new("Summary", vec!["Method".into(), "Points".into()]);
    if method == "smoothing" {
        tab.columns.push("Knots".into());
    }
    let label = match method.as_str() {
        "akima" => "Akima spline",
        "smoothing" => "Smoothing spline (regression spline)",
        "lowess" => "LOWESS",
        "segments" => "Point to point (straight segments)",
        _ => "Cubic spline (natural)",
    };
    // Curve of each data set on its own X range: (name, grid, values).
    let mut curves: Vec<(String, Vec<f64>, Vec<f64>)> = Vec::new();
    let mut failure = None;
    for s in &sets {
        let (xs, ys) = sorted_points(s, smoothing);
        if xs.len() < 2 {
            continue;
        }
        let (lo, hi) = (xs[0], xs[xs.len() - 1]);
        let grid: Vec<f64> = (0..n).map(|i| lo + (hi - lo) * i as f64 / (n - 1) as f64).collect();
        // A data set that cannot be fitted (too few points for the knots…) is reported; the
        // others are kept.
        let (values, knots) = match curve_values(input, &method, (&xs, &ys), &grid) {
            Ok(v) => v,
            Err(e) => {
                book.warnings.push(format!("{}: {e}", s.name));
                failure.get_or_insert(e);
                continue;
            }
        };
        if let Some(used) = knots.filter(|&used| used < asked) {
            book.warnings.push(format!(
                "{}: too few distinct X values for {asked} knots; knots used: {used}",
                s.name
            ));
        }
        let mut cells = vec![txt(label), int(xs.len())];
        cells.extend(knots.map(int));
        tab.row(s.name.clone(), cells);
        book.curves.push(Curve {
            name: format!("{} {method}", s.name),
            dataset: Some(s.dataset),
            points: grid.iter().copied().zip(values.iter().copied()).collect(),
            ..Default::default()
        });
        curves.push((s.name.clone(), grid, values));
    }
    if curves.is_empty()
        && let Some(e) = failure
    {
        return Err(e.into());
    }
    book.tabs.push(tab);
    if input.params.bool("table", true) && !curves.is_empty() {
        book.outputs.push(OutputTable { name: "Curve".into(), table: curve_table(&curves, n) });
    }
    Ok(book)
}

/// The points of a data set in increasing order of X; for an interpolating spline
/// (`smoothing` false), the Y values of a repeated X are averaged.
fn sorted_points(s: &XySet, smoothing: bool) -> (Vec<f64>, Vec<f64>) {
    let mut idx: Vec<usize> = (0..s.x.len()).collect();
    idx.sort_by(|&a, &b| s.x[a].total_cmp(&s.x[b]));
    let xs: Vec<f64> = idx.iter().map(|&i| s.x[i]).collect();
    let ys: Vec<f64> = idx.iter().map(|&i| s.y[i]).collect();
    if smoothing {
        return (xs, ys);
    }
    let mut ux: Vec<f64> = Vec::new();
    let mut uy: Vec<f64> = Vec::new();
    let mut cnt: Vec<f64> = Vec::new();
    for (x, y) in xs.iter().zip(&ys) {
        if ux.last() == Some(x) {
            let k = uy.len() - 1;
            uy[k] += y;
            cnt[k] += 1.0;
        } else {
            ux.push(*x);
            uy.push(*y);
            cnt.push(1.0);
        }
    }
    for (y, c) in uy.iter_mut().zip(&cnt) {
        *y /= c;
    }
    (ux, uy)
}

/// The curve of the `method` through the points `(xs, ys)`, at the X values of `grid`, with the
/// number of knots used by a regression spline.
fn curve_values(
    input: &AnalysisInput<'_>,
    method: &str,
    (xs, ys): (&[f64], &[f64]),
    grid: &[f64],
) -> variance_stats::StatsResult<(Vec<f64>, Option<usize>)> {
    let on_grid = |curve: &dyn Fn(f64) -> f64| grid.iter().map(|&x| curve(x)).collect();
    let values = match method {
        "akima" => akima(xs, ys, grid)?,
        "smoothing" => {
            let spline = RegressionSpline::fit(xs, ys, input.params.usize("knots", 4))?;
            return Ok((on_grid(&|x| spline.eval(x)), Some(spline.knot_count())));
        }
        "lowess" => {
            let sm = lowess(xs, ys, input.params.f64("smoothing", 0.33), 3);
            on_grid(&|x| linear_interp(xs, &sm, x))
        }
        "segments" => on_grid(&|x| linear_interp(xs, ys, x)),
        _ => {
            let spline = CubicSpline::natural(xs, ys)?;
            on_grid(&|x| spline.eval(x))
        }
    };
    Ok((values, None))
}

/// The curves in one table: one X grid of `n` values over the X range of every data set,
/// each column empty outside the range of its data set.
fn curve_table(curves: &[(String, Vec<f64>, Vec<f64>)], n: usize) -> DataTable {
    let lo = curves.iter().map(|c| c.1[0]).fold(f64::INFINITY, f64::min);
    let hi = curves.iter().map(|c| c.1[c.1.len() - 1]).fold(f64::NEG_INFINITY, f64::max);
    let x_common: Vec<f64> = (0..n).map(|i| lo + (hi - lo) * i as f64 / (n - 1) as f64).collect();
    let cols: Vec<(String, Vec<f64>)> = curves
        .iter()
        .map(|(name, grid, values)| {
            let (a, b) = (grid[0], grid[grid.len() - 1]);
            let col = x_common
                .iter()
                .map(|&x| {
                    // Within rounding of the ends of the range.
                    let tol = 1e-12 * (b - a).abs().max(1.0);
                    if x >= a - tol && x <= b + tol {
                        linear_interp(grid, values, x.clamp(a, b))
                    } else {
                        f64::NAN
                    }
                })
                .collect();
            (name.clone(), col)
        })
        .collect();
    xy_table("X", &x_common, &cols)
}
