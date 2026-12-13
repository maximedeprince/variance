//! Generators of the core analyses: descriptive statistics, t tests and their nonparametric
//! counterparts, one-sample tests, one- and two-way ANOVA, correlation, simple linear
//! regression, contingency tables, survival curves.

use super::{
    Built, Draw, Factor, Generator, SHAPES, f_bool, f_num, f_str, group_size, loc_scale, params,
    present, values, with_missing,
};
use crate::case::{SurvGroup, TableSpec};
use crate::rng::{Rng, round_dec, round_sig};
use serde_json::Value;

/// Generators of the core suite.
pub fn generators() -> Vec<Generator> {
    vec![
        Generator {
            analysis: "descriptive",
            weight: 8.0,
            factors: desc_factors,
            build: desc_build,
        },
        Generator { analysis: "ttest", weight: 18.0, factors: ttest_factors, build: ttest_build },
        Generator { analysis: "one_sample", weight: 8.0, factors: one_factors, build: one_build },
        Generator {
            analysis: "anova1",
            weight: 18.0,
            factors: anova1_factors,
            build: anova1_build,
        },
        Generator {
            analysis: "anova2",
            weight: 10.0,
            factors: anova2_factors,
            build: anova2_build,
        },
        Generator {
            analysis: "correlation",
            weight: 8.0,
            factors: corr_factors,
            build: corr_build,
        },
        Generator {
            analysis: "linear",
            weight: 10.0,
            factors: linear_factors,
            build: linear_build,
        },
        Generator {
            analysis: "contingency",
            weight: 10.0,
            factors: cont_factors,
            build: cont_build,
        },
        Generator { analysis: "survival", weight: 10.0, factors: surv_factors, build: surv_build },
    ]
}

/// Shorthand for a column table without explicit column titles.
fn column(cols: Vec<Vec<Option<f64>>>) -> TableSpec {
    TableSpec::Column { columns: cols, titles: Vec::new() }
}

/// Rounds a derived value like the generated ones of its shape.
fn round_like(shape: &str, v: f64) -> f64 {
    match shape {
        "ties" | "signs" | "constant" => round_dec(v, 0),
        _ => round_sig(v, 10),
    }
}

// ------------------------------------------------------------------ descriptive

/// Factors for descriptive-statistics cases.
fn desc_factors() -> Vec<Factor> {
    vec![f_str("shape", SHAPES), f_bool("percentiles"), f_num("confidence", &[95.0, 90.0, 99.0])]
}

/// Builds a descriptive-statistics case.
fn desc_build(rng: &mut Rng, d: &Draw) -> Built {
    let k = rng.range(1, 3);
    let (loc, scale) = loc_scale(rng, &d.shape);
    let mut cols = Vec::new();
    for j in 0..k {
        let n = if d.shape == "tiny" { rng.range(1, 3) } else { group_size(rng, &d.shape) };
        let v = values(rng, &d.shape, n, loc + j as f64 * scale, scale);
        let mut c = if d.shape == "missing" { with_missing(rng, v, 0.2) } else { present(v) };
        if c.iter().all(Option::is_none) {
            c.push(Some(round_like(&d.shape, loc)));
        }
        cols.push(c);
    }
    Built {
        table: column(cols),
        params: params(vec![
            ("basic", true.into()),
            ("ci", true.into()),
            ("advanced", true.into()),
            ("percentiles", d.b("percentiles").into()),
            ("confidence", d.f("confidence").into()),
        ]),
        variant: if d.b("percentiles") { "with 10th/90th percentiles" } else { "standard" }.into(),
    }
}

// ------------------------------------------------------------------ t tests

