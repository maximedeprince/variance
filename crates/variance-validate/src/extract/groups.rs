//! Group comparisons: t tests and their nonparametric counterparts, one-sample tests, one-
//! and two-way ANOVA with multiple comparisons, contingency tables, McNemar's test.

use super::{
    Ex, ExResult, Unit, ci_label, conf_label, confidence, extract_err, find, find_prefix,
    numbers_in, param, section, section_prefix,
};
use variance_core::results::{ResultRow, ResultTab, ResultValue, RowStyle};

/// Text content of cell `col` in `row`, if present and a text cell.
fn text_of(row: Option<&ResultRow>, col: usize) -> Option<&str> {
    match row?.cells.get(col)? {
        ResultValue::Text(s) => Some(s.as_str()),
        _ => None,
    }
}

/// First normal row whose label ends with `suffix`.
fn find_suffix<'t>(rows: &'t [ResultRow], suffix: &str) -> Option<&'t ResultRow> {
    rows.iter().find(|r| r.style == RowStyle::Normal && r.label.ends_with(suffix))
}

/// Key suffix of a pairwise comparison row "A vs. B" → "A-B".
pub fn pair_key(label: &str) -> Option<String> {
    let (a, b) = label.split_once(" vs. ")?;
    Some(format!("{a}-{b}"))
}

/// Nested t test and nested one-way ANOVA: the analysis used (1 mixed model, 2 pooled
/// replicates, 3 means of the units), its test and the variance components.
///
/// # Errors
///
/// Returns an error if the expected nested results tab, test section, or rows are missing.
pub fn nested(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Nested results")?;
    let header = |pred: &dyn Fn(&str) -> bool| {
        tab.rows
            .iter()
            .find(|r| r.style == RowStyle::Header && pred(&r.label))
            .map(|r| r.label.clone())
    };
    let (path, label) = if let Some(l) = header(&|l| l.ends_with("(mixed model, REML)")) {
        (1.0, l)
    } else if let Some(l) = header(&|l| l.ends_with("on the pooled replicates")) {
        (2.0, l)
    } else if let Some(l) = header(&|l| l == "Nested t test" || l == "Nested one-way ANOVA") {
        (3.0, l)
    } else {
        return Err(extract_err("no test section"));
    };
    ex.put("path", path, Unit::None);
    let sec = section(tab, &label).unwrap_or(&[]);
    let cl = conf_label(ex);
    if find(sec, "t").is_some() {
        ex.put_row("t", find(sec, "t"), 0, Unit::None)?;
        ex.put_row("df", find(sec, "df"), 0, Unit::None)?;
        ex.put_row("p", find(sec, "P value"), 0, Unit::None)?;
        ex.put_row("diff", find(sec, "Difference between means (B - A)"), 0, Unit::Data)?;
        ex.put_interval("ci", find(sec, &cl), 0, Unit::Data)?;
    } else {
        ex.put_row("f", find(sec, "F"), 0, Unit::None)?;
        ex.put_row("dfn", find(sec, "DFn"), 0, Unit::None)?;
        ex.put_row("dfd", find(sec, "DFd"), 0, Unit::None)?;
        ex.put_row("p", find(sec, "P value"), 0, Unit::None)?;
    }
    if let Some(vc) = section_prefix(tab, "Variance components") {
        ex.put_row("var_units", find(vc, "Variance between subcolumns (units)"), 0, Unit::Data2)?;
        let within = find(vc, "Variance within subcolumns (replicates)");
        ex.put_row("var_within", within, 0, Unit::Data2)?;
        if path == 1.0 {
            ex.put_row("icc", find(vc, "Intraclass correlation"), 0, Unit::None)?;
            let chi = find(vc, "Likelihood ratio χ² (variance between subcolumns)");
            ex.put_row("lrt_chi2", chi, 0, Unit::None)?;
            ex.put_row("lrt_p", find(vc, "P value (variance between subcolumns)"), 0, Unit::None)?;
        }
        ex.put_row("n_units", find(vc, "Number of experimental units"), 0, Unit::None)?;
    }
    Ok(())
}

/// TOST rows (equivalence margin > 0).
fn tost(ex: &mut Ex<'_>, tab: &ResultTab) -> ExResult<()> {
    let Some(rows) = section(tab, "Equivalence test (TOST)") else { return Ok(()) };
    ex.put_row("tost_p", find(rows, "TOST P value (larger of the two)"), 0, Unit::None)?;
    ex.put_row("tost_p_low", find_prefix(rows, "P value (difference >"), 0, Unit::None)?;
    ex.put_row("tost_p_high", find_prefix(rows, "P value (difference <"), 0, Unit::None)?;
    ex.put_interval("tost_ci", find_suffix(rows, " of the difference"), 0, Unit::Data)
}

/// Effect size rows of the t tests.
fn effect(ex: &mut Ex<'_>, tab: &ResultTab, paired: bool) -> ExResult<()> {
    let Some(rows) = section(tab, "Effect size") else { return Ok(()) };
    if paired {
        ex.put_row("cohen_d", find(rows, "Cohen's dz (mean / SD of differences)"), 0, Unit::None)?;
        ex.put_row("hedges_g", find(rows, "Hedges' gz"), 0, Unit::None)?;
    } else {
        ex.put_row("cohen_d", find(rows, "Cohen's d (difference / pooled SD)"), 0, Unit::None)?;
        ex.put_row("hedges_g", find(rows, "Hedges' g"), 0, Unit::None)?;
    }
    ex.put_interval("g_ci", find_suffix(rows, " of g (approximate)"), 0, Unit::None)
}

/// Rows "t" and "df" of a t test.
fn t_df(ex: &mut Ex<'_>, rows: &[ResultRow]) -> ExResult<()> {
    ex.put_row("t", find(rows, "t"), 0, Unit::None)?;
    ex.put_row("df", find(rows, "df"), 0, Unit::None)
}

/// Paired nonparametric branch of [`ttest`] (Wilcoxon signed-rank test).
fn ttest_wilcoxon(ex: &mut Ex<'_>, tab: &ResultTab, rows: &[ResultRow], cl: &str) -> ExResult<()> {
    let exact = text_of(find(rows, "P value method"), 0)
        .ok_or_else(|| extract_err("missing 'P value method'"))?;
    ex.put("exact", if exact == "Exact" { 1.0 } else { 0.0 }, Unit::None);
    let sums = text_of(find(rows, "Positive and negative rank sums"), 0)
        .ok_or_else(|| extract_err("missing rank sums"))?;
    let v = numbers_in(sums);
    if v.len() == 2 {
        ex.put("w_pos", v[0], Unit::None);
        ex.put("w_neg", -v[1], Unit::None);
    }
    ex.put_row("w", find(rows, "W (signed rank sum)"), 0, Unit::None)?;
    ex.put_row("n_pairs", find(rows, "Number of pairs"), 0, Unit::None)?;
    let med = section(tab, "Median of differences")
        .ok_or_else(|| extract_err("missing 'Median of differences'"))?;
    ex.put_row("median", find(med, "Median"), 0, Unit::Data)?;
    if let Some(r) = find(med, "Hodges-Lehmann estimate") {
        ex.put_cell("hl", r.cells.first(), Unit::Data);
        ex.put_interval("hl_ci", find(med, cl), 0, Unit::Data)?;
    } else {
        ex.put("hl", f64::NAN, Unit::Data);
        ex.put("hl_ci_lo", f64::NAN, Unit::Data);
        ex.put("hl_ci_hi", f64::NAN, Unit::Data);
    }
    Ok(())
}

