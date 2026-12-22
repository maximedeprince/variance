//! Case generators for agreement between raters and between measurement methods: Cohen's
//! and Fleiss' kappas, intraclass correlation, Lin's concordance correlation and
//! Passing-Bablok regression.

use super::column;
use crate::case::{MvVar, TableSpec};
use crate::generator::{Built, Draw, Factor, f_num, f_str, params, present};
use crate::rng::{Rng, round_dec, round_sig};

// ------------------------------------------------------------------ Cohen's kappa

/// Factors for Cohen's kappa cases.
pub(super) fn kappa_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["good", "fair", "chance", "small", "zeros", "large", "skewed", "single"]),
        f_num("categories", &[2.0, 3.0, 4.0, 5.0]),
        f_str("weights", &["none", "linear", "quadratic"]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
    ]
}

/// Builds a square table of two raters: each subject has a true category; each rater gives
/// it, or (more often for a weak agreement) a neighbouring or a random category.
pub(super) fn kappa_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let k = d.f("categories") as usize;
    let n = match shape {
        "small" => rng.range(3, 12),
        "zeros" => rng.range(4, 20),
        "large" => rng.range(800, 5000),
        _ => rng.range(25, 250),
    };
    // Probability that a rater gives the true category.
    let accuracy = match shape {
        "good" | "large" => 0.75 + rng.uniform() * 0.2,
        "chance" => 0.0,
        _ => 0.3 + rng.uniform() * 0.4,
    };
    let true_category = |rng: &mut Rng| match shape {
        // One dominant category.
        "skewed" => {
            if rng.chance(0.8) {
                0
            } else {
                rng.range(0, k - 1)
            }
        }
        // Every subject in the same category: kappa is not defined.
        "single" => k / 2,
        _ => rng.range(0, k - 1),
    };
    let rate = |rng: &mut Rng, c: usize| {
        if shape == "single" || rng.chance(accuracy) {
            c
        } else if rng.chance(0.5) {
            // A neighbouring category (ordered scale).
            if c == 0 || (c + 1 < k && rng.chance(0.5)) { c + 1 } else { c - 1 }
        } else {
            rng.range(0, k - 1)
        }
    };
    let mut counts = vec![vec![0.0; k]; k];
    for _ in 0..n {
        let c = true_category(rng);
        let a = rate(rng, c);
        let b = rate(rng, c);
        counts[a][b] += 1.0;
    }
    let weights = d.s("weights").to_string();
    Built {
        table: TableSpec::Contingency { counts, rows: Vec::new(), titles: Vec::new() },
        params: params(vec![
            ("weights", weights.clone().into()),
            ("confidence", d.f("confidence").into()),
        ]),
        variant: format!("{k}×{k}, {weights}"),
    }
}

// ------------------------------------------------------------------ Fleiss' kappa

