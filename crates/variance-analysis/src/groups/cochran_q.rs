//! Cochran's Q test for repeated binary (0/1) responses across matched conditions on the
//! same subjects, with Wilson confidence intervals per condition and pairwise McNemar
//! post-hoc comparisons.

use crate::build::{ci, ci_label, grouped_table, int, num, p, significant, stars, txt, yes_no};
use crate::input::{is_categorical, mv_numeric, row_value};
use crate::narrative::{Narrative, percent};
use crate::spec::{
    ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence, read_output,
};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::format::format_sig;
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue};
use variance_core::table::{TableKind, VariableType};
use variance_stats::contingency::{CochranQ, PairwiseMcNemar, cochran_q};
use variance_stats::padjust::PAdjust;

/// The options of the analysis *Cochran's Q Test (Repeated Proportions)*.
pub(super) fn cochran_q_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec {
            help: "Leave empty to include every selected numeric column of the table (coded 0/1).",
            ..ParamSpec::new("conditions", "Conditions to compare", "Options", ParamKind::Datasets)
        },
        ParamSpec::new(
            "pairwise",
            "Pairwise McNemar comparisons",
            "Options",
            ParamKind::Bool(true),
        ),
        ParamSpec::new(
            "pairwise_test",
            "Pairwise McNemar P value",
            "Options",
            ParamKind::Choice {
                default: "exact",
                options: &[
                    ("exact", "Exact (binomial test on discordant pairs)"),
                    ("chi_cc", "McNemar chi-square (continuity-corrected)"),
                    ("chi", "McNemar chi-square (uncorrected)"),
                ],
            },
        )
        .disabled_when(&[("pairwise", &["false"])]),
        ParamSpec::new(
            "correction",
            "Multiple comparisons correction",
            "Options",
            ParamKind::Choice {
                default: "holm",
                options: &[
                    ("holm", "Holm"),
                    ("bonferroni", "Bonferroni"),
                    ("holm_sidak", "Holm-Šídák"),
                    ("fdr_bh", "Benjamini-Hochberg (FDR)"),
                    ("none", "None (no correction)"),
                ],
            },
        )
        .disabled_when(&[("pairwise", &["false"])]),
        confidence_param(),
        alpha_param(),
    ]
}

/// Parses the pairwise McNemar variant option.
fn read_pairwise_test(key: &str) -> PairwiseMcNemar {
    match key {
        "chi_cc" => PairwiseMcNemar::ChiSquareContinuity,
        "chi" => PairwiseMcNemar::ChiSquare,
        _ => PairwiseMcNemar::Exact,
    }
}

/// Parses the multiple comparisons adjustment option.
fn read_correction(key: &str) -> PAdjust {
    match key {
        "bonferroni" => PAdjust::Bonferroni,
        "holm_sidak" => PAdjust::HolmSidak,
        "fdr_bh" => PAdjust::BenjaminiHochberg,
        "none" => PAdjust::None,
        _ => PAdjust::Holm,
    }
}

