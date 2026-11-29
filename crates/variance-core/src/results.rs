//! Results sheets: the analysis definition (input, parameters) and its computed
//! [`ResultBook`] (tabs of formatted results, output tables, curves, annotations).

use crate::format::{PValueStyle, format_interval, format_p, format_sig, significance};
use crate::ids::SheetId;
use crate::params::ParamSet;
use crate::table::DataTable;
use serde::{Deserialize, Serialize};

/// A value displayed in a results table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ResultValue {
    /// Empty cell.
    Empty,
    /// Free text.
    Text(String),
    /// Number shown with the analysis' significant digits.
    Number(#[serde(with = "crate::nan_serde::f64")] f64),
    /// Integer.
    Integer(i64),
    /// P value (formatted with the P value style).
    P(#[serde(with = "crate::nan_serde::f64")] f64),
    /// Significance summary of a P value (ns, *, **…).
    Stars(#[serde(with = "crate::nan_serde::f64")] f64),
    /// Confidence interval.
    Interval(
        #[serde(with = "crate::nan_serde::f64")] f64,
        #[serde(with = "crate::nan_serde::f64")] f64,
    ),
    /// Yes / No.
    YesNo(bool),
}

impl ResultValue {
    /// Formats the value.
    pub fn display(&self, digits: usize, style: PValueStyle) -> String {
        match self {
            ResultValue::Empty => String::new(),
            ResultValue::Text(s) => s.clone(),
            ResultValue::Number(v) => format_sig(*v, digits),
            ResultValue::Integer(i) => i.to_string(),
            ResultValue::P(p) => format_p(*p, style),
            ResultValue::Stars(p) => significance(*p, style).to_string(),
            ResultValue::Interval(a, b) => format_interval(*a, *b, digits),
            ResultValue::YesNo(b) => if *b { "Yes" } else { "No" }.to_string(),
        }
    }

    /// Numeric value, if any (used by scripts and hooked constants).
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            ResultValue::Number(v) | ResultValue::P(v) => Some(*v),
            ResultValue::Integer(i) => Some(*i as f64),
            _ => None,
        }
    }
}

/// Visual role of a results row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RowStyle {
    /// Normal row.
    #[default]
    Normal,
    /// Section header (bold).
    Header,
    /// Blank separator.
    Blank,
    /// Free text over the whole width (narrative results).
    Paragraph,
}

/// One row of a results table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResultRow {
    /// Row label.
    pub label: String,
    /// Cells (one per column after the label column).
    pub cells: Vec<ResultValue>,
    /// Style.
    pub style: RowStyle,
}

/// A tab of results (e.g. "Tabular results", "Descriptive statistics").
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ResultTab {
    /// Tab name.
    pub name: String,
    /// Column titles (after the label column).
    pub columns: Vec<String>,
    /// Rows.
    pub rows: Vec<ResultRow>,
}

impl ResultTab {
    /// New tab with column titles.
    pub fn new(name: impl Into<String>, columns: Vec<String>) -> Self {
        Self { name: name.into(), columns, rows: Vec::new() }
    }

    /// Appends a section header.
    pub fn header(&mut self, label: impl Into<String>) -> &mut Self {
        self.rows.push(ResultRow {
            label: label.into(),
            cells: Vec::new(),
            style: RowStyle::Header,
        });
        self
    }

    /// Appends a blank row.
    pub fn blank(&mut self) -> &mut Self {
        self.rows.push(ResultRow {
            label: String::new(),
            cells: Vec::new(),
            style: RowStyle::Blank,
        });
        self
    }

    /// Appends a paragraph: free text over the whole width (narrative results).
    pub fn paragraph(&mut self, text: impl Into<String>) -> &mut Self {
        self.rows.push(ResultRow {
            label: text.into(),
            cells: Vec::new(),
            style: RowStyle::Paragraph,
        });
        self
    }

    /// Appends a row.
    pub fn row(&mut self, label: impl Into<String>, cells: Vec<ResultValue>) -> &mut Self {
        self.rows.push(ResultRow { label: label.into(), cells, style: RowStyle::Normal });
        self
    }

    /// Finds the first row with a given label.
    pub fn find(&self, label: &str) -> Option<&ResultRow> {
        self.rows.iter().find(|r| r.label.eq_ignore_ascii_case(label))
    }
}

