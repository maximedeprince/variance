//! Case generators for group tests, agreement, diagnostic accuracy, multiple testing,
//! nested designs, and three-way ANOVA.

use super::{column, round_like};
use crate::case::TableSpec;
use crate::generator::{
    Built, Draw, Factor, SHAPES, f_bool, f_num, f_str, group_size, loc_scale, params, present,
    values, with_missing,
};
use crate::rng::{Rng, round_dec, round_sig};

// ------------------------------------------------------------------ normality tests

/// Factors for normality and lognormality test cases.
pub(super) fn norm_factors() -> Vec<Factor> {
    vec![
        f_str("shape", SHAPES),
        f_bool("lognormal"),
        f_bool("likelihood"),
        f_str("tests", &["all", "all", "some"]),
        f_str("size", &["small", "medium", "medium", "large"]),
        f_num("alpha", &[0.05, 0.01, 0.1, 0.2]),
    ]
}

/// Builds a normality test case.
pub(super) fn norm_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let k = rng.range(1, 3);
    let (loc, scale) = loc_scale(rng, shape);
    let mut cols = Vec::new();
    for j in 0..k {
        let n = match (shape, d.s("size")) {
            ("tiny", _) => rng.range(2, 9),
            (_, "small") => rng.range(3, 12),
            (_, "large") => rng.range(90, 400),
            _ => group_size(rng, shape).max(5),
        };
        let v = values(rng, shape, n, loc + j as f64 * scale, scale);
        let mut c = if shape == "missing" { with_missing(rng, v, 0.2) } else { present(v) };
        if c.iter().all(Option::is_none) {
            c.push(Some(round_like(shape, loc)));
        }
        cols.push(c);
    }
    let mut on = [true; 4];
    if d.s("tests") == "some" {
        loop {
            for t in &mut on {
                *t = rng.chance(0.5);
            }
            if on.iter().any(|t| *t) {
                break;
            }
        }
    }
    let lognormal = d.b("lognormal");
    let normal = !(lognormal && rng.chance(0.3));
    let mut variant = if normal { "normal".to_string() } else { String::new() };
    if lognormal {
        variant.push_str(if normal { " + lognormal" } else { "lognormal" });
    }
    if d.b("likelihood") {
        variant.push_str(" + likelihood");
    }
    if d.s("tests") == "some" {
        variant.push_str(", some tests");
    }
    Built {
        table: column(cols),
        params: params(vec![
            ("normal", normal.into()),
            ("lognormal", lognormal.into()),
            ("likelihood", d.b("likelihood").into()),
            ("dagostino", on[0].into()),
            ("anderson", on[1].into()),
            ("shapiro", on[2].into()),
            ("ks", on[3].into()),
            ("alpha", d.f("alpha").into()),
        ]),
        variant,
    }
}

// ------------------------------------------------------------------ McNemar's test

/// Factors for McNemar paired-proportions cases.
pub(super) fn mcn_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["moderate", "small", "zeros", "large", "tiny", "balanced"]),
        f_str("test", &["exact", "chi"]),
        f_bool("continuity"),
        f_num("confidence", &[95.0, 90.0, 99.0]),
    ]
}

/// Builds a 2×2 McNemar contingency case.
pub(super) fn mcn_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let mean = match shape {
        "small" => 0.5 + rng.uniform() * 3.5,
        "large" => 500.0 + rng.uniform() * 4500.0,
        "tiny" => 0.3 + rng.uniform() * 1.2,
        _ => 5.0 + rng.uniform() * 45.0,
    };
    let cell = |rng: &mut Rng| {
        let m = mean * (0.3 + rng.uniform() * 1.4);
        rng.poisson(m) as f64
    };
    let (a, mut b, mut c, d0) = (cell(rng), cell(rng), cell(rng), cell(rng));
    match shape {
        "zeros" => match rng.range(0, 2) {
            0 => b = 0.0,
            1 => c = 0.0,
            _ => {
                b = 0.0;
                c = 0.0;
            }
        },
        "balanced" => c = b,
        _ => {}
    }
    let test = d.s("test");
    let variant = if test == "exact" {
        "exact".to_string()
    } else if d.b("continuity") {
        "chi-square (corrected)".to_string()
    } else {
        "chi-square".to_string()
    };
    Built {
        table: TableSpec::Contingency {
            counts: vec![vec![a, b], vec![c, d0]],
            rows: Vec::new(),
            titles: Vec::new(),
        },
        params: params(vec![
            ("test", test.into()),
            ("continuity", d.b("continuity").into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
        ]),
        variant,
    }
}