/// Resolves selected binary columns from either a `MultipleVariables` or `Column` table.
fn binary_rows(input: &AnalysisInput<'_>) -> AnalysisResult<(Vec<String>, Vec<Vec<bool>>, usize)> {
    let t = input.table;
    let is_numeric = |d: usize| {
        d < t.datasets.len()
            && (t.kind != TableKind::MultipleVariables
                || (!is_categorical(t, d) && t.variable_type(d) != VariableType::Label))
    };
    let explicit = input.params.numbers("conditions");
    let cols: Vec<usize> = if explicit.is_empty() {
        input.datasets.iter().copied().filter(|&d| is_numeric(d)).collect()
    } else {
        let mut seen = Vec::new();
        for v in explicit {
            let d = v as usize;
            if is_numeric(d) && !seen.contains(&d) {
                seen.push(d);
            }
        }
        seen
    };
    if cols.len() < 2 {
        return Err(input_err("Cochran's Q test needs at least two binary (0/1) columns"));
    }
    let names: Vec<String> = cols.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let total_rows = t.used_rows();
    let raw_cols: Vec<Vec<f64>> = if t.kind == TableKind::MultipleVariables {
        cols.iter().map(|&d| mv_numeric(t, d)).collect()
    } else {
        cols.iter()
            .map(|&d| (0..total_rows).map(|r| row_value(t, d, r).unwrap_or(f64::NAN)).collect())
            .collect()
    };
    let mut rows = Vec::new();
    let mut incomplete = 0_usize;
    for r in 0..total_rows {
        let vals: Vec<f64> =
            raw_cols.iter().map(|c| c.get(r).copied().unwrap_or(f64::NAN)).collect();
        let any_present = vals.iter().any(|v| v.is_finite());
        if !any_present {
            continue;
        }
        if !vals.iter().all(|v| v.is_finite()) {
            incomplete += 1;
            continue;
        }
        let mut row = Vec::with_capacity(cols.len());
        for (j, &v) in vals.iter().enumerate() {
            if v == 0.0 {
                row.push(false);
            } else if v == 1.0 {
                row.push(true);
            } else {
                return Err(input_err(format!(
                    "Cochran's Q test requires binary responses (0 or 1); column '{}' row {} has {v}",
                    names[j],
                    r + 1
                )));
            }
        }
        rows.push(row);
    }
    Ok((names, rows, incomplete))
}

/// Runs the analysis *Cochran's Q Test (Repeated Proportions)*.
pub(super) fn run_cochran_q(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let alpha = input.params.f64("alpha", 0.05);
    let do_pairwise = input.params.bool("pairwise", true);
    let pw_test = read_pairwise_test(input.params.str("pairwise_test", "exact"));
    let method = read_correction(input.params.str("correction", "holm"));
    let (names, rows, incomplete) = binary_rows(input)?;
    let res = cochran_q(&rows, pw_test, method, conf)?;

    let main_tab = summary_tab(input.input_name, &res, names.len(), incomplete, alpha);
    let cond_tab = conditions_tab(&names, &res, conf);
    let mut tabs = vec![main_tab, cond_tab];
    if do_pairwise {
        tabs.push(pairwise_tab(&names, &res, pw_test, method, alpha));
    }
    let chart_cols = vec![(
        "Positive (%)".to_string(),
        res.conditions.iter().map(|c| 100.0 * c.proportion).collect(),
    )];
    let mut book = ResultBook {
        tabs,
        outputs: vec![OutputTable {
            name: "Positive percentages".into(),
            table: grouped_table(&names, &chart_cols, TableKind::Grouped),
        }],
        ..Default::default()
    };
    if incomplete > 0 {
        book.warnings.push(format!(
            "{incomplete} subject(s) with missing responses were excluded from all conditions."
        ));
    }
    book.tabs.extend(cochran_story(input, &names, &res, do_pairwise, alpha));
    Ok(book)
}

/// Main Cochran's Q summary tab.
fn summary_tab(
    input_name: &str,
    res: &CochranQ,
    k: usize,
    incomplete: usize,
    alpha: f64,
) -> ResultTab {
    let mut tab = ResultTab::new("Cochran's Q test", vec!["Value".into()]);
    tab.row("Input table", vec![txt(input_name)]);
    tab.header("Cochran's Q test");
    tab.row("Cochran's Q", vec![num(res.q)]);
    tab.row("df", vec![num(res.df)]);
    tab.row("P value", vec![p(res.p)]);
    tab.row("Significance code", vec![stars(res.p)]);
    tab.row(format!("Significant at α = {alpha}"), vec![significant(res.p, alpha)]);
    tab.header("Sample size");
    tab.row("Complete subjects", vec![int(res.subjects)]);
    tab.row("Incomplete subjects excluded", vec![int(incomplete)]);
    tab.row("Discordant subjects", vec![int(res.discordant_subjects)]);
    tab.row("Number of conditions", vec![int(k)]);
    tab
}

