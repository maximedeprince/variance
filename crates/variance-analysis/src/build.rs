//! Helpers to build result tabs and output tables concisely.

use variance_core::results::{ResultTab, ResultValue};
use variance_core::table::{Cell, DataTable, GridCol, TableKind, YFormat};
use variance_stats::Interval;

/// Number cell.
pub fn num(v: f64) -> ResultValue {
    if v.is_finite() { ResultValue::Number(v) } else { ResultValue::Empty }
}

/// Integer cell.
pub fn int(v: usize) -> ResultValue {
    ResultValue::Integer(v as i64)
}

/// P value cell.
pub fn p(v: f64) -> ResultValue {
    if v.is_finite() { ResultValue::P(v) } else { ResultValue::Empty }
}

/// Significance summary cell.
pub fn stars(v: f64) -> ResultValue {
    if v.is_finite() { ResultValue::Stars(v) } else { ResultValue::Empty }
}

/// Text cell.
pub fn txt(s: impl Into<String>) -> ResultValue {
    ResultValue::Text(s.into())
}

/// Interval cell.
pub fn ci(i: Interval) -> ResultValue {
    ResultValue::Interval(i.lower, i.upper)
}

/// Interval cell from bounds.
pub fn ci2(a: f64, b: f64) -> ResultValue {
    ResultValue::Interval(a, b)
}

/// Yes/No cell.
pub fn yes_no(b: bool) -> ResultValue {
    ResultValue::YesNo(b)
}

/// Significance decision text.
pub fn significant(pv: f64, alpha: f64) -> ResultValue {
    if pv.is_finite() { yes_no(pv < alpha) } else { ResultValue::Empty }
}

/// Formats a confidence level as a label prefix: "95% CI".
pub fn ci_label(confidence: f64) -> String {
    let pct = confidence * 100.0;
    if (pct - pct.round()).abs() < 1e-9 {
        format!("{}% CI", pct.round())
    } else {
        format!("{pct}% CI")
    }
}

/// Builds an XY output table from columns of Y values sharing X values.
pub fn xy_table(x_title: &str, x: &[f64], columns: &[(String, Vec<f64>)]) -> DataTable {
    let n = x.len().max(columns.iter().map(|c| c.1.len()).max().unwrap_or(0));
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 0, n);
    t.x_title = x_title.to_string();
    for (i, v) in x.iter().enumerate() {
        if v.is_finite() {
            t.x[i] = Cell::number(*v);
        }
    }
    for (title, values) in columns {
        let d = t.datasets.len();
        t.push_dataset(title);
        for (r, v) in values.iter().enumerate() {
            if v.is_finite() {
                t.set_number(GridCol::Y(d, 0), r, *v);
            }
        }
    }
    t
}

/// Builds a column output table from named columns of values.
pub fn column_table(columns: &[(String, Vec<f64>)]) -> DataTable {
    let n = columns.iter().map(|c| c.1.len()).max().unwrap_or(0);
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 0, n);
    for (title, values) in columns {
        let d = t.datasets.len();
        t.push_dataset(title);
        for (r, v) in values.iter().enumerate() {
            if v.is_finite() {
                t.set_number(GridCol::Y(d, 0), r, *v);
            }
        }
    }
    t
}

/// Builds a grouped output table (rows with titles × columns).
pub fn grouped_table(
    row_titles: &[String],
    columns: &[(String, Vec<f64>)],
    kind: TableKind,
) -> DataTable {
    let n = row_titles.len().max(columns.iter().map(|c| c.1.len()).max().unwrap_or(0));
    let mut t = DataTable::new(kind, YFormat::Replicates, 1, 0, n);
    for (i, r) in row_titles.iter().enumerate() {
        t.row_titles[i] = r.clone();
    }
    for (title, values) in columns {
        let d = t.datasets.len();
        t.push_dataset(title);
        for (r, v) in values.iter().enumerate() {
            if v.is_finite() {
                t.set_number(GridCol::Y(d, 0), r, *v);
            }
        }
    }
    t
}

/// A tab with one column per data set.
pub fn per_dataset_tab(name: &str, titles: &[String]) -> ResultTab {
    ResultTab::new(name, titles.to_vec())
}
