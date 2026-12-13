//! Case generator for the equivalence and non-inferiority tests: independent or paired groups
//! against a reference, or a reference value; margins on the difference or on the ratio.

use super::column;
use crate::generator::{
    Built, Draw, Factor, SHAPES, f_num, f_str, group_size, loc_scale, params, present, values,
    with_missing,
};
use crate::rng::{Rng, round_dec, round_sig};

/// Factors for equivalence cases.
pub(super) fn equivalence_factors() -> Vec<Factor> {
    vec![
        f_str("shape", SHAPES),
        f_str("design", &["unpaired", "paired", "one_sample"]),
        f_str("goal", &["equivalence", "higher", "lower"]),
        f_str("scale", &["difference", "ratio"]),
        f_str("variances", &["welch", "equal"]),
        f_num("groups", &[2.0, 3.0, 4.0]),
        f_num("alpha", &[0.05, 0.025, 0.1]),
    ]
}

/// Builds an equivalence case.
pub(super) fn equivalence_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, spread) = loc_scale(rng, shape);
    let (design, ratio) = (d.s("design"), d.s("scale") == "ratio");
    let k = d.f("groups") as usize;
    let paired = design == "paired";
    let n_pairs = group_size(rng, shape);
    let mut cols = Vec::new();
    let mut first: Vec<f64> = Vec::new();
    for j in 0..k {
        let effect = *rng.pick(&[0.0, 0.1, 0.5, 2.0, -0.1, -0.5, -2.0]) * spread;
        let v = if paired && j > 0 {
            let noise = values(rng, shape, n_pairs, 0.0, spread * 0.4);
            first.iter().zip(&noise).map(|(x, e)| round_like(shape, x + effect + e)).collect()
        } else {
            let n = if paired { n_pairs } else { group_size(rng, shape) };
            let s = if shape == "unbalanced" && j > 0 { spread * 3.0 } else { spread };
            values(rng, shape, n, if j == 0 { loc } else { loc + effect }, s)
        };
        if j == 0 {
            first.clone_from(&v);
        }
        let mut c = if shape == "missing" { with_missing(rng, v, 0.15) } else { present(v) };
        if c.iter().all(Option::is_none) {
            c[0] = Some(round_like(shape, loc));
        }
        cols.push(c);
    }
    let lower = -round_sig(spread * *rng.pick(&[0.3, 0.6, 1.0, 2.5]), 3);
    let upper = round_sig(spread * *rng.pick(&[0.3, 0.6, 1.0, 2.5]), 3);
    let (ratio_lower, ratio_upper) = *rng.pick(&[(0.8, 1.25), (0.9, 1.11), (0.5, 2.0), (0.7, 1.1)]);
    let mu = match rng.range(0, 2) {
        0 => round_sig(loc, 6),
        1 => round_sig(loc + spread, 6),
        _ => round_sig(loc - 0.3 * spread, 6),
    };
    let goal = match d.s("goal") {
        "equivalence" => "equivalence",
        _ => "non-inferiority",
    };
    let test = match design {
        "unpaired" => d.s("variances"),
        other => other,
    };
    Built {
        table: column(cols),
        params: params(vec![
            ("design", design.into()),
            ("reference", (rng.range(0, k - 1) as f64).into()),
            ("mu", mu.into()),
            ("variances", d.s("variances").into()),
            ("goal", d.s("goal").into()),
            ("scale", d.s("scale").into()),
            ("lower", lower.into()),
            ("upper", upper.into()),
            ("ratio_lower", ratio_lower.into()),
            ("ratio_upper", ratio_upper.into()),
            ("alpha", d.f("alpha").into()),
        ]),
        variant: format!("{goal}, {test}, {}", if ratio { "ratio" } else { "difference" }),
    }
}

/// Rounds a derived value like the generated ones of its shape.
fn round_like(shape: &str, v: f64) -> f64 {
    match shape {
        "ties" | "signs" | "constant" => round_dec(v, 0),
        _ => round_sig(v, 10),
    }
}
