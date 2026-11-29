//! A table as text: the cells as shown and as edited, and copying and pasting delimited
//! text (tab, semicolon or comma).

use super::{
    CellValue, DataTable, GridCol, TableKind, XFormat, default_title, format_date, format_elapsed,
};

impl DataTable {
    /// Copies a rectangular selection as tab-separated text (every digit is kept).
    pub fn copy_tsv(&self, cols: &[GridCol], rows: std::ops::Range<usize>) -> String {
        rows.map(|r| cols.iter().map(|&c| self.edit_text(c, r)).collect::<Vec<_>>().join("\t"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Text shown in a cell: numbers with the decimals chosen for the table (Decimal
    /// Format), otherwise as entered.
    pub fn display_cell(&self, col: GridCol, row: usize) -> String {
        if col == GridCol::RowTitle {
            return self.row_titles.get(row).cloned().unwrap_or_default();
        }
        let cell = self.cell(col, row);
        let s = match (&cell.value, self.decimals) {
            (CellValue::Number(v), _)
                if col == GridCol::X && self.x_format == XFormat::Dates
                    || matches!(col, GridCol::X | GridCol::XError)
                        && self.x_format == XFormat::StartEndDates =>
            {
                format_date(*v)
            }
            (CellValue::Number(v), _)
                if col == GridCol::X && self.x_format == XFormat::ElapsedTime =>
            {
                format_elapsed(*v)
            }
            (CellValue::Number(v), Some(d)) if v.is_finite() => format!("{v:.*}", usize::from(d)),
            _ => cell.display(),
        };
        if cell.excluded && !s.is_empty() { format!("{s}*") } else { s }
    }

    /// Text that gives the same cell back when typed or pasted (dates and times written as
    /// such).
    pub fn edit_text(&self, col: GridCol, row: usize) -> String {
        match col {
            GridCol::RowTitle => self.row_titles.get(row).cloned().unwrap_or_default(),
            GridCol::X | GridCol::XError
                if matches!(self.x_format, XFormat::Dates | XFormat::ElapsedTime)
                    && col == GridCol::X
                    || self.x_format == XFormat::StartEndDates =>
            {
                let cell = self.cell(col, row);
                match cell.value {
                    CellValue::Number(_) => self.display_cell(col, row),
                    _ => cell.edit_text(),
                }
            }
            _ => self.cell(col, row).edit_text(),
        }
    }

    /// Pastes tab/semicolon/comma separated text starting at a grid position.
    pub fn paste_text(&mut self, start_col: usize, start_row: usize, text: &str, transpose: bool) {
        let rows = parse_delimited(text);
        let grid: Vec<Vec<String>> = if transpose {
            let w = rows.iter().map(Vec::len).max().unwrap_or(0);
            (0..w)
                .map(|j| rows.iter().map(|r| r.get(j).cloned().unwrap_or_default()).collect())
                .collect()
        } else {
            rows
        };
        let max_w = grid.iter().map(Vec::len).max().unwrap_or(0);
        // A pasted block replaces the whole rectangle: short rows (blank lines, missing
        // trailing fields) clear the cells they cover.
        let grid: Vec<Vec<String>> = grid
            .into_iter()
            .map(|mut r| {
                r.resize(max_w, String::new());
                r
            })
            .collect();
        // Grow data sets if the paste goes beyond the last column.
        loop {
            let cols = self.grid_columns();
            if start_col + max_w <= cols.len()
                || !matches!(
                    self.kind,
                    TableKind::XY
                        | TableKind::Column
                        | TableKind::Grouped
                        | TableKind::Contingency
                        | TableKind::Survival
                        | TableKind::PartsOfWhole
                        | TableKind::MultipleVariables
                        | TableKind::Nested
                )
            {
                break;
            }
            let i = self.datasets.len();
            self.push_dataset(&default_title(self.kind, i));
        }
        let cols = self.grid_columns();
        for (i, row) in grid.iter().enumerate() {
            for (j, v) in row.iter().enumerate() {
                if let Some(&c) = cols.get(start_col + j) {
                    self.set_text(c, start_row + i, v);
                }
            }
        }
    }
}

/// Splits text into rows and fields, detecting the delimiter (tab, semicolon or comma).
pub fn parse_delimited(text: &str) -> Vec<Vec<String>> {
    let first = text.lines().next().unwrap_or("");
    let delim = if first.contains('\t') {
        '\t'
    } else if first.contains(';') {
        ';'
    } else if first.contains(',') && !first.chars().any(|c| c.is_ascii_digit())
        || first.matches(',').count() > 1
    {
        ','
    } else {
        '\t'
    };
    // Blank lines inside the text are empty rows (an empty cell copied from a
    // spreadsheet); only the trailing ones are dropped.
    let mut lines: Vec<&str> = text.lines().map(|l| l.trim_end_matches('\r')).collect();
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    lines
        .into_iter()
        .map(|l| l.split(delim).map(|f| f.trim().trim_matches('"').to_string()).collect())
        .collect()
}
