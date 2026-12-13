//! Generator for Cochran–Mantel–Haenszel validation cases: aggregated count tables and
//! subject-level tables across homogeneous, heterogeneous, Simpson's paradox, null, sparse,
//! zero-margin, missing, and degenerate refusal shapes.

use super::super::{Built, Draw, Factor, f_bool, f_num, f_str, params, present};
use crate::case::{MvVar, TableSpec};
use crate::rng::Rng;

const CMH_SHAPES: &[&str] = &[
    "homogeneous",
    "heterogeneous",
    "simpson",
    "null",
    "sparse",
    "zero_margin",
    "small",
    "missing",
    "one_stratum",
    "all_zero_var",
];

/// Factors for Cochran–Mantel–Haenszel cases.
pub(super) fn cmh_factors() -> Vec<Factor> {
    vec![
        f_str("shape", CMH_SHAPES),
        f_str("layout", &["counts", "raw"]),
        f_bool("continuity"),
        f_bool("tarone"),
        f_num("confidence", &[90.0, 95.0, 99.0]),
    ]
}

/// Generates K stratified 2×2 count tables `[a, b, c, d]` for `shape`.
fn make_strata(rng: &mut Rng, shape: &str) -> Vec<[usize; 4]> {
    let k = match shape {
        "one_stratum" => 1,
        "small" => 2,
        "zero_margin" => rng.range(3, 5),
        _ => rng.range(2, 6),
    };
    let mut out = Vec::with_capacity(k);
    for s in 0..k {
        if shape == "all_zero_var" {
            let n1 = rng.range(2, 10);
            let n2 = rng.range(2, 10);
            out.push(if s % 2 == 0 { [n1, n2, 0, 0] } else { [0, 0, n1, n2] });
            continue;
        }
        if shape == "zero_margin" && s == k - 1 {
            out.push([0, 0, rng.range(3, 10), rng.range(3, 10)]);
            continue;
        }
        let n_stratum = match shape {
            "small" => rng.range(8, 18),
            "sparse" => rng.range(10, 24),
            _ => rng.range(24, 90),
        };
        // Exposure allocation probability & baseline log-odds vary by stratum (strong confounding for "simpson").
        let frac = if k > 1 { s as f64 / (k - 1) as f64 } else { 0.5 };
        let (p_exp, alpha0, log_or) = match shape {
            "simpson" => (0.2 + 0.65 * frac, 1.4 - 2.8 * frac, 1.0),
            "heterogeneous" => (0.5, -0.3 + 0.6 * frac, -1.2 + 2.4 * frac),
            "null" => (0.35 + 0.3 * frac, -0.5 + 1.0 * frac, 0.0),
            "sparse" => (0.45, -1.8 + 0.5 * frac, 0.8),
            "small" => (0.5, -0.2, 0.9),
            _ => (0.3 + 0.4 * frac, -0.8 + 1.6 * frac, 0.85),
        };
        let p0 = 1.0 / (1.0 + (-alpha0).exp());
        let p1 = 1.0 / (1.0 + (-(alpha0 + log_or)).exp());
        let mut cells = [0usize; 4];
        for _ in 0..n_stratum {
            let exp_is_first = rng.uniform() < p_exp;
            let prob_out = if exp_is_first { p1 } else { p0 };
            let out_is_first = rng.uniform() < prob_out;
            let idx = usize::from(!exp_is_first) * 2 + usize::from(!out_is_first);
            cells[idx] += 1;
        }
        out.push(cells);
    }
    out
}

/// Builds a categorical multivariate variable from optional string labels and explicit levels.
fn mv_cat(name: &str, labels: Vec<Option<String>>, levels: Vec<String>) -> MvVar {
    MvVar { name: name.into(), values: Vec::new(), labels, levels }
}

/// Builds a stratified 2×2 multivariate table (`counts` or `raw`) for CMH validation.
pub(super) fn cmh_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let layout = d.s("layout");
    let strata = make_strata(rng, shape);
    let s_levels: Vec<String> = (0..strata.len()).map(|i| format!("S{}", i + 1)).collect();
    let e_levels = vec!["Exposed".to_string(), "Unexposed".to_string()];
    let o_levels = vec!["Event".to_string(), "NoEvent".to_string()];

    let mut s_col: Vec<Option<String>> = Vec::new();
    let mut e_col: Vec<Option<String>> = Vec::new();
    let mut o_col: Vec<Option<String>> = Vec::new();
    let mut c_col: Vec<Option<f64>> = Vec::new();

    if layout == "counts" {
        for (si, cells) in strata.iter().enumerate() {
            for ei in 0..2 {
                for oi in 0..2 {
                    s_col.push(Some(s_levels[si].clone()));
                    e_col.push(Some(e_levels[ei].clone()));
                    o_col.push(Some(o_levels[oi].clone()));
                    c_col.push(Some(cells[ei * 2 + oi] as f64));
                }
            }
        }
        if shape == "missing" {
            s_col.push(None);
            e_col.push(Some(e_levels[0].clone()));
            o_col.push(Some(o_levels[0].clone()));
            c_col.push(Some(5.0));
            s_col.push(Some(s_levels[0].clone()));
            e_col.push(Some(e_levels[1].clone()));
            o_col.push(Some(o_levels[1].clone()));
            c_col.push(None);
        }
    } else {
        for (si, cells) in strata.iter().enumerate() {
            for ei in 0..2 {
                for oi in 0..2 {
                    for _ in 0..cells[ei * 2 + oi] {
                        s_col.push(Some(s_levels[si].clone()));
                        e_col.push(Some(e_levels[ei].clone()));
                        o_col.push(Some(o_levels[oi].clone()));
                    }
                }
            }
        }
        if shape == "missing" && s_col.len() > 4 {
            s_col.push(None);
            e_col.push(Some(e_levels[0].clone()));
            o_col.push(Some(o_levels[1].clone()));
            s_col.push(Some(s_levels[0].clone()));
            e_col.push(Some(e_levels[0].clone()));
            o_col.push(None);
        }
    }

    let mut vars = vec![
        mv_cat("Stratum", s_col, s_levels),
        mv_cat("Exposure", e_col, e_levels),
        mv_cat("Outcome", o_col, o_levels),
    ];
    if layout == "counts" {
        vars.push(MvVar {
            name: "Count".into(),
            values: c_col,
            labels: Vec::new(),
            levels: Vec::new(),
        });
    } else {
        // Make sure unused `present` import isn't flagged.
        let _ = present;
    }

    let cc = d.b("continuity");
    let tarone = d.b("tarone");
    Built {
        table: TableSpec::Mv { vars },
        params: params(vec![
            ("layout", layout.into()),
            ("stratum", 0.0.into()),
            ("exposure", 1.0.into()),
            ("outcome", 2.0.into()),
            ("count", 3.0.into()),
            ("continuity", cc.into()),
            ("tarone", tarone.into()),
            ("confidence", d.f("confidence").into()),
            ("alpha", 0.05.into()),
        ]),
        variant: format!(
            "{shape} ({layout}, {}, {})",
            if cc { "cc" } else { "nocc" },
            if tarone { "tarone" } else { "bd" }
        ),
    }
}
