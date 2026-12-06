//! Case generators for agreement between raters: Cohen's kappa.

use crate::case::TableSpec;
use crate::generator::{Built, Draw, Factor, f_num, f_str, params};
use crate::rng::Rng;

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
