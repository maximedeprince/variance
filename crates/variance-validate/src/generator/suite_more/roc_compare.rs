//! Case generator for DeLong ROC curve comparisons: paired correlated markers on the same
//! subjects and unpaired independent groups, including degenerate regimes (AUC = 1, identical
//! markers, single case, ties, missing values, large offsets).

use crate::case::{MvVar, TableSpec};
use crate::generator::{Built, Draw, Factor, f_num, f_str, params, present, with_missing};
use crate::rng::{Rng, round_dec, round_sig};

/// Factors for `roc_compare` validation cases.
pub(super) fn roc_compare_factors() -> Vec<Factor> {
    vec![
        f_str(
            "shape",
            &[
                "normal",
                "ties",
                "perfect",
                "identical",
                "missing",
                "one_case",
                "offset",
                "skewed",
                "small",
                "unbalanced",
            ],
        ),
        f_str("design", &["paired", "unpaired"]),
        f_num("curves", &[2.0, 3.0, 4.0]),
        f_str("direction", &["higher", "lower", "auto"]),
        f_str("correction", &["holm", "bonferroni", "holm_sidak", "fdr_bh", "none"]),
        f_num("confidence", &[95.0, 90.0, 99.0]),
    ]
}

/// Generates one ROC score vector for `n_ctrl` controls and `n_case` patients.
fn gen_marker(
    rng: &mut Rng,
    shape: &str,
    latent: &[f64],
    is_case: &[bool],
    shift: f64,
    offset: f64,
) -> Vec<f64> {
    let mut out = Vec::with_capacity(is_case.len());
    for (i, &case) in is_case.iter().enumerate() {
        let raw = match shape {
            "perfect" => {
                if case {
                    10.0 + rng.uniform() * 5.0
                } else {
                    rng.uniform() * 5.0
                }
            }
            "ties" => {
                let mu = if case { 2.0 + shift } else { 2.0 };
                round_dec(mu + 0.5 * latent[i] + rng.normal(), 0)
            }
            "skewed" => {
                let mu = if case { 0.5 * shift } else { 0.0 };
                (mu + 0.5 * latent[i] + 0.8 * rng.normal()).exp()
            }
            _ => {
                let mu = if case { shift } else { 0.0 };
                mu + 0.6 * latent[i] + rng.normal()
            }
        };
        out.push(round_sig(offset + raw, 10));
    }
    out
}

/// Builds a `roc_compare` validation case.
pub(super) fn roc_compare_build(rng: &mut Rng, d: &Draw) -> Built {
    let shape = d.shape.as_str();
    let design = d.s("design");
    let k = d.f("curves") as usize;
    let direction = d.s("direction");
    let correction = d.s("correction");
    let conf = d.f("confidence");
    let offset = if shape == "offset" { 1e9 } else { 0.0 };

    if design == "paired" {
        build_paired(rng, shape, k, direction, correction, conf, offset)
    } else {
        build_unpaired(rng, shape, k, direction, correction, conf, offset)
    }
}

