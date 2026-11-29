//! Reshaping a multiple-variables table: variables extracted into an XY or a column table.

use crate::build::{column_table, txt, xy_table};
use crate::input::{mv_category, mv_numeric};
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_core::table::DataTable;

// ------------------------------------------------------------------ extract (multiple variables)
/// The options of the analysis *Reshape Table*.
pub(super) fn extract_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "target",
            "Create",
            "Options",
            ParamKind::Choice {
                default: "column",
                options: &[
                    ("column", "Column table: response grouped by a categorical variable"),
                    ("xy", "XY table: one variable vs another"),
                ],
            },
        ),
        ParamSpec::new("response", "Outcome variable (Y)", "Options", ParamKind::Dataset(1)),
        ParamSpec::new("group", "Grouping (or X) variable", "Options", ParamKind::Dataset(0)),
    ]
}

/// Variables offered first by Extract and Rearrange: the first categorical variable as the
/// grouping variable, the first continuous variable as the response.
pub fn extract_defaults(t: &DataTable) -> (usize, usize) {
    use variance_core::table::VariableType;
    let n = t.datasets.len();
    let of = |ty: VariableType| (0..n).find(|&d| t.variable_type(d) == ty);
    let group = of(VariableType::Categorical).unwrap_or(0);
    let response = (0..n)
        .find(|&d| d != group && t.variable_type(d) == VariableType::Continuous)
        .unwrap_or(usize::from(group != 1));
    (group, response)
}

/// Runs the analysis *Reshape Table*.
pub(super) fn run_extract(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let yv = crate::input::dataset_param(input, "response", 1);
    let gv = crate::input::dataset_param(input, "group", 0);
    let y = mv_numeric(t, yv);
    let out = if input.params.str("target", "column") == "xy" {
        let x = mv_numeric(t, gv);
        let rows: Vec<usize> =
            (0..t.n_rows).filter(|&r| x[r].is_finite() && y[r].is_finite()).collect();
        xy_table(
            &t.datasets[gv].title,
            &rows.iter().map(|&r| x[r]).collect::<Vec<_>>(),
            &[(t.datasets[yv].title.clone(), rows.iter().map(|&r| y[r]).collect())],
        )
    } else {
        let (levels, codes) = mv_category(t, gv);
        let cols: Vec<(String, Vec<f64>)> = levels
            .iter()
            .enumerate()
            .map(|(li, l)| {
                (
                    l.clone(),
                    (0..t.n_rows)
                        .filter(|&r| codes[r] == Some(li) && y[r].is_finite())
                        .map(|r| y[r])
                        .collect(),
                )
            })
            .collect();
        column_table(&cols)
    };
    let mut tab = ResultTab::new("Extract", vec!["Value".into()]);
    tab.row("Response", vec![txt(t.datasets[yv].title.clone())])
        .row("Grouping / X", vec![txt(t.datasets[gv].title.clone())]);
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable {
            name: format!("Extracted from {}", input.input_name),
            table: out,
        }],
        ..Default::default()
    })
}
