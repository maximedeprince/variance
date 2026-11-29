//! Simulation of XY data, column data and 2×2 contingency tables.

use crate::build::{column_table, int, num, txt};
use crate::nonlin::resolve_model;
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisDef, AnalysisInput, AnalysisResult, Family, GraphHint, input_err};
use variance_core::graph::GraphKind;
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_core::table::{DataTable, GridCol, TableKind, YFormat};
use variance_stats::random::Rng;

/// The definitions of the analyses of this module, for the [`registry`](crate::registry).
pub(crate) fn defs() -> Vec<AnalysisDef> {
    vec![
        AnalysisDef {
            id: "sim_xy",
            name: "Random XY Data",
            family: Family::Simulation,
            tables: &[],
            description: "Generate Y from an equation plus random error.",
            params: xy_params,
            run: run_xy,
            graph: GraphHint::Output(0, GraphKind::XyPoints),
        },
        AnalysisDef {
            id: "sim_column",
            name: "Random Groups",
            family: Family::Simulation,
            tables: &[],
            description: "Generate groups of values with chosen means and error distribution.",
            params: column_params,
            run: run_column,
            graph: GraphHint::Output(0, GraphKind::ColumnScatter),
        },
        AnalysisDef {
            id: "sim_contingency",
            name: "Random 2×2 Table",
            family: Family::Simulation,
            tables: &[],
            description: "Simulate a prospective, case-control or cross-sectional study.",
            params: contingency_params,
            run: run_contingency,
            graph: GraphHint::None,
        },
    ]
}

/// The distributions of the random error, by key.
const ERRORS: &[(&str, &str)] = &[
    ("gaussian", "Gaussian (absolute SD)"),
    ("relative", "Gaussian (relative, % of Y)"),
    ("double", "Double Gaussian (5% of points with 10× SD)"),
    ("poisson", "Poisson"),
    ("t", "t distribution"),
    ("cauchy", "Lorentzian (Cauchy)"),
    ("none", "No random error"),
];

/// The options of the random error, in the dialog tab `tab`.
fn error_params(tab: &'static str) -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "error",
            "Random error",
            tab,
            ParamKind::Choice { default: "gaussian", options: ERRORS },
        ),
        ParamSpec::new(
            "sd",
            "SD (or % for relative error, scale for Cauchy)",
            tab,
            ParamKind::Number { default: 1.0, min: 0.0, max: 1e300 },
        ),
        ParamSpec::new(
            "df",
            "Degrees of freedom (t distribution)",
            tab,
            ParamKind::Number { default: 3.0, min: 1.0, max: 1e6 },
        ),
        ParamSpec::new(
            "outliers",
            "Fraction of outliers (%)",
            tab,
            ParamKind::Number { default: 0.0, min: 0.0, max: 100.0 },
        ),
        ParamSpec {
            help: "0 = new random values each time 'Simulate again' is used.",
            ..ParamSpec::new(
                "seed",
                "Random seed",
                tab,
                ParamKind::Integer { default: 0, min: 0, max: i64::MAX },
            )
        },
    ]
}

/// The random generator of the simulation: from the seed entered, or the automatic seed of the
/// sheet.
fn rng_of(input: &AnalysisInput<'_>) -> Rng {
    let seed = match input.params.usize("seed", 0) {
        0 => input.params.f64("auto_seed", 987_654_321.0) as u64,
        s => s as u64,
    };
    Rng::new(seed)
}

