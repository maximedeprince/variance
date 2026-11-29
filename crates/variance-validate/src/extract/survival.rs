//! Survival curves: Kaplan-Meier estimates and bands, median survival, comparison tests,
//! hazard ratios.

use super::{Ex, ExResult, Unit, find, find_prefix, section};
use crate::extract::groups::pair_key;
use variance_core::results::ResultValue;

/// Kaplan-Meier analysis of each group and the comparison of the curves.
///
/// # Errors
///
/// Returns an error if the median survival, data summary, or required comparison rows are
/// missing.
pub fn survival(ex: &mut Ex<'_>) -> ExResult<()> {
    let percent =
        ex.case.params.get("percent").and_then(serde_json::Value::as_bool).unwrap_or(true);
    let scale = if percent { 100.0 } else { 1.0 };
    let bands = ex.case.params.get("errors").and_then(serde_json::Value::as_str).unwrap_or("none")
        != "none";
    // Curves: the first point is (0, 100 %), then one step per distinct time.
    for curve in &ex.book.curves {
        let name = curve.name.clone();
        for (k, &(t, s)) in curve.points.iter().enumerate().skip(1) {
            ex.put(&format!("km_t.{name}.{k}"), t, Unit::Data);
            ex.put(&format!("km_s.{name}.{k}"), s / scale, Unit::None);
            if bands && let (Some(lo), Some(hi)) = (curve.lower.get(k), curve.upper.get(k)) {
                ex.put(&format!("km_lo.{name}.{k}"), lo.1 / scale, Unit::None);
                ex.put(&format!("km_hi.{name}.{k}"), hi.1 / scale, Unit::None);
            }
        }
    }
    if let Some(tab) = ex.tab_opt("Curve comparison") {
        for (header, prefix) in [
            ("Log-rank (Mantel-Cox) test", "lr"),
            ("Log-rank test for trend", "trend"),
            ("Gehan-Breslow-Wilcoxon test", "gbw"),
        ] {
            let Some(rows) = section(tab, header) else { continue };
            ex.put_row(&format!("{prefix}_chi2"), find(rows, "Chi square"), 0, Unit::None)?;
            ex.put_row(&format!("{prefix}_df"), find(rows, "df"), 0, Unit::None)?;
            ex.put_row(&format!("{prefix}_p"), find(rows, "P value"), 0, Unit::None)?;
        }
    }
    if let Some(oe) = ex.tab_opt("Observed vs expected events") {
        for r in &oe.rows {
            ex.put_cell(&format!("obs.{}", r.label), r.cells.first(), Unit::None);
            ex.put_cell(&format!("exp.{}", r.label), r.cells.get(1), Unit::None);
        }
    }
    if let Some(ht) = ex.tab_opt("Hazard ratio") {
        for (prefix, key) in [("Mantel-Haenszel:", "hr_mh"), ("Log-rank:", "hr_lr")] {
            let Some(r) = find_prefix(&ht.rows, prefix) else { continue };
            ex.put_cell(key, r.cells.first(), Unit::None);
            let (lo, hi) = match r.cells.get(1) {
                Some(ResultValue::Interval(a, b)) => (*a, *b),
                _ => (f64::NAN, f64::NAN),
            };
            ex.put(&format!("{key}_ci_lo"), lo, Unit::None);
            ex.put(&format!("{key}_ci_hi"), hi, Unit::None);
        }
    }
    if let Some(pt) = ex.tab_opt("Pairwise comparisons") {
        for r in &pt.rows {
            let Some(pk) = pair_key(&r.label) else { continue };
            ex.put_cell(&format!("pw_p.{pk}"), r.cells.first(), Unit::None);
            ex.put_cell(&format!("pw_padj.{pk}"), r.cells.get(1), Unit::None);
        }
    }
    let med = ex.tab("Median survival")?;
    for r in &med.rows {
        ex.put_cell(&format!("median.{}", r.label), r.cells.first(), Unit::Data);
        let (lo, hi) = match r.cells.get(1) {
            Some(ResultValue::Interval(a, b)) => (*a, *b),
            _ => (f64::NAN, f64::NAN),
        };
        ex.put(&format!("median_ci_lo.{}", r.label), lo, Unit::Data);
        ex.put(&format!("median_ci_hi.{}", r.label), hi, Unit::Data);
    }
    let data = ex.tab("Data summary")?;
    for (j, name) in data.columns.iter().enumerate() {
        for (label, key) in [
            ("Number of subjects", "n"),
            ("Deaths or events", "events"),
            ("Number censored", "censored"),
        ] {
            if let Some(r) = find(&data.rows, label) {
                ex.put_cell(&format!("{key}.{name}"), r.cells.get(j), Unit::None);
            }
        }
    }
    Ok(())
}
