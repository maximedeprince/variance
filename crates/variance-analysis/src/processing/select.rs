//! Filtering the rows of a table and computing new variables.

use crate::build::int;
use crate::input::{is_categorical, mv_numeric};
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue};
use variance_core::table::{DataTable, GridCol, TableKind, VariableType, YFormat};
use variance_expr::Program;

// ------------------------------------------------------------------ select and transform
/// The options of the analysis *Filter Rows and Compute Variables*.
pub(super) fn select_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec {
            help: "Expression using variable names (spaces replaced by _), e.g. Age > 30 AND Weight < 90. Empty = keep all rows.",
            ..ParamSpec::new("filter", "Keep rows where", "Options", ParamKind::Text(""))
        },
        ParamSpec {
            help: "One per line: NewName = expression, e.g. BMI = Weight/Height^2, Z = standardize(Age) is not available — use (Age - 40)/10.",
            ..ParamSpec::new("new_vars", "New variables", "Options", ParamKind::MultiText(""))
        },
        ParamSpec::new(
            "variables",
            "Variables to keep (empty = all)",
            "Options",
            ParamKind::Datasets,
        ),
    ]
}

/// A column title turned into a variable name of the expressions: letters, digits and underscores,
/// starting with a letter.
fn sanitize(s: &str) -> String {
    let mut out: String = s.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
    if out.chars().next().is_none_or(|c| c.is_ascii_digit()) {
        out.insert(0, 'V');
    }
    out
}

/// Runs the analysis *Filter Rows and Compute Variables*.
pub(super) fn run_select(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let names: Vec<String> = t.datasets.iter().map(|d| sanitize(&d.title)).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let numeric: Vec<Vec<f64>> = (0..t.datasets.len())
        .map(|d| if is_categorical(t, d) { vec![f64::NAN; t.n_rows] } else { mv_numeric(t, d) })
        .collect();
    let filter_src = input.params.str("filter", "").trim().to_string();
    let filter = if filter_src.is_empty() {
        None
    } else {
        Some(
            Program::compile_expression(&filter_src, &refs)
                .map_err(|e| input_err(format!("filter: {e}")))?,
        )
    };
    if let Some(f) = &filter
        && let Some(p) = f.parameters().first()
    {
        return Err(input_err(format!("filter: unknown variable '{p}'")));
    }
    let used = t.used_rows();
    let rows: Vec<usize> = (0..used)
        .filter(|&r| {
            filter.as_ref().is_none_or(|f| {
                let vals: Vec<f64> = numeric.iter().map(|c| c[r]).collect();
                f.eval(&vals, &[]) != 0.0
            })
        })
        .collect();
    let keep = crate::input::datasets_param(input, "variables");
    let mut out =
        DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 0, rows.len());
    for &d in &keep {
        let i = out.datasets.len();
        out.push_dataset(&t.datasets[d].title);
        out.datasets[i].var_type = t.datasets[d].var_type;
        for (k, &r) in rows.iter().enumerate() {
            out.datasets[i].subcolumns[0][k] = t.datasets[d].subcolumns[0][r].clone();
        }
    }
    for line in input.params.str("new_vars", "").lines().map(str::trim).filter(|l| !l.is_empty()) {
        let Some((name, expr)) = line.split_once('=') else {
            return Err(input_err(format!("'{line}': expected Name = expression")));
        };
        let prog = Program::compile_expression(expr, &refs)
            .map_err(|e| input_err(format!("{}: {e}", name.trim())))?;
        if let Some(p) = prog.parameters().first() {
            return Err(input_err(format!("{}: unknown variable '{p}'", name.trim())));
        }
        let i = out.datasets.len();
        out.push_dataset(name.trim());
        out.datasets[i].var_type = VariableType::Continuous;
        for (k, &r) in rows.iter().enumerate() {
            let vals: Vec<f64> = numeric.iter().map(|c| c[r]).collect();
            let v = prog.eval(&vals, &[]);
            if v.is_finite() {
                out.set_number(GridCol::Y(i, 0), k, v);
            }
        }
    }
    let mut tab = ResultTab::new("Filter and compute", vec!["Value".into()]);
    tab.row("Rows kept", vec![int(rows.len())]).row("Variables", vec![int(out.datasets.len())]);
    if rows.is_empty() {
        tab.row("Warning", vec![ResultValue::Text("No row satisfies the filter".into())]);
    }
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable {
            name: format!("Selection of {}", input.input_name),
            table: out,
        }],
        ..Default::default()
    })
}