// ------------------------------------------------------------------ Bland-Altman

/// Factors for Bland-Altman method comparison cases.
pub(super) fn ba_factors() -> Vec<Factor> {
    vec![
        f_str("shape", SHAPES),
        f_str("calc", &["diff", "diff_ba", "ratio", "percent"]),
        f_num("limits", &[95.0, 90.0, 99.0, 80.0]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
    ]
}

/// Builds a Bland-Altman agreement case.
pub(super) fn ba_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, shape);
    let n = if shape == "tiny" { rng.range(2, 3) } else { group_size(rng, shape).max(2) };
    let truth = values(rng, shape, n, loc, scale);
    let bias = *rng.pick(&[0.0, 0.5, -1.0, 2.0]) * scale;
    let e1 = values(rng, shape, n, 0.0, scale * 0.3);
    let e2 = values(rng, shape, n, 0.0, scale * 0.3);
    let mut a: Vec<Option<f64>> =
        truth.iter().zip(&e1).map(|(t, e)| Some(round_like(shape, t + e))).collect();
    let mut b: Vec<Option<f64>> =
        truth.iter().zip(&e2).map(|(t, e)| Some(round_like(shape, t + bias + e))).collect();
    if shape == "constant" {
        // Constant differences: the SD of the bias is 0.
        b = a.iter().map(|v| v.map(|x| x + bias.round())).collect();
    }
    if shape == "missing" {
        for v in a.iter_mut().chain(b.iter_mut()) {
            if rng.chance(0.12) {
                *v = None;
            }
        }
    }
    Built {
        table: column(vec![a, b]),
        params: params(vec![
            ("a", 0.0.into()),
            ("b", 1.0.into()),
            ("calc", d.s("calc").into()),
            ("limits", d.f("limits").into()),
            ("confidence", d.f("confidence").into()),
        ]),
        variant: d.s("calc").into(),
    }
}

// ------------------------------------------------------------------ ROC curve

/// Factors for ROC curve cases.
pub(super) fn roc_factors() -> Vec<Factor> {
    vec![
        f_str("shape", SHAPES),
        f_str("direction", &["higher", "lower"]),
        f_str("auc_ci", &["score", "wald"]),
        f_str("ci_method", &["wilson", "exact"]),
        f_bool("percent"),
        f_num("confidence", &[95.0, 90.0, 99.0]),
        f_num("effect", &[0.0, 0.5, 1.0, 2.0, 4.0]),
    ]
}

/// Builds a two-column ROC curve case.
pub(super) fn roc_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, shape);
    let size =
        |rng: &mut Rng| if shape == "tiny" { rng.range(1, 3) } else { group_size(rng, shape) };
    let (nc, np) = (size(rng), size(rng));
    let shift = d.f("effect") * scale * if d.s("direction") == "lower" { -1.0 } else { 1.0 };
    let mut cols = Vec::new();
    for (n, l) in [(nc, loc), (np, loc + shift)] {
        let v = values(rng, shape, n, l, scale);
        let mut c = if shape == "missing" { with_missing(rng, v, 0.2) } else { present(v) };
        if c.iter().all(Option::is_none) {
            c.push(Some(round_like(shape, l)));
        }
        cols.push(c);
    }
    Built {
        table: column(cols),
        params: params(vec![
            ("controls", 0.0.into()),
            ("patients", 1.0.into()),
            ("direction", d.s("direction").into()),
            ("auc_ci", d.s("auc_ci").into()),
            ("ci_method", d.s("ci_method").into()),
            ("percent", d.b("percent").into()),
            ("confidence", d.f("confidence").into()),
        ]),
        variant: format!("{} CI, {} intervals", d.s("auc_ci"), d.s("ci_method")),
    }
}

// ------------------------------------------------------------------ fraction of total

/// Factors for fraction-of-total cases.
pub(super) fn frac_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["counts", "measures", "zeros", "extreme"]),
        f_str("divide_by", &["column", "row", "grand"]),
        f_bool("as_percent"),
        f_num("confidence", &[95.0, 90.0, 99.0]),
    ]
}

