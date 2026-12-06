//! Agreement between raters: Cohen's and Fleiss' kappas.

use super::{Ex, ExResult, Unit, ci_label, confidence, find};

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