/// Unpaired nonparametric branch of [`ttest`] (Kolmogorov-Smirnov or Mann-Whitney test).
fn ttest_nonparam_unpaired(ex: &mut Ex<'_>, rows: &[ResultRow], cl: &str) -> ExResult<()> {
    if param(ex, "nonparam", "mann_whitney") == "ks" {
        ex.put_row("d", find(rows, "Kolmogorov-Smirnov D"), 0, Unit::None)?;
        return ex.put_row(
            "median_diff",
            find(rows, "Difference between medians (B - A)"),
            0,
            Unit::Data,
        );
    }
    let m = text_of(find(rows, "P value method"), 0)
        .ok_or_else(|| extract_err("missing 'P value method'"))?;
    ex.put("exact", if m == "Exact" { 1.0 } else { 0.0 }, Unit::None);
    let sums = text_of(find(rows, "Rank sums (A, B)"), 0)
        .ok_or_else(|| extract_err("missing rank sums"))?;
    let v = numbers_in(sums);
    if v.len() == 2 {
        ex.put("rank_sum_a", v[0], Unit::None);
        ex.put("rank_sum_b", v[1], Unit::None);
    }
    ex.put_row("u", find(rows, "Mann-Whitney U"), 0, Unit::None)?;
    ex.put_row("median_a", find_prefix(rows, "Median of column A"), 0, Unit::Data)?;
    ex.put_row("median_b", find_prefix(rows, "Median of column B"), 0, Unit::Data)?;
    ex.put_row("median_diff", find(rows, "Difference: Actual (B - A)"), 0, Unit::Data)?;
    if let Some(r) = find(rows, "Hodges-Lehmann difference") {
        ex.put_cell("hl", r.cells.first(), Unit::Data);
        ex.put_interval("hl_ci", find(rows, cl), 0, Unit::Data)?;
    } else {
        ex.put("hl", f64::NAN, Unit::Data);
        ex.put("hl_ci_lo", f64::NAN, Unit::Data);
        ex.put("hl_ci_hi", f64::NAN, Unit::Data);
    }
    Ok(())
}

/// Paired parametric branch of [`ttest`] (paired t test and ratio paired t test).
fn ttest_paired(
    ex: &mut Ex<'_>,
    tab: &ResultTab,
    rows: &[ResultRow],
    dist: &str,
    cl: &str,
) -> ExResult<()> {
    t_df(ex, rows)?;
    ex.put_row("n_pairs", find(rows, "Number of pairs"), 0, Unit::None)?;
    if dist == "lognormal" {
        ex.put_row("ratio", find(rows, "Geometric mean of ratios (B/A)"), 0, Unit::None)?;
        ex.put_interval("ci", find(rows, cl), 0, Unit::None)?;
    } else {
        ex.put_row("mean_diff", find(rows, "Mean of differences (B - A)"), 0, Unit::Data)?;
        ex.put_row("sd_diff", find(rows, "SD of differences"), 0, Unit::Data)?;
        ex.put_row("se", find(rows, "SEM of differences"), 0, Unit::Data)?;
        ex.put_interval("ci", find(rows, cl), 0, Unit::Data)?;
    }
    ex.put_row("r2", find(rows, "R squared (partial eta squared)"), 0, Unit::None)?;
    effect(ex, tab, true)?;
    tost(ex, tab)?;
    if let Some(pr) = section(tab, "Effectiveness of the pairing") {
        ex.put_row("pair_r", find(pr, "Correlation coefficient (r)"), 0, Unit::None)?;
        ex.put_row("pair_p", find(pr, "One-tailed P value"), 0, Unit::None)?;
    }
    Ok(())
}

/// Unpaired parametric branch of [`ttest`] (Student, Welch, and lognormal t tests).
fn ttest_unpaired(
    ex: &mut Ex<'_>,
    tab: &ResultTab,
    rows: &[ResultRow],
    dist: &str,
    cl: &str,
) -> ExResult<()> {
    t_df(ex, rows)?;
    ex.put_row("mean_a", find_prefix(rows, "Mean of column A"), 0, Unit::Data)?;
    ex.put_row("mean_b", find_prefix(rows, "Mean of column B"), 0, Unit::Data)?;
    if dist == "lognormal" {
        ex.put_row("ratio", find(rows, "Ratio of geometric means (B/A)"), 0, Unit::None)?;
        ex.put_interval("ci", find(rows, cl), 0, Unit::None)?;
    } else {
        ex.put_row("diff", find(rows, "Difference between means (B - A)"), 0, Unit::Data)?;
        ex.put_row("se", find(rows, "SEM of the difference"), 0, Unit::Data)?;
        ex.put_interval("ci", find(rows, cl), 0, Unit::Data)?;
    }
    ex.put_row("r2", find(rows, "R squared (eta squared)"), 0, Unit::None)?;
    effect(ex, tab, false)?;
    tost(ex, tab)?;
    if let Some(fr) = section(tab, "F test of the variances") {
        ex.put_row("f_var", find(fr, "F"), 0, Unit::None)?;
        ex.put_row("f_dfn", find(fr, "DFn"), 0, Unit::None)?;
        ex.put_row("f_dfd", find(fr, "DFd"), 0, Unit::None)?;
        ex.put_row("p_f", find(fr, "P value"), 0, Unit::None)?;
    }
    Ok(())
}

/// Two-group comparisons (t tests, Mann-Whitney, Kolmogorov-Smirnov, Wilcoxon).
///
/// # Errors
///
/// Returns an error if the results tab or any required row is missing.
pub fn ttest(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Results")?;
    let rows = &tab.rows[..];
    let cl = ci_label(confidence(ex));
    let paired = param(ex, "design", "unpaired") == "paired";
    let dist = param(ex, "distribution", "normal").to_string();
    ex.put_row("p", find(rows, "P value"), 0, Unit::None)?;
    if dist == "nonparametric" {
        if paired {
            ttest_wilcoxon(ex, tab, rows, &cl)?;
        } else {
            ttest_nonparam_unpaired(ex, rows, &cl)?;
        }
    } else if paired {
        ttest_paired(ex, tab, rows, &dist, &cl)?;
    } else {
        ttest_unpaired(ex, tab, rows, &dist, &cl)?;
    }
    if let Some(d) = section(tab, "Sample sizes") {
        ex.put_row("n_a", find_prefix(d, "Sample size, column A"), 0, Unit::None)?;
        ex.put_row("n_b", find_prefix(d, "Sample size, column B"), 0, Unit::None)?;
    }
    Ok(())
}

