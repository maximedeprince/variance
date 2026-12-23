//! Generators for curve generation (`spline`, `plot_function`) and simulation (`sim_xy`,
//! `sim_column`, `sim_contingency`, `monte_carlo`) cases in the `more` suite.

use super::super::{Built, Draw, Factor, f_bool, f_num, f_str, params};
use crate::case::TableSpec;
use crate::rng::{Rng, round_sig};

// ------------------------------------------------------------------ spline / lowess

/// Factors for smoothing-curve (`spline`) cases.
pub(super) fn spline_factors() -> Vec<Factor> {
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
                "tiny",
                "dates",
                "doses",
                "few",
            ],
        ),
        f_str("method", &["cubic", "akima", "smoothing", "lowess", "segments"]),
        f_num("knots", &[2.0, 4.0, 8.0]),
        f_num("smoothing", &[0.33, 0.6]),
    ]
}

/// Builds a `spline` test case (1–2 XY data sets, `points = 25`).
pub(super) fn spline_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let method = d.s("method");
    let n = match shape {
        "tiny" => rng.range(3, 5),
        "few" => rng.range(4, 9),
        _ => rng.range(8, 20),
    };
    let reps = match shape {
        "replicates" => rng.range(2, 3),
        "few" => rng.range(3, 6),
        _ => 1,
    };
    let k = rng.range(1, 2);
    // Dates as a spreadsheet counts them, in days: far from zero compared with their range.
    let origin = if shape == "dates" { 46_000.0 } else { 0.0 };
    let mut x: Vec<f64> = (0..n)
        .map(|i| match shape {
            "unequal" | "unsorted" => round_sig((i as f64 + 0.7 * rng.uniform()).powf(1.2), 6),
            "dates" => origin + i as f64,
            "doses" => 0.25 * 2f64.powi(i as i32),
            _ => i as f64 * 0.5,
        })
        .collect();
    if shape == "duplicates" && n > 4 {
        let i = rng.range(1, n - 2);
        x[i] = x[i - 1];
    }
    let mut xs: Vec<Option<f64>> = x.iter().map(|v| Some(*v)).collect();
    if shape == "unsorted" {
        for i in (1..n).rev() {
            let j = rng.range(0, i);
            xs.swap(i, j);
        }
    }
    let mut y = Vec::new();
    for _ in 0..k {
        let (c, w, h) =
            (rng.uniform() * n as f64 * 0.5, 0.8 + rng.uniform() * 2.0, 5.0 + 15.0 * rng.uniform());
        let ds: Vec<Vec<Option<f64>>> = xs
            .iter()
            .map(|xv| {
                let xv = xv.unwrap_or(0.0) - origin;
                (0..reps)
                    .map(|_| {
                        if shape == "missing" && rng.chance(0.15) {
                            None
                        } else {
                            let val =
                                h * (-(xv - c).powi(2) / (2.0 * w * w)).exp() + 1.5 * rng.normal();
                            Some(round_sig(val, 8))
                        }
                    })
                    .collect()
            })
            .collect();
        y.push(ds);
    }
    Built {
        table: TableSpec::Xy { x: xs, y, titles: Vec::new() },
        params: params(vec![
            ("method", method.into()),
            ("knots", d.f("knots").into()),
            ("smoothing", d.f("smoothing").into()),
            ("points", 25.0.into()),
            ("table", true.into()),
        ]),
        variant: method.to_string(),
    }
}

// ------------------------------------------------------------------ plot_function

/// Factors for `plot_function` cases.
pub(super) fn fn_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "wide", "negative"]),
        f_str(
            "equation",
            &[
                "Gaussian peak",
                "Exponential decay, one phase",
                "Michaelis-Menten",
                "Polynomial, degree 2",
                "Lorentzian peak",
                "Sine wave",
                "custom",
            ],
        ),
        f_str("derivative", &["none", "d1", "d2", "integral"]),
        f_bool("family"),
    ]
}

