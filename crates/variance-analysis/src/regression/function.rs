//! Function curve: an equation, or a family of curves, plotted over a range of X.

use crate::build::{num, txt, xy_table};
use crate::nonlin::resolve_model;
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{OutputTable, ResultBook, ResultTab};

// ------------------------------------------------------------------ plot a function
/// The options of the analysis *Function Curve*.
pub(super) fn function_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new("equation", "Equation", "Function", ParamKind::Equation("Gaussian peak")),
        ParamSpec::new("custom_equation", "Custom equation", "Function", ParamKind::MultiText("")),
        ParamSpec {
            help: "Parameter values, one per line: 'Mean = 0'.",
            ..ParamSpec::new("values", "Parameter values", "Function", ParamKind::MultiText(""))
        },
        ParamSpec::new(
            "x_start",
            "Starting X",
            "Range",
            ParamKind::Number { default: -5.0, min: -1e300, max: 1e300 },
        ),
        ParamSpec::new(
            "x_end",
            "Ending X",
            "Range",
            ParamKind::Number { default: 5.0, min: -1e300, max: 1e300 },
        ),
        ParamSpec::new(
            "segments",
            "Number of segments",
            "Range",
            ParamKind::Integer { default: 200, min: 2, max: 10000 },
        ),
        ParamSpec::new(
            "family_param",
            "Plot a family of curves: parameter to vary",
            "Family",
            ParamKind::Text(""),
        ),
        ParamSpec::new("family_values", "Values (comma separated)", "Family", ParamKind::Text("")),
        ParamSpec::new(
            "derivative",
            "Also plot",
            "Options",
            ParamKind::Choice {
                default: "none",
                options: &[
                    ("none", "Function only"),
                    ("d1", "First derivative"),
                    ("d2", "Second derivative"),
                    ("integral", "Integral"),
                ],
            },
        ),
    ]
}

/// Runs the analysis *Function Curve*.
pub(super) fn run_function(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let model = resolve_model(input, "equation", "custom_equation")?;
    let names = model.eq.parameters().to_vec();
    let text = input.params.str("values", "").to_string();
    let mut values: Vec<f64> = names
        .iter()
        .map(|n| {
            text.lines()
                .filter_map(|l| l.split_once('='))
                .find(|(k, _)| k.trim().eq_ignore_ascii_case(n))
                .and_then(|(_, v)| variance_expr::eval_constant(v).ok())
                .or_else(|| {
                    model
                        .lib
                        .and_then(|l| l.init.iter().find(|(p, _)| p.eq_ignore_ascii_case(n)))
                        .and_then(|(_, r)| {
                            crate::equations::eval_rule(
                                r,
                                &[
                                    -5.0, 5.0, 0.0, 0.0, 0.0, 1.0, 0.5, 0.5, 1.0, 10.0, 0.0, 0.0,
                                    1.0, 0.1, 0.0, 10.0,
                                ],
                            )
                        })
                })
                .unwrap_or(1.0)
        })
        .collect();
    let (a, b) = (input.params.f64("x_start", -5.0), input.params.f64("x_end", 5.0));
    let n = input.params.usize("segments", 200).clamp(2, 10000);
    let xs: Vec<f64> = (0..=n).map(|i| a + (b - a) * i as f64 / n as f64).collect();
    let fam_param = input.params.str("family_param", "").trim().to_string();
    let fam_values: Vec<f64> = input
        .params
        .str("family_values", "")
        .split([',', ';'])
        .filter_map(variance_core::table::parse_number)
        .collect();
    let mut cols: Vec<(String, Vec<f64>)> = Vec::new();
    let base = values.clone();
    let fam_index = names.iter().position(|nm| nm.eq_ignore_ascii_case(&fam_param));
    if !fam_param.is_empty() && !fam_values.is_empty() && fam_index.is_none() {
        return Err(input_err(format!(
            "'{fam_param}' is not a parameter of the equation ({})",
            names.join(", ")
        )));
    }
    let mut runs: Vec<(String, Vec<f64>)> = vec![(model.name.clone(), values.clone())];
    if let (Some(k), false) = (fam_index, fam_values.is_empty()) {
        runs = fam_values
            .iter()
            .map(|&v| {
                values[k] = v;
                (
                    format!("{} = {}", names[k], variance_core::format::format_general(v)),
                    values.clone(),
                )
            })
            .collect();
    }
    let deriv = input.params.str("derivative", "none");
    for (label, vals) in &runs {
        let ys: Vec<f64> = xs.iter().map(|&x| model.eq.eval(x, vals)).collect();
        let shown = match deriv {
            "d1" => variance_stats::smooth::derivative(&xs, &ys),
            "d2" => variance_stats::smooth::derivative(
                &xs,
                &variance_stats::smooth::derivative(&xs, &ys),
            ),
            "integral" => variance_stats::smooth::cumulative_integral(&xs, &ys, 0.0),
            _ => Vec::new(),
        };
        cols.push((label.clone(), ys));
        if !shown.is_empty() {
            cols.push((format!("{label} ({deriv})"), shown));
        }
    }
    let mut tab = ResultTab::new("Function", vec!["Value".into()]);
    tab.row("Equation", vec![txt(model.eq.source().to_string())]);
    for (i, (n, v)) in names.iter().zip(&base).enumerate() {
        if fam_index == Some(i) && !fam_values.is_empty() {
            let list: Vec<String> =
                fam_values.iter().map(|v| variance_core::format::format_general(*v)).collect();
            tab.row(n.clone(), vec![txt(format!("family: {}", list.join(", ")))]);
        } else {
            tab.row(n.clone(), vec![num(*v)]);
        }
    }
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable { name: "Function".into(), table: xy_table("X", &xs, &cols) }],
        ..Default::default()
    })
}
