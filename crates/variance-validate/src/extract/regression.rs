//! Regressions: simple linear, Deming, logistic, Cox, multiple linear and nonlinear models.

use super::{Ex, ExResult, Unit, conf_label, extract_err, find, section};
use variance_core::results::{ResultRow, ResultTab, ResultValue, RowStyle};

/// Copies the normal rows of a tab into an owned vector for indexing while mutating `ex`.
fn normal_rows(tab: &ResultTab) -> Vec<ResultRow> {
    tab.rows.iter().filter(|r| r.style == RowStyle::Normal).cloned().collect()
}

/// Records coefficient estimates, standard errors, CIs, z statistics and P values from a
/// parameter-estimates tab (shared by multiple logistic and Cox regressions).
fn put_param_estimates(ex: &mut Ex<'_>, est: &ResultTab) {
    for (i, r) in normal_rows(est).iter().enumerate() {
        let k = i + 1;
        ex.put_cell(&format!("b.{k}"), r.cells.first(), Unit::None);
        ex.put_cell(&format!("se.{k}"), r.cells.get(1), Unit::None);
        ex.put_interval_as(&format!("ci_lo.{k}"), &format!("ci_hi.{k}"), Some(r), 2, Unit::None);
        ex.put_cell(&format!("z.{k}"), r.cells.get(3), Unit::None);
        ex.put_cell(&format!("p.{k}"), r.cells.get(4), Unit::None);
    }
}

/// Records odds ratios or hazard ratios and their CIs from a ratio tab.
fn put_ratios(ex: &mut Ex<'_>, tab: &ResultTab, prefix: &str) {
    for (i, r) in normal_rows(tab).iter().enumerate() {
        let k = i + 1;
        ex.put_cell(&format!("{prefix}.{k}"), r.cells.first(), Unit::None);
        ex.put_interval_as(
            &format!("{prefix}_ci_lo.{k}"),
            &format!("{prefix}_ci_hi.{k}"),
            Some(r),
            1,
            Unit::None,
        );
    }
}

/// Records slope, intercepts, standard errors and CIs for column `j` of a line regression tab.
fn put_line_estimates(
    ex: &mut Ex<'_>,
    best: &[ResultRow],
    se: &[ResultRow],
    ci: &[ResultRow],
    j: usize,
    name: &str,
) -> ExResult<()> {
    let k = |q: &str| format!("{q}.{name}");
    ex.put_row(&k("slope"), find(best, "Slope"), j, Unit::Slope)?;
    ex.put_row(&k("intercept"), find(best, "Y-intercept"), j, Unit::Data)?;
    ex.put_row(&k("x_intercept"), find(best, "X-intercept"), j, Unit::XIntercept)?;
    ex.put_row(&k("se_slope"), find(se, "Slope"), j, Unit::Slope)?;
    ex.put_row(&k("se_intercept"), find(se, "Y-intercept"), j, Unit::Data)?;
    for (label, key, unit) in
        [("Slope", "ci_slope", Unit::Slope), ("Y-intercept", "ci_intercept", Unit::Data)]
    {
        ex.put_interval_as(
            &k(&format!("{key}_lo")),
            &k(&format!("{key}_hi")),
            find(ci, label),
            j,
            unit,
        );
    }
    Ok(())
}

