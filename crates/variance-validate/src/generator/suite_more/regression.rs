//! Case generators for regression analyses: simple and multiple logistic, Cox proportional
//! hazards, Deming, multiple linear / Poisson, nonlinear regression, and standard curve
//! interpolation.

use super::{mv_num, round_like};
use crate::case::{MvVar, TableSpec};
use crate::generator::{
    Built, Draw, Factor, SHAPES, f_bool, f_num, f_str, group_size, loc_scale, params, present,
    values,
};
use crate::rng::{Rng, round_dec, round_sig};

// ------------------------------------------------------------------ simple logistic regression

/// Factors for simple logistic regression cases.
pub(super) fn logit_factors() -> Vec<Factor> {
    vec![
        f_str("shape", SHAPES),
        f_num("slope", &[0.0, 0.5, 1.0, 2.0, 4.0]),
        f_num("intercept", &[0.0, 0.0, -1.5, -3.0]),
        f_bool("roc"),
        f_num("confidence", &[95.0, 90.0, 99.0]),
        f_num("datasets", &[1.0, 1.0, 2.0]),
    ]
}

/// Builds a simple logistic regression case.
pub(super) fn logit_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, shape);
    let n = match shape {
        "tiny" => rng.range(3, 6),
        "unbalanced" => rng.range(40, 150),
        _ => group_size(rng, shape).max(8) * 2,
    };
    let x: Vec<f64> = values(rng, shape, n, loc, scale);
    let k = d.f("datasets") as usize;
    let mut y = Vec::new();
    for di in 0..k {
        let (b0, b1) = (d.f("intercept"), d.f("slope") * if di == 1 { 0.5 } else { 1.0 });
        let ds: Vec<Vec<Option<f64>>> = x
            .iter()
            .map(|&xi| {
                let eta = b0 + b1 * (xi - loc) / scale.max(1e-300);
                let p = 1.0 / (1.0 + (-eta).exp());
                let v = if rng.uniform() < p { 1.0 } else { 0.0 };
                if shape == "missing" && rng.chance(0.12) { vec![None] } else { vec![Some(v)] }
            })
            .collect();
        y.push(ds);
    }
    Built {
        table: TableSpec::Xy { x: present(x), y, titles: Vec::new() },
        params: params(vec![("roc", d.b("roc").into()), ("confidence", d.f("confidence").into())]),
        variant: format!("slope {}", d.f("slope")),
    }
}

// ------------------------------------------------------------------ nonlinear regression

/// Factors for nonlinear regression cases.
pub(super) fn nl_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "heavy", "ties", "missing", "tiny", "replicates"]),
        f_str("equation", &["4pl", "decay", "mm", "growth", "poly2"]),
        f_str("replicates", &["each", "mean"]),
        f_str("ci_method", &["symmetric", "profile"]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
        f_num("datasets", &[1.0, 2.0, 2.0]),
        f_str("weighting", &["none", "none", "rel"]),
        f_str("constraint", &["none", "none", "fixed", "shared"]),
    ]
}

/// Library equation name and rounded X grid for a nonlinear regression case.
fn nl_equation_grid(eq: &str, n: usize) -> (&'static str, Vec<f64>) {
    let (name, x): (&str, Vec<f64>) = match eq {
        "4pl" => (
            "Agonist, log dose, variable slope (4PL)",
            (0..n).map(|i| -9.0 + 6.0 * i as f64 / (n - 1) as f64).collect(),
        ),
        "decay" => (
            "Exponential decay, one phase",
            (0..n).map(|i| 10.0 * i as f64 / (n - 1) as f64).collect(),
        ),
        "mm" => (
            "Michaelis-Menten",
            (0..n).map(|i| round_sig(0.2 * 250f64.powf(i as f64 / (n - 1) as f64), 6)).collect(),
        ),
        "growth" => {
            ("Exponential growth", (0..n).map(|i| 5.0 * i as f64 / (n - 1) as f64).collect())
        }
        _ => (
            "Polynomial, degree 2",
            (0..n).map(|i| -3.0 + 6.0 * i as f64 / (n - 1) as f64).collect(),
        ),
    };
    (name, x.iter().map(|v| round_sig(*v, 8)).collect())
}

