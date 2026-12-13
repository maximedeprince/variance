//! Agreement between raters and between measurement methods: Cohen's and Fleiss' kappas,
//! intraclass correlation, Lin's concordance correlation and Passing-Bablok regression.

use super::{
    Ex, ExResult, Unit, ci_label, conf_label, confidence, extract_err, find, find_prefix, section,
};
use variance_core::results::ResultValue;

/// Cohen's kappa: agreement observed and expected, kappa with its standard error and
/// interval, the maximum kappa (unweighted), and the z test of kappa = 0.
///
/// # Errors
///
/// Returns an error if the `Kappa` tab or any required row is missing.
pub fn kappa(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Kappa")?;
    let rows = &tab.rows[..];
    ex.put_row("po", find(rows, "Observed agreement"), 0, Unit::None)?;
    ex.put_row("pe", find(rows, "Agreement expected by chance"), 0, Unit::None)?;
    ex.put_row("kappa", find(rows, "Kappa"), 0, Unit::None)?;
    ex.put_row("se", find(rows, "Standard error"), 0, Unit::None)?;
    ex.put_interval(
        "ci",
        find(rows, &format!("{} of kappa", ci_label(confidence(ex)))),
        0,
        Unit::None,
    )?;
    if let Some(r) = find(rows, "Maximum kappa allowed by the margins") {
        ex.put_cell("kmax", r.cells.first(), Unit::None);
    }
    ex.put_row("se0", find(rows, "Standard error if kappa = 0"), 0, Unit::None)?;
    ex.put_row("z", find(rows, "z"), 0, Unit::None)?;
    ex.put_row("p", find(rows, "P value (two-tailed)"), 0, Unit::None)?;
    ex.put_row("n", find(rows, "Number of subjects"), 0, Unit::None)
}

/// Fleiss' kappa: agreement observed and expected, kappa with its interval and z test, the
/// numbers of subjects, raters and categories, and the kappa of each category (keys
/// suffixed with the name of the category).
///
/// # Errors
///
/// Returns an error if the `Kappa` or `Each category` tab, or any required row, is missing.
pub fn fleiss_kappa(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Kappa")?;
    let rows = &tab.rows[..];
    ex.put_row("po", find(rows, "Observed agreement"), 0, Unit::None)?;
    ex.put_row("pe", find(rows, "Agreement expected by chance"), 0, Unit::None)?;
    ex.put_row("kappa", find(rows, "Kappa"), 0, Unit::None)?;
    ex.put_interval(
        "ci",
        find(rows, &format!("{} of kappa", ci_label(confidence(ex)))),
        0,
        Unit::None,
    )?;
    ex.put_row("se0", find(rows, "Standard error if kappa = 0"), 0, Unit::None)?;
    ex.put_row("z", find(rows, "z"), 0, Unit::None)?;
    ex.put_row("p", find(rows, "P value (two-tailed)"), 0, Unit::None)?;
    ex.put_row("n", find(rows, "Number of subjects"), 0, Unit::None)?;
    ex.put_row("left_out", find(rows, "Subjects left out (a rating is missing)"), 0, Unit::None)?;
    ex.put_row("raters", find(rows, "Number of raters"), 0, Unit::None)?;
    ex.put_row("k", find(rows, "Number of categories"), 0, Unit::None)?;
    for row in &ex.tab("Each category")?.rows {
        let name = &row.label;
        ex.put_cell(&format!("pj.{name}"), row.cells.first(), Unit::None);
        ex.put_cell(&format!("kj.{name}"), row.cells.get(1), Unit::None);
        ex.put_cell(&format!("sej.{name}"), row.cells.get(2), Unit::None);
        ex.put_cell(&format!("zj.{name}"), row.cells.get(3), Unit::None);
        ex.put_cell(&format!("p.{name}"), row.cells.get(4), Unit::None);
    }
    Ok(())
}

