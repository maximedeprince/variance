//! Extraction of the data processing analyses: fraction of total, row statistics, outliers,
//! P value stack and observed vs expected frequencies.

use super::{Ex, ExResult, Unit, conf_label, extract_err, find, param, section};
use variance_core::results::{ResultValue, RowStyle};

/// Fractions of each cell, totals and Wilson intervals (by position: row i, data set j).
///
/// # Errors
///
/// Returns an error if the `Share of total` tab is missing.
pub fn fraction_total(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Share of total")?;
    let by_row = param(ex, "divide_by", "column") == "row";
    let n_sets = tab.columns.len() - usize::from(by_row);
    let mut i = 0;
    for r in tab.rows.iter().filter(|r| r.style == RowStyle::Normal) {
        match r.label.as_str() {
            "Total" => {
                for j in 0..n_sets {
                    ex.put_cell(&format!("tot.{j}"), r.cells.get(j), Unit::Data);
                }
            }
            "Grand total" => ex.put_cell("grand", r.cells.first(), Unit::Data),
            _ => {
                for j in 0..n_sets {
                    ex.put_cell(&format!("frac.{i}.{j}"), r.cells.get(j), Unit::None);
                }
                if by_row {
                    ex.put_cell(&format!("rowtot.{i}"), r.cells.get(n_sets), Unit::Data);
                }
                i += 1;
            }
        }
    }
    if let Some(ct) = ex.tab_opt(&format!("{} of fractions", conf_label(ex))) {
        for (i, r) in ct.rows.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
            for j in 0..n_sets {
                let (lo, hi) = match r.cells.get(j) {
                    Some(ResultValue::Interval(a, b)) => (*a, *b),
                    _ => (f64::NAN, f64::NAN),
                };
                ex.put(&format!("ci_lo.{i}.{j}"), lo, Unit::None);
                ex.put(&format!("ci_hi.{i}.{j}"), hi, Unit::None);
            }
        }
    }
    Ok(())
}

/// Statistics of each entire row (all data sets and replicates), rows by position.
///
/// # Errors
///
/// Returns an error if the `Row statistics` tab is missing.
pub fn row_stats(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Row statistics")?;
    let col = |name: &str| tab.columns.iter().position(|c| c == name);
    let ci = col(&conf_label(ex));
    for (i, r) in tab.rows.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
        for (key, name, unit) in [
            ("mean", "Mean", Unit::Data),
            ("sd", "SD", Unit::Data),
            ("sem", "SEM", Unit::Data),
            ("n", "N", Unit::None),
            ("sum", "Sum", Unit::Data),
        ] {
            ex.put_cell(&format!("{key}.{i}"), col(name).and_then(|c| r.cells.get(c)), unit);
        }
        let (lo, hi) = match ci.and_then(|c| r.cells.get(c)) {
            Some(ResultValue::Interval(a, b)) => (*a, *b),
            _ => (f64::NAN, f64::NAN),
        };
        ex.put(&format!("ci_lo.{i}"), lo, Unit::Data);
        ex.put(&format!("ci_hi.{i}"), hi, Unit::Data);
    }
    Ok(())
}

/// Outliers of each column: counts, the sum of the values found (output table "Outliers"),
/// and the quantities of the decision.
///
/// # Errors
///
/// Returns an error if the `Outliers` tab or summary count rows are missing.
pub fn outliers(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Outliers")?;
    let n_sets = tab.columns.len();
    for j in 0..n_sets {
        ex.put_row(&format!("n.{j}"), find(&tab.rows, "Number of values"), j, Unit::None)?;
        ex.put_row(&format!("found.{j}"), find(&tab.rows, "Outliers found"), j, Unit::None)?;
        for (key, label, unit) in [
            ("center", "Robust center", Unit::Data),
            ("rsdr", "RSDR (robust SD of residuals)", Unit::Data),
            ("pmin", "P (most extreme value)", Unit::None),
            ("g", "G (most extreme value)", Unit::None),
        ] {
            if let Some(r) = find(&tab.rows, label) {
                ex.put_cell(&format!("{key}.{j}"), r.cells.get(j), unit);
            }
        }
        if let Some(r) = tab.rows.iter().find(|r| r.label.starts_with("Critical G")) {
            ex.put_cell(&format!("gcrit.{j}"), r.cells.get(j), Unit::None);
        }
    }
    if let Some(out) = ex.book.outputs.iter().find(|o| o.name == "Outliers") {
        let sums: Vec<f64> = (0..n_sets)
            .map(|j| {
                out.table.datasets.get(j).map_or(0.0, |d| {
                    d.subcolumns.iter().flatten().filter_map(variance_core::Cell::num).sum()
                })
            })
            .collect();
        for (j, s) in sums.iter().enumerate() {
            ex.put(&format!("outsum.{j}"), *s, Unit::Data);
        }
    }
    Ok(())
}

