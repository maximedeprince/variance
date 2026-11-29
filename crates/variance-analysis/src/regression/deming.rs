//! Deming (Model II) regression, for X and Y both measured with error.

use crate::build::{ci, ci_label, int, num};
use crate::input::xy_sets;
use crate::spec::{ParamKind, ParamSpec, confidence_param, read_confidence};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{Curve, ResultBook, ResultTab, ResultValue};
use variance_stats::linreg::deming;

// ------------------------------------------------------------------ Deming
/// The options of the analysis *Deming Regression*.
pub(super) fn deming_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "errors",
            "Errors",
            "Options",
            ParamKind::Choice {
                default: "equal",
                options: &[
                    ("equal", "X and Y have the same SD of errors"),
                    ("specified", "Enter SD of X and Y errors"),
                ],
            },
        ),
        ParamSpec::new(
            "sd_x",
            "SD of X errors",
            "Options",
            ParamKind::Number { default: 1.0, min: 1e-300, max: 1e300 },
        ),
        ParamSpec::new(
            "sd_y",
            "SD of Y errors",
            "Options",
            ParamKind::Number { default: 1.0, min: 1e-300, max: 1e300 },
        ),
        confidence_param(),
    ]
}

/// Runs the analysis *Deming Regression*.
pub(super) fn run_deming(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let (sx, sy) = if input.params.str("errors", "equal") == "equal" {
        (1.0, 1.0)
    } else {
        (input.params.f64("sd_x", 1.0), input.params.f64("sd_y", 1.0))
    };
    let sets = xy_sets(input.table, &input.datasets, false);
    let mut tab = ResultTab::new("Main results", sets.iter().map(|s| s.name.clone()).collect());
    let fits: Vec<_> = sets.iter().map(|s| deming(&s.x, &s.y, sx, sy, conf).ok()).collect();
    let row = |f: &dyn Fn(&variance_stats::linreg::DemingFit) -> ResultValue| -> Vec<ResultValue> {
        fits.iter().map(|o| o.as_ref().map_or(ResultValue::Empty, f)).collect()
    };
    tab.header("Fitted parameters");
    tab.row("Slope", row(&|f| num(f.slope)));
    tab.row("Y-intercept", row(&|f| num(f.intercept)));
    tab.row("X-intercept", row(&|f| num(f.x_intercept)));
    tab.header("Std. Error (jackknife)");
    tab.row("Slope", row(&|f| num(f.se_slope)));
    tab.row("Y-intercept", row(&|f| num(f.se_intercept)));
    tab.header(ci_label(conf));
    tab.row("Slope", row(&|f| ci(f.ci_slope)));
    tab.row("Y-intercept", row(&|f| ci(f.ci_intercept)));
    tab.row("Number of XY pairs", row(&|f| int(f.n)));
    let mut book = ResultBook { tabs: vec![tab], ..Default::default() };
    for (s, f) in sets.iter().zip(&fits) {
        let Some(f) = f else { continue };
        let (lo, hi) =
            s.x.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
        book.curves.push(Curve {
            name: format!("{} Deming", s.name),
            dataset: Some(s.dataset),
            points: vec![(lo, f.intercept + f.slope * lo), (hi, f.intercept + f.slope * hi)],
            ..Default::default()
        });
    }
    Ok(book)
}