/// Intraclass correlation: the form chosen with its interval and F test, the mean squares,
/// the numbers of subjects and raters, and the six forms of Shrout and Fleiss (keys `form*`
/// suffixed with `1_1`, `2_1`, `3_1`, `1_k`, `2_k`, `3_k`).
///
/// # Errors
///
/// Returns an error if the `ICC` or `All forms` tab, or any required row, is missing.
pub fn icc(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("ICC")?;
    let rows = &tab.rows[..];
    ex.put_row("icc", find(rows, "ICC"), 0, Unit::None)?;
    ex.put_interval(
        "ci",
        find(rows, &format!("{} of ICC", ci_label(confidence(ex)))),
        0,
        Unit::None,
    )?;
    ex.put_row("f", find(rows, "F"), 0, Unit::None)?;
    ex.put_row("df1", find(rows, "DFn"), 0, Unit::None)?;
    ex.put_row("df2", find(rows, "DFd"), 0, Unit::None)?;
    ex.put_row("p", find(rows, "P value (one-tailed, ICC > r0)"), 0, Unit::None)?;
    ex.put_row("msr", find(rows, "Mean square between subjects"), 0, Unit::Data2)?;
    for (key, label) in [
        ("msw", "Mean square within subjects"),
        ("msc", "Mean square between raters"),
        ("mse", "Residual mean square"),
    ] {
        if let Some(r) = find(rows, label) {
            ex.put_cell(key, r.cells.first(), Unit::Data2);
        }
    }
    ex.put_row("n", find(rows, "Number of subjects"), 0, Unit::None)?;
    ex.put_row("left_out", find(rows, "Subjects left out (a value is missing)"), 0, Unit::None)?;
    ex.put_row("raters", find(rows, "Number of raters"), 0, Unit::None)?;
    let all = &ex.tab("All forms")?.rows;
    for (prefix, key) in [
        ("ICC(1,1)", "1_1"),
        ("ICC(2,1)", "2_1"),
        ("ICC(3,1)", "3_1"),
        ("ICC(1,k)", "1_k"),
        ("ICC(2,k)", "2_k"),
        ("ICC(3,k)", "3_k"),
    ] {
        let row = find_prefix(all, prefix);
        ex.put_row(&format!("form.{key}"), row, 0, Unit::None)?;
        ex.put_interval_as(
            &format!("form_lo.{key}"),
            &format!("form_hi.{key}"),
            row,
            1,
            Unit::None,
        );
        ex.put_row(&format!("form_f.{key}"), row, 2, Unit::None)?;
        ex.put_row(&format!("form_df1.{key}"), row, 3, Unit::None)?;
        ex.put_row(&format!("form_df2.{key}"), row, 4, Unit::None)?;
        ex.put_row(&format!("form_p.{key}"), row, 5, Unit::None)?;
    }
    Ok(())
}

/// Lin's concordance correlation: ρc with its interval and asymptotic SE, precision r,
/// accuracy Cb, scale and location shifts, and pair counts.
///
/// # Errors
///
/// Returns an error if the `Concordance` tab or any required row is missing.
pub fn ccc(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Concordance")?;
    let rows = &tab.rows[..];
    ex.put_row("rho_c", find(rows, "Concordance correlation (ρc)"), 0, Unit::None)?;
    ex.put_interval(
        "ci",
        find(rows, &format!("{} of ρc", ci_label(confidence(ex)))),
        0,
        Unit::None,
    )?;
    ex.put_row("se", find(rows, "Standard error (asymptotic)"), 0, Unit::None)?;
    ex.put_row("r", find(rows, "Pearson r (precision)"), 0, Unit::None)?;
    ex.put_row("cb", find(rows, "Bias correction factor Cb (accuracy)"), 0, Unit::None)?;
    ex.put_row("scale_shift", find(rows, "Scale shift (SD B / SD A)"), 0, Unit::None)?;
    ex.put_row("location_shift", find(rows, "Location shift"), 0, Unit::None)?;
    ex.put_row("n", find(rows, "Number of pairs"), 0, Unit::None)?;
    ex.put_row("left_out", find(rows, "Pairs left out (a value is missing)"), 0, Unit::None)
}

