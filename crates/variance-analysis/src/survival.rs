//! Survival analysis: Kaplan-Meier curves, comparison tests, median survival, hazard
//! ratios, number at risk and pairwise comparisons.

use crate::build::{ci, ci_label, int, num, p, stars, txt, xy_table};
use crate::input::survival_groups;
use crate::spec::{ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence};
use crate::{AnalysisDef, AnalysisInput, AnalysisResult, Family, GraphHint};
use variance_core::results::{
    Curve, OutputTable, PlotComparison, ResultBook, ResultTab, ResultValue,
};
use variance_core::table::TableKind;
use variance_stats::padjust::{PAdjust, adjust};
use variance_stats::survival::{
    KaplanMeier, SurvivalObs, SurvivalTest, at_risk, compare_survival, hazard_ratio, kaplan_meier,
    logrank_trend,
};

/// The definitions of the analyses of this module, for the [`registry`](crate::registry).
pub(crate) fn defs() -> Vec<AnalysisDef> {
    vec![AnalysisDef {
        id: "survival",
        name: "Survival Curves (Kaplan-Meier)",
        family: Family::Survival,
        tables: &[TableKind::Survival],
        description: "Kaplan-Meier curves, log-rank and Gehan-Breslow-Wilcoxon tests, median survival, hazard ratios.",
        params,
        run,
        // The graph of the data table draws the curves (and the number at risk); the
        // analysis adds its confidence bands to it.
        graph: GraphHint::CurvesOnInput,
    }]
}

/// The options of the analysis *Survival Curves (Kaplan-Meier)*.
fn params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "plot",
            "Plot",
            "Input",
            ParamKind::Choice {
                default: "survival",
                options: &[
                    ("survival", "Survival probability"),
                    ("death", "Probability of the event"),
                ],
            },
        ),
        ParamSpec::new("percent", "Show results as percentages", "Input", ParamKind::Bool(true)),
        ParamSpec::new(
            "errors",
            "Error bars / bands",
            "Input",
            ParamKind::Choice {
                default: "none",
                options: &[
                    ("none", "None"),
                    ("se", "Standard error"),
                    ("ci", "Confidence interval"),
                ],
            },
        ),
        ParamSpec::new(
            "pairwise",
            "Compare each pair of curves",
            "Multiple comparisons",
            ParamKind::Bool(false),
        ),
        ParamSpec::new(
            "correction",
            "Correction for multiple comparisons",
            "Multiple comparisons",
            ParamKind::Choice {
                default: "bonferroni",
                options: &[
                    ("bonferroni", "Bonferroni"),
                    ("holm_sidak", "Holm-Šídák"),
                    ("hochberg", "Hochberg (step-up)"),
                    ("fdr_bky", "FDR, two-stage method (BKY)"),
                    ("none", "None"),
                ],
            },
        ),
        ParamSpec {
            help: "Comma-separated times; empty = automatic.",
            ..ParamSpec::new(
                "risk_times",
                "Number at risk at times",
                "Number at risk",
                ParamKind::Text(""),
            )
        },
        confidence_param(),
        alpha_param(),
    ]
}

/// Runs the analysis *Survival Curves (Kaplan-Meier)*.
fn run(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let groups = survival_groups(input.table, &input.datasets)?;
    let kms: Vec<_> =
        groups.iter().map(|(_, o)| kaplan_meier(o, conf)).collect::<Result<_, _>>()?;
    let names: Vec<String> = groups.iter().map(|g| g.0.clone()).collect();
    let mut book = ResultBook::default();
    let times = curves(&mut book, input, &kms, &names);
    book.outputs.push(log_minus_log_plot(input, &kms, &names, &times));
    let tab = comparison_tab(&mut book, input, &groups, &names, conf)?;
    let med = median_tab(&kms, &names, conf);
    let data = data_summary_tab(&kms, &names);
    let risk = at_risk_tab(input, &groups, &names, &times);
    let story = survival_story(
        &tab,
        &med,
        input.params,
        book.tabs.iter().find(|t| t.name == "Hazard ratio"),
    );
    // A single curve has nothing to compare with.
    if groups.len() >= 2 {
        book.tabs.insert(0, tab);
        book.tabs.insert(1, med);
    } else {
        book.tabs.insert(0, med);
    }
    book.tabs.push(data);
    book.tabs.push(risk);
    book.tabs.extend(story);
    Ok(book)
}

