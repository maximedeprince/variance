//! Stratified 2×2 contingency tables: Cochran–Mantel–Haenszel test of conditional independence,
//! Mantel–Haenszel common odds ratio with Robins–Breslow–Greenland confidence interval, and
//! Breslow–Day test of homogeneity across strata (with optional Tarone adjustment).

use crate::build::{ci, ci_label, int, num, p, significant, stars, txt, yes_no};
use crate::input::{dataset_param, is_categorical, ordered_levels};
use crate::narrative::Narrative;
use crate::regression::forest_table;
use crate::spec::{
    ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence, read_output,
};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::format::format_sig;
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue};
use variance_core::table::VariableType;
use variance_stats::Interval;
use variance_stats::contingency::{CmhResult, cmh_test};

/// The options of the analysis *Stratified 2×2 Tables (Cochran–Mantel–Haenszel)*.
pub(super) fn cmh_params() -> Vec<ParamSpec> {
    let (data, opts) = ("Data", "Options");
    vec![
        ParamSpec::new(
            "layout",
            "Data layout",
            data,
            ParamKind::Choice {
                default: "counts",
                options: &[
                    ("counts", "Aggregated cell counts (one row per cell, with a count column)"),
                    ("raw", "Individual observations (one row per subject)"),
                ],
            },
        ),
        ParamSpec::new(
            "stratum",
            "Stratum variable (center, age group…)",
            data,
            ParamKind::Dataset(0),
        ),
        ParamSpec::new(
            "exposure",
            "Exposure / group variable (2 levels)",
            data,
            ParamKind::Dataset(1),
        ),
        ParamSpec::new("outcome", "Outcome variable (2 levels)", data, ParamKind::Dataset(2)),
        ParamSpec::new(
            "count",
            "Count variable (non-negative integers)",
            data,
            ParamKind::Dataset(3),
        )
        .disabled_when(&[("layout", &["raw"])]),
        ParamSpec::new(
            "continuity",
            "Continuity correction (Mantel–Haenszel χ²)",
            opts,
            ParamKind::Bool(true),
        ),
        ParamSpec::new(
            "tarone",
            "Tarone's adjustment (Breslow–Day test)",
            opts,
            ParamKind::Bool(true),
        ),
        confidence_param(),
        alpha_param(),
    ]
}

/// Extracted stratified 2×2 tables ready for [`cmh_test`].
struct StratifiedTables {
    strata_names: Vec<String>,
    exposure_levels: [String; 2],
    outcome_levels: [String; 2],
    tables: Vec<[f64; 4]>,
    incomplete: usize,
}

/// Resolves and validates the `(stratum, exposure, outcome, optional count)` column indices.
fn resolve_columns(
    input: &AnalysisInput<'_>,
) -> AnalysisResult<(usize, usize, usize, Option<usize>)> {
    let t = input.table;
    let counts_mode = input.params.str("layout", "counts") != "raw";
    let need = if counts_mode { 4 } else { 3 };
    if t.datasets.len() < need {
        return Err(input_err(if counts_mode {
            "Stratified 2×2 tables with counts need 4 variables (stratum, exposure, outcome, count); \
             or switch the data layout to 'Individual observations (one row per subject)'"
        } else {
            "Stratified 2×2 tables need at least 3 variables (stratum, exposure, outcome)"
        }));
    }
    let s_col = dataset_param(input, "stratum", 0);
    let e_col = dataset_param(input, "exposure", 1);
    let o_col = dataset_param(input, "outcome", 2);
    let c_col = if counts_mode { Some(dataset_param(input, "count", 3)) } else { None };
    let mut chosen = vec![s_col, e_col, o_col];
    if let Some(c) = c_col {
        chosen.push(c);
    }
    for i in 0..chosen.len() {
        for j in (i + 1)..chosen.len() {
            if chosen[i] == chosen[j] {
                return Err(input_err(
                    "Stratum, exposure, outcome, and count variables must be distinct columns",
                ));
            }
        }
    }
    if let Some(c) = c_col
        && (is_categorical(t, c) || t.variable_type(c) == VariableType::Label)
    {
        return Err(input_err("The count variable must contain non-negative integer counts"));
    }
    Ok((s_col, e_col, o_col, c_col))
}

