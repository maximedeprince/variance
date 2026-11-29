//! Case generators for data-processing analyses that emit output tables: transform,
//! normalize, remove baseline, transform concentrations, smooth/differentiate/integrate,
//! prune rows, transpose, extract and rearrange, and select and transform.

use super::mv_num;
use crate::case::{MvVar, TableSpec};
use crate::generator::{Built, Draw, Factor, f_bool, f_num, f_str, loc_scale, params};
use crate::rng::{Rng, round_dec, round_sig};

/// Data shapes shared across data-processing table generators.
const PROC_SHAPES: &[&str] =
    &["normal", "ties", "missing", "replicates", "extreme", "signs", "unit", "summary", "tiny"];

/// Supported summary-subcolumn formats when `shape == "summary"`.
const SUMMARY_FORMATS: &[&str] = &[
    "mean_sd",
    "mean_sem",
    "mean_cv",
    "mean_sd_n",
    "mean_sem_n",
    "mean_cv_n",
    "mean_pm",
    "mean_ul",
];

/// Builds a summary-format (`mean_sd`, `mean_ul`, …) table for [`proc_table`].
fn proc_summary_table(
    rng: &mut Rng,
    kind: &str,
    rows: usize,
    k: usize,
    loc: f64,
    scale: f64,
    x: Vec<Option<f64>>,
) -> (TableSpec, String) {
    let format = *rng.pick(SUMMARY_FORMATS);
    let y: Vec<Vec<Vec<Option<f64>>>> = (0..k)
        .map(|j| {
            (0..rows)
                .map(|i| {
                    let m = round_sig(loc + scale * (0.3 * i as f64 + j as f64 + rng.normal()), 8);
                    let e1 = round_sig(scale * (0.2 + rng.uniform()), 6);
                    let e2 = round_sig(scale * (0.2 + rng.uniform()), 6);
                    let n = rng.range(2, 10) as f64;
                    let mut cells = match format {
                        "mean_sd" | "mean_sem" => vec![Some(m), Some(e1)],
                        "mean_cv" => {
                            vec![Some(m), Some(round_sig(100.0 * e1 / m.abs().max(1e-300), 6))]
                        }
                        "mean_sd_n" | "mean_sem_n" => vec![Some(m), Some(e1), Some(n)],
                        "mean_cv_n" => vec![
                            Some(m),
                            Some(round_sig(100.0 * e1 / m.abs().max(1e-300), 6)),
                            Some(n),
                        ],
                        "mean_pm" => vec![Some(m), Some(e1), Some(e2)],
                        _ => {
                            vec![Some(m), Some(round_sig(m + e1, 10)), Some(round_sig(m - e2, 10))]
                        }
                    };
                    if rng.chance(0.1) {
                        // A mean without its error, or an empty row.
                        let keep = usize::from(rng.chance(0.5));
                        for c in cells.iter_mut().skip(keep) {
                            *c = None;
                        }
                    }
                    cells
                })
                .collect()
        })
        .collect();
    let table = if kind == "column" { "column" } else { kind };
    (
        TableSpec::Summary {
            table: table.into(),
            format: format.into(),
            x: if kind == "xy" { x } else { Vec::new() },
            y,
            titles: Vec::new(),
        },
        format!("{kind}, {format}"),
    )
}

