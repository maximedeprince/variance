//! The cells of a data table: a number, a text or nothing, with an exclusion mark and a
//! highlight; and the reading and writing of numbers as typed or pasted.

use crate::style::Highlight;
use serde::{Deserialize, Serialize};

/// Content of a cell.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub enum CellValue {
    /// Empty cell.
    #[default]
    Empty,
    /// Number.
    Number(#[serde(with = "crate::nan_serde::f64")] f64),
    /// Text (row titles, categorical variables, labels).
    Text(String),
}

/// A cell of a data table.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Cell {
    /// Value.
    pub value: CellValue,
    /// Excluded values are shown in italics and ignored by analyses and graphs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub excluded: bool,
    /// Background color.
    #[serde(default, skip_serializing_if = "is_none_highlight")]
    pub color: Highlight,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if passes a reference"
)]
fn is_none_highlight(h: &Highlight) -> bool {
    *h == Highlight::None
}

impl Cell {
    /// Numeric cell.
    pub fn number(v: f64) -> Self {
        Cell { value: CellValue::Number(v), ..Default::default() }
    }

    /// Text cell.
    pub fn text(s: impl Into<String>) -> Self {
        Cell { value: CellValue::Text(s.into()), ..Default::default() }
    }

    /// Parses user input: numbers (accepting a decimal comma), otherwise text; empty
    /// strings give an empty cell.
    pub fn parse(input: &str) -> Self {
        let s = input.trim();
        if s.is_empty() {
            return Cell::default();
        }
        let excluded = s.ends_with('*');
        let core = s.trim_end_matches('*').trim();
        let v = parse_number(core);
        let mut c = match v {
            Some(v) => Cell::number(v),
            None => Cell::text(s),
        };
        c.excluded = excluded && v.is_some();
        c
    }

    /// Numeric value, `None` when empty, text or excluded.
    pub fn num(&self) -> Option<f64> {
        if self.excluded {
            return None;
        }
        match self.value {
            CellValue::Number(v) if v.is_finite() => Some(v),
            _ => None,
        }
    }

    /// Numeric value even when excluded.
    pub fn raw_num(&self) -> Option<f64> {
        match self.value {
            CellValue::Number(v) if v.is_finite() => Some(v),
            _ => None,
        }
    }

    /// Text content (numbers formatted with up to 10 significant digits).
    pub fn display(&self) -> String {
        match &self.value {
            CellValue::Empty => String::new(),
            CellValue::Number(v) => crate::format::format_general(*v),
            CellValue::Text(s) => s.clone(),
        }
    }

    /// Text that gives the same cell back when typed or pasted: every digit of a number,
    /// and the `*` of an excluded value.
    pub fn edit_text(&self) -> String {
        let s = match &self.value {
            CellValue::Empty => String::new(),
            CellValue::Number(v) => exact_text(*v),
            CellValue::Text(s) => s.clone(),
        };
        if self.excluded && !s.is_empty() { format!("{s}*") } else { s }
    }

    /// Whether the cell holds nothing.
    pub fn is_empty(&self) -> bool {
        matches!(self.value, CellValue::Empty)
    }
}

/// Parses a number written with a decimal point or a decimal comma, as spreadsheets copy
/// them: a typographic minus, spaces between groups of digits ("1 234,5") and thousands
/// separators when both separators are present ("1,234.5", "1.234,5") are accepted.
pub fn parse_number(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    if let Ok(v) = s.parse::<f64>() {
        return v.is_finite().then_some(v);
    }
    let mut t: String = s
        .chars()
        .filter(|c| !matches!(c, ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}' | '\''))
        .map(|c| if matches!(c, '\u{2212}' | '\u{2013}') { '-' } else { c })
        .collect();
    if t.contains(',') && t.contains('.') {
        // The last separator is the decimal one; the other separates thousands.
        let (dec, thousands) = if t.rfind(',') > t.rfind('.') { (',', '.') } else { ('.', ',') };
        t = t.replace(thousands, "").replace(dec, ".");
    } else {
        t = t.replace(',', ".");
    }
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Text of a number that reads back exactly (cell editor, clipboard): the shortest
/// decimal form, in scientific notation for very small or large magnitudes.
pub fn exact_text(v: f64) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let a = v.abs();
    if a != 0.0 && !(1e-5..1e15).contains(&a) {
        format!("{v:e}").replace('e', "E")
    } else {
        format!("{v}")
    }
}