/// Named true parameter values drawn for a curve-fitting data set.
type ParamList = Vec<(&'static str, f64)>;

/// Replicate Y cells (rows × replicates) of one XY data set.
type CurveSeries = Vec<Vec<Option<f64>>>;

/// Model response function evaluated at a parameter vector and X value.
type CurveFn = Box<dyn Fn(&[f64], f64) -> f64>;

/// Draws true parameters and noisy replicate Y values for one nonlinear regression data set.
fn nl_dataset(
    rng: &mut Rng,
    eq: &str,
    di: usize,
    x: &[f64],
    reps: usize,
    shape: &str,
) -> (ParamList, CurveSeries) {
    let jitter = |rng: &mut Rng, v: f64, s: f64| round_sig(v + s * rng.normal(), 4);
    let (pars, f): (ParamList, CurveFn) = match eq {
        "4pl" => (
            vec![
                ("Bottom", jitter(rng, 5.0, 2.0)),
                ("Top", jitter(rng, 100.0, 10.0)),
                ("LogEC50", jitter(rng, -6.0, 0.5) + 0.3 * di as f64),
                ("HillSlope", jitter(rng, 1.0, 0.25)),
            ],
            Box::new(|p, x| p[0] + (p[1] - p[0]) / (1.0 + 10f64.powf((p[2] - x) * p[3]))),
        ),
        "decay" => (
            vec![
                ("Y0", jitter(rng, 100.0, 10.0)),
                ("Plateau", jitter(rng, 10.0, 3.0)),
                ("K", jitter(rng, 0.5, 0.1).abs().max(0.1)),
            ],
            Box::new(|p, x| (p[0] - p[1]) * (-p[2] * x).exp() + p[1]),
        ),
        "mm" => (
            vec![("Vmax", jitter(rng, 100.0, 15.0)), ("Km", jitter(rng, 5.0, 1.5).abs().max(0.5))],
            Box::new(|p, x| p[0] * x / (p[1] + x)),
        ),
        "growth" => (
            vec![
                ("Y0", jitter(rng, 10.0, 2.0).abs().max(1.0)),
                ("K", jitter(rng, 0.5, 0.1).abs().max(0.1)),
            ],
            Box::new(|p, x| p[0] * (p[1] * x).exp()),
        ),
        _ => (
            vec![
                ("B0", jitter(rng, 5.0, 2.0)),
                ("B1", jitter(rng, 2.0, 1.0)),
                ("B2", jitter(rng, 1.0, 0.5)),
            ],
            Box::new(|p, x| p[0] + p[1] * x + p[2] * x * x),
        ),
    };
    let pv: Vec<f64> = pars.iter().map(|(_, v)| *v).collect();
    let scale = x.iter().map(|&xi| f(&pv, xi).abs()).fold(0.0, f64::max).max(1.0) * 0.04;
    let ds: Vec<Vec<Option<f64>>> = x
        .iter()
        .map(|&xi| {
            (0..reps)
                .map(|_| {
                    let e = if shape == "heavy" { rng.student_t(3.0) } else { rng.normal() };
                    let v = f(&pv, xi) + scale * e;
                    if shape == "missing" && rng.chance(0.1) {
                        None
                    } else if shape == "ties" {
                        Some(v.round())
                    } else {
                        Some(round_sig(v, 8))
                    }
                })
                .collect()
        })
        .collect();
    (pars, ds)
}

/// Builds a nonlinear regression case.
pub(super) fn nl_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let eq = d.s("equation");
    let n = if shape == "tiny" { rng.range(5, 7) } else { rng.range(8, 16) };
    let reps = if shape == "replicates" { rng.range(2, 3) } else { 1 };
    let k = d.f("datasets") as usize;
    let (name, x) = nl_equation_grid(eq, n);
    let mut start = serde_json::Map::new();
    let mut starts = Vec::new();
    let mut y = Vec::new();
    for di in 0..k {
        let (pars, ds) = nl_dataset(rng, eq, di, &x, reps, shape);
        if di == 0 {
            for (nm, v) in &pars {
                start.insert((*nm).into(), (*v).into());
            }
        }
        starts.push(serde_json::Value::Object(
            pars.iter().map(|(nm, v)| ((*nm).to_string(), (*v).into())).collect(),
        ));
        y.push(ds);
    }
    // Weights 1/Y² only for curves that stay away from 0 (the sigmoid's bottom and the
    // parabola can reach it) and data that are all positive: relative weights make no sense
    // for values that change sign, and the weighted sum of squares is infinite where the curve
    // passes through 0.
    let positive = y.iter().flatten().flatten().all(|v| v.is_none_or(|v| v > 0.0));
    let weighting =
        if matches!(eq, "decay" | "mm" | "growth") && positive { d.s("weighting") } else { "none" };
    let constraints = match (d.s("constraint"), eq) {
        ("fixed", "4pl") => "HillSlope = 1",
        ("fixed", "decay") => "Plateau = 10",
        ("fixed", "mm") => "Km = 5",
        ("fixed", "growth") => "Y0 = 10",
        ("fixed", _) => "B1 = 2",
        ("shared", "4pl") => "HillSlope shared",
        ("shared", "decay" | "growth") => "K shared",
        ("shared", "mm") => "Km shared",
        ("shared", _) => "B2 shared",
        _ => "",
    };
    let mut ps = params(vec![
        ("equation", name.into()),
        ("method", "ls".into()),
        ("weighting", weighting.into()),
        ("replicates", d.s("replicates").into()),
        ("outliers", "none".into()),
        ("constraints", constraints.into()),
        ("compare", "none".into()),
        ("compare_sets", "none".into()),
        ("ci_method", d.s("ci_method").into()),
        ("bands", "none".into()),
        ("confidence", d.f("confidence").into()),
        ("alpha", 0.05.into()),
    ]);
    // True parameters of the first data set and of each data set: starting values for the
    // reference only (an object and an array, which the analysis ignores).
    ps.insert("__start".into(), serde_json::Value::Object(start));
    ps.insert("__starts".into(), serde_json::Value::Array(starts));
    Built {
        table: TableSpec::Xy { x: present(x), y, titles: Vec::new() },
        params: ps,
        variant: format!(
            "{eq}, {} CI{}{}{}",
            d.s("ci_method"),
            if reps > 1 && d.s("replicates") == "mean" { ", means" } else { "" },
            if weighting == "rel" { ", 1/Y²" } else { "" },
            if constraints.is_empty() { String::new() } else { format!(", {constraints}") }
        ),
    }
}

