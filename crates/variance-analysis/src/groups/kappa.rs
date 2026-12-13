//! Cohen's kappa: agreement between two raters who classify the same subjects into the same
//! categories, beyond the agreement expected by chance.

use crate::build::{ci, ci_label, int, num, p, stars, txt};
use crate::narrative::{Narrative, percent};
use crate::spec::{ParamKind, ParamSpec, confidence_param, read_confidence, read_output};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::format::format_sig;
use variance_core::results::{ResultBook, ResultTab, ResultValue};
use variance_stats::agreement::{CohenKappa, KappaWeights, cohen_kappa};

/// The options of the analysis *Cohen's Kappa (Two Raters)*.
pub(super) fn kappa_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec {
            help: "Weighted kappas give partial credit to near disagreements. They need ordered categories, in the same order in the rows and in the columns.",
            ..ParamSpec::new(
                "weights",
                "Weights",
                "Options",
                ParamKind::Choice {
                    default: "none",
                    options: &[
                        ("none", "None: only identical ratings count as agreement"),
                        ("linear", "Linear: credit decreases with the distance between categories"),
                        (
                            "quadratic",
                            "Quadratic: credit decreases with the squared distance between categories",
                        ),
                    ],
                },
            )
        },
        confidence_param(),
    ]
}

/// Strength of agreement of the benchmarks of Landis and Koch (1977).
pub(crate) fn landis_koch(kappa: f64) -> &'static str {
    match kappa {
        k if k < 0.0 => "Poor (less than chance)",
        k if k <= 0.20 => "Slight",
        k if k <= 0.40 => "Fair",
        k if k <= 0.60 => "Moderate",
        k if k <= 0.80 => "Substantial",
        _ => "Almost perfect",
    }
}

/// Runs the analysis *Cohen's Kappa (Two Raters)*.
pub(super) fn run_kappa(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let (table, _) = super::contingency::counts(input)?;
    if table.len() != table[0].len() {
        return Err(input_err(format!(
            "kappa needs a square table: the same categories, in the same order, in the rows (first rater) and in the columns (second rater); this one has {} rows and {} columns",
            table.len(),
            table[0].len()
        )));
    }
    let weights = match input.params.str("weights", "none") {
        "linear" => KappaWeights::Linear,
        "quadratic" => KappaWeights::Quadratic,
        _ => KappaWeights::None,
    };
    let conf = read_confidence(input.params);
    let r = cohen_kappa(&table, weights, conf)?;
    let mut tab = ResultTab::new("Kappa", vec!["Value".into()]);
    tab.row("Input table", vec![txt(input.input_name)]);
    tab.row(
        "Weights",
        vec![txt(match weights {
            KappaWeights::None => "None",
            KappaWeights::Linear => "Linear",
            KappaWeights::Quadratic => "Quadratic",
        })],
    );
    tab.header("Agreement");
    tab.row("Observed agreement", vec![num(r.observed)]);
    tab.row("Agreement expected by chance", vec![num(r.expected)]);
    tab.row("Kappa", vec![num(r.kappa)]);
    tab.row("Standard error", vec![num(r.se)]);
    tab.row(format!("{} of kappa", ci_label(conf)), vec![ci(r.ci)]);
    if let Some(m) = r.max_kappa {
        tab.row("Maximum kappa allowed by the margins", vec![num(m)]);
    }
    tab.row("Strength of agreement (Landis and Koch, 1977)", vec![txt(landis_koch(r.kappa))]);
    tab.header("Test of kappa = 0");
    tab.row("Standard error if kappa = 0", vec![num(r.se0)]);
    tab.row("z", vec![num(r.z)]);
    tab.row("P value (two-tailed)", vec![p(r.p)]);
    tab.row("Significance code", vec![stars(r.p)]);
    tab.header("Sample size");
    tab.row(
        "Number of subjects",
        vec![if r.n.fract() == 0.0 { int(r.n as usize) } else { num(r.n) }],
    );
    tab.row("Number of categories", vec![int(table.len())]);
    let mut book = ResultBook { tabs: vec![tab], ..Default::default() };
    book.tabs.extend(kappa_story(&r, input, conf));
    Ok(book)
}

/// Narrative results: the agreement, kappa with its interval, and its test.
fn kappa_story(r: &CohenKappa, input: &AnalysisInput<'_>, conf: f64) -> Option<ResultTab> {
    let mut n = Narrative::new(input.params);
    let f = |v: f64| format_sig(v, read_output(input.params).0);
    let level = ci_label(conf).replace(" CI", " confidence interval");
    n.question("How well do the two raters agree, beyond chance?");
    n.say(if input.params.str("weights", "none") == "none" {
        format!(
            "The two raters gave the same rating to {} of the subjects, where {} would be expected by chance alone.",
            percent(r.observed),
            percent(r.expected)
        )
    } else {
        format!(
            "The weighted agreement of the two raters is {}, where {} would be expected by chance alone.",
            percent(r.observed),
            percent(r.expected)
        )
    });
    let interval = if let ResultValue::Interval(a, b) = ci(r.ci) {
        format!(" ({level}: {} to {})", f(a), f(b))
    } else {
        String::new()
    };
    n.say(format!(
        "Kappa = {}{interval}: agreement {} on the scale of Landis and Koch (1977).",
        f(r.kappa),
        landis_koch(r.kappa).to_lowercase()
    ));
    n.test(
        r.p,
        "the raters agreed only by chance",
        "a kappa at least this far from 0",
        "The agreement beyond chance is",
    );
    n.finish()
}
