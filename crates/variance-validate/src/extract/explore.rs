//! Descriptive statistics, correlation, normality tests.

use super::{Ex, ExResult, Unit, conf_label, find, section};
use variance_core::results::{ResultRow, ResultValue, RowStyle};

/// Descriptive statistics of each column.
///
/// # Errors
///
/// Returns an error if the `Descriptive statistics` tab is missing.
pub fn descriptive(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Descriptive statistics")?;
    let cl = conf_label(ex);
    let plain: Vec<(String, &str, Unit)> = vec![
        ("Number of values".into(), "n", Unit::None),
        ("Minimum".into(), "min", Unit::Data),
        ("10% Percentile".into(), "p10", Unit::Data),
        ("25% Percentile".into(), "q1", Unit::Data),
        ("Median".into(), "median", Unit::Data),
        ("75% Percentile".into(), "q3", Unit::Data),
        ("90% Percentile".into(), "p90", Unit::Data),
        ("Maximum".into(), "max", Unit::Data),
        ("Range".into(), "range", Unit::Data),
        ("Mean".into(), "mean", Unit::Data),
        ("Std. Deviation".into(), "sd", Unit::Data),
        ("Standard error of the mean".into(), "sem", Unit::Data),
        (format!("Lower {cl} of mean"), "ci_mean_lo", Unit::Data),
        (format!("Upper {cl} of mean"), "ci_mean_hi", Unit::Data),
        ("Lower CI of median".into(), "ci_median_lo", Unit::Data),
        ("Upper CI of median".into(), "ci_median_hi", Unit::Data),
        ("Actual confidence level of median CI (%)".into(), "ci_median_level", Unit::None),
        ("Coefficient of variation (%)".into(), "cv_pct", Unit::None),
        ("Skewness".into(), "skew", Unit::None),
        ("Kurtosis".into(), "kurt", Unit::None),
        ("Geometric mean".into(), "geomean", Unit::Data),
        ("Geometric SD factor".into(), "geosd_factor", Unit::None),
        ("Harmonic mean".into(), "harmmean", Unit::Data),
        ("Quadratic mean".into(), "quadmean", Unit::Data),
        ("Median absolute deviation".into(), "mad", Unit::Data),
        ("Sum".into(), "sum", Unit::Data),
    ];
    let intervals = [
        (format!("{cl} of geometric mean"), "ci_geo"),
        (format!("{cl} of harmonic mean"), "ci_harm"),
        (format!("{cl} of quadratic mean"), "ci_quad"),
    ];
    for (j, name) in tab.columns.iter().enumerate() {
        for (label, key, unit) in &plain {
            if let Some(r) = find(&tab.rows, label) {
                ex.put_cell(&format!("{key}.{name}"), r.cells.get(j), *unit);
            }
        }
        for (label, key) in &intervals {
            if let Some(r) = find(&tab.rows, label) {
                let (lo, hi) = match r.cells.get(j) {
                    Some(ResultValue::Interval(a, b)) => (*a, *b),
                    _ => (f64::NAN, f64::NAN),
                };
                ex.put(&format!("{key}_lo.{name}"), lo, Unit::Data);
                ex.put(&format!("{key}_hi.{name}"), hi, Unit::Data);
            }
        }
    }
    Ok(())
}

