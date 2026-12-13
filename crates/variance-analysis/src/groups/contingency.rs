//! Contingency tables: association tests (chi-square, Fisher's exact test, chi-square for
//! trend), relative risk, odds ratio, sensitivity…; and McNemar's test for paired
//! proportions.

use crate::build::{ci, ci_label, int, num, p, significant, stars, txt};
use crate::spec::{
    ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence, read_tail,
};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::params::ParamSet;
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue};
use variance_core::table::TableKind;
use variance_stats::contingency::{
    FISHER_RC_MC_REPLICATES, FISHER_RC_MC_SEED, FISHER_RC_WORK_LIMIT, chi_square, chi_square_trend,
    fisher_exact, fisher_exact_rc, two_by_two,
};
use variance_stats::proportion::ProportionCi;
use variance_stats::{Interval, Tail};

// ------------------------------------------------------------------ contingency
/// The options of the analysis *Contingency Table Tests*.
pub(super) fn contingency_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "test",
            "Test",
            "Main calculations",
            ParamKind::Choice {
                default: "auto",
                options: &[
                    ("auto", "Fisher's exact test for 2×2, chi-square otherwise"),
                    ("fisher", "Fisher's exact test"),
                    ("chi_yates", "Chi-square with Yates' continuity correction"),
                    ("chi", "Chi-square"),
                    ("trend", "Chi-square test for trend"),
                ],
            },
        ),
        ParamSpec::new(
            "tail",
            "P value",
            "Main calculations",
            ParamKind::Choice {
                default: "two",
                options: &[
                    ("two", "Two-tailed"),
                    ("greater", "One-tailed"),
                    ("less", "One-tailed (other direction)"),
                ],
            },
        ),
        ParamSpec::new(
            "effect",
            "Effect size (2×2)",
            "Main calculations",
            ParamKind::Choice {
                default: "rr",
                options: &[
                    ("rr", "Relative risk, difference between proportions, NNT"),
                    ("or", "Odds ratio"),
                    ("diag", "Diagnostic measures (sensitivity, specificity, predictive values)"),
                ],
            },
        ),
        ParamSpec::new(
            "ci_method",
            "Method for proportions",
            "Options",
            ParamKind::Choice {
                default: "wilson",
                options: &[
                    ("wilson", "Wilson score (recommended)"),
                    ("exact", "Clopper-Pearson (exact)"),
                    ("wald", "Wald"),
                ],
            },
        ),
        confidence_param(),
        alpha_param(),
    ]
}

/// The options of the analysis *McNemar's Test (Paired Proportions)*.
pub(super) fn mcnemar_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "test",
            "P value",
            "Options",
            ParamKind::Choice {
                default: "exact",
                options: &[
                    ("exact", "Exact (binomial test on the discordant pairs)"),
                    ("chi", "Chi-square (McNemar)"),
                ],
            },
        ),
        ParamSpec::new(
            "continuity",
            "Continuity correction of the chi-square (Edwards)",
            "Options",
            ParamKind::Bool(true),
        )
        .disabled_when(&[("test", &["exact"])]),
        confidence_param(),
        alpha_param(),
    ]
}