// ------------------------------------------------------------------ multiple logistic regression

/// Factors for multiple logistic regression cases.
pub(super) fn mlogit_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "rare", "separation", "tiny", "extreme", "ties", "groups"]),
        f_num("effect", &[0.0, 0.5, 1.0, 2.0]),
        f_bool("categorical"),
        f_bool("interactions"),
        f_bool("text_outcome"),
        f_num("cutoff", &[0.5, 0.3]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
    ]
}

/// Builds a multiple logistic regression case.
pub(super) fn mlogit_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let n = match shape {
        "tiny" => rng.range(8, 14),
        "rare" => rng.range(80, 200),
        _ => rng.range(30, 120),
    };
    let effect = d.f("effect");
    // A variable near 1e9 multiplied by another in an interaction gives columns whose
    // condition number reaches 1e8 to 1e12 in the documented parametrization (raw products):
    // no double precision program gets their coefficients to 1e-6, the combination is left out.
    let offset = shape == "extreme" && rng.chance(0.5);
    let interactions = d.b("interactions") && !offset;
    let mut age: Vec<f64> = (0..n)
        .map(|_| {
            let v = rng.normal() * 10.0 + 50.0;
            if shape == "ties" { v.round() } else { round_sig(v, 6) }
        })
        .collect();
    let treated: Vec<f64> = (0..n).map(|_| f64::from(u8::from(rng.chance(0.5)))).collect();
    let group: Option<Vec<usize>> =
        d.b("categorical").then(|| (0..n).map(|_| rng.range(0, 2)).collect());
    let b0 = if shape == "rare" { -3.0 } else { 0.0 };
    let y: Vec<f64> = (0..n)
        .map(|i| {
            let mut eta = b0 + effect * (age[i] - 50.0) / 10.0 + 0.8 * effect * treated[i];
            if let Some(g) = &group {
                eta += 0.5 * effect * g[i] as f64;
            }
            if shape == "separation" {
                eta = if treated[i] > 0.5 { 30.0 } else { -30.0 };
            }
            f64::from(u8::from(rng.uniform() < 1.0 / (1.0 + (-eta).exp())))
        })
        .collect();
    if shape == "extreme" {
        age = age.iter().map(|v| if offset { round_sig(1e9 + v, 15) } else { v * 1e-8 }).collect();
    }
    let outcome = if d.b("text_outcome") {
        let levels: Vec<String> = vec!["No".into(), "Yes".into()];
        MvVar {
            name: "Outcome".into(),
            values: Vec::new(),
            labels: y.iter().map(|v| Some(levels[usize::from(*v > 0.5)].clone())).collect(),
            levels,
        }
    } else {
        mv_num("Outcome", y)
    };
    let mut vars = vec![outcome, mv_num("Age", age), mv_num("Treated", treated)];
    if shape == "groups" {
        // Groups alone: the probabilities are proportions, some of them equal to the cutoff.
        vars.remove(1);
    }
    if let Some(g) = group {
        let levels: Vec<String> = ["A", "B", "C"].iter().map(ToString::to_string).collect();
        vars.push(MvVar {
            name: "Group".into(),
            values: Vec::new(),
            labels: g.iter().map(|&i| Some(levels[i].clone())).collect(),
            levels,
        });
    }
    let predictors: Vec<serde_json::Value> = (1..vars.len()).map(|j| (j as f64).into()).collect();
    let mut variant = format!("effect {}", d.f("effect"));
    if d.b("categorical") {
        variant.push_str(" + group");
    }
    if interactions {
        variant.push_str(", interactions");
    }
    Built {
        table: TableSpec::Mv { vars },
        params: params(vec![
            ("y", 0.0.into()),
            ("predictors", serde_json::Value::Array(predictors)),
            ("interactions", interactions.into()),
            ("terms", "".into()),
            ("compare_without", "".into()),
            ("cutoff", d.f("cutoff").into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
        ]),
        variant,
    }
}

// ------------------------------------------------------------------ Cox regression