/// Correlation: one coefficient per data set of an XY table, or a matrix.
///
/// # Errors
///
/// Returns an error if the correlation tab, P-value/CI tabs, or required rows are missing.
pub fn correlation(ex: &mut Ex<'_>) -> ExResult<()> {
    let (name, sym, is_kendall) = if ex.book.tabs.iter().any(|t| t.name == "Kendall's tau-b") {
        ("Kendall's tau-b", "tau-b", true)
    } else if ex.book.tabs.iter().any(|t| t.name == "Spearman r") {
        ("Spearman r", "r", false)
    } else {
        ("Pearson r", "r", false)
    };
    let tab = ex.tab(name)?;
    let cl = conf_label(ex);
    if find(&tab.rows, sym).is_some() {
        for (j, ds) in tab.columns.iter().enumerate() {
            ex.put_row(&format!("r.{ds}"), find(&tab.rows, sym), j, Unit::None)?;
            let (lo, hi) = match find(&tab.rows, &cl).and_then(|r| r.cells.get(j)) {
                Some(ResultValue::Interval(a, b)) => (*a, *b),
                _ => (f64::NAN, f64::NAN),
            };
            ex.put(&format!("ci_lo.{ds}"), lo, Unit::None);
            ex.put(&format!("ci_hi.{ds}"), hi, Unit::None);
            if is_kendall {
                ex.put_row(&format!("se.{ds}"), find(&tab.rows, "Std. Error"), j, Unit::None)?;
                ex.put_row(
                    &format!("concordant.{ds}"),
                    find(&tab.rows, "Concordant pairs"),
                    j,
                    Unit::None,
                )?;
                ex.put_row(
                    &format!("discordant.{ds}"),
                    find(&tab.rows, "Discordant pairs"),
                    j,
                    Unit::None,
                )?;
            } else {
                ex.put_row(&format!("r2.{ds}"), find(&tab.rows, "R squared"), j, Unit::None)?;
            }
            ex.put_row(&format!("p.{ds}"), find(&tab.rows, "P value"), j, Unit::None)?;
            ex.put_row(&format!("n.{ds}"), find(&tab.rows, "Number of XY pairs"), j, Unit::None)?;
        }
        return Ok(());
    }
    let names = tab.columns.clone();
    let pt = ex.tab("P values")?;
    let ct = ex.tab(&format!("{cl} of {sym}"))?;
    for i in 0..names.len() {
        for j in i + 1..names.len() {
            let k = format!("{}-{}", names[i], names[j]);
            let cell = |rows: &[ResultRow]| rows.get(i).and_then(|r| r.cells.get(j)).cloned();
            ex.put_cell(&format!("r.{k}"), cell(&tab.rows).as_ref(), Unit::None);
            ex.put_cell(&format!("p.{k}"), cell(&pt.rows).as_ref(), Unit::None);
            let (lo, hi) = match cell(&ct.rows) {
                Some(ResultValue::Interval(a, b)) => (a, b),
                _ => (f64::NAN, f64::NAN),
            };
            ex.put(&format!("ci_lo.{k}"), lo, Unit::None);
            ex.put(&format!("ci_hi.{k}"), hi, Unit::None);
        }
    }
    Ok(())
}

/// Partial correlation: partial and zero-order coefficients, CIs, t/df/P, counts and rank.
///
/// # Errors
///
/// Returns an error if the `Partial correlation` tab or required rows are missing.
pub fn partial_corr(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Partial correlation")?;
    let cl = conf_label(ex);
    let sym = if find(&tab.rows, "rs").is_some() { "rs" } else { "r" };
    ex.put_row("r", find(&tab.rows, sym), 0, Unit::None)?;
    ex.put_row("r2", find(&tab.rows, "R squared"), 0, Unit::None)?;
    ex.put_row("t", find(&tab.rows, "t"), 0, Unit::None)?;
    ex.put_row("df", find(&tab.rows, "df"), 0, Unit::None)?;
    ex.put_row("p", find(&tab.rows, "P value"), 0, Unit::None)?;
    let (lo, hi) = match find(&tab.rows, &cl).and_then(|r| r.cells.first()) {
        Some(ResultValue::Interval(a, b)) => (*a, *b),
        _ => (f64::NAN, f64::NAN),
    };
    ex.put("ci_lo", lo, Unit::None);
    ex.put("ci_hi", hi, Unit::None);

    ex.put_row("r_simple", find(&tab.rows, sym), 1, Unit::None)?;
    ex.put_row("p_simple", find(&tab.rows, "P value"), 1, Unit::None)?;
    let (slo, shi) = match find(&tab.rows, &cl).and_then(|r| r.cells.get(1)) {
        Some(ResultValue::Interval(a, b)) => (*a, *b),
        _ => (f64::NAN, f64::NAN),
    };
    ex.put("ci_simple_lo", slo, Unit::None);
    ex.put("ci_simple_hi", shi, Unit::None);

    ex.put_row("n", find(&tab.rows, "Complete rows"), 0, Unit::None)?;
    ex.put_row("rank_z", find(&tab.rows, "Independent control variables"), 0, Unit::None)?;
    ex.put_row(
        "dropped_z",
        find(&tab.rows, "Collinear or constant controls dropped"),
        0,
        Unit::None,
    )?;
    Ok(())
}