/// Parameters and optional family curve sweep for one `plot_function` equation.
fn fn_equation_spec(
    rng: &mut Rng,
    eq: &str,
    fam: bool,
) -> (&'static str, &'static str, String, &'static str, &'static str) {
    let mut pick = |lo: f64, span: f64| round_sig(lo + span * rng.uniform(), 4);
    let f = |p: &'static str, v: &'static str| if fam { (p, v) } else { ("", "") };
    match eq {
        "Gaussian peak" => {
            let (fp, fv) = f("SD", "0.8, 1.5, 2.5");
            let vals = format!(
                "Amplitude = {}\nMean = {}\nSD = {}",
                pick(2.0, 10.0),
                pick(-1.0, 3.0),
                pick(0.5, 2.0)
            );
            ("Gaussian peak", "", vals, fp, fv)
        }
        "Exponential decay, one phase" => {
            let (fp, fv) = f("K", "0.2, 0.5");
            let vals = format!(
                "Y0 = {}\nPlateau = {}\nK = {}",
                pick(50.0, 80.0),
                pick(5.0, 10.0),
                pick(0.15, 0.6)
            );
            ("Exponential decay, one phase", "", vals, fp, fv)
        }
        "Michaelis-Menten" => {
            let (fp, fv) = f("Km", "1, 3");
            let vals = format!("Vmax = {}\nKm = {}", pick(20.0, 80.0), pick(0.5, 3.0));
            ("Michaelis-Menten", "", vals, fp, fv)
        }
        "Polynomial, degree 2" => {
            let (fp, fv) = f("B2", "-0.5, 0.5");
            let vals = format!(
                "B0 = {}\nB1 = {}\nB2 = {}",
                pick(-5.0, 10.0),
                pick(-2.0, 4.0),
                pick(-1.0, 2.0)
            );
            ("Polynomial, degree 2", "", vals, fp, fv)
        }
        "Lorentzian peak" => {
            let (fp, fv) = f("Width", "0.7, 1.8");
            let vals = format!(
                "Amplitude = {}\nCenter = {}\nWidth = {}",
                pick(5.0, 15.0),
                pick(-1.0, 2.0),
                pick(0.5, 2.0)
            );
            ("Lorentzian peak", "", vals, fp, fv)
        }
        "Sine wave" => {
            let (fp, fv) = f("Amplitude", "1, 3");
            let vals = format!(
                "Amplitude = {}\nWavelength = {}\nPhaseShift = {}",
                pick(1.0, 5.0),
                pick(2.0, 6.0),
                pick(-1.0, 2.0)
            );
            ("Sine wave", "", vals, fp, fv)
        }
        _ => {
            let (fp, fv) = f("A", "1, 2.5");
            let vals = format!("A = {}\nB = {}", pick(1.0, 4.0), pick(0.2, 0.8));
            ("", "Y = A*exp(-B*X^2) + cos(X)", vals, fp, fv)
        }
    }
}

/// Builds a `plot_function` case over 20 segments with explicit parameter values.
pub(super) fn fn_build(rng: &mut Rng, d: &Draw) -> Built {
    let eq = d.s("equation");
    let deriv = d.s("derivative");
    let fam = d.b("family");
    let (x0, x1) = match (eq, d.shape.as_str()) {
        ("Michaelis-Menten" | "Exponential decay, one phase", _) => (0.1, 10.0),
        (_, "wide") => (-10.0, 20.0),
        (_, "negative") => (-8.0, -1.0),
        _ => (-4.0, 6.0),
    };
    let (eq_name, custom, values, fam_param, fam_values) = fn_equation_spec(rng, eq, fam);
    Built {
        table: TableSpec::Column { columns: vec![vec![Some(1.0)]], titles: Vec::new() },
        params: params(vec![
            ("equation", eq_name.into()),
            ("custom_equation", custom.into()),
            ("values", values.into()),
            ("x_start", x0.into()),
            ("x_end", x1.into()),
            ("segments", 20.0.into()),
            ("family_param", fam_param.into()),
            ("family_values", fam_values.into()),
            ("derivative", deriv.into()),
        ]),
        variant: format!("{eq}, {deriv}{}", if fam { " (family)" } else { "" }),
    }
}

// ------------------------------------------------------------------ sim_xy

/// Factors for `sim_xy` cases (exact deterministic mode + large-sample distributional checks).
pub(super) fn sim_xy_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "shifted"]),
        f_str("equation", &["Exponential decay, one phase", "Michaelis-Menten"]),
        f_str("error", &["none", "gaussian", "relative", "double", "poisson", "t", "cauchy"]),
    ]
}

/// Builds a `sim_xy` case.
pub(super) fn sim_xy_build(rng: &mut Rng, d: &Draw) -> Built {
    let eq = d.s("equation");
    let err = d.s("error");
    let seed = (rng.range(1, 900_000)) as f64;
    let values = if eq == "Michaelis-Menten" {
        "Vmax = 100\nKm = 2.5"
    } else {
        "Y0 = 100\nPlateau = 15\nK = 0.4"
    };
    let (x_start, x_step, x_count, reps) = if err == "none" {
        (0.5, 1.0, 8.0, 2.0)
    } else {
        let xs = if d.shape == "shifted" { 1.0 } else { 0.5 };
        (xs, 2.0, 3.0, 2000.0)
    };
    let sd = match err {
        "relative" => 10.0,
        "cauchy" => 1.5,
        _ => 2.5,
    };
    Built {
        table: TableSpec::Column { columns: vec![vec![Some(1.0)]], titles: Vec::new() },
        params: params(vec![
            ("x_source", "generate".into()),
            ("x_start", x_start.into()),
            ("x_step", x_step.into()),
            ("x_count", x_count.into()),
            ("equation", eq.into()),
            ("values", values.into()),
            ("datasets", 1.0.into()),
            ("replicates", reps.into()),
            ("error", err.into()),
            ("sd", sd.into()),
            ("df", 5.0.into()),
            ("outliers", 0.0.into()),
            ("seed", seed.into()),
        ]),
        variant: format!("{eq}, {err}"),
    }
}

// ------------------------------------------------------------------ sim_column