/// Factors for Cox proportional-hazards regression cases.
pub(super) fn cox_factors() -> Vec<Factor> {
    vec![
        f_str(
            "shape",
            &["exp", "ties", "heavy_censor", "no_censor", "tiny", "monotone", "extreme"],
        ),
        f_str("ties", &["efron", "breslow"]),
        f_num("covariates", &[1.0, 2.0, 3.0]),
        f_bool("categorical"),
        f_num("effect", &[0.0, 0.5, 1.0]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
    ]
}

/// Builds a Cox regression case.
pub(super) fn cox_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let n = if shape == "tiny" { rng.range(5, 10) } else { rng.range(20, 120) };
    let p = d.f("covariates") as usize;
    let effect = d.f("effect");
    // Covariates: a continuous one, a binary one, another continuous one.
    let mut xs: Vec<Vec<f64>> = (0..p)
        .map(|j| {
            (0..n)
                .map(|_| match j {
                    1 => f64::from(u8::from(rng.chance(0.5))),
                    _ => round_sig(rng.normal() * 10.0 + 50.0, 6),
                })
                .collect()
        })
        .collect();
    let cat: Option<Vec<usize>> =
        d.b("categorical").then(|| (0..n).map(|_| rng.range(0, 2)).collect());
    let eta: Vec<f64> = (0..n)
        .map(|i| {
            let mut e = effect * (xs[0][i] - 50.0) / 10.0;
            if p > 1 {
                e += 0.7 * effect * xs[1][i];
            }
            if let Some(c) = &cat {
                e += 0.4 * effect * c[i] as f64;
            }
            e
        })
        .collect();
    let censor_rate = match shape {
        "heavy_censor" => 2.5,
        "no_censor" => 0.0,
        _ => 0.4,
    };
    let mut time = Vec::with_capacity(n);
    let mut event = Vec::with_capacity(n);
    for e in &eta {
        let t = rng.exponential() / e.exp();
        let c = if censor_rate > 0.0 { rng.exponential() / censor_rate } else { f64::INFINITY };
        let (mut tt, ev) = if t <= c { (t, 1.0) } else { (c, 0.0) };
        tt = if shape == "ties" { (tt * 4.0).ceil() } else { round_sig(tt * 10.0, 6) };
        time.push(tt.max(1e-6));
        event.push(ev);
    }
    if shape == "monotone" && p > 1 {
        // The binary covariate is 1 exactly for the events: the likelihood keeps growing.
        xs[1] = event.clone();
    }
    if shape == "extreme" {
        let offset = rng.chance(0.5);
        xs[0] =
            xs[0].iter().map(|v| if offset { round_sig(1e9 + v, 15) } else { v * 1e-8 }).collect();
    }
    let mut vars = vec![mv_num("Time", time), mv_num("Event", event)];
    let names = ["Age", "Treated", "Dose"];
    for (j, x) in xs.into_iter().enumerate() {
        vars.push(mv_num(names[j], x));
    }
    if let Some(c) = cat {
        let levels: Vec<String> = ["A", "B", "C"].iter().map(ToString::to_string).collect();
        vars.push(MvVar {
            name: "Group".into(),
            values: Vec::new(),
            labels: c.iter().map(|&i| Some(levels[i].clone())).collect(),
            levels,
        });
    }
    let predictors: Vec<serde_json::Value> = (2..vars.len()).map(|j| (j as f64).into()).collect();
    Built {
        table: TableSpec::Mv { vars },
        params: params(vec![
            ("time", 0.0.into()),
            ("event", 1.0.into()),
            ("predictors", serde_json::Value::Array(predictors)),
            ("ties", d.s("ties").into()),
            ("terms", "".into()),
            ("compare_without", "".into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
        ]),
        variant: format!(
            "{} ties, {} covariates{}",
            d.s("ties"),
            p,
            if d.b("categorical") { " + group" } else { "" }
        ),
    }
}

// ------------------------------------------------------------------ Deming regression

/// Factors for Deming regression cases.
pub(super) fn dem_factors() -> Vec<Factor> {
    vec![
        f_str("shape", SHAPES),
        f_str("errors", &["equal", "known"]),
        f_num("ratio", &[0.25, 1.0, 4.0]),
        f_num("slope", &[1.0, 0.9, 1.2, -0.5, 0.0]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
        f_num("datasets", &[1.0, 1.0, 2.0]),
        f_num("reps", &[1.0, 1.0, 2.0]),
    ]
}

/// Builds a Deming regression case.
pub(super) fn dem_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, shape);
    let n = if shape == "tiny" { rng.range(3, 4) } else { group_size(rng, shape).max(3) };
    let reps = d.f("reps") as usize;
    let k = d.f("datasets") as usize;
    let truth = values(rng, shape, n, loc, scale * 3.0);
    let ratio = if d.s("errors") == "known" { d.f("ratio") } else { 1.0 };
    let ex = values(rng, shape, n, 0.0, scale * 0.3);
    let x: Vec<f64> = truth.iter().zip(&ex).map(|(t, e)| round_like(shape, t + e)).collect();
    let mut y = Vec::new();
    for di in 0..k {
        let slope = d.f("slope") * if di == 1 { 1.1 } else { 1.0 };
        let inter = round_sig(rng.normal() * scale, 3);
        let ds: Vec<Vec<Option<f64>>> = truth
            .iter()
            .map(|t| {
                let e = values(rng, shape, reps, 0.0, scale * 0.3 * ratio);
                let mut row: Vec<Option<f64>> = e
                    .iter()
                    .map(|ev| Some(round_like(shape, inter + slope * (t - loc) + loc + ev)))
                    .collect();
                if shape == "missing" {
                    for v in &mut row {
                        if rng.chance(0.12) {
                            *v = None;
                        }
                    }
                }
                row
            })
            .collect();
        y.push(ds);
    }
    let known = d.s("errors") == "known";
    let sd_x = round_sig(scale * 0.3, 4).max(1e-300);
    Built {
        table: TableSpec::Xy { x: present(x), y, titles: Vec::new() },
        params: params(vec![
            ("errors", d.s("errors").into()),
            ("sd_x", (if known { sd_x } else { 1.0 }).into()),
            ("sd_y", (if known { round_sig(sd_x * ratio, 4) } else { 1.0 }).into()),
            ("confidence", d.f("confidence").into()),
        ]),
        variant: if known {
            format!("known errors (SD ratio {ratio})")
        } else {
            "equal errors".into()
        },
    }
}

