//! Generator for Cronbach's alpha and McDonald's omega validation cases (unidimensional
//! continuous scales, Likert ties, reversed items, Heywood cases, collinear items, 2-item
//! scales, missing rows, large offsets, and zero-variance refusals).

use super::super::{Built, Draw, Factor, f_num, f_str, params};
use super::{mv_num, round_like};
use crate::case::{MvVar, TableSpec};
use crate::rng::Rng;

const CRONBACH_SHAPES: &[&str] = &[
    "unidimensional",
    "likert",
    "reversed",
    "weak",
    "heywood",
    "collinear",
    "skewed",
    "offset",
    "missing",
    "two_items",
    "constant_item",
];

/// Factors for Cronbach's alpha / McDonald's omega cases.
pub(super) fn cronbach_factors() -> Vec<Factor> {
    vec![
        f_str("shape", CRONBACH_SHAPES),
        f_str("reverse", &["none", "auto"]),
        f_num("confidence", &[90.0, 95.0, 99.0]),
    ]
}

/// Builds a multivariate questionnaire/scale table for reliability validation.
pub(super) fn cronbach_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let k = match shape {
        "two_items" => 2,
        "collinear" | "constant_item" => rng.range(4, 6),
        _ => rng.range(3, 8),
    };
    let n = match shape {
        "heywood" => rng.range(18, 35),
        _ => rng.range(20, 60),
    };
    let offset = if shape == "offset" { 1e9 } else { 0.0 };
    let latent: Vec<f64> = (0..n).map(|_| rng.normal()).collect();

    let mut cols: Vec<Vec<f64>> = Vec::with_capacity(k);
    for j in 0..k {
        if shape == "constant_item" && j == k - 1 {
            cols.push(vec![offset + 3.0; n]);
            continue;
        }
        if shape == "collinear" && j == k - 1 {
            let dup: Vec<f64> =
                cols[0].iter().map(|&v| 2.0 * (v - offset) + 1.0 + offset).collect();
            cols.push(dup);
            continue;
        }
        let sign = if shape == "reversed" && j == k / 2 { -1.0 } else { 1.0 };
        let loading = match shape {
            "weak" => sign * (0.25 + 0.35 * rng.uniform()),
            "heywood" if j == 0 => 2.5,
            "heywood" => sign * (0.5 + 0.4 * rng.uniform()),
            _ => sign * (0.65 + 0.55 * rng.uniform()),
        };
        let noise_sd = if shape == "heywood" && j == 0 {
            0.05
        } else if shape == "weak" {
            1.1
        } else {
            0.4 + 0.6 * rng.uniform()
        };
        let item_scale = if shape == "likert" { 1.0 } else { *rng.pick(&[0.5, 1.0, 3.0]) };
        let col: Vec<f64> = (0..n)
            .map(|i| {
                let err = if shape == "skewed" { rng.normal().exp() - 1.65 } else { rng.normal() };
                let raw = loading * latent[i] + noise_sd * err;
                if shape == "likert" {
                    (3.0 + raw).round().clamp(1.0, 5.0)
                } else {
                    round_like(shape, offset + item_scale * (3.0 + raw))
                }
            })
            .collect();
        cols.push(col);
    }

    let mut vars: Vec<MvVar> =
        cols.into_iter().enumerate().map(|(j, c)| mv_num(&format!("Q{}", j + 1), c)).collect();
    if shape == "missing" {
        for var in &mut vars {
            for val in &mut var.values {
                if rng.chance(0.05) {
                    *val = None;
                }
            }
        }
    }

    Built {
        table: TableSpec::Mv { vars },
        params: params(vec![
            ("reverse", d.s("reverse").into()),
            ("confidence", d.f("confidence").into()),
        ]),
        variant: format!("{} (reverse={})", shape, d.s("reverse")),
    }
}