/// Factors for Fleiss' kappa cases.
pub(super) fn fleiss_factors() -> Vec<Factor> {
    vec![
        f_str(
            "shape",
            &[
                "good", "fair", "chance", "missing", "numbers", "skewed", "small", "large", "many",
                "single",
            ],
        ),
        f_num("raters", &[2.0, 3.0, 4.0, 6.0]),
        f_num("categories", &[2.0, 3.0, 4.0, 5.0]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
    ]
}

/// Builds a multiple-variables table of ratings, one variable per rater: each subject has a
/// true category, which each rater gives or replaces by a random one. Categories are labels,
/// or numbers for the shape `numbers`; some ratings are missing for the shape `missing`.
pub(super) fn fleiss_build(rng: &mut Rng, d: &Draw) -> Built {
    const LABELS: [&str; 5] = ["Absent", "Mild", "Moderate", "Severe", "Critical"];
    let shape = d.shape.as_str();
    let k = d.f("categories") as usize;
    let m = if shape == "many" { rng.range(8, 20) } else { d.f("raters") as usize };
    let n = match shape {
        "small" => rng.range(2, 8),
        "large" => rng.range(300, 1500),
        _ => rng.range(15, 120),
    };
    let accuracy = match shape {
        "good" => 0.75 + rng.uniform() * 0.2,
        "chance" => 0.0,
        _ => 0.3 + rng.uniform() * 0.4,
    };
    let mut ratings = vec![vec![None; n]; m];
    for i in 0..n {
        let truth = match shape {
            "skewed" => {
                if rng.chance(0.8) {
                    0
                } else {
                    rng.range(0, k - 1)
                }
            }
            "single" => k / 2,
            _ => rng.range(0, k - 1),
        };
        for rater in &mut ratings {
            let c =
                if shape == "single" || rng.chance(accuracy) { truth } else { rng.range(0, k - 1) };
            rater[i] = (shape != "missing" || !rng.chance(0.08)).then_some(c);
        }
    }
    // Grades 1, 2, … or steps of 0.5 for numbers.
    let step = if rng.chance(0.5) { 1.0 } else { 0.5 };
    let vars = ratings
        .into_iter()
        .enumerate()
        .map(|(j, r)| {
            let name = format!("Rater {}", j + 1);
            if shape == "numbers" {
                MvVar {
                    name,
                    values: r.iter().map(|c| c.map(|c| (c + 1) as f64 * step)).collect(),
                    labels: Vec::new(),
                    levels: Vec::new(),
                }
            } else {
                MvVar {
                    name,
                    values: Vec::new(),
                    labels: r.iter().map(|c| c.map(|c| LABELS[c].to_string())).collect(),
                    levels: LABELS[..k].iter().map(|l| (*l).to_string()).collect(),
                }
            }
        })
        .collect();
    Built {
        table: TableSpec::Mv { vars },
        params: params(vec![("confidence", d.f("confidence").into())]),
        variant: format!(
            "{} raters × {k} categories",
            if m > 6 { "8 to 20".to_string() } else { m.to_string() }
        ),
    }
}

// ------------------------------------------------------------------ intraclass correlation

/// Factors for intraclass correlation cases.
pub(super) fn icc_factors() -> Vec<Factor> {
    vec![
        f_str(
            "shape",
            &[
                "good", "moderate", "poor", "null", "bias", "missing", "ties", "small", "large",
                "offset",
            ],
        ),
        f_num("raters", &[2.0, 3.0, 4.0, 6.0]),
        f_str("model", &["oneway", "twoway_random", "twoway_mixed"]),
        f_str("type", &["agreement", "consistency"]),
        f_str("unit", &["single", "average"]),
        f_num("r0", &[0.0, 0.0, 0.3, 0.6]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
    ]
}

/// Builds a column table of ratings, one data set per rater and one row per subject: the
/// value of the subject, plus a shift of the rater (large for the shape `bias`) and an error
/// (small for a good reliability, alone for the shape `null`). Integer scores for `ties`,
/// values near 10⁵ to 10⁶ for `offset`, some values missing for `missing`.
pub(super) fn icc_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let k = d.f("raters") as usize;
    let n = match shape {
        "small" => rng.range(2, 4),
        "large" => rng.range(200, 800),
        _ => rng.range(6, 40),
    };
    let (loc, spread) = match shape {
        "ties" => (5.5, 2.0),
        "offset" => (rng.range(1, 9) as f64 * 1e5, round_dec(1.0 + rng.uniform() * 4.0, 2)),
        _ => (round_dec(rng.normal() * 20.0 + 50.0, 1), round_dec(1.0 + rng.uniform() * 10.0, 2)),
    };
    // Spread of the subjects and of the errors.
    let (subject_sd, error_sd) = match shape {
        "good" => (spread, spread * (0.1 + 0.3 * rng.uniform())),
        "poor" => (spread, spread * (1.5 + 2.5 * rng.uniform())),
        "null" => (0.0, spread),
        "ties" => (spread, 1.0),
        _ => (spread, spread * (0.4 + 0.8 * rng.uniform())),
    };
    let rater_shift: Vec<f64> = (0..k)
        .map(
            |_| if shape == "bias" { spread * rng.normal() } else { 0.3 * error_sd * rng.normal() },
        )
        .collect();
    let subjects: Vec<f64> = (0..n).map(|_| subject_sd * rng.normal()).collect();
    let mut cols: Vec<Vec<Option<f64>>> = rater_shift
        .iter()
        .map(|shift| {
            subjects
                .iter()
                .map(|s| {
                    let v = loc + s + shift + error_sd * rng.normal();
                    Some(if shape == "ties" { round_dec(v, 0) } else { round_sig(v, 10) })
                })
                .collect()
        })
        .collect();
    if shape == "missing" {
        for v in cols.iter_mut().flatten() {
            if rng.chance(0.08) {
                *v = None;
            }
        }
    }
    let model = d.s("model");
    let unit = d.s("unit");
    let variant = if model == "oneway" {
        format!("{model}, {unit}")
    } else {
        format!("{model}, {}, {unit}", d.s("type"))
    };
    Built {
        table: column(cols),
        params: params(vec![
            ("model", model.into()),
            ("type", d.s("type").into()),
            ("unit", unit.into()),
            ("r0", d.f("r0").into()),
            ("confidence", d.f("confidence").into()),
        ]),
        variant,
    }
}

// ------------------------------------------------------------------ Lin's concordance correlation

/// Factors for Lin's concordance correlation cases.
pub(super) fn ccc_factors() -> Vec<Factor> {
    vec![
        f_str(
            "shape",
            &[
                "close",
                "bias",
                "scale",
                "weak",
                "negative",
                "missing",
                "small",
                "large",
                "offset",
                "identical",
                "constant",
            ],
        ),
        f_num("confidence", &[95.0, 90.0, 99.0]),
    ]
}

/// Builds a two-column method-comparison table for Lin's concordance correlation: close
/// agreement, constant shift (`bias`), proportional shift (`scale`), weak or negative
/// correlation, missing pairs, small/large samples, large common offset (`offset`), exact
/// identity (`identical`), or a constant method (`constant`, refused by both sides).
pub(super) fn ccc_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let n = match shape {
        "small" => rng.range(3, 6),
        "large" => rng.range(300, 1200),
        _ => rng.range(10, 80),
    };
    let (loc, spread) = if shape == "offset" {
        (rng.range(1, 9) as f64 * 1e6, round_dec(1.0 + rng.uniform() * 5.0, 2))
    } else {
        (round_dec(rng.normal() * 30.0 + 50.0, 1), round_dec(2.0 + rng.uniform() * 15.0, 2))
    };
    let slope = match shape {
        "scale" => {
            if rng.chance(0.5) {
                1.4 + 0.6 * rng.uniform()
            } else {
                0.5 + 0.25 * rng.uniform()
            }
        }
        "negative" => -(0.6 + 0.6 * rng.uniform()),
        "weak" => 0.1 + 0.3 * rng.uniform(),
        _ => 1.0,
    };
    let shift = if shape == "bias" { spread * (0.8 + 1.5 * rng.uniform()) } else { 0.0 };
    let noise = match shape {
        "close" | "offset" => spread * (0.05 + 0.25 * rng.uniform()),
        "weak" => spread * (1.2 + 1.5 * rng.uniform()),
        "identical" => 0.0,
        _ => spread * (0.2 + 0.6 * rng.uniform()),
    };
    let mut a: Vec<Option<f64>> = Vec::with_capacity(n);
    let mut b: Vec<Option<f64>> = Vec::with_capacity(n);
    for _ in 0..n {
        let z = spread * rng.normal();
        let xa = round_sig(loc + z, 10);
        let xb = match shape {
            "identical" => xa,
            "constant" => loc,
            _ => round_sig(loc + shift + slope * z + noise * rng.normal(), 10),
        };
        a.push(Some(xa));
        b.push(Some(xb));
    }
    if shape == "missing" {
        for v in a.iter_mut().chain(b.iter_mut()) {
            if rng.chance(0.10) {
                *v = None;
            }
        }
    }
    Built {
        table: column(vec![a, b]),
        params: params(vec![
            ("a", 0.0.into()),
            ("b", 1.0.into()),
            ("confidence", d.f("confidence").into()),
        ]),
        variant: format!("{}% CI", d.f("confidence")),
    }
}