// ------------------------------------------------------------------ multiple linear regression

/// Factors for multiple linear and Poisson regression cases.
pub(super) fn mlin_factors() -> Vec<Factor> {
    vec![
        f_str(
            "shape",
            &["normal", "ties", "missing", "tiny", "extreme", "collinear", "heavy", "skewed"],
        ),
        f_num("predictors", &[1.0, 2.0, 3.0, 4.0]),
        f_bool("categorical"),
        f_bool("interactions"),
        f_str("intercept", &["yes", "yes", "no"]),
        f_str("method", &["ls", "ls", "poisson", "negbin"]),
        f_str("terms", &["none", "none", "power", "triple"]),
        f_bool("compare"),
        f_num("confidence", &[95.0, 90.0, 99.0]),
    ]
}

/// Term of a model: its factors (variable name, power), as Variance expands them.
type Term = Vec<(&'static str, u32)>;

/// Formats a model term using Variance's `*` and `^` syntax.
fn term_text(t: &Term) -> String {
    t.iter()
        .map(|(n, k)| if *k > 1 { format!("{n}^{k}") } else { (*n).to_string() })
        .collect::<Vec<_>>()
        .join("*")
}

/// Encodes a model term as a JSON array of `[name, power]` pairs for the R reference script.
fn term_json(t: &Term) -> serde_json::Value {
    serde_json::Value::Array(
        t.iter().map(|(n, k)| serde_json::json!([*n, f64::from(*k)])).collect(),
    )
}

/// Continuous predictor column names in [`mlin_build`].
const MLIN_NAMES: [&str; 4] = ["Age", "Weight", "Treated", "Dose"];

/// Packs the response, predictors, optional categorical group, and random missingness for
/// [`mlin_data`].
fn mlin_assemble_vars(
    rng: &mut Rng,
    shape: &str,
    y: Vec<f64>,
    xs: Vec<Vec<f64>>,
    group: Option<&[usize]>,
) -> Vec<MvVar> {
    let mut vars = vec![mv_num("Y", y)];
    for (j, x) in xs.into_iter().enumerate() {
        vars.push(mv_num(MLIN_NAMES[j], x));
    }
    if let Some(g) = group {
        let levels: Vec<String> = ["A", "B", "C"].iter().map(ToString::to_string).collect();
        vars.push(MvVar {
            name: "Group".into(),
            values: Vec::new(),
            labels: g.iter().map(|&i| Some(levels[i].clone())).collect(),
            levels,
        });
    }
    if shape == "missing" {
        for v in &mut vars {
            for x in &mut v.values {
                if rng.chance(0.06) {
                    *x = None;
                }
            }
            for l in &mut v.labels {
                if rng.chance(0.06) {
                    *l = None;
                }
            }
        }
    }
    vars
}

/// Generates the multivariate columns and extra variant tag for a multiple-linear / Poisson
/// regression case.
fn mlin_data(
    rng: &mut Rng,
    shape: &str,
    method: &str,
    k: usize,
    categorical: bool,
) -> (Vec<MvVar>, String) {
    let is_count = matches!(method, "poisson" | "negbin");
    let n_coef_max = 1 + k + usize::from(categorical) * 2 + 8;
    let n = match shape {
        "tiny" => rng.range(n_coef_max + 1, n_coef_max + 4),
        _ if method == "negbin" => rng.range(35, 90).max(n_coef_max + 4),
        _ => rng.range(15, 80).max(n_coef_max + 2),
    };
    let ties = shape == "ties" || shape == "collinear";
    let cont = |rng: &mut Rng, m: f64, s: f64| {
        let v = m + s * rng.normal();
        if ties { v.round() } else { round_sig(v, 6) }
    };
    let mut xs: Vec<Vec<f64>> = (0..k)
        .map(|j| {
            (0..n)
                .map(|_| match j {
                    0 => cont(rng, 50.0, 10.0),
                    1 => cont(rng, 70.0, 12.0),
                    2 => f64::from(u8::from(rng.chance(0.5))),
                    _ => {
                        let v = 10.0 * rng.uniform();
                        if ties { v.round() } else { round_dec(v, 2) }
                    }
                })
                .collect()
        })
        .collect();
    let mut variant_extra = String::new();
    if shape == "collinear" {
        if k >= 4 && rng.chance(0.6) {
            xs[3] = (0..n).map(|i| xs[0][i] + xs[1][i]).collect();
            variant_extra.push_str(", Dose = Age + Weight");
        } else {
            let last = k - 1;
            xs[last] = vec![3.0; n];
            variant_extra.push_str(", constant predictor");
        }
    }
    let group: Option<Vec<usize>> = categorical.then(|| (0..n).map(|_| rng.range(0, 2)).collect());
    let beta: Vec<f64> = (0..k).map(|_| *rng.pick(&[0.0, 0.3, 1.0, -2.0])).collect();
    let centers = [50.0, 70.0, 0.5, 5.0];
    let sigma = round_dec(1.0 + rng.uniform() * 5.0, 2);
    let theta_true = *rng.pick(&[0.8, 1.5, 2.5, 4.0]);
    let mut y: Vec<f64> = (0..n)
        .map(|i| {
            let mut eta: f64 = (0..k).map(|j| beta[j] * (xs[j][i] - centers[j])).sum();
            if let Some(g) = &group {
                eta += [0.0, 1.5, -1.0][g[i]];
            }
            if method == "negbin" {
                let mu = (1.5 + 0.02 * eta).clamp(-2.0, 4.0).exp();
                let lam = rng.gamma(theta_true) * mu / theta_true;
                rng.poisson(lam.min(1e5)) as f64
            } else if method == "poisson" {
                let mu = (1.2 + 0.02 * eta).clamp(-3.0, 4.0).exp();
                rng.poisson(mu) as f64
            } else {
                let e = if shape == "heavy" { rng.student_t(1.5) } else { rng.normal() };
                let v = 20.0 + eta + sigma * e;
                match shape {
                    "skewed" => round_sig((v / 10.0).exp(), 10),
                    "ties" | "collinear" => v.round(),
                    _ => round_sig(v, 10),
                }
            }
        })
        .collect();
    if shape == "extreme" {
        match rng.range(0, 2) {
            0 if !is_count => {
                y = y.iter().map(|v| round_sig(1e9 + v, 15)).collect();
                variant_extra.push_str(", Y near 1e9");
            }
            1 => {
                xs[0] = xs[0].iter().map(|v| v * 1e-8).collect();
                variant_extra.push_str(", Age × 1e-8");
            }
            _ => {
                xs[0] = xs[0].iter().map(|v| round_sig(1e9 + v, 15)).collect();
                variant_extra.push_str(", Age near 1e9");
            }
        }
    }
    let vars = mlin_assemble_vars(rng, shape, y, xs, group.as_deref());
    (vars, variant_extra)
}

/// Expands the model terms and custom terms text for [`mlin_build`].
fn mlin_terms(
    pred_names: &[&'static str],
    terms_kind: &str,
    interactions: bool,
) -> (Vec<Term>, String) {
    let mut terms: Vec<Term> = pred_names.iter().map(|n| vec![(*n, 1)]).collect();
    let mut text = String::new();
    match terms_kind {
        "power" => {
            terms.push(vec![("Age", 2)]);
            text = terms.iter().map(term_text).collect::<Vec<_>>().join(", ");
        }
        "triple" if pred_names.len() >= 3 => {
            let (a, b, c) = (pred_names[0], pred_names[1], pred_names[2]);
            terms.push(vec![(a, 1), (b, 1)]);
            terms.push(vec![(a, 1), (c, 1)]);
            terms.push(vec![(b, 1), (c, 1)]);
            terms.push(vec![(a, 1), (b, 1), (c, 1)]);
            text = terms.iter().map(term_text).collect::<Vec<_>>().join("\n");
        }
        "triple" if pred_names.len() == 2 => {
            terms.push(vec![(pred_names[0], 1), (pred_names[1], 1)]);
            text = terms.iter().map(term_text).collect::<Vec<_>>().join("; ");
        }
        _ => {
            if interactions {
                for a in 0..pred_names.len() {
                    for b in a + 1..pred_names.len() {
                        terms.push(vec![(pred_names[a], 1), (pred_names[b], 1)]);
                    }
                }
            }
        }
    }
    (terms, text)
}

/// Multiple-variables table: Y, then continuous predictors (Age, Weight, Treated 0/1, Dose)
/// and optionally a categorical Group (A, B, C). Least squares: Y linear in the predictors
/// with Gaussian (or heavy-tailed, or lognormal) errors; Poisson: counts with a log link.
/// "collinear" makes Dose the sum of Age and Weight (integers, an exact linear combination),
/// or a predictor constant (collinear with the intercept); "extreme" offsets Y or Age by 1e9,
/// or scales Age by 1e-8.
pub(super) fn mlin_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let method = d.s("method");
    let k = d.f("predictors") as usize;
    let categorical = d.b("categorical");
    let (vars, variant_extra) = mlin_data(rng, shape, method, k, categorical);
    let offset_x = variant_extra.contains("Age near 1e9");
    // Model terms: the predictors (and their two-way interactions), or terms written out with
    // a power or a three-way interaction. Products of a variable near 1e9 are left out: the
    // columns are then collinear to 1e-8 and beyond (DISCREPANCIES.md, multiple logistic regression).
    let pred_names: Vec<&'static str> =
        (0..k).map(|j| MLIN_NAMES[j]).chain(categorical.then_some("Group")).collect();
    let interactions = d.b("interactions") && !offset_x;
    let terms_kind = if offset_x { "none" } else { d.s("terms") };
    let (terms, text) = mlin_terms(&pred_names, terms_kind, interactions);
    let compare = d.b("compare") && terms.len() > 1;
    let removed: Option<Term> = compare.then(|| terms[terms.len() - 1].clone());
    let intercept = d.s("intercept") == "yes";
    let predictors: Vec<serde_json::Value> = (1..vars.len()).map(|j| (j as f64).into()).collect();
    let mut ps = params(vec![
        ("y", 0.0.into()),
        ("predictors", serde_json::Value::Array(predictors)),
        ("interactions", interactions.into()),
        ("terms", text.clone().into()),
        ("compare_without", removed.as_ref().map(term_text).unwrap_or_default().into()),
        ("intercept", intercept.into()),
        ("method", d.s("method").into()),
        ("confidence", d.f("confidence").into()),
        ("alpha", 0.05.into()),
    ]);
    // The terms as Variance expands them, for the reference only (arrays of [name, power]).
    ps.insert("__terms".into(), serde_json::Value::Array(terms.iter().map(term_json).collect()));
    if let Some(r) = &removed {
        ps.insert("__removed".into(), term_json(r));
    }
    Built {
        table: TableSpec::Mv { vars },
        params: ps,
        variant: format!(
            "{}{}{}{}{}{}",
            match method {
                "poisson" => "Poisson",
                "negbin" => "negative binomial",
                _ => "least squares",
            },
            if intercept { "" } else { ", no intercept" },
            if categorical { " + group" } else { "" },
            match (text.is_empty(), interactions) {
                (false, _) => format!(", terms ({terms_kind})"),
                (true, true) => ", interactions".to_string(),
                _ => String::new(),
            },
            if compare { ", comparison" } else { "" },
            variant_extra
        ),
    }
}

// ------------------------------------------------------------------ standard curve interpolation

/// Factors for standard-curve interpolation cases.
pub(super) fn interp_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "replicates", "heavy", "missing", "tiny", "outside"]),
        f_str("equation", &["4pl", "4pl", "line", "quadratic", "hyperbola"]),
        f_str("replicates", &["each", "mean"]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
        f_num("datasets", &[1.0, 1.0, 2.0]),
        f_str("weighting", &["none", "none", "rel"]),
    ]
}

