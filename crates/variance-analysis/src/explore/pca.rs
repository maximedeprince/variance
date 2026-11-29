//! Principal component analysis: eigenvalues, loadings and scores; the components kept by
//! Kaiser's rule or parallel analysis.

use crate::build::{ci, ci_label, int, num, p, txt, xy_table};
use crate::input::{is_categorical, mv_numeric};
use crate::spec::{ParamKind, ParamSpec, read_confidence};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_core::table::{DataTable, GridCol, TableKind, YFormat};
use variance_stats::pca::{ComponentSelection, Pca, pca};

// ------------------------------------------------------------------ PCA
/// The options of the analysis *Principal Component Analysis (PCA)*.
pub(super) fn pca_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "variables",
            "Variables (empty = all continuous)",
            "Data",
            ParamKind::Datasets,
        ),
        ParamSpec {
            help: "Optional: regress this variable on the selected components (principal component regression). It is left out of the PCA.",
            ..ParamSpec::new("dependent", "Dependent variable (PCR)", "Data", ParamKind::Text(""))
        },
        ParamSpec::new(
            "method",
            "Method",
            "Data",
            ParamKind::Choice {
                default: "standardize",
                options: &[
                    ("standardize", "Standardize: center and scale (correlation matrix)"),
                    ("center", "Center only (covariance matrix)"),
                ],
            },
        ),
        ParamSpec::new(
            "selection",
            "Select principal components",
            "Components",
            ParamKind::Choice {
                default: "parallel",
                options: &[
                    ("parallel", "Parallel analysis (Monte Carlo)"),
                    ("kaiser", "Kaiser rule (eigenvalues above 1)"),
                    ("threshold", "Eigenvalues greater than"),
                    ("fixed", "Fixed number of components"),
                    ("variance", "Components explaining at least this % of variance"),
                ],
            },
        ),
        ParamSpec::new(
            "threshold",
            "Value (threshold, number or %)",
            "Components",
            ParamKind::Number { default: 1.0, min: 0.0, max: 1e6 },
        ),
        ParamSpec::new(
            "simulations",
            "Parallel analysis: simulations",
            "Components",
            ParamKind::Integer { default: 200, min: 10, max: 10000 },
        ),
        ParamSpec::new(
            "percentile",
            "Parallel analysis: percentile",
            "Components",
            ParamKind::Number { default: 95.0, min: 50.0, max: 99.9 },
        ),
        ParamSpec::new(
            "seed",
            "Random seed",
            "Components",
            ParamKind::Integer { default: 1, min: 0, max: i64::MAX },
        ),
    ]
}

/// Runs the analysis *Principal Component Analysis (PCA)*.
pub(super) fn run_pca(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let Variables { vars, cols, dependent, warnings } = read_variables(input)?;
    let dep_col: Option<Vec<f64>> = dependent.map(|d| mv_numeric(t, d));
    let used = t.used_rows();
    let kept: Vec<usize> = (0..used)
        .filter(|&r| {
            cols.iter().all(|c| c[r].is_finite())
                && dep_col.as_ref().is_none_or(|c| c[r].is_finite())
        })
        .collect();
    let rows: Vec<Vec<f64>> = kept.iter().map(|&r| cols.iter().map(|c| c[r]).collect()).collect();
    let standardize = input.params.str("method", "standardize") == "standardize";
    let r = pca(&rows, standardize, selection_rule(input))?;
    let names: Vec<String> = vars.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let pcs: Vec<String> = (1..=names.len()).map(|i| format!("PC{i}")).collect();
    let mut tabs = vec![components_tab(input, &r, &pcs)];
    tabs.extend(loading_tabs(&r, &names, &pcs));
    let row_titles =
        kept.iter().map(|&row| t.row_titles.get(row).cloned().unwrap_or_default()).collect();
    let outputs = plots(&r, &names, row_titles);
    if let (Some(dep), Some(y_all)) = (dependent, dep_col.as_ref()) {
        let y: Vec<f64> = kept.iter().map(|&row| y_all[row]).collect();
        tabs.push(regression_tab(input, &r, &t.datasets[dep].title, &y)?);
    }
    Ok(ResultBook { tabs, outputs, warnings, ..Default::default() })
}

/// The variables of the analysis.
struct Variables {
    /// Data sets of the variables analyzed, in table order.
    vars: Vec<usize>,
    /// Their values, one column per variable.
    cols: Vec<Vec<f64>>,
    /// Data set of the dependent variable of the principal component regression.
    dependent: Option<usize>,
    warnings: Vec<String>,
}

