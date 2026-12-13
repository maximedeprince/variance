//! Comparison of two or more ROC curves with DeLong's nonparametric test: several markers
//! measured on the same subjects (paired), or one marker compared across independent groups.

use crate::build::{ci, ci_label, int, num, p, significant, stars, txt, xy_table};
use crate::input::{dataset_param, is_categorical, mv_category};
use crate::narrative::Narrative;
use crate::spec::{
    ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence, read_output,
};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::format::format_sig;
use variance_core::results::{Curve, OutputTable, ResultBook, ResultTab, ResultValue};
use variance_core::table::{DataTable, VariableType};
use variance_stats::padjust::PAdjust;
use variance_stats::roc::{DelongComparison, RocDirection, delong_paired, delong_unpaired};

/// The options of the analysis *Compare ROC Curves (DeLong)*.
pub(super) fn roc_compare_params() -> Vec<ParamSpec> {
    let (design, opts) = ("Experimental Design", "Options");
    vec![
        ParamSpec::new(
            "design",
            "Experimental design",
            design,
            ParamKind::Choice {
                default: "paired",
                options: &[
                    ("paired", "Several markers measured on the same subjects"),
                    ("unpaired", "One marker in independent groups of subjects"),
                ],
            },
        ),
        ParamSpec::new(
            "outcome",
            "Diagnosis variable (0 = control, 1 = patient)",
            design,
            ParamKind::Dataset(0),
        ),
        ParamSpec {
            help: "Leave empty to compare every other numeric variable of the table.",
            ..ParamSpec::new("markers", "Markers to compare", design, ParamKind::Datasets)
                .disabled_when(&[("design", &["unpaired"])])
        },
        ParamSpec::new("marker", "Marker variable", design, ParamKind::Dataset(1))
            .disabled_when(&[("design", &["paired"])]),
        ParamSpec::new("group", "Grouping variable", design, ParamKind::Dataset(2))
            .disabled_when(&[("design", &["paired"])]),
        ParamSpec {
            help: "Automatic direction chooses higher or lower per curve so that AUC >= 0.5; on the same data this is optimistic.",
            ..ParamSpec::new(
                "direction",
                "Patients have",
                opts,
                ParamKind::Choice {
                    default: "higher",
                    options: &[
                        ("higher", "Higher values than controls"),
                        ("lower", "Lower values than controls"),
                        ("auto", "Automatic per curve (optimistic)"),
                    ],
                },
            )
        },
        ParamSpec::new(
            "correction",
            "Multiple comparisons correction",
            opts,
            ParamKind::Choice {
                default: "holm",
                options: &[
                    ("holm", "Holm"),
                    ("bonferroni", "Bonferroni"),
                    ("holm_sidak", "Holm-Šídák"),
                    ("fdr_bh", "Benjamini-Hochberg (FDR)"),
                    ("none", "None (no correction)"),
                ],
            },
        ),
        ParamSpec::new(
            "percent",
            "Plot sensitivity and specificity as percentages",
            opts,
            ParamKind::Bool(true),
        ),
        confidence_param(),
        alpha_param(),
    ]
}

/// Extracted binary diagnosis column: `Some(true)` for a patient, `Some(false)` for a
/// control, `None` when missing.
fn read_outcome(t: &DataTable, col: usize) -> AnalysisResult<Vec<Option<bool>>> {
    if col >= t.datasets.len() {
        return Err(input_err("choose a diagnosis variable"));
    }
    if t.variable_type(col) == VariableType::Label {
        return Err(input_err("the diagnosis variable must contain 0/1 values or two categories"));
    }
    let n = t.used_rows();
    if is_categorical(t, col) {
        let (levels, codes) = mv_category(t, col);
        if levels.len() != 2 {
            return Err(input_err(format!(
                "the diagnosis variable must have exactly two categories (found {})",
                levels.len()
            )));
        }
        return Ok((0..n).map(|r| codes.get(r).copied().flatten().map(|c| c == 1)).collect());
    }
    let mut out = Vec::with_capacity(n);
    for r in 0..n {
        match t.value(col, 0, r) {
            None => out.push(None),
            Some(0.0) => out.push(Some(false)),
            Some(1.0) => out.push(Some(true)),
            Some(v) => {
                return Err(input_err(format!(
                    "the diagnosis variable must be 0 (control) or 1 (patient); row {} has {v}",
                    r + 1
                )));
            }
        }
    }
    Ok(out)
}