/// The Kaplan-Meier staircases, with their error bands and censoring marks, and the table
/// of the survival (or death) proportions at every time of any curve; returns those times.
fn curves(
    book: &mut ResultBook,
    input: &AnalysisInput<'_>,
    kms: &[KaplanMeier],
    names: &[String],
) -> Vec<f64> {
    let scale = if input.params.bool("percent", true) { 100.0 } else { 1.0 };
    let death = input.params.str("plot", "survival") == "death";
    let errors = input.params.str("errors", "none");
    let mut times: Vec<f64> = vec![0.0];
    times.extend(kms.iter().flat_map(|k| k.steps.iter().map(|s| s.time)));
    times.sort_by(f64::total_cmp);
    times.dedup();
    let mut cols: Vec<(String, Vec<f64>)> = Vec::new();
    for (gi, (km, name)) in kms.iter().zip(names).enumerate() {
        let tr = |s: f64| if death { scale * (1.0 - s) } else { scale * s };
        let mut pts = vec![(0.0, tr(1.0))];
        let mut lower = vec![(0.0, tr(1.0))];
        let mut upper = vec![(0.0, tr(1.0))];
        let mut marks = Vec::new();
        for st in &km.steps {
            pts.push((st.time, tr(st.survival)));
            let (lo, hi) = match errors {
                "se" => (st.survival - st.se, st.survival + st.se),
                _ => (st.lower, st.upper),
            };
            lower.push((st.time, tr(lo.clamp(0.0, 1.0))));
            upper.push((st.time, tr(hi.clamp(0.0, 1.0))));
            if st.censored > 0 {
                marks.push((st.time, tr(st.survival)));
            }
        }
        let (lower, upper) = if errors == "none" {
            (Vec::new(), Vec::new())
        } else if death {
            (upper, lower)
        } else {
            (lower, upper)
        };
        book.curves.push(Curve {
            name: name.clone(),
            dataset: Some(input.datasets.get(gi).copied().unwrap_or(gi)),
            points: pts.clone(),
            lower,
            upper,
            staircase: true,
            marks,
            on_output: None,
        });
        cols.push((name.clone(), times.iter().map(|&tt| tr(km.survival_at(tt))).collect()));
    }
    // The name doubles as the Y-axis title of the graph of this table.
    let name = format!(
        "{} {}",
        if scale == 100.0 { "Percent" } else { "Fraction" },
        if death { "death" } else { "survival" }
    );
    book.outputs.push(OutputTable { name, table: xy_table(&input.table.x_title, &times, &cols) });
    times
}

/// LML survival plot: ln(−ln S) against ln t at each event time; roughly parallel curves
/// support the proportional hazards hypothesis.
fn log_minus_log_plot(
    input: &AnalysisInput<'_>,
    kms: &[KaplanMeier],
    names: &[String],
    times: &[f64],
) -> OutputTable {
    let lml_times: Vec<f64> = times.iter().copied().filter(|&t| t > 0.0).collect();
    let lml_cols: Vec<(String, Vec<f64>)> = kms
        .iter()
        .zip(names)
        .map(|(km, name)| {
            let values = lml_times
                .iter()
                .map(|&tt| {
                    let event = km.steps.iter().any(|st| st.time == tt && st.events > 0);
                    let s = km.survival_at(tt);
                    if event && s > 0.0 && s < 1.0 { (-s.ln()).ln() } else { f64::NAN }
                })
                .collect();
            (name.clone(), values)
        })
        .collect();
    let ln_t: Vec<f64> = lml_times.iter().map(|t| t.ln()).collect();
    OutputTable {
        name: "Log-minus-log plot: ln(-ln S)".into(),
        table: xy_table(&format!("ln({})", input.table.x_title), &ln_t, &lml_cols),
    }
}

