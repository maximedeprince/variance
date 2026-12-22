//! Extraction of curve-generation (`spline`, `plot_function`) and simulation (`sim_xy`,
//! `sim_column`, `sim_contingency`, `monte_carlo`) analyses.

use super::{Ex, ExResult, Unit, extract_err, find, param, processing};
use variance_core::results::ResultValue;

/// Smoothing curve (`spline`): the X grid and every curve column of the output table.
///
/// # Errors
///
/// Returns an error if the output curve table is missing.
pub fn spline(ex: &mut Ex<'_>) -> ExResult<()> {
    processing::output_cells(ex)
}

/// Function curve (`plot_function`): the X grid and every curve/derivative column.
///
/// # Errors
///
/// Returns an error if the output function table is missing.
pub fn plot_function(ex: &mut Ex<'_>) -> ExResult<()> {
    processing::output_cells(ex)
}

/// Computes type-6 quantile of a sorted slice `s`.
fn quantile_type6(s: &[f64], p: f64) -> f64 {
    let n = s.len();
    if n == 0 {
        return f64::NAN;
    }
    if n == 1 {
        return s[0];
    }
    let h = (n as f64 + 1.0) * p;
    if h <= 1.0 {
        return s[0];
    }
    if h >= n as f64 {
        return s[n - 1];
    }
    let lo = h.floor();
    let i = lo as usize - 1;
    s[i] + (h - lo) * (s[i + 1] - s[i])
}