/// Builds a paired correlated-markers case.
fn build_paired(
    rng: &mut Rng,
    shape: &str,
    k: usize,
    direction: &str,
    correction: &str,
    conf: f64,
    offset: f64,
) -> Built {
    let (nc, np) = match shape {
        "one_case" => (rng.range(4, 12), 1),
        "small" => (rng.range(3, 6), rng.range(3, 6)),
        "unbalanced" => (rng.range(25, 60), rng.range(4, 8)),
        _ => (rng.range(12, 40), rng.range(12, 40)),
    };
    let n = nc + np;
    let mut is_case = vec![false; nc];
    is_case.extend(vec![true; np]);
    let latent: Vec<f64> = (0..n).map(|_| rng.normal()).collect();

    let mut vars = Vec::with_capacity(1 + k);
    let diag_vals: Vec<f64> = is_case.iter().map(|&c| if c { 1.0 } else { 0.0 }).collect();
    let diag_opt = if shape == "missing" {
        let mut v = with_missing(rng, diag_vals, 0.05);
        v[0] = Some(0.0);
        v[nc] = Some(1.0);
        v
    } else {
        present(diag_vals)
    };
    vars.push(MvVar {
        name: "Diagnosis".into(),
        values: diag_opt,
        labels: Vec::new(),
        levels: Vec::new(),
    });

    let mut first_marker: Option<Vec<f64>> = None;
    for j in 0..k {
        let sign =
            if direction == "lower" || (direction == "auto" && j % 2 == 1) { -1.0 } else { 1.0 };
        let shift = sign * (0.4 + 0.6 * j as f64);
        let vals = if shape == "identical" && j == 1 {
            first_marker.clone().unwrap()
        } else {
            let m_shape = if shape == "perfect" && j == 0 {
                "perfect"
            } else if shape == "perfect" {
                "normal"
            } else {
                shape
            };
            let mut v = gen_marker(rng, m_shape, &latent, &is_case, shift, offset);
            if shape == "perfect" && j == 0 && sign < 0.0 {
                for x in &mut v {
                    *x = -*x;
                }
            }
            v
        };
        if j == 0 {
            first_marker = Some(vals.clone());
        }
        let opt = if shape == "missing" {
            let mut v = with_missing(rng, vals, 0.06);
            v[0] = Some(offset + 1.0);
            v[nc] = Some(offset + 2.0);
            v
        } else {
            present(vals)
        };
        vars.push(MvVar {
            name: format!("M{}", j + 1),
            values: opt,
            labels: Vec::new(),
            levels: Vec::new(),
        });
    }
    let marker_indices: Vec<serde_json::Value> =
        (1..=k).map(|i| serde_json::Value::from(i as f64)).collect();
    Built {
        table: TableSpec::Mv { vars },
        params: params(vec![
            ("design", "paired".into()),
            ("outcome", 0.0.into()),
            ("markers", serde_json::Value::Array(marker_indices)),
            ("direction", direction.into()),
            ("correction", correction.into()),
            ("confidence", conf.into()),
        ]),
        variant: format!("paired, {k} markers, {direction}, {correction}"),
    }
}

/// Builds an unpaired independent-groups case.
fn build_unpaired(
    rng: &mut Rng,
    shape: &str,
    k: usize,
    direction: &str,
    correction: &str,
    conf: f64,
    offset: f64,
) -> Built {
    let mut diag = Vec::new();
    let mut scores = Vec::new();
    let mut groups = Vec::new();
    // Imported site identifiers retain significant leading zeros and whitespace.
    let levels: Vec<String> = (1..=k)
        .map(|site| if shape == "small" { format!(" {site:02}") } else { format!("G{site}") })
        .collect();
    for (g, gname) in levels.iter().enumerate() {
        let (nc, np) = match shape {
            "one_case" if g == 0 => (rng.range(4, 10), 1),
            "small" => (rng.range(3, 6), rng.range(3, 6)),
            "unbalanced" => (rng.range(20, 45), rng.range(4, 8)),
            _ => (rng.range(8, 25), rng.range(8, 25)),
        };
        let n = nc + np;
        let mut is_case = vec![false; nc];
        is_case.extend(vec![true; np]);
        let latent: Vec<f64> = (0..n).map(|_| rng.normal()).collect();
        let sign =
            if direction == "lower" || (direction == "auto" && g % 2 == 1) { -1.0 } else { 1.0 };
        let shift = sign * (0.4 + 0.5 * g as f64);
        let m_shape = if shape == "perfect" && g == 0 {
            "perfect"
        } else if shape == "perfect" || shape == "identical" {
            "normal"
        } else {
            shape
        };
        let mut v = gen_marker(rng, m_shape, &latent, &is_case, shift, offset);
        if shape == "perfect" && g == 0 && sign < 0.0 {
            for x in &mut v {
                *x = -*x;
            }
        }
        for i in 0..n {
            let drop = shape == "missing" && i > 0 && i != nc && rng.chance(0.08);
            diag.push(if drop { None } else { Some(if is_case[i] { 1.0 } else { 0.0 }) });
            scores.push(Some(v[i]));
            groups.push(Some(gname.clone()));
        }
    }
    let vars = vec![
        MvVar { name: "Diagnosis".into(), values: diag, labels: Vec::new(), levels: Vec::new() },
        MvVar { name: "Marker".into(), values: scores, labels: Vec::new(), levels: Vec::new() },
        MvVar { name: "Group".into(), values: Vec::new(), labels: groups, levels },
    ];
    Built {
        table: TableSpec::Mv { vars },
        params: params(vec![
            ("design", "unpaired".into()),
            ("outcome", 0.0.into()),
            ("marker", 1.0.into()),
            ("group", 2.0.into()),
            ("direction", direction.into()),
            ("correction", correction.into()),
            ("confidence", conf.into()),
        ]),
        variant: format!("unpaired, {k} groups, {direction}, {correction}"),
    }
}