/// Factors for two-group comparison cases.
fn ttest_factors() -> Vec<Factor> {
    vec![
        f_str("shape", SHAPES),
        f_str("design", &["unpaired", "paired"]),
        f_str("distribution", &["normal", "lognormal", "nonparametric"]),
        f_str("variances", &["equal", "welch"]),
        f_str("nonparam", &["mann_whitney", "ks"]),
        f_bool("pratt"),
        f_str("tail", &["two", "greater", "less"]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
        f_str("equivalence", &["off", "on"]),
    ]
}

/// Human-readable variant label for a drawn two-group comparison.
fn ttest_variant(d: &Draw) -> String {
    let paired = d.s("design") == "paired";
    match (d.s("distribution"), paired) {
        ("nonparametric", true) => {
            if d.b("pratt") { "Wilcoxon (Pratt)" } else { "Wilcoxon" }.into()
        }
        ("nonparametric", false) => {
            if d.s("nonparam") == "ks" { "Kolmogorov-Smirnov" } else { "Mann-Whitney" }.into()
        }
        ("lognormal", true) => "ratio paired t".into(),
        ("lognormal", false) => {
            if d.s("variances") == "welch" { "lognormal Welch" } else { "lognormal t" }.into()
        }
        (_, true) => "paired t".into(),
        _ => if d.s("variances") == "welch" { "Welch" } else { "unpaired t" }.into(),
    }
}

/// Builds a two-group comparison case.
fn ttest_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, shape);
    let effect = *rng.pick(&[0.0, 0.3, 1.0, 3.0, 8.0, -0.3, -1.0, -3.0, -8.0]) * scale;
    let (a, b) = if d.s("design") == "paired" {
        let n = group_size(rng, shape);
        let a = values(rng, shape, n, loc, scale);
        let noise = values(rng, shape, n, 0.0, scale * 0.7);
        let b: Vec<f64> =
            a.iter().zip(&noise).map(|(x, e)| round_like(shape, x + effect + e)).collect();
        let (mut a, mut b) = (present(a), present(b));
        if shape == "missing" {
            for i in 0..n {
                if rng.chance(0.15) {
                    if rng.chance(0.5) { a[i] = None } else { b[i] = None }
                }
            }
        }
        (a, b)
    } else {
        let (na, nb) = (group_size(rng, shape), group_size(rng, shape));
        let sb = if shape == "unbalanced" { scale * 3.0 } else { scale };
        let a = values(rng, shape, na, loc, scale);
        let b = values(rng, shape, nb, loc + effect, sb);
        if shape == "missing" {
            (with_missing(rng, a, 0.15), with_missing(rng, b, 0.15))
        } else {
            (present(a), present(b))
        }
    };
    let margin = if d.s("equivalence") == "on" {
        round_sig(scale * *rng.pick(&[0.5, 1.0, 2.0]), 3)
    } else {
        0.0
    };
    Built {
        table: column(vec![a, b]),
        params: params(vec![
            ("design", d.s("design").into()),
            ("distribution", d.s("distribution").into()),
            ("variances", d.s("variances").into()),
            ("nonparam", d.s("nonparam").into()),
            ("pratt", d.b("pratt").into()),
            ("a", 0.0.into()),
            ("b", 1.0.into()),
            ("tail", d.s("tail").into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
            ("equivalence", margin.into()),
        ]),
        variant: ttest_variant(d),
    }
}

// ------------------------------------------------------------------ one-sample tests

/// Factors for one-sample test cases.
fn one_factors() -> Vec<Factor> {
    vec![
        f_str("shape", SHAPES),
        f_str("test", &["t", "ratio", "wilcoxon"]),
        f_str("mu_mode", &["zero", "near", "far"]),
        f_bool("pratt"),
        f_str("tail", &["two", "greater", "less"]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
    ]
}

/// Builds a one-sample test case.
fn one_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, shape);
    let k = rng.range(1, 2);
    let mut cols = Vec::new();
    for _ in 0..k {
        let n = group_size(rng, shape);
        let v = values(rng, shape, n, loc, scale);
        cols.push(if shape == "missing" { with_missing(rng, v, 0.15) } else { present(v) });
    }
    for c in &mut cols {
        if c.iter().all(Option::is_none) {
            c.push(Some(round_like(shape, loc)));
        }
    }
    let first: Vec<f64> = cols[0].iter().flatten().copied().collect();
    let m = first.iter().sum::<f64>() / first.len().max(1) as f64;
    let mu = match d.s("mu_mode") {
        "zero" => 0.0,
        "near" => {
            if scale < 1e-3 {
                round_sig(m, 3)
            } else {
                round_dec(m, 0)
            }
        }
        _ => round_sig(loc + 2.0 * scale, 6),
    };
    let test = d.s("test").to_string();
    Built {
        table: column(cols),
        params: params(vec![
            ("test", test.clone().into()),
            ("mu", mu.into()),
            ("pratt", d.b("pratt").into()),
            ("tail", d.s("tail").into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
        ]),
        variant: match test.as_str() {
            "wilcoxon" => if d.b("pratt") { "Wilcoxon (Pratt)" } else { "Wilcoxon" }.into(),
            "ratio" => "t on logarithms".into(),
            _ => "t".into(),
        },
    }
}

