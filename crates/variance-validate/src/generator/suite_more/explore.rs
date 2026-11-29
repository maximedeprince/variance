//! Case generators for exploratory, distribution, curve-area, and clustering analyses:
//! frequency distribution, area under curve, PCA, hierarchical clustering, and k-means.

use super::column;
use crate::case::{MvVar, TableSpec};
use crate::generator::{
    Built, Draw, Factor, f_bool, f_num, f_str, loc_scale, params, present, values,
};
use crate::rng::{Rng, round_sig};

// ------------------------------------------------------------------ frequency distribution

/// Factors for frequency-distribution cases.
pub(super) fn freq_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "ties", "skewed", "extreme", "tiny", "signs"]),
        f_str("bins", &["auto", "auto", "width", "none"]),
        f_str("output", &["counts", "fractions", "percent"]),
        f_bool("cumulative"),
        f_bool("first"),
    ]
}

/// Builds a frequency-distribution case.
pub(super) fn freq_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, shape);
    let k = rng.range(1, 3);
    let cols: Vec<Vec<Option<f64>>> = (0..k)
        .map(|_| {
            let n = if shape == "tiny" { rng.range(2, 4) } else { rng.range(8, 60) };
            present(values(rng, shape, n, loc, scale))
        })
        .collect();
    let width = scale * *rng.pick(&[0.1, 0.25, 0.5, 1.0, 2.5]);
    let lo = cols.iter().flatten().flatten().fold(f64::INFINITY, |m, v| m.min(*v));
    // A first center below the automatic one (the values stay counted).
    let first = if d.b("first") { format!("{}", round_sig(lo - width, 10)) } else { String::new() };
    Built {
        table: column(cols),
        params: params(vec![
            ("bins", d.s("bins").into()),
            ("width", round_sig(width, 6).into()),
            ("first", first.into()),
            ("output", d.s("output").into()),
            ("cumulative", d.b("cumulative").into()),
        ]),
        variant: format!("{} bins", d.s("bins")),
    }
}

// ------------------------------------------------------------------ area under curve

/// Factors for area-under-curve cases.
pub(super) fn auc_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "missing", "replicates", "unsorted", "flat", "tiny"]),
        f_str("baseline", &["value", "first", "last"]),
        f_num("n", &[1.0, 3.0, 4.0]),
        f_num("min_height", &[10.0, 0.0, 50.0]),
        f_num("min_points", &[1.0, 2.0, 3.0]),
        f_bool("below"),
    ]
}

/// Builds an area-under-curve case.
pub(super) fn auc_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let n = if shape == "tiny" { rng.range(2, 4) } else { rng.range(6, 24) };
    let reps = if shape == "replicates" { rng.range(2, 3) } else { 1 };
    let k = rng.range(1, 2);
    let mut x: Vec<f64> =
        (0..n).map(|i| round_sig(i as f64 * 0.5 + 0.1 * rng.uniform(), 6)).collect();
    if shape == "unsorted" {
        for i in (1..n).rev() {
            let j = rng.range(0, i);
            x.swap(i, j);
        }
    }
    let level = *rng.pick(&[0.0, 5.0, -3.0]);
    let y: Vec<Vec<Vec<Option<f64>>>> = (0..k)
        .map(|_| {
            let (c1, c2) = (rng.uniform() * n as f64 * 0.5, rng.uniform() * n as f64 * 0.5);
            x.iter()
                .map(|&xi| {
                    (0..reps)
                        .map(|_| {
                            let v = if shape == "flat" {
                                level
                            } else {
                                level + 20.0 * (-(xi - c1).powi(2)).exp()
                                    - 12.0 * (-(xi - c2).powi(2) / 2.0).exp()
                                    + 2.0 * rng.normal()
                            };
                            if shape == "missing" && rng.chance(0.15) {
                                None
                            } else {
                                Some(round_sig(v, 8))
                            }
                        })
                        .collect()
                })
                .collect()
        })
        .collect();
    Built {
        table: TableSpec::Xy { x: present(x), y, titles: Vec::new() },
        params: params(vec![
            ("baseline", d.s("baseline").into()),
            ("value", level.into()),
            ("n", d.f("n").into()),
            ("min_height", d.f("min_height").into()),
            ("min_points", d.f("min_points").into()),
            ("below", d.b("below").into()),
        ]),
        variant: format!("baseline {}", d.s("baseline")),
    }
}

// ------------------------------------------------------------------ principal component analysis

/// Factors for principal-component-analysis cases.
pub(super) fn pca_factors() -> Vec<Factor> {
    vec![
        f_str(
            "shape",
            &["normal", "skewed", "ties", "missing", "tiny", "extreme", "heavy", "constant"],
        ),
        f_str("method", &["standardize", "center"]),
        f_str("selection", &["kaiser", "threshold", "fixed", "variance", "parallel"]),
        f_num("variables", &[2.0, 3.0, 4.0, 6.0]),
    ]
}