/// One-sample t test, t test on logarithms, Wilcoxon signed rank test.
///
/// # Errors
///
/// Returns an error if the results tab or a required statistic row is missing.
pub fn one_sample(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Results")?;
    let rows = &tab.rows[..];
    let cl = ci_label(confidence(ex));
    let test = param(ex, "test", "t").to_string();
    for (j, name) in tab.columns.iter().enumerate() {
        let k = |q: &str| format!("{q}.{name}");
        ex.put_row(&k("center"), find(rows, "Actual mean / median"), j, Unit::Data)?;
        ex.put_row(&k("n"), find(rows, "Number of values"), j, Unit::None)?;
        if test == "wilcoxon" {
            ex.put_row(&k("w"), find(rows, "W (signed rank sum)"), j, Unit::None)?;
        } else {
            ex.put_row(&k("t"), find(rows, "t"), j, Unit::None)?;
            ex.put_row(&k("df"), find(rows, "df"), j, Unit::None)?;
        }
        ex.put_row(&k("p"), find(rows, "P value"), j, Unit::None)?;
        if test == "ratio" {
            ex.put_row(
                &k("ratio"),
                find(rows, "Ratio (geometric mean / theoretical)"),
                j,
                Unit::None,
            )?;
            ex.put_interval_as(&k("ci_lo"), &k("ci_hi"), find(rows, &cl), j, Unit::None);
        } else {
            ex.put_row(&k("discrepancy"), find(rows, "Discrepancy"), j, Unit::Data)?;
            ex.put_interval_as(&k("ci_lo"), &k("ci_hi"), find(rows, &cl), j, Unit::Data);
        }
    }
    Ok(())
}

/// Equivalence and non-inferiority tests: one column per group compared with the reference.
///
/// # Errors
///
/// Returns an error if the results tab or a required statistic row is missing.
pub fn equivalence(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Equivalence results")?;
    let rows = &tab.rows[..];
    let alpha = ex.case.params.get("alpha").and_then(serde_json::Value::as_f64).unwrap_or(0.05);
    let level = ci_label(1.0 - 2.0 * alpha);
    let ratio = param(ex, "scale", "difference") == "ratio";
    let unit = if ratio { Unit::None } else { Unit::Data };
    let usual = section(tab, "Usual test of a difference (two-tailed t test)").unwrap_or(&[]);
    for (j, name) in tab.columns.iter().enumerate() {
        let k = |q: &str| format!("{q}.{name}");
        // The rows shown depend on the design, the scale and the goal.
        for (key, label, unit) in [
            ("center", "Mean of the group", Unit::Data),
            ("center", "Geometric mean of the group", Unit::Data),
            ("ref_center", "Mean of the reference", Unit::Data),
            ("ref_center", "Geometric mean of the reference", Unit::Data),
            ("n", "Number of values of the group", Unit::None),
            ("ref_n", "Number of values of the reference", Unit::None),
            ("n", "Number of pairs", Unit::None),
            ("diff", "Difference (group - reference)", Unit::Data),
            ("ratio", "Ratio (group / reference)", Unit::None),
            ("se", "Standard error of the difference", Unit::Data),
            ("t_lower", "t against the lower margin", Unit::None),
            ("p_lower", "P value against the lower margin", Unit::None),
            ("t_upper", "t against the upper margin", Unit::None),
            ("p_upper", "P value against the upper margin", Unit::None),
            ("p_test", "P value of the test (larger of the two)", Unit::None),
            ("t_margin", "t against the margin", Unit::None),
            ("p_test", "P value of the test", Unit::None),
        ] {
            if find(rows, label).is_some() {
                ex.put_row(&k(key), find(rows, label), j, unit)?;
            }
        }
        ex.put_row(&k("df"), find(rows, "df"), j, Unit::None)?;
        ex.put_interval_as(&k("ci_lo"), &k("ci_hi"), find(rows, &level), j, unit);
        ex.put_row(&k("t"), find(usual, "t"), j, Unit::None)?;
        ex.put_row(&k("p"), find(usual, "P value"), j, Unit::None)?;
    }
    Ok(())
}

/// Rows of an F test in a section: the statistic (row `stat`), `DFn` and `DFd`.
fn f_dfs(ex: &mut Ex<'_>, prefix: &str, rows: &[ResultRow], stat: &str) -> ExResult<()> {
    ex.put_row(&format!("{prefix}_f"), find(rows, stat), 0, Unit::None)?;
    ex.put_row(&format!("{prefix}_df1"), find(rows, "DFn"), 0, Unit::None)?;
    ex.put_row(&format!("{prefix}_df2"), find(rows, "DFd"), 0, Unit::None)
}

/// SS, DF, MS of an ANOVA table row.
fn ss_df_ms(ex: &mut Ex<'_>, tag: &str, row: Option<&ResultRow>) -> ExResult<()> {
    let row = row.ok_or_else(|| extract_err(format!("missing ANOVA table row '{tag}'")))?;
    ex.put_cell(&format!("ss.{tag}"), row.cells.first(), Unit::Data2);
    ex.put_cell(&format!("df.{tag}"), row.cells.get(1), Unit::None);
    if row.cells.len() > 2 {
        ex.put_cell(&format!("ms.{tag}"), row.cells.get(2), Unit::Data2);
    }
    Ok(())
}

/// Multiple comparisons tabs after a parametric ANOVA ("A vs. B" rows).
fn mc_tabs(ex: &mut Ex<'_>) {
    let Some(mt) = ex.tab_opt("Multiple comparisons") else { return };
    let has_ci = mt.columns.get(1).is_some_and(|c| c.ends_with("CI"));
    for r in &mt.rows {
        let Some(pk) = pair_key(&r.label) else { continue };
        if r.cells.is_empty() {
            continue;
        }
        ex.put_cell(&format!("mc_diff.{pk}"), r.cells.first(), Unit::Data);
        if has_ci {
            let (lo, hi) = match r.cells.get(1) {
                Some(ResultValue::Interval(a, b)) => (*a, *b),
                _ => (f64::NAN, f64::NAN),
            };
            ex.put(&format!("mc_ci_lo.{pk}"), lo, Unit::Data);
            ex.put(&format!("mc_ci_hi.{pk}"), hi, Unit::Data);
        }
        ex.put_cell(&format!("mc_p.{pk}"), r.cells.get(4), Unit::None);
    }
    if let Some(dt) = ex.tab_opt("Multiple comparisons (details)") {
        for r in &dt.rows {
            let Some(pk) = pair_key(&r.label) else { continue };
            ex.put_cell(&format!("mc_se.{pk}"), r.cells.get(3), Unit::Data);
            ex.put_cell(&format!("mc_stat.{pk}"), r.cells.get(4), Unit::None);
            ex.put_cell(&format!("mc_df.{pk}"), r.cells.get(5), Unit::None);
            ex.put_cell(&format!("mc_p_raw.{pk}"), r.cells.get(6), Unit::None);
        }
    }
}

