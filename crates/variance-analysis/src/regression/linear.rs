//! Simple linear regression: a straight line, with the comparison of slopes and intercepts
//! and the runs test.

use crate::build::{ci, ci_label, int, num, p, txt, xy_table};
use crate::input::{XySet, unknown_ys, xy_sets};
use crate::spec::{ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{Curve, OutputTable, ResultBook, ResultTab, ResultValue};
use variance_stats::linreg::{
    LineComparison, LineConstraint, LinearFit, compare_lines, linear, runs_test,
};

// ------------------------------------------------------------------ linear
/// The options of the analysis *Simple Linear Regression*.
pub(super) fn linear_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "interpolate",
            "Interpolate the unknowns on the standard curve",
            "Options",
            ParamKind::Bool(false),
        ),
        ParamSpec::new(
            "compare",
            "Compare the slopes and the intercepts",
            "Options",
            ParamKind::Bool(true),
        ),
        ParamSpec::new(
            "force",
            "Constrain",
            "Options",
            ParamKind::Choice {
                default: "none",
                options: &[
                    ("none", "No constraint"),
                    ("point", "Line must go through the point (X0, Y0)"),
                ],
            },
        ),
        ParamSpec::new(
            "x0",
            "X0",
            "Options",
            ParamKind::Number { default: 0.0, min: -1e300, max: 1e300 },
        ),
        ParamSpec::new(
            "y0",
            "Y0",
            "Options",
            ParamKind::Number { default: 0.0, min: -1e300, max: 1e300 },
        ),
        ParamSpec::new(
            "replicates",
            "Replicates",
            "Options",
            ParamKind::Choice {
                default: "each",
                options: &[
                    ("each", "Each replicate as a separate point"),
                    ("mean", "The mean of the replicates only"),
                ],
            },
        ),
        ParamSpec::new(
            "runs_test",
            "Runs test for nonlinearity",
            "Options",
            ParamKind::Bool(false),
        ),
        ParamSpec::new(
            "bands",
            "Graph",
            "Options",
            ParamKind::Choice {
                default: "none",
                options: &[
                    ("none", "No bands"),
                    ("confidence", "Confidence bands"),
                    ("prediction", "Prediction bands"),
                ],
            },
        ),
        ParamSpec::new("residuals_table", "Table of residuals", "Options", ParamKind::Bool(false)),
        confidence_param(),
        alpha_param(),
    ]
}

/// Runs the analysis *Simple Linear Regression*.
pub(super) fn run_linear(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let alpha = input.params.f64("alpha", 0.05);
    let constraint = if input.params.str("force", "none") == "point" {
        LineConstraint::ThroughPoint(input.params.f64("x0", 0.0), input.params.f64("y0", 0.0))
    } else {
        LineConstraint::None
    };
    let sets =
        xy_sets(input.table, &input.datasets, input.params.str("replicates", "each") == "mean");
    // Two parameters need 3 points (1 degree of freedom left); a line through a fixed point,
    // 2 points.
    let needed = if constraint == LineConstraint::None { 3 } else { 2 };
    let sets: Vec<_> = sets.into_iter().filter(|s| s.x.len() >= needed).collect();
    if sets.is_empty() {
        return Err(input_err(format!("each data set needs at least {needed} XY points")));
    }
    let fits: Vec<_> =
        sets.iter().map(|s| linear(&s.x, &s.y, None, conf, constraint).ok()).collect();
    let mut book =
        ResultBook { tabs: vec![main_tab(input, &sets, &fits, conf, alpha)], ..Default::default() };
    // The slopes and intercepts of the lines compared, for the narrative.
    let mut compared = None;
    if input.params.bool("compare", true)
        && sets.len() >= 2
        && constraint == LineConstraint::None
        && let Some((ct, c)) = comparison_tab(&sets, alpha)
    {
        book.tabs.push(ct);
        compared = Some(c);
    }
    book.curves.extend(line_curves(input, &sets, &fits));
    if input.params.bool("interpolate", false)
        && let Some(it) = interpolation_tab(input, &sets, &fits, conf)
    {
        book.tabs.push(it);
    }
    if input.params.bool("residuals_table", false) {
        book.outputs.push(residuals_output(&sets, &fits));
    }
    book.tabs.extend(linear_story(input, &sets, &fits, conf, compared.as_ref()));
    Ok(book)
}

