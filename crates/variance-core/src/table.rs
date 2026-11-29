//! Data tables: the eight table types, cells, data sets (columns with subcolumns) and the
//! editing operations used by the spreadsheet view.

use crate::style::{Color, SymbolShape};
use serde::{Deserialize, Serialize};

mod cell;
mod dates;
mod kind;
mod shape;
mod text;
mod values;

pub use cell::{Cell, CellValue, exact_text, parse_number};
pub use dates::{
    MONTH_FIRST, format_date, format_date_short, format_elapsed, parse_date, parse_elapsed,
};
pub use kind::{DateUnit, TableKind, VariableType, XFormat, YFormat};
pub use text::parse_delimited;
pub use values::RowSummary;

/// A data set: one column of the table, possibly split in subcolumns.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DataSet {
    /// Title.
    pub title: String,
    /// Subcolumns (each has `n_rows` cells).
    pub subcolumns: Vec<Vec<Cell>>,
    /// Optional subcolumn titles.
    #[serde(default)]
    pub subcolumn_titles: Vec<String>,
    /// Variable type (multiple-variables tables).
    #[serde(default)]
    pub var_type: VariableType,
    /// Ordered category levels; the first is the reference level.
    #[serde(default)]
    pub levels: Vec<String>,
}

/// A column of the spreadsheet grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GridCol {
    /// Row titles.
    RowTitle,
    /// X values.
    X,
    /// X error values.
    XError,
    /// Subcolumn `sub` of data set `ds`.
    Y(usize, usize),
}

/// A data table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataTable {
    /// Table type.
    pub kind: TableKind,
    /// Format of X.
    pub x_format: XFormat,
    /// Format of Y values.
    pub y_format: YFormat,
    /// Number of replicate subcolumns (when `y_format` is `Replicates`).
    pub replicates: usize,
    /// Title of the X column.
    pub x_title: String,
    /// Unit of elapsed times / dates, for display.
    #[serde(default)]
    pub x_unit: String,
    /// X values (empty when the table has no X column).
    pub x: Vec<Cell>,
    /// X error values (only with `XFormat::NumbersWithError`).
    #[serde(default)]
    pub x_error: Vec<Cell>,
    /// Unit of the times computed from start and end dates (survival tables).
    #[serde(default)]
    pub date_unit: DateUnit,
    /// Row titles.
    pub row_titles: Vec<String>,
    /// Data sets.
    pub datasets: Vec<DataSet>,
    /// Number of rows.
    pub n_rows: usize,
    /// Decimal places for display (`None` = automatic).
    #[serde(default)]
    pub decimals: Option<u8>,
    /// File the data were imported from, re-imported when it changes ("insert and link").
    #[serde(default)]
    pub link: Option<DataLink>,
    /// Individual formats of points and bars (Format Points).
    #[serde(default)]
    pub point_formats: Vec<PointFormat>,
}

/// Format of one point (or bar) overriding the format of its data set: "Point Style".
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PointFormat {
    /// Data set of the table.
    pub dataset: usize,
    /// Row of the table.
    pub row: usize,
    /// Color of the symbol or bar.
    #[serde(default)]
    pub color: Option<Color>,
    /// Symbol shape.
    #[serde(default)]
    pub symbol: Option<SymbolShape>,
    /// Symbol size (points).
    #[serde(default)]
    pub size: Option<f32>,
}

impl PointFormat {
    /// Whether the format changes nothing.
    pub fn is_empty(&self) -> bool {
        self.color.is_none() && self.symbol.is_none() && self.size.is_none()
    }
}

/// Gives the points `cells` — `(data set, row)` pairs — the settings of `look`; a look
/// without any setting reverts them to the format of their data set.
pub fn set_point_formats(
    list: &mut Vec<PointFormat>,
    cells: &[(usize, usize)],
    look: &PointFormat,
) {
    list.retain(|p| !cells.contains(&(p.dataset, p.row)));
    if !look.is_empty() {
        for &(dataset, row) in cells {
            list.push(PointFormat { dataset, row, ..look.clone() });
        }
    }
}