/// The value `y` with a random error of the distribution chosen, and sometimes an outlier.
fn add_error(input: &AnalysisInput<'_>, rng: &mut Rng, y: f64) -> f64 {
    let sd = input.params.f64("sd", 1.0);
    let error = input.params.str("error", "gaussian");
    let mut v = match error {
        "relative" => y + y * sd / 100.0 * rng.normal(),
        "double" => y + sd * rng.normal() * if rng.uniform() < 0.05 { 10.0 } else { 1.0 },
        "poisson" => rng.poisson(y.max(0.0)),
        "t" => y + sd * rng.student_t(input.params.f64("df", 3.0)),
        "cauchy" => y + sd * rng.cauchy(),
        "none" => y,
        _ => y + sd * rng.normal(),
    };
    if rng.uniform() * 100.0 < input.params.f64("outliers", 0.0) {
        // Ten times the SD of the error at this point (at least 10 % of |Y|).
        let point_sd = match error {
            "relative" => (y * sd / 100.0).abs(),
            "poisson" => y.max(0.0).sqrt(),
            "none" => 0.0,
            _ => sd,
        };
        v += 10.0 * point_sd.max(y.abs() * 0.1) * if rng.uniform() < 0.5 { -1.0 } else { 1.0 };
    }
    v
}

/// The options of the analysis *Random XY Data*.
fn xy_params() -> Vec<ParamSpec> {
    let mut v = vec![
        ParamSpec::new(
            "x_source",
            "X values",
            "X values",
            ParamKind::Choice {
                default: "generate",
                options: &[
                    ("generate", "Generate a series"),
                    ("table", "Use the X values of the input table"),
                ],
            },
        ),
        ParamSpec::new(
            "x_start",
            "Starting X",
            "X values",
            ParamKind::Number { default: 0.0, min: -1e300, max: 1e300 },
        ),
        ParamSpec::new(
            "x_step",
            "Increment",
            "X values",
            ParamKind::Number { default: 1.0, min: -1e300, max: 1e300 },
        ),
        ParamSpec::new(
            "x_count",
            "Number of X values",
            "X values",
            ParamKind::Integer { default: 10, min: 1, max: 100_000 },
        ),
        ParamSpec::new(
            "equation",
            "Equation",
            "Y values",
            ParamKind::Equation("Exponential decay, one phase"),
        ),
        ParamSpec::new("custom_equation", "Custom equation", "Y values", ParamKind::MultiText("")),
        ParamSpec {
            help: "One per line: 'Y0 = 100'.",
            ..ParamSpec::new(
                "values",
                "Parameter values",
                "Y values",
                ParamKind::MultiText("Y0 = 100\nPlateau = 10\nK = 0.3"),
            )
        },
        ParamSpec::new(
            "datasets",
            "Number of data sets",
            "Y values",
            ParamKind::Integer { default: 1, min: 1, max: 100 },
        ),
        ParamSpec::new(
            "replicates",
            "Replicates per X",
            "Y values",
            ParamKind::Integer { default: 1, min: 1, max: 100 },
        ),
    ];
    v.extend(error_params("Random error"));
    v
}