/// Analysis of covariance: the tests of the groups, of the covariate and of the parallel
/// lines, the ANOVA table, the adjusted means and their comparisons.
///
/// # Errors
///
/// Returns an error if a tab or a required row is missing.
pub fn ancova(ex: &mut Ex<'_>) -> ExResult<()> {
    let cl = conf_label(ex);
    let tab = ex.tab("ANCOVA results")?;
    let part = |h: &str| section(tab, h).ok_or_else(|| extract_err(format!("missing '{h}'")));
    let group = part("Groups, adjusted for the covariate")?;
    let cov = part("Covariate")?;
    for (prefix, rows) in [("group", group), ("cov", cov)] {
        f_dfs(ex, prefix, rows, "F")?;
        ex.put_row(&format!("{prefix}_p"), find(rows, "P value"), 0, Unit::None)?;
        ex.put_row(&format!("{prefix}_eta2"), find(rows, "Partial eta squared"), 0, Unit::None)?;
    }
    ex.put_row("slope", find(cov, "Common slope"), 0, Unit::Slope)?;
    ex.put_row("se_slope", find(cov, "Standard error of the slope"), 0, Unit::Slope)?;
    let ci = find(cov, &format!("{cl} of the slope"));
    ex.put_interval_as("ci_slope_lo", "ci_slope_hi", ci, 0, Unit::Slope);
    let parallel = part("Parallel lines (equal slopes)")?;
    if find(parallel, "F").is_some() {
        f_dfs(ex, "slopes", parallel, "F")?;
        ex.put_row("slopes_p", find(parallel, "P value"), 0, Unit::None)?;
    }
    let gof = part("Goodness of Fit")?;
    ex.put_row("r2", find(gof, "R squared"), 0, Unit::None)?;
    ex.put_row("syx", find(gof, "SD of the residuals"), 0, Unit::Data)?;
    let data = part("Data summary")?;
    ex.put_row("groups", find(data, "Number of groups"), 0, Unit::None)?;
    ex.put_row("n", find(data, "Number of points"), 0, Unit::None)?;
    ex.put_row("at", find(data, "Adjusted means computed at X ="), 0, Unit::X)?;
    let table = ex.tab("ANCOVA table")?;
    for (tag, label) in [
        ("group", "Groups"),
        ("covariate", "Covariate"),
        ("residual", "Residual"),
        ("total", "Total"),
    ] {
        ss_df_ms(ex, tag, find(&table.rows, label))?;
    }
    for r in &ex.tab("Adjusted means")?.rows {
        let k = |q: &str| format!("{q}.{}", r.label);
        for (key, col, unit) in [
            ("n", 0, Unit::None),
            ("mean_x", 1, Unit::X),
            ("mean_y", 2, Unit::Data),
            ("adj", 3, Unit::Data),
            ("adj_se", 4, Unit::Data),
            ("slope_alone", 6, Unit::Slope),
        ] {
            ex.put_cell(&k(key), r.cells.get(col), unit);
        }
        ex.put_interval_as(&k("adj_lo"), &k("adj_hi"), Some(r), 5, Unit::Data);
    }
    mc_tabs(ex);
    Ok(())
}

/// One-way ANOVA (ordinary, Welch/Brown-Forsythe, repeated measures, mixed model) and the
/// Kruskal-Wallis and Friedman tests.
///
/// # Errors
///
/// Returns an error if the ANOVA results tab, table tab, or any required section or row is
/// missing.
pub fn anova1(ex: &mut Ex<'_>) -> ExResult<()> {
    let res = ex.tab("ANOVA results")?;
    let paired = param(ex, "design", "unpaired") == "paired";
    let dist = param(ex, "distribution", "normal").to_string();
    if dist == "nonparametric" {
        let rows = &res.rows[..];
        ex.put_row("p", find(rows, "P value"), 0, Unit::None)?;
        let jt = !paired && param(ex, "nonparam", "kruskal") == "jonckheere";
        if jt {
            ex.put_row("stat", find(rows, "Jonckheere-Terpstra statistic (J)"), 0, Unit::None)?;
            ex.put_row("z", find(rows, "Standardized J (z)"), 0, Unit::None)?;
            if let Some(m) = find(rows, "P value method") {
                let exact = matches!(m.cells.first(), Some(ResultValue::Text(s)) if s == "Exact");
                ex.put("exact", if exact { 1.0 } else { 0.0 }, Unit::None);
            }
        } else {
            let label = if paired { "Friedman statistic" } else { "Kruskal-Wallis statistic" };
            ex.put_row("stat", find(rows, label), 0, Unit::None)?;
        }
        for r in rows {
            if let Some(g) = r.label.strip_prefix("Mean rank of ") {
                ex.put_cell(&format!("mean_rank.{g}"), r.cells.first(), Unit::None);
            }
        }
        if let Some(mt) = ex.tab_opt("Multiple comparisons") {
            for r in &mt.rows {
                let Some(pk) = pair_key(&r.label) else { continue };
                ex.put_cell(&format!("dunn_diff.{pk}"), r.cells.first(), Unit::None);
                ex.put_cell(&format!("dunn_p.{pk}"), r.cells.get(3), Unit::None);
            }
        }
        return Ok(());
    }
    if let Some(s) = section(res, "Mixed-effects model (REML)") {
        f_dfs(ex, "mixed", s, "F")?;
        ex.put_row("p", find(s, "P value"), 0, Unit::None)?;
        let re = section(res, "Random effects")
            .ok_or_else(|| extract_err("missing 'Random effects'"))?;
        ex.put_row("var_subject", find(re, "Variance of subjects"), 0, Unit::Data2)?;
        ex.put_row("var_resid", find(re, "Variance of the residual"), 0, Unit::Data2)?;
        let m = section(res, "Effectiveness of the matching")
            .ok_or_else(|| extract_err("missing matching section"))?;
        ex.put_row("lrt_chi2", find(m, "Chi-square (likelihood ratio)"), 0, Unit::None)?;
        ex.put_row("lrt_p", find(m, "P value"), 0, Unit::None)?;
        let d =
            section(res, "Data summary").ok_or_else(|| extract_err("missing 'Data summary'"))?;
        ex.put_row("n_subjects", find(d, "Subjects (rows)"), 0, Unit::None)?;
        ex.put_row("n_values", find(d, "Number of values analysed"), 0, Unit::None)?;
        ex.put_row("reml_loglik", find(d, "Restricted log-likelihood"), 0, Unit::None)?;
    } else if let Some(s) = section(res, "Repeated measures ANOVA") {
        ex.put_row("f", find(s, "F"), 0, Unit::None)?;
        ex.put_row("p", find(s, "P value"), 0, Unit::None)?;
        ex.put_row("gg_eps", find(s, "Geisser-Greenhouse's epsilon"), 0, Unit::None)?;
        ex.put_row("r2", find(s, "R squared"), 0, Unit::None)?;
        let m = section(res, "Effectiveness of the matching")
            .ok_or_else(|| extract_err("missing matching section"))?;
        ex.put_row("subj_f", find(m, "F"), 0, Unit::None)?;
        ex.put_row("subj_p", find(m, "P value"), 0, Unit::None)?;
        let at = ex.tab("ANOVA table")?;
        ss_df_ms(ex, "treat", find(&at.rows, "Between groups"))?;
        ss_df_ms(ex, "subj", find(&at.rows, "Between subjects (rows)"))?;
        ss_df_ms(ex, "resid", find(&at.rows, "Residual"))?;
        ss_df_ms(ex, "total", find(&at.rows, "Total"))?;
    } else {
        let s =
            section(res, "ANOVA summary").ok_or_else(|| extract_err("missing 'ANOVA summary'"))?;
        ex.put_row("f", find(s, "F"), 0, Unit::None)?;
        ex.put_row("p", find(s, "P value"), 0, Unit::None)?;
        ex.put_row("r2", find(s, "R squared"), 0, Unit::None)?;
        if let Some(b) = section(res, "Brown-Forsythe ANOVA test") {
            f_dfs(ex, "bf", b, "F*")?;
            ex.put_row("bf_p", find(b, "P value"), 0, Unit::None)?;
        }
        if let Some(w) = section(res, "Welch's ANOVA test") {
            f_dfs(ex, "welch", w, "W")?;
            ex.put_row("welch_p", find(w, "P value"), 0, Unit::None)?;
        }
        if let Some(l) = section(res, "Brown-Forsythe test (equal variances)") {
            f_dfs(ex, "lev", l, "F")?;
            ex.put_row("lev_p", find(l, "P value"), 0, Unit::None)?;
        }
        if let Some(b) = section(res, "Bartlett's test") {
            ex.put_row("bart_chi2", find(b, "Bartlett's statistic (corrected)"), 0, Unit::None)?;
            ex.put_row("bart_df", find(b, "DF"), 0, Unit::None)?;
            ex.put_row("bart_p", find(b, "P value"), 0, Unit::None)?;
        }
        let at = ex.tab("ANOVA table")?;
        ss_df_ms(ex, "between", find(&at.rows, "Between groups"))?;
        ss_df_ms(ex, "within", find(&at.rows, "Within groups (residual)"))?;
        ss_df_ms(ex, "total", find(&at.rows, "Total"))?;
        if let Some(tt) = ex.tab_opt("Test for linear trend") {
            ex.put_row("trend_slope", find(&tt.rows, "Slope"), 0, Unit::Data)?;
            ex.put_row("trend_r2", find(&tt.rows, "R squared"), 0, Unit::None)?;
            ex.put_row("trend_f", find(&tt.rows, "F (1, DFd)"), 0, Unit::None)?;
            ex.put_row("trend_p", find(&tt.rows, "P value"), 0, Unit::None)?;
        }
    }
    mc_tabs(ex);
    Ok(())
}