/// The comparison of the curves: log-rank test, test for trend (three curves or more) and
/// Gehan-Breslow-Wilcoxon test. The observed and expected events, the hazard ratio of two
/// curves and the pairwise comparisons go to `book`. The returned tab stays empty for a
/// single curve.
fn comparison_tab(
    book: &mut ResultBook,
    input: &AnalysisInput<'_>,
    groups: &[(String, Vec<SurvivalObs>)],
    names: &[String],
    conf: f64,
) -> AnalysisResult<ResultTab> {
    let alpha = input.params.f64("alpha", 0.05);
    let mut tab = ResultTab::new("Curve comparison", vec!["Value".into()]);
    if groups.len() < 2 {
        return Ok(tab);
    }
    let obs: Vec<_> = groups.iter().map(|g| g.1.clone()).collect();
    let lr = compare_survival(&obs, SurvivalTest::LogRank)?;
    tab.header("Log-rank (Mantel-Cox) test");
    tab.row("Chi square", vec![num(lr.chi_square)])
        .row("df", vec![num(lr.df)])
        .row("P value", vec![p(lr.p)])
        .row("Significance code", vec![stars(lr.p)])
        .row(
            format!("Survival curves differ significantly at α = {alpha}"),
            vec![crate::build::significant(lr.p, alpha)],
        );
    if groups.len() >= 3
        && let Ok((chi, pt)) = logrank_trend(&obs)
    {
        tab.header("Log-rank test for trend");
        tab.row("Chi square", vec![num(chi)])
            .row("df", vec![num(1.0)])
            .row("P value", vec![p(pt)])
            .row("Significance code", vec![stars(pt)]);
    }
    let gbw = compare_survival(&obs, SurvivalTest::GehanBreslowWilcoxon)?;
    tab.header("Gehan-Breslow-Wilcoxon test");
    tab.row("Chi square", vec![num(gbw.chi_square)])
        .row("df", vec![num(gbw.df)])
        .row("P value", vec![p(gbw.p)])
        .row("Significance code", vec![stars(gbw.p)]);
    let mut oe = ResultTab::new(
        "Observed vs expected events",
        vec!["Observed".into(), "Expected".into(), "O/E".into()],
    );
    for (i, n) in names.iter().enumerate() {
        oe.row(
            n.clone(),
            vec![num(lr.observed[i]), num(lr.expected[i]), num(lr.observed[i] / lr.expected[i])],
        );
    }
    book.tabs.push(oe);
    if groups.len() == 2 {
        if let Ok(hr) = hazard_ratio(&groups[0].1, &groups[1].1, conf) {
            let mut ht = ResultTab::new("Hazard ratio", vec!["Ratio".into(), ci_label(conf)]);
            ht.row(
                format!("Mantel-Haenszel: {} / {}", names[0], names[1]),
                vec![num(hr.mantel_haenszel.0), ci(hr.mantel_haenszel.1)],
            );
            ht.row(
                format!("Log-rank: {} / {}", names[0], names[1]),
                vec![num(hr.logrank.0), ci(hr.logrank.1)],
            );
            book.tabs.push(ht);
        }
        book.comparisons.push(PlotComparison {
            a: input.datasets[0],
            b: input.datasets.get(1).copied().unwrap_or(1),
            row: None,
            p: lr.p,
        });
    }
    if input.params.bool("pairwise", false) && groups.len() > 2 {
        let mt = pairwise_tab(&mut book.comparisons, input, groups, names);
        book.tabs.push(mt);
    }
    Ok(tab)
}

/// Log-rank tests of every pair of curves, with the P values adjusted for the multiple
/// comparisons; the adjusted P values also go to the graph (`comparisons`).
fn pairwise_tab(
    comparisons: &mut Vec<PlotComparison>,
    input: &AnalysisInput<'_>,
    groups: &[(String, Vec<SurvivalObs>)],
    names: &[String],
) -> ResultTab {
    let mut pairs = Vec::new();
    let mut pv = Vec::new();
    for i in 0..groups.len() {
        for j in i + 1..groups.len() {
            if let Ok(r) =
                compare_survival(&[groups[i].1.clone(), groups[j].1.clone()], SurvivalTest::LogRank)
            {
                pairs.push((i, j));
                pv.push(r.p);
            }
        }
    }
    let method = match input.params.str("correction", "bonferroni") {
        "holm_sidak" => PAdjust::HolmSidak,
        "hochberg" => PAdjust::Hochberg,
        "fdr_bky" => PAdjust::TwoStageBky,
        "none" => PAdjust::None,
        _ => PAdjust::Bonferroni,
    };
    let adj = adjust(&pv, method);
    let mut mt = ResultTab::new(
        "Pairwise comparisons",
        vec!["P value".into(), "Adjusted P".into(), "Summary".into()],
    );
    let label = if matches!(method, PAdjust::None) {
        "no correction".to_string()
    } else {
        method.label().to_string()
    };
    mt.row(format!("Log-rank tests, {label}"), vec![]);
    for ((&(i, j), pr), a) in pairs.iter().zip(&pv).zip(&adj) {
        mt.row(format!("{} vs. {}", names[i], names[j]), vec![p(*pr), p(*a), stars(*a)]);
        comparisons.push(PlotComparison {
            a: input.datasets[i],
            b: input.datasets[j],
            row: None,
            p: *a,
        });
    }
    mt
}