/// Builds a fraction-of-total case.
pub(super) fn frac_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (k, r) = (rng.range(1, 4), rng.range(2, 6));
    let cols: Vec<Vec<Option<f64>>> = (0..k)
        .map(|j| {
            (0..r)
                .map(|_| {
                    Some(match shape {
                        "measures" => round_sig(0.1 + 50.0 * rng.uniform(), 6),
                        "zeros" if j == 0 && rng.chance(0.5) => 0.0,
                        "zeros" => rng.range(0, 3) as f64,
                        "extreme" => rng.range(1_000_000, 900_000_000) as f64,
                        _ => rng.range(0, 100) as f64,
                    })
                })
                .collect()
        })
        .collect();
    Built {
        table: column(cols),
        params: params(vec![
            ("divide_by", d.s("divide_by").into()),
            ("as_percent", d.b("as_percent").into()),
            ("ci", true.into()),
            ("confidence", d.f("confidence").into()),
        ]),
        variant: format!("{} total", d.s("divide_by")),
    }
}

// ------------------------------------------------------------------ row statistics

/// Factors for row-statistics cases.
pub(super) fn rows_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "missing", "ties", "extreme", "single"]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
    ]
}

/// Builds a grouped-table row-statistics case.
pub(super) fn rows_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, if shape == "extreme" { "extreme" } else { "normal" });
    let (r, k) = (rng.range(2, 6), rng.range(1, 3));
    let reps = if shape == "single" { 1 } else { rng.range(1, 4) };
    let cells: Vec<Vec<Vec<Option<f64>>>> = (0..r)
        .map(|_| {
            (0..k)
                .map(|_| {
                    let v = values(
                        rng,
                        if shape == "ties" { "ties" } else { "normal" },
                        reps,
                        loc,
                        scale,
                    );
                    if shape == "missing" { with_missing(rng, v, 0.3) } else { present(v) }
                })
                .collect()
        })
        .collect();
    Built {
        table: TableSpec::Grouped { rows: Vec::new(), cells, titles: Vec::new() },
        params: params(vec![("scope", "row".into()), ("confidence", d.f("confidence").into())]),
        variant: "entire row".into(),
    }
}

// ------------------------------------------------------------------ outliers

/// Factors for outlier-detection cases.
pub(super) fn out_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["normal", "one", "two", "ties", "extreme", "tiny"]),
        f_str("method", &["rout", "grubbs", "iterative"]),
        f_num("alpha", &[0.05, 0.01, 0.2]),
        f_num("q", &[1.0, 5.0, 0.1]),
    ]
}

/// Builds an outlier-detection case with optional planted extreme observations.
pub(super) fn out_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, if shape == "extreme" { "extreme" } else { "normal" });
    let k = rng.range(1, 3);
    let cols: Vec<Vec<Option<f64>>> = (0..k)
        .map(|_| {
            let n = if shape == "tiny" { rng.range(3, 5) } else { rng.range(6, 30) };
            let mut v = values(rng, if shape == "ties" { "ties" } else { "normal" }, n, loc, scale);
            let planted = match shape {
                "one" => 1,
                "two" => 2,
                _ => usize::from(rng.chance(0.3)),
            };
            for _ in 0..planted {
                let i = rng.range(0, n - 1);
                let far = *rng.pick(&[3.0, 5.0, 10.0, -6.0]);
                v[i] = round_sig(loc + far * scale, 10);
            }
            present(v)
        })
        .collect();
    Built {
        table: column(cols),
        params: params(vec![
            ("method", d.s("method").into()),
            ("alpha", d.f("alpha").into()),
            ("q", d.f("q").into()),
        ]),
        variant: d.s("method").to_string(),
    }
}

// ------------------------------------------------------------------ P value stack

/// Factors for P-value stack adjustment cases.
pub(super) fn pst_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["mixed", "null", "strong", "ties"]),
        f_str(
            "approach",
            &[
                "fdr_bky",
                "fdr_bh",
                "fdr_by",
                "bonferroni",
                "sidak",
                "holm",
                "holm_sidak",
                "hochberg",
            ],
        ),
        f_num("q", &[5.0, 1.0, 10.0, 20.0]),
    ]
}

/// Builds a P-value stack case.
pub(super) fn pst_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let m = rng.range(3, 40);
    let pv: Vec<Option<f64>> = (0..m)
        .map(|_| {
            let u = rng.uniform();
            let p = match shape {
                "null" => u,
                "strong" => u.powi(6),
                "ties" => round_dec(u, 2),
                _ => {
                    if rng.chance(0.4) {
                        u.powi(4) * 0.05
                    } else {
                        u
                    }
                }
            };
            Some(round_sig(p.clamp(1e-12, 1.0), 6))
        })
        .collect();
    Built {
        table: column(vec![pv]),
        params: params(vec![("approach", d.s("approach").into()), ("q", d.f("q").into())]),
        variant: d.s("approach").to_string(),
    }
}