/// Builds a PCA case with latent two-factor structure.
pub(super) fn pca_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let p = d.f("variables") as usize;
    let n = if shape == "tiny" { rng.range(p.max(3), p + 3) } else { rng.range(10, 100) };
    let loads: Vec<(f64, f64)> = (0..p).map(|_| (rng.normal(), rng.normal() * 0.6)).collect();
    let scale: Vec<f64> = (0..p).map(|_| round_sig(0.5 + rng.uniform() * 20.0, 3)).collect();
    let mut cols: Vec<Vec<Option<f64>>> = vec![Vec::with_capacity(n); p];
    for _ in 0..n {
        let (f1, f2) = (rng.normal(), rng.normal());
        for j in 0..p {
            let e = if shape == "heavy" { rng.student_t(2.0) } else { rng.normal() };
            let mut v = scale[j] * (loads[j].0 * f1 + loads[j].1 * f2 + 0.7 * e) + 10.0 * j as f64;
            v = match shape {
                "skewed" => round_sig((v / scale[j] / 3.0).exp(), 8),
                "ties" => v.round(),
                _ => round_sig(v, 8),
            };
            cols[j].push(Some(v));
        }
    }
    if shape == "missing" {
        for c in &mut cols {
            for v in c.iter_mut() {
                if rng.chance(0.08) {
                    *v = None;
                }
            }
        }
    }
    if shape == "constant" {
        cols[p - 1] = vec![Some(5.0); n];
    }
    if shape == "extreme" {
        let offset = rng.chance(0.5);
        cols[0] = cols[0]
            .iter()
            .map(|v| v.map(|x| if offset { round_sig(1e9 + x, 15) } else { x * 1e-8 }))
            .collect();
    }
    let names = ["Age", "Weight", "Height", "Time", "Dose", "Score"];
    let vars: Vec<MvVar> = cols
        .into_iter()
        .enumerate()
        .map(|(j, c)| MvVar {
            name: names[j].into(),
            values: c,
            labels: Vec::new(),
            levels: Vec::new(),
        })
        .collect();
    let selection = d.s("selection");
    let threshold = match selection {
        "threshold" => 0.8,
        "fixed" => 2.0,
        "variance" => 80.0,
        _ => 1.0,
    };
    Built {
        table: TableSpec::Mv { vars },
        params: params(vec![
            ("variables", "".into()),
            ("dependent", "".into()),
            ("method", d.s("method").into()),
            ("selection", selection.into()),
            ("threshold", threshold.into()),
            ("simulations", 200.0.into()),
            ("percentile", 95.0.into()),
            ("seed", 1.0.into()),
        ]),
        variant: format!("{}, {}", d.s("method"), selection),
    }
}

// ------------------------------------------------------------------ hierarchical clustering

/// Factors for hierarchical-clustering cases.
pub(super) fn hc_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "clusters", "missing", "duplicate", "extreme", "tiny"]),
        f_str("direction", &["rows", "rows", "columns"]),
        f_str("scaling", &["standardize", "center", "none"]),
        f_str(
            "distance",
            &["euclidean", "euclidean", "manhattan", "pearson", "cosine", "minkowski"],
        ),
        f_str(
            "linkage",
            &[
                "complete",
                "single",
                "simple_average",
                "centroid",
                "median",
                "group_average",
                "ward",
            ],
        ),
        f_num("k", &[1.0, 2.0, 3.0, 4.0]),
        f_num("variables", &[3.0, 4.0, 5.0]),
    ]
}

