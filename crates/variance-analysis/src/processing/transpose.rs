//! Transposing a table: rows become data sets.

use crate::build::int;
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_core::table::TableKind;

// ------------------------------------------------------------------ transpose
/// Runs the analysis *Transpose Table*.
pub(super) fn run_transpose(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let used = t.used_rows();
    let row_titles: Vec<String> =
        input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let cols: Vec<(String, Vec<f64>)> = (0..used)
        .map(|r| {
            (
                t.row_label(r),
                input
                    .datasets
                    .iter()
                    .map(|&d| crate::input::row_value(t, d, r).unwrap_or(f64::NAN))
                    .collect(),
            )
        })
        .collect();
    let out = crate::build::grouped_table(&row_titles, &cols, TableKind::Grouped);
    let mut tab = ResultTab::new("Transpose", vec!["Value".into()]);
    tab.row("Rows", vec![int(row_titles.len())]).row("Data sets", vec![int(cols.len())]);
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable {
            name: format!("Transpose of {}", input.input_name),
            table: out,
        }],
        ..Default::default()
    })
}
