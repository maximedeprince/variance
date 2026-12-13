//! Case generator for the analysis of covariance: parallel lines with covariates that differ
//! or not between the groups, lines that are not parallel, small, unbalanced or incomplete
//! groups, and the degenerate data (exact lines, covariate constant in a group or everywhere).

use crate::case::TableSpec;
use crate::generator::{Built, Draw, Factor, f_num, f_str, params, present};
use crate::rng::{Rng, round_dec, round_sig};

/// Factors for analysis of covariance cases.
pub(super) fn ancova_factors() -> Vec<Factor> {
    vec![
        f_str(
            "shape",
            &[
                "balanced",
                "separated",
                "interaction",
                "unbalanced",
                "shared",
                "missing",
                "ties",
                "offset",
                "large",
                "tiny",
                "close",
                "exact",
                "flat_group",
                "flat",
            ],
        ),
        f_num("groups", &[2.0, 3.0, 4.0, 5.0]),
        f_str("replicates", &["each", "mean"]),
        f_str("at", &["mean", "custom"]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
        f_str("comparisons", &["all", "control", "none"]),
        f_str(
            "mc_test",
            &[
                "tukey",
                "sidak",
                "bonferroni",
                "holm_sidak",
                "hochberg",
                "fisher",
                "fdr_bky",
                "fdr_bh",
                "fdr_by",
            ],
        ),
    ]
}

/// Number of points of a group.
fn group_size(rng: &mut Rng, shape: &str) -> usize {
    match shape {
        "tiny" => rng.range(2, 3),
        "large" => rng.range(80, 250),
        "unbalanced" => rng.range(2, 40),
        _ => rng.range(5, 25),
    }
}

/// Builds an XY table with one data set per group. Each group has its own rows (one point per
/// subject), except for the shape `shared`, where every row gives replicates of every group.
pub(super) fn ancova_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let k = d.f("groups") as usize;
    let spread = round_dec(2.0 + rng.uniform() * 18.0, 1);
    let (x0, y0) = if shape == "offset" {
        (rng.range(1, 9) as f64 * 1e6, rng.range(1, 9) as f64 * 1e7)
    } else {
        (round_dec(30.0 + 60.0 * rng.uniform(), 1), round_dec(200.0 * rng.normal(), 1))
    };
    let slope = *rng.pick(&[0.0, 0.4, 1.0, -2.5]);
    let noise = match shape {
        "exact" => 0.0,
        // Closer lines cannot be checked to 1e-9: neither program holds it in double precision
        // (see validation/DISCREPANCIES.md).
        "close" => 1e-4 * spread,
        _ => spread * (0.2 + 0.8 * rng.uniform()),
    };
    let round_x = |v: f64| match shape {
        "ties" | "exact" => round_dec(v, 0),
        _ => round_sig(v, 10),
    };
    let round_y = |v: f64| match shape {
        "ties" => round_dec(v, 0),
        // Lines through every point, with exact decimal values.
        "exact" => round_dec(v, 1),
        _ => round_sig(v, 12),
    };
    // The covariate, the height and the slope of each group.
    let mut x_col: Vec<Option<f64>> = Vec::new();
    let mut y: Vec<Vec<Vec<Option<f64>>>> = vec![Vec::new(); k];
    let shared: Vec<f64> =
        (0..group_size(rng, shape)).map(|_| round_x(x0 + spread * rng.normal())).collect();
    let reps = if shape == "shared" { rng.range(1, 3) } else { 1 };
    for g in 0..k {
        let shift = if shape == "separated" { 1.5 * spread * g as f64 } else { 0.0 };
        let height = round_dec(spread * 0.5 * rng.normal(), 1);
        let b = if shape == "interaction" { slope + rng.normal() } else { slope };
        let flat = shape == "flat" || (shape == "flat_group" && g == 0);
        let xs: Vec<f64> = if shape == "shared" {
            shared.clone()
        } else {
            let level = round_x(x0 + shift);
            (0..group_size(rng, shape))
                .map(|_| if flat { level } else { round_x(level + spread * rng.normal()) })
                .collect()
        };
        for &xv in &xs {
            let cells: Vec<Option<f64>> = (0..reps)
                .map(|_| {
                    let v = round_y(y0 + height + b * (xv - x0) + noise * rng.normal());
                    (!(shape == "missing" && rng.chance(0.12))).then_some(v)
                })
                .collect();
            if shape == "shared" {
                y[g].push(cells);
            } else {
                for (h, col) in y.iter_mut().enumerate() {
                    col.push(if h == g { cells.clone() } else { vec![None] });
                }
                let gone = shape == "missing" && rng.chance(0.08);
                x_col.push((!gone).then_some(xv));
            }
        }
    }
    if shape == "shared" {
        x_col = present(shared);
    }
    let comparisons = d.s("comparisons");
    let test = d.s("mc_test");
    let custom = d.s("at") == "custom";
    let variant = match comparisons {
        "none" => "no comparisons".to_string(),
        "control" if test == "tukey" => "control, sidak".to_string(),
        c => format!("{c}, {test}"),
    };
    Built {
        table: TableSpec::Xy { x: x_col, y, titles: Vec::new() },
        params: params(vec![
            ("replicates", d.s("replicates").into()),
            ("at", d.s("at").into()),
            ("at_value", if custom { round_sig(x0 + 0.5 * spread, 10) } else { 0.0 }.into()),
            ("confidence", d.f("confidence").into()),
            ("comparisons", comparisons.into()),
            ("control", (rng.range(0, k - 1) as f64).into()),
            ("mc_test", test.into()),
        ]),
        variant,
    }
}