// ------------------------------------------------------------------ observed vs expected

/// Factors for observed-vs-expected goodness-of-fit cases.
pub(super) fn exp_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["fit", "misfit", "small"]),
        f_num("categories", &[2.0, 2.0, 3.0, 4.0, 6.0]),
        f_str("expected_as", &["percent", "counts"]),
        f_str("test", &["auto", "chi", "binomial"]),
    ]
}

/// Builds an observed-vs-expected frequency case.
pub(super) fn exp_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let k = d.f("categories") as usize;
    let weights: Vec<f64> = (0..k).map(|_| rng.range(1, 9) as f64).collect();
    let total: f64 =
        if shape == "small" { rng.range(5, 20) as f64 } else { rng.range(50, 900) as f64 };
    let sw: f64 = weights.iter().sum();
    let obs: Vec<Option<f64>> = weights
        .iter()
        .map(|w| {
            let e = total * w / sw;
            let tilt = if shape == "misfit" { 1.0 + 0.4 * (rng.uniform() - 0.5) } else { 1.0 };
            Some((e * tilt + e.sqrt() * rng.normal()).round().max(0.0))
        })
        .collect();
    let n_obs: f64 = obs.iter().flatten().sum();
    // Expected values as weights (percent) or as counts summing to the observed total.
    let expected: Vec<String> = if d.s("expected_as") == "counts" {
        weights.iter().map(|w| format!("{}", round_sig(n_obs * w / sw, 8))).collect()
    } else {
        weights.iter().map(|w| format!("{w}")).collect()
    };
    let test = if k == 2 {
        d.s("test")
    } else if d.s("test") == "binomial" {
        "chi"
    } else {
        d.s("test")
    };
    Built {
        table: column(vec![obs]),
        params: params(vec![
            ("expected", expected.join(", ").into()),
            ("expected_as", d.s("expected_as").into()),
            ("test", test.into()),
        ]),
        variant: format!("{k} categories, {test}"),
    }
}

// ------------------------------------------------------------------ nested t test and ANOVA

/// Factors shared by nested t-test and nested one-way ANOVA cases.
pub(super) fn nest_factors() -> Vec<Factor> {
    vec![
        f_str(
            "shape",
            &["normal", "heavy", "ties", "missing", "tiny", "extreme", "zero_units", "no_within"],
        ),
        f_str("zero_variance", &["keep", "remove", "nobound"]),
        f_str("tail", &["two", "greater", "less"]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
        f_str("effect", &["none", "small", "large"]),
    ]
}

/// Builds a two-group nested t-test case.
pub(super) fn nest_t_build(rng: &mut Rng, d: &Draw) -> Built {
    nest_build(rng, d, 2)
}

/// Builds a three- or four-group nested one-way ANOVA case.
pub(super) fn nest_anova_build(rng: &mut Rng, d: &Draw) -> Built {
    let g = rng.range(3, 4);
    nest_build(rng, d, g)
}

/// Groups of experimental units (subcolumns), each with technical replicates: a group effect,
/// a random unit effect and a replicate error.
fn nest_build(rng: &mut Rng, d: &Draw, g: usize) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, if shape == "extreme" { "extreme" } else { "normal" });
    let unit_sd = match shape {
        "zero_units" => 0.0,
        _ => scale * *rng.pick(&[0.5, 1.0, 2.0]),
    };
    let step = match d.s("effect") {
        "small" => 0.5 * scale,
        "large" => 3.0 * scale,
        _ => 0.0,
    };
    let mut groups = Vec::new();
    for j in 0..g {
        let units = if shape == "tiny" { 2 } else { rng.range(2, 6) };
        let mut gu = Vec::new();
        for _ in 0..units {
            let reps = match shape {
                "tiny" => rng.range(1, 2),
                "no_within" => 1,
                _ => rng.range(1, 5),
            };
            let center = loc + step * j as f64 + unit_sd * rng.normal();
            let v: Vec<Option<f64>> = (0..reps)
                .map(|_| {
                    let e = if shape == "heavy" { rng.student_t(1.5) } else { rng.normal() };
                    let x = center + scale * e;
                    if shape == "missing" && rng.chance(0.15) {
                        None
                    } else if shape == "ties" {
                        Some(round_dec(x, 0))
                    } else {
                        Some(round_sig(x, 10))
                    }
                })
                .collect();
            gu.push(v);
        }
        groups.push(gu);
    }
    let mode = d.s("zero_variance");
    Built {
        table: TableSpec::Nested { groups, titles: Vec::new() },
        params: params(vec![
            ("zero_variance", mode.into()),
            ("tail", d.s("tail").into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
            ("comparisons", "none".into()),
        ]),
        variant: format!("{g} groups, {mode}"),
    }
}