/// Ordinary two-way ANOVA (type III sums of squares) and the multiple comparisons.
///
/// # Errors
///
/// Returns an error if the `ANOVA table` tab is missing.
pub fn anova2(ex: &mut Ex<'_>) -> ExResult<()> {
    let at = ex.tab("ANOVA table")?;
    let row_name = param(ex, "row_name", "Row Factor").to_string();
    let col_name = param(ex, "col_name", "Column Factor").to_string();
    // Columns found by their titles: SS, DF, MS, F, DFd, P value, Summary, share (%).
    let col = |name: &str| at.columns.iter().position(|c| c == name).unwrap_or(usize::MAX);
    let (f_col, dfd_col) = (col("F"), col("DFd"));
    let (p_col, pct_col) = (col("P value"), col("Share of the total variation (%)"));
    for (tag, label) in
        [("int", "Interaction"), ("row", row_name.as_str()), ("col", col_name.as_str())]
    {
        let Some(r) = find(&at.rows, label) else { continue };
        ex.put_cell(&format!("ss.{tag}"), r.cells.first(), Unit::Data2);
        ex.put_cell(&format!("df.{tag}"), r.cells.get(1), Unit::None);
        ex.put_cell(&format!("ms.{tag}"), r.cells.get(2), Unit::Data2);
        // An empty F cell: F is not finite (no residual variance, or no residual degree of
        // freedom: DFd is then 0).
        ex.put_cell(&format!("f.{tag}"), r.cells.get(f_col), Unit::None);
        ex.put_cell(&format!("dfd.{tag}"), r.cells.get(dfd_col), Unit::None);
        ex.put_cell(&format!("p.{tag}"), r.cells.get(p_col), Unit::None);
        ex.put_cell(&format!("pct.{tag}"), r.cells.get(pct_col), Unit::None);
    }
    // Repeated measures: subjects, subject × factor error terms, sphericity.
    for (tag, label) in [
        ("subj", "Subject".to_string()),
        ("col_subj", format!("{col_name} × Subject")),
        ("row_subj", format!("{row_name} × Subject")),
    ] {
        let Some(r) = find(&at.rows, &label) else { continue };
        ex.put_cell(&format!("ss.{tag}"), r.cells.first(), Unit::Data2);
        ex.put_cell(&format!("df.{tag}"), r.cells.get(1), Unit::None);
        ex.put_cell(&format!("ms.{tag}"), r.cells.get(2), Unit::Data2);
        if tag == "subj" {
            ex.put_cell("f.subj", r.cells.get(f_col), Unit::None);
            ex.put_cell("dfd.subj", r.cells.get(dfd_col), Unit::None);
            ex.put_cell("p.subj", r.cells.get(p_col), Unit::None);
        }
    }
    if let Some(r) = find(&at.rows, "Geisser-Greenhouse's epsilon (RM factor)") {
        ex.put_cell("gg_eps", r.cells.first(), Unit::None);
    }
    if let Some(r) = find(&at.rows, "Residual") {
        ss_df_ms(ex, "resid", Some(r))?;
    }
    if let Some(r) = find(&at.rows, "Total") {
        ss_df_ms(ex, "total", Some(r))?;
    }
    if let Some(mt) = ex.tab_opt("Multiple comparisons") {
        let mut family = String::new();
        for r in &mt.rows {
            if r.style == RowStyle::Header {
                family = r.label.clone();
                continue;
            }
            let Some(pk) = pair_key(&r.label) else { continue };
            let k = |q: &str| format!("{q}.{family}:{pk}");
            ex.put_cell(&k("mc_diff"), r.cells.first(), Unit::Data);
            let (lo, hi) = match r.cells.get(1) {
                Some(ResultValue::Interval(a, b)) => (*a, *b),
                _ => (f64::NAN, f64::NAN),
            };
            ex.put(&k("mc_ci_lo"), lo, Unit::Data);
            ex.put(&k("mc_ci_hi"), hi, Unit::Data);
            ex.put_cell(&k("mc_p"), r.cells.get(4), Unit::None);
        }
    }
    Ok(())
}

