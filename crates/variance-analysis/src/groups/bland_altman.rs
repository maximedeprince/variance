//! Bland-Altman agreement between two measurement methods: the bias and the limits of
//! agreement.

use crate::build::{ci_label, int, num, txt, xy_table};
use crate::input::paired;
use crate::spec::{ParamKind, ParamSpec, confidence_param, read_confidence};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{Curve, OutputTable, ResultBook, ResultTab};
use variance_stats::descriptive::{mean, sd};

// ------------------------------------------------------------------ Bland-Altman
/// The options of the analysis *Bland-Altman Agreement*.
pub(super) fn bland_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new("a", "Method A", "Options", ParamKind::Dataset(0)),
        ParamSpec::new("b", "Method B", "Options", ParamKind::Dataset(1)),
        ParamSpec {
            help: "A ratio is analysed on the logarithmic scale (Bland and Altman, 1999): the bias is the geometric mean of the ratios, the limits are ratios too.",
            ..ParamSpec::new(
                "calc",
                "Calculate",
                "Options",
                ParamKind::Choice {
                    default: "diff",
                    options: &[
                        ("diff", "A − B against the mean of A and B"),
                        ("diff_ba", "B − A against the mean of A and B"),
                        ("ratio", "A / B against the mean of A and B"),
                        ("percent", "100 × (A − B) / mean, against the mean"),
                    ],
                },
            )
        },
        ParamSpec {
            help: "Proportion of the differences expected between the limits: bias ± z·SD, z = 1.96 for 95%.",
            ..ParamSpec::new(
                "limits",
                "Limits of agreement (%)",
                "Options",
                ParamKind::Number { default: 95.0, min: 50.0, max: 99.99 },
            )
        },
        confidence_param(),
    ]
}

/// Runs the analysis *Bland-Altman Agreement*.
pub(super) fn run_bland_altman(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    use variance_stats::dist::{Continuous, Normal, StudentT};
    let (ia, ib) = crate::input::pick_pair(input, "a", "b", &input.datasets);
    let (a, b) = paired(input.table, ia, ib);
    if a.len() < 2 {
        return Err(input_err("Bland-Altman needs at least two pairs"));
    }
    let calc = input.params.str("calc", "diff");
    let ratio = calc == "ratio";
    let avg: Vec<f64> = a.iter().zip(&b).map(|(x, y)| 0.5 * (x + y)).collect();
    let diff: Vec<f64> = a
        .iter()
        .zip(&b)
        .zip(&avg)
        .map(|((x, y), m)| match calc {
            "diff_ba" => y - x,
            "ratio" => x / y,
            "percent" => 100.0 * (x - y) / m,
            _ => x - y,
        })
        .collect();
    // A ratio that is not positive (its logarithm is not defined), or a percentage with an
    // average of 0, is left out (and counted).
    let kept: Vec<usize> =
        (0..diff.len()).filter(|&i| diff[i].is_finite() && (!ratio || diff[i] > 0.0)).collect();
    let excluded = diff.len() - kept.len();
    let avg: Vec<f64> = kept.iter().map(|&i| avg[i]).collect();
    let diff: Vec<f64> = kept.iter().map(|&i| diff[i]).collect();
    if diff.len() < 2 {
        return Err(input_err(
            "Bland-Altman needs at least two pairs with a defined difference, ratio or percentage",
        ));
    }
    // Ratios are analysed on the logarithmic scale, then transformed back.
    let work: Vec<f64> = if ratio { diff.iter().map(|r| r.ln()).collect() } else { diff.clone() };
    let back = |v: f64| if ratio { v.exp() } else { v };
    let n = work.len() as f64;
    let (m, s) = (mean(&work), sd(&work));
    let level = (input.params.f64("limits", 95.0) / 100.0).clamp(0.5, 0.9999);
    let z = Normal::STANDARD.quantile(0.5 + level / 2.0);
    let conf = read_confidence(input.params);
    let t = StudentT::new(n - 1.0).quantile(0.5 + conf / 2.0);
    // Standard errors of the bias and of a limit (Bland and Altman, 1986 and 1999).
    let se_bias = s / n.sqrt();
    let se_limit = s * (1.0 / n + z * z / (2.0 * (n - 1.0))).sqrt();
    let (lo, hi) = (m - z * s, m + z * s);
    let pct = |v: f64| variance_core::format::format_general(v * 100.0);
    let mut tab = ResultTab::new("Bias & Agreement", vec!["Value".into()]);
    tab.row(if ratio { "Bias (geometric mean ratio)" } else { "Bias" }, vec![num(back(m))])
        .row(if ratio { "SD of ln(ratio)" } else { "SD of bias" }, vec![num(s)])
        .row(
            format!("{} of bias", ci_label(conf)),
            vec![crate::build::ci2(back(m - t * se_bias), back(m + t * se_bias))],
        )
        .row(
            format!("{}% Limits of Agreement", pct(level)),
            vec![crate::build::ci2(back(lo), back(hi))],
        )
        .row(
            format!("{} of lower limit", ci_label(conf)),
            vec![crate::build::ci2(back(lo - t * se_limit), back(lo + t * se_limit))],
        )
        .row(
            format!("{} of upper limit", ci_label(conf)),
            vec![crate::build::ci2(back(hi - t * se_limit), back(hi + t * se_limit))],
        )
        .row("Number of pairs", vec![int(diff.len())]);
    if excluded > 0 {
        tab.row(
            "Pairs left out",
            vec![txt(format!("{excluded} (ratio not positive, or average 0 for a percentage)"))],
        );
    }
    let (xmin, xmax) =
        avg.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(u, v), &x| (u.min(x), v.max(x)));
    let line = |y: f64, name: &str| Curve {
        name: name.into(),
        dataset: None,
        points: vec![(xmin, y), (xmax, y)],
        on_output: Some(0),
        ..Default::default()
    };
    let label = match calc {
        "ratio" => "Ratio",
        "percent" => "% Difference",
        _ => "Difference",
    };
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable {
            name: "Difference vs. average".into(),
            table: xy_table("Average", &avg, &[(label.into(), diff)]),
        }],
        curves: vec![
            line(back(m), "Bias"),
            line(back(lo), "Lower limit of agreement"),
            line(back(hi), "Upper limit of agreement"),
        ],
        ..Default::default()
    })
}