// ------------------------------------------------------------------ one-way ANOVA

/// Multiple-comparison procedures covered by one-way ANOVA cases.
const MC_TESTS: &[&str] = &[
    "tukey",
    "sidak",
    "bonferroni",
    "holm_sidak",
    "hochberg",
    "dunnett",
    "fisher",
    "newman_keuls",
    "games_howell",
    "dunnett_t3",
    "fdr_bky",
    "fdr_bh",
    "fdr_by",
];

/// Factors for one-way ANOVA cases.
fn anova1_factors() -> Vec<Factor> {
    vec![
        f_str("shape", SHAPES),
        f_str("design", &["unpaired", "paired"]),
        f_str("distribution", &["normal", "lognormal", "nonparametric"]),
        f_str("nonparam", &["kruskal", "jonckheere"]),
        f_str("jt_alternative", &["two", "increasing", "decreasing"]),
        f_str("sd", &["equal", "unequal"]),
        f_str("rm_method", &["auto", "glm", "mixed"]),
        f_str("sphericity", &["assume", "gg"]),
        f_str("comparisons", &["none", "all", "control", "trend"]),
        f_str("mc_test", MC_TESTS),
        f_num("control", &[0.0, 1.0]),
        f_num("confidence", &[95.0, 90.0]),
        f_num("alpha", &[0.05, 0.01]),
    ]
}

/// Builds a one-way ANOVA / Kruskal-Wallis / Friedman case.
fn anova1_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, shape);
    let k = rng.range(2, 6);
    let paired = d.s("design") == "paired";
    let effects: Vec<f64> = (0..k).map(|_| *rng.pick(&[0.0, 0.0, 0.5, 1.0, 2.0]) * scale).collect();
    let mut cols: Vec<Vec<Option<f64>>> = Vec::new();
    let mut partial = false;
    if paired {
        let n = group_size(rng, shape).max(2);
        let subj: Vec<f64> = (0..n).map(|_| rng.normal() * scale).collect();
        for e in &effects {
            let noise = values(rng, shape, n, 0.0, scale * 0.6);
            let v: Vec<f64> =
                subj.iter().zip(&noise).map(|(s, x)| round_like(shape, loc + e + s + x)).collect();
            cols.push(present(v));
        }
        if shape == "missing" {
            for i in 0..n {
                for c in &mut cols {
                    if rng.chance(0.1) {
                        c[i] = None;
                    }
                }
            }
        }
        for i in 0..n {
            let present = cols.iter().filter(|c| c[i].is_some()).count();
            partial |= present > 0 && present < k;
        }
    } else {
        for e in &effects {
            let n = group_size(rng, shape);
            let s = if d.s("sd") == "unequal" || shape == "unbalanced" {
                scale * *rng.pick(&[1.0, 2.0, 4.0])
            } else {
                scale
            };
            let v = values(rng, shape, n, loc + e, s);
            let mut c = if shape == "missing" { with_missing(rng, v, 0.15) } else { present(v) };
            if c.iter().all(Option::is_none) {
                c.push(Some(round_like(shape, loc + e)));
            }
            cols.push(c);
        }
    }
    let control = (d.f("control") as usize).min(k - 1) as f64;
    let comparisons = d.s("comparisons");
    let method = match (d.s("distribution"), paired) {
        ("nonparametric", true) => "Friedman".to_string(),
        ("nonparametric", false) if d.s("nonparam") == "jonckheere" => {
            format!("Jonckheere-Terpstra ({})", d.s("jt_alternative"))
        }
        ("nonparametric", false) => "Kruskal-Wallis".to_string(),
        (_, true) => {
            if d.s("rm_method") == "mixed" || (d.s("rm_method") == "auto" && partial) {
                "mixed model".to_string()
            } else {
                format!(
                    "RM ANOVA ({})",
                    if d.s("sphericity") == "gg" { "GG" } else { "uncorrected" }
                )
            }
        }
        (_, false) => {
            if d.s("sd") == "unequal" { "Welch/Brown-Forsythe" } else { "ordinary" }.to_string()
        }
    };
    let method = if d.s("distribution") == "lognormal" { format!("{method}, log") } else { method };
    let variant = match comparisons {
        "none" => method,
        "trend" => format!("{method} + trend"),
        c => format!("{method} + {} ({c})", d.s("mc_test")),
    };
    Built {
        table: column(cols),
        params: params(vec![
            ("design", d.s("design").into()),
            ("distribution", d.s("distribution").into()),
            ("nonparam", d.s("nonparam").into()),
            ("jt_alternative", d.s("jt_alternative").into()),
            ("sd", d.s("sd").into()),
            ("rm_method", d.s("rm_method").into()),
            ("sphericity", d.s("sphericity").into()),
            ("comparisons", comparisons.into()),
            ("control", control.into()),
            ("mc_test", d.s("mc_test").into()),
            ("letters", false.into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", d.f("alpha").into()),
        ]),
        variant,
    }
}