/// Table of a data processing case: XY, grouped or column table of replicates (`kind`), or,
/// for the shape `summary`, a table of means and errors in a random format. `unit` gives
/// proportions between 0 and 1 (some at or beyond the ends), `signs` zeros and negative
/// values, `extreme` values near 1e9 or of order 1e-8.
fn proc_table(rng: &mut Rng, shape: &str, kind: &str) -> (TableSpec, String) {
    let rows = if shape == "tiny" { rng.range(2, 3) } else { rng.range(4, 12) };
    let k = rng.range(1, 3);
    let reps = match (shape, kind) {
        (_, "column") => 1,
        ("replicates", _) => rng.range(2, 3),
        _ => rng.range(1, 2),
    };
    let (loc, scale) = match shape {
        "unit" => (0.5, 0.2),
        "signs" => (0.0, 3.0),
        "summary" | "replicates" | "tiny" => loc_scale(rng, "normal"),
        s => loc_scale(rng, s),
    };
    let mut x: Vec<Option<f64>> =
        (0..rows).map(|i| Some(round_sig(0.5 + i as f64 * (1.0 + rng.uniform()), 6))).collect();
    if shape == "missing" && rows > 2 {
        let i = rng.range(0, rows - 1);
        x[i] = None;
    }
    if shape == "summary" {
        return proc_summary_table(rng, kind, rows, k, loc, scale, x);
    }
    let value = |rng: &mut Rng, base: f64| -> Option<f64> {
        let v = match shape {
            "unit" => {
                let p = base + scale * rng.normal();
                if rng.chance(0.08) {
                    *rng.pick(&[0.0, 1.0, 1.2, -0.1])
                } else {
                    round_dec(p.clamp(0.01, 0.99), 3)
                }
            }
            "ties" | "signs" => round_dec(base + scale * rng.normal(), 0),
            _ => round_sig(base + scale * rng.normal(), 10),
        };
        if shape == "missing" && rng.chance(0.12) { None } else { Some(v) }
    };
    let titles: Vec<String> = Vec::new();
    let label = format!("{kind}{}", if reps > 1 { ", replicates" } else { "" });
    match kind {
        "column" => {
            let cols: Vec<Vec<Option<f64>>> = (0..k)
                .map(|j| {
                    (0..rows).map(|i| value(rng, loc + 0.3 * scale * (i + j) as f64)).collect()
                })
                .collect();
            (TableSpec::Column { columns: cols, titles }, label)
        }
        "grouped" => {
            let cells: Vec<Vec<Vec<Option<f64>>>> = (0..rows)
                .map(|i| {
                    (0..k)
                        .map(|j| {
                            (0..reps)
                                .map(|_| value(rng, loc + 0.3 * scale * (i + j) as f64))
                                .collect()
                        })
                        .collect()
                })
                .collect();
            (TableSpec::Grouped { rows: Vec::new(), cells, titles }, label)
        }
        _ => {
            let y: Vec<Vec<Vec<Option<f64>>>> = (0..k)
                .map(|j| {
                    (0..rows)
                        .map(|i| {
                            (0..reps)
                                .map(|_| value(rng, loc + 0.3 * scale * (i + j) as f64))
                                .collect()
                        })
                        .collect()
                })
                .collect();
            (TableSpec::Xy { x, y, titles }, label)
        }
    }
}

// ------------------------------------------------------------------ transform

/// Factors for transform cases.
pub(super) fn tr_factors() -> Vec<Factor> {
    vec![
        f_str("shape", PROC_SHAPES),
        f_str("table", &["xy", "xy", "grouped", "column"]),
        f_str(
            "y_function",
            &[
                "none",
                "y_k",
                "y_plus_k",
                "y_minus_k",
                "y_div_k",
                "y2",
                "y_pow_k",
                "log",
                "neglog",
                "ln",
                "log2",
                "exp10",
                "exp",
                "exp2",
                "inv",
                "sqrt",
                "logit",
                "probit",
                "rank",
                "zscore",
                "sin",
                "cos",
                "tan",
                "asin",
                "abs",
                "k_minus_y",
                "k_div_y",
                "round_k",
                "y_div_x",
                "y_minus_x",
                "y_plus_x",
                "y_times_x",
                "x_minus_y",
                "user",
            ],
        ),
        f_str(
            "x_function",
            &["none", "none", "none", "log", "ln", "inv", "sqrt", "x_k", "x_plus_k", "user"],
        ),
        f_str(
            "pharma",
            &[
                "none",
                "none",
                "none",
                "none",
                "none",
                "eadie_hofstee",
                "hanes_woolf",
                "lineweaver_burk",
                "log_log",
                "scatchard",
                "hill",
            ],
        ),
        f_str("each_replicate", &["yes", "yes", "no"]),
        f_str("interchange", &["no", "no", "no", "yes"]),
        f_num("k", &[2.0, 0.5, -1.0, 3.0]),
    ]
}

/// User-defined Y functions: Variance's syntax paired with the equivalent R expression.
const Y_EXPRS: &[(&str, &str)] = &[
    ("Y = 2*Y + X - K", "2*Y + X - K"),
    ("Y = sqrt(abs(Y))*K + X^2", "sqrt(abs(Y))*K + X^2"),
    ("Y = ln(abs(Y) + 1)/K", "log(abs(Y) + 1)/K"),
];

/// User-defined X functions: Variance's syntax paired with the equivalent R expression.
const X_EXPRS: &[(&str, &str)] = &[("X = X/2 + K", "X/2 + K"), ("X = log10(X)*K", "log10(X)*K")];