/// Reads the variables: the continuous ones chosen (all by default) other than the
/// dependent variable, without the constant ones.
fn read_variables(input: &AnalysisInput<'_>) -> AnalysisResult<Variables> {
    let t = input.table;
    // Principal component regression: the dependent variable is named by its title.
    let dep_name = input.params.str("dependent", "").trim().to_string();
    let dependent: Option<usize> = (!dep_name.is_empty())
        .then(|| t.datasets.iter().position(|d| d.title.eq_ignore_ascii_case(&dep_name)))
        .flatten();
    if !dep_name.is_empty() && dependent.is_none() {
        return Err(input_err(format!("no variable named '{dep_name}'")));
    }
    let vars: Vec<usize> = crate::input::datasets_param(input, "variables")
        .into_iter()
        .filter(|&d| {
            !is_categorical(t, d)
                && t.variable_type(d) != variance_core::table::VariableType::Label
                && Some(d) != dependent
        })
        .collect();
    let cols: Vec<Vec<f64>> = vars.iter().map(|&d| mv_numeric(t, d)).collect();
    // A constant variable has no variance (standardizing it would divide by 0): left out.
    let constant: Vec<usize> = (0..vars.len())
        .filter(|&j| {
            let v: Vec<f64> = cols[j].iter().copied().filter(|x| x.is_finite()).collect();
            v.windows(2).all(|w| w[0] == w[1])
        })
        .collect();
    let mut warnings = Vec::new();
    if !constant.is_empty() {
        warnings.push(format!(
            "Constant variables left out: {}",
            constant
                .iter()
                .map(|&j| t.datasets[vars[j]].title.clone())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    let keep: Vec<usize> = (0..vars.len()).filter(|j| !constant.contains(j)).collect();
    let vars: Vec<usize> = keep.iter().map(|&j| vars[j]).collect();
    let cols: Vec<Vec<f64>> = keep.iter().map(|&j| cols[j].clone()).collect();
    if vars.len() < 2 {
        return Err(input_err("PCA needs at least two continuous variables that vary"));
    }
    Ok(Variables { vars, cols, dependent, warnings })
}

/// The rule that selects the components to keep.
fn selection_rule(input: &AnalysisInput<'_>) -> ComponentSelection {
    let thr = input.params.f64("threshold", 1.0);
    match input.params.str("selection", "parallel") {
        "kaiser" => ComponentSelection::Kaiser,
        "threshold" => ComponentSelection::EigenvalueAbove(thr),
        "fixed" => ComponentSelection::Fixed(thr.max(1.0) as usize),
        "variance" => ComponentSelection::VarianceExplained(thr / 100.0),
        _ => ComponentSelection::ParallelAnalysis {
            simulations: input.params.usize("simulations", 200),
            percentile: input.params.f64("percentile", 95.0) / 100.0,
            seed: input.params.usize("seed", 1) as u64,
        },
    }
}

/// The components: eigenvalues, proportions of the variance, thresholds of the parallel
/// analysis and the components selected.
fn components_tab(input: &AnalysisInput<'_>, r: &Pca, pcs: &[String]) -> ResultTab {
    let mut summary = ResultTab::new("Components", pcs.to_vec());
    summary.row("Eigenvalue", r.eigenvalues.iter().map(|v| num(*v)).collect());
    summary
        .row("Proportion of variance (%)", r.proportion.iter().map(|v| num(100.0 * v)).collect());
    summary.row("Cumulative proportion (%)", r.cumulative.iter().map(|v| num(100.0 * v)).collect());
    if let Some(th) = &r.parallel_thresholds {
        summary.row("Parallel analysis threshold", th.iter().map(|v| num(*v)).collect());
    }
    summary.row(
        "Selected",
        (0..pcs.len()).map(|i| txt(if i < r.selected { "Yes" } else { "No" })).collect(),
    );
    if input.params.str("selection", "parallel") == "kaiser"
        && input.params.str("method", "standardize") != "standardize"
    {
        summary.row(
            "Note",
            vec![txt(
                "Kaiser's rule (eigenvalue > 1) assumes standardized variables; centered only, the eigenvalues depend on the units",
            )],
        );
    }
    summary
}

/// The loadings and the eigenvectors: one row per variable, one column per component.
fn loading_tabs(r: &Pca, names: &[String], pcs: &[String]) -> [ResultTab; 2] {
    let mut loadings = ResultTab::new("Loadings", pcs.to_vec());
    let mut vectors = ResultTab::new("Eigenvectors", pcs.to_vec());
    for (i, n) in names.iter().enumerate() {
        loadings.row(n.clone(), r.loadings[i].iter().map(|v| num(*v)).collect());
        vectors.row(n.clone(), r.eigenvectors[i].iter().map(|v| num(*v)).collect());
    }
    [loadings, vectors]
}

/// The graphs: score plot, scree plot, loading plot and biplot, then the scores on every
/// component, titled by `row_titles` (those of the observations in the table).
fn plots(r: &Pca, names: &[String], row_titles: Vec<String>) -> Vec<OutputTable> {
    let x: Vec<f64> = r.scores.iter().map(|s| s[0]).collect();
    let y: Vec<f64> = r.scores.iter().map(|s| s[1]).collect();
    let scores = xy_table("PC1", &x, &[("PC2".into(), y)]);
    let scree = xy_table(
        "Component",
        &(1..=names.len()).map(|i| i as f64).collect::<Vec<_>>(),
        &[("Eigenvalue".into(), r.eigenvalues.clone())],
    );
    let lx: Vec<f64> = r.loadings.iter().map(|l| l[0]).collect();
    let mut loading_plot = xy_table(
        "PC1 loading",
        &lx,
        &[("PC2 loading".into(), r.loadings.iter().map(|l| l[1]).collect())],
    );
    loading_plot.row_titles = names.to_vec();
    loading_plot.row_titles.resize(loading_plot.n_rows, String::new());
    vec![
        OutputTable { name: "Score plot".into(), table: scores },
        OutputTable { name: "Scree plot".into(), table: scree },
        OutputTable { name: "Loading plot".into(), table: loading_plot },
        OutputTable { name: "Biplot".into(), table: biplot(r, names) },
        OutputTable { name: "Scores".into(), table: scores_table(r, row_titles) },
    ]
}

/// Biplot: scores and loadings (scaled to the range of the scores) on the same axes.
fn biplot(r: &Pca, names: &[String]) -> DataTable {
    let max_score =
        r.scores.iter().flat_map(|s| s.iter().take(2)).fold(0.0f64, |m, v| m.max(v.abs()));
    let max_load =
        r.loadings.iter().flat_map(|l| l.iter().take(2)).fold(0.0f64, |m, v| m.max(v.abs()));
    let k = if max_load > 0.0 { 0.9 * max_score / max_load } else { 1.0 };
    let n_obs = r.scores.len();
    let mut bx: Vec<f64> = r.scores.iter().map(|s| s[0]).collect();
    bx.extend(r.loadings.iter().map(|l| k * l[0]));
    let mut score_y: Vec<f64> = r.scores.iter().map(|s| s[1]).collect();
    score_y.extend(std::iter::repeat_n(f64::NAN, names.len()));
    let mut load_y: Vec<f64> = vec![f64::NAN; n_obs];
    load_y.extend(r.loadings.iter().map(|l| k * l[1]));
    let mut biplot =
        xy_table("PC1", &bx, &[("Scores".into(), score_y), ("Loadings (scaled)".into(), load_y)]);
    biplot.row_titles =
        std::iter::repeat_n(String::new(), n_obs).chain(names.iter().cloned()).collect();
    biplot.row_titles.resize(biplot.n_rows, String::new());
    biplot
}

/// The scores on every component, one row per observation, for further analyses.
fn scores_table(r: &Pca, row_titles: Vec<String>) -> DataTable {
    let n_obs = r.scores.len();
    let n_pc = r.eigenvalues.len();
    let mut all_scores =
        DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 0, n_obs);
    for j in 0..n_pc {
        all_scores.push_dataset(&format!("PC{}", j + 1));
    }
    for (i, sc) in r.scores.iter().enumerate() {
        for (j, v) in sc.iter().take(n_pc).enumerate() {
            all_scores.set_number(GridCol::Y(j, 0), i, *v);
        }
    }
    all_scores.row_titles = row_titles;
    all_scores.row_titles.resize(all_scores.n_rows, String::new());
    all_scores
}

/// Principal component regression: the dependent variable `y` fitted on the scores of the
/// selected components (PC1 when the rule selects none).
fn regression_tab(
    input: &AnalysisInput<'_>,
    r: &Pca,
    dependent: &str,
    y: &[f64],
) -> AnalysisResult<ResultTab> {
    let m = r.selected.max(1);
    let comps: Vec<Vec<f64>> = (0..m).map(|j| r.scores.iter().map(|s| s[j]).collect()).collect();
    let x = variance_stats::logistic::design_with_intercept(&comps);
    let conf = read_confidence(input.params);
    let fit = variance_stats::multireg::multiple_linear(&x, y, None, Some(0), conf)?;
    let mut pcr = ResultTab::new(
        "Principal component regression",
        vec!["Estimate".into(), "Std. Error".into(), ci_label(conf), "P value".into()],
    );
    pcr.row(format!("Dependent variable: {dependent}"), vec![]);
    for (i, label) in std::iter::once("Intercept".to_string())
        .chain((1..=m).map(|j| format!("PC{j}")))
        .enumerate()
    {
        pcr.row(label, vec![num(fit.coef[i]), num(fit.se[i]), ci(fit.ci[i]), p(fit.p[i])]);
    }
    pcr.header("Goodness of fit");
    pcr.row("R squared", vec![num(fit.r_squared)]);
    pcr.row("Adjusted R squared", vec![num(fit.adj_r_squared)]);
    pcr.row("Sy.x", vec![num(fit.syx)]);
    pcr.row("F test P value", vec![p(fit.f_test.3)]);
    pcr.row("Components used", vec![int(m)]);
    if r.selected == 0 {
        pcr.row("Note", vec![txt("No component met the selection rule: PC1 is used")]);
    }
    Ok(pcr)
}