// ------------------------------------------------------------------ two-way ANOVA

/// Factors for two-way ANOVA cases.
fn anova2_factors() -> Vec<Factor> {
    vec![
        f_str("shape", SHAPES),
        f_bool("interaction"),
        f_str("comparisons", &["none", "within_rows", "within_cols", "main_cols", "main_rows"]),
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
            ],
        ),
        f_str("family", &["per_row", "all"]),
        f_num("confidence", &[95.0, 90.0]),
        f_str("rm", &["none", "none", "rows", "both"]),
        f_str("rm_method", &["auto", "glm", "mixed"]),
    ]
}

/// Builds a two-way ANOVA case (ordinary or repeated-measures).
fn anova2_build(rng: &mut Rng, d: &Draw) -> Built {
    if d.s("rm") != "none" {
        return anova2_rm_build(rng, d);
    }
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, shape);
    let (a, b) = (rng.range(2, 4), rng.range(2, 4));
    let reps = match shape {
        "tiny" => rng.range(1, 2),
        _ => rng.range(2, 5),
    };
    let re: Vec<f64> = (0..a).map(|_| *rng.pick(&[0.0, 1.0, 2.0]) * scale).collect();
    let ce: Vec<f64> = (0..b).map(|_| *rng.pick(&[0.0, 1.0]) * scale).collect();
    let mut cells = Vec::new();
    for i in 0..a {
        let mut row = Vec::new();
        for j in 0..b {
            let n = if shape == "unbalanced" { rng.range(1, 7) } else { reps };
            let inter = if rng.chance(0.3) { scale } else { 0.0 };
            let v = values(rng, shape, n, loc + re[i] + ce[j] + inter, scale);
            let mut c = present(v);
            if shape == "missing" && c.len() > 1 {
                let drop = rng.range(0, c.len() - 1);
                c[drop] = None;
            }
            row.push(c);
        }
        cells.push(row);
    }
    let comparisons = d.s("comparisons");
    let model = if d.b("interaction") { "full model" } else { "additive model" };
    Built {
        table: TableSpec::Grouped { rows: Vec::new(), cells, titles: Vec::new() },
        params: params(vec![
            ("rm", "none".into()),
            ("rm_method", "auto".into()),
            ("interaction", d.b("interaction").into()),
            ("row_name", "Row Factor".into()),
            ("col_name", "Column Factor".into()),
            ("comparisons", comparisons.into()),
            ("mc_test", d.s("mc_test").into()),
            ("family", d.s("family").into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
        ]),
        variant: if comparisons == "none" {
            model.to_string()
        } else {
            format!("{model} + {} ({comparisons}, {})", d.s("mc_test"), d.s("family"))
        },
    }
}

