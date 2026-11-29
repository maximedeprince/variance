//! One-sample tests: each column compared with a hypothetical value (t test, its ratio
//! version, or the Wilcoxon signed-rank test).

use crate::build::{ci, ci_label, int, num, p, significant, stars, txt};
use crate::input::{Group, groups, need_groups};
use crate::spec::{
    ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence, read_tail, tail_param,
};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::params::ParamSet;
use variance_core::results::{ResultBook, ResultTab, ResultValue};
use variance_stats::Interval;
use variance_stats::descriptive::{mean, median};
use variance_stats::nonparam::{self};
use variance_stats::ttest;

// ------------------------------------------------------------------ one-sample
/// The options of the analysis *One-Sample Tests*.
pub(super) fn one_sample_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "test",
            "Test",
            "Options",
            ParamKind::Choice {
                default: "t",
                options: &[
                    ("t", "One sample t test"),
                    ("ratio", "One sample t test on logarithms (ratio)"),
                    ("wilcoxon", "Wilcoxon signed rank test"),
                ],
            },
        ),
        ParamSpec::new(
            "mu",
            "Hypothetical value",
            "Options",
            ParamKind::Number { default: 0.0, min: -1e300, max: 1e300 },
        ),
        ParamSpec::new(
            "pratt",
            "Wilcoxon: values equal to the hypothetical value are handled with Pratt's method",
            "Options",
            ParamKind::Bool(false),
        ),
        tail_param(),
        confidence_param(),
        alpha_param(),
    ]
}

/// Runs the analysis *One-Sample Tests*.
pub(super) fn run_one_sample(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let gs = groups(input);
    need_groups(&gs, 1)?;
    let conf = read_confidence(input.params);
    let alpha = input.params.f64("alpha", 0.05);
    let mu = input.params.f64("mu", 0.0);
    let test = input.params.str("test", "t");
    let mut tab = ResultTab::new("Results", gs.iter().map(|g| g.name.clone()).collect());
    let rows = column_tests(input, &gs, mu, conf);
    let cell = |f: &dyn Fn(&ColumnTest) -> ResultValue| -> Vec<ResultValue> {
        rows.iter().map(|r| r.as_ref().map_or_else(|e| txt(e.clone()), f)).collect()
    };
    tab.row("Theoretical value", gs.iter().map(|_| num(mu)).collect());
    tab.row(
        "Actual mean / median",
        gs.iter()
            .map(|g| num(if test == "wilcoxon" { median(&g.values) } else { mean(&g.values) }))
            .collect(),
    );
    tab.row("Number of values", gs.iter().map(|g| int(g.values.len())).collect());
    tab.header(match test {
        "wilcoxon" => "Wilcoxon signed rank test",
        "ratio" => "One sample t test (logarithms)",
        _ => "One sample t test",
    });
    tab.row(
        if test == "wilcoxon" { "W (signed rank sum)" } else { "t" },
        cell(&|r| num(r.statistic)),
    );
    if test != "wilcoxon" {
        tab.row("df", cell(&|r| num(r.df)));
    }
    tab.row("P value", cell(&|r| p(r.p)));
    tab.row("Significance code", cell(&|r| stars(r.p)));
    tab.row(format!("Significant (alpha={alpha})?"), cell(&|r| significant(r.p, alpha)));
    tab.header("Size of the discrepancy");
    tab.row(
        if test == "ratio" { "Ratio (geometric mean / theoretical)" } else { "Discrepancy" },
        cell(&|r| num(r.discrepancy)),
    );
    tab.row(ci_label(conf), cell(&|r| r.ci.map_or(ResultValue::Empty, ci)));
    let story = one_sample_story(&tab, &gs, input.params, mu, conf);
    let mut book = ResultBook { tabs: vec![tab], ..Default::default() };
    book.tabs.extend(story);
    Ok(book)
}

/// The test of one column against the theoretical value.
struct ColumnTest {
    /// t ratio, or Wilcoxon's W.
    statistic: f64,
    /// Degrees of freedom (NaN for the Wilcoxon test).
    df: f64,
    p: f64,
    /// Confidence interval of the discrepancy.
    ci: Option<Interval>,
    /// Discrepancy from the theoretical value: difference of the mean or of the median, or
    /// ratio of the geometric mean.
    discrepancy: f64,
}

/// The test chosen (t test, t test of the logarithms or Wilcoxon signed rank test) of each
/// column against the theoretical value `mu`; the message of the error for a column that
/// cannot be tested.
fn column_tests(
    input: &AnalysisInput<'_>,
    gs: &[Group],
    mu: f64,
    conf: f64,
) -> Vec<Result<ColumnTest, String>> {
    let tail = read_tail(input.params);
    let t_test = |r: ttest::TTest| ColumnTest {
        statistic: r.t,
        df: r.df,
        p: r.p,
        ci: Some(r.ci),
        discrepancy: r.difference,
    };
    gs.iter()
        .map(|g| match input.params.str("test", "t") {
            "wilcoxon" => nonparam::wilcoxon_signed_rank(
                &g.values,
                mu,
                input.params.bool("pratt", false),
                tail,
                conf,
            )
            .map(|r| ColumnTest {
                statistic: r.statistic,
                df: f64::NAN,
                p: r.p,
                ci: r.hodges_lehmann.map(|h| h.1),
                discrepancy: median(&g.values) - mu,
            })
            .map_err(|e| e.to_string()),
            "ratio" => ttest::one_sample_ratio(&g.values, mu, tail, conf)
                .map(t_test)
                .map_err(|e| e.to_string()),
            _ => {
                ttest::one_sample(&g.values, mu, tail, conf).map(t_test).map_err(|e| e.to_string())
            }
        })
        .collect()
}

/// Narrative results: for each column, the discrepancy from the theoretical value and its
/// test, read from the results tab.
fn one_sample_story(
    tab: &ResultTab,
    gs: &[Group],
    params: &ParamSet,
    mu: f64,
    conf: f64,
) -> Option<ResultTab> {
    let test = params.str("test", "t");
    let mut n = crate::narrative::Narrative::new(params);
    let digits = crate::spec::read_output(params).0;
    let what = match test {
        "wilcoxon" => "median",
        "ratio" => "geometric mean",
        _ => "mean",
    };
    let test_name = match test {
        "wilcoxon" => "Wilcoxon signed rank test",
        "ratio" => "one sample t test on the logarithms",
        _ => "one sample t test",
    };
    let target = variance_core::format::format_sig(mu, digits);
    let discrepancy =
        if test == "ratio" { "Ratio (geometric mean / theoretical)" } else { "Discrepancy" };
    for (s, g) in gs.iter().enumerate() {
        let Some(pv) = crate::narrative::p_in(tab, None, "P value", s) else { continue };
        n.question(format!("Does the {what} of {} differ from {target}? ({test_name})", g.name));
        if let Some(d) = crate::narrative::number_at(tab, discrepancy, s) {
            let interval = match tab.find(&ci_label(conf)).and_then(|r| r.cells.get(s)) {
                Some(ResultValue::Interval(a, b)) => Some((*a, *b)),
                _ => None,
            };
            let level = ci_label(conf).replace(" CI", " confidence interval");
            let value = crate::narrative::with_interval(d, interval, &level, digits);
            n.say(if test == "ratio" {
                format!("The ratio of the geometric mean to {target} is {value}.")
            } else {
                format!("The discrepancy ({what} minus {target}) is {value}.")
            });
        }
        n.test(
            pv,
            &format!("the population {what} were {target}"),
            "a discrepancy at least this large",
            "The discrepancy is",
        );
    }
    n.finish()
}
