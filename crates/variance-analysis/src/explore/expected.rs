//! Observed frequencies compared with expected ones: chi-square goodness of fit or binomial
//! test.

use crate::build::{num, p, stars, txt};
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{ResultBook, ResultTab};
use variance_stats::contingency::goodness_of_fit;
use variance_stats::proportion::binomial_test;

// ------------------------------------------------------------------ observed vs expected
/// The options of the analysis *Observed vs. Expected Frequencies*.
pub(super) fn expected_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec {
            help: "Comma-separated expected counts or percentages, one per row.",
            ..ParamSpec::new("expected", "Expected values", "Options", ParamKind::Text(""))
        },
        ParamSpec::new(
            "expected_as",
            "Expected values are",
            "Options",
            ParamKind::Choice {
                default: "percent",
                options: &[("percent", "Percentages"), ("counts", "Actual numbers")],
            },
        ),
        ParamSpec::new(
            "test",
            "Test",
            "Options",
            ParamKind::Choice {
                default: "auto",
                options: &[
                    ("auto", "Binomial if two categories, chi-square otherwise"),
                    ("chi", "Chi-square goodness of fit"),
                    ("binomial", "Binomial test (two categories)"),
                ],
            },
        ),
    ]
}

/// Runs the analysis *Observed vs. Expected Frequencies*.
pub(super) fn run_expected(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let d = input.datasets.first().copied().ok_or_else(|| input_err("no data set"))?;
    let rows: Vec<usize> = (0..t.used_rows()).filter(|&r| t.value(d, 0, r).is_some()).collect();
    let obs: Vec<f64> = rows.iter().filter_map(|&r| t.value(d, 0, r)).collect();
    // Expected values separated by commas, semicolons or spaces; with decimal commas,
    // separated by semicolons or spaces.
    let text = input.params.str("expected", "");
    let parse = |seps: &[char], comma: bool| -> Vec<f64> {
        text.split(seps)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .filter_map(|s| {
                variance_core::table::parse_number(&if comma {
                    s.replace(',', ".")
                } else {
                    s.into()
                })
            })
            .collect()
    };
    let mut exp = parse(&[',', ';', ' ', '\t', '\n'], false);
    if exp.len() != obs.len() {
        let alt = parse(&[';', ' ', '\t', '\n'], true);
        if alt.len() == obs.len() {
            exp = alt;
        }
    }
    if text.trim().is_empty() {
        exp = vec![1.0; obs.len()];
    } else if exp.len() != obs.len() {
        return Err(input_err(format!(
            "{} expected values for {} categories: give one expected value per row",
            exp.len(),
            obs.len()
        )));
    }
    let total: f64 = obs.iter().sum();
    let sum_exp: f64 = exp.iter().sum();
    // Expected counts, scaled to the observed total (percentages, proportions or numbers).
    let exp_counts: Vec<f64> = exp.iter().map(|e| e / sum_exp * total).collect();
    let rescaled = input.params.str("expected_as", "percent") == "counts"
        && (sum_exp - total).abs() > 1e-9 * total.max(1.0);
    let mut tab = ResultTab::new("Observed vs expected", vec!["Value".into()]);
    let test = input.params.str("test", "auto");
    if obs.len() == 2 && test != "chi" {
        let pv = binomial_test(
            obs[0] as u64,
            total as u64,
            exp_counts[0] / total,
            variance_stats::Tail::Two,
        );
        tab.header("Binomial test");
        tab.row("P value (two-sided)", vec![p(pv)]);
        tab.row("Significance code", vec![stars(pv)]);
    } else {
        let (chi, df, pv) = goodness_of_fit(&obs, &exp_counts)?;
        tab.header("Chi-square goodness of fit");
        tab.row("Chi-square", vec![num(chi)])
            .row("df", vec![num(df)])
            .row("P value", vec![p(pv)])
            .row("Significance code", vec![stars(pv)]);
    }
    let mut detail = ResultTab::new(
        "Discrepancies",
        vec!["Observed".into(), "Expected".into(), "Difference".into()],
    );
    for ((&r, o), e) in rows.iter().zip(&obs).zip(&exp_counts) {
        detail.row(t.row_label(r), vec![num(*o), num(*e), num(o - e)]);
    }
    if rescaled {
        tab.row(
            "Note",
            vec![txt(format!(
                "Expected numbers (total {}) rescaled to the observed total ({})",
                variance_core::format::format_general(sum_exp),
                variance_core::format::format_general(total)
            ))],
        );
    }
    Ok(ResultBook { tabs: vec![tab, detail], ..Default::default() })
}
