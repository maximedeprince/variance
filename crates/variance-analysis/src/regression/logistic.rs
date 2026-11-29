//! Simple logistic regression: a binary Y (0 or 1) as a function of X.

use super::glm_warning;
use crate::build::{ci, ci_label, int, num, p, txt, xy_table};
use crate::input::{XySet, xy_sets};
use crate::spec::{ParamKind, ParamSpec, confidence_param, read_confidence};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{Curve, OutputTable, ResultBook, ResultTab, ResultValue};
use variance_stats::logistic::{Family as GlmFamily, GlmFit, design_with_intercept, fit_glm};
use variance_stats::proportion::ProportionCi;
use variance_stats::roc::{Roc, roc};

/// A text cell with the message of an error.
fn txt_of(e: &impl std::fmt::Display) -> ResultValue {
    txt(e.to_string())
}

/// The options of the analysis *Simple Logistic Regression*.
pub(super) fn logistic_simple_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "roc",
            "Report ROC curve and area under the curve",
            "Options",
            ParamKind::Bool(true),
        ),
        confidence_param(),
    ]
}

/// Runs the analysis *Simple Logistic Regression*.
pub(super) fn run_logistic_simple(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let sets = xy_sets(input.table, &input.datasets, false);
    let mut book = ResultBook::default();
    let mut tab = ResultTab::new("Main results", sets.iter().map(|s| s.name.clone()).collect());
    let results: Vec<_> = sets
        .iter()
        .map(|s| {
            fit_glm(
                &design_with_intercept(std::slice::from_ref(&s.x)),
                &s.y,
                GlmFamily::Logistic,
                conf,
            )
        })
        .collect();
    if let Some(Err(e)) = results.iter().find(|r| r.is_err()) {
        if results.iter().all(Result::is_err) {
            return Err(input_err(e.to_string()));
        }
        tab.row(
            "Could not fit",
            results.iter().map(|r| r.as_ref().err().map_or(ResultValue::Empty, txt_of)).collect(),
        );
    }
    let fits: Vec<_> = results.into_iter().map(Result::ok).collect();
    fit_rows(&mut tab, &sets, &fits, conf);
    let rocs = if input.params.bool("roc", true) {
        roc_rows(&mut tab, &sets, &fits, conf)
    } else {
        Vec::new()
    };
    tab.header("Data");
    tab.row("Number of observations", sets.iter().map(|s| int(s.y.len())).collect());
    book.tabs.push(tab);
    book.outputs.extend(roc_curves(&sets, &rocs));
    book.curves.extend(logistic_curves(&sets, &fits));
    Ok(book)
}

/// The fit of each data set: warnings, coefficients with their standard errors and
/// confidence intervals, goodness of fit and likelihood ratio test.
fn fit_rows(tab: &mut ResultTab, sets: &[XySet], fits: &[Option<GlmFit>], conf: f64) {
    let warnings: Vec<ResultValue> = fits
        .iter()
        .map(|o| o.as_ref().and_then(glm_warning).map_or(ResultValue::Empty, txt))
        .collect();
    if warnings.iter().any(|w| !matches!(w, ResultValue::Empty)) {
        tab.row("Warning", warnings);
    }
    let row = |f: &dyn Fn(&GlmFit, usize) -> ResultValue| -> Vec<ResultValue> {
        fits.iter()
            .enumerate()
            .map(|(i, o)| o.as_ref().map_or(ResultValue::Empty, |g| f(g, i)))
            .collect()
    };
    tab.header("Fitted parameters");
    tab.row("β0 (intercept)", row(&|g, _| num(g.coef[0])));
    tab.row("β1 (slope)", row(&|g, _| num(g.coef[1])));
    tab.row("X where Y = 50%", row(&|g, _| num(-g.coef[0] / g.coef[1])));
    tab.row("Odds ratio (per unit X)", row(&|g, _| num(g.exp_coef[1].0)));
    tab.header("Std. Error");
    tab.row("β0", row(&|g, _| num(g.se[0])));
    tab.row("β1", row(&|g, _| num(g.se[1])));
    tab.header(ci_label(conf));
    tab.row("β0", row(&|g, _| ci(g.ci[0])));
    tab.row("β1", row(&|g, _| ci(g.ci[1])));
    tab.row("Odds ratio", row(&|g, _| ci(g.exp_coef[1].1)));
    tab.header("Goodness of fit");
    tab.row("Tjur's R squared", row(&|g, i| num(g.pseudo_r2(&sets[i].y).0)));
    tab.row("Cox-Snell's R squared", row(&|g, i| num(g.pseudo_r2(&sets[i].y).2)));
    tab.row("Deviance", row(&|g, _| num(g.deviance)));
    tab.header("Likelihood ratio test");
    tab.row("Chi-square", row(&|g, _| num(g.lrt.0)));
    tab.row("P value", row(&|g, _| p(g.lrt.2)));
    tab.row("Wald P value (β1)", row(&|g, _| p(g.p[1])));
}