/// Link between a data table and the file its values were imported from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataLink {
    /// Path of the source file.
    pub path: String,
    /// Import options (owned by the import module, stored as JSON).
    pub options: serde_json::Value,
    /// First row and grid column where the data were placed.
    pub at: (usize, usize),
    /// Modification time of the file at the last import (seconds since the epoch).
    pub modified: u64,
    /// The table was created from the file: an update rebuilds it entirely (titles
    /// included) instead of pasting the values at `at`.
    #[serde(default)]
    pub whole_table: bool,
    /// Rows and grid columns of the block pasted at `at` by the last import: an update
    /// clears this block only (0, 0: unknown, the part of the table from `at` on).
    #[serde(default)]
    pub size: (usize, usize),
}

impl DataTable {
    /// Creates an empty table with `n_datasets` data sets and `n_rows` rows.
    pub fn new(
        kind: TableKind,
        y_format: YFormat,
        replicates: usize,
        n_datasets: usize,
        n_rows: usize,
    ) -> Self {
        let replicates = replicates.max(1);
        let mut t = DataTable {
            kind,
            x_format: XFormat::Numbers,
            y_format,
            replicates,
            x_title: if kind == TableKind::Survival { "Days elapsed".into() } else { "X".into() },
            x_unit: String::new(),
            x: Vec::new(),
            x_error: Vec::new(),
            date_unit: DateUnit::Days,
            row_titles: vec![String::new(); n_rows],
            datasets: Vec::new(),
            n_rows,
            decimals: None,
            link: None,
            point_formats: Vec::new(),
        };
        if kind.has_x() {
            t.x = vec![Cell::default(); n_rows];
        }
        for i in 0..n_datasets {
            t.push_dataset(&default_title(kind, i));
        }
        t
    }

    /// Number of subcolumns of each data set.
    pub fn subcolumns(&self) -> usize {
        match self.kind {
            TableKind::XY | TableKind::Grouped | TableKind::Column => {
                self.y_format.fixed_subcolumns().unwrap_or(self.replicates).max(1)
            }
            TableKind::Nested => self.replicates.max(1),
            _ => 1,
        }
    }

    /// Whether the table has a second X column: X error values, or end dates.
    pub fn has_x_error_column(&self) -> bool {
        matches!(self.x_format, XFormat::NumbersWithError | XFormat::StartEndDates)
    }

    /// Columns of the spreadsheet grid, in display order.
    pub fn grid_columns(&self) -> Vec<GridCol> {
        let mut v = vec![GridCol::RowTitle];
        if self.kind.has_x() {
            v.push(GridCol::X);
            if self.has_x_error_column() {
                v.push(GridCol::XError);
            }
        }
        for (d, ds) in self.datasets.iter().enumerate() {
            for s in 0..ds.subcolumns.len() {
                v.push(GridCol::Y(d, s));
            }
        }
        v
    }

    /// Cell at a grid position (row titles are returned as text cells).
    pub fn cell(&self, col: GridCol, row: usize) -> Cell {
        if row >= self.n_rows {
            return Cell::default();
        }
        match col {
            GridCol::RowTitle => {
                let t = &self.row_titles[row];
                if t.is_empty() { Cell::default() } else { Cell::text(t.clone()) }
            }
            GridCol::X => self.x.get(row).cloned().unwrap_or_default(),
            GridCol::XError => self.x_error.get(row).cloned().unwrap_or_default(),
            GridCol::Y(d, s) => self
                .datasets
                .get(d)
                .and_then(|ds| ds.subcolumns.get(s))
                .and_then(|c| c.get(row))
                .cloned()
                .unwrap_or_default(),
        }
    }

    /// Mutable access to a cell (growing the table as needed). Row titles are not cells.
    pub fn cell_mut(&mut self, col: GridCol, row: usize) -> Option<&mut Cell> {
        self.ensure_rows(row + 1);
        match col {
            GridCol::RowTitle => None,
            GridCol::X => self.x.get_mut(row),
            GridCol::XError => self.x_error.get_mut(row),
            GridCol::Y(d, s) => self
                .datasets
                .get_mut(d)
                .and_then(|ds| ds.subcolumns.get_mut(s))
                .and_then(|c| c.get_mut(row)),
        }
    }
}