/// Three-way ANOVA: each term (tags a, b, c, ab, ac, bc, abc), residual and total, the mixed
/// model of a matched design, the cell means (by position), the multiple comparisons and the
/// consolidated table (count and sum of each of its cells).
///
/// # Errors
///
/// Returns an error if the `ANOVA table` tab or required summary rows are missing.
pub fn anova3(ex: &mut Ex<'_>) -> ExResult<()> {
    let at = ex.tab("ANOVA table")?;
    let names: Vec<String> =
        [("a_name", "Factor A"), ("b_name", "Factor B"), ("c_name", "Factor C")]
            .iter()
            .map(|(k, d)| param(ex, k, d).to_string())
            .collect();
    let col = |name: &str| at.columns.iter().position(|c| c == name).unwrap_or(usize::MAX);
    let (f_col, dfd_col) = (col("F"), col("DFd"));
    let (p_col, pct_col) = (col("P value"), col("Share of the total variation (%)"));
    for r in at.rows.iter().filter(|r| r.style == RowStyle::Normal) {
        let tag: Option<String> = r
            .label
            .split(" × ")
            .map(|part| names.iter().position(|n| n == part).map(|i| ['a', 'b', 'c'][i]))
            .collect();
        let Some(tag) = tag else { continue };
        ex.put_cell(&format!("ss.{tag}"), r.cells.first(), Unit::Data2);
        ex.put_cell(&format!("df.{tag}"), r.cells.get(1), Unit::None);
        ex.put_cell(&format!("ms.{tag}"), r.cells.get(2), Unit::Data2);
        ex.put_cell(&format!("f.{tag}"), r.cells.get(f_col), Unit::None);
        ex.put_cell(&format!("dfd.{tag}"), r.cells.get(dfd_col), Unit::None);
        ex.put_cell(&format!("p.{tag}"), r.cells.get(p_col), Unit::None);
        ex.put_cell(&format!("pct.{tag}"), r.cells.get(pct_col), Unit::None);
    }
    if let Some(r) = find(&at.rows, "Residual") {
        ss_df_ms(ex, "resid", Some(r))?;
    }
    if let Some(r) = find(&at.rows, "Total") {
        ss_df_ms(ex, "total", Some(r))?;
    }
    if let Some(r) = find_prefix(&at.rows, "SD of ")
        && r.label != "SD of the residual"
    {
        ex.put_cell("sd_subject", r.cells.first(), Unit::Data);
    }
    if let Some(r) = find(&at.rows, "SD of the residual") {
        ex.put_cell("sd_resid", r.cells.first(), Unit::Data);
    }
    if let Some(sec) = section(at, "Effectiveness of the matching") {
        ex.put_row("lrt_chi2", find(sec, "Chi-square (likelihood ratio)"), 0, Unit::None)?;
        ex.put_row("lrt_p", find(sec, "P value"), 0, Unit::None)?;
    }
    if let Some(mt) = ex.tab_opt("Cell means") {
        for (i, r) in mt.rows.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
            for j in 0..mt.columns.len() {
                ex.put_cell(&format!("mean.{i}.{j}"), r.cells.get(j), Unit::Data);
            }
        }
    }
    if let Some(mt) = ex.tab_opt("Multiple comparisons") {
        for r in &mt.rows {
            let Some(pk) = pair_key(&r.label) else { continue };
            ex.put_cell(&format!("mc_diff.{pk}"), r.cells.first(), Unit::Data);
            ex.put_interval_as(
                &format!("mc_ci_lo.{pk}"),
                &format!("mc_ci_hi.{pk}"),
                Some(r),
                1,
                Unit::Data,
            );
            ex.put_cell(&format!("mc_p.{pk}"), r.cells.get(4), Unit::None);
        }
    }
    if let Some(out) = ex.book.outputs.iter().find(|o| o.name == "Combined data") {
        let t = &out.table;
        for (k, ds) in t.datasets.iter().enumerate() {
            for r in 0..t.n_rows {
                let v: Vec<f64> = ds
                    .subcolumns
                    .iter()
                    .filter_map(|c| c.get(r).and_then(variance_core::Cell::num))
                    .collect();
                ex.put(&format!("cons_n.{r}.{k}"), v.len() as f64, Unit::None);
                ex.put(&format!("cons_sum.{r}.{k}"), v.iter().sum(), Unit::Data);
            }
        }
    }
    Ok(())
}

/// Row-by-row t tests: for each tested row (by its title), the P value, the adjusted P (or q
/// value), the decision, the two means, the difference, its SE, the statistic and the df.
///
/// # Errors
///
/// Returns an error if the `Multiple t tests` tab is missing.
pub fn multiple_t(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Multiple t tests")?;
    for r in tab.rows.iter().filter(|r| r.style == RowStyle::Normal && r.cells.len() >= 9) {
        let k = |q: &str| format!("{q}.{}", r.label);
        let yes = matches!(r.cells.first(), Some(ResultValue::Text(t)) if t == "Yes");
        ex.put(&k("discovery"), f64::from(u8::from(yes)), Unit::None);
        ex.put_cell(&k("p"), r.cells.get(1), Unit::None);
        ex.put_cell(&k("p_adj"), r.cells.get(2), Unit::None);
        ex.put_cell(&k("mean_a"), r.cells.get(3), Unit::Data);
        ex.put_cell(&k("mean_b"), r.cells.get(4), Unit::Data);
        ex.put_cell(&k("diff"), r.cells.get(5), Unit::Data);
        ex.put_cell(&k("se"), r.cells.get(6), Unit::Data);
        ex.put_cell(&k("stat"), r.cells.get(7), Unit::None);
        ex.put_cell(&k("df"), r.cells.get(8), Unit::None);
    }
    Ok(())
}

/// Contingency tables: chi-square (with or without Yates), Fisher, trend, effect sizes.
///
/// # Errors
///
/// Returns an error if the `Contingency results` tab or `P value` row is missing.
pub fn contingency(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Contingency results")?;
    let rows = &tab.rows[..];
    ex.put_row("p", find(rows, "P value"), 0, Unit::None)?;
    if let Some(sim) = find(rows, "Simulated tables") {
        ex.put_cell("__mc_sims", sim.cells.first(), Unit::None);
    }
    if let Some(r) = find(rows, "Chi-square") {
        ex.put_cell("chi2", r.cells.first(), Unit::None);
        if let Some(d) = find(rows, "df") {
            ex.put_cell("df", d.cells.first(), Unit::None);
        }
    }
    if let Some(et) = ex.tab_opt("Expected counts") {
        for (i, r) in et.rows.iter().enumerate() {
            for (j, c) in r.cells.iter().enumerate() {
                ex.put_cell(&format!("expected.{}.{}", i + 1, j + 1), Some(c), Unit::Data);
            }
        }
    }
    if let Some(eff) = ex.tab_opt("Effect size") {
        let items = [
            ("Relative risk", "rr"),
            ("1 / relative risk", "rr_inv"),
            ("Attributable risk (difference)", "rd"),
            ("Number needed to treat (or harm)", "nnt"),
            ("Odds ratio", "or"),
            ("1 / odds ratio", "or_inv"),
            ("Sensitivity", "sens"),
            ("Specificity", "spec"),
            ("Positive predictive value", "ppv"),
            ("Negative predictive value", "npv"),
            ("Likelihood ratio", "lr"),
        ];
        for (label, key) in items {
            let Some(r) = find(&eff.rows, label) else { continue };
            ex.put_cell(key, r.cells.first(), Unit::None);
            if let Some(ResultValue::Interval(a, b)) = r.cells.get(1) {
                ex.put(&format!("{key}_ci_lo"), *a, Unit::None);
                ex.put(&format!("{key}_ci_hi"), *b, Unit::None);
            }
        }
    }
    Ok(())
}