/// Runs the analysis *Random XY Data*.
fn run_xy(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let model = resolve_model(input, "equation", "custom_equation")?;
    let names = model.eq.parameters().to_vec();
    let text = input.params.str("values", "").to_string();
    let mut warnings = Vec::new();
    for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
        if !names.iter().any(|n| n.eq_ignore_ascii_case(k.trim())) {
            return Err(input_err(format!(
                "'{}' is not a parameter of the equation ({})",
                k.trim(),
                names.join(", ")
            )));
        }
        if variance_expr::eval_constant(v).is_err() {
            return Err(input_err(format!("{}: '{}' is not a number", k.trim(), v.trim())));
        }
    }
    let missing: Vec<&str> = names
        .iter()
        .filter(|n| {
            !text
                .lines()
                .filter_map(|l| l.split_once('='))
                .any(|(k, _)| k.trim().eq_ignore_ascii_case(n))
        })
        .map(String::as_str)
        .collect();
    if !missing.is_empty() {
        warnings.push(format!("Parameters not given, set to 1: {}", missing.join(", ")));
    }
    let values: Vec<f64> = names
        .iter()
        .map(|n| {
            text.lines()
                .filter_map(|l| l.split_once('='))
                .find(|(k, _)| k.trim().eq_ignore_ascii_case(n))
                .and_then(|(_, v)| variance_expr::eval_constant(v).ok())
                .unwrap_or(1.0)
        })
        .collect();
    if input.params.str("x_source", "generate") == "table" && !input.table.kind.has_x() {
        warnings.push(
            "The input table has no X values: they are generated from \"First X\", the step and \
             the number of X values"
                .into(),
        );
    }
    let xs: Vec<f64> =
        if input.params.str("x_source", "generate") == "table" && input.table.kind.has_x() {
            (0..input.table.n_rows).filter_map(|r| input.table.x_value(r)).collect()
        } else {
            let (a, s, n) = (
                input.params.f64("x_start", 0.0),
                input.params.f64("x_step", 1.0),
                input.params.usize("x_count", 10).max(1),
            );
            (0..n).map(|i| a + s * i as f64).collect()
        };
    if xs.is_empty() {
        return Err(input_err("no X values"));
    }
    let n_sets = input.params.usize("datasets", 1).max(1);
    let reps = input.params.usize("replicates", 1).max(1);
    let mut rng = rng_of(input);
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, reps, 0, xs.len());
    for (r, x) in xs.iter().enumerate() {
        t.set_number(GridCol::X, r, *x);
    }
    for d in 0..n_sets {
        t.push_dataset(&format!("Simulated {}", variance_core::table::letter(d)));
        for (r, &x) in xs.iter().enumerate() {
            let y = model.eq.eval(x, &values);
            for s in 0..reps {
                let v = add_error(input, &mut rng, y);
                if v.is_finite() {
                    t.set_number(GridCol::Y(d, s), r, v);
                }
            }
        }
    }
    let mut tab = ResultTab::new("Simulation", vec!["Value".into()]);
    tab.row("Equation", vec![txt(model.name.clone())])
        .row("X values", vec![int(xs.len())])
        .row("Data sets", vec![int(n_sets)])
        .row("Replicates", vec![int(reps)]);
    for (n, v) in names.iter().zip(&values) {
        tab.row(n.clone(), vec![num(*v)]);
    }
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable { name: "Simulated data".into(), table: t }],
        warnings,
        ..Default::default()
    })
}

/// The options of the analysis *Random Groups*.
fn column_params() -> Vec<ParamSpec> {
    let mut v = vec![
        ParamSpec::new(
            "datasets",
            "Number of data sets",
            "Data",
            ParamKind::Integer { default: 3, min: 1, max: 100 },
        ),
        ParamSpec::new(
            "n",
            "Values per data set",
            "Data",
            ParamKind::Integer { default: 10, min: 1, max: 100_000 },
        ),
        ParamSpec {
            help: "Comma-separated means, one per data set (recycled).",
            ..ParamSpec::new("means", "Means", "Data", ParamKind::Text("10, 12, 15"))
        },
    ];
    v.extend(error_params("Random error"));
    v
}