/// Reads either aggregated count rows or subject-level rows into K 2×2 tables.
fn read_strata(input: &AnalysisInput<'_>) -> AnalysisResult<StratifiedTables> {
    let t = input.table;
    let (s_col, e_col, o_col, c_col) = resolve_columns(input)?;

    let mut rows: Vec<(String, String, String, f64)> = Vec::new();
    let mut incomplete = 0_usize;
    for r in 0..t.used_rows() {
        let sv = t.category(s_col, r);
        let ev = t.category(e_col, r);
        let ov = t.category(o_col, r);
        let cv = c_col.map(|c| t.value(c, 0, r));
        let any = sv.is_some() || ev.is_some() || ov.is_some() || cv.flatten().is_some();
        if !any {
            continue;
        }
        let (Some(s), Some(e), Some(o)) = (sv, ev, ov) else {
            incomplete += 1;
            continue;
        };
        let weight = if let Some(opt_w) = cv {
            let Some(w) = opt_w else {
                incomplete += 1;
                continue;
            };
            if !w.is_finite() || w < 0.0 || w.fract() != 0.0 {
                return Err(input_err(format!(
                    "Count variable '{}' must contain non-negative integers (row {} has {w})",
                    t.datasets[c_col.unwrap_or(0)].title,
                    r + 1
                )));
            }
            w
        } else {
            1.0
        };
        rows.push((s, e, o, weight));
    }
    if rows.is_empty() {
        return Err(input_err("No complete rows found for the selected variables"));
    }

    let s_obs: Vec<String> = rows.iter().map(|r| r.0.clone()).collect();
    let e_obs: Vec<String> = rows.iter().map(|r| r.1.clone()).collect();
    let o_obs: Vec<String> = rows.iter().map(|r| r.2.clone()).collect();
    let strata_names = ordered_levels(t, s_col, &s_obs);
    let e_levels = ordered_levels(t, e_col, &e_obs);
    let o_levels = ordered_levels(t, o_col, &o_obs);
    if strata_names.len() < 2 {
        return Err(input_err(format!(
            "Cochran-Mantel-Haenszel test requires at least two strata (found {})",
            strata_names.len()
        )));
    }
    if e_levels.len() != 2 {
        return Err(input_err(format!(
            "The exposure variable must have exactly two categories (found {})",
            e_levels.len()
        )));
    }
    if o_levels.len() != 2 {
        return Err(input_err(format!(
            "The outcome variable must have exactly two categories (found {})",
            o_levels.len()
        )));
    }

    let mut tables = vec![[0.0_f64; 4]; strata_names.len()];
    for (s, e, o, w) in rows {
        let si = strata_names.iter().position(|x| *x == s).unwrap_or(0);
        let ei = usize::from(e == e_levels[1]);
        let oi = usize::from(o == o_levels[1]);
        tables[si][ei * 2 + oi] += w;
    }
    Ok(StratifiedTables {
        strata_names,
        exposure_levels: [e_levels[0].clone(), e_levels[1].clone()],
        outcome_levels: [o_levels[0].clone(), o_levels[1].clone()],
        tables,
        incomplete,
    })
}

/// Runs the analysis *Stratified 2×2 Tables (Cochran–Mantel–Haenszel)*.
pub(super) fn run_cmh(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let alpha = input.params.f64("alpha", 0.05);
    let continuity = input.params.bool("continuity", true);
    let tarone = input.params.bool("tarone", true);
    let data = read_strata(input)?;
    let res = cmh_test(&data.tables, continuity, tarone, conf)?;

    let main = main_tab(input.input_name, &data, &res, conf, alpha);
    let strata = strata_tab(&data, &res, conf);
    let forest = build_forest(&data, &res, conf);
    let mut book =
        ResultBook { tabs: vec![main, strata], outputs: vec![forest], ..Default::default() };

    if data.incomplete > 0 {
        book.warnings.push(format!(
            "{} row(s) with missing values were excluded from the stratified analysis.",
            data.incomplete
        ));
    }
    if res.informative_strata < res.strata.len() {
        let skipped = res.strata.len() - res.informative_strata;
        book.warnings.push(format!(
            "{skipped} stratum(a) had a zero row or column total and did not contribute to the \
             CMH variance or the Breslow-Day test."
        ));
    }
    if res.breslow_day.is_none() {
        book.warnings.push(
            "Breslow-Day test of homogeneity requires at least two informative strata and a \
             finite, positive common odds ratio."
                .into(),
        );
    }
    book.tabs.extend(cmh_story(input, &data, &res, conf));
    Ok(book)
}

