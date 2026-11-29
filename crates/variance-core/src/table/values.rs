//! Reading and writing the values of a table: cells set from typed text, numeric values,
//! summaries of rows (mean, SD, N…) and the categories of categorical variables.

use super::{
    Cell, CellValue, DataTable, GridCol, TableKind, VariableType, XFormat, YFormat, parse_date,
    parse_elapsed,
};

/// Summary of one row of one data set.
#[derive(Debug, Clone, PartialEq)]
pub struct RowSummary {
    /// Mean (or the single value).
    pub mean: f64,
    /// Standard deviation (NaN when unknown).
    pub sd: f64,
    /// Number of values.
    pub n: f64,
    /// Upward error (for asymmetric entry formats).
    pub plus: f64,
    /// Downward error.
    pub minus: f64,
    /// Raw replicate values (empty for summary formats).
    pub values: Vec<f64>,
}

impl RowSummary {
    /// Standard error of the mean.
    pub fn sem(&self) -> f64 {
        self.sd / self.n.sqrt()
    }
}

impl DataTable {
    /// Sets a cell from user input.
    pub fn set_text(&mut self, col: GridCol, row: usize, input: &str) {
        self.ensure_rows(row + 1);
        match col {
            GridCol::RowTitle => self.row_titles[row] = input.trim().to_string(),
            GridCol::X | GridCol::XError
                if matches!(self.x_format, XFormat::Dates | XFormat::ElapsedTime)
                    && col == GridCol::X
                    || self.x_format == XFormat::StartEndDates =>
            {
                let excluded = input.trim().ends_with('*');
                let core = input.trim().trim_end_matches('*').trim();
                let value = if self.x_format == XFormat::ElapsedTime {
                    parse_elapsed(core)
                } else {
                    parse_date(core)
                };
                let mut parsed = match value {
                    Some(v) => Cell::number(v),
                    None => Cell::parse(input),
                };
                parsed.excluded = excluded && value.is_some();
                if let Some(c) = self.cell_mut(col, row) {
                    let color = c.color;
                    *c = parsed;
                    c.color = color;
                }
            }
            _ => {
                let parsed = Cell::parse(input);
                if let Some(c) = self.cell_mut(col, row) {
                    let color = c.color;
                    *c = parsed;
                    c.color = color;
                }
            }
        }
    }

    /// Sets a numeric value.
    pub fn set_number(&mut self, col: GridCol, row: usize, v: f64) {
        if let Some(c) = self.cell_mut(col, row) {
            c.value = CellValue::Number(v);
        }
    }

    /// X value of a row (`None` if missing or excluded). Dates count the days since the
    /// first date of the table ("time 0"); elapsed times are hours.
    pub fn x_value(&self, row: usize) -> Option<f64> {
        let v = self.x.get(row).and_then(Cell::num)?;
        if self.x_format == XFormat::StartEndDates {
            // The time between the start and end dates, in the unit chosen.
            let end = self.x_error.get(row).and_then(Cell::num)?;
            return Some((end - v) / self.date_unit.days());
        }
        if self.x_format == XFormat::Dates {
            let first = self.x.iter().filter_map(Cell::num).fold(f64::INFINITY, f64::min);
            return Some(v - first);
        }
        Some(v)
    }

    /// Numeric value of a subcolumn cell.
    pub fn value(&self, ds: usize, sub: usize, row: usize) -> Option<f64> {
        self.datasets.get(ds)?.subcolumns.get(sub)?.get(row)?.num()
    }

    /// Index of the last row containing any value.
    pub fn used_rows(&self) -> usize {
        let mut last = 0;
        for r in 0..self.n_rows {
            let any = !self.row_titles[r].is_empty()
                || self.x.get(r).is_some_and(|c| !c.is_empty())
                || self.datasets.iter().any(|d| d.subcolumns.iter().any(|s| !s[r].is_empty()));
            if any {
                last = r + 1;
            }
        }
        last
    }

    /// Data sets that contain at least one value.
    pub fn used_datasets(&self) -> Vec<usize> {
        (0..self.datasets.len())
            .filter(|&d| {
                self.datasets[d].subcolumns.iter().any(|s| s.iter().any(|c| !c.is_empty()))
            })
            .collect()
    }

    /// All numeric (non-excluded) values of a data set, row by row.
    pub fn dataset_values(&self, ds: usize) -> Vec<f64> {
        let Some(d) = self.datasets.get(ds) else { return Vec::new() };
        let mut v = Vec::new();
        for r in 0..self.n_rows {
            for s in &d.subcolumns {
                if let Some(x) = s[r].num() {
                    v.push(x);
                }
            }
        }
        v
    }