/// Adjusted P values (or q values) by rank, and the number of discoveries.
///
/// # Errors
///
/// Returns an error if the `P value stack` or `Summary` tab or discovery count row is missing.
pub fn pstack(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("P value stack")?;
    for r in tab.rows.iter().filter(|r| r.style == RowStyle::Normal && r.cells.len() >= 3) {
        let Some(ResultValue::Integer(rank)) = r.cells.first() else { continue };
        ex.put_cell(&format!("adj.{rank}"), r.cells.get(2), Unit::None);
    }
    let sum = ex.tab("Summary")?;
    let disc = find(&sum.rows, "Discoveries").or_else(|| find(&sum.rows, "Significant"));
    ex.put_row("discoveries", disc, 0, Unit::None)?;
    Ok(())
}

/// Classes (centers from the output table) and the value of each class in each data set.
///
/// # Errors
///
/// Returns an error if the `Frequency distribution` tab or `Histogram` output table is missing.
pub fn frequency(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Frequency distribution")?;
    let out = ex
        .book
        .outputs
        .iter()
        .find(|o| o.name == "Histogram")
        .ok_or_else(|| extract_err("no histogram"))?;
    let centers: Vec<f64> = (0..out.table.n_rows)
        .map(|r| out.table.x.get(r).and_then(variance_core::Cell::num).unwrap_or(f64::NAN))
        .collect();
    for (k, r) in tab.rows.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
        ex.put(&format!("center.{k}"), centers.get(k).copied().unwrap_or(f64::NAN), Unit::Data);
        for j in 0..tab.columns.len() {
            ex.put_cell(&format!("val.{k}.{j}"), r.cells.get(j), Unit::None);
        }
    }
    ex.put("classes", centers.len() as f64, Unit::None);
    Ok(())
}

/// Areas of each data set, number of peaks listed and the sum of their areas.
///
/// # Errors
///
/// Returns an error if the `Area under curve` or `Peaks` tab or a required row is missing.
pub fn auc(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Area under curve")?;
    for j in 0..tab.columns.len() {
        for (key, label) in [
            ("baseline", "Baseline"),
            ("total", "Total Area"),
            ("positive", "Positive area"),
            ("negative", "Negative area"),
            ("peaks", "Number of peaks"),
        ] {
            ex.put_row(&format!("{key}.{j}"), find(&tab.rows, label), j, Unit::None)?;
        }
    }
    let pk = ex.tab("Peaks")?;
    let mut j = usize::MAX;
    let mut sums = vec![0.0; tab.columns.len()];
    for r in &pk.rows {
        if r.style == RowStyle::Header {
            j = tab.columns.iter().position(|c| *c == r.label).unwrap_or(usize::MAX);
        } else if let (Some(s), Some(ResultValue::Number(a))) = (sums.get_mut(j), r.cells.get(4)) {
            *s += a;
        }
    }
    for (j, s) in sums.iter().enumerate() {
        ex.put(&format!("peak_area.{j}"), *s, Unit::None);
    }
    Ok(())
}

/// Chi-square goodness of fit or binomial test, expected counts and differences.
///
/// # Errors
///
/// Returns an error if the `Observed vs expected` or `Discrepancies` tab or required rows are
/// missing.
pub fn compare_expected(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Observed vs expected")?;
    if let Some(sec) = section(tab, "Chi-square goodness of fit") {
        ex.put_row("chi2", find(sec, "Chi-square"), 0, Unit::None)?;
        ex.put_row("df", find(sec, "df"), 0, Unit::None)?;
        ex.put_row("p", find(sec, "P value"), 0, Unit::None)?;
    }
    if let Some(sec) = section(tab, "Binomial test") {
        ex.put_row("p_binom", find(sec, "P value (two-sided)"), 0, Unit::None)?;
    }
    let det = ex.tab("Discrepancies")?;
    for (i, r) in det.rows.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
        ex.put_cell(&format!("exp.{i}"), r.cells.get(1), Unit::None);
        ex.put_cell(&format!("diff.{i}"), r.cells.get(2), Unit::None);
    }
    Ok(())
}