/// Simple logistic regression of each data set. A fit flagged by a warning (separation, or
/// no convergence) only records `warning` = 1: its estimates are not defined.
///
/// # Errors
///
/// Returns an error if the expected results tab, sections, or rows are missing.
pub fn logistic_simple(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Main results")?;
    let cl = conf_label(ex);
    let warn = find(&tab.rows, "Warning");
    let failed = find(&tab.rows, "Could not fit");
    let best = section(tab, "Fitted parameters")
        .ok_or_else(|| extract_err("missing 'Fitted parameters'"))?;
    let se = section(tab, "Std. Error").ok_or_else(|| extract_err("missing 'Std. Error'"))?;
    let ci = section(tab, &cl).ok_or_else(|| extract_err("missing CI section"))?;
    let gof =
        section(tab, "Goodness of fit").ok_or_else(|| extract_err("missing 'Goodness of fit'"))?;
    let lrt =
        section(tab, "Likelihood ratio test").ok_or_else(|| extract_err("missing LR test"))?;
    let auc = section(tab, "Area under the ROC curve");
    let data = section(tab, "Data").ok_or_else(|| extract_err("missing 'Data'"))?;
    for (j, name) in tab.columns.iter().enumerate() {
        let k = |q: &str| format!("{q}.{name}");
        let text = |r: Option<&ResultRow>| {
            matches!(r.and_then(|r| r.cells.get(j)), Some(ResultValue::Text(_)))
        };
        if text(failed) {
            continue;
        }
        ex.put_row(&k("n"), find(data, "Number of observations"), j, Unit::None)?;
        if text(warn) {
            ex.put(&k("warning"), 1.0, Unit::None);
            continue;
        }
        ex.put(&k("warning"), 0.0, Unit::None);
        ex.put_row(&k("b0"), find(best, "β0 (intercept)"), j, Unit::None)?;
        ex.put_row(&k("b1"), find(best, "β1 (slope)"), j, Unit::None)?;
        ex.put_row(&k("x50"), find(best, "X where Y = 50%"), j, Unit::None)?;
        ex.put_row(&k("or"), find(best, "Odds ratio (per unit X)"), j, Unit::None)?;
        ex.put_row(&k("se_b0"), find(se, "β0"), j, Unit::None)?;
        ex.put_row(&k("se_b1"), find(se, "β1"), j, Unit::None)?;
        for (label, key) in [("β0", "ci_b0"), ("β1", "ci_b1"), ("Odds ratio", "or_ci")] {
            ex.put_interval_as(
                &k(&format!("{key}_lo")),
                &k(&format!("{key}_hi")),
                find(ci, label),
                j,
                Unit::None,
            );
        }
        ex.put_row(&k("tjur"), find(gof, "Tjur's R squared"), j, Unit::None)?;
        ex.put_row(&k("coxsnell"), find(gof, "Cox-Snell's R squared"), j, Unit::None)?;
        ex.put_row(&k("deviance"), find(gof, "Deviance"), j, Unit::None)?;
        ex.put_row(&k("lr_chi2"), find(lrt, "Chi-square"), j, Unit::None)?;
        ex.put_row(&k("lr_p"), find(lrt, "P value"), j, Unit::None)?;
        ex.put_row(&k("wald_p"), find(lrt, "Wald P value (β1)"), j, Unit::None)?;
        if let Some(a) = auc {
            ex.put_row(&k("auc"), find(a, "Area"), j, Unit::None)?;
            ex.put_row(&k("auc_se"), find(a, "Std. Error"), j, Unit::None)?;
            ex.put_interval_as(&k("auc_ci_lo"), &k("auc_ci_hi"), find(a, &cl), j, Unit::None);
            ex.put_row(&k("auc_p"), find(a, "P value"), j, Unit::None)?;
        }
    }
    Ok(())
}

