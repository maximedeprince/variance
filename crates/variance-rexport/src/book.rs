//! Values of Variance's results, read from the result book to be copied into the script.

use crate::script::Expected;
use variance_core::results::{ResultBook, ResultRow, ResultTab, ResultValue};

pub use variance_core::results::{
    find_row as find, find_row_prefix as find_prefix, find_row_suffix as find_suffix, numbers_in,
    parse_shown, section,
};

/// Read access to a result book.
#[derive(Clone, Copy)]
pub struct Book<'a> {
    /// The book.
    pub book: &'a ResultBook,
}

/// Rows of a tab, or of one of its sections.
pub type Rows<'a> = &'a [ResultRow];

impl<'a> Book<'a> {
    /// Wraps a book.
    pub fn new(book: &'a ResultBook) -> Self {
        Book { book }
    }

    /// Tab by name.
    pub fn tab(self, name: &str) -> Option<&'a ResultTab> {
        self.book.tabs.iter().find(|t| t.name == name)
    }

    /// Rows of a tab (empty when the tab is absent).
    pub fn rows(self, tab: &str) -> Rows<'a> {
        self.tab(tab).map_or(&[], |t| &t.rows[..])
    }

    /// Rows of a tab from the header `header` (excluded) to the next header.
    pub fn section(self, tab: &str, header: &str) -> Rows<'a> {
        self.tab(tab).and_then(|t| section(t, header)).unwrap_or(&[])
    }

    /// Rows of a tab from the first header whose label starts with `prefix`.
    pub fn section_prefix(self, tab: &str, prefix: &str) -> Rows<'a> {
        let Some(t) = self.tab(tab) else { return &[] };
        let Some(h) = t.rows.iter().find(|r| {
            r.style == variance_core::results::RowStyle::Header && r.label.starts_with(prefix)
        }) else {
            return &[];
        };
        section(t, &h.label).unwrap_or(&[])
    }

    /// Output table by name.
    pub fn output(self, name: &str) -> Option<&'a variance_core::results::OutputTable> {
        self.book.outputs.iter().find(|o| o.name == name)
    }

    /// Column titles of a tab.
    pub fn columns(self, tab: &str) -> Vec<String> {
        self.tab(tab).map(|t| t.columns.clone()).unwrap_or_default()
    }
}

/// Numeric content of a cell: a number stored with full precision, NaN for an empty cell
/// (Variance leaves the values it cannot compute empty), a number read from a short text
/// ("∞", "12"), `Missing` when there is no such cell.
pub fn cell(row: Option<&ResultRow>, col: usize) -> Expected {
    let Some(row) = row else { return Expected::Missing };
    match row.cells.get(col) {
        Some(ResultValue::Number(v) | ResultValue::P(v)) => Expected::Value(*v),
        Some(ResultValue::Integer(i)) => Expected::Value(*i as f64),
        Some(ResultValue::Empty) => Expected::Value(f64::NAN),
        Some(ResultValue::Text(s)) => match parse_shown(s) {
            Some(v) => Expected::Value(v),
            None => Expected::Missing,
        },
        // No such cell, or a cell of another kind.
        _ => Expected::Missing,
    }
}

/// Both limits of an interval cell (NaN when the interval is empty).
pub fn interval(row: Option<&ResultRow>, col: usize) -> (Expected, Expected) {
    let Some(row) = row else { return (Expected::Missing, Expected::Missing) };
    match row.cells.get(col) {
        Some(ResultValue::Interval(a, b)) => (Expected::Value(*a), Expected::Value(*b)),
        None => (Expected::Missing, Expected::Missing),
        // An empty cell, or a cell of another kind.
        Some(_) => (Expected::Value(f64::NAN), Expected::Value(f64::NAN)),
    }
}

/// Text of a cell.
pub fn text(row: Option<&ResultRow>, col: usize) -> Option<&str> {
    match row?.cells.get(col)? {
        ResultValue::Text(s) => Some(s.as_str()),
        _ => None,
    }
}

/// Numbers written in a text cell ("t=2.345, df=18" → [2.345, 18]).
pub fn text_numbers(row: Option<&ResultRow>, col: usize) -> Vec<f64> {
    text(row, col).map(numbers_in).unwrap_or_default()
}

/// The `i`-th number of a text cell, shown with `digits` significant digits (`None`: the
/// number is written with all its digits).
pub fn text_number(row: Option<&ResultRow>, col: usize, i: usize, digits: Option<u8>) -> Expected {
    match text_numbers(row, col).get(i) {
        Some(&v) => match digits {
            Some(d) => Expected::Shown(v, d),
            None => Expected::Value(v),
        },
        None => Expected::Missing,
    }
}