// ------------------------------------------------------------------ Passing-Bablok regression

/// Factors for Passing-Bablok regression cases.
pub(super) fn paba_factors() -> Vec<Factor> {
    vec![
        f_str(
            "shape",
            &[
                "close",
                "bias",
                "outlier",
                "ties",
                "decimals",
                "curved",
                "negative",
                "missing",
                "tiny",
                "large",
                "offset",
                "replicates",
                "constant",
            ],
        ),
        f_num("confidence", &[95.0, 90.0, 99.0]),
        f_num("datasets", &[1.0, 1.0, 2.0]),
    ]
}

/// Builds an XY method-comparison case for Passing-Bablok regression. Values are kept positive
/// so R's `mcr::mcreg` reference accepts every case directly; shapes cover close agreement,
/// proportional/constant bias, gross outliers, ties (including vertical `dx = 0` ties), the same
/// ties in steps of 0.1 (inexact in binary), curvature for the cusum test, negative slope,
/// missing cells, tiny (`n = 3..6`), large (`n = 120..260`), large common offset, replicate Y
/// columns, and constant variables (refused).
pub(super) fn paba_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let n = match shape {
        "tiny" => rng.range(3, 6),
        "large" => rng.range(120, 260),
        "curved" => rng.range(25, 60),
        _ => rng.range(12, 55),
    };
    let reps = if shape == "replicates" { 2 } else { 1 };
    let k = d.f("datasets") as usize;
    let (loc, span) = match shape {
        "offset" => (rng.range(1, 5) as f64 * 1e5, round_dec(40.0 + rng.uniform() * 60.0, 1)),
        "ties" => (20.0, 40.0),
        "decimals" => (rng.range(2, 40) as f64, 4.0),
        _ => {
            (round_dec(30.0 + rng.uniform() * 70.0, 1), round_dec(40.0 + rng.uniform() * 160.0, 1))
        }
    };
    let round_v = |v: f64| match shape {
        "ties" => round_dec(v, 0),
        "decimals" => round_dec(v, 1),
        _ => round_sig(v, 8),
    };
    let mut xs: Vec<f64> = (0..n)
        .map(|i| {
            let t = (i as f64 + 0.3 * rng.uniform()) / n.max(1) as f64;
            round_v(loc + t * span)
        })
        .collect();
    if shape == "constant" && rng.chance(0.5) {
        xs.fill(loc);
    }
    let mut y = Vec::new();
    for di in 0..k {
        let slope = match shape {
            "close" | "offset" => 1.0 + (rng.uniform() - 0.5) * 0.04,
            "negative" => -(0.5 + 0.8 * rng.uniform()),
            _ => (0.65 + 0.75 * rng.uniform()) * if di == 1 { 1.08 } else { 1.0 },
        };
        let intercept = match shape {
            "close" | "offset" => (rng.uniform() - 0.5) * 0.04 * span,
            "negative" => span * (1.8 + 0.8 * rng.uniform()) + loc * (1.0 - slope),
            _ => (rng.uniform() - 0.3) * 0.25 * span + loc * (1.0 - slope),
        };
        let noise = span * if shape == "close" || shape == "offset" { 0.025 } else { 0.045 };
        let mut raw_ds: Vec<Vec<f64>> = Vec::with_capacity(n);
        let mut min_y = f64::INFINITY;
        for (i, &xv) in xs.iter().enumerate() {
            let mut row = Vec::with_capacity(reps);
            for _ in 0..reps {
                let mut yv = if shape == "constant" {
                    loc + 10.0
                } else {
                    let u = (xv - loc) / span.max(1.0);
                    let curve =
                        if shape == "curved" { 0.55 * span * (u - 0.5).powi(2) } else { 0.0 };
                    intercept + slope * xv + curve + noise * rng.normal()
                };
                if shape == "outlier" && (i == n / 3 || (n >= 16 && i == 3 * n / 4)) {
                    yv += span * (0.45 + 0.3 * rng.uniform());
                }
                if yv < min_y {
                    min_y = yv;
                }
                row.push(yv);
            }
            raw_ds.push(row);
        }
        // Shift Y upward if any value fell <= 0 (mcr::mcreg requires non-negative data).
        let lift = if min_y < 1.0 { (1.0 - min_y).ceil() + 5.0 } else { 0.0 };
        let ds: Vec<Vec<Option<f64>>> = raw_ds
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .map(|yv| {
                        if shape == "missing" && rng.chance(0.12) {
                            None
                        } else {
                            Some(round_v(yv + lift))
                        }
                    })
                    .collect()
            })
            .collect();
        y.push(ds);
    }
    let x_col = if shape == "missing" {
        xs.into_iter().map(|xv| if rng.chance(0.08) { None } else { Some(xv) }).collect()
    } else {
        present(xs)
    };
    Built {
        table: TableSpec::Xy { x: x_col, y, titles: Vec::new() },
        params: params(vec![("confidence", d.f("confidence").into())]),
        variant: format!("{}% CI, {k} set(s)", d.f("confidence")),
    }
}