/// Multiple logistic regression: coefficients (numbered in the order of the table, the
/// intercept first), odds ratios, goodness of fit and classification. A fit flagged by a
/// warning only records `warning` = 1 and the number of observations.
///
/// # Errors
///
/// Returns an error if any required tab or row is missing.
pub fn multiple_logistic(ex: &mut Ex<'_>) -> ExResult<()> {
    let est = ex.tab("Parameter estimates")?;
    let cls = ex.tab("Classification")?;
    let total = find(&cls.rows, "Total");
    let n: f64 = (0..2)
        .filter_map(|j| match total.and_then(|r| r.cells.get(j)) {
            Some(ResultValue::Integer(v)) => Some(*v as f64),
            Some(ResultValue::Number(v)) => Some(*v),
            _ => None,
        })
        .sum();
    ex.put("n", n, Unit::None);
    if est.rows.iter().any(|r| r.label == "Warning") {
        ex.put("warning", 1.0, Unit::None);
        return Ok(());
    }
    ex.put("warning", 0.0, Unit::None);
    put_param_estimates(ex, est);
    put_ratios(ex, ex.tab("Odds ratios")?, "or");
    let gof = ex.tab("Goodness of fit")?;
    for (label, key, with_p) in [
        ("Tjur's R squared", "tjur", false),
        ("McFadden's R squared", "mcfadden", false),
        ("Cox-Snell's R squared", "coxsnell", false),
        ("Nagelkerke's R squared", "nagelkerke", false),
        ("Log likelihood ratio (G squared)", "g2", true),
        ("Hosmer-Lemeshow statistic", "hl", true),
        ("AICc", "aicc", false),
        ("Area under the ROC curve", "auc", true),
    ] {
        if let Some(r) = find(&gof.rows, label) {
            ex.put_cell(key, r.cells.first(), Unit::None);
            if with_p {
                ex.put_cell(&format!("{key}_p"), r.cells.get(1), Unit::None);
            }
        }
    }
    for (label, key) in [("Observed 0", "obs0"), ("Observed 1", "obs1"), ("Total", "total")] {
        let r = find(&cls.rows, label);
        ex.put_row(&format!("{key}_pred0"), r, 0, Unit::None)?;
        ex.put_row(&format!("{key}_pred1"), r, 1, Unit::None)?;
        ex.put_row(&format!("{key}_pct"), r, 2, Unit::None)?;
    }
    Ok(())
}

/// Cox regression: coefficients (numbered in the order of the table), hazard ratios, global
/// tests, fit and the test of proportional hazards. A fit flagged by a warning (monotone
/// likelihood, no convergence) only records `warning` = 1 and the counts.
///
/// # Errors
///
/// Returns an error if any required tab or row is missing.
pub fn cox(ex: &mut Ex<'_>) -> ExResult<()> {
    let est = ex.tab("Parameter estimates")?;
    let tests = ex.tab("Model tests")?;
    if let Some(ResultValue::Text(s)) =
        find(&tests.rows, "Subjects / events").and_then(|r| r.cells.first())
    {
        let v = super::numbers_in(s);
        if v.len() == 2 {
            ex.put("n", v[0], Unit::None);
            ex.put("events", v[1], Unit::None);
        }
    }
    if est.rows.iter().any(|r| r.label == "Warning") {
        ex.put("warning", 1.0, Unit::None);
        return Ok(());
    }
    ex.put("warning", 0.0, Unit::None);
    put_param_estimates(ex, est);
    put_ratios(ex, ex.tab("Hazard ratios")?, "hr");
    for (label, key) in [
        ("Partial likelihood ratio test", "lr"),
        ("Wald test", "wald"),
        ("Score (logrank) test", "score"),
    ] {
        let r = find(&tests.rows, label);
        ex.put_row(&format!("{key}_chi2"), r, 0, Unit::None)?;
        ex.put_row(&format!("{key}_df"), r, 1, Unit::None)?;
        ex.put_row(&format!("{key}_p"), r, 2, Unit::None)?;
    }
    ex.put_row("loglik", find(&tests.rows, "Partial log likelihood"), 0, Unit::None)?;
    ex.put_row("m2ll", find(&tests.rows, "-2*Log likelihood"), 0, Unit::None)?;
    ex.put_row("aic", find(&tests.rows, "AIC"), 0, Unit::None)?;
    ex.put_row("c_index", find(&tests.rows, "Harrell's C (concordance)"), 0, Unit::None)?;
    if let Some(ph) = ex.tab_opt("Proportional hazards") {
        let rows = normal_rows(ph);
        let mut k = 0;
        for r in &rows {
            if r.label == "Global test" {
                ex.put_cell("ph_global_chi2", r.cells.get(1), Unit::None);
                ex.put_cell("ph_global_p", r.cells.get(2), Unit::None);
            } else {
                k += 1;
                ex.put_cell(&format!("ph_rho.{k}"), r.cells.first(), Unit::None);
                ex.put_cell(&format!("ph_chi2.{k}"), r.cells.get(1), Unit::None);
                ex.put_cell(&format!("ph_p.{k}"), r.cells.get(2), Unit::None);
            }
        }
    }
    Ok(())
}