/// Per-condition counts, proportions and Wilson CIs.
fn conditions_tab(names: &[String], res: &CochranQ, conf: f64) -> ResultTab {
    let mut tab = ResultTab::new(
        "Conditions",
        vec!["Positives".into(), "Negatives".into(), "Proportion".into(), ci_label(conf)],
    );
    for (name, c) in names.iter().zip(&res.conditions) {
        tab.row(
            name.clone(),
            vec![
                int(c.positives),
                int(c.total.saturating_sub(c.positives)),
                num(c.proportion),
                ci(c.ci),
            ],
        );
    }
    tab
}

/// Pairwise McNemar comparison table.
fn pairwise_tab(
    names: &[String],
    res: &CochranQ,
    pw_test: PairwiseMcNemar,
    method: PAdjust,
    alpha: f64,
) -> ResultTab {
    let test_label = match pw_test {
        PairwiseMcNemar::Exact => "Exact binomial McNemar",
        PairwiseMcNemar::ChiSquareContinuity => "McNemar chi-square (continuity-corrected)",
        PairwiseMcNemar::ChiSquare => "McNemar chi-square (uncorrected)",
    };
    let mut tab = ResultTab::new(
        "Pairwise McNemar",
        vec![
            "b (1, 0)".into(),
            "c (0, 1)".into(),
            "Difference".into(),
            "P value (raw)".into(),
            "Adjusted P Value".into(),
            "Summary".into(),
            "Significant?".into(),
        ],
    );
    tab.row(format!("{test_label} ({})", method.label()), vec![]);
    for pair in &res.pairs {
        tab.row(
            format!("{} vs. {}", names[pair.i], names[pair.j]),
            vec![
                int(pair.b),
                int(pair.c),
                num(pair.diff),
                p(pair.p_raw),
                p(pair.p_adj),
                stars(pair.p_adj),
                if pair.p_adj.is_finite() {
                    yes_no(pair.p_adj <= alpha)
                } else {
                    ResultValue::Empty
                },
            ],
        );
    }
    tab
}

/// Plain-language narrative summary.
fn cochran_story(
    input: &AnalysisInput<'_>,
    names: &[String],
    res: &CochranQ,
    do_pairwise: bool,
    alpha: f64,
) -> Option<ResultTab> {
    let mut n = Narrative::new(input.params);
    let digits = read_output(input.params).0;
    n.question(format!(
        "Do the positive response proportions differ across the {} matched conditions? (Cochran's Q test)",
        names.len()
    ));
    n.say(format!(
        "Across {} complete subjects ({} discordant), Cochran's Q = {} (df = {}).",
        res.subjects,
        res.discordant_subjects,
        format_sig(res.q, digits),
        format_sig(res.df, digits),
    ));
    n.test(
        res.p,
        "all conditions had the same positive response proportion",
        "differences across conditions at least this large",
        "The difference across conditions is",
    );
    let props: Vec<String> = names
        .iter()
        .zip(&res.conditions)
        .map(|(nm, c)| format!("{nm}: {} ({}/{})", percent(c.proportion), c.positives, c.total))
        .collect();
    n.question("Response proportions");
    n.say(format!("{}.", props.join("; ")));
    if do_pairwise && !res.pairs.is_empty() {
        let sig: Vec<String> = res
            .pairs
            .iter()
            .filter(|pair| pair.p_adj <= alpha)
            .map(|pair| format!("{} vs. {}", names[pair.i], names[pair.j]))
            .collect();
        n.question("Pairwise McNemar comparisons");
        if sig.is_empty() {
            n.say(format!("No pairwise difference reached significance at α = {alpha}."));
        } else {
            n.say(format!(
                "Significant pairwise differences (adjusted P ≤ {alpha}): {}.",
                sig.join(", ")
            ));
        }
    }
    n.finish()
}