/// Builds a transform case.
pub(super) fn tr_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (table, label) = proc_table(rng, shape, d.s("table"));
    let k = d.f("k");
    let yf = d.s("y_function");
    let ye = *rng.pick(Y_EXPRS);
    let xe = *rng.pick(X_EXPRS);
    let mut ps = params(vec![
        ("y_function", yf.into()),
        ("k", (if yf == "round_k" { k.abs().round() } else { k }).into()),
        ("y_expr", ye.0.into()),
        ("x_function", d.s("x_function").into()),
        ("x_expr", xe.0.into()),
        ("pharma", d.s("pharma").into()),
        ("ymax", 100.0.into()),
        ("interchange", (d.s("interchange") == "yes").into()),
        ("each_replicate", (d.s("each_replicate") == "yes").into()),
        ("seed", 1.0.into()),
    ]);
    // The user-defined functions written for R (reference only).
    ps.insert("__y_expr_r".into(), ye.1.into());
    ps.insert("__x_expr_r".into(), xe.1.into());
    let pharma = d.s("pharma");
    Built {
        table,
        params: ps,
        variant: format!(
            "{label}, {}",
            if pharma == "none" {
                format!("Y {yf}, X {}", d.s("x_function"))
            } else {
                pharma.to_string()
            }
        ),
    }
}

// ------------------------------------------------------------------ normalize, baseline, conc

/// Factors for normalization cases.
pub(super) fn norm_proc_factors() -> Vec<Factor> {
    vec![
        f_str("shape", PROC_SHAPES),
        f_str("table", &["xy", "xy", "grouped", "column"]),
        f_str("zero", &["smallest", "first", "value"]),
        f_str("hundred", &["largest", "last", "value", "sum", "mean"]),
        f_bool("as_fraction"),
    ]
}

/// Builds a normalization case.
pub(super) fn norm_proc_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (table, label) = proc_table(rng, shape, d.s("table"));
    let (loc, scale) = (50.0, 10.0);
    Built {
        table,
        params: params(vec![
            ("zero", d.s("zero").into()),
            ("zero_value", round_dec(loc - 2.0 * scale * rng.uniform(), 2).into()),
            ("hundred", d.s("hundred").into()),
            ("hundred_value", round_dec(loc + 3.0 * scale * rng.uniform(), 2).into()),
            ("as_fraction", d.b("as_fraction").into()),
        ]),
        variant: format!("{label}, 0% {}, 100% {}", d.s("zero"), d.s("hundred")),
    }
}

/// Factors for baseline-removal cases.
pub(super) fn base_factors() -> Vec<Factor> {
    vec![
        f_str("shape", PROC_SHAPES),
        f_str("table", &["xy", "xy", "grouped", "column"]),
        f_str(
            "baseline",
            &["column", "column", "first_row", "last_row", "first_rows", "last_rows"],
        ),
        f_str("calc", &["difference", "ratio", "percent", "percent_diff", "sum", "product"]),
        f_num("n_rows", &[1.0, 2.0, 3.0]),
        f_num("column", &[0.0, 0.0, 1.0]),
    ]
}

/// Builds a baseline-removal case.
pub(super) fn base_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (table, label) = proc_table(rng, shape, d.s("table"));
    Built {
        table,
        params: params(vec![
            ("baseline", d.s("baseline").into()),
            ("column", d.f("column").into()),
            ("n_rows", d.f("n_rows").into()),
            ("calc", d.s("calc").into()),
        ]),
        variant: format!("{label}, {} ({})", d.s("calc"), d.s("baseline")),
    }
}

/// Factors for concentration-transformation cases.
pub(super) fn conc_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "missing", "zeros", "extreme", "negative", "replicates"]),
        f_str("replace_zero", &["", "0.001", "1e-9"]),
        f_str("operation", &["none", "multiply", "divide"]),
        f_num("k", &[1000.0, 0.001, 2.0]),
        f_str("log", &["log10", "log10", "ln", "log2", "none"]),
    ]
}