/// A curve produced by an analysis (fit, spline, survival staircase…).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Curve {
    /// Name.
    pub name: String,
    /// Data set of the input it belongs to (for coloring).
    pub dataset: Option<usize>,
    /// Points.
    #[serde(with = "crate::nan_serde::pairs")]
    pub points: Vec<(f64, f64)>,
    /// Lower band (confidence/prediction), same X as `points`.
    #[serde(default, with = "crate::nan_serde::pairs")]
    pub lower: Vec<(f64, f64)>,
    /// Upper band.
    #[serde(default, with = "crate::nan_serde::pairs")]
    pub upper: Vec<(f64, f64)>,
    /// Draw as a staircase (survival curves).
    #[serde(default)]
    pub staircase: bool,
    /// Tick marks (censored subjects) for survival curves.
    #[serde(default, with = "crate::nan_serde::pairs")]
    pub marks: Vec<(f64, f64)>,
    /// Output table of the analysis the curve is drawn with (lines of a Bland-Altman plot, of
    /// a ROC curve…); `None`: a curve on the analyzed data (fit, spline…).
    #[serde(default)]
    pub on_output: Option<usize>,
}

/// A comparison usable by pairwise-comparison annotations on graphs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlotComparison {
    /// First group (data set or column index).
    pub a: usize,
    /// Second group.
    pub b: usize,
    /// For grouped graphs: the row (category) the comparison belongs to.
    pub row: Option<usize>,
    /// Adjusted P value (or q value).
    #[serde(with = "crate::nan_serde::f64")]
    pub p: f64,
}

/// A table produced by an analysis (transformed data, residuals, frequencies…).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputTable {
    /// Name.
    pub name: String,
    /// Data.
    pub table: DataTable,
}

/// Dendrogram of the rows of an analysis' first output table (hierarchical clustering):
/// leaves 0..n are the analyzed rows in their original order.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ResultTree {
    /// Number of leaves.
    pub n: usize,
    /// Merges in order: (first cluster, second cluster, height, size); id n + s is the
    /// cluster made at step s.
    pub merges: Vec<(usize, usize, f64, usize)>,
    /// Leaf order: the order of the rows of the output table.
    pub order: Vec<usize>,
}

/// Everything an analysis produced.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ResultBook {
    /// Result tabs.
    pub tabs: Vec<ResultTab>,
    /// Output tables (graphable, chainable).
    pub outputs: Vec<OutputTable>,
    /// Curves to superimpose on graphs of the input data.
    pub curves: Vec<Curve>,
    /// Comparisons for pairwise annotations.
    pub comparisons: Vec<PlotComparison>,
    /// Compact letter display per group.
    pub letters: Vec<String>,
    /// Warnings shown at the top of the results.
    pub warnings: Vec<String>,
    /// Number of significant digits used for display.
    pub digits: usize,
    /// P value style used for display.
    pub p_style: PValueStyle,
    /// Dendrogram of the rows of the first output table (hierarchical clustering).
    #[serde(default)]
    pub tree: Option<ResultTree>,
    /// Data sets drawn on the right Y axis by the graph created with the results: (output
    /// table, data set). For a second quantity on another scale (mean silhouette next to the
    /// within-cluster sum of squares).
    #[serde(default)]
    pub right_axis: Vec<(usize, usize)>,
}

impl ResultBook {
    /// Finds a tab by name.
    pub fn tab(&self, name: &str) -> Option<&ResultTab> {
        self.tabs.iter().find(|t| t.name.eq_ignore_ascii_case(name))
    }

    /// Cell value by (tab index, row label, column index) — used by scripts (`WTable`) and
    /// hooked constants.
    pub fn lookup(&self, tab: usize, row: &str, col: usize) -> Option<&ResultValue> {
        self.tabs.get(tab)?.find(row)?.cells.get(col)
    }

    /// Cell value by numeric position (1-based row and column, as in scripts).
    pub fn cell_at(&self, tab: usize, row: usize, col: usize) -> Option<&ResultValue> {
        let t = self.tabs.get(tab)?;
        let r = t.rows.get(row.checked_sub(1)?)?;
        r.cells.get(col.checked_sub(1)?)
    }
}

/// A results sheet: which analysis, on which data, with which parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResultsSheet {
    /// Identifier of the analysis in the registry (e.g. `"ttest"`).
    pub analysis: String,
    /// Input sheet (data table or results sheet).
    pub input: SheetId,
    /// When the input is a results sheet: index of its output table.
    #[serde(default)]
    pub input_output: Option<usize>,
    /// Data sets analysed (empty = all).
    #[serde(default)]
    pub datasets: Vec<usize>,
    /// Parameters.
    pub params: ParamSet,
    /// Computed results (`None` until computed).
    #[serde(default)]
    pub book: Option<ResultBook>,
    /// Error message of the last computation.
    #[serde(default)]
    pub error: Option<String>,
    /// Frozen results are not recomputed.
    #[serde(default)]
    pub frozen: bool,
    /// The input sheet was deleted.
    #[serde(default)]
    pub orphaned: bool,
    /// Background colors given to result cells: (tab, row, column, color).
    #[serde(default)]
    pub highlights: Vec<(usize, usize, usize, crate::style::Highlight)>,
    /// Individual formats of the points of the output tables: (output, format).
    #[serde(default)]
    pub point_formats: Vec<(usize, crate::table::PointFormat)>,
    /// Values of the output tables excluded by the user: (output, data set, row). They
    /// are marked excluded again after every recalculation.
    #[serde(default)]
    pub excluded: Vec<(usize, usize, usize)>,
}