/// The main tab: the fitted line of each data set with its standard errors and confidence
/// intervals, the goodness of fit, the test of a nonzero slope, the runs test when asked,
/// the counts of values and the equation.
fn main_tab(
    input: &AnalysisInput<'_>,
    sets: &[XySet],
    fits: &[Option<LinearFit>],
    conf: f64,
    alpha: f64,
) -> ResultTab {
    let titles: Vec<String> = sets.iter().map(|s| s.name.clone()).collect();
    let mut tab = ResultTab::new("Main results", titles);
    let row = |f: &dyn Fn(&LinearFit) -> ResultValue| -> Vec<ResultValue> {
        fits.iter().map(|o| o.as_ref().map_or(ResultValue::Empty, f)).collect()
    };
    tab.header("Fitted parameters");
    tab.row("Slope", row(&|f| num(f.slope)));
    tab.row("Y-intercept", row(&|f| num(f.intercept)));
    tab.row("X-intercept", row(&|f| num(f.x_intercept)));
    tab.row("1/slope", row(&|f| num(1.0 / f.slope)));
    tab.header("Std. Error");
    tab.row("Slope", row(&|f| num(f.se_slope)));
    tab.row("Y-intercept", row(&|f| num(f.se_intercept)));
    tab.header(ci_label(conf));
    tab.row("Slope", row(&|f| ci(f.ci_slope)));
    tab.row("Y-intercept", row(&|f| ci(f.ci_intercept)));
    tab.header("Goodness of Fit");
    tab.row("R squared", row(&|f| num(f.r_squared)));
    tab.row("Sy.x", row(&|f| num(f.syx)));
    tab.header("Slope different from zero");
    tab.row("F", row(&|f| num(f.f)));
    tab.row("DFn", row(&|_| num(1.0)));
    tab.row("DFd", row(&|f| num(f.df)));
    tab.row("P value", row(&|f| p(f.p)));
    tab.row(
        "Slope different from zero",
        row(&|f| txt(if f.p < alpha { "Significant" } else { "Not significant" })),
    );
    if input.params.bool("runs_test", false) {
        tab.header("Runs test");
        tab.row("P value (runs)", runs_test_row(sets, fits));
    }
    tab.header("Data");
    tab.row(
        "Number of X values",
        sets.iter()
            .map(|s| {
                let mut v = s.x.clone();
                v.sort_by(f64::total_cmp);
                v.dedup();
                int(v.len())
            })
            .collect(),
    );
    tab.row("Count of values", sets.iter().map(|s| int(s.y.len())).collect());
    tab.row(
        "Equation",
        row(&|f| {
            let (sign, b) =
                if f.intercept < 0.0 { ('-', -f.intercept) } else { ('+', f.intercept) };
            txt(format!(
                "Y = {}*X {sign} {}",
                variance_core::format::format_sig(f.slope, 4),
                variance_core::format::format_sig(b, 4)
            ))
        }),
    );
    tab
}

/// P value of the runs test of each line: too few runs of residuals of the same sign, in
/// the order of X, show a systematic departure from the line.
fn runs_test_row(sets: &[XySet], fits: &[Option<LinearFit>]) -> Vec<ResultValue> {
    sets.iter()
        .zip(fits)
        .map(|(s, f)| {
            let Some(f) = f else { return ResultValue::Empty };
            let mut idx: Vec<usize> = (0..s.x.len()).collect();
            idx.sort_by(|&a, &b| s.x[a].total_cmp(&s.x[b]));
            let res: Vec<f64> = idx.iter().map(|&i| s.y[i] - f.predict(s.x[i])).collect();
            runs_test(&res).map_or(ResultValue::Empty, |rt| p(rt.p))
        })
        .collect()
}

/// The comparison of the lines: equality of the slopes, then of the intercepts when the
/// slopes do not differ; `None` when the test cannot be computed.
fn comparison_tab(sets: &[XySet], alpha: f64) -> Option<(ResultTab, LineComparison)> {
    let data: Vec<(Vec<f64>, Vec<f64>)> = sets.iter().map(|s| (s.x.clone(), s.y.clone())).collect();
    let c = compare_lines(&data, alpha).ok()?;
    let mut ct = ResultTab::new("Comparison of the lines", vec!["Value".into()]);
    ct.header("Equality of the slopes");
    ct.row("F", vec![num(c.slopes.0)])
        .row("DFn", vec![num(c.slopes.1)])
        .row("DFd", vec![num(c.slopes.2)])
        .row("P value", vec![p(c.slopes.3)]);
    if let Some(i) = c.intercepts {
        ct.row("Pooled slope", vec![num(c.pooled_slope)]);
        ct.header("Equality of the intercepts");
        ct.row("F", vec![num(i.0)])
            .row("DFn", vec![num(i.1)])
            .row("DFd", vec![num(i.2)])
            .row("P value", vec![p(i.3)]);
    } else {
        ct.row(
            "Conclusion",
            vec![txt("The slopes are significantly different; intercepts are not compared")],
        );
    }
    Some((ct, c))
}