// ------------------------------------------------------------------ three-way ANOVA

/// Factors for three-way ANOVA cases.
pub(super) fn a3_factors() -> Vec<Factor> {
    vec![
        f_str(
            "shape",
            &[
                "normal",
                "ties",
                "missing",
                "tiny",
                "unbalanced",
                "constant",
                "extreme",
                "signs",
                "heavy",
            ],
        ),
        f_num("b_levels", &[2.0, 2.0, 3.0]),
        f_num("c_levels", &[2.0, 2.0, 3.0]),
        f_str("model", &["full", "full", "main"]),
        f_str(
            "comparisons",
            &["none", "all", "control", "one_factor", "below", "rows", "rows_control"],
        ),
        f_str(
            "mc_test",
            &[
                "tukey",
                "sidak",
                "bonferroni",
                "holm_sidak",
                "hochberg",
                "dunnett",
                "fisher",
                "fdr_bky",
                "fdr_bh",
            ],
        ),
        f_str("rm", &["none", "none", "none", "a", "b", "c"]),
        f_str("consolidate", &["none", "none", "b", "c"]),
        f_num("confidence", &[95.0, 90.0]),
    ]
}

/// Grouped table of a three-way design: rows = levels of A, data sets = levels of B nested in
/// the levels of C (B1C1, B2C1, …, B1C2…), replicates in subcolumns. With a matched factor,
/// a subject is a subcolumn within the levels of the other factors, with its own effect.
pub(super) fn a3_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, shape);
    let bl = d.f("b_levels") as usize;
    let mut cl = d.f("c_levels") as usize;
    if bl == 3 && cl == 3 {
        cl = 2;
    }
    let a = if shape == "tiny" { 2 } else { rng.range(2, 3) };
    let rm = d.s("rm");
    let reps = match shape {
        "tiny" => rng.range(1, 2),
        _ => rng.range(2, 4),
    };
    let ea: Vec<f64> = (0..a).map(|_| *rng.pick(&[0.0, 1.0, 2.0]) * scale).collect();
    let eb: Vec<f64> = (0..bl).map(|_| *rng.pick(&[0.0, 1.0]) * scale).collect();
    let ec: Vec<f64> = (0..cl).map(|_| *rng.pick(&[0.0, 1.5]) * scale).collect();
    let subject_sd = scale * *rng.pick(&[0.5, 1.0, 2.0]);
    let mut subjects: std::collections::BTreeMap<(usize, usize, usize, usize), f64> =
        std::collections::BTreeMap::new();
    let mut cells = Vec::new();
    for i in 0..a {
        let mut row = Vec::new();
        for dset in 0..bl * cl {
            let (b, c) = (dset % bl, dset / bl);
            let n = if shape == "unbalanced" && rm == "none" { rng.range(1, 6) } else { reps };
            let inter = if rng.chance(0.25) { scale } else { 0.0 };
            let mut v = values(rng, shape, n, loc + ea[i] + eb[b] + ec[c] + inter, scale);
            if rm != "none" && shape != "constant" {
                for (s, x) in v.iter_mut().enumerate() {
                    let key = (
                        if rm == "a" { usize::MAX } else { i },
                        if rm == "b" { usize::MAX } else { b },
                        if rm == "c" { usize::MAX } else { c },
                        s,
                    );
                    let u = *subjects.entry(key).or_insert_with(|| subject_sd * rng.normal());
                    *x = match shape {
                        "ties" | "signs" => round_dec(*x + u, 0),
                        _ => round_sig(*x + u, 10),
                    };
                }
            }
            let mut c = present(v);
            if shape == "missing" && c.len() > 1 && rng.chance(0.6) {
                let drop = rng.range(0, c.len() - 1);
                c[drop] = None;
            }
            row.push(c);
        }
        cells.push(row);
    }
    let titles: Vec<String> =
        (0..bl * cl).map(|dset| format!("B{}C{}", dset % bl + 1, dset / bl + 1)).collect();
    let comparisons = d.s("comparisons");
    let full = d.s("model") == "full";
    let mut variant =
        format!("{a}×{bl}×{cl}, {}", if full { "full model" } else { "main effects" });
    if rm != "none" {
        variant.push_str(&format!(", matched {}", rm.to_uppercase()));
    }
    if comparisons != "none" {
        variant.push_str(&format!(" + {} ({comparisons})", d.s("mc_test")));
    }
    if d.s("consolidate") != "none" {
        variant.push_str(&format!(", consolidate {}", d.s("consolidate")));
    }
    Built {
        table: TableSpec::Grouped { rows: Vec::new(), cells, titles },
        params: params(vec![
            ("b_levels", (bl as f64).into()),
            ("interaction", full.into()),
            ("rm_a", (rm == "a").into()),
            ("rm_b", (rm == "b").into()),
            ("rm_c", (rm == "c").into()),
            ("a_name", "Factor A".into()),
            ("b_name", "Factor B".into()),
            ("c_name", "Factor C".into()),
            ("subject_name", "Subject".into()),
            ("comparisons", comparisons.into()),
            ("control_row", 2.0.into()),
            ("mc_test", d.s("mc_test").into()),
            ("consolidate", d.s("consolidate").into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
        ]),
        variant,
    }
}