/// Multiple linear (least squares or Poisson) regression: coefficients numbered in the order
/// of the table (the intercept first), goodness of fit, overall test, rate ratios and the
/// comparison with the nested model.
///
/// # Errors
///
/// Returns an error if the parameter estimates tab is missing.
pub fn multiple_linear(ex: &mut Ex<'_>) -> ExResult<()> {
    let est = ex.tab("Parameter estimates")?;
    let first_header =
        est.rows.iter().position(|r| r.style == RowStyle::Header).unwrap_or(est.rows.len());
    let coef_rows: Vec<&ResultRow> = est.rows[..first_header]
        .iter()
        .filter(|r| r.style == RowStyle::Normal && r.label != "Warning")
        .collect();
    let warned = est.rows.iter().any(|r| r.label == "Warning");
    let method = ex.case.params.get("method").and_then(serde_json::Value::as_str);
    if matches!(method, Some("poisson" | "negbin")) {
        ex.put("warning", f64::from(u8::from(warned)), Unit::None);
        if warned {
            return Ok(());
        }
    }
    let mut index = std::collections::HashMap::new();
    for (i, r) in coef_rows.iter().enumerate() {
        let k = i + 1;
        index.insert(r.label.clone(), k);
        ex.put_cell(&format!("b.{k}"), r.cells.first(), Unit::None);
        ex.put_cell(&format!("se.{k}"), r.cells.get(1), Unit::None);
        ex.put_interval_as(&format!("ci_lo.{k}"), &format!("ci_hi.{k}"), Some(r), 2, Unit::None);
        ex.put_cell(&format!("t.{k}"), r.cells.get(3), Unit::None);
        ex.put_cell(&format!("p.{k}"), r.cells.get(4), Unit::None);
        ex.put_cell(&format!("vif.{k}"), r.cells.get(5), Unit::None);
    }
    let rest = &est.rows[first_header..];
    for (label, key) in [
        ("Degrees of freedom", "df"),
        ("Multiple R", "multiple_r"),
        ("R squared", "r2"),
        ("Adjusted R squared", "adj_r2"),
        ("Sum of squares", "ss"),
        ("Sy.x", "syx"),
        ("RMSE", "rmse"),
        ("Dispersion (θ)", "theta"),
        ("SE of θ", "se_theta"),
        ("Overdispersion (α = 1/θ)", "alpha"),
        ("AICc", "aicc"),
        ("F", "f"),
        ("DFn", "dfn"),
        ("DFd", "dfd"),
        ("P value", "p_f"),
        ("Number of observations", "n"),
        ("Deviance", "deviance"),
        ("Log likelihood", "loglik"),
    ] {
        if let Some(r) = find(rest, label) {
            ex.put_cell(key, r.cells.first(), Unit::None);
        }
    }
    if let Some(r) = rest.iter().find(|r| r.label.starts_with("Likelihood ratio χ²")) {
        ex.put_cell("lr_chi2", r.cells.first(), Unit::None);
        ex.put_cell("lr_p", r.cells.get(4), Unit::None);
    }
    if let Some(r) = find(rest, "Overdispersion test vs Poisson (LR χ²)") {
        ex.put_cell("lr_pois_chi2", r.cells.first(), Unit::None);
        ex.put_cell("lr_pois_p", r.cells.get(4), Unit::None);
    }
    if let Some(rr) = ex.tab_opt("Rate ratios") {
        for r in rr.rows.iter().filter(|r| r.style == RowStyle::Normal) {
            let Some(k) = index.get(&r.label).copied() else { continue };
            ex.put_cell(&format!("rr.{k}"), r.cells.first(), Unit::None);
            ex.put_interval_as(
                &format!("rr_ci_lo.{k}"),
                &format!("rr_ci_hi.{k}"),
                Some(r),
                1,
                Unit::None,
            );
        }
    }
    if let Some(ct) = ex.tab_opt("Comparison of models") {
        for (label, key) in [
            ("F", "cmp_f"),
            ("DFn", "cmp_dfn"),
            ("DFd", "cmp_dfd"),
            ("Chi-square", "cmp_chi2"),
            ("df", "cmp_df"),
            ("P value", "cmp_p"),
            ("R squared (simpler model)", "cmp_r2_simple"),
            ("R squared (full model)", "cmp_r2_full"),
            ("AICc (simpler model)", "cmp_aicc_simple"),
            ("AICc (full model)", "cmp_aicc_full"),
            ("Probability the full model is better (%)", "cmp_prob"),
        ] {
            if let Some(r) = find(&ct.rows, label) {
                ex.put_cell(key, r.cells.first(), Unit::None);
            }
        }
    }
    Ok(())
}