/// Runs the analysis *Random Groups*.
fn run_column(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let k = input.params.usize("datasets", 3).max(1);
    let n = input.params.usize("n", 10).max(1);
    // Means separated by commas or spaces; with decimal commas, by semicolons or spaces.
    let text = input.params.str("means", "10");
    let means: Vec<f64> = if text.contains(';') {
        text.split([';', ' ', '\t'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .filter_map(|s| variance_core::table::parse_number(&s.replace(',', ".")))
            .collect()
    } else {
        text.split([',', ' ', '\t'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .filter_map(variance_core::table::parse_number)
            .collect()
    };
    let means = if means.is_empty() { vec![10.0] } else { means };
    let mut rng = rng_of(input);
    let cols: Vec<(String, Vec<f64>)> = (0..k)
        .map(|d| {
            (
                format!("Group {}", variance_core::table::letter(d)),
                (0..n).map(|_| add_error(input, &mut rng, means[d % means.len()])).collect(),
            )
        })
        .collect();
    let mut tab = ResultTab::new("Simulation", vec!["Value".into()]);
    tab.row("Data sets", vec![int(k)]).row("Values per data set", vec![int(n)]);
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable { name: "Simulated data".into(), table: column_table(&cols) }],
        ..Default::default()
    })
}

/// The options of the analysis *Random 2×2 Table*.
fn contingency_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "design",
            "Design",
            "Design",
            ParamKind::Choice {
                default: "prospective",
                options: &[
                    ("prospective", "Prospective / experimental (fixed row totals)"),
                    ("case_control", "Case-control (fixed column totals)"),
                    ("cross_sectional", "Cross-sectional (fixed grand total)"),
                ],
            },
        ),
        ParamSpec::new(
            "n1",
            "Subjects in row 1 (or column 1)",
            "Design",
            ParamKind::Integer { default: 100, min: 1, max: 10_000_000 },
        ),
        ParamSpec::new(
            "n2",
            "Subjects in row 2 (or column 2)",
            "Design",
            ParamKind::Integer { default: 100, min: 1, max: 10_000_000 },
        ),
        ParamSpec::new(
            "p1",
            "Probability of outcome in row 1 (or exposure in column 1)",
            "Design",
            ParamKind::Number { default: 0.3, min: 0.0, max: 1.0 },
        ),
        ParamSpec::new(
            "p2",
            "Probability of outcome in row 2 (or exposure in column 2)",
            "Design",
            ParamKind::Number { default: 0.15, min: 0.0, max: 1.0 },
        ),
        ParamSpec::new(
            "p_row1",
            "Cross-sectional: probability of being in row 1",
            "Design",
            ParamKind::Number { default: 0.5, min: 0.0, max: 1.0 },
        ),
        ParamSpec::new(
            "seed",
            "Random seed",
            "Design",
            ParamKind::Integer { default: 0, min: 0, max: i64::MAX },
        ),
    ]
}

/// Runs the analysis *Random 2×2 Table*.
fn run_contingency(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let mut rng = rng_of(input);
    let (n1, n2) = (input.params.usize("n1", 100) as u64, input.params.usize("n2", 100) as u64);
    let (p1, p2) = (input.params.f64("p1", 0.3), input.params.f64("p2", 0.15));
    let (a, b, c, d) = match input.params.str("design", "prospective") {
        "case_control" => {
            let a = rng.binomial(n1, p1);
            let b = rng.binomial(n2, p2);
            (a, b, n1 as f64 - a, n2 as f64 - b)
        }
        "cross_sectional" => {
            let total = n1 + n2;
            let r1 = rng.binomial(total, input.params.f64("p_row1", 0.5));
            let a = rng.binomial(r1 as u64, p1);
            let c = rng.binomial(total - r1 as u64, p2);
            (a, r1 - a, c, total as f64 - r1 - c)
        }
        _ => {
            let a = rng.binomial(n1, p1);
            let c = rng.binomial(n2, p2);
            (a, n1 as f64 - a, c, n2 as f64 - c)
        }
    };
    let rows = vec!["Exposed / treated".to_string(), "Control".to_string()];
    let t = crate::build::grouped_table(
        &rows,
        &[("Outcome".into(), vec![a, c]), ("No outcome".into(), vec![b, d])],
        TableKind::Contingency,
    );
    let mut tab = ResultTab::new("Simulation", vec!["Value".into()]);
    let design = match input.params.str("design", "prospective") {
        "case_control" => "Case-control (fixed column totals)",
        "cross_sectional" => "Cross-sectional (fixed grand total)",
        _ => "Prospective / experimental (fixed row totals)",
    };
    tab.row("Design", vec![txt(design)]).row("Total subjects", vec![num(a + b + c + d)]);
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable { name: "Simulated contingency table".into(), table: t }],
        ..Default::default()
    })
}
