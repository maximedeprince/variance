//! Passing-Bablok nonparametric method-comparison regression with analytical confidence
//! intervals and the cusum test of linearity.

use crate::build::{ci, ci_label, int, num, p, stars, xy_table};
use crate::input::{XySet, xy_sets};
use crate::narrative::Narrative;
use crate::spec::{ParamSpec, confidence_param, read_confidence, read_output};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::format::format_sig;
use variance_core::results::{Curve, OutputTable, ResultBook, ResultTab, ResultValue};
use variance_stats::agreement::{PassingBablok, passing_bablok};

/// The options of the analysis *Passing-Bablok Regression*.
pub(super) fn passing_bablok_params() -> Vec<ParamSpec> {
    vec![confidence_param()]
}

/// Runs the analysis *Passing-Bablok Regression*.
pub(super) fn run_passing_bablok(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let sets = xy_sets(input.table, &input.datasets, false);
    if sets.is_empty() {
        return Err(input_err("Passing-Bablok regression needs at least one XY data set"));
    }
    let mut first_err = None;
    let mut fits = Vec::with_capacity(sets.len());
    for s in &sets {
        match passing_bablok(&s.x, &s.y, conf) {
            Ok(fit) => fits.push(Some(fit)),
            Err(e) => {
                if first_err.is_none() {
                    first_err = Some(e);
                }
                fits.push(None);
            }
        }
    }
    if fits.iter().all(Option::is_none)
        && let Some(e) = first_err
    {
        return Err(e.into());
    }
    let tab = main_tab(&sets, &fits, conf);
    let mut book = ResultBook {
        tabs: vec![tab],
        outputs: vec![residuals_output(input, &sets, &fits)],
        ..Default::default()
    };
    for (s, f) in sets.iter().zip(&fits) {
        let Some(f) = f else { continue };
        let (lo, hi) =
            s.x.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
        book.curves.push(Curve {
            name: format!("{} Passing-Bablok", s.name),
            dataset: Some(s.dataset),
            points: vec![(lo, f.intercept + f.slope * lo), (hi, f.intercept + f.slope * hi)],
            ..Default::default()
        });
    }
    book.tabs.extend(passing_bablok_story(input, &sets, &fits, conf));
    Ok(book)
}

/// Builds the main Passing-Bablok results tab (one column per XY data set).
fn main_tab(sets: &[XySet], fits: &[Option<PassingBablok>], conf: f64) -> ResultTab {
    let mut tab = ResultTab::new("Main results", sets.iter().map(|s| s.name.clone()).collect());
    let row = |f: &dyn Fn(&PassingBablok) -> ResultValue| -> Vec<ResultValue> {
        fits.iter().map(|o| o.as_ref().map_or(ResultValue::Empty, f)).collect()
    };
    tab.header("Fitted parameters");
    tab.row("Slope", row(&|f| num(f.slope)));
    tab.row("Y-intercept", row(&|f| num(f.intercept)));
    tab.row("X-intercept", row(&|f| num(f.x_intercept)));
    tab.header(ci_label(conf));
    tab.row("Slope", row(&|f| ci(f.ci_slope)));
    tab.row("Y-intercept", row(&|f| ci(f.ci_intercept)));
    tab.header("Linearity (cusum test)");
    tab.row("Cusum statistic H", row(&|f| num(f.cusum_h)));
    tab.row("P value", row(&|f| p(f.cusum_p)));
    tab.row("Significance", row(&|f| stars(f.cusum_p)));
    tab.header("Data");
    tab.row("Number of XY pairs", row(&|f| int(f.n)));
    tab.row("Valid pairwise slopes", row(&|f| int(f.n_slopes)));
    tab
}

/// Vertical residuals `y - (intercept + slope * x)` against X, one column per fitted data set.
fn residuals_output(
    input: &AnalysisInput<'_>,
    sets: &[XySet],
    fits: &[Option<PassingBablok>],
) -> OutputTable {
    let mut x_all = Vec::new();
    let mut cols: Vec<(String, Vec<f64>)> = Vec::new();
    for (s, f) in sets.iter().zip(fits) {
        let Some(f) = f else { continue };
        let start = x_all.len();
        let mut col = vec![f64::NAN; start];
        for (&x, &r) in s.x.iter().zip(&f.residuals) {
            x_all.push(x);
            col.push(r);
        }
        for c in &mut cols {
            c.1.resize(x_all.len(), f64::NAN);
        }
        cols.push((format!("{} residuals", s.name), col));
    }
    let x_title = if input.table.x_title.trim().is_empty() { "X" } else { &input.table.x_title };
    OutputTable { name: "Residuals".into(), table: xy_table(x_title, &x_all, &cols) }
}

/// Plain-language narrative: proportional bias (slope vs. 1), constant bias (intercept vs. 0)
/// and linearity (cusum test).
fn passing_bablok_story(
    input: &AnalysisInput<'_>,
    sets: &[XySet],
    fits: &[Option<PassingBablok>],
    conf: f64,
) -> Option<ResultTab> {
    let mut n = Narrative::new(input.params);
    let digits = read_output(input.params).0;
    let f = |v: f64| format_sig(v, digits);
    let level = ci_label(conf).replace(" CI", " confidence interval");
    let many = sets.len() > 1;
    for (s, fit) in sets.iter().zip(fits) {
        let Some(fit) = fit else { continue };
        if many {
            n.question(format!("Do the two methods agree for {}?", s.name));
        } else {
            n.question("Do the two methods agree?");
        }
        let slope_ci = fit.ci_slope;
        if slope_ci.lower.is_finite() && slope_ci.upper.is_finite() {
            let prop = if slope_ci.lower > 1.0 || slope_ci.upper < 1.0 {
                "excludes 1, indicating proportional bias between the methods."
            } else {
                "includes 1, giving no evidence of proportional bias."
            };
            n.say(format!(
                "The Passing-Bablok slope is {} ({level}: {} to {}); the interval {prop}",
                f(fit.slope),
                f(slope_ci.lower),
                f(slope_ci.upper),
            ));
        } else {
            n.say(format!(
                "The Passing-Bablok slope is {} (too few pairs for a finite {level}).",
                f(fit.slope),
            ));
        }
        let int_ci = fit.ci_intercept;
        if int_ci.lower.is_finite() && int_ci.upper.is_finite() {
            let constant = if int_ci.lower > 0.0 || int_ci.upper < 0.0 {
                "excludes 0, indicating constant bias between the methods."
            } else {
                "includes 0, giving no evidence of constant bias."
            };
            n.say(format!(
                "The Y-intercept is {} ({level}: {} to {}); the interval {constant}",
                f(fit.intercept),
                f(int_ci.lower),
                f(int_ci.upper),
            ));
        } else {
            n.say(format!(
                "The Y-intercept is {} (too few pairs for a finite {level}).",
                f(fit.intercept),
            ));
        }
        n.test(
            fit.cusum_p,
            "the relationship between the two methods were linear",
            "a cusum linearity statistic at least this large",
            "The departure from linearity is",
        );
    }
    n.finish()
}