/// Builds a concentration-transformation case.
pub(super) fn conc_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let rows = rng.range(4, 12);
    let reps = if shape == "replicates" { 2 } else { 1 };
    let mut x: Vec<Option<f64>> = (0..rows)
        .map(|i| {
            let v = match shape {
                "extreme" => round_sig(1e-9 * 3f64.powi(i as i32), 6),
                _ => round_sig(0.1 * 3f64.powi(i as i32), 6),
            };
            Some(v)
        })
        .collect();
    if matches!(shape, "zeros" | "normal") || rng.chance(0.3) {
        x[0] = Some(0.0);
    }
    if shape == "negative" {
        x[1] = Some(-1.5);
    }
    if shape == "missing" {
        let i = rng.range(0, rows - 1);
        x[i] = None;
    }
    let y: Vec<Vec<Vec<Option<f64>>>> = vec![
        (0..rows)
            .map(|i| {
                (0..reps).map(|_| Some(round_sig(10.0 + i as f64 + rng.normal(), 6))).collect()
            })
            .collect(),
    ];
    Built {
        table: TableSpec::Xy { x, y, titles: Vec::new() },
        params: params(vec![
            ("replace_zero", d.s("replace_zero").into()),
            ("operation", d.s("operation").into()),
            ("k", d.f("k").into()),
            ("log", d.s("log").into()),
        ]),
        variant: format!("{} then {}", d.s("operation"), d.s("log")),
    }
}

// ------------------------------------------------------------------ smoothing, derivative, integral

/// Factors for smoothing, differentiation, and integration cases.
pub(super) fn smooth_factors() -> Vec<Factor> {
    vec![
        f_str(
            "shape",
            &[
                "normal",
                "unequal",
                "unsorted",
                "duplicates",
                "missing",
                "replicates",
                "extreme",
                "tiny",
                "constant",
            ],
        ),
        f_str("operation", &["smooth", "d1", "d2", "integral"]),
        f_num("neighbors", &[0.0, 1.0, 2.0, 2.0, 3.0, 5.0]),
        f_str("order", &["0", "2", "2", "4", "6"]),
        f_bool("smooth_first"),
        f_num("y0", &[0.0, 10.0, -5.0]),
    ]
}

/// XY curves: a noisy peak or decay, equally or unequally spaced X (possibly unsorted, with
/// repeated values or near 1e9), replicates or missing values, Y near 1e9 or of order 1e-8.
pub(super) fn smooth_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let n = if shape == "tiny" { rng.range(1, 3) } else { rng.range(5, 25) };
    let reps = match shape {
        "replicates" => rng.range(2, 3),
        // Means of replicates near 1e9 too.
        "extreme" => rng.range(1, 2),
        _ => 1,
    };
    let k = rng.range(1, 2);
    let mut x: Vec<f64> = (0..n)
        .map(|i| match shape {
            "unequal" | "unsorted" => round_sig((i as f64 + 0.8 * rng.uniform()).powf(1.3), 6),
            _ => i as f64 * 0.5,
        })
        .collect();
    if shape == "duplicates" && n > 3 {
        let i = rng.range(1, n - 1);
        x[i] = x[i - 1];
    }
    let (x_off, y_off, y_scale) = match (shape, rng.range(0, 2)) {
        ("extreme", 0) => (0.0, 1e9, 1.0),
        ("extreme", 1) => (0.0, 0.0, 1e-8),
        ("extreme", _) => (1e9, 0.0, 1.0),
        _ => (0.0, 0.0, 1.0),
    };
    let mut xs: Vec<Option<f64>> = x.iter().map(|v| Some(round_sig(v + x_off, 15))).collect();
    if shape == "unsorted" {
        for i in (1..n).rev() {
            let j = rng.range(0, i);
            xs.swap(i, j);
        }
    }
    let mut y = Vec::new();
    for _ in 0..k {
        let (c, w, h) = (
            rng.uniform() * n as f64 * 0.5,
            0.5 + rng.uniform() * 2.0,
            10.0 + 20.0 * rng.uniform(),
        );
        let ds: Vec<Vec<Option<f64>>> = xs
            .iter()
            .map(|xv| {
                let xv = xv.unwrap_or(0.0) - x_off;
                (0..reps)
                    .map(|_| {
                        let base = if shape == "constant" {
                            5.0
                        } else {
                            h * (-(xv - c).powi(2) / (2.0 * w * w)).exp() + 2.0 * rng.normal()
                        };
                        let v = y_off + y_scale * base;
                        if shape == "missing" && rng.chance(0.15) {
                            None
                        } else if y_off != 0.0 {
                            Some(round_sig(v, 15))
                        } else {
                            Some(round_sig(v, 8))
                        }
                    })
                    .collect()
            })
            .collect();
        y.push(ds);
    }
    if shape == "missing" && n > 2 {
        let i = rng.range(0, n - 1);
        xs[i] = None;
    }
    let op = d.s("operation");
    Built {
        table: TableSpec::Xy { x: xs, y, titles: Vec::new() },
        params: params(vec![
            ("operation", op.into()),
            ("neighbors", d.f("neighbors").into()),
            ("order", d.s("order").into()),
            ("smooth_first", d.b("smooth_first").into()),
            ("y0", d.f("y0").into()),
        ]),
        variant: format!(
            "{op}, {} neighbors, degree {}{}",
            d.f("neighbors"),
            d.s("order"),
            if d.b("smooth_first") && op != "smooth" { ", smoothed first" } else { "" }
        ),
    }
}