impl ResultsSheet {
    /// New, not yet computed, results sheet.
    pub fn new(analysis: &str, input: SheetId, params: ParamSet) -> Self {
        Self {
            analysis: analysis.to_string(),
            input,
            input_output: None,
            datasets: Vec::new(),
            params,
            book: None,
            error: None,
            frozen: false,
            orphaned: false,
            highlights: Vec::new(),
            point_formats: Vec::new(),
            excluded: Vec::new(),
        }
    }

    /// Marks the values excluded by the user in the output tables of the book.
    pub fn apply_exclusions(&mut self) {
        let Some(book) = self.book.as_mut() else { return };
        for &(o, d, r) in &self.excluded {
            let Some(ds) = book.outputs.get_mut(o).and_then(|out| out.table.datasets.get_mut(d))
            else {
                continue;
            };
            for sub in &mut ds.subcolumns {
                if let Some(c) = sub.get_mut(r) {
                    c.excluded = true;
                }
            }
        }
    }
}

/// Rows of a tab from the header `header` (excluded) to the next header.
pub fn section<'t>(tab: &'t ResultTab, header: &str) -> Option<&'t [ResultRow]> {
    let start = tab.rows.iter().position(|r| r.style == RowStyle::Header && r.label == header)? + 1;
    let len = tab.rows[start..]
        .iter()
        .position(|r| r.style == RowStyle::Header)
        .unwrap_or(tab.rows.len() - start);
    Some(&tab.rows[start..start + len])
}

/// First normal row with this exact label.
pub fn find_row<'t>(rows: &'t [ResultRow], label: &str) -> Option<&'t ResultRow> {
    rows.iter().find(|r| r.style == RowStyle::Normal && r.label == label)
}

/// First normal row whose label starts with `prefix`.
pub fn find_row_prefix<'t>(rows: &'t [ResultRow], prefix: &str) -> Option<&'t ResultRow> {
    rows.iter().find(|r| r.style == RowStyle::Normal && r.label.starts_with(prefix))
}

/// First normal row whose label ends with `suffix`.
pub fn find_row_suffix<'t>(rows: &'t [ResultRow], suffix: &str) -> Option<&'t ResultRow> {
    rows.iter().find(|r| r.style == RowStyle::Normal && r.label.ends_with(suffix))
}

/// Reads a number displayed by Variance (`format_sig`, `Display`, `"∞"`).
pub fn parse_shown(s: &str) -> Option<f64> {
    match s.trim() {
        "∞" => Some(f64::INFINITY),
        "-∞" => Some(f64::NEG_INFINITY),
        t => t.parse::<f64>().ok(),
    }
}

/// Numbers found in a text (`"t=2.345, df=18"` → `[2.345, 18.0]`).
pub fn numbers_in(s: &str) -> Vec<f64> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let flush = |cur: &mut String, out: &mut Vec<f64>| {
        if !cur.is_empty() {
            let t = cur.trim_end_matches(['e', 'E', '+', '-', '.']);
            if let Ok(v) = t.parse::<f64>() {
                out.push(v);
            }
            cur.clear();
        }
    };
    let chars: Vec<char> = s.chars().collect();
    for (i, &ch) in chars.iter().enumerate() {
        let starts_number = ch.is_ascii_digit()
            || (ch == '-' && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit() || *c == '.'))
            || (ch == '.' && chars.get(i + 1).is_some_and(char::is_ascii_digit));
        let continues = ch.is_ascii_digit()
            || ch == '.'
            || ((ch == 'e' || ch == 'E') && !cur.is_empty())
            || ((ch == '-' || ch == '+') && cur.ends_with(['e', 'E']));
        if cur.is_empty() {
            if starts_number {
                cur.push(ch);
            }
        } else if continues {
            cur.push(ch);
        } else {
            flush(&mut cur, &mut out);
            if starts_number {
                cur.push(ch);
            }
        }
    }
    flush(&mut cur, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_in_text() {
        assert_eq!(numbers_in("t=2.345, df=18"), vec![2.345, 18.0]);
        assert_eq!(numbers_in("F (2, 27) = 3.456"), vec![2.0, 27.0, 3.456]);
        assert_eq!(numbers_in("-1.5e-7 ± 2e3"), vec![-1.5e-7, 2000.0]);
        assert_eq!(numbers_in("12.5, -3"), vec![12.5, -3.0]);
        assert_eq!(numbers_in("t=-0.5, df=3.2"), vec![-0.5, 3.2]);
    }
}
