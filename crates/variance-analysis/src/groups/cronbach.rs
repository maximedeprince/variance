//! Internal consistency reliability: Cronbach's alpha (raw and standardized, with exact
//! Feldt confidence interval), McDonald's omega total (one-factor maximum-likelihood model),
//! per-item diagnostics and reversal detection.

use crate::build::{ci, ci_label, grouped_table, int, num, p, txt};
use crate::input::{is_categorical, mv_numeric, row_value};
use crate::narrative::Narrative;
use crate::spec::{ParamKind, ParamSpec, confidence_param, read_confidence, read_output};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::format::format_sig;
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue};
use variance_core::table::{TableKind, VariableType};
use variance_stats::reliability::{OmegaStatus, Reliability, cronbach_omega};

/// The options of the analysis *Cronbach's Alpha and McDonald's Omega*.
pub(super) fn cronbach_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec {
            help: "Leave empty to include every selected numeric column of the table.",
            ..ParamSpec::new("items", "Items to include", "Options", ParamKind::Datasets)
        },
        ParamSpec {
            help: "Automatic reversal flips items negatively correlated with the first principal component of the correlation matrix (min + max − x), matching psych::alpha(check.keys = TRUE).",
            ..ParamSpec::new(
                "reverse",
                "Reverse-scored items",
                "Options",
                ParamKind::Choice {
                    default: "none",
                    options: &[
                        ("none", "Keep items as entered (flag negatively correlated items)"),
                        ("auto", "Automatically reverse negatively correlated items"),
                    ],
                },
            )
        },
        confidence_param(),
    ]
}

/// Resolves selected numeric item columns from either a `MultipleVariables` or `Column` table.
fn item_columns(input: &AnalysisInput<'_>) -> AnalysisResult<(Vec<String>, Vec<Vec<f64>>, usize)> {
    let t = input.table;
    let is_numeric = |d: usize| {
        d < t.datasets.len()
            && (t.kind != TableKind::MultipleVariables
                || (!is_categorical(t, d) && t.variable_type(d) != VariableType::Label))
    };
    let explicit = input.params.numbers("items");
    let cols: Vec<usize> = if explicit.is_empty() {
        input.datasets.iter().copied().filter(|&d| is_numeric(d)).collect()
    } else {
        let mut seen = Vec::new();
        for v in explicit {
            let d = v as usize;
            if is_numeric(d) && !seen.contains(&d) {
                seen.push(d);
            }
        }
        seen
    };
    if cols.len() < 2 {
        return Err(input_err("reliability analysis needs at least two numeric item columns"));
    }
    let names: Vec<String> = cols.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let total_rows = t.used_rows();
    let data: Vec<Vec<f64>> = if t.kind == TableKind::MultipleVariables {
        cols.iter().map(|&d| mv_numeric(t, d)).collect()
    } else {
        cols.iter()
            .map(|&d| (0..total_rows).map(|r| row_value(t, d, r).unwrap_or(f64::NAN)).collect())
            .collect()
    };
    Ok((names, data, total_rows))
}

/// Text label for the one-factor ML model status.
fn omega_status_label(status: &OmegaStatus) -> &'static str {
    match status {
        OmegaStatus::Converged => "Converged",
        OmegaStatus::Heywood => "Converged (Heywood boundary)",
        OmegaStatus::TooFewItems => "Unavailable (< 3 items)",
        OmegaStatus::NotPositiveDefinite => "Unavailable (collinear items)",
        OmegaStatus::DidNotConverge => "Did not converge",
    }
}