/// Two-way design with repeated measures: subjects in the subcolumns, each with its own
/// effect; "rows": each column is a group of subjects measured at every row; "both": the same
/// subjects in every cell. Missing values keep the subjects in their subcolumns.
fn anova2_rm_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, shape);
    let (a, b) = (rng.range(2, 4), rng.range(2, 4));
    let subjects = if shape == "tiny" { 2 } else { rng.range(2, 6) };
    let rm = d.s("rm");
    let re: Vec<f64> = (0..a).map(|_| *rng.pick(&[0.0, 1.0, 2.0]) * scale).collect();
    let ce: Vec<f64> = (0..b).map(|_| *rng.pick(&[0.0, 1.0]) * scale).collect();
    let subject_sd = scale * *rng.pick(&[0.0, 0.5, 2.0]);
    // Subject effects: per subcolumn ("both") or per column and subcolumn ("rows").
    let eff: Vec<Vec<f64>> =
        (0..b).map(|_| (0..subjects).map(|_| subject_sd * rng.normal()).collect()).collect();
    let mut cells = Vec::new();
    for i in 0..a {
        let mut row = Vec::new();
        for j in 0..b {
            let inter = if rng.chance(0.3) { scale } else { 0.0 };
            let mut c: Vec<Option<f64>> = (0..subjects)
                .map(|k| {
                    let se = if rm == "both" { eff[0][k] } else { eff[j][k] };
                    let center = loc + re[i] + ce[j] + inter + se;
                    Some(values(rng, shape, 1, center, scale)[0])
                })
                .collect();
            if (shape == "missing" || shape == "unbalanced") && rng.chance(0.4) {
                let k = rng.range(0, subjects - 1);
                c[k] = None;
            }
            row.push(c);
        }
        cells.push(row);
    }
    let counts: Vec<usize> = cells.iter().flatten().map(|c| c.iter().flatten().count()).collect();
    let unbalanced = counts.iter().any(|&n| n != counts[0]);
    let method = d.s("rm_method");
    let mixed = method == "mixed" || (method == "auto" && unbalanced);
    let model = if d.b("interaction") { "full model" } else { "additive model" };
    Built {
        table: TableSpec::Grouped { rows: Vec::new(), cells, titles: Vec::new() },
        params: params(vec![
            ("rm", rm.into()),
            ("rm_method", method.into()),
            ("interaction", d.b("interaction").into()),
            ("row_name", "Row Factor".into()),
            ("col_name", "Column Factor".into()),
            ("comparisons", "none".into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
        ]),
        variant: format!("RM {rm}, {}, {model}", if mixed { "mixed model" } else { "GLM" }),
    }
}

// ------------------------------------------------------------------ correlation

/// Factors for correlation cases.
fn corr_factors() -> Vec<Factor> {
    vec![
        f_str("shape", SHAPES),
        f_str("method", &["pearson", "spearman", "kendall"]),
        f_str("tail", &["two", "greater", "less"]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
        f_str("layout", &["xy", "matrix"]),
        f_str("missing", &["pairwise", "listwise"]),
    ]
}

/// Builds a Pearson or Spearman correlation case (XY or matrix layout).
fn corr_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, shape);
    let n = group_size(rng, shape);
    let rho = *rng.pick(&[0.0, 0.3, 0.8, -0.6, 0.99]);
    let x = values(rng, shape, n, loc, scale);
    let series = |rng: &mut Rng| -> Vec<f64> {
        let e = values(rng, shape, n, 0.0, scale);
        x.iter()
            .zip(&e)
            .map(|(xv, ev)| {
                round_like(shape, loc + rho * (xv - loc) + (1.0 - rho * rho).sqrt() * ev)
            })
            .collect()
    };
    let table = if d.s("layout") == "xy" {
        let k = rng.range(1, 2);
        let ys: Vec<Vec<f64>> = (0..k).map(|_| series(rng)).collect();
        let mut xs = present(x.clone());
        let mut y: Vec<Vec<Vec<Option<f64>>>> =
            ys.into_iter().map(|v| v.into_iter().map(|t| vec![Some(t)]).collect()).collect();
        if shape == "missing" {
            for i in 0..n {
                if rng.chance(0.1) {
                    xs[i] = None;
                }
                for ds in &mut y {
                    if rng.chance(0.1) {
                        ds[i][0] = None;
                    }
                }
            }
        }
        TableSpec::Xy { x: xs, y, titles: Vec::new() }
    } else {
        let k = rng.range(3, 4);
        let mut cols = vec![present(x.clone())];
        for _ in 1..k {
            cols.push(present(series(rng)));
        }
        if shape == "missing" {
            for c in &mut cols {
                for v in c.iter_mut() {
                    if rng.chance(0.1) {
                        *v = None;
                    }
                }
            }
        }
        column(cols)
    };
    let layout = if d.s("layout") == "xy" { "XY" } else { "matrix" };
    Built {
        table,
        params: params(vec![
            ("method", d.s("method").into()),
            ("missing", d.s("missing").into()),
            ("tail", d.s("tail").into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
        ]),
        variant: format!(
            "{} ({layout})",
            match d.s("method") {
                "spearman" => "Spearman",
                "kendall" => "Kendall",
                _ => "Pearson",
            }
        ),
    }
}