// ------------------------------------------------------------------ prune rows, transpose

/// Factors for row-pruning cases.
pub(super) fn prune_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "unsorted", "duplicates", "missing", "replicates", "extreme"]),
        f_str("mode", &["range", "average"]),
        f_str("bounds", &["both", "min", "max", "none"]),
        f_num("k", &[2.0, 3.0, 4.0]),
    ]
}

/// XY table with unsorted or repeated X, missing values, replicates, or values near 1e9.
pub(super) fn prune_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let n = rng.range(4, 20);
    let reps = if shape == "replicates" { rng.range(2, 3) } else { 1 };
    let k = rng.range(1, 3);
    let mut x: Vec<Option<f64>> = (0..n).map(|i| Some(round_dec(i as f64 * 1.5, 2))).collect();
    if shape == "unsorted" || shape == "duplicates" {
        for i in (1..n).rev() {
            let j = rng.range(0, i);
            x.swap(i, j);
        }
    }
    if shape == "duplicates" {
        let i = rng.range(1, n - 1);
        x[i] = x[i - 1];
    }
    if shape == "missing" {
        let i = rng.range(0, n - 1);
        x[i] = None;
    }
    let off = if shape == "extreme" { 1e9 } else { 0.0 };
    let y: Vec<Vec<Vec<Option<f64>>>> = (0..k)
        .map(|_| {
            (0..n)
                .map(|_| {
                    (0..reps)
                        .map(|_| {
                            let v = round_sig(off + 20.0 + 5.0 * rng.normal(), 15);
                            if shape == "missing" && rng.chance(0.15) { None } else { Some(v) }
                        })
                        .collect()
                })
                .collect()
        })
        .collect();
    let lo = format!("{}", round_dec(1.5 * n as f64 * 0.2, 2));
    let hi = format!("{}", round_dec(1.5 * n as f64 * 0.7, 2));
    let (x_min, x_max) = match d.s("bounds") {
        "both" => (lo, hi),
        "min" => (lo, String::new()),
        "max" => (String::new(), hi),
        _ => (String::new(), String::new()),
    };
    Built {
        table: TableSpec::Xy { x, y, titles: Vec::new() },
        params: params(vec![
            ("mode", d.s("mode").into()),
            ("x_min", x_min.into()),
            ("x_max", x_max.into()),
            ("k", d.f("k").into()),
        ]),
        variant: if d.s("mode") == "average" {
            format!("average every {}", d.f("k"))
        } else {
            format!("range ({})", d.s("bounds"))
        },
    }
}

/// Factors for transpose cases.
pub(super) fn transpose_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "missing", "replicates", "summary", "extreme", "tiny"]),
        f_str("table", &["xy", "grouped", "column"]),
    ]
}

/// Builds a transpose case.
pub(super) fn transpose_build(rng: &mut Rng, d: &Draw) -> Built {
    let (table, label) = proc_table(rng, &d.shape, d.s("table"));
    Built { table, params: params(vec![]), variant: label }
}

// ------------------------------------------------------------------ extract, select and transform

/// Multiple-variables table: Age, Weight, Dose, Treated (0/1), Body mass (a title with a space),
/// Score (with missing values) and a categorical Group (levels A, B, C, D; D never present;
/// some labels missing).
fn mv_proc_table(rng: &mut Rng, n: usize, ties: bool) -> Vec<MvVar> {
    let cont = |rng: &mut Rng, m: f64, s: f64| {
        let v = m + s * rng.normal();
        if ties { v.round() } else { round_sig(v, 6) }
    };
    let age: Vec<f64> = (0..n).map(|_| cont(rng, 50.0, 10.0)).collect();
    let weight: Vec<f64> = (0..n).map(|_| cont(rng, 70.0, 12.0)).collect();
    let dose: Vec<f64> = (0..n).map(|_| round_dec(5.0 * rng.uniform(), 1)).collect();
    let treated: Vec<f64> = (0..n).map(|_| f64::from(u8::from(rng.chance(0.5)))).collect();
    let bm: Vec<f64> = (0..n).map(|_| cont(rng, 24.0, 3.0)).collect();
    let score: Vec<Option<f64>> =
        (0..n).map(|_| if rng.chance(0.15) { None } else { Some(cont(rng, 10.0, 4.0)) }).collect();
    let levels: Vec<String> = ["A", "B", "C", "D"].iter().map(ToString::to_string).collect();
    let group = MvVar {
        name: "Group".into(),
        values: Vec::new(),
        labels: (0..n)
            .map(|_| if rng.chance(0.08) { None } else { Some(levels[rng.range(0, 2)].clone()) })
            .collect(),
        levels,
    };
    vec![
        mv_num("Age", age),
        mv_num("Weight", weight),
        mv_num("Dose", dose),
        mv_num("Treated", treated),
        mv_num("Body mass", bm),
        MvVar { name: "Score".into(), values: score, labels: Vec::new(), levels: Vec::new() },
        group,
    ]
}