// ------------------------------------------------------------------ row-by-row t tests

/// Factors for row-by-row multiple t-test cases.
pub(super) fn mt_factors() -> Vec<Factor> {
    vec![
        f_str(
            "shape",
            &[
                "normal",
                "ties",
                "missing",
                "tiny",
                "unbalanced",
                "constant",
                "extreme",
                "heavy",
                "skewed",
            ],
        ),
        f_str("design", &["unpaired", "unpaired", "paired"]),
        f_str("test", &["welch", "pooled", "student", "mann_whitney"]),
        f_str(
            "correction",
            &[
                "fdr_bky",
                "fdr_bh",
                "fdr_by",
                "holm_sidak",
                "hochberg",
                "sidak",
                "bonferroni",
                "none",
            ],
        ),
        f_num("q", &[1.0, 5.0, 10.0]),
        f_num("datasets", &[2.0, 2.0, 3.0]),
    ]
}

/// Grouped table: one row per variable, two (or three) data sets, replicates in subcolumns.
/// Each row has its own level and spread; some rows differ between the groups. Paired data
/// share a subject effect per replicate.
pub(super) fn mt_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let rows = if shape == "tiny" { rng.range(2, 5) } else { rng.range(3, 30) };
    let k = d.f("datasets") as usize;
    let paired = d.s("design") == "paired";
    let reps = match shape {
        "tiny" => rng.range(2, 3),
        _ => rng.range(3, 6),
    };
    let mut cells = Vec::new();
    for _ in 0..rows {
        let (loc, scale) = loc_scale(rng, shape);
        let effect = if rng.chance(0.4) { *rng.pick(&[1.0, 2.0, 4.0]) * scale } else { 0.0 };
        let subj: Vec<f64> = (0..reps).map(|_| scale * rng.normal()).collect();
        let mut row = Vec::new();
        for j in 0..k {
            let n = if shape == "unbalanced" && !paired { rng.range(2, 7) } else { reps };
            let shift = if j == k - 1 { effect } else { 0.0 };
            let mut v = values(rng, shape, n, loc + shift, scale);
            if paired && shape != "constant" {
                for (s, x) in v.iter_mut().enumerate() {
                    *x = round_like(shape, *x + subj[s.min(reps - 1)]);
                }
            }
            let mut c = present(v);
            if shape == "missing" && rng.chance(0.5) {
                let drop = rng.range(0, c.len() - 1);
                c[drop] = None;
            }
            row.push(c);
        }
        cells.push(row);
    }
    let names: Vec<String> = (0..rows).map(|i| format!("Gene {}", i + 1)).collect();
    let b = (k - 1) as f64;
    let test = if paired { "welch" } else { d.s("test") };
    Built {
        table: TableSpec::Grouped { rows: names, cells, titles: Vec::new() },
        params: params(vec![
            ("a", 0.0.into()),
            ("b", b.into()),
            ("design", d.s("design").into()),
            ("test", test.into()),
            ("correction", d.s("correction").into()),
            ("q", d.f("q").into()),
        ]),
        variant: format!(
            "{}, {}",
            if paired { "paired".to_string() } else { test.to_string() },
            d.s("correction")
        ),
    }
}