/// Library standard-curve name and rounded standards X grid for [`interp_build`].
fn interp_equation_grid(eq: &str, n: usize) -> (&'static str, Vec<f64>) {
    let (name, xs): (&str, Vec<f64>) = match eq {
        "4pl" => (
            "Standard curve: 4PL, log dose",
            (0..n).map(|i| -9.0 + 6.0 * i as f64 / (n - 1) as f64).collect(),
        ),
        "line" => ("Standard curve: line", (0..n).map(|i| i as f64 * 2.0).collect()),
        "quadratic" => {
            ("Standard curve: quadratic", (0..n).map(|i| 1.0 + i as f64 * 0.5).collect())
        }
        _ => (
            "Standard curve: hyperbola",
            (0..n).map(|i| round_sig(0.2 * 250f64.powf(i as f64 / (n - 1) as f64), 6)).collect(),
        ),
    };
    (name, xs.iter().map(|v| round_sig(*v, 8)).collect())
}

/// Draws true parameters, standards signals, and unknown signals for one data set of
/// [`interp_build`].
fn interp_dataset(
    rng: &mut Rng,
    eq: &str,
    di: usize,
    xs: &[f64],
    reps: usize,
    unknowns: usize,
    shape: &str,
) -> (ParamList, CurveSeries) {
    let jit = |rng: &mut Rng, v: f64, s: f64| round_sig(v + s * rng.normal(), 4);
    let pars: Vec<(&str, f64)> = match eq {
        "4pl" => vec![
            ("Bottom", jit(rng, 5.0, 2.0)),
            ("Top", jit(rng, 100.0, 10.0)),
            ("LogEC50", jit(rng, -6.0, 0.5) + 0.3 * di as f64),
            ("HillSlope", jit(rng, 1.0, 0.25)),
        ],
        "line" => vec![("YIntercept", jit(rng, 5.0, 2.0)), ("Slope", jit(rng, 3.0, 1.0))],
        "quadratic" => {
            vec![("B0", jit(rng, 5.0, 2.0)), ("B1", jit(rng, 4.0, 1.0)), ("B2", jit(rng, 1.0, 0.3))]
        }
        _ => vec![("Bmax", jit(rng, 100.0, 15.0)), ("Kd", jit(rng, 5.0, 1.5).abs().max(0.5))],
    };
    let p: Vec<f64> = pars.iter().map(|(_, v)| *v).collect();
    let f = |x: f64| -> f64 {
        match eq {
            "4pl" => p[0] + (p[1] - p[0]) / (1.0 + 10f64.powf((p[2] - x) * p[3])),
            "line" => p[0] + p[1] * x,
            "quadratic" => p[0] + p[1] * x + p[2] * x * x,
            _ => p[0] * x / (p[1] + x),
        }
    };
    let scale = xs.iter().map(|&v| f(v).abs()).fold(0.0, f64::max).max(1.0) * 0.03;
    let mut ds: Vec<Vec<Option<f64>>> = xs
        .iter()
        .map(|&xv| {
            (0..reps)
                .map(|_| {
                    let e = if shape == "heavy" { rng.student_t(3.0) } else { rng.normal() };
                    let v = f(xv) + scale * e;
                    if shape == "missing" && rng.chance(0.1) { None } else { Some(round_sig(v, 8)) }
                })
                .collect()
        })
        .collect();
    let (lo, hi) = (xs[0], xs[xs.len() - 1]);
    for u in 0..unknowns {
        let xu = if shape == "outside" && u == 0 {
            hi + 0.5 * (hi - lo)
        } else {
            lo + (hi - lo) * (0.1 + 0.8 * rng.uniform())
        };
        let signal = round_sig(f(xu) + scale * 0.5 * rng.normal(), 8);
        ds.push((0..reps).map(|_| Some(signal)).collect());
    }
    (pars, ds)
}

