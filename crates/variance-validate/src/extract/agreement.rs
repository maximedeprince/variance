//! Agreement between raters: Cohen's kappa.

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