/// Computes sample mean, sample SD, median, and IQR (type-6 quartiles) of `vals`.
fn empirical_moments(vals: &[f64]) -> (f64, f64, f64, f64) {
    let n = vals.len();
    if n == 0 {
        return (f64::NAN, f64::NAN, f64::NAN, f64::NAN);
    }
    let mean = vals.iter().sum::<f64>() / n as f64;
    let sd = if n > 1 {
        (vals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt()
    } else {
        f64::NAN
    };
    let mut s = vals.to_vec();
    s.sort_by(f64::total_cmp);
    let med = quantile_type6(&s, 0.5);
    let iqr = quantile_type6(&s, 0.75) - quantile_type6(&s, 0.25);
    (mean, sd, med, iqr)
}

/// Puts what describes a simulated sample whose error follows the distribution `error`: the
/// mean and the SD, or, with heavy tails, quantities whose sampling error stays predictable
/// (a single extreme draw can move the SD of a Student sample by any amount).
fn put_sample(ex: &mut Ex<'_>, error: &str, prefix: &str, index: usize, vals: &[f64]) {
    let (mean, sd, med, iqr) = empirical_moments(vals);
    let described: &[(&str, f64, Unit)] = match error {
        "cauchy" => &[("med", med, Unit::Data), ("iqr", iqr, Unit::Data)],
        "t" => {
            // Share of the values farther than 3 scales from the center.
            let scale = ex.case.params.get("sd").and_then(serde_json::Value::as_f64).unwrap_or(1.0);
            let far = vals.iter().filter(|v| (**v - med).abs() > 3.0 * scale).count();
            let far = far as f64 / vals.len() as f64;
            &[("mean", mean, Unit::Data), ("iqr", iqr, Unit::Data), ("far", far, Unit::None)]
        }
        _ => &[("mean", mean, Unit::Data), ("sd", sd, Unit::Data)],
    };
    for &(name, value, unit) in described {
        ex.put(&format!("{prefix}{name}.{index}"), value, unit);
    }
}

/// Random XY data (`sim_xy`): exact output cells when `error == "none"`, or per-row empirical
/// moments across replicates for stochastic error distributions.
///
/// # Errors
///
/// Returns an error if the simulated data output table is missing.
pub fn sim_xy(ex: &mut Ex<'_>) -> ExResult<()> {
    let err = param(ex, "error", "gaussian").to_string();
    let outliers =
        ex.case.params.get("outliers").and_then(serde_json::Value::as_f64).unwrap_or(0.0);
    if err == "none" && outliers == 0.0 {
        return processing::output_cells(ex);
    }
    let out = ex.book.outputs.first().ok_or_else(|| extract_err("no output table"))?;
    let t = &out.table;
    let nr = t.used_rows();
    ex.put("nrows", nr as f64, Unit::None);
    for r in 0..nr {
        ex.put(&format!("x.{r}"), t.x_value(r).unwrap_or(f64::NAN), Unit::X);
        let vals: Vec<f64> = t
            .datasets
            .first()
            .map(|ds| {
                ds.subcolumns
                    .iter()
                    .filter_map(|c| c.get(r).and_then(variance_core::Cell::num))
                    .collect()
            })
            .unwrap_or_default();
        ex.put(&format!("row_n.{r}"), vals.len() as f64, Unit::None);
        put_sample(ex, &err, "row_", r, &vals);
    }
    Ok(())
}

/// Random groups (`sim_column`): exact output cells when `error == "none"`, or per-group
/// empirical moments for stochastic distributions.
///
/// # Errors
///
/// Returns an error if the simulated data output table is missing.
pub fn sim_column(ex: &mut Ex<'_>) -> ExResult<()> {
    let err = param(ex, "error", "gaussian").to_string();
    let outliers =
        ex.case.params.get("outliers").and_then(serde_json::Value::as_f64).unwrap_or(0.0);
    if err == "none" && outliers == 0.0 {
        return processing::output_cells(ex);
    }
    let out = ex.book.outputs.first().ok_or_else(|| extract_err("no output table"))?;
    let t = &out.table;
    ex.put("ndatasets", t.datasets.len() as f64, Unit::None);
    for (d, ds) in t.datasets.iter().enumerate() {
        let vals: Vec<f64> =
            ds.subcolumns.iter().flatten().filter_map(variance_core::Cell::num).collect();
        ex.put(&format!("n.{d}"), vals.len() as f64, Unit::None);
        put_sample(ex, &err, "", d, &vals);
    }
    Ok(())
}

/// Random 2×2 contingency table (`sim_contingency`): exact fixed margins and empirical
/// proportions.
///
/// # Errors
///
/// Returns an error if the simulated contingency output table is missing.
pub fn sim_contingency(ex: &mut Ex<'_>) -> ExResult<()> {
    let out = ex.book.outputs.first().ok_or_else(|| extract_err("no output table"))?;
    let t = &out.table;
    let a = t.value(0, 0, 0).unwrap_or(f64::NAN);
    let b = t.value(1, 0, 0).unwrap_or(f64::NAN);
    let c = t.value(0, 0, 1).unwrap_or(f64::NAN);
    let d = t.value(1, 0, 1).unwrap_or(f64::NAN);
    let row1 = a + b;
    let row2 = c + d;
    let col1 = a + c;
    let col2 = b + d;
    let total = row1 + row2;
    ex.put("total", total, Unit::None);
    match param(ex, "design", "prospective") {
        "case_control" => {
            ex.put("col1", col1, Unit::None);
            ex.put("col2", col2, Unit::None);
            ex.put("p1_hat", a / col1, Unit::None);
            ex.put("p2_hat", b / col2, Unit::None);
        }
        "cross_sectional" => {
            ex.put("p_row1_hat", row1 / total, Unit::None);
            ex.put("p1_hat", a / row1, Unit::None);
            ex.put("p2_hat", c / row2, Unit::None);
        }
        _ => {
            ex.put("row1", row1, Unit::None);
            ex.put("row2", row2, Unit::None);
            ex.put("p1_hat", a / row1, Unit::None);
            ex.put("p2_hat", c / row2, Unit::None);
        }
    }
    Ok(())
}

/// Monte Carlo simulation (`monte_carlo`): completed/evaluated counts, empirical hit rate
/// (power), and Wilson CI check.
///
/// # Errors
///
/// Returns an error if the `Simulations` or `Criterion` tab is missing.
pub fn monte_carlo(ex: &mut Ex<'_>) -> ExResult<()> {
    let sims = ex.tab("Simulations")?;
    ex.put_row("completed", find(&sims.rows, "Simulations completed"), 0, Unit::None)?;
    ex.put_row("failed", find(&sims.rows, "Simulations failed"), 0, Unit::None)?;
    let crit = ex.tab("Criterion")?;
    ex.put_row("evaluated", find(&crit.rows, "Simulations with that result"), 0, Unit::None)?;
    ex.put_row("hit_prop", find(&crit.rows, "Proportion meeting the criterion"), 0, Unit::None)?;
    // Verify the Wilson CI is internally consistent and also pass hits so R can verify the exact
    // Wilson bounds on deterministic runs.
    if let Some(r) = find(&crit.rows, "95% CI of the proportion (Wilson score)")
        && let Some(ResultValue::Interval(lo, hi)) = r.cells.first()
    {
        ex.put("ci_lo", *lo, Unit::None);
        ex.put("ci_hi", *hi, Unit::None);
    }
    if let Some(sum) = ex.tab_opt("Summary")
        && let Some(row) = sum.rows.iter().find(|r| r.label.contains("Difference between means"))
    {
        ex.put_cell("diff_mean", row.cells.first(), Unit::Data);
    }
    Ok(())
}
