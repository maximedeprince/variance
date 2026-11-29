//! Curves of the fitted model, with their confidence or prediction bands, and the
//! interpolation of unknown X values from Y.

use super::problem::{GroupFit, point_weight};
use super::{Fitted, Model};
use crate::build::{ci_label, num, txt, xy_table};
use crate::input::unknown_ys;
use variance_core::results::{Curve, OutputTable, ResultBook, ResultTab, ResultValue};
use variance_stats::dist::{Continuous, StudentT};
use variance_stats::nonlin::{FitResult, ParamRef, Weighting};
use variance_stats::roots::brent;

/// Half-width of the confidence (or prediction) band at `x` for data set `k` of a group.
pub(super) fn band_function<'a>(
    model: &'a Model,
    g: &'a GroupFit,
    k: usize,
    r: &'a FitResult,
    confidence: f64,
    prediction: bool,
    weighting: Weighting,
) -> impl Fn(f64) -> f64 + 'a {
    let tcrit = StudentT::new(r.df.max(1.0)).quantile(0.5 + confidence / 2.0);
    let s2 = r.ss / r.df.max(1.0);
    move |x: f64| {
        let p = r.params.len();
        let locals = |theta: &[f64]| -> Vec<f64> {
            g.mapping[k]
                .iter()
                .map(|m| match *m {
                    ParamRef::Free(i) => theta[i],
                    ParamRef::Fixed(v) => v,
                })
                .collect()
        };
        let mut grad = vec![0.0; p];
        for i in 0..p {
            let h = 1e-6 * r.params[i].abs().max(1e-6);
            let mut tp = r.params.clone();
            tp[i] += h;
            let mut tm = r.params.clone();
            tm[i] -= h;
            grad[i] = (model.eq.eval(x, &locals(&tp)) - model.eq.eval(x, &locals(&tm))) / (2.0 * h);
        }
        let mut var = 0.0;
        for a in 0..p {
            for b in 0..p {
                var += grad[a] * r.covariance[(a, b)] * grad[b];
            }
        }
        if prediction {
            // Variance of a new observation: s² divided by the weight of a point at x.
            let yhat = model.eq.eval(x, &locals(&r.params));
            var += s2 / point_weight(weighting, x, yhat, f64::NAN);
        }
        tcrit * var.max(0.0).sqrt()
    }
}

/// Finds x in (an extension of) `[lo, hi]` where `f(x) = 0`.
pub(super) fn solve_in_range(f: &dyn Fn(f64) -> f64, lo: f64, hi: f64) -> Option<f64> {
    let span = (hi - lo).abs().max(1e-12);
    let (a, b) = (lo - 0.1 * span, hi + 0.1 * span);
    let n = 400;
    let mut prev_x = a;
    let mut prev = f(a);
    for i in 1..=n {
        let x = a + (b - a) * i as f64 / n as f64;
        let v = f(x);
        if prev.is_finite() && v.is_finite() && prev * v <= 0.0 {
            return brent(f, prev_x, x, 1e-12, 200);
        }
        prev_x = x;
        prev = v;
    }
    None
}