/// Parses the direction option.
fn read_direction(key: &str) -> RocDirection {
    match key {
        "lower" => RocDirection::Lower,
        "auto" => RocDirection::Auto,
        _ => RocDirection::Higher,
    }
}

/// Parses the multiplicity adjustment option.
fn read_correction(key: &str) -> PAdjust {
    match key {
        "bonferroni" => PAdjust::Bonferroni,
        "holm_sidak" => PAdjust::HolmSidak,
        "fdr_bh" => PAdjust::BenjaminiHochberg,
        "none" => PAdjust::None,
        _ => PAdjust::Holm,
    }
}

/// Selected marker columns for a paired design.
fn paired_marker_cols(input: &AnalysisInput<'_>, outcome: usize) -> AnalysisResult<Vec<usize>> {
    let t = input.table;
    let raw = input.params.numbers("markers");
    let cols: Vec<usize> = if raw.is_empty() {
        input
            .datasets
            .iter()
            .copied()
            .filter(|&d| d != outcome && t.variable_type(d) == VariableType::Continuous)
            .collect()
    } else {
        raw.iter().map(|&v| v as usize).filter(|&d| d < t.datasets.len() && d != outcome).collect()
    };
    if cols.len() < 2 {
        return Err(input_err(
            "comparing correlated ROC curves needs at least two numeric marker columns",
        ));
    }
    for &d in &cols {
        if t.variable_type(d) != VariableType::Continuous {
            return Err(input_err(format!("marker '{}' must be numeric", t.datasets[d].title)));
        }
    }
    Ok(cols)
}

/// Extracted complete-case paired marker data.
struct PairedData {
    names: Vec<String>,
    is_case: Vec<bool>,
    markers: Vec<Vec<f64>>,
    excluded: usize,
}

/// Extracted independent-group marker data.
struct UnpairedData {
    names: Vec<String>,
    groups: Vec<(Vec<f64>, Vec<f64>)>,
    excluded: usize,
}

/// Extracts paired data (listwise complete across diagnosis and all selected markers) and
/// counts rows excluded for missing values.
fn extract_paired(
    input: &AnalysisInput<'_>,
    outcome_col: usize,
    outcome: &[Option<bool>],
) -> AnalysisResult<PairedData> {
    let t = input.table;
    let cols = paired_marker_cols(input, outcome_col)?;
    let names: Vec<String> = cols.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let mut is_case = Vec::new();
    let mut markers: Vec<Vec<f64>> = vec![Vec::new(); cols.len()];
    let mut excluded = 0usize;
    for (r, &diag) in outcome.iter().enumerate() {
        let vals: Vec<Option<f64>> = cols.iter().map(|&d| t.value(d, 0, r)).collect();
        let any_present = diag.is_some() || vals.iter().any(Option::is_some);
        if let Some(case) = diag
            && vals.iter().all(Option::is_some)
        {
            is_case.push(case);
            for (j, v) in vals.into_iter().enumerate() {
                markers[j].push(v.unwrap_or(f64::NAN));
            }
        } else if any_present {
            excluded += 1;
        }
    }
    Ok(PairedData { names, is_case, markers, excluded })
}