/// The median survival of each curve with its confidence interval; "Undefined" when the
/// curve never falls to one half.
fn median_tab(kms: &[KaplanMeier], names: &[String], conf: f64) -> ResultTab {
    let mut med = ResultTab::new("Median survival", vec!["Median".into(), ci_label(conf)]);
    for (km, n) in kms.iter().zip(names) {
        let m = km.median.map_or(txt("Undefined"), num);
        let c = match km.median_ci {
            (Some(a), Some(b)) => crate::build::ci2(a, b),
            (Some(a), None) => crate::build::ci2(a, f64::INFINITY),
            _ => ResultValue::Empty,
        };
        med.row(n.clone(), vec![m, c]);
    }
    med
}

/// The number of subjects, of events and of censored subjects of each curve.
fn data_summary_tab(kms: &[KaplanMeier], names: &[String]) -> ResultTab {
    let mut data = ResultTab::new("Data summary", names.to_vec());
    data.row("Number of subjects", kms.iter().map(|k| int(k.n)).collect());
    data.row("Deaths or events", kms.iter().map(|k| int(k.n_events)).collect());
    data.row("Number censored", kms.iter().map(|k| int(k.n - k.n_events)).collect());
    data
}

/// The number of subjects at risk in each group at the times the user entered, or else
/// every round step (about a fifth of the last time) from zero.
fn at_risk_tab(
    input: &AnalysisInput<'_>,
    groups: &[(String, Vec<SurvivalObs>)],
    names: &[String],
    times: &[f64],
) -> ResultTab {
    let mut risk_times: Vec<f64> = input
        .params
        .str("risk_times", "")
        .split([',', ';'])
        .filter_map(variance_core::table::parse_number)
        .collect();
    if risk_times.is_empty() {
        let tmax = times.last().copied().unwrap_or(1.0);
        let step = variance_stats::freq::nice_number(tmax / 5.0, true);
        let mut tt = 0.0;
        while tt <= tmax + 1e-9 {
            risk_times.push(tt);
            tt += step;
        }
    }
    let mut risk = ResultTab::new("Number at risk", names.to_vec());
    for tt in &risk_times {
        risk.row(
            variance_core::format::format_general(*tt),
            groups.iter().map(|g| int(at_risk(&g.1, *tt))).collect(),
        );
    }
    risk
}

/// Narrative results of the survival analysis: the comparison of the curves, the median
/// survival of each group and the hazard ratio.
fn survival_story(
    tab: &ResultTab,
    medians: &ResultTab,
    params: &variance_core::params::ParamSet,
    hazard: Option<&ResultTab>,
) -> Option<ResultTab> {
    use crate::narrative::{Narrative, p_in, with_interval};
    let mut n = Narrative::new(params);
    let digits = crate::spec::read_output(params).0;
    let level = ci_label(read_confidence(params)).replace(" CI", " confidence interval");
    if let Some(pv) = p_in(tab, Some("Log-rank (Mantel-Cox) test"), "P value", 0) {
        n.question("Are the survival curves different? (log-rank test)");
        n.test(
            pv,
            "the populations had the same survival curve",
            "curves at least this different",
            "The difference between the curves is",
        );
        if let Some(pt) = p_in(tab, Some("Log-rank test for trend"), "P value", 0) {
            n.question("Does survival change steadily from the first group to the last? (log-rank test for trend)");
            n.test(pt, "there were no trend", "a trend this strong (or stronger)", "The trend is");
        }
    }
    let items: Vec<String> = medians
        .rows
        .iter()
        .map(|r| match r.cells.first() {
            Some(ResultValue::Number(m)) => {
                let interval = match r.cells.get(1) {
                    Some(ResultValue::Interval(a, b)) => Some((*a, *b)),
                    _ => None,
                };
                format!("{}: {}", r.label, with_interval(*m, interval, &level, digits))
            }
            _ => format!(
                "{}: undefined (more than half of the subjects are still alive at the end)",
                r.label
            ),
        })
        .collect();
    if !items.is_empty() {
        n.question("What is the median survival?");
        n.say(format!("{}.", items.join("; ")));
    }
    if let Some(row) = hazard.and_then(|h| h.rows.first())
        && let Some(ResultValue::Number(v)) = row.cells.first()
    {
        let interval = match row.cells.get(1) {
            Some(ResultValue::Interval(a, b)) => Some((*a, *b)),
            _ => None,
        };
        n.question("Size of the difference");
        n.say(format!(
            "Hazard ratio ({}) = {}.",
            row.label,
            with_interval(*v, interval, &level, digits)
        ));
    }
    n.finish()
}