/// Nonlinear regression of each data set: parameters (by name), standard errors, CI,
/// goodness of fit and counts. Only fits whose status is "Converged" are recorded.
///
/// # Errors
///
/// Returns an error if the main results tab, required sections, or rows are missing.
pub fn nonlin(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Main results")?;
    let cl = conf_label(ex);
    let sec = |h: &str| section(tab, h);
    let best =
        sec("Fitted parameters").ok_or_else(|| extract_err("missing 'Fitted parameters'"))?;
    let se = sec("Std. Error");
    let ci = tab
        .rows
        .iter()
        .position(|r| r.style != RowStyle::Normal && r.label.starts_with(&cl))
        .map(|i| {
            let rest = &tab.rows[i + 1..];
            let end = rest.iter().position(|r| r.style != RowStyle::Normal).unwrap_or(rest.len());
            &rest[..end]
        });
    let gof = sec("Goodness of Fit").ok_or_else(|| extract_err("missing 'Goodness of Fit'"))?;
    let pts = sec("Number of points").ok_or_else(|| extract_err("missing 'Number of points'"))?;
    let status = find(&tab.rows, "Status");
    let names: Vec<String> = ex
        .case
        .params
        .get("__start")
        .and_then(serde_json::Value::as_object)
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default();
    for (j, set) in tab.columns.iter().enumerate() {
        let k = |q: &str| format!("{q}.{set}");
        let converged = matches!(status.and_then(|r| r.cells.get(j)), Some(ResultValue::Text(t)) if t == "Converged");
        ex.put(&k("converged"), f64::from(u8::from(converged)), Unit::None);
        ex.put_row(&k("n_x"), find(pts, "X values"), j, Unit::None)?;
        ex.put_row(&k("n_y"), find(pts, "Y values analyzed"), j, Unit::None)?;
        if !converged {
            continue;
        }
        for n in &names {
            // A fixed parameter shows "= value": not an estimate.
            if !matches!(find(best, n).and_then(|r| r.cells.get(j)), Some(ResultValue::Number(_))) {
                continue;
            }
            ex.put_row(&k(&format!("b_{n}")), find(best, n), j, Unit::None)?;
            if let Some(s) = se {
                ex.put_row(&k(&format!("se_{n}")), find(s, n), j, Unit::None)?;
            }
            if let Some(c) = ci {
                ex.put_interval_as(
                    &k(&format!("ci_lo_{n}")),
                    &k(&format!("ci_hi_{n}")),
                    find(c, n),
                    j,
                    Unit::None,
                );
            }
        }
        ex.put_row(&k("df"), find(gof, "Degrees of Freedom"), j, Unit::None)?;
        ex.put_row(&k("r2"), find(gof, "R squared"), j, Unit::None)?;
        ex.put_row(&k("ss"), find(gof, "Sum of Squares"), j, Unit::None)?;
        ex.put_row(&k("syx"), find(gof, "Sy.x"), j, Unit::None)?;
        ex.put_row(&k("aicc"), find(gof, "AICc"), j, Unit::None)?;
    }
    Ok(())
}

/// Standard curve interpolation: the fit (as a nonlinear regression), then for each unknown
/// of each data set (by row title) its signal, the interpolated X ("Out of range": NaN) and
/// the bounds of its interval.
///
/// # Errors
///
/// Returns an error if the underlying nonlinear fit extraction fails.
pub fn interpolate(ex: &mut Ex<'_>) -> ExResult<()> {
    nonlin(ex)?;
    let Some(tab) = ex.tab_opt("Interpolated X values") else { return Ok(()) };
    let mut set = String::new();
    for r in &tab.rows {
        if r.style == RowStyle::Header {
            set = r.label.clone();
            continue;
        }
        let k = |q: &str| format!("{q}.{set}.{}", r.label);
        ex.put_cell(&k("iy"), r.cells.first(), Unit::None);
        ex.put_cell(&k("ix"), r.cells.get(1), Unit::None);
        ex.put_interval_as(&k("ix_lo"), &k("ix_hi"), Some(r), 2, Unit::None);
    }
    Ok(())
}