/// Extracts independent groups for a single marker and counts rows excluded for missing
/// values.
fn extract_unpaired(
    input: &AnalysisInput<'_>,
    outcome_col: usize,
    outcome: &[Option<bool>],
) -> AnalysisResult<UnpairedData> {
    let t = input.table;
    let marker_col = dataset_param(input, "marker", 1);
    let group_col = dataset_param(input, "group", 2);
    if marker_col == outcome_col || group_col == outcome_col || marker_col == group_col {
        return Err(input_err(
            "choose three distinct columns: diagnosis, marker and grouping variable",
        ));
    }
    if marker_col >= t.datasets.len() || group_col >= t.datasets.len() {
        return Err(input_err("choose a marker variable and a grouping variable"));
    }
    if t.variable_type(marker_col) != VariableType::Continuous {
        return Err(input_err(format!(
            "marker '{}' must be numeric",
            t.datasets[marker_col].title
        )));
    }
    let mut levels = t.levels(group_col);
    let numbers: Option<Vec<f64>> = levels.iter().map(|c| c.trim().parse().ok()).collect();
    if let Some(numbers) = numbers {
        let mut pairs: Vec<(f64, String)> = numbers.into_iter().zip(levels).collect();
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        levels = pairs.into_iter().map(|(_, c)| c).collect();
    }
    let mut buckets: Vec<(Vec<f64>, Vec<f64>)> = vec![(Vec::new(), Vec::new()); levels.len()];
    let mut excluded = 0usize;
    for (r, &diag) in outcome.iter().enumerate() {
        let val = t.value(marker_col, 0, r);
        let grp = t.category(group_col, r);
        let any_present = diag.is_some() || val.is_some() || grp.is_some();
        if let (Some(case), Some(x), Some(g)) = (diag, val, grp)
            && let Some(idx) = levels.iter().position(|l| l == &g)
        {
            if case {
                buckets[idx].1.push(x);
            } else {
                buckets[idx].0.push(x);
            }
        } else if any_present {
            excluded += 1;
        }
    }
    let mut names = Vec::new();
    let mut groups = Vec::new();
    for (name, (c, p)) in levels.into_iter().zip(buckets) {
        if !c.is_empty() || !p.is_empty() {
            names.push(name);
            groups.push((c, p));
        }
    }
    if groups.len() < 2 {
        return Err(input_err("at least two groups are needed to compare independent ROC curves"));
    }
    Ok(UnpairedData { names, groups, excluded })
}

/// Runs the analysis *Compare ROC Curves (DeLong)*.
pub(super) fn run_roc_compare(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let alpha = input.params.f64("alpha", 0.05);
    let paired = input.params.str("design", "paired") != "unpaired";
    let dir = read_direction(input.params.str("direction", "higher"));
    let corr = read_correction(input.params.str("correction", "holm"));
    let outcome_col = dataset_param(input, "outcome", 0);
    let outcome = read_outcome(input.table, outcome_col)?;

    let (names, comp, excluded) = if paired {
        let data = extract_paired(input, outcome_col, &outcome)?;
        let slices: Vec<&[f64]> = data.markers.iter().map(Vec::as_slice).collect();
        let comp = delong_paired(&data.is_case, &slices, dir, conf, corr)?;
        (data.names, comp, data.excluded)
    } else {
        let data = extract_unpaired(input, outcome_col, &outcome)?;
        let slices: Vec<(&[f64], &[f64])> =
            data.groups.iter().map(|(c, p)| (c.as_slice(), p.as_slice())).collect();
        let comp = delong_unpaired(&slices, dir, conf, corr)?;
        (data.names, comp, data.excluded)
    };

    let mut tabs = vec![
        areas_tab(&names, &comp, excluded, dir, conf),
        pairwise_tab(&names, &comp, corr, conf),
    ];
    if names.len() >= 3 {
        tabs.push(global_tab(&comp, alpha));
    }
    if comp.paired {
        tabs.push(covariance_tab(&names, &comp));
    }
    if let Some(story) = roc_compare_story(&names, &comp, excluded, dir, corr, input, conf) {
        tabs.push(story);
    }

    let pct = if input.params.bool("percent", true) { 100.0 } else { 1.0 };
    let (table, diag) = roc_overlay_output(&names, &comp, pct);
    Ok(ResultBook {
        tabs,
        outputs: vec![OutputTable { name: "ROC curves".into(), table }],
        curves: vec![diag],
        ..Default::default()
    })
}

