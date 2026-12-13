//! Generator for Cochran's Q validation cases: varied numbers of conditions (2..6), strong
//! and null treatment differences, skewed/rare events, missing responses, all-concordant
//! refusals, and pairwise McNemar options.

use super::super::{Built, Draw, Factor, f_bool, f_num, f_str, params};
use super::mv_num;
use crate::case::{MvVar, TableSpec};
use crate::rng::Rng;

const COCHRAN_SHAPES: &[&str] =
    &["strong", "moderate", "null", "rare", "common", "missing", "two_cond", "small", "concordant"];

/// Factors for Cochran's Q cases.
pub(super) fn cochran_q_factors() -> Vec<Factor> {
    vec![
        f_str("shape", COCHRAN_SHAPES),
        f_bool("pairwise"),
        f_str("pairwise_test", &["exact", "chi_cc", "chi"]),
        f_str("correction", &["holm", "bonferroni", "holm_sidak", "fdr_bh", "none"]),
        f_num("confidence", &[90.0, 95.0, 99.0]),
    ]
}

/// Builds a binary repeated-measures multivariate table for Cochran's Q validation.
pub(super) fn cochran_q_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let k = match shape {
        "two_cond" => 2,
        "small" => rng.range(3, 4),
        _ => rng.range(3, 6),
    };
    let n = match shape {
        "small" => rng.range(6, 12),
        "concordant" => rng.range(8, 20),
        _ => rng.range(16, 65),
    };

    let mut cols: Vec<Vec<f64>> = vec![Vec::with_capacity(n); k];
    for _ in 0..n {
        if shape == "concordant" {
            let v = if rng.chance(0.5) { 1.0 } else { 0.0 };
            for col in &mut cols {
                col.push(v);
            }
            continue;
        }
        let subj = 0.8 * rng.normal();
        for (j, col) in cols.iter_mut().enumerate() {
            let shift = match shape {
                "strong" => -1.3 + 2.6 * (j as f64) / ((k - 1).max(1) as f64),
                "moderate" => -0.6 + 1.2 * (j as f64) / ((k - 1).max(1) as f64),
                "rare" => -2.0 + 0.8 * (j as f64) / ((k - 1).max(1) as f64),
                "common" => 1.2 + 0.8 * (j as f64) / ((k - 1).max(1) as f64),
                _ => 0.0,
            };
            let prob = 1.0 / (1.0 + (-(subj + shift)).exp());
            col.push(if rng.uniform() < prob { 1.0 } else { 0.0 });
        }
    }

    let mut vars: Vec<MvVar> =
        cols.into_iter().enumerate().map(|(j, c)| mv_num(&format!("C{}", j + 1), c)).collect();
    if shape == "missing" {
        for var in &mut vars {
            for val in &mut var.values {
                if rng.chance(0.06) {
                    *val = None;
                }
            }
        }
    }

    let pw = d.b("pairwise");
    let pw_test = d.s("pairwise_test");
    let corr = d.s("correction");
    Built {
        table: TableSpec::Mv { vars },
        params: params(vec![
            ("pairwise", pw.into()),
            ("pairwise_test", pw_test.into()),
            ("correction", corr.into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
        ]),
        variant: format!(
            "{shape} ({})",
            if pw { format!("{pw_test}/{corr}") } else { "omnibus".into() }
        ),
    }
}