impl Fitted<'_> {
    /// The curve of each data set over its range of X, with the confidence or prediction
    /// band chosen; the initial values make the curve of a group that was not fitted.
    pub(super) fn add_curves(&self, book: &mut ResultBook) {
        let (model, opts, confidence) = (&self.model, &self.opts, self.confidence);
        let n_pts = self.input.params.usize("curve_points", 150).clamp(10, 5000);
        let bands = self.input.params.str("bands", "none");
        if bands == "prediction" && opts.weighting == Weighting::InvSd2 {
            book.warnings.push(
                "Prediction bands are not drawn with weighting by 1/SD²: the SD of a new point is \
                 unknown."
                    .into(),
            );
        }
        for (s, set) in self.xy.iter().enumerate() {
            let (gi, k) = self.locate(s);
            let g = &self.fits[gi];
            let theta: Vec<f64> = g.result.as_ref().map_or(g.initial.clone(), |r| r.params.clone());
            let locals: Vec<f64> = g.mapping[k]
                .iter()
                .map(|m| match *m {
                    ParamRef::Free(i) => theta[i],
                    ParamRef::Fixed(v) => v,
                })
                .collect();
            let lo = set
                .x
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min)
                .max(if self.rmin.is_finite() { self.rmin } else { f64::NEG_INFINITY });
            let hi = set
                .x
                .iter()
                .copied()
                .fold(f64::NEG_INFINITY, f64::max)
                .min(if self.rmax.is_finite() { self.rmax } else { f64::INFINITY });
            let xs: Vec<f64> =
                (0..n_pts).map(|i| lo + (hi - lo) * i as f64 / (n_pts - 1) as f64).collect();
            let points: Vec<(f64, f64)> = xs
                .iter()
                .map(|&x| (x, model.eq.eval(x, &locals)))
                .filter(|(_, y)| y.is_finite())
                .collect();
            let mut curve = Curve {
                name: format!("{} fit", set.name),
                dataset: Some(set.dataset),
                points,
                ..Default::default()
            };
            if bands != "none"
                && !(bands == "prediction" && opts.weighting == Weighting::InvSd2)
                && let Some(r) = &g.result
            {
                let half = band_function(
                    model,
                    g,
                    k,
                    r,
                    confidence,
                    bands == "prediction",
                    opts.weighting,
                );
                for &(x, y) in &curve.points {
                    let h = half(x);
                    curve.lower.push((x, y - h));
                    curve.upper.push((x, y + h));
                }
            }
            book.curves.push(curve);
        }
    }

    /// The X values of the unknown Y values of each data set, read on its fitted curve, with
    /// their confidence intervals; `None` without interpolation or without unknowns.
    pub(super) fn interpolation_tab(&self) -> Option<ResultTab> {
        if !self.input.params.bool("interpolate", false) {
            return None;
        }
        let (model, confidence, t) = (&self.model, self.confidence, self.input.table);
        let mut itab = ResultTab::new(
            "Interpolated X values",
            vec!["Y".into(), "X".into(), ci_label(confidence)],
        );
        for (s, set) in self.xy.iter().enumerate() {
            let (gi, k) = self.locate(s);
            let g = &self.fits[gi];
            let Some(r) = &g.result else { continue };
            let locals: Vec<f64> = g.mapping[k]
                .iter()
                .map(|m| match *m {
                    ParamRef::Free(i) => r.params[i],
                    ParamRef::Fixed(v) => v,
                })
                .collect();
            let unknowns = unknown_ys(t, set.dataset);
            if unknowns.is_empty() {
                continue;
            }
            itab.header(set.name.clone());
            let lo = set.x.iter().copied().fold(f64::INFINITY, f64::min);
            let hi = set.x.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let half = band_function(model, g, k, r, confidence, false, self.opts.weighting);
            for (row, y) in unknowns {
                let f = |x: f64| model.eq.eval(x, &locals) - y;
                let x = solve_in_range(&f, lo, hi);
                let ci = x.map(|x0| {
                    let a =
                        solve_in_range(&|x: f64| model.eq.eval(x, &locals) + half(x) - y, lo, hi);
                    let b =
                        solve_in_range(&|x: f64| model.eq.eval(x, &locals) - half(x) - y, lo, hi);
                    match (a, b) {
                        (Some(a), Some(b)) => {
                            ResultValue::Interval(a.min(b).min(x0), a.max(b).max(x0))
                        }
                        _ => ResultValue::Interval(f64::NEG_INFINITY, f64::INFINITY),
                    }
                });
                itab.row(
                    t.row_label(row),
                    vec![
                        num(y),
                        x.map_or(txt("Out of range"), num),
                        ci.unwrap_or(ResultValue::Empty),
                    ],
                );
            }
        }
        (!itab.rows.is_empty()).then_some(itab)
    }

    /// The residuals of every data set against X, in an output table (the eliminated
    /// outliers have none); `None` when not asked for or without fit.
    pub(super) fn residuals_output(&self) -> Option<OutputTable> {
        if !self.input.params.bool("residuals_table", true) || self.no_fit {
            return None;
        }
        let mut x_all: Vec<f64> = Vec::new();
        let mut cols: Vec<(String, Vec<f64>)> = Vec::new();
        for (s, set) in self.xy.iter().enumerate() {
            let (gi, k) = self.locate(s);
            let Some(r) = &self.fits[gi].result else { continue };
            let flags = &self.outlier_flags[gi][k];
            let mut col = vec![f64::NAN; x_all.len()];
            let mut ri = 0;
            for (i, &x) in set.x.iter().enumerate() {
                let res = if self.outlier_mode == "eliminate" && flags[i] {
                    f64::NAN
                } else {
                    let v = r.residuals[k].get(ri).copied().unwrap_or(f64::NAN);
                    ri += 1;
                    v
                };
                x_all.push(x);
                for c in &mut cols {
                    c.1.push(f64::NAN);
                }
                col.push(res);
            }
            cols.push((format!("{} residuals", set.name), col));
        }
        let n = x_all.len();
        for c in &mut cols {
            c.1.resize(n, f64::NAN);
        }
        Some(OutputTable { name: "Residuals".into(), table: xy_table("X", &x_all, &cols) })
    }
}