/// Multiple-variables table of continuous variables (values to 6 significant digits, so that
/// distances do not tie), optionally grouped around separated centers, with a missing value,
/// a duplicated row, a variable near 1e9 or of order 1e-8.
pub(super) fn hc_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let p = d.f("variables") as usize;
    // Variables clustered over 2 to 4 rows: standardized columns of so few values coincide
    // (ties of distances, whose order decides the tree).
    let by_columns = d.s("direction") == "columns";
    let n = if shape == "tiny" && !by_columns { rng.range(2, 4) } else { rng.range(6, 30) };
    let centers: Vec<Vec<f64>> =
        (0..3).map(|_| (0..p).map(|_| 6.0 * rng.normal()).collect()).collect();
    let scales: Vec<f64> = (0..p).map(|_| round_sig(0.5 + 3.0 * rng.uniform(), 3)).collect();
    let mut cols: Vec<Vec<Option<f64>>> = vec![Vec::with_capacity(n); p];
    for i in 0..n {
        let c = &centers[i % 3];
        for j in 0..p {
            let base = if shape == "clusters" { c[j] + rng.normal() } else { 3.0 * rng.normal() };
            cols[j].push(Some(round_sig(scales[j] * base + 10.0 * j as f64, 6)));
        }
    }
    if shape == "missing" {
        let (i, j) = (rng.range(0, n - 1), rng.range(0, p - 1));
        cols[j][i] = None;
    }
    if shape == "duplicate" && n > 2 {
        for c in &mut cols {
            c[n - 1] = c[0];
        }
    }
    // A variable near 1e9 left unscaled makes every correlation or cosine between rows equal
    // to 1 up to rounding: such distances are rounding noise for any program (DISCREPANCIES.md), so
    // that variable is then of order 1e-8 instead.
    let angular = matches!(d.s("distance"), "pearson" | "cosine") && !by_columns;
    if shape == "extreme" {
        let offset = rng.chance(0.5) && !(angular && d.s("scaling") == "none");
        cols[0] = cols[0]
            .iter()
            .map(|v| v.map(|x| if offset { round_sig(1e9 + x, 15) } else { x * 1e-8 }))
            .collect();
    }
    let names = ["Age", "Weight", "Height", "Dose", "Score"];
    let vars: Vec<MvVar> = cols
        .into_iter()
        .enumerate()
        .map(|(j, c)| MvVar {
            name: names[j].into(),
            values: c,
            labels: Vec::new(),
            levels: Vec::new(),
        })
        .collect();
    Built {
        table: TableSpec::Mv { vars },
        params: params(vec![
            ("variables", serde_json::Value::Array(Vec::new())),
            ("direction", d.s("direction").into()),
            ("scaling", d.s("scaling").into()),
            ("distance", d.s("distance").into()),
            ("linkage", d.s("linkage").into()),
            ("k", d.f("k").into()),
        ]),
        variant: format!(
            "{} of {}, {}, {}",
            d.s("linkage"),
            d.s("direction"),
            d.s("distance"),
            d.s("scaling")
        ),
    }
}

// ------------------------------------------------------------------ k-means

/// Factors for k-means clustering cases.
pub(super) fn km_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "unequal", "extreme", "duplicates"]),
        f_num("blobs", &[2.0, 3.0, 4.0]),
        f_str("algorithm", &["hartigan", "lloyd", "macqueen"]),
        f_str("scaling", &["standardize", "center", "none"]),
        f_num("variables", &[2.0, 3.0, 4.0]),
        f_str("k", &["true", "true", "one"]),
    ]
}

/// Well-separated groups (centers 12 SD apart or more, so that the partition minimizing the
/// within-group sum of squares is unique and every start of 100 reaches it), of equal or
/// unequal sizes, with a variable near 1e9 or of order 1e-8, or repeated rows.
pub(super) fn km_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let g = d.f("blobs") as usize;
    let p = d.f("variables") as usize;
    let sizes: Vec<usize> = (0..g)
        .map(|_| if shape == "unequal" { rng.range(3, 15) } else { rng.range(5, 8) })
        .collect();
    let centers: Vec<Vec<f64>> = (0..g)
        .map(|c| (0..p).map(|j| if j == c % p { 12.0 * (c / p + 1) as f64 } else { 0.0 }).collect())
        .collect();
    let mut cols: Vec<Vec<Option<f64>>> = vec![Vec::new(); p];
    for (c, &n) in sizes.iter().enumerate() {
        for _ in 0..n {
            for j in 0..p {
                cols[j].push(Some(round_sig(centers[c][j] + rng.normal() + 5.0 * j as f64, 6)));
            }
        }
    }
    let n: usize = sizes.iter().sum();
    // Rows shuffled (the groups are not in table order).
    for i in (1..n).rev() {
        let k = rng.range(0, i);
        for c in &mut cols {
            c.swap(i, k);
        }
    }
    if shape == "duplicates" {
        for c in &mut cols {
            c[n - 1] = c[0];
        }
    }
    if shape == "extreme" {
        let offset = rng.chance(0.5);
        cols[0] = cols[0]
            .iter()
            .map(|v| v.map(|x| if offset { round_sig(1e9 + x, 15) } else { x * 1e-8 }))
            .collect();
    }
    let names = ["Age", "Weight", "Height", "Dose"];
    let vars: Vec<MvVar> = cols
        .into_iter()
        .enumerate()
        .map(|(j, c)| MvVar {
            name: names[j].into(),
            values: c,
            labels: Vec::new(),
            levels: Vec::new(),
        })
        .collect();
    // Unscaled (or only centered), a variable of order 1e-8 carries no weight and the groups it
    // separates merge; near 1e9 unscaled, the centroids are rounded near 1e9: standardized.
    let scaling = if shape == "extreme" { "standardize" } else { d.s("scaling") };
    let k = if d.s("k") == "one" { 1.0 } else { g as f64 };
    Built {
        table: TableSpec::Mv { vars },
        params: params(vec![
            ("variables", serde_json::Value::Array(Vec::new())),
            ("scaling", scaling.into()),
            ("k", k.into()),
            ("k_max", 2.0.into()),
            ("algorithm", d.s("algorithm").into()),
            ("max_iter", 100.0.into()),
            ("starts", 100.0.into()),
            ("seed", 1.0.into()),
        ]),
        variant: format!("{} groups, k = {k}, {}, {scaling}", g, d.s("algorithm")),
    }
}
