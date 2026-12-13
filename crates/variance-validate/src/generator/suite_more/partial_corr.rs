//! Generator for partial correlation cases (Pearson and Spearman, 1 to 4 controls,
//! collinear and constant controls, confounding, missing rows, large offsets).

use super::super::{Built, Draw, Factor, f_num, f_str, params};
use super::{mv_num, round_like};
use crate::case::{MvVar, TableSpec};
use crate::rng::Rng;

const PARTIAL_SHAPES: &[&str] = &[
    "normal",
    "confounded",
    "ties",
    "skewed",
    "offset",
    "missing",
    "collinear",
    "constant_z",
    "small",
    "explained",
];

/// Factors for partial correlation cases.
pub(super) fn partial_corr_factors() -> Vec<Factor> {
    vec![
        f_str("shape", PARTIAL_SHAPES),
        f_str("method", &["pearson", "spearman"]),
        f_str("tail", &["two", "greater", "less"]),
        f_num("confidence", &[90.0, 95.0, 99.0]),
        f_str("controls", &["1", "2", "3", "auto"]),
    ]
}

/// Builds a partial correlation multivariate table exercising confounding, collinear/constant
/// controls, ties, missing values, offsets and small-sample edge cases.
pub(super) fn partial_corr_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let n = match shape {
        "small" => rng.range(4, 7),
        _ => rng.range(16, 48),
    };
    let n_ctrl: usize = match d.s("controls") {
        "1" => 1,
        "2" => 2,
        "3" => 3,
        _ => rng.range(1, 3),
    };
    let offset = if shape == "offset" { 1e9 } else { 0.0 };
    let scale = if shape == "offset" { 1.0 } else { *rng.pick(&[0.5, 1.0, 10.0]) };
    let draw_vec = |rng: &mut Rng| -> Vec<f64> {
        (0..n)
            .map(|_| {
                let raw = match shape {
                    "skewed" => rng.normal().exp(),
                    "ties" => rng.range(1, 6) as f64,
                    _ => rng.normal(),
                };
                round_like(shape, offset + scale * raw)
            })
            .collect()
    };

    let mut zs: Vec<Vec<f64>> = (0..n_ctrl).map(|_| draw_vec(rng)).collect();
    if shape == "collinear" {
        let dup: Vec<f64> = zs[0].iter().map(|&v| 2.0 * (v - offset) - 3.0 + offset).collect();
        zs.push(dup);
    } else if shape == "constant_z" {
        zs.push(vec![offset + 4.0; n]);
    }

    let z0 = &zs[0];
    let z0_c: Vec<f64> = z0.iter().map(|&v| v - offset).collect();
    let bx = if shape == "confounded" { 1.4 } else { *rng.pick(&[0.0, 0.5, 1.0, -0.8]) };
    let by = if shape == "confounded" { 1.3 } else { *rng.pick(&[0.0, 0.5, -0.7, 0.9]) };
    let direct = if shape == "confounded" { 0.0 } else { *rng.pick(&[0.0, 0.4, -0.6, 0.85]) };
    let ex = draw_vec(rng);
    let ey = draw_vec(rng);
    let x: Vec<f64> = (0..n)
        .map(|i| {
            if shape == "explained" {
                round_like(shape, offset + 1.5 * z0_c[i] - 2.0)
            } else {
                round_like(shape, offset + bx * z0_c[i] + (ex[i] - offset))
            }
        })
        .collect();
    let y: Vec<f64> = (0..n)
        .map(|i| {
            let eps_x = x[i] - offset - bx * z0_c[i];
            round_like(shape, offset + by * z0_c[i] + direct * eps_x + (ey[i] - offset))
        })
        .collect();

    let mut vars: Vec<MvVar> = vec![mv_num("X", x), mv_num("Y", y)];
    for (j, zv) in zs.into_iter().enumerate() {
        vars.push(mv_num(&format!("Z{}", j + 1), zv));
    }
    if shape == "missing" {
        for var in &mut vars {
            for val in &mut var.values {
                if rng.chance(0.08) {
                    *val = None;
                }
            }
        }
    }

    let mut p = vec![
        ("x", 0.0.into()),
        ("y", 1.0.into()),
        ("method", d.s("method").into()),
        ("tail", d.s("tail").into()),
        ("confidence", d.f("confidence").into()),
        ("alpha", 0.05.into()),
    ];
    if d.s("controls") != "auto" {
        let ctrl_idx: Vec<serde_json::Value> =
            (2..vars.len()).map(|j| serde_json::Value::from(j as f64)).collect();
        p.push(("controls", serde_json::Value::Array(ctrl_idx)));
    }
    Built {
        table: TableSpec::Mv { vars },
        params: params(p),
        variant: format!("{} ({}, {} ctrl)", d.s("method"), shape, d.s("controls")),
    }
}
