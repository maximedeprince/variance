//! Rescaling concentrations (X): replacing zero, scaling and taking logarithms.

use crate::build::int;
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_core::table::CellValue;

// ------------------------------------------------------------------ concentrations
/// The options of the analysis *Rescale X (Concentrations)*.
pub(super) fn conc_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new("replace_zero", "Replace X = 0 with", "Options", ParamKind::Text("")),
        ParamSpec::new(
            "operation",
            "Then",
            "Options",
            ParamKind::Choice {
                default: "none",
                options: &[
                    ("none", "No change"),
                    ("multiply", "Multiply by K"),
                    ("divide", "Divide by K"),
                ],
            },
        ),
        ParamSpec::new(
            "k",
            "K",
            "Options",
            ParamKind::Number { default: 1.0, min: -1e300, max: 1e300 },
        ),
        ParamSpec::new(
            "log",
            "Finally",
            "Options",
            ParamKind::Choice {
                default: "log10",
                options: &[
                    ("none", "Do not take the logarithm"),
                    ("log10", "Transform to logarithms (base 10)"),
                    ("ln", "Natural logarithms"),
                    ("log2", "Logarithms base 2"),
                ],
            },
        ),
    ]
}

/// Runs the analysis *Rescale X (Concentrations)*.
pub(super) fn run_transform_conc(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let mut out = input.table.clone();
    out.datasets = input.datasets.iter().map(|&d| input.table.datasets[d].clone()).collect();
    let zero = variance_core::table::parse_number(input.params.str("replace_zero", ""));
    let k = input.params.f64("k", 1.0);
    for c in &mut out.x {
        let Some(mut x) = c.num() else { continue };
        if x == 0.0
            && let Some(z) = zero
        {
            x = z;
        }
        x = match input.params.str("operation", "none") {
            "multiply" => x * k,
            "divide" => x / k,
            _ => x,
        };
        x = match input.params.str("log", "log10") {
            "log10" => x.log10(),
            "ln" => x.ln(),
            "log2" => x.log2(),
            _ => x,
        };
        c.value = if x.is_finite() { CellValue::Number(x) } else { CellValue::Empty };
    }
    let title = if input.table.x_title.is_empty() { "X" } else { input.table.x_title.as_str() };
    out.x_title = match input.params.str("log", "log10") {
        "log10" => format!("log({title})"),
        "ln" => format!("ln({title})"),
        "log2" => format!("log2({title})"),
        _ => input.table.x_title.clone(),
    };
    let mut tab = ResultTab::new("Transform concentrations", vec!["Value".into()]);
    tab.row("Rows transformed", vec![int(out.x.iter().filter(|c| c.num().is_some()).count())]);
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable {
            name: format!("Transformed {}", input.input_name),
            table: out,
        }],
        ..Default::default()
    })
}