/// Cochran's Q test: Q, df, P, subject counts, per-condition proportions/CIs, and pairwise
/// McNemar raw and adjusted P values.
///
/// # Errors
///
/// Returns an error if the `Cochran's Q test` or `Conditions` tab is missing.
pub fn cochran_q(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Cochran's Q test")?;
    let rows = &tab.rows[..];
    ex.put_row("q", find(rows, "Cochran's Q"), 0, Unit::None)?;
    ex.put_row("df", find(rows, "df"), 0, Unit::None)?;
    ex.put_row("p", find(rows, "P value"), 0, Unit::None)?;
    ex.put_row("n", find(rows, "Complete subjects"), 0, Unit::None)?;
    ex.put_row("n_disc", find(rows, "Discordant subjects"), 0, Unit::None)?;

    let conds = ex.tab("Conditions")?;
    for r in &conds.rows {
        if r.cells.len() < 4 {
            continue;
        }
        ex.put_cell(&format!("prop.{}", r.label), r.cells.get(2), Unit::None);
        if let Some(ResultValue::Interval(lo, hi)) = r.cells.get(3) {
            ex.put(&format!("prop_lo.{}", r.label), *lo, Unit::None);
            ex.put(&format!("prop_hi.{}", r.label), *hi, Unit::None);
        }
    }
    if let Some(pw) = ex.tab_opt("Pairwise McNemar") {
        for r in &pw.rows {
            if r.cells.len() < 5 {
                continue;
            }
            ex.put_cell(&format!("pw_p.{}", r.label), r.cells.get(3), Unit::None);
            ex.put_cell(&format!("pw_padj.{}", r.label), r.cells.get(4), Unit::None);
        }
    }
    Ok(())
}

/// Cochran–Mantel–Haenszel test on stratified 2×2 tables, common & crude ORs, Breslow–Day
/// homogeneity test, and per-stratum odds ratios.
///
/// # Errors
///
/// Returns an error if the `Mantel-Haenszel test` or `Strata` tab is missing.
pub fn cmh(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Mantel-Haenszel test")?;
    let rows = &tab.rows[..];
    let cmh_sec = section(tab, "Cochran-Mantel-Haenszel test").unwrap_or(rows);
    let or_sec = section(tab, "Odds ratio").unwrap_or(rows);
    let bd_sec = section(tab, "Breslow-Day test of homogeneity").unwrap_or(&[]);
    let n_sec = section(tab, "Sample size").unwrap_or(rows);

    ex.put_row("cmh_chi2", find(cmh_sec, "CMH chi-square"), 0, Unit::None)?;
    ex.put_row("cmh_p", find(cmh_sec, "P value"), 0, Unit::None)?;
    ex.put_row("common_or", find(or_sec, "Common odds ratio (Mantel-Haenszel)"), 0, Unit::None)?;
    let ci_lbl = conf_label(ex);
    if let Some(r) =
        find(or_sec, &format!("{ci_lbl} of common odds ratio (Robins-Breslow-Greenland)"))
    {
        ex.put_interval("common_or_ci", Some(r), 0, Unit::None)?;
    }
    ex.put_row("crude_or", find(or_sec, "Crude (pooled) odds ratio"), 0, Unit::None)?;
    if let Some(r) = find(or_sec, &format!("{ci_lbl} of crude odds ratio (Woolf)")) {
        ex.put_interval("crude_or_ci", Some(r), 0, Unit::None)?;
    }
    if let Some(r) = find(bd_sec, "Breslow-Day chi-square")
        && matches!(r.cells.first(), Some(ResultValue::Number(_)))
    {
        ex.put_cell("bd_chi2", r.cells.first(), Unit::None);
        ex.put_row("bd_df", find(bd_sec, "df"), 0, Unit::None)?;
        ex.put_row("bd_p", find(bd_sec, "P value"), 0, Unit::None)?;
    }
    ex.put_row("n_total", find(n_sec, "Total observations"), 0, Unit::None)?;
    ex.put_row("n_strata", find(n_sec, "Strata"), 0, Unit::None)?;
    ex.put_row("n_inf", find(n_sec, "Informative strata"), 0, Unit::None)?;

    let st_tab = ex.tab("Strata")?;
    for r in &st_tab.rows {
        if r.label == "Pooled (crude)" || r.cells.len() < 7 {
            continue;
        }
        ex.put_cell(&format!("or.{}", r.label), r.cells.get(5), Unit::None);
        if let Some(ResultValue::Interval(lo, hi)) = r.cells.get(6) {
            ex.put(&format!("or_lo.{}", r.label), *lo, Unit::None);
            ex.put(&format!("or_hi.{}", r.label), *hi, Unit::None);
        }
    }
    Ok(())
}

/// Bland-Altman analysis: bias and its SD and CI, limits of agreement and their CIs. A
/// difference is in data units; a ratio (geometric) or a percentage has no unit.
///
/// # Errors
///
/// Returns an error if the `Bias & Agreement` tab or any required row is missing.
pub fn bland_altman(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Bias & Agreement")?;
    let rows = &tab.rows[..];
    let calc = param(ex, "calc", "diff").to_string();
    let unit = if calc == "diff" || calc == "diff_ba" { Unit::Data } else { Unit::None };
    ex.put_row("bias", find_prefix(rows, "Bias"), 0, unit)?;
    ex.put_row("sd", find_prefix(rows, "SD of"), 0, unit)?;
    ex.put_interval("bias_ci", find_suffix(rows, "CI of bias"), 0, unit)?;
    ex.put_interval("loa", find_suffix(rows, "Limits of Agreement"), 0, unit)?;
    ex.put_interval("loa_lo_ci", find_suffix(rows, " of lower limit"), 0, unit)?;
    ex.put_interval("loa_hi_ci", find_suffix(rows, " of upper limit"), 0, unit)?;
    ex.put_row("n", find(rows, "Number of pairs"), 0, Unit::None)
}