/// Main CMH summary tab (test, common & crude OR, Breslow–Day homogeneity, sample size).
fn main_tab(
    input_name: &str,
    data: &StratifiedTables,
    res: &CmhResult,
    conf: f64,
    alpha: f64,
) -> ResultTab {
    let mut tab = ResultTab::new("Mantel-Haenszel test", vec!["Value".into()]);
    tab.row("Input table", vec![txt(input_name)]);
    tab.row(
        "2×2 orientation",
        vec![txt(format!(
            "({} vs. {}) × ({} vs. {})",
            data.exposure_levels[0],
            data.exposure_levels[1],
            data.outcome_levels[0],
            data.outcome_levels[1],
        ))],
    );
    tab.header("Cochran-Mantel-Haenszel test");
    tab.row("CMH chi-square", vec![num(res.statistic)]);
    tab.row("Continuity correction", vec![yes_no(res.continuity)]);
    tab.row("df", vec![num(res.df)]);
    tab.row("P value", vec![p(res.p)]);
    tab.row("Significance code", vec![stars(res.p)]);
    tab.row(format!("Significant at α = {alpha}"), vec![significant(res.p, alpha)]);

    tab.header("Odds ratio");
    tab.row("Common odds ratio (Mantel-Haenszel)", vec![num(res.common_or)]);
    tab.row(
        format!("{} of common odds ratio (Robins-Breslow-Greenland)", ci_label(conf)),
        vec![ci(res.common_or_ci)],
    );
    tab.row("Crude (pooled) odds ratio", vec![num(res.crude_or)]);
    tab.row(format!("{} of crude odds ratio (Woolf)", ci_label(conf)), vec![ci(res.crude_or_ci)]);

    tab.header("Breslow-Day test of homogeneity");
    if let Some(bd) = &res.breslow_day {
        tab.row("Breslow-Day chi-square", vec![num(bd.statistic)]);
        tab.row("Tarone's adjustment", vec![yes_no(bd.tarone)]);
        tab.row("df", vec![num(bd.df)]);
        tab.row("P value", vec![p(bd.p)]);
        tab.row("Significance code", vec![stars(bd.p)]);
        tab.row(
            format!("Odds ratios differ across strata (P < {alpha})?"),
            vec![significant(bd.p, alpha)],
        );
    } else {
        tab.row("Breslow-Day chi-square", vec![ResultValue::Empty]);
        tab.row("Tarone's adjustment", vec![yes_no(false)]);
        tab.row("df", vec![ResultValue::Empty]);
        tab.row("P value", vec![ResultValue::Empty]);
    }

    tab.header("Sample size");
    tab.row("Total observations", vec![int(res.total_n.round() as usize)]);
    tab.row("Strata", vec![int(res.strata.len())]);
    tab.row("Informative strata", vec![int(res.informative_strata)]);
    tab.row("Incomplete rows excluded", vec![int(data.incomplete)]);
    tab
}

/// Per-stratum 2×2 counts, odds ratios and Woolf confidence intervals, plus the pooled table.
fn strata_tab(data: &StratifiedTables, res: &CmhResult, conf: f64) -> ResultTab {
    let [e0, e1] = &data.exposure_levels;
    let [o0, o1] = &data.outcome_levels;
    let mut tab = ResultTab::new(
        "Strata",
        vec![
            format!("a ({e0}, {o0})"),
            format!("b ({e0}, {o1})"),
            format!("c ({e1}, {o0})"),
            format!("d ({e1}, {o1})"),
            "Total".into(),
            "Odds ratio".into(),
            ci_label(conf),
        ],
    );
    for (name, st) in data.strata_names.iter().zip(&res.strata) {
        tab.row(
            name.clone(),
            vec![
                int(st.counts[0].round() as usize),
                int(st.counts[1].round() as usize),
                int(st.counts[2].round() as usize),
                int(st.counts[3].round() as usize),
                int(st.total.round() as usize),
                num(st.odds_ratio),
                ci(st.odds_ratio_ci),
            ],
        );
    }
    tab.row(
        "Pooled (crude)",
        vec![
            int(res.pooled[0].round() as usize),
            int(res.pooled[1].round() as usize),
            int(res.pooled[2].round() as usize),
            int(res.pooled[3].round() as usize),
            int(res.total_n.round() as usize),
            num(res.crude_or),
            ci(res.crude_or_ci),
        ],
    );
    tab
}