/// Every cell of the output table of a processing analysis: `x.{r}` (XY tables),
/// `y.{d}.{s}.{r}` (data set, subcolumn, row; NaN when empty), and `nsub`, the number of
/// subcolumns (a table of means and errors may change format).
pub(super) fn output_cells(ex: &mut Ex<'_>) -> ExResult<()> {
    let out = ex.book.outputs.first().ok_or_else(|| extract_err("no output table"))?;
    let t = &out.table;
    if t.kind.has_x() {
        for r in 0..t.n_rows {
            ex.put(&format!("x.{r}"), t.x_value(r).unwrap_or(f64::NAN), Unit::None);
        }
    }
    ex.put("nsub", t.subcolumns() as f64, Unit::None);
    ex.put("ndatasets", t.datasets.len() as f64, Unit::None);
    for (d, ds) in t.datasets.iter().enumerate() {
        for (s, col) in ds.subcolumns.iter().enumerate() {
            for (r, c) in col.iter().enumerate() {
                ex.put(&format!("y.{d}.{s}.{r}"), c.num().unwrap_or(f64::NAN), Unit::None);
            }
        }
    }
    Ok(())
}

/// Transform, Transform Concentrations (X): the output table (and the number of X values).
///
/// # Errors
///
/// Returns an error if the transformed output table or row-count row is missing.
pub fn transform(ex: &mut Ex<'_>) -> ExResult<()> {
    if let Some(tab) = ex.tab_opt("Transform concentrations") {
        ex.put_row("rows", find(&tab.rows, "Rows transformed"), 0, Unit::None)?;
    }
    output_cells(ex)
}

/// Normalize: 0% and 100% of each data set, and the output table.
///
/// # Errors
///
/// Returns an error if the `Normalization` tab, reference rows, or output table is missing.
pub fn normalize(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Normalization")?;
    for j in 0..tab.columns.len() {
        ex.put_row(&format!("zero.{j}"), find(&tab.rows, "Zero (0%)"), j, Unit::None)?;
        ex.put_row(&format!("hundred.{j}"), find(&tab.rows, "One hundred (100%)"), j, Unit::None)?;
    }
    output_cells(ex)
}

/// Baseline subtraction: the baseline of each data set (row options), and the output table.
///
/// # Errors
///
/// Returns an error if the `Baseline` tab or output table is missing.
pub fn baseline(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Baseline")?;
    for (j, r) in tab.rows.iter().filter(|r| r.label.starts_with("Baseline of ")).enumerate() {
        ex.put_cell(&format!("base.{j}"), r.cells.first(), Unit::None);
    }
    output_cells(ex)
}

/// Smoothing, derivative or integral: the output table (X of every data set pooled).
///
/// # Errors
///
/// Returns an error if the output table is missing.
pub fn smooth(ex: &mut Ex<'_>) -> ExResult<()> {
    output_cells(ex)
}

/// Thin out rows: the number of rows kept and the output table.
///
/// # Errors
///
/// Returns an error if the `Thin out rows` tab, count row, or output table is missing.
pub fn prune(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Thin out rows")?;
    ex.put_row("rows", find(&tab.rows, "Rows in result"), 0, Unit::None)?;
    output_cells(ex)
}

/// Transpose: the numbers of rows and data sets of the result, and the output table.
///
/// # Errors
///
/// Returns an error if the `Transpose` tab, count rows, or output table is missing.
pub fn transpose(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Transpose")?;
    ex.put_row("rows_out", find(&tab.rows, "Rows"), 0, Unit::None)?;
    ex.put_row("sets_out", find(&tab.rows, "Data sets"), 0, Unit::None)?;
    output_cells(ex)
}

/// Extract and rearrange: the output table (one column per level, or the XY pairs).
///
/// # Errors
///
/// Returns an error if the output table is missing.
pub fn extract(ex: &mut Ex<'_>) -> ExResult<()> {
    output_cells(ex)
}

/// Filter and compute: the numbers of rows and variables kept, and the output table.
///
/// # Errors
///
/// Returns an error if the `Filter and compute` tab, count rows, or output table is missing.
pub fn select_transform(ex: &mut Ex<'_>) -> ExResult<()> {
    let tab = ex.tab("Filter and compute")?;
    ex.put_row("rows_kept", find(&tab.rows, "Rows kept"), 0, Unit::None)?;
    ex.put_row("variables", find(&tab.rows, "Variables"), 0, Unit::None)?;
    output_cells(ex)
}