// ------------------------------------------------------------------ simple linear regression

/// Factors for simple linear regression cases.
fn linear_factors() -> Vec<Factor> {
    vec![
        f_str("shape", SHAPES),
        f_str("force", &["none", "point"]),
        f_str("replicates", &["each", "mean"]),
        f_bool("compare"),
        f_bool("runs_test"),
        f_num("confidence", &[95.0, 90.0]),
        f_num("datasets", &[1.0, 2.0, 3.0]),
        f_num("reps", &[1.0, 2.0, 3.0]),
    ]
}

/// Builds a simple linear regression case.
fn linear_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (loc, scale) = loc_scale(rng, shape);
    let n = group_size(rng, shape).max(3);
    let reps = d.f("reps") as usize;
    let k = d.f("datasets") as usize;
    let xstep = if shape == "extreme" { scale.max(1e-12) } else { 1.0 };
    let x: Vec<f64> =
        (0..n).map(|i| round_sig(loc * 0.0 + (i as f64 + rng.uniform()) * xstep, 8)).collect();
    let mut y = Vec::new();
    let mut slope0 = 0.0;
    let mut inter0 = 0.0;
    for di in 0..k {
        let slope = *rng.pick(&[0.0, 0.5, 2.0, -1.0]) * scale / xstep;
        let inter = loc + di as f64 * scale;
        if di == 0 {
            slope0 = slope;
            inter0 = inter;
        }
        let mut ds = Vec::new();
        for xi in &x {
            let e = values(rng, shape, reps, 0.0, scale);
            let mut row: Vec<Option<f64>> =
                e.iter().map(|ev| Some(round_like(shape, inter + slope * xi + ev))).collect();
            if shape == "missing" {
                for v in &mut row {
                    if rng.chance(0.15) {
                        *v = None;
                    }
                }
            }
            ds.push(row);
        }
        y.push(ds);
    }
    let point = d.s("force") == "point";
    let x0 = if point { round_sig(x[n / 2], 4) } else { 0.0 };
    let y0 = if point { round_sig(inter0 + slope0 * x0, 4) } else { 0.0 };
    let mut variant = if point { "through a point".to_string() } else { "free".to_string() };
    if k > 1 && d.b("compare") && !point {
        variant.push_str(" + comparison of lines");
    }
    if reps > 1 {
        variant.push_str(if d.s("replicates") == "mean" {
            ", means of replicates"
        } else {
            ", replicates"
        });
    }
    Built {
        table: TableSpec::Xy { x: present(x), y, titles: Vec::new() },
        params: params(vec![
            ("interpolate", false.into()),
            ("compare", d.b("compare").into()),
            ("force", d.s("force").into()),
            ("x0", x0.into()),
            ("y0", y0.into()),
            ("replicates", d.s("replicates").into()),
            ("runs_test", d.b("runs_test").into()),
            ("bands", "none".into()),
            ("residuals_table", false.into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
        ]),
        variant,
    }
}

// ------------------------------------------------------------------ contingency tables