/// McNemar's test: a 2×2 table of pairs, rows = first condition (positive, negative),
/// columns = second condition (positive, negative). Only the discordant pairs b (positive
/// then negative) and c (negative then positive) carry information on the difference.
pub(super) fn run_mcnemar(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    use variance_stats::dist::{Continuous, Normal, chi2_sf};
    use variance_stats::proportion::{binomial_test, proportion_ci};
    let t = input.table;
    let conf = read_confidence(input.params);
    let alpha = input.params.f64("alpha", 0.05);
    let cols: Vec<usize> = input.datasets.iter().copied().take(2).collect();
    let rows: Vec<usize> = (0..t.n_rows)
        .filter(|&r| cols.iter().all(|&d| t.value(d, 0, r).is_some()))
        .take(2)
        .collect();
    if cols.len() < 2 || rows.len() < 2 {
        return Err(input_err(
            "McNemar's test needs a 2×2 table of pairs: rows = first condition (+, −), columns = second condition (+, −)",
        ));
    }
    let cell = |r: usize, c: usize| t.value(cols[c], 0, rows[r]).unwrap_or(0.0);
    let (a, b, c, d) = (cell(0, 0), cell(0, 1), cell(1, 0), cell(1, 1));
    if [a, b, c, d].iter().any(|v| *v < 0.0 || v.fract() != 0.0) {
        return Err(input_err("the table must contain counts of pairs (non-negative integers)"));
    }
    let n = a + b + c + d;
    let disc = b + c;
    let names = (t.row_label(rows[0]), t.row_label(rows[1]));
    let titles = (t.datasets[cols[0]].title.clone(), t.datasets[cols[1]].title.clone());
    let mut tab = ResultTab::new("McNemar's test", vec!["Value".into()]);
    tab.row("Input table", vec![txt(input.input_name)]);
    tab.header("Discordant pairs");
    tab.row(format!("{} and {} (b)", names.0, titles.1), vec![int(b as usize)]);
    tab.row(format!("{} and {} (c)", names.1, titles.0), vec![int(c as usize)]);
    tab.header("Test");
    let exact = if disc > 0.0 { binomial_test(b as u64, disc as u64, 0.5, Tail::Two) } else { 1.0 };
    let corr = if input.params.bool("continuity", true) { 1.0 } else { 0.0 };
    let chi = if disc > 0.0 { ((b - c).abs() - corr).max(0.0).powi(2) / disc } else { f64::NAN };
    let p_chi = if chi.is_finite() { chi2_sf(chi, 1.0) } else { f64::NAN };
    let use_exact = input.params.str("test", "exact") == "exact";
    let pv = if use_exact { exact } else { p_chi };
    tab.row("Exact P value (binomial, two-tailed)", vec![p(exact)]);
    tab.row(
        if corr > 0.0 {
            "Chi-square, df = 1 (with continuity correction)"
        } else {
            "Chi-square, df = 1"
        },
        vec![num(chi)],
    );
    tab.row("P value (chi-square)", vec![p(p_chi)]);
    tab.row("P value used", vec![txt(if use_exact { "Exact" } else { "Chi-square" })]);
    tab.row("Significance code", vec![stars(pv)]);
    tab.row(format!("Difference significant at α = {alpha}"), vec![significant(pv, alpha)]);
    tab.header("Effect size");
    // Conditional odds ratio b/c, exact interval from the Clopper-Pearson interval of
    // b / (b + c).
    let odds = if c > 0.0 { b / c } else { f64::INFINITY };
    let pi = proportion_ci(b, disc, conf, ProportionCi::ClopperPearson);
    let to_odds = |q: f64| if q < 1.0 { q / (1.0 - q) } else { f64::INFINITY };
    tab.row("Odds ratio (b / c)", vec![if disc > 0.0 { num(odds) } else { ResultValue::Empty }]);
    if disc > 0.0 {
        tab.row(
            format!("{} of the odds ratio (exact)", ci_label(conf)),
            vec![crate::build::ci2(to_odds(pi.lower), to_odds(pi.upper))],
        );
    }
    let p1 = (a + b) / n;
    let p2 = (a + c) / n;
    let diff = (b - c) / n;
    let se = (disc - (b - c).powi(2) / n).max(0.0).sqrt() / n;
    let z = Normal::STANDARD.quantile(0.5 + conf / 2.0);
    tab.row(format!("Proportion {} in the first condition (row 1)", names.0), vec![num(p1)]);
    tab.row(format!("Proportion {} in the second condition (column 1)", titles.0), vec![num(p2)]);
    tab.row("Difference (first − second)", vec![num(diff)]);
    tab.row(
        format!("{} of the difference (Wald)", ci_label(conf)),
        vec![crate::build::ci2(diff - z * se, diff + z * se)],
    );
    tab.header("Sample sizes");
    tab.row("Number of pairs", vec![int(n as usize)]);
    Ok(ResultBook { tabs: vec![tab], ..Default::default() })
}

