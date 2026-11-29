//! Normality tests (four of them) and a QQ plot, for normal or lognormal data.

use crate::build::{int, num, p, txt, xy_table};
use crate::input::{Group, groups, need_groups};
use crate::spec::{ParamKind, ParamSpec, alpha_param};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue};
use variance_stats::descriptive::{mean, sd};
use variance_stats::normality::{
    NormalityTest, anderson_darling, dagostino_pearson, kolmogorov_smirnov, normal_vs_lognormal,
    qq_points, shapiro_wilk,
};

// ------------------------------------------------------------------ normality
/// The options of the analysis *Normality Tests*.
pub(super) fn normality_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "normal",
            "Test for normal (Gaussian) distribution",
            "Options",
            ParamKind::Bool(true),
        ),
        ParamSpec::new("lognormal", "Lognormal distribution", "Options", ParamKind::Bool(false)),
        ParamSpec::new(
            "likelihood",
            "Compute the relative likelihood of normal vs lognormal",
            "Options",
            ParamKind::Bool(false),
        ),
        ParamSpec::new("dagostino", "D'Agostino-Pearson test", "Options", ParamKind::Bool(true)),
        ParamSpec::new("anderson", "Anderson-Darling test", "Options", ParamKind::Bool(true)),
        ParamSpec::new("shapiro", "Shapiro-Wilk test", "Options", ParamKind::Bool(true)),
        ParamSpec::new(
            "ks",
            "Kolmogorov-Smirnov test (Lilliefors P value)",
            "Options",
            ParamKind::Bool(true),
        ),
        alpha_param(),
    ]
}

/// Runs the analysis *Normality Tests*.
pub(super) fn run_normality(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let gs: Vec<_> = groups(input).into_iter().filter(|g| !g.from_summary).collect();
    need_groups(&gs, 1)?;
    let alpha = input.params.f64("alpha", 0.05);
    let mut tab = ResultTab::new("Normality tests", gs.iter().map(|g| g.name.clone()).collect());
    if input.params.bool("normal", true) {
        distribution_rows(&mut tab, input, &gs, ("Normal distribution", false), alpha);
    }
    if input.params.bool("lognormal", false) {
        distribution_rows(&mut tab, input, &gs, ("Lognormal distribution", true), alpha);
    }
    if input.params.bool("likelihood", false) {
        tab.header("Likelihood comparison");
        let lk: Vec<_> = gs.iter().map(|g| normal_vs_lognormal(&g.values)).collect();
        tab.row(
            "Probability of normal",
            lk.iter().map(|l| l.map_or(ResultValue::Empty, |(a, _)| num(a))).collect(),
        );
        tab.row(
            "Probability of lognormal",
            lk.iter().map(|l| l.map_or(ResultValue::Empty, |(_, b)| num(b))).collect(),
        );
    }
    tab.row("Number of values", gs.iter().map(|g| int(g.values.len())).collect());
    Ok(ResultBook { tabs: vec![tab], outputs: vec![qq_plot(&gs)], ..Default::default() })
}

/// A normality test of the statistics crate.
type TestFn = fn(&[f64]) -> variance_stats::StatsResult<NormalityTest>;

/// The tests offered: the key of the option that runs each, its name and its function.
const TESTS: [(&str, &str, TestFn); 4] = [
    ("dagostino", "D'Agostino-Pearson test", dagostino_pearson),
    ("anderson", "Anderson-Darling test", anderson_darling),
    ("shapiro", "Shapiro-Wilk test", shapiro_wilk),
    ("ks", "Kolmogorov-Smirnov test", kolmogorov_smirnov),
];

/// The tests chosen of the normal distribution of each group, or with `log` of the
/// lognormal distribution, under the header `title`.
fn distribution_rows(
    tab: &mut ResultTab,
    input: &AnalysisInput<'_>,
    gs: &[Group],
    (title, log): (&str, bool),
    alpha: f64,
) {
    tab.header(title);
    let data = tested_values(gs, log);
    for (key, label, f) in TESTS {
        if input.params.bool(key, true) {
            test_rows(tab, label, f, &data, alpha);
        }
    }
}

/// The values tested in each group: the data, or with `log` their logarithms.
fn tested_values(gs: &[Group], log: bool) -> Vec<Option<Vec<f64>>> {
    // A lognormal distribution has only positive values: data with a value <= 0 are not
    // lognormal (None).
    gs.iter()
        .map(|g| {
            if !log {
                Some(g.values.clone())
            } else if g.values.iter().any(|v| *v <= 0.0) {
                None
            } else {
                // Logarithms relative to the first value: the tests do not change with a
                // shift of the logarithms, which keep their digits this way.
                let s = g.values.first().copied().unwrap_or(1.0);
                Some(variance_stats::ln_relative(&g.values, s))
            }
        })
        .collect()
}

/// The statistic, the P value and the conclusion of the test `f` (named `label`) in each
/// group; `None` data are not lognormal.
fn test_rows(tab: &mut ResultTab, label: &str, f: TestFn, data: &[Option<Vec<f64>>], alpha: f64) {
    let res: Vec<Option<Result<_, String>>> =
        data.iter().map(|d| d.as_ref().map(|d| f(d).map_err(|e| e.to_string()))).collect();
    tab.row(
        format!("{label}: statistic"),
        res.iter()
            .map(|r| match r {
                None => txt("Values <= 0"),
                Some(Ok(t)) => num(t.statistic),
                Some(Err(e)) if e.contains("identical") => txt("All values identical"),
                Some(Err(e)) if e.contains("5000") => txt("More than 5000 values"),
                Some(Err(_)) => txt("Too few values"),
            })
            .collect(),
    );
    let res: Vec<Option<NormalityTest>> = res
        .into_iter()
        .map(|r| match r {
            None => Some(NormalityTest { statistic: f64::NAN, p: 0.0, p_is_lower_bound: false }),
            Some(r) => r.ok(),
        })
        .collect();
    tab.row(
        "P value",
        res.iter()
            .map(|r| {
                r.map_or(ResultValue::Empty, |t| {
                    if t.p_is_lower_bound {
                        txt(">0.1000")
                    } else if t.statistic.is_nan() {
                        ResultValue::Empty
                    } else {
                        p(t.p)
                    }
                })
            })
            .collect(),
    );
    tab.row(
        format!("Consistent with normality at α = {alpha}"),
        res.iter()
            .map(|r| {
                r.map_or(ResultValue::Empty, |t| {
                    // A P reported as "> 0.10" cannot be compared with a larger alpha.
                    if t.p_is_lower_bound && alpha > t.p {
                        txt("Undetermined (P > 0.10)")
                    } else {
                        txt(if t.passed(alpha) { "Yes" } else { "No" })
                    }
                })
            })
            .collect(),
    );
}

/// QQ plot: the normal quantiles scaled to the data of each group (predicted) against the
/// actual values.
fn qq_plot(gs: &[Group]) -> OutputTable {
    let mut x_all = Vec::new();
    let mut cols: Vec<(String, Vec<f64>)> = Vec::new();
    for g in gs {
        let (m, s) = (mean(&g.values), sd(&g.values));
        let pts = qq_points(&g.values);
        let start = x_all.len();
        let mut col = vec![f64::NAN; start];
        for (q, v) in pts {
            x_all.push(v);
            col.push(m + s * q);
        }
        for c in &mut cols {
            c.1.resize(x_all.len(), f64::NAN);
        }
        cols.push((format!("{} (predicted)", g.name), col));
    }
    OutputTable { name: "QQ plot".into(), table: xy_table("Actual", &x_all, &cols) }
}