/// ROC curve: area with its SE, CI and P, Youden index, and each row of the table of
/// cutoffs (keys numbered from 1 in the order of the table, highest cutoff first).
///
/// # Errors
///
/// Returns an error if the ROC area or sensitivity/specificity tabs or required rows are missing.
pub fn roc(ex: &mut Ex<'_>) -> ExResult<()> {
    let area = ex.tab("Area under the ROC curve")?;
    let rows = &area.rows[..];
    let cl = ci_label(confidence(ex));
    ex.put_row("auc", find(rows, "Area"), 0, Unit::None)?;
    ex.put_row("se", find(rows, "Std. Error"), 0, Unit::None)?;
    ex.put_interval("auc_ci", find(rows, &cl), 0, Unit::None)?;
    ex.put_row("p", find(rows, "P value"), 0, Unit::None)?;
    ex.put_row("n_controls", find(rows, "Controls (Negative)"), 0, Unit::None)?;
    ex.put_row("n_patients", find(rows, "Patients (Positive)"), 0, Unit::None)?;
    if let Some(r) = find(rows, "Maximum Youden index") {
        ex.put_cell("youden", r.cells.first(), Unit::None);
    }
    if let Some(v) = text_of(find(rows, "Cutoff"), 0).and_then(|s| numbers_in(s).first().copied()) {
        ex.put_shown("youden_cutoff", v, 5, Unit::Data);
    }
    let cut = ex.tab("Sensitivity and specificity")?;
    let lines: Vec<&ResultRow> = cut.rows.iter().filter(|r| r.style == RowStyle::Normal).collect();
    for (i, r) in lines.iter().enumerate() {
        let k = i + 1;
        ex.put_cell(&format!("se.{k}"), r.cells.first(), Unit::None);
        ex.put_interval_as(
            &format!("se_ci_lo.{k}"),
            &format!("se_ci_hi.{k}"),
            Some(r),
            1,
            Unit::None,
        );
        ex.put_cell(&format!("sp.{k}"), r.cells.get(2), Unit::None);
        ex.put_interval_as(
            &format!("sp_ci_lo.{k}"),
            &format!("sp_ci_hi.{k}"),
            Some(r),
            3,
            Unit::None,
        );
        ex.put_cell(&format!("lr.{k}"), r.cells.get(4), Unit::None);
        ex.put_cell(&format!("lrn.{k}"), r.cells.get(5), Unit::None);
        ex.put_cell(&format!("j.{k}"), r.cells.get(6), Unit::None);
    }
    Ok(())
}

/// McNemar's test.
///
/// # Errors
///
/// Returns an error if the `McNemar's test` tab or any required row is missing.
pub fn mcnemar(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("McNemar's test")?;
    let rows = &tab.rows[..];
    ex.put_row("b", find_suffix(rows, "(b)"), 0, Unit::None)?;
    ex.put_row("c", find_suffix(rows, "(c)"), 0, Unit::None)?;
    ex.put_row("p_exact", find(rows, "Exact P value (binomial, two-tailed)"), 0, Unit::None)?;
    ex.put_row("chi2", find_prefix(rows, "Chi-square, df = 1"), 0, Unit::None)?;
    ex.put_row("p_chi", find(rows, "P value (chi-square)"), 0, Unit::None)?;
    ex.put_row("or", find(rows, "Odds ratio (b / c)"), 0, Unit::None)?;
    if let Some(r) = find_suffix(rows, "of the odds ratio (exact)") {
        ex.put_interval("or_ci", Some(r), 0, Unit::None)?;
    }
    ex.put_row("p1", find_suffix(rows, "in the first condition (row 1)"), 0, Unit::None)?;
    ex.put_row("p2", find_suffix(rows, "in the second condition (column 1)"), 0, Unit::None)?;
    ex.put_row("diff", find(rows, "Difference (first − second)"), 0, Unit::None)?;
    ex.put_interval("diff_ci", find_suffix(rows, "of the difference (Wald)"), 0, Unit::None)?;
    ex.put_row("n", find(rows, "Number of pairs"), 0, Unit::None)
}

/// DeLong ROC curve comparison: per-curve AUC/SE/CI, pairwise diff/SE/CI/stat/[df]/P/adj P,
/// and global omnibus chi-square test when three or more curves are compared.
///
/// # Errors
///
/// Returns an error if the areas or pairwise comparison tabs are missing.
pub fn roc_compare(ex: &mut Ex<'_>) -> ExResult<()> {
    let paired = param(ex, "design", "paired") != "unpaired";
    let areas = ex.tab("Areas under the ROC curves")?;
    let mut curve_rows = Vec::new();
    for r in &areas.rows {
        if r.style == RowStyle::Header {
            break;
        }
        if r.style == RowStyle::Normal {
            curve_rows.push(r);
        }
    }
    for (i, r) in curve_rows.iter().enumerate() {
        let k = i + 1;
        ex.put_cell(&format!("auc.{k}"), r.cells.first(), Unit::None);
        ex.put_cell(&format!("se.{k}"), r.cells.get(1), Unit::None);
        ex.put_interval_as(
            &format!("auc_ci_lo.{k}"),
            &format!("auc_ci_hi.{k}"),
            Some(r),
            2,
            Unit::None,
        );
        ex.put_cell(&format!("nc.{k}"), r.cells.get(3), Unit::None);
        ex.put_cell(&format!("np.{k}"), r.cells.get(4), Unit::None);
    }
    let pairs = ex.tab("Pairwise comparisons")?;
    let pair_rows: Vec<&ResultRow> = pairs
        .rows
        .iter()
        .filter(|r| r.style == RowStyle::Normal && r.label.contains(" vs. "))
        .collect();
    for (idx, r) in pair_rows.iter().enumerate() {
        let k = idx + 1;
        ex.put_cell(&format!("diff.{k}"), r.cells.first(), Unit::None);
        ex.put_cell(&format!("pse.{k}"), r.cells.get(1), Unit::None);
        ex.put_interval_as(
            &format!("diff_ci_lo.{k}"),
            &format!("diff_ci_hi.{k}"),
            Some(r),
            2,
            Unit::None,
        );
        ex.put_cell(&format!("stat.{k}"), r.cells.get(3), Unit::None);
        if paired {
            ex.put_cell(&format!("p.{k}"), r.cells.get(4), Unit::None);
            ex.put_cell(&format!("p_adj.{k}"), r.cells.get(5), Unit::None);
        } else {
            ex.put_cell(&format!("df.{k}"), r.cells.get(4), Unit::None);
            ex.put_cell(&format!("p.{k}"), r.cells.get(5), Unit::None);
            ex.put_cell(&format!("p_adj.{k}"), r.cells.get(6), Unit::None);
        }
    }
    if let Some(gtab) = ex.tab_opt("Global test") {
        let grows = &gtab.rows[..];
        ex.put_row("global_chi2", find(grows, "Chi-square"), 0, Unit::None)?;
        ex.put_row("global_df", find(grows, "df"), 0, Unit::None)?;
        ex.put_row("global_p", find(grows, "P value"), 0, Unit::None)?;
    }
    Ok(())
}