/// The area under the ROC curve of each fit: how well the fitted probabilities separate
/// the zeros from the ones. Returns the ROC curves.
fn roc_rows(
    tab: &mut ResultTab,
    sets: &[XySet],
    fits: &[Option<GlmFit>],
    conf: f64,
) -> Vec<Option<Roc>> {
    let rocs: Vec<Option<Roc>> = sets
        .iter()
        .zip(fits)
        .map(|(s, f)| {
            let g = f.as_ref()?;
            let neg: Vec<f64> =
                (0..s.y.len()).filter(|&k| s.y[k] == 0.0).map(|k| g.fitted[k]).collect();
            let pos: Vec<f64> =
                (0..s.y.len()).filter(|&k| s.y[k] == 1.0).map(|k| g.fitted[k]).collect();
            roc(&neg, &pos, conf, ProportionCi::default()).ok()
        })
        .collect();
    let rrow = |f: &dyn Fn(&Roc) -> ResultValue| -> Vec<ResultValue> {
        rocs.iter().map(|o| o.as_ref().map_or(ResultValue::Empty, f)).collect()
    };
    tab.header("Area under the ROC curve");
    tab.row("Area", rrow(&|r| num(r.auc)));
    tab.row("Std. Error", rrow(&|r| num(r.se)));
    tab.row(ci_label(conf), rrow(&|r| ci(r.ci)));
    tab.row("P value", rrow(&|r| p(r.p)));
    rocs
}

/// The ROC curve of each data set, in tables ready to graph.
fn roc_curves(sets: &[XySet], rocs: &[Option<Roc>]) -> Vec<OutputTable> {
    let mut outputs = Vec::new();
    for (s, r) in sets.iter().zip(rocs) {
        let Some(r) = r else { continue };
        let x: Vec<f64> = r.points.iter().map(|pt| 100.0 * (1.0 - pt.specificity)).collect();
        let sens: Vec<f64> = r.points.iter().map(|pt| 100.0 * pt.sensitivity).collect();
        outputs.push(OutputTable {
            name: format!("ROC curve: {}", s.name),
            table: xy_table("100% - Specificity%", &x, &[("Sensitivity%".into(), sens)]),
        });
    }
    outputs
}

/// The fitted probability of each data set across its range of X.
fn logistic_curves(sets: &[XySet], fits: &[Option<GlmFit>]) -> Vec<Curve> {
    let mut curves = Vec::new();
    for (s, f) in sets.iter().zip(fits) {
        let Some(g) = f else { continue };
        let (lo, hi) =
            s.x.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
        let pts = (0..=100)
            .map(|i| {
                let x = lo + (hi - lo) * i as f64 / 100.0;
                (x, g.predict(&[1.0, x]))
            })
            .collect();
        curves.push(Curve {
            name: format!("{} logistic", s.name),
            dataset: Some(s.dataset),
            points: pts,
            ..Default::default()
        });
    }
    curves
}