/// Deming regression of each data set (standard errors by jackknife).
///
/// # Errors
///
/// Returns an error if the main results tab, required sections, or rows are missing.
pub fn deming(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Main results")?;
    let cl = conf_label(ex);
    let best = section(tab, "Fitted parameters")
        .ok_or_else(|| extract_err("missing 'Fitted parameters'"))?;
    let se = section(tab, "Std. Error (jackknife)")
        .ok_or_else(|| extract_err("missing jackknife SE"))?;
    let ci = section(tab, &cl).ok_or_else(|| extract_err("missing CI section"))?;
    for (j, name) in tab.columns.iter().enumerate() {
        put_line_estimates(ex, best, se, ci, j, name)?;
        ex.put_row(&format!("n.{name}"), find(&tab.rows, "Number of XY pairs"), j, Unit::None)?;
    }
    Ok(())
}

/// Simple linear regression of each data set, and the comparison of slopes and intercepts.
///
/// # Errors
///
/// Returns an error if the main results tab, required sections, or rows are missing.
pub fn linear(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Main results")?;
    let cl = conf_label(ex);
    let best = section(tab, "Fitted parameters")
        .ok_or_else(|| extract_err("missing 'Fitted parameters'"))?;
    let se = section(tab, "Std. Error").ok_or_else(|| extract_err("missing 'Std. Error'"))?;
    let ci = section(tab, &cl).ok_or_else(|| extract_err("missing CI section"))?;
    let gof =
        section(tab, "Goodness of Fit").ok_or_else(|| extract_err("missing 'Goodness of Fit'"))?;
    let zero = section(tab, "Slope different from zero")
        .ok_or_else(|| extract_err("missing slope test"))?;
    let data = section(tab, "Data").ok_or_else(|| extract_err("missing 'Data'"))?;
    let runs = section(tab, "Runs test");
    for (j, name) in tab.columns.iter().enumerate() {
        let k = |q: &str| format!("{q}.{name}");
        put_line_estimates(ex, best, se, ci, j, name)?;
        ex.put_row(&k("r2"), find(gof, "R squared"), j, Unit::None)?;
        ex.put_row(&k("syx"), find(gof, "Sy.x"), j, Unit::Data)?;
        ex.put_row(&k("f"), find(zero, "F"), j, Unit::None)?;
        ex.put_row(&k("dfd"), find(zero, "DFd"), j, Unit::None)?;
        ex.put_row(&k("p"), find(zero, "P value"), j, Unit::None)?;
        if let Some(rr) = runs {
            ex.put_row(&k("runs_p"), find(rr, "P value (runs)"), j, Unit::None)?;
        }
        ex.put_row(&k("n"), find(data, "Count of values"), j, Unit::None)?;
        ex.put_row(&k("n_x"), find(data, "Number of X values"), j, Unit::None)?;
    }
    if let Some(ct) = ex.tab_opt("Comparison of the lines") {
        for (header, prefix) in
            [("Equality of the slopes", "slopes"), ("Equality of the intercepts", "intercepts")]
        {
            let Some(rows) = section(ct, header) else { continue };
            ex.put_row(&format!("{prefix}_f"), find(rows, "F"), 0, Unit::None)?;
            ex.put_row(&format!("{prefix}_df1"), find(rows, "DFn"), 0, Unit::None)?;
            ex.put_row(&format!("{prefix}_df2"), find(rows, "DFd"), 0, Unit::None)?;
            ex.put_row(&format!("{prefix}_p"), find(rows, "P value"), 0, Unit::None)?;
            if let Some(r) = find(rows, "Pooled slope") {
                ex.put_cell("pooled_slope", r.cells.first(), Unit::Slope);
            }
        }
    }
    Ok(())
}