/// Factors for contingency-table cases.
fn cont_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["moderate", "small", "zeros", "large", "tiny"]),
        f_str("test", &["auto", "fisher", "chi_yates", "chi", "trend"]),
        f_str("tail", &["two", "greater", "less"]),
        f_str("effect", &["rr", "or", "diag"]),
        f_str("ci_method", &["wilson", "exact", "wald"]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
        f_str("size", &["2x2", "2x2", "rx2", "rxc"]),
    ]
}

/// Builds a contingency-table case.
fn cont_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let (r, c) = match d.s("size") {
        "rx2" => (rng.range(3, 5), 2),
        "rxc" => (rng.range(2, 4), rng.range(3, 4)),
        _ => (2, 2),
    };
    let mean = match shape {
        "small" => 0.5 + rng.uniform() * 3.5,
        "large" => 500.0 + rng.uniform() * 4500.0,
        "tiny" => 0.5 + rng.uniform() * 1.5,
        _ => 5.0 + rng.uniform() * 45.0,
    };
    let mut counts: Vec<Vec<f64>> = (0..r)
        .map(|_| {
            (0..c)
                .map(|_| {
                    let m = mean * (0.3 + rng.uniform() * 1.4);
                    rng.poisson(m) as f64
                })
                .collect()
        })
        .collect();
    if shape == "zeros" {
        let (i, j) = (rng.range(0, r - 1), rng.range(0, c - 1));
        counts[i][j] = 0.0;
    }
    let test = d.s("test");
    Built {
        table: TableSpec::Contingency { counts, rows: Vec::new(), titles: Vec::new() },
        params: params(vec![
            ("test", test.into()),
            ("tail", d.s("tail").into()),
            ("effect", d.s("effect").into()),
            ("ci_method", d.s("ci_method").into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
        ]),
        variant: format!("{} {test}", d.s("size")),
    }
}

// ------------------------------------------------------------------ survival

/// Factors for Kaplan-Meier survival cases.
fn surv_factors() -> Vec<Factor> {
    vec![
        f_str("shape", &["exp", "ties", "heavy_censor", "no_censor", "tiny", "unbalanced"]),
        f_num("groups", &[1.0, 2.0, 3.0, 4.0]),
        f_bool("percent"),
        f_str("errors", &["none", "se", "ci"]),
        f_bool("pairwise"),
        f_str("correction", &["bonferroni", "holm_sidak", "hochberg", "fdr_bky", "none"]),
        f_num("confidence", &[95.0, 90.0]),
    ]
}

/// Builds a Kaplan-Meier survival case.
fn surv_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let k = d.f("groups") as usize;
    let mut groups = Vec::new();
    for g in 0..k {
        let n = match shape {
            "tiny" => rng.range(2, 3),
            "unbalanced" => {
                if g % 2 == 0 {
                    rng.range(3, 6)
                } else {
                    rng.range(30, 60)
                }
            }
            _ => rng.range(8, 40),
        };
        let rate = 0.05 * *rng.pick(&[1.0, 1.0, 1.5, 3.0]);
        let cmax = match shape {
            "heavy_censor" => 8.0,
            "no_censor" => f64::INFINITY,
            _ => 60.0,
        };
        let mut time = Vec::new();
        let mut event = Vec::new();
        for _ in 0..n {
            let t = rng.exponential() / rate;
            let cens = if cmax.is_finite() { rng.uniform() * cmax } else { f64::INFINITY };
            let (mut tt, ev) = if t <= cens { (t, 1u8) } else { (cens, 0u8) };
            tt = if shape == "ties" { round_dec(tt / 5.0, 0) * 5.0 } else { round_dec(tt, 1) };
            time.push(tt);
            event.push(ev);
        }
        groups.push(SurvGroup { time, event });
    }
    let variant = match k {
        1 => "one curve".to_string(),
        2 => "two curves".to_string(),
        n => format!("{n} curves{}", if d.b("pairwise") { " + pairwise" } else { "" }),
    };
    Built {
        table: TableSpec::Survival { groups, titles: Vec::new() },
        params: params(vec![
            ("plot", "survival".into()),
            ("percent", d.b("percent").into()),
            ("errors", d.s("errors").into()),
            ("pairwise", d.b("pairwise").into()),
            ("correction", d.s("correction").into()),
            ("risk_times", Value::from("")),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
        ]),
        variant,
    }
}