/// Runs the analysis *Cronbach's Alpha and McDonald's Omega*.
pub(super) fn run_cronbach(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let auto_reverse = input.params.str("reverse", "none") == "auto";
    let (names, data, total_rows) = item_columns(input)?;
    let slices: Vec<&[f64]> = data.iter().map(Vec::as_slice).collect();
    let res = cronbach_omega(&slices, auto_reverse, conf)?;
    let dropped_rows = total_rows.saturating_sub(res.n);

    let summary = summary_tab(input.input_name, &res, &names, auto_reverse, conf, dropped_rows);
    let per_item = items_tab(&names, &res);
    let chart_cols = vec![
        ("Item-rest r".to_string(), res.items.iter().map(|it| it.item_rest_r).collect()),
        (
            "Alpha if dropped".to_string(),
            res.items.iter().map(|it| it.alpha_if_dropped_raw).collect(),
        ),
    ];
    let mut book = ResultBook {
        tabs: vec![summary, per_item],
        outputs: vec![OutputTable {
            name: "Item diagnostics".into(),
            table: grouped_table(&names, &chart_cols, TableKind::Grouped),
        }],
        ..Default::default()
    };
    if matches!(res.omega.status, OmegaStatus::Heywood) {
        book.warnings.push(
            "One-factor ML fit reached the uniqueness boundary (0.005, Heywood case); interpret \
             McDonald's omega with caution."
                .into(),
        );
    }
    if !auto_reverse && res.items.iter().any(|it| it.reverse_flag) {
        let flagged: Vec<&str> = names
            .iter()
            .zip(&res.items)
            .filter(|(_, it)| it.reverse_flag)
            .map(|(nm, _)| nm.as_str())
            .collect();
        book.warnings.push(format!(
            "Item(s) negatively correlated with the rest of the scale (possible reverse scoring): \
             {}.",
            flagged.join(", ")
        ));
    }
    book.tabs.extend(cronbach_story(input, &names, &res, auto_reverse, conf));
    Ok(book)
}

/// Summary reliability tab: Cronbach's alpha, Feldt CI, McDonald's omega and scale summary.
fn summary_tab(
    input_name: &str,
    res: &Reliability,
    names: &[String],
    auto_reverse: bool,
    conf: f64,
    dropped_rows: usize,
) -> ResultTab {
    let mut tab = ResultTab::new("Reliability", vec!["Value".into()]);
    tab.row("Input table", vec![txt(input_name)]);
    tab.header("Cronbach's alpha");
    tab.row("Cronbach's alpha (raw)", vec![num(res.alpha_raw)]);
    tab.row("Standardized alpha", vec![num(res.alpha_std)]);
    tab.row(format!("{} of alpha (Feldt)", ci_label(conf)), vec![ci(res.ci)]);
    tab.row("Mean inter-item correlation", vec![num(res.mean_inter_item_r)]);

    tab.header("McDonald's omega (1-factor ML)");
    tab.row("McDonald's omega total (raw)", vec![num(res.omega.omega_raw)]);
    tab.row("McDonald's omega total (standardized)", vec![num(res.omega.omega_std)]);
    tab.row("One-factor model status", vec![txt(omega_status_label(&res.omega.status))]);
    if res.omega.dof > 0 && res.omega.chi2.is_finite() {
        tab.row("Goodness-of-fit chi-square", vec![num(res.omega.chi2)]);
        tab.row("Goodness-of-fit df", vec![int(res.omega.dof)]);
        tab.row("Goodness-of-fit P value", vec![p(res.omega.p_fit)]);
    }

    tab.header("Scale summary");
    tab.row("Number of items", vec![int(res.k)]);
    tab.row("Complete respondents", vec![int(res.n)]);
    tab.row("Respondents left out (missing values)", vec![int(dropped_rows)]);
    tab.row("Total score mean", vec![num(res.total_mean)]);
    tab.row("Total score SD", vec![num(res.total_sd)]);
    let flagged: Vec<&str> = names
        .iter()
        .zip(&res.items)
        .filter(|(_, it)| if auto_reverse { it.reversed } else { it.reverse_flag })
        .map(|(nm, _)| nm.as_str())
        .collect();
    let label =
        if auto_reverse { "Items reversed automatically" } else { "Items flagged for reversal" };
    tab.row(label, vec![if flagged.is_empty() { txt("None") } else { txt(flagged.join(", ")) }]);
    tab
}