/// Factors for `sim_column` cases.
pub(super) fn sim_col_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "large"]),
        f_str("error", &["none", "gaussian", "relative", "double", "poisson", "t", "cauchy"]),
    ]
}

/// Builds a `sim_column` case.
pub(super) fn sim_col_build(rng: &mut Rng, d: &Draw) -> Built {
    let err = d.s("error");
    let seed = (rng.range(1, 900_000)) as f64;
    let means = if d.shape == "large" { "20, 35, 50" } else { "10, 18" };
    let k = if d.shape == "large" { 3.0 } else { 2.0 };
    let n = if err == "none" { 6.0 } else { 4000.0 };
    let sd = match err {
        "relative" => 12.0,
        "cauchy" => 2.0,
        _ => 3.0,
    };
    Built {
        table: TableSpec::Column { columns: vec![vec![Some(1.0)]], titles: Vec::new() },
        params: params(vec![
            ("datasets", k.into()),
            ("n", n.into()),
            ("means", means.into()),
            ("error", err.into()),
            ("sd", sd.into()),
            ("df", 5.0.into()),
            ("outliers", 0.0.into()),
            ("seed", seed.into()),
        ]),
        variant: err.to_string(),
    }
}

// ------------------------------------------------------------------ sim_contingency

/// Factors for `sim_contingency` cases.
pub(super) fn sim_cont_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["balanced", "skewed"]),
        f_str("design", &["prospective", "case_control", "cross_sectional"]),
    ]
}

/// Builds a `sim_contingency` case with large sample sizes so both exact margins and empirical
/// binomial probabilities are tested against R.
pub(super) fn sim_cont_build(rng: &mut Rng, d: &Draw) -> Built {
    let design = d.s("design");
    let seed = (rng.range(1, 900_000)) as f64;
    let (n1, n2, p1, p2, p_row1) = if d.shape == "skewed" {
        (4000.0, 6000.0, 0.15, 0.45, 0.35)
    } else {
        (5000.0, 5000.0, 0.30, 0.60, 0.50)
    };
    Built {
        table: TableSpec::Column { columns: vec![vec![Some(1.0)]], titles: Vec::new() },
        params: params(vec![
            ("design", design.into()),
            ("n1", n1.into()),
            ("n2", n2.into()),
            ("p1", p1.into()),
            ("p2", p2.into()),
            ("p_row1", p_row1.into()),
            ("seed", seed.into()),
        ]),
        variant: design.to_string(),
    }
}

// ------------------------------------------------------------------ monte_carlo

/// Factors for `monte_carlo` cases: two-sample t-test power (verified against `power.t.test`)
/// and deterministic zero-noise checks.
pub(super) fn mc_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["null", "moderate", "high"]),
        f_str("mode", &["ttest_power", "prop_power"]),
    ]
}

/// Builds a `monte_carlo` case.
pub(super) fn mc_build(rng: &mut Rng, d: &Draw) -> Built {
    let mode = d.s("mode");
    let seed = (rng.range(1, 500_000)) as f64;
    if mode == "prop_power" {
        let (p1, p2) = match d.shape.as_str() {
            "null" => (0.30, 0.30),
            "high" => (0.20, 0.55),
            _ => (0.25, 0.45),
        };
        Built {
            table: TableSpec::Column { columns: vec![vec![Some(1.0)]], titles: Vec::new() },
            params: params(vec![
                ("sim_analysis", "sim_contingency".into()),
                ("sim_design", "prospective".into()),
                ("sim_n1", 80.0.into()),
                ("sim_n2", 80.0.into()),
                ("sim_p1", p1.into()),
                ("sim_p2", p2.into()),
                ("target_analysis", "contingency".into()),
                ("target_test", "chisq".into()),
                ("target_yates", false.into()),
                ("simulations", 600.0.into()),
                ("seed", seed.into()),
                ("hit_value", "P value".into()),
                ("hit_condition", "lt".into()),
                ("hit_threshold", 0.05.into()),
            ]),
            variant: format!("contingency power ({})", d.shape),
        }
    } else {
        let (means, n, sd) = match d.shape.as_str() {
            "null" => ("10, 10", 15.0, 2.0),
            "high" => ("10, 12.5", 18.0, 2.0),
            _ => ("10, 11.4", 16.0, 2.0),
        };
        Built {
            table: TableSpec::Column { columns: vec![vec![Some(1.0)]], titles: Vec::new() },
            params: params(vec![
                ("sim_analysis", "sim_column".into()),
                ("sim_datasets", 2.0.into()),
                ("sim_n", n.into()),
                ("sim_means", means.into()),
                ("sim_error", "gaussian".into()),
                ("sim_sd", sd.into()),
                ("target_analysis", "ttest".into()),
                ("simulations", 600.0.into()),
                ("seed", seed.into()),
                ("hit_value", "P value".into()),
                ("hit_condition", "lt".into()),
                ("hit_threshold", 0.05.into()),
            ]),
            variant: format!("t-test power ({})", d.shape),
        }
    }
}