/// Principal component analysis: eigenvalues and shares of variance, number of components
/// selected, loadings and eigenvectors (variable j, component k), scores on PC1 and PC2.
///
/// # Errors
///
/// Returns an error if any required PCA tab or component row is missing.
pub fn pca(ex: &mut Ex<'_>) -> ExResult<()> {
    let sum = ex.tab("Components")?;
    // Centered only, eigenvalues are variances (squared data units) and loadings are in data
    // units; standardized, both have no unit.
    let centered =
        ex.case.params.get("method").and_then(serde_json::Value::as_str) == Some("center");
    let (u_eigen, u_load) =
        if centered { (Unit::Data2, Unit::Data) } else { (Unit::None, Unit::None) };
    for (label, key, unit) in [
        ("Eigenvalue", "eigen", u_eigen),
        ("Proportion of variance (%)", "prop", Unit::None),
        ("Cumulative proportion (%)", "cum", Unit::None),
    ] {
        let r = find(&sum.rows, label);
        for k in 0..sum.columns.len() {
            ex.put_row(&format!("{key}.{}", k + 1), r, k, unit)?;
        }
    }
    if let Some(r) = find(&sum.rows, "Selected") {
        let yes =
            r.cells.iter().filter(|c| matches!(c, ResultValue::Text(t) if t == "Yes")).count();
        ex.put("selected", yes as f64, Unit::None);
    }
    for (tab, key, unit) in [("Loadings", "load", u_load), ("Eigenvectors", "vec", Unit::None)] {
        let t = ex.tab(tab)?;
        let rows: Vec<_> = t.rows.iter().filter(|r| r.style == RowStyle::Normal).cloned().collect();
        for (j, r) in rows.iter().enumerate() {
            for k in 0..t.columns.len() {
                ex.put_cell(&format!("{key}.{}.{}", j + 1, k + 1), r.cells.get(k), unit);
            }
        }
    }
    // Score plot: X = scores on PC1, first data set = scores on PC2 (one row per individual).
    if let Some(o) = ex.book.outputs.iter().find(|o| o.name == "Score plot") {
        let xs: Vec<f64> = (0..o.table.n_rows).filter_map(|r| o.table.x_value(r)).collect();
        for (i, v) in xs.iter().enumerate() {
            ex.put(&format!("score1.{}", i + 1), *v, Unit::None);
        }
        for (i, v) in o.table.dataset_values(0).iter().enumerate() {
            ex.put(&format!("score2.{}", i + 1), *v, Unit::None);
        }
    }
    Ok(())
}

/// Normality tests of each column, on the values and (option) on their logarithms.
///
/// # Errors
///
/// Returns an error if the `Normality tests` tab is missing.
pub fn normality(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Normality tests")?;
    let tests = [
        ("D'Agostino-Pearson test", "dagostino"),
        ("Anderson-Darling test", "ad"),
        ("Shapiro-Wilk test", "sw"),
        ("Kolmogorov-Smirnov test", "ks"),
    ];
    for (header, prefix) in [("Normal distribution", ""), ("Lognormal distribution", "log_")] {
        let Some(rows) = section(tab, header) else { continue };
        for (label, key) in tests {
            let Some(pos) = rows.iter().position(|r| {
                r.style == RowStyle::Normal && r.label == format!("{label}: statistic")
            }) else {
                continue;
            };
            let stat = &rows[pos];
            let prow = rows[pos + 1..].iter().find(|r| r.label == "P value");
            for (j, name) in tab.columns.iter().enumerate() {
                ex.put_cell(&format!("{prefix}{key}_stat.{name}"), stat.cells.get(j), Unit::None);
                ex.put_p_or_bound(
                    &format!("{prefix}{key}_p.{name}"),
                    prow.and_then(|r| r.cells.get(j)),
                );
            }
        }
    }
    if let Some(rows) = section(tab, "Likelihood comparison") {
        for (label, key) in [
            ("Probability of normal", "prob_normal"),
            ("Probability of lognormal", "prob_lognormal"),
        ] {
            if let Some(r) = find(rows, label) {
                for (j, name) in tab.columns.iter().enumerate() {
                    ex.put_cell(&format!("{key}.{name}"), r.cells.get(j), Unit::None);
                }
            }
        }
    }
    if let Some(r) = find(&tab.rows, "Number of values") {
        for (j, name) in tab.columns.iter().enumerate() {
            ex.put_cell(&format!("n.{name}"), r.cells.get(j), Unit::None);
        }
    }
    Ok(())
}