/// Output table for a forest plot of per-stratum, common Mantel–Haenszel, and crude odds ratios.
fn build_forest(data: &StratifiedTables, res: &CmhResult, conf: f64) -> OutputTable {
    let mut names = Vec::with_capacity(res.strata.len() + 2);
    let mut vals: Vec<(f64, Interval)> = Vec::with_capacity(res.strata.len() + 2);
    for (name, st) in data.strata_names.iter().zip(&res.strata) {
        if st.odds_ratio.is_finite() && st.odds_ratio > 0.0 && st.odds_ratio_ci.lower.is_finite() {
            names.push(name.clone());
            vals.push((st.odds_ratio, st.odds_ratio_ci));
        }
    }
    if res.common_or.is_finite() && res.common_or > 0.0 {
        names.push("Common (Mantel-Haenszel)".into());
        vals.push((res.common_or, res.common_or_ci));
    }
    if res.crude_or.is_finite() && res.crude_or > 0.0 {
        names.push("Crude (pooled)".into());
        vals.push((res.crude_or, res.crude_or_ci));
    }
    OutputTable {
        name: format!("Forest plot: odds ratios ({})", ci_label(conf)),
        table: forest_table(&names, &vals, "Odds ratio"),
    }
}

/// Plain-language narrative summary of the CMH test, common vs. crude OR, and homogeneity test.
fn cmh_story(
    input: &AnalysisInput<'_>,
    data: &StratifiedTables,
    res: &CmhResult,
    conf: f64,
) -> Option<ResultTab> {
    let mut n = Narrative::new(input.params);
    let digits = read_output(input.params).0;
    let level = ci_label(conf).replace(" CI", " confidence interval");
    n.question(format!(
        "Are {} and {} associated after adjusting for the {} strata? (Cochran-Mantel-Haenszel test)",
        data.exposure_levels.join("/"),
        data.outcome_levels.join("/"),
        res.strata.len(),
    ));
    n.say(format!(
        "Across {} observations in {} strata ({} informative), CMH χ² = {} (df = 1{}).",
        res.total_n.round() as usize,
        res.strata.len(),
        res.informative_strata,
        format_sig(res.statistic, digits),
        if res.continuity { ", with continuity correction" } else { "" },
    ));
    n.test(
        res.p,
        "exposure and outcome were conditionally independent within every stratum",
        "a stratified association at least this strong",
        "The stratified association is",
    );
    if res.common_or.is_finite() {
        n.question("Common vs. crude odds ratio");
        let interval = res
            .common_or_ci
            .lower
            .is_finite()
            .then_some((res.common_or_ci.lower, res.common_or_ci.upper));
        let common_str = crate::narrative::with_interval(res.common_or, interval, &level, digits);
        if res.crude_or.is_finite() {
            let mut msg = format!(
                "Mantel-Haenszel common odds ratio = {common_str}; crude (unstratified) odds \
                 ratio = {}.",
                format_sig(res.crude_or, digits),
            );
            let reversed = (res.common_or > 1.0 && res.crude_or < 1.0)
                || (res.common_or < 1.0 && res.crude_or > 1.0);
            if reversed {
                msg.push_str(
                    " The crude and adjusted odds ratios lie on opposite sides of 1 (Simpson's \
                     paradox), showing strong confounding by stratum.",
                );
            }
            n.say(msg);
        } else {
            n.say(format!("Mantel-Haenszel common odds ratio = {common_str}."));
        }
    }
    if let Some(bd) = &res.breslow_day {
        n.question("Homogeneity across strata (Breslow-Day test)");
        n.say(format!(
            "Breslow-Day χ² = {} (df = {}{}).",
            format_sig(bd.statistic, digits),
            format_sig(bd.df, digits),
            if bd.tarone { ", Tarone-adjusted" } else { "" },
        ));
        n.test(
            bd.p,
            "the true odds ratio were the same in every stratum",
            "variation among stratum odds ratios at least this large",
            "Heterogeneity of odds ratios across strata is",
        );
    }
    n.finish()
}