/// Factors for extract-and-rearrange cases.
pub(super) fn extract_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "ties", "tiny"]),
        f_str("target", &["column", "column", "xy"]),
        f_num("response", &[1.0, 5.0, 0.0]),
        f_num("x", &[0.0, 4.0, 5.0]),
    ]
}

/// Builds an extract-and-rearrange case.
pub(super) fn extract_build(rng: &mut Rng, d: &Draw) -> Built {
    let n = if d.shape == "tiny" { rng.range(2, 4) } else { rng.range(8, 40) };
    let vars = mv_proc_table(rng, n, d.shape == "ties");
    let xy = d.s("target") == "xy";
    let response = d.f("response");
    let group = if xy { if d.f("x") == response { 1.0 } else { d.f("x") } } else { 6.0 };
    Built {
        table: TableSpec::Mv { vars },
        params: params(vec![
            ("target", d.s("target").into()),
            ("response", response.into()),
            ("group", group.into()),
        ]),
        variant: format!("{} table", d.s("target")),
    }
}

/// Filter expressions: Variance's expression language paired with R syntax.
const MV_FILTERS: &[(&str, &str)] = &[
    ("", ""),
    ("Age > 45", "Age > 45"),
    ("Age > 40 AND Weight < 80", "Age > 40 & Weight < 80"),
    ("Dose >= 2 OR Treated == 1", "Dose >= 2 | Treated == 1"),
    ("Body_mass < 25", "Body_mass < 25"),
    ("Age > 200", "Age > 200"),
];

/// Derived-variable definitions: Variance's expression language paired with R syntax.
const MV_NEW: &[(&str, &str)] = &[
    ("", ""),
    ("BMI = Weight / (Body_mass + 1)", "BMI = Weight / (Body_mass + 1)"),
    ("Z = (Age - 40) / 10\nRatio = Weight / Age", "Z = (Age - 40) / 10\nRatio = Weight / Age"),
    ("Root = sqrt(Dose - 3)", "Root = sqrt(Dose - 3)"),
    ("Mix = Score * 2 + ln(Weight)", "Mix = Score * 2 + log(Weight)"),
];

/// Factors for select-and-transform cases.
pub(super) fn select_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "ties", "tiny"]),
        f_num("filter", &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0]),
        f_num("new_vars", &[0.0, 1.0, 2.0, 3.0, 4.0]),
        f_str("variables", &["all", "all", "some"]),
    ]
}

/// Builds a select-and-transform case.
pub(super) fn select_build(rng: &mut Rng, d: &Draw) -> Built {
    let n = if d.shape == "tiny" { rng.range(2, 4) } else { rng.range(8, 40) };
    let vars = mv_proc_table(rng, n, d.shape == "ties");
    let f = MV_FILTERS[d.f("filter") as usize];
    let nv = MV_NEW[d.f("new_vars") as usize];
    let keep: Vec<serde_json::Value> = if d.s("variables") == "some" {
        vec![0.0.into(), 6.0.into(), 2.0.into()]
    } else {
        Vec::new()
    };
    let mut ps = params(vec![
        ("filter", f.0.into()),
        ("new_vars", nv.0.into()),
        ("variables", serde_json::Value::Array(keep)),
    ]);
    ps.insert("__filter_r".into(), f.1.into());
    ps.insert("__new_vars_r".into(), nv.1.into());
    Built {
        table: TableSpec::Mv { vars },
        params: ps,
        variant: format!(
            "filter {}, {} new, {} variables",
            if f.0.is_empty() { "none" } else { f.0 },
            nv.0.lines().filter(|l| !l.is_empty()).count(),
            d.s("variables")
        ),
    }
}