/// Passing-Bablok nonparametric regression of each XY data set: slope, Y- and X-intercepts,
/// analytical confidence intervals, cusum linearity test (`H`, `P`) and pair/slope counts.
///
/// # Errors
///
/// Returns an error if the `Main results` tab, required sections, or rows are missing.
pub fn passing_bablok(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Main results")?;
    let cl = conf_label(ex);
    let best = section(tab, "Fitted parameters")
        .ok_or_else(|| extract_err("missing 'Fitted parameters'"))?;
    let ci = section(tab, &cl).ok_or_else(|| extract_err("missing CI section"))?;
    let lin = section(tab, "Linearity (cusum test)")
        .ok_or_else(|| extract_err("missing 'Linearity (cusum test)'"))?;
    let data = section(tab, "Data").ok_or_else(|| extract_err("missing 'Data'"))?;
    for (j, name) in tab.columns.iter().enumerate() {
        if matches!(
            find(best, "Slope").and_then(|r| r.cells.get(j)),
            Some(ResultValue::Empty) | None
        ) {
            continue;
        }
        let k = |q: &str| format!("{q}.{name}");
        ex.put_row(&k("slope"), find(best, "Slope"), j, Unit::Slope)?;
        ex.put_row(&k("intercept"), find(best, "Y-intercept"), j, Unit::Data)?;
        ex.put_row(&k("x_intercept"), find(best, "X-intercept"), j, Unit::XIntercept)?;
        ex.put_interval_as(&k("ci_slope_lo"), &k("ci_slope_hi"), find(ci, "Slope"), j, Unit::Slope);
        ex.put_interval_as(
            &k("ci_intercept_lo"),
            &k("ci_intercept_hi"),
            find(ci, "Y-intercept"),
            j,
            Unit::Data,
        );
        ex.put_row(&k("cusum_h"), find(lin, "Cusum statistic H"), j, Unit::None)?;
        ex.put_row(&k("cusum_p"), find(lin, "P value"), j, Unit::None)?;
        ex.put_row(&k("n"), find(data, "Number of XY pairs"), j, Unit::None)?;
        ex.put_row(&k("n_slopes"), find(data, "Valid pairwise slopes"), j, Unit::None)?;
    }
    Ok(())
}

/// Cronbach's alpha (raw, standardized, Feldt CI), McDonald's omega total (1-factor ML),
/// and per-item diagnostics (item-rest r, alpha if dropped).
///
/// # Errors
///
/// Returns an error if the `Reliability` or `Item diagnostics` tab or required rows are missing.
pub fn cronbach(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Reliability")?;
    let rows = &tab.rows[..];
    let cl = ci_label(confidence(ex));
    ex.put_row("alpha_raw", find(rows, "Cronbach's alpha (raw)"), 0, Unit::None)?;
    ex.put_row("alpha_std", find(rows, "Standardized alpha"), 0, Unit::None)?;
    ex.put_interval("ci", find(rows, &format!("{cl} of alpha (Feldt)")), 0, Unit::None)?;
    ex.put_row("mean_r", find(rows, "Mean inter-item correlation"), 0, Unit::None)?;
    ex.put_row("omega_raw", find(rows, "McDonald's omega total (raw)"), 0, Unit::None)?;
    ex.put_row("omega_std", find(rows, "McDonald's omega total (standardized)"), 0, Unit::None)?;
    if let Some(r) = find(rows, "Goodness-of-fit chi-square") {
        ex.put_cell("chi2", r.cells.first(), Unit::None);
    }
    if let Some(r) = find(rows, "Goodness-of-fit P value") {
        ex.put_cell("p_fit", r.cells.first(), Unit::None);
    }
    ex.put_row("n", find(rows, "Complete respondents"), 0, Unit::None)?;
    ex.put_row("k", find(rows, "Number of items"), 0, Unit::None)?;

    let items = ex.tab("Item diagnostics")?;
    for row in &items.rows {
        let name = &row.label;
        ex.put_cell(&format!("item_rest.{name}"), row.cells.get(3), Unit::None);
        ex.put_cell(&format!("drop_raw.{name}"), row.cells.get(4), Unit::None);
        ex.put_cell(&format!("drop_std.{name}"), row.cells.get(5), Unit::None);
    }
    Ok(())
}