/// Runs the analysis *Contingency Table Tests*.
pub(super) fn run_contingency(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let alpha = input.params.f64("alpha", 0.05);
    let (table, row_names) = counts(input)?;
    let is_2x2 = table.len() == 2 && table[0].len() == 2;
    let mut test = input.params.str("test", "auto").to_string();
    if test == "auto" {
        test = if is_2x2 { "fisher".into() } else { "chi".into() };
    }
    let mut tab = ResultTab::new("Contingency results", vec!["Value".into()]);
    tab.row("Input table", vec![txt(input.input_name)]);
    let mut book = ResultBook::default();
    match test.as_str() {
        "fisher" => {
            let tail = read_tail(input.params);
            tab.header("Fisher's exact test");
            let pv = if is_2x2 {
                let (a, b, c, d) = (
                    table[0][0] as u64,
                    table[0][1] as u64,
                    table[1][0] as u64,
                    table[1][1] as u64,
                );
                let pv = fisher_exact(a, b, c, d, tail);
                tab.row("P value", vec![p(pv)]);
                tab.row("Significance code", vec![stars(pv)]);
                tab.row(
                    "Sides of the test",
                    vec![txt(if tail == Tail::Two { "Two-sided" } else { "One-sided" })],
                );
                pv
            } else {
                let u64_table: Vec<Vec<u64>> =
                    table.iter().map(|row| row.iter().map(|&v| v as u64).collect()).collect();
                let res = fisher_exact_rc(
                    &u64_table,
                    FISHER_RC_WORK_LIMIT,
                    FISHER_RC_MC_REPLICATES,
                    FISHER_RC_MC_SEED,
                )?;
                tab.row("P value", vec![p(res.p)]);
                tab.row("Significance code", vec![stars(res.p)]);
                tab.row("Sides of the test", vec![txt("Two-sided")]);
                tab.row("Calculation", vec![txt(if res.exact { "Exact" } else { "Monte Carlo" })]);
                if !res.exact {
                    tab.row("Simulated tables", vec![int(res.simulations)]);
                    tab.row("Random seed", vec![int(res.seed as usize)]);
                    book.warnings.push(
                        "Exact R×C enumeration exceeded the work limit: the P value was estimated \
                         by fixed-seed Monte Carlo simulation (Patefield's algorithm)."
                            .into(),
                    );
                }
                if tail != Tail::Two {
                    book.warnings.push(
                        "Fisher's exact test on tables larger than 2×2 is always two-sided.".into(),
                    );
                }
                res.p
            };
            tab.row(format!("Significant at α = {alpha}"), vec![significant(pv, alpha)]);
        }
        "trend" => {
            let (chi, pv) = chi_square_trend(&table)?;
            tab.header("Chi-square test for trend");
            tab.row("Chi-square", vec![num(chi)]);
            tab.row("df", vec![num(1.0)]);
            tab.row("P value", vec![p(pv)]);
            tab.row("Significance code", vec![stars(pv)]);
            tab.row(
                format!("Is there a significant trend (P < {alpha})?"),
                vec![significant(pv, alpha)],
            );
        }
        _ => chi_square_rows(input, &table, &row_names, test == "chi_yates", &mut tab, &mut book)?,
    }
    if is_2x2 {
        book.tabs.insert(0, effect_size_tab(input, &table, conf));
    }
    book.tabs.insert(0, tab);
    book.outputs.push(row_percentages(input, &table, &row_names));
    book.tabs.extend(contingency_story(&book, input.params, conf));
    Ok(book)
}

/// The counts of the data sets selected, row by row, with the labels of the rows; rows with
/// a missing count are left out.
pub(super) fn counts(input: &AnalysisInput<'_>) -> AnalysisResult<(Vec<Vec<f64>>, Vec<String>)> {
    let t = input.table;
    let mut table: Vec<Vec<f64>> = Vec::new();
    let mut row_names = Vec::new();
    for r in 0..t.n_rows {
        let row: Vec<f64> =
            input.datasets.iter().map(|&d| t.value(d, 0, r).unwrap_or(f64::NAN)).collect();
        if row.iter().all(|v| v.is_finite()) {
            table.push(row);
            row_names.push(t.row_label(r));
        }
    }
    if table.len() < 2 || table[0].len() < 2 {
        return Err(input_err("enter counts in at least two rows and two columns"));
    }
    if table.iter().flatten().any(|v| *v < 0.0 || v.fract() != 0.0) {
        return Err(input_err("contingency tables must contain counts (non-negative integers)"));
    }
    Ok((table, row_names))
}

/// Chi-square test (with Yates' correction when asked), and the expected counts in a tab of
/// their own.
fn chi_square_rows(
    input: &AnalysisInput<'_>,
    table: &[Vec<f64>],
    row_names: &[String],
    yates: bool,
    tab: &mut ResultTab,
    book: &mut ResultBook,
) -> AnalysisResult<()> {
    let t = input.table;
    let alpha = input.params.f64("alpha", 0.05);
    let r = chi_square(table, yates)?;
    tab.header(if yates { "Chi-square with Yates' correction" } else { "Chi-square test" });
    tab.row("Chi-square", vec![num(r.statistic)]);
    tab.row("df", vec![num(r.df)]);
    tab.row("P value", vec![p(r.p)]);
    tab.row("Significance code", vec![stars(r.p)]);
    tab.row(format!("Significant at α = {alpha}"), vec![significant(r.p, alpha)]);
    if r.expected.iter().flatten().any(|e| *e < 5.0) {
        book.warnings.push(
            "Some expected counts are below 5: the chi-square approximation may be inaccurate."
                .into(),
        );
    }
    let mut et = ResultTab::new(
        "Expected counts",
        input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect(),
    );
    for (n, row) in row_names.iter().zip(&r.expected) {
        et.row(n.clone(), row.iter().map(|v| num(*v)).collect());
    }
    book.tabs.push(et);
    Ok(())
}