/// The fitted line of each data set across its range of X, with confidence or prediction
/// bands when asked.
fn line_curves(
    input: &AnalysisInput<'_>,
    sets: &[XySet],
    fits: &[Option<LinearFit>],
) -> Vec<Curve> {
    let bands = input.params.str("bands", "none");
    let mut curves = Vec::new();
    for (s, f) in sets.iter().zip(fits) {
        let Some(f) = f else { continue };
        let (lo, hi) =
            s.x.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
        let xs: Vec<f64> = (0..=100).map(|i| lo + (hi - lo) * i as f64 / 100.0).collect();
        let mut curve = Curve {
            name: format!("{} line", s.name),
            dataset: Some(s.dataset),
            points: xs.iter().map(|&x| (x, f.predict(x))).collect(),
            ..Default::default()
        };
        if bands != "none" {
            for &x in &xs {
                let h = if bands == "prediction" {
                    f.prediction_half_width(x)
                } else {
                    f.confidence_half_width(x)
                };
                curve.lower.push((x, f.predict(x) - h));
                curve.upper.push((x, f.predict(x) + h));
            }
        }
        curves.push(curve);
    }
    curves
}

/// The X values read off each line at the unknown Y values (a Y without X) of its data set,
/// with their confidence intervals; `None` when no data set has unknowns.
fn interpolation_tab(
    input: &AnalysisInput<'_>,
    sets: &[XySet],
    fits: &[Option<LinearFit>],
    conf: f64,
) -> Option<ResultTab> {
    let mut it =
        ResultTab::new("Interpolated X values", vec!["Y".into(), "X".into(), ci_label(conf)]);
    for (s, f) in sets.iter().zip(fits) {
        let Some(f) = f else { continue };
        let unknowns = unknown_ys(input.table, s.dataset);
        if unknowns.is_empty() {
            continue;
        }
        it.header(s.name.clone());
        for (row, y) in unknowns {
            let (x, c) = f.interpolate_x(y);
            it.row(
                input.table.row_label(row),
                vec![num(y), num(x), c.map_or(ResultValue::Empty, ci)],
            );
        }
    }
    (!it.rows.is_empty()).then_some(it)
}

/// The residuals of each line at the X values of its data set, in one XY table ready to
/// graph (one Y column per data set).
fn residuals_output(sets: &[XySet], fits: &[Option<LinearFit>]) -> OutputTable {
    let mut x_all = Vec::new();
    let mut cols: Vec<(String, Vec<f64>)> = Vec::new();
    for (s, f) in sets.iter().zip(fits) {
        let Some(f) = f else { continue };
        let start = x_all.len();
        let mut col = vec![f64::NAN; start];
        for (&x, &y) in s.x.iter().zip(&s.y) {
            x_all.push(x);
            col.push(y - f.predict(x));
        }
        for c in &mut cols {
            c.1.resize(x_all.len(), f64::NAN);
        }
        cols.push((format!("{} residuals", s.name), col));
    }
    OutputTable { name: "Residuals".into(), table: xy_table("X", &x_all, &cols) }
}

/// Narrative results: the slope of each line, then the comparison of the lines.
fn linear_story(
    input: &AnalysisInput<'_>,
    sets: &[XySet],
    fits: &[Option<LinearFit>],
    conf: f64,
    compared: Option<&LineComparison>,
) -> Option<ResultTab> {
    let mut n = crate::narrative::Narrative::new(input.params);
    let digits = crate::spec::read_output(input.params).0;
    let f = |v: f64| variance_core::format::format_sig(v, digits);
    for (s, fit) in sets.iter().zip(fits) {
        let Some(fit) = fit else { continue };
        n.question(format!("Is the slope of {} different from zero?", s.name));
        n.say(format!(
            "The slope is {} ({} confidence interval: {} to {}); the line accounts for {} of the variation of Y (R squared = {}).",
            f(fit.slope),
            ci_label(conf).trim_end_matches(" CI"),
            f(fit.ci_slope.lower),
            f(fit.ci_slope.upper),
            crate::narrative::percent(fit.r_squared),
            f(fit.r_squared)
        ));
        n.test(
            fit.p,
            "the true slope were zero",
            "a slope at least this far from zero",
            "The deviation from zero is",
        );
    }
    if let Some(c) = compared {
        n.question("Equality of the slopes");
        n.test(
            c.slopes.3,
            "the slopes were equal in the populations",
            "slopes at least this different",
            "The difference between the slopes is",
        );
        match c.intercepts {
            Some(i) => {
                n.say(format!("Common slope: {}.", f(c.pooled_slope)));
                n.question("Equality of the intercepts");
                n.test(
                    i.3,
                    "the intercepts were equal in the populations",
                    "intercepts at least this different",
                    "The difference between the intercepts is",
                );
            }
            None => n.say(
                "Since the slopes are significantly different, the intercepts are not compared.",
            ),
        }
    }
    n.finish()
}