/// Per-item diagnostics tab: mean, SD, item-total r, item-rest r, alpha-if-dropped, loadings.
fn items_tab(names: &[String], res: &Reliability) -> ResultTab {
    let mut tab = ResultTab::new(
        "Item diagnostics",
        vec![
            "Mean".into(),
            "SD".into(),
            "Item-total r".into(),
            "Item-rest r".into(),
            "Alpha if dropped (raw)".into(),
            "Alpha if dropped (std.)".into(),
            "1-factor loading".into(),
            "Uniqueness".into(),
            "Status".into(),
        ],
    );
    for (name, it) in names.iter().zip(&res.items) {
        let status = if it.reversed {
            "Reversed"
        } else if it.reverse_flag {
            "Check reversal"
        } else {
            "OK"
        };
        tab.row(
            name.clone(),
            vec![
                num(it.mean),
                num(it.sd),
                num(it.item_total_r),
                num(it.item_rest_r),
                if it.alpha_if_dropped_raw.is_finite() {
                    num(it.alpha_if_dropped_raw)
                } else {
                    ResultValue::Empty
                },
                if it.alpha_if_dropped_std.is_finite() {
                    num(it.alpha_if_dropped_std)
                } else {
                    ResultValue::Empty
                },
                if it.loading.is_finite() { num(it.loading) } else { ResultValue::Empty },
                if it.uniqueness.is_finite() { num(it.uniqueness) } else { ResultValue::Empty },
                txt(status),
            ],
        );
    }
    tab
}

/// Narrative results explaining internal consistency, omega, and flagged/influential items.
fn cronbach_story(
    input: &AnalysisInput<'_>,
    names: &[String],
    res: &Reliability,
    auto_reverse: bool,
    conf: f64,
) -> Option<ResultTab> {
    let mut n = Narrative::new(input.params);
    let digits = read_output(input.params).0;
    let f = |v: f64| format_sig(v, digits);
    let level = ci_label(conf).replace(" CI", " confidence interval");
    n.question(format!(
        "How internally consistent are the {} items across {} complete respondents?",
        res.k, res.n
    ));
    let alpha_ci = crate::narrative::with_interval(
        res.alpha_raw,
        Some((res.ci.lower, res.ci.upper)),
        &level,
        digits,
    );
    n.say(format!(
        "Raw Cronbach's alpha = {alpha_ci} (standardized alpha = {}, mean inter-item r = {}).",
        f(res.alpha_std),
        f(res.mean_inter_item_r)
    ));
    if res.omega.omega_raw.is_finite() {
        let heywood = if matches!(res.omega.status, OmegaStatus::Heywood) {
            " (the one-factor model reached a Heywood uniqueness boundary of 0.005)"
        } else {
            ""
        };
        n.say(format!(
            "McDonald's omega total from a one-factor maximum-likelihood model = {} (standardized \
             omega = {}){heywood}.",
            f(res.omega.omega_raw),
            f(res.omega.omega_std)
        ));
    } else {
        n.say(format!(
            "McDonald's omega was not computed ({}).",
            omega_status_label(&res.omega.status).to_lowercase()
        ));
    }
    let special: Vec<&str> = names
        .iter()
        .zip(&res.items)
        .filter(|(_, it)| if auto_reverse { it.reversed } else { it.reverse_flag })
        .map(|(nm, _)| nm.as_str())
        .collect();
    if !special.is_empty() {
        if auto_reverse {
            n.say(format!(
                "The following item(s) were reversed automatically before scoring: {}.",
                special.join(", ")
            ));
        } else {
            n.say(format!(
                "Warning: {} correlated negatively with the rest of the scale and may need to be \
                 reverse-scored.",
                special.join(", ")
            ));
        }
    }
    if let Some((best_name, best_item)) = names
        .iter()
        .zip(&res.items)
        .filter(|(_, it)| it.alpha_if_dropped_raw.is_finite())
        .max_by(|a, b| a.1.alpha_if_dropped_raw.total_cmp(&b.1.alpha_if_dropped_raw))
        && best_item.alpha_if_dropped_raw > res.alpha_raw + 0.01
    {
        n.say(format!(
            "Dropping {best_name} would raise Cronbach's alpha from {} to {}.",
            f(res.alpha_raw),
            f(best_item.alpha_if_dropped_raw)
        ));
    }
    n.finish()
}