/// Default title of the i-th data set.
pub fn default_title(kind: TableKind, i: usize) -> String {
    match kind {
        TableKind::MultipleVariables => format!("Variable {}", letter(i)),
        TableKind::Contingency => format!("Outcome {}", i + 1),
        _ => format!("Series {}", letter(i)),
    }
}

/// Spreadsheet-style letters: A, B, …, Z, AA, AB…
pub fn letter(mut i: usize) -> String {
    let mut s = Vec::new();
    loop {
        s.push(b'A' + (i % 26) as u8);
        if i < 26 {
            break;
        }
        i = i / 26 - 1;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_of_identical_replicates_is_exact() {
        // One-pass mean: 3 × 0.1 / 3 = 0.10000000000000002 and an SD of 1.7e-17.
        let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 3, 1, 1);
        for s in 0..3 {
            t.set_number(GridCol::Y(0, s), 0, 0.1);
        }
        let r = t.row_summary(0, 0).unwrap();
        assert_eq!(r.mean, 0.1);
        assert_eq!(r.sd, 0.0);
    }

    #[test]
    fn dates_and_elapsed_times() {
        assert_eq!(parse_date("1970-01-02"), Some(1.0));
        assert_eq!(format_date(parse_date("2024-03-01").unwrap()), "2024-03-01");
        // Survival times from start and end dates, in days or months.
        let mut s = DataTable::new(TableKind::Survival, YFormat::Replicates, 1, 1, 2);
        s.set_x_format(XFormat::StartEndDates);
        s.set_text(GridCol::X, 0, "2024-01-01");
        s.set_text(GridCol::XError, 0, "2024-03-01");
        assert_eq!(s.x_value(0), Some(60.0));
        assert_eq!(s.display_cell(GridCol::XError, 0), "2024-03-01");
        s.date_unit = DateUnit::Months;
        assert!((s.x_value(0).unwrap() - 60.0 / 30.4375).abs() < 1e-12);
        assert_eq!(s.x_value(1), None);
        assert!(s.grid_columns().contains(&GridCol::XError));
        assert_eq!(format_date(parse_date("01/03/2024").unwrap()), "2024-03-01");
        assert_eq!(format_date(parse_date("29.2.2024 12:30").unwrap()), "2024-02-29 12:30");
        assert_eq!(parse_date("31/04/2024"), None);
        assert_eq!(parse_date("12.5"), None);
        assert_eq!(parse_elapsed("1:30"), Some(1.5));
        assert_eq!(format_elapsed(1.5), "1:30");
        assert_eq!(format_elapsed(parse_elapsed("2:05:30").unwrap()), "2:05:30");
        let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, 3);
        t.set_x_format(XFormat::Dates);
        t.set_text(GridCol::X, 0, "2024-03-01");
        t.set_text(GridCol::X, 1, "2024-03-08");
        assert_eq!(t.display_cell(GridCol::X, 1), "2024-03-08");
        assert_eq!(t.edit_text(GridCol::X, 1), "2024-03-08");
        // Analyses and graphs count the days from the first date.
        assert_eq!(t.x_value(0), Some(0.0));
        assert_eq!(t.x_value(1), Some(7.0));
    }

    #[test]
    fn spreadsheet_numbers_and_exact_copies() {
        assert_eq!(parse_number("\u{2212}3.5"), Some(-3.5));
        assert_eq!(parse_number("1 234,5"), Some(1234.5));
        assert_eq!(parse_number("1,234.5"), Some(1234.5));
        assert_eq!(parse_number("1.234,5"), Some(1234.5));
        assert_eq!(parse_number("2,5"), Some(2.5));
        assert_eq!(parse_number("abc"), None);
        // What is copied or edited reads back exactly.
        for v in [0.0000123456789, 3.16227766e-8, 4.2918530361, -1e20, 12.0, 0.1 + 0.2] {
            assert_eq!(parse_number(&exact_text(v)), Some(v), "{v}");
        }
    }

    #[test]
    fn paste_keeps_blank_cells_and_decimals_format_the_display() {
        let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 1, 5);
        t.paste_text(1, 0, "1\n\n3\n4\n", false);
        let col = GridCol::Y(0, 0);
        assert_eq!(t.value(0, 0, 0), Some(1.0));
        assert_eq!(t.value(0, 0, 1), None);
        assert_eq!(t.value(0, 0, 3), Some(4.0));
        t.decimals = Some(2);
        assert_eq!(t.display_cell(col, 3), "4.00");
        t.decimals = None;
        assert_eq!(t.display_cell(col, 3), "4");
    }

    #[test]
    fn create_edit_and_summarize() {
        let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 3, 2, 5);
        assert_eq!(t.subcolumns(), 3);
        assert_eq!(t.grid_columns().len(), 1 + 1 + 6);
        t.set_text(GridCol::X, 0, "1");
        t.set_text(GridCol::Y(0, 0), 0, "2");
        t.set_text(GridCol::Y(0, 1), 0, "4");
        t.set_text(GridCol::Y(0, 2), 0, "6*");
        let s = t.row_summary(0, 0).unwrap();
        assert_eq!(s.n, 2.0);
        assert_eq!(s.mean, 3.0);
        t.set_text(GridCol::Y(1, 0), 9, "1,5");
        assert_eq!(t.n_rows, 10);
        assert_eq!(t.value(1, 0, 9), Some(1.5));
        assert_eq!(t.used_rows(), 10);
    }

    #[test]
    fn summary_formats() {
        let mut t = DataTable::new(TableKind::Column, YFormat::MeanSemN, 1, 1, 1);
        t.set_text(GridCol::Y(0, 0), 0, "10");
        t.set_text(GridCol::Y(0, 1), 0, "2");
        t.set_text(GridCol::Y(0, 2), 0, "4");
        let s = t.row_summary(0, 0).unwrap();
        assert_eq!(s.sd, 4.0);
        assert!(t.is_summary_format());
    }

    #[test]
    fn rows_paste_sort() {
        let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, 3);
        t.paste_text(1, 0, "3\t30\n1\t10\n2\t20", false);
        t.sort_by_x();
        assert_eq!(t.x_value(0), Some(1.0));
        assert_eq!(t.value(0, 0, 2), Some(30.0));
        t.insert_rows(1, 2);
        assert_eq!(t.n_rows, 5);
        t.delete_rows(1, 2);
        assert_eq!(t.value(0, 0, 1), Some(20.0));
        t.paste_text(1, 0, "1\t2\t3\t4", false);
        assert_eq!(t.datasets.len(), 3);
        assert_eq!(letter(27), "AB");
    }

    #[test]
    fn the_type_of_a_table_changes_with_its_values() {
        let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 3, 2, 4);
        for r in 0..4 {
            t.set_number(GridCol::X, r, r as f64 * 10.0);
            for s in 0..3 {
                t.set_number(GridCol::Y(0, s), r, (r * 3 + s) as f64);
            }
        }
        // A contingency table has one value per row: the mean of the replicates.
        assert!(t.set_kind(TableKind::Contingency), "replicates were merged");
        assert_eq!(t.subcolumns(), 1);
        assert_eq!(t.value(0, 0, 1), Some(4.0));
        // Back to XY: the X values were kept.
        assert!(!t.set_kind(TableKind::XY));
        assert_eq!(t.x_value(2), Some(20.0));
        // Column and Grouped keep the replicates as they are.
        let mut g = DataTable::new(TableKind::Grouped, YFormat::Replicates, 2, 1, 2);
        g.set_number(GridCol::Y(0, 1), 0, 5.0);
        assert!(!g.set_kind(TableKind::Column));
        assert_eq!(g.value(0, 1, 0), Some(5.0));
    }
}