/// Per-curve areas, DeLong standard errors, confidence intervals, sample sizes and caveats.
fn areas_tab(
    names: &[String],
    comp: &DelongComparison,
    excluded: usize,
    requested_dir: RocDirection,
    conf: f64,
) -> ResultTab {
    let mut tab = ResultTab::new(
        "Areas under the ROC curves",
        vec![
            "AUC".into(),
            "Std. Error".into(),
            ci_label(conf),
            "Controls".into(),
            "Patients".into(),
            "Direction".into(),
        ],
    );
    for (name, c) in names.iter().zip(&comp.curves) {
        let dir_txt = match c.direction {
            RocDirection::Lower => "Patients lower",
            RocDirection::Higher | RocDirection::Auto => "Patients higher",
        };
        tab.row(
            name.clone(),
            vec![
                num(c.auc),
                num(c.se),
                ci(c.ci),
                int(c.n_controls),
                int(c.n_patients),
                txt(dir_txt),
            ],
        );
    }
    tab.header("Data");
    tab.row(
        "Design",
        vec![txt(if comp.paired { "Paired (same subjects)" } else { "Independent groups" })],
    );
    let total_subjects: usize = if comp.paired {
        comp.curves[0].n_controls + comp.curves[0].n_patients
    } else {
        comp.curves.iter().map(|c| c.n_controls + c.n_patients).sum()
    };
    tab.row("Subjects analyzed", vec![int(total_subjects)]);
    tab.row("Subjects left out (missing values)", vec![int(excluded)]);
    if requested_dir == RocDirection::Auto {
        tab.row(
            "Note",
            vec![txt(
                "Automatic direction chooses AUC >= 0.5 per curve; on the same data this is optimistic.",
            )],
        );
    }
    if comp.curves.iter().any(|c| c.n_controls < 2 || c.n_patients < 2) {
        tab.row(
            "Note",
            vec![txt("DeLong's variance requires at least 2 controls and 2 patients per curve.")],
        );
    } else if comp.curves.iter().any(|c| c.variance == 0.0) {
        tab.row(
            "Note",
            vec![txt("A curve with AUC = 1 or 0 has zero DeLong variance; its Wald interval is degenerate.")],
        );
    }
    tab
}

/// Pairwise DeLong comparisons tab (z test for paired curves, Student t for independent).
fn pairwise_tab(names: &[String], comp: &DelongComparison, corr: PAdjust, conf: f64) -> ResultTab {
    let cols = if comp.paired {
        vec![
            "Difference".into(),
            "Std. Error".into(),
            ci_label(conf),
            "z".into(),
            "P value".into(),
            "Adjusted P".into(),
            "Summary".into(),
        ]
    } else {
        vec![
            "Difference".into(),
            "Std. Error".into(),
            ci_label(conf),
            "t".into(),
            "df".into(),
            "P value".into(),
            "Adjusted P".into(),
            "Summary".into(),
        ]
    };
    let mut tab = ResultTab::new("Pairwise comparisons", cols);
    let adj_name = if matches!(corr, PAdjust::None) { "no correction" } else { corr.label() };
    tab.row(format!("DeLong's test ({adj_name})"), vec![]);
    for pair in &comp.pairs {
        let label = format!("{} vs. {}", names[pair.i], names[pair.j]);
        let cells = if comp.paired {
            vec![
                num(pair.diff),
                num(pair.se),
                ci(pair.ci),
                num(pair.statistic),
                p(pair.p),
                p(pair.p_adjusted),
                stars(pair.p_adjusted),
            ]
        } else {
            vec![
                num(pair.diff),
                num(pair.se),
                ci(pair.ci),
                num(pair.statistic),
                num(pair.df.unwrap_or(f64::NAN)),
                p(pair.p),
                p(pair.p_adjusted),
                stars(pair.p_adjusted),
            ]
        };
        tab.row(label, cells);
    }
    tab
}

/// Global omnibus DeLong Wald test tab for three or more curves.
fn global_tab(comp: &DelongComparison, alpha: f64) -> ResultTab {
    let mut tab = ResultTab::new("Global test", vec!["Value".into()]);
    tab.header("DeLong's omnibus test (equality of all AUCs)");
    tab.row("Chi-square", vec![num(comp.global.chi_square)])
        .row("df", vec![int(comp.global.df)])
        .row("P value", vec![p(comp.global.p)])
        .row("Significance code", vec![stars(comp.global.p)])
        .row(
            format!("AUCs differ significantly at α = {alpha}"),
            vec![significant(comp.global.p, alpha)],
        );
    tab
}