    /// Summary of one row of a data set according to the entry format.
    pub fn row_summary(&self, ds: usize, row: usize) -> Option<RowSummary> {
        let d = self.datasets.get(ds)?;
        let get = |s: usize| d.subcolumns.get(s).and_then(|c| c.get(row)).and_then(Cell::num);
        let f = if self.kind.supports_subcolumns() && self.kind != TableKind::Nested {
            self.y_format
        } else {
            YFormat::Replicates
        };
        match f {
            YFormat::Replicates => {
                let values: Vec<f64> = (0..d.subcolumns.len()).filter_map(get).collect();
                if values.is_empty() {
                    return None;
                }
                let n = values.len() as f64;
                // Mean rounded to the double nearest the exact one (as in the analyses): a
                // compensated sum (Neumaier), then the quotient corrected by the exact
                // remainder of the division; SD by the corrected two-pass formula.
                let (mut s, mut c) = (0.0f64, 0.0f64);
                for &v in &values {
                    let t = s + v;
                    c += if s.abs() >= v.abs() { (s - t) + v } else { (v - t) + s };
                    s = t;
                }
                let m0 = s / n;
                let mean = if m0.is_finite() && c.is_finite() {
                    m0 + ((-m0).mul_add(n, s) + c) / n
                } else {
                    m0
                };
                let sd = if values.len() > 1 {
                    let (s1, s2) = values.iter().fold((0.0, 0.0), |(s1, s2), v| {
                        let d = v - mean;
                        (s1 + d, s2 + d * d)
                    });
                    let ss = s2 - s1 * s1 / n;
                    ((if ss < 0.0 { 0.0 } else { ss }) / (n - 1.0)).sqrt()
                } else {
                    f64::NAN
                };
                Some(RowSummary { mean, sd, n, plus: sd, minus: sd, values })
            }
            YFormat::MeanSd
            | YFormat::MeanSem
            | YFormat::MeanCv
            | YFormat::MeanSdN
            | YFormat::MeanSemN
            | YFormat::MeanCvN => {
                let mean = get(0)?;
                let err = get(1).unwrap_or(f64::NAN);
                let n = if matches!(f, YFormat::MeanSdN | YFormat::MeanSemN | YFormat::MeanCvN) {
                    get(2).unwrap_or(f64::NAN)
                } else {
                    f64::NAN
                };
                let sd = match f {
                    YFormat::MeanSd | YFormat::MeanSdN => err,
                    YFormat::MeanSem | YFormat::MeanSemN => err * n.sqrt(),
                    _ => err / 100.0 * mean.abs(),
                };
                let shown = match f {
                    YFormat::MeanSem | YFormat::MeanSemN => err,
                    _ => sd,
                };
                Some(RowSummary { mean, sd, n, plus: shown, minus: shown, values: Vec::new() })
            }
            YFormat::MeanPlusMinus => {
                let mean = get(0)?;
                Some(RowSummary {
                    mean,
                    sd: f64::NAN,
                    n: f64::NAN,
                    plus: get(1).unwrap_or(f64::NAN),
                    minus: get(2).unwrap_or(f64::NAN),
                    values: Vec::new(),
                })
            }
            YFormat::MeanUpperLower => {
                let mean = get(0)?;
                Some(RowSummary {
                    mean,
                    sd: f64::NAN,
                    n: f64::NAN,
                    plus: get(1).map_or(f64::NAN, |u| u - mean),
                    minus: get(2).map_or(f64::NAN, |l| mean - l),
                    values: Vec::new(),
                })
            }
        }
    }

    /// Whether Y values are entered as summary data (mean/SD/N…) rather than raw values.
    pub fn is_summary_format(&self) -> bool {
        self.y_format != YFormat::Replicates
            && matches!(self.kind, TableKind::XY | TableKind::Grouped | TableKind::Column)
    }

    /// Row label: row title, or X value, or row number.
    pub fn row_label(&self, row: usize) -> String {
        if let Some(t) = self.row_titles.get(row).filter(|t| !t.is_empty()) {
            return t.clone();
        }
        if let Some(x) = self.x.get(row).and_then(Cell::raw_num) {
            return crate::format::format_general(x);
        }
        format!("Row {}", row + 1)
    }

    /// Clears every value (keeps titles and structure).
    pub fn clear_values(&mut self) {
        for c in self.x.iter_mut().chain(self.x_error.iter_mut()) {
            *c = Cell::default();
        }
        for ds in &mut self.datasets {
            for s in &mut ds.subcolumns {
                s.fill(Cell::default());
            }
        }
    }

    /// Applies `f` to every cell of a rectangular grid selection.
    pub fn for_each_in(
        &mut self,
        cols: &[GridCol],
        rows: std::ops::Range<usize>,
        mut f: impl FnMut(&mut Cell),
    ) {
        for &c in cols {
            for r in rows.clone() {
                if let Some(cell) = self.cell_mut(c, r) {
                    f(cell);
                }
            }
        }
    }

    /// Effective variable type of a data set (resolving `Auto`).
    pub fn variable_type(&self, ds: usize) -> VariableType {
        let d = &self.datasets[ds];
        match d.var_type {
            VariableType::Auto => {
                let has_text =
                    d.subcolumns.iter().flatten().any(|c| matches!(c.value, CellValue::Text(_)));
                if has_text { VariableType::Categorical } else { VariableType::Continuous }
            }
            t => t,
        }
    }

    /// Category levels of a categorical variable (explicit order first, then by
    /// appearance).
    pub fn levels(&self, ds: usize) -> Vec<String> {
        let d = &self.datasets[ds];
        let mut out: Vec<String> = d.levels.clone();
        for c in d.subcolumns.iter().flatten() {
            if c.excluded {
                continue;
            }
            let s = match &c.value {
                CellValue::Text(s) => s.clone(),
                CellValue::Number(v) => crate::format::format_general(*v),
                CellValue::Empty => continue,
            };
            if !out.contains(&s) {
                out.push(s);
            }
        }
        out
    }

    /// Text of a cell of a data set's first subcolumn (for categorical variables).
    pub fn category(&self, ds: usize, row: usize) -> Option<String> {
        let c = self.datasets.get(ds)?.subcolumns.first()?.get(row)?;
        if c.excluded {
            return None;
        }
        match &c.value {
            CellValue::Text(s) => Some(s.clone()),
            CellValue::Number(v) => Some(crate::format::format_general(*v)),
            CellValue::Empty => None,
        }
    }
}
