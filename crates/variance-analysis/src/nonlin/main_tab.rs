//! The main results tab of a nonlinear regression: the fitted parameters and the values
//! derived from them, their standard errors and confidence intervals, the goodness of fit,
//! the diagnostics chosen and the flags.

use super::Fitted;
use super::diagnostics::{breusch_pagan, hougaard};
use super::problem::GroupFit;
use crate::build::{ci_label, int, num, p, txt};
use variance_core::results::{ResultTab, ResultValue};
use variance_expr::Program;
use variance_stats::linreg::runs_test;
use variance_stats::nonlin::{self, FitResult, ParamRef, Weighting};
use variance_stats::normality::dagostino_pearson;

/// A value derived from the parameters by the library equation (EC50 from `LogEC50`, half-life
/// from K…): its name and its expression.
type Derived = (&'static str, Program);

impl Fitted<'_> {
    /// The main results tab: one column per data set.
    pub(super) fn main_tab(&self) -> ResultTab {
        let mut tab = ResultTab::new("Main results", self.titles());
        let derived: Vec<Derived> = self.model.lib.map_or(Vec::new(), |l| {
            l.derived
                .iter()
                .filter_map(|(n, d)| Program::compile_expression(d, &[]).ok().map(|p| (*n, p)))
                .collect()
        });
        self.parameter_rows(&mut tab, &derived);
        if !self.no_fit {
            self.uncertainty_rows(&mut tab, &derived);
            self.goodness_rows(&mut tab);
            self.diagnostic_rows(&mut tab);
            self.flag_row(&mut tab);
        }
        tab
    }

    /// The model, the fitted parameters (a constant shown as "= value") and the derived
    /// values.
    fn parameter_rows(&self, tab: &mut ResultTab, derived: &[Derived]) {
        let fits = &self.fits;
        tab.row(&self.model.name, vec![]);
        tab.header("Fitted parameters");
        for (j, name) in self.names.iter().enumerate() {
            let cells = (0..self.xy.len())
                .map(|s| {
                    let (gi, k) = self.locate(s);
                    let (free, v) = fits[gi].param(k, j);
                    if free.is_none() {
                        txt(format!("= {}", variance_core::format::format_sig(v, 6)))
                    } else if fits[gi].result.is_none() && !self.no_fit {
                        ResultValue::Empty
                    } else {
                        num(v)
                    }
                })
                .collect();
            tab.row(name.clone(), cells);
        }
        for (n, prog) in derived {
            let cells = (0..self.xy.len())
                .map(|s| {
                    let (gi, k) = self.locate(s);
                    num(self.derived_value(prog, gi, k, None))
                })
                .collect();
            tab.row(*n, cells);
        }
    }

    /// Standard errors and confidence intervals of the parameters, and the intervals of the
    /// derived values that depend on a single free parameter.
    fn uncertainty_rows(&self, tab: &mut ResultTab, derived: &[Derived]) {
        let fits = &self.fits;
        tab.header("Std. Error");
        for (j, name) in self.names.iter().enumerate() {
            let cells = (0..self.xy.len())
                .map(|s| {
                    let (gi, k) = self.locate(s);
                    match (fits[gi].mapping[k][j], &fits[gi].result) {
                        (ParamRef::Free(i), Some(r)) => num(r.se[i]),
                        _ => ResultValue::Empty,
                    }
                })
                .collect();
            tab.row(name.clone(), cells);
        }
        let ci_kind = if self.input.params.str("ci_method", "profile") == "profile" {
            "profile likelihood"
        } else {
            "asymptotic"
        };
        tab.header(format!("{} ({ci_kind})", ci_label(self.confidence)));
        for (j, name) in self.names.iter().enumerate() {
            let cells = (0..self.xy.len())
                .map(|s| {
                    let (gi, k) = self.locate(s);
                    match (fits[gi].mapping[k][j], &fits[gi].result) {
                        (ParamRef::Free(i), Some(_)) => {
                            let (a, b) = self.param_ci(gi, i);
                            ResultValue::Interval(a, b)
                        }
                        _ => ResultValue::Empty,
                    }
                })
                .collect();
            tab.row(name.clone(), cells);
        }
        for (n, prog) in derived {
            let cells = (0..self.xy.len())
                .map(|s| {
                    let (gi, k) = self.locate(s);
                    if fits[gi].result.is_none() {
                        return ResultValue::Empty;
                    }
                    let frees: Vec<usize> = prog
                        .parameters()
                        .iter()
                        .filter_map(|pn| self.model.eq.parameter_index(pn))
                        .filter_map(|j| match fits[gi].mapping[k][j] {
                            ParamRef::Free(i) => Some(i),
                            ParamRef::Fixed(_) => None,
                        })
                        .collect();
                    if frees.len() != 1 {
                        return ResultValue::Empty;
                    }
                    let (a, b) = self.param_ci(gi, frees[0]);
                    let (u, v) = (
                        self.derived_value(prog, gi, k, Some((frees[0], a))),
                        self.derived_value(prog, gi, k, Some((frees[0], b))),
                    );
                    ResultValue::Interval(u.min(v), u.max(v))
                })
                .collect();
            tab.row(*n, cells);
        }
    }

    /// Goodness of fit, numbers of points and outliers, and the status of each fit.
    fn goodness_rows(&self, tab: &mut ResultTab) {
        tab.header("Goodness of Fit");
        tab.row("Degrees of Freedom", self.per_set(&|_, r, _, _| num(r.df)));
        tab.row(
            "R squared",
            self.per_set(&|_, r, k, s| {
                let set = &self.xy_fit[s];
                let res = &r.residuals[k];
                let ym = set.y.iter().sum::<f64>() / set.y.len() as f64;
                let sst: f64 = set.y.iter().map(|y| (y - ym).powi(2)).sum();
                let sse: f64 = res.iter().map(|e| e * e).sum();
                num(1.0 - sse / sst)
            }),
        );
        tab.row("Sum of Squares", self.per_set(&|_, r, _, _| num(r.ss)));
        tab.row("Sy.x", self.per_set(&|_, r, _, _| num(r.syx())));
        tab.row("RMSE", self.per_set(&|_, r, _, _| num((r.ss / r.n as f64).sqrt())));
        tab.row("AICc", self.per_set(&|_, r, _, _| num(nonlin::aicc(r.ss, r.n, r.params.len()))));
        tab.header("Number of points");
        tab.row(
            "X values",
            (0..self.xy.len())
                .map(|s| {
                    let mut v = self.xy[s].x.clone();
                    v.sort_by(f64::total_cmp);
                    v.dedup();
                    int(v.len())
                })
                .collect(),
        );
        tab.row(
            "Y values analyzed",
            (0..self.xy.len())
                .map(|s| {
                    let (gi, k) = self.locate(s);
                    let out = self.outlier_count(gi, k);
                    int(self.xy[s].y.len() - if self.outlier_mode == "eliminate" { out } else { 0 })
                })
                .collect(),
        );
        if self.outlier_mode != "none" {
            tab.row(
                "# outliers",
                (0..self.xy.len())
                    .map(|s| {
                        let (gi, k) = self.locate(s);
                        int(self.outlier_count(gi, k))
                    })
                    .collect(),
            );
        }
        tab.row("Status", self.per_set(&|_, r, _, _| txt(r.status.label())));
    }

    /// The tests of the residuals chosen in the Diagnostics tab, Hougaard's skewness and the
    /// dependency of the parameters.
    fn diagnostic_rows(&self, tab: &mut ResultTab) {
        let params = self.input.params;
        let xy_fit = &self.xy_fit;
        if params.bool("runs_test", false)
            || params.bool("normality", false)
            || params.bool("replicates_test", false)
            || params.bool("homoscedasticity", false)
        {
            tab.header("Diagnostics");
        }
        if params.bool("homoscedasticity", false) {
            tab.row(
                "Homoscedasticity P (Breusch-Pagan)",
                self.per_set(&|_, r, k, s| {
                    let set = &xy_fit[s];
                    let res = &r.residuals[k];
                    let fitted: Vec<f64> = set.y.iter().zip(res).map(|(y, e)| y - e).collect();
                    breusch_pagan(&fitted, res).map_or(txt("Too few values"), p)
                }),
            );
        }
        if params.bool("runs_test", false) {
            tab.row(
                "Runs test P value",
                self.per_set(&|_, r, k, s| {
                    let mut idx: Vec<usize> =
                        (0..xy_fit[s].x.len().min(r.residuals[k].len())).collect();
                    idx.sort_by(|&a, &b| xy_fit[s].x[a].total_cmp(&xy_fit[s].x[b]));
                    let res: Vec<f64> = idx.iter().map(|&i| r.residuals[k][i]).collect();
                    runs_test(&res).map_or(ResultValue::Empty, |rt| p(rt.p))
                }),
            );
        }
        if params.bool("normality", false) {
            tab.row(
                "Residuals normality P (D'Agostino-Pearson)",
                self.per_set(&|_, r, k, _| {
                    dagostino_pearson(&r.residuals[k]).map_or(txt("Too few values"), |t| p(t.p))
                }),
            );
        }
        if params.bool("replicates_test", false) {
            tab.row(
                "Replicates test P (lack of fit)",
                self.per_set(&|g, r, k, s| {
                    if self.opts.weighting != Weighting::None {
                        return txt("Not available with weighting");
                    }
                    let set = &xy_fit[s];
                    let mut groups: Vec<(f64, Vec<f64>)> = Vec::new();
                    for (i, &x) in set.x.iter().enumerate().take(r.residuals[k].len()) {
                        match groups.iter_mut().find(|(gx, _)| *gx == x) {
                            Some((_, v)) => v.push(set.y[i]),
                            None => groups.push((x, vec![set.y[i]])),
                        }
                    }
                    let gs: Vec<Vec<f64>> = groups.into_iter().map(|g| g.1).collect();
                    // This data set's residual sum of squares and parameters (a global
                    // fit pools several data sets).
                    let ss: f64 = r.residuals[k].iter().map(|e| e * e).sum();
                    let np = g.mapping[k].iter().filter(|m| matches!(m, ParamRef::Free(_))).count();
                    nonlin::replicates_test(&gs, ss, np)
                        .map_or(txt("No replicates"), |(_, _, _, pv)| p(pv))
                }),
            );
        }
        if params.bool("hougaard", false) {
            let skews: Vec<Option<Vec<f64>>> = self
                .fits
                .iter()
                .map(|g| {
                    g.result
                        .as_ref()
                        .and_then(|r| hougaard(&self.model, g, xy_fit, r, self.opts.weighting))
                })
                .collect();
            tab.header("Hougaard's skewness");
            self.free_parameter_rows(tab, &|gi, i| skews[gi].as_ref().map(|g| num(g[i])));
            tab.row("Interpretation", vec![txt("|g| < 0.1: nearly linear; 0.1–0.25: reasonable; > 0.25: prefer profile-likelihood CIs; > 1: very nonlinear")]);
        }
        if params.bool("dependency", false) {
            tab.header("Dependency");
            self.free_parameter_rows(tab, &|gi, i| {
                self.fits[gi]
                    .result
                    .as_ref()
                    .map(|r| r.dependency.get(i).map_or(ResultValue::Empty, |d| num(*d)))
            });
        }
    }

    /// One row per parameter: `cell(group, free parameter)` for the free parameters of the
    /// fitted groups, empty elsewhere.
    fn free_parameter_rows(
        &self,
        tab: &mut ResultTab,
        cell: &dyn Fn(usize, usize) -> Option<ResultValue>,
    ) {
        for (j, name) in self.names.iter().enumerate() {
            let cells = (0..self.xy.len())
                .map(|s| {
                    let (gi, k) = self.locate(s);
                    match self.fits[gi].mapping[k][j] {
                        ParamRef::Free(i) => cell(gi, i).unwrap_or(ResultValue::Empty),
                        ParamRef::Fixed(_) => ResultValue::Empty,
                    }
                })
                .collect();
            tab.row(name.clone(), cells);
        }
    }

    /// The fits flagged by the criteria of the Flag tab, with the reasons.
    fn flag_row(&self, tab: &mut ResultTab) {
        let params = self.input.params;
        let flag_r2 = params.f64("flag_r2", 0.0);
        let flag_points = params.usize("flag_points", 0);
        let flag_dep = params.f64("flag_dependency", 0.0);
        let flag_norm = params.bool("flag_normality", false);
        let flag_runs = params.bool("flag_runs", false);
        let flag_out = params.usize("flag_outliers", 0);
        let flag_alpha = params.f64("flag_alpha", 0.05);
        if !(flag_r2 > 0.0
            || flag_points > 0
            || flag_dep > 0.0
            || flag_norm
            || flag_runs
            || flag_out > 0)
        {
            return;
        }
        tab.header("Flags");
        let cells = (0..self.xy.len())
            .map(|s| {
                let (gi, k) = self.locate(s);
                let Some(r) = self.fits[gi].result.as_ref() else { return txt("Not fitted") };
                let set = &self.xy_fit[s];
                let res = &r.residuals[k];
                let mut reasons: Vec<String> = Vec::new();
                let ym = set.y.iter().sum::<f64>() / set.y.len().max(1) as f64;
                let sst: f64 = set.y.iter().map(|y| (y - ym).powi(2)).sum();
                let r2 = 1.0 - res.iter().map(|e| e * e).sum::<f64>() / sst;
                if flag_r2 > 0.0 && r2 < flag_r2 {
                    reasons.push(format!("R² < {flag_r2}"));
                }
                if flag_points > 0 && set.y.len() < flag_points {
                    reasons.push(format!("fewer than {flag_points} points"));
                }
                if flag_dep > 0.0 && r.dependency.iter().any(|d| *d > flag_dep) {
                    reasons.push(format!("dependency > {flag_dep}"));
                }
                if flag_norm && dagostino_pearson(res).is_ok_and(|t| t.p < flag_alpha) {
                    reasons.push("residuals not normal".into());
                }
                if flag_runs {
                    let mut idx: Vec<usize> = (0..set.x.len().min(res.len())).collect();
                    idx.sort_by(|&a, &b| set.x[a].total_cmp(&set.x[b]));
                    let sorted: Vec<f64> = idx.iter().map(|&i| res[i]).collect();
                    if runs_test(&sorted).is_some_and(|rt| rt.p < flag_alpha) {
                        reasons.push("runs test failed".into());
                    }
                }
                let outliers = self.outlier_count(gi, k);
                if flag_out > 0 && outliers > flag_out {
                    reasons.push(format!("more than {flag_out} outliers"));
                }
                if reasons.is_empty() {
                    txt("No")
                } else {
                    txt(format!("Yes: {}", reasons.join("; ")))
                }
            })
            .collect();
        tab.row("Flagged?", cells);
    }

    /// A derived value for data set `k` of group `gi`, with one free parameter replaced by
    /// another value when `over` is `Some((parameter, value))` (the ends of its interval).
    fn derived_value(
        &self,
        prog: &Program,
        gi: usize,
        k: usize,
        over: Option<(usize, f64)>,
    ) -> f64 {
        let vals: Vec<f64> = prog
            .parameters()
            .iter()
            .map(|pn| {
                let j = self.model.eq.parameter_index(pn).unwrap_or(0);
                match (self.fits[gi].mapping[k][j], over) {
                    (ParamRef::Free(i), Some((oi, ov))) if i == oi => ov,
                    _ => self.fits[gi].param(k, j).1,
                }
            })
            .collect();
        prog.eval(&[], &vals)
    }

    /// Confidence interval of free parameter `i` of group `gi`: the profile-likelihood
    /// interval when it was computed (an unknown bound is infinite), the asymptotic one
    /// otherwise. The group must have been fitted.
    fn param_ci(&self, gi: usize, i: usize) -> (f64, f64) {
        let g = &self.fits[gi];
        let r = g.result.as_ref().expect("fit");
        if let Some((lo, hi)) = g.profile.get(i) {
            (lo.unwrap_or(f64::NEG_INFINITY), hi.unwrap_or(f64::INFINITY))
        } else {
            let c = r.asymptotic_ci(i, self.confidence);
            (c.lower, c.upper)
        }
    }

    /// One cell per data set: `f(group, fit, position in the group, data set)`, empty for a
    /// data set whose group was not fitted.
    fn per_set(
        &self,
        f: &dyn Fn(&GroupFit, &FitResult, usize, usize) -> ResultValue,
    ) -> Vec<ResultValue> {
        (0..self.xy.len())
            .map(|s| {
                let (gi, k) = self.locate(s);
                self.fits[gi]
                    .result
                    .as_ref()
                    .map_or(ResultValue::Empty, |r| f(&self.fits[gi], r, k, s))
            })
            .collect()
    }
}
