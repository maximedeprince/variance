//! Descriptive statistics of each data set: mean, SD, quartiles, confidence intervals,
//! geometric, harmonic and quadratic means…

use crate::build::{ci, ci_label, int, num};
use crate::input::{groups, is_categorical, mv_numeric};
use crate::spec::{ParamKind, ParamSpec, confidence_param, read_confidence};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{ResultBook, ResultTab, ResultValue};
use variance_core::table::TableKind;
use variance_stats::descriptive::describe;

// ------------------------------------------------------------------ descriptive
/// The options of the analysis *Descriptive Statistics*.
pub(super) fn descriptive_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "basic",
            "Basic statistics (min, max, quartiles, mean, SD, SEM)",
            "Options",
            ParamKind::Bool(true),
        ),
        ParamSpec::new("ci", "Confidence intervals", "Options", ParamKind::Bool(true)),
        ParamSpec::new(
            "advanced",
            "Advanced (CV, skewness, kurtosis, geometric, harmonic and quadratic means)",
            "Options",
            ParamKind::Bool(true),
        ),
        ParamSpec::new(
            "percentiles",
            "10th and 90th percentiles",
            "Options",
            ParamKind::Bool(false),
        ),
        confidence_param(),
    ]
}

/// Runs the analysis *Descriptive Statistics*.
pub(super) fn run_descriptive(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let gs: Vec<(String, Vec<f64>)> = if input.table.kind == TableKind::MultipleVariables {
        input
            .datasets
            .iter()
            .filter(|&&d| !is_categorical(input.table, d))
            .map(|&d| {
                (
                    input.table.datasets[d].title.clone(),
                    mv_numeric(input.table, d).into_iter().filter(|v| v.is_finite()).collect(),
                )
            })
            .collect()
    } else {
        groups(input).into_iter().filter(|g| !g.from_summary).map(|g| (g.name, g.values)).collect()
    };
    if gs.is_empty() {
        return Err(input_err("no values to describe"));
    }
    let ds: Vec<_> = gs.iter().map(|(_, v)| describe(v, conf).ok()).collect();
    let mut tab =
        ResultTab::new("Descriptive statistics", gs.iter().map(|g| g.0.clone()).collect());
    let row =
        |f: &dyn Fn(&variance_stats::descriptive::Descriptive) -> ResultValue| -> Vec<ResultValue> {
            ds.iter().map(|d| d.as_ref().map_or(ResultValue::Empty, f)).collect()
        };
    let cl = ci_label(conf);
    tab.row("Number of values", row(&|d| int(d.n)));
    if input.params.bool("basic", true) {
        tab.blank();
        tab.row("Minimum", row(&|d| num(d.min)));
        if input.params.bool("percentiles", false) {
            tab.row("10% Percentile", row(&|d| num(d.p10)));
        }
        tab.row("25% Percentile", row(&|d| num(d.q1)));
        tab.row("Median", row(&|d| num(d.median)));
        tab.row("75% Percentile", row(&|d| num(d.q3)));
        if input.params.bool("percentiles", false) {
            tab.row("90% Percentile", row(&|d| num(d.p90)));
        }
        tab.row("Maximum", row(&|d| num(d.max)));
        tab.row("Range", row(&|d| num(d.range)));
        tab.blank();
        tab.row("Mean", row(&|d| num(d.mean)));
        tab.row("Std. Deviation", row(&|d| num(d.sd)));
        tab.row("Standard error of the mean", row(&|d| num(d.sem)));
    }
    if input.params.bool("ci", true) {
        tab.blank();
        tab.row(
            format!("Lower {cl} of mean"),
            row(&|d| d.ci_mean.map_or(ResultValue::Empty, |c| num(c.lower))),
        );
        tab.row(
            format!("Upper {cl} of mean"),
            row(&|d| d.ci_mean.map_or(ResultValue::Empty, |c| num(c.upper))),
        );
        tab.row(
            "Lower CI of median",
            row(&|d| d.ci_median.map_or(ResultValue::Empty, |c| num(c.lower))),
        );
        tab.row(
            "Upper CI of median",
            row(&|d| d.ci_median.map_or(ResultValue::Empty, |c| num(c.upper))),
        );
        tab.row(
            "Actual confidence level of median CI (%)",
            row(&|d| d.ci_median.map_or(ResultValue::Empty, |_| num(100.0 * d.ci_median_level))),
        );
    }
    if input.params.bool("advanced", true) {
        tab.blank();
        tab.row("Coefficient of variation (%)", row(&|d| num(100.0 * d.cv)));
        tab.row("Skewness", row(&|d| num(d.skewness)));
        tab.row("Kurtosis", row(&|d| num(d.kurtosis)));
        tab.blank();
        tab.row("Geometric mean", row(&|d| num(d.geo_mean)));
        tab.row("Geometric SD factor", row(&|d| num(d.geo_sd_factor)));
        tab.row(
            format!("{cl} of geometric mean"),
            row(&|d| d.ci_geo_mean.map_or(ResultValue::Empty, ci)),
        );
        tab.row("Harmonic mean", row(&|d| num(d.harmonic_mean)));
        tab.row(
            format!("{cl} of harmonic mean"),
            row(&|d| d.ci_harmonic_mean.map_or(ResultValue::Empty, ci)),
        );
        tab.row("Quadratic mean", row(&|d| num(d.quadratic_mean)));
        tab.row(
            format!("{cl} of quadratic mean"),
            row(&|d| d.ci_quadratic_mean.map_or(ResultValue::Empty, ci)),
        );
        tab.row("Median absolute deviation", row(&|d| num(d.mad)));
    }
    tab.blank();
    tab.row("Sum", row(&|d| num(d.sum)));
    Ok(ResultBook { tabs: vec![tab], ..Default::default() })
}
