//! Lin's concordance correlation coefficient: agreement between two quantitative measurement
//! methods, separating precision (Pearson's r) from accuracy (bias correction factor Cb).

use crate::build::{ci, ci_label, int, num, txt, xy_table};
use crate::input::{paired, pick_pair, row_value};
use crate::narrative::Narrative;
use crate::spec::{ParamKind, ParamSpec, confidence_param, read_confidence, read_output};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::format::format_sig;
use variance_core::results::{Curve, OutputTable, ResultBook, ResultTab, ResultValue};
use variance_stats::agreement::{Concordance, lin_ccc};

/// The options of the analysis *Lin's Concordance Correlation*.
pub(super) fn ccc_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new("a", "Method A", "Options", ParamKind::Dataset(0)),
        ParamSpec::new("b", "Method B", "Options", ParamKind::Dataset(1)),
        confidence_param(),
    ]
}

/// Runs the analysis *Lin's Concordance Correlation*.
pub(super) fn run_ccc(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    if input.datasets.len() < 2 {
        return Err(input_err(
            "Lin's concordance correlation needs at least two data sets (methods A and B)",
        ));
    }
    let (ia, ib) = pick_pair(input, "a", "b", &input.datasets);
    let (a, b) = paired(t, ia, ib);
    let incomplete = (0..t.n_rows)
        .filter(|&r| row_value(t, ia, r).is_some() ^ row_value(t, ib, r).is_some())
        .count();
    let conf = read_confidence(input.params);
    let r = lin_ccc(&a, &b, conf)?;
    let name_a = t.datasets[ia].title.clone();
    let name_b = t.datasets[ib].title.clone();

    let mut tab = ResultTab::new("Concordance", vec!["Value".into()]);
    tab.row("Input table", vec![txt(input.input_name)]);
    tab.row("Method A (X)", vec![txt(name_a.as_str())]);
    tab.row("Method B (Y)", vec![txt(name_b.as_str())]);
    tab.header("Concordance correlation");
    tab.row("Concordance correlation (ρc)", vec![num(r.rho_c)]);
    tab.row(format!("{} of ρc", ci_label(conf)), vec![ci(r.ci)]);
    tab.row("Standard error (asymptotic)", vec![num(r.se)]);
    tab.header("Components (ρc = r × Cb)");
    tab.row("Pearson r (precision)", vec![num(r.r)]);
    tab.row("Bias correction factor Cb (accuracy)", vec![num(r.cb)]);
    tab.row("Scale shift (SD B / SD A)", vec![num(r.scale_shift)]);
    tab.row("Location shift", vec![num(r.location_shift)]);
    tab.header("Sample size");
    tab.row("Number of pairs", vec![int(r.n)]);
    tab.row("Pairs left out (a value is missing)", vec![int(incomplete)]);

    let lo = a.iter().chain(&b).copied().fold(f64::INFINITY, f64::min);
    let hi = a.iter().chain(&b).copied().fold(f64::NEG_INFINITY, f64::max);
    let identity = Curve {
        name: "Line of identity (Y = X)".into(),
        dataset: None,
        points: vec![(lo, lo), (hi, hi)],
        on_output: Some(0),
        ..Default::default()
    };

    let mut book = ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable {
            name: "B vs. A".into(),
            table: xy_table(&name_a, &a, &[(name_b.clone(), b)]),
        }],
        curves: vec![identity],
        ..Default::default()
    };
    book.tabs.extend(ccc_story(&r, &name_a, &name_b, input, conf));
    Ok(book)
}

/// Narrative results: ρc with its interval, precision r, accuracy Cb and the main source of
/// departure from the line of identity.
fn ccc_story(
    r: &Concordance,
    name_a: &str,
    name_b: &str,
    input: &AnalysisInput<'_>,
    conf: f64,
) -> Option<ResultTab> {
    let mut n = Narrative::new(input.params);
    let f = |v: f64| format_sig(v, read_output(input.params).0);
    let level = ci_label(conf).replace(" CI", " confidence interval");
    n.question(format!("How closely do {name_a} and {name_b} agree?"));
    let interval = if let ResultValue::Interval(a, b) = ci(r.ci) {
        format!(" ({level}: {} to {})", f(a), f(b))
    } else {
        String::new()
    };
    n.say(format!(
        "Lin's concordance correlation ρc = {}{interval} across {} complete pairs.",
        f(r.rho_c),
        r.n
    ));
    n.say(format!(
        "Precision (Pearson r) is {} and accuracy (bias correction factor Cb) is {} (scale shift {}, location shift {}).",
        f(r.r),
        f(r.cb),
        f(r.scale_shift),
        f(r.location_shift)
    ));
    if r.cb < 0.95 && r.r.abs() > r.cb {
        n.say("Most of the departure from perfect concordance comes from systematic shift or scaling between the methods rather than random scatter.");
    } else if r.r < 0.95 && r.cb >= 0.95 {
        n.say("The two methods have similar location and spread; most of the departure from perfect concordance comes from random scatter between pairs.");
    }
    n.finish()
}