/// The effect measures of a 2 × 2 table chosen: relative risk (with the attributable risk
/// and the number needed to treat), odds ratio, or the measures of a diagnostic test.
fn effect_size_tab(input: &AnalysisInput<'_>, table: &[Vec<f64>], conf: f64) -> ResultTab {
    let method = match input.params.str("ci_method", "wilson") {
        "exact" => ProportionCi::ClopperPearson,
        "wald" => ProportionCi::Wald,
        _ => ProportionCi::WilsonBrown,
    };
    let m = two_by_two(table[0][0], table[0][1], table[1][0], table[1][1], conf, method);
    let mut eff = ResultTab::new("Effect size", vec!["Value".into(), ci_label(conf)]);
    match input.params.str("effect", "rr") {
        "or" => {
            eff.row("Odds ratio", vec![num(m.odds_ratio.0), ci(m.odds_ratio.1)]);
            eff.row(
                "1 / odds ratio",
                vec![
                    num(1.0 / m.odds_ratio.0),
                    ci(Interval::new(1.0 / m.odds_ratio.1.upper, 1.0 / m.odds_ratio.1.lower)),
                ],
            );
        }
        "diag" => {
            eff.row("Sensitivity", vec![num(m.sensitivity.0), ci(m.sensitivity.1)]);
            eff.row("Specificity", vec![num(m.specificity.0), ci(m.specificity.1)]);
            eff.row("Positive predictive value", vec![num(m.ppv.0), ci(m.ppv.1)]);
            eff.row("Negative predictive value", vec![num(m.npv.0), ci(m.npv.1)]);
            eff.row("Likelihood ratio", vec![num(m.likelihood_ratio)]);
        }
        _ => {
            eff.row("Relative risk", vec![num(m.relative_risk.0), ci(m.relative_risk.1)]);
            eff.row(
                "1 / relative risk",
                vec![
                    num(1.0 / m.relative_risk.0),
                    ci(Interval::new(1.0 / m.relative_risk.1.upper, 1.0 / m.relative_risk.1.lower)),
                ],
            );
            eff.row(
                "Attributable risk (difference)",
                vec![num(m.risk_difference.0), ci(m.risk_difference.1)],
            );
            eff.row("Number needed to treat (or harm)", vec![num(m.nnt)]);
            eff.row("Odds ratio", vec![num(m.odds_ratio.0), ci(m.odds_ratio.1)]);
        }
    }
    eff
}

/// The percentage of each count in its row, as a grouped table.
fn row_percentages(
    input: &AnalysisInput<'_>,
    table: &[Vec<f64>],
    row_names: &[String],
) -> OutputTable {
    let t = input.table;
    let cols: Vec<(String, Vec<f64>)> = (0..table[0].len())
        .map(|j| {
            (
                t.datasets[input.datasets[j]].title.clone(),
                table.iter().map(|row| 100.0 * row[j] / row.iter().sum::<f64>()).collect(),
            )
        })
        .collect();
    OutputTable {
        name: "Row percentages".into(),
        table: crate::build::grouped_table(row_names, &cols, TableKind::Grouped),
    }
}

/// Narrative results: the test of association (or of trend) and the size of the effect.
fn contingency_story(book: &ResultBook, params: &ParamSet, conf: f64) -> Option<ResultTab> {
    let mut n = crate::narrative::Narrative::new(params);
    let digits = crate::spec::read_output(params).0;
    if let Some(main) = book.tabs.first() {
        let test = crate::narrative::test_name(main).unwrap_or("Chi-square test").to_string();
        if let Some(pv) = crate::narrative::p_in(main, None, "P value", 0) {
            if test.contains("trend") {
                n.question(format!("Is there a linear trend down the rows? ({test})"));
                n.test(
                    pv,
                    "there were no trend in the population",
                    "a trend at least this strong",
                    "The trend is",
                );
            } else {
                n.question(format!("Are the rows and the columns associated? ({test})"));
                n.test(
                    pv,
                    "rows and columns were independent in the population",
                    "an association at least this strong",
                    "The association is",
                );
                if main.rows.iter().any(|r| r.label == "Simulated tables") {
                    n.say(
                        "Because exact enumeration of the R×C table exceeded the work limit, \
                         this P value was estimated by fixed-seed Monte Carlo simulation \
                         (Patefield's algorithm, 20,000 simulated tables).",
                    );
                }
            }
        }
    }
    if let Some(eff) = book.tabs.iter().find(|t| t.name == "Effect size") {
        let level = ci_label(conf).replace(" CI", " confidence interval");
        let items: Vec<String> = eff
            .rows
            .iter()
            .filter_map(|r| {
                let v = match r.cells.first()? {
                    ResultValue::Number(x) if x.is_finite() => *x,
                    _ => return None,
                };
                let interval = match r.cells.get(1) {
                    Some(ResultValue::Interval(a, b)) => Some((*a, *b)),
                    _ => None,
                };
                Some(format!(
                    "{} = {}",
                    r.label,
                    crate::narrative::with_interval(v, interval, &level, digits)
                ))
            })
            .collect();
        if !items.is_empty() {
            n.question("Size of the effect");
            n.say(format!("{}.", items.join("; ")));
        }
    }
    n.finish()
}