/// Standards (known X) followed by unknowns (empty X, a signal in the same data set), fitted
/// with a standard curve of the library; "outside" puts a signal beyond the curve.
pub(super) fn interp_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let eq = d.s("equation");
    let n = if shape == "tiny" { rng.range(5, 6) } else { rng.range(7, 12) };
    let reps = if shape == "replicates" { rng.range(2, 3) } else { 1 };
    let k = d.f("datasets") as usize;
    let unknowns = rng.range(1, 4);
    let (name, xs) = interp_equation_grid(eq, n);
    let mut x: Vec<Option<f64>> = xs.iter().map(|v| Some(*v)).collect();
    x.extend((0..unknowns).map(|_| None));
    let mut start = serde_json::Map::new();
    let mut starts = Vec::new();
    let mut y = Vec::new();
    for di in 0..k {
        let (pars, ds) = interp_dataset(rng, eq, di, &xs, reps, unknowns, shape);
        if di == 0 {
            for (nm, v) in &pars {
                start.insert((*nm).into(), (*v).into());
            }
        }
        starts.push(serde_json::Value::Object(
            pars.iter().map(|(nm, v)| ((*nm).to_string(), (*v).into())).collect(),
        ));
        y.push(ds);
    }
    let positive = y.iter().flatten().flatten().all(|v| v.is_none_or(|v| v > 0.0));
    let weighting = if positive { d.s("weighting") } else { "none" };
    let mut ps = params(vec![
        ("equation", name.into()),
        ("method", "ls".into()),
        ("weighting", weighting.into()),
        ("replicates", d.s("replicates").into()),
        ("outliers", "none".into()),
        ("constraints", "".into()),
        ("compare", "none".into()),
        ("compare_sets", "none".into()),
        ("ci_method", "symmetric".into()),
        ("bands", "none".into()),
        ("confidence", d.f("confidence").into()),
        ("alpha", 0.05.into()),
        ("interpolate", true.into()),
    ]);
    ps.insert("__start".into(), serde_json::Value::Object(start));
    ps.insert("__starts".into(), serde_json::Value::Array(starts));
    Built {
        table: TableSpec::Xy { x, y, titles: Vec::new() },
        params: ps,
        variant: format!(
            "{eq}, {unknowns} unknowns{}",
            if weighting == "rel" { ", 1/Y²" } else { "" }
        ),
    }
}