/// DeLong covariance matrix tab for paired curves.
fn covariance_tab(names: &[String], comp: &DelongComparison) -> ResultTab {
    let mut tab = ResultTab::new("Covariance matrix", names.to_vec());
    for (i, name) in names.iter().enumerate() {
        tab.row(name.clone(), comp.covariance[i].iter().map(|&v| num(v)).collect());
    }
    tab
}

/// Stacked XY output table containing every ROC curve plus the diagonal reference curve.
fn roc_overlay_output(names: &[String], comp: &DelongComparison, pct: f64) -> (DataTable, Curve) {
    let total: usize = comp.curves.iter().map(|c| c.points.len()).sum();
    let mut x = Vec::with_capacity(total);
    let mut cols: Vec<(String, Vec<f64>)> =
        names.iter().map(|n| (n.clone(), vec![f64::NAN; total])).collect();
    let mut row = 0usize;
    for (k, c) in comp.curves.iter().enumerate() {
        for &(fpr, tpr) in &c.points {
            x.push(pct * fpr);
            cols[k].1[row] = pct * tpr;
            row += 1;
        }
    }
    let x_title = if pct > 1.0 { "100% - Specificity%" } else { "1 - Specificity" };
    let table = xy_table(x_title, &x, &cols);
    let diag = Curve {
        name: "Random classifier".into(),
        dataset: None,
        points: vec![(0.0, 0.0), (pct, pct)],
        on_output: Some(0),
        ..Default::default()
    };
    (table, diag)
}

/// Narrative results of the ROC comparison.
fn roc_compare_story(
    names: &[String],
    comp: &DelongComparison,
    excluded: usize,
    requested_dir: RocDirection,
    corr: PAdjust,
    input: &AnalysisInput<'_>,
    conf: f64,
) -> Option<ResultTab> {
    let mut n = Narrative::new(input.params);
    let digits = read_output(input.params).0;
    let f = |v: f64| format_sig(v, digits);
    let level = ci_label(conf).replace(" CI", " confidence interval");
    n.question(if comp.paired {
        "Do these diagnostic markers have different areas under the ROC curve?"
    } else {
        "Does the diagnostic marker perform differently across the groups?"
    });
    let summaries: Vec<String> = names
        .iter()
        .zip(&comp.curves)
        .map(|(name, c)| {
            if let ResultValue::Interval(lo, hi) = ci(c.ci)
                && lo.is_finite()
                && hi.is_finite()
            {
                format!("{name}: AUC = {} ({level}: {} to {})", f(c.auc), f(lo), f(hi))
            } else {
                format!("{name}: AUC = {}", f(c.auc))
            }
        })
        .collect();
    n.say(format!("{}.", summaries.join("; ")));
    if names.len() >= 3 {
        n.test(
            comp.global.p,
            "all curves had the same true AUC",
            "AUCs at least this far apart",
            "Overall, the difference among the curves is",
        );
    } else if let Some(pair) = comp.pairs.first() {
        let diff_text = if pair.ci.lower.is_finite() && pair.ci.upper.is_finite() {
            format!(
                "Difference ({} − {}) = {} ({level}: {} to {}).",
                names[pair.i],
                names[pair.j],
                f(pair.diff),
                f(pair.ci.lower),
                f(pair.ci.upper)
            )
        } else {
            format!("Difference ({} − {}) = {}.", names[pair.i], names[pair.j], f(pair.diff))
        };
        n.say(diff_text);
        n.test(
            pair.p,
            "the two curves had the same true AUC",
            "a difference at least this large",
            "The difference between the two AUCs is",
        );
    }
    if names.len() >= 3 && !matches!(corr, PAdjust::None) {
        n.say(format!(
            "Pairwise comparisons were adjusted for multiplicity with {}.",
            corr.label()
        ));
    }
    if excluded > 0 {
        n.say(format!("{excluded} subject(s) with a missing value were excluded from all curves."));
    }
    if requested_dir == RocDirection::Auto {
        n.say(
            "Direction was chosen automatically per curve (AUC ≥ 0.5), which is optimistic on \
             the same sample.",
        );
    }
    n.finish()
}
