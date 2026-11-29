//! Two-way ANOVA: ordinary (Type III sums of squares, valid for unbalanced data) or with
//! repeated measures on one or both factors (GLM or mixed model).

use super::{AnovaRow, covariance_param, f_cells, mc_test, padjust_of, rm_method_param};
use crate::build::{ci, ci_label, num, p, stars, txt};
use crate::input::{Grouped, grouped};
use crate::spec::{ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{PlotComparison, ResultBook, ResultTab, ResultValue};
use variance_core::table::DataTable;
use variance_stats::anova::{self, RmFactors};
use variance_stats::descriptive::{mean, sd};
use variance_stats::glm::{FactorialObs, factorial_anova};
use variance_stats::multcomp::{self, Comparison, GroupStats, McTest};
use variance_stats::padjust::adjust;

// ------------------------------------------------------------------ two-way ANOVA
/// The options of the analysis *Two-Way ANOVA*.
pub(super) fn anova2_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "rm",
            "Repeated measures",
            "RM Design",
            ParamKind::Choice {
                default: "none",
                options: &[
                    ("none", "No matching: ordinary two-way ANOVA"),
                    (
                        "rows",
                        "Each column represents a subject group measured at every row (RM by row factor)",
                    ),
                    ("both", "Both factors are repeated measures"),
                ],
            },
        ),
        rm_method_param(),
        covariance_param().disabled_when(&[("rm", &["none", "both"])]),
        ParamSpec::new(
            "interaction",
            "Fit the full model (with interaction)",
            "Model",
            ParamKind::Bool(true),
        ),
        ParamSpec::new(
            "row_name",
            "Name of the row factor",
            "Factor Names",
            ParamKind::Text("Row Factor"),
        ),
        ParamSpec::new(
            "col_name",
            "Name of the column factor",
            "Factor Names",
            ParamKind::Text("Column Factor"),
        ),
        ParamSpec::new(
            "comparisons",
            "Multiple comparisons",
            "Multiple Comparisons",
            ParamKind::Choice {
                default: "within_rows",
                options: &[
                    ("none", "None"),
                    ("within_rows", "Pairs of cells within each row"),
                    ("within_cols", "Pairs of cells within each column"),
                    ("main_cols", "Column means (main effect of the columns)"),
                    ("main_rows", "Row means (main effect of the rows)"),
                ],
            },
        ),
        ParamSpec::new(
            "mc_test",
            "Test",
            "Multiple Comparisons",
            ParamKind::Choice {
                default: "sidak",
                options: &[
                    ("tukey", "Tukey"),
                    ("sidak", "Šídák"),
                    ("bonferroni", "Bonferroni"),
                    ("holm_sidak", "Holm-Šídák"),
                    ("hochberg", "Hochberg (step-up)"),
                    ("fisher", "Fisher's LSD"),
                    ("fdr_bky", "FDR, two-stage method (BKY)"),
                    ("fdr_bh", "FDR: Benjamini and Hochberg"),
                ],
            },
        ),
        ParamSpec::new(
            "family",
            "Family",
            "Multiple Comparisons",
            ParamKind::Choice {
                default: "per_row",
                options: &[
                    ("per_row", "One family per row (or column)"),
                    ("all", "A single family of comparisons"),
                ],
            },
        ),
        confidence_param(),
        alpha_param(),
    ]
}

/// Runs the analysis *Two-Way ANOVA*.
pub(super) fn run_anova2(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let alpha = input.params.f64("alpha", 0.05);
    let g = grouped(input.table, &input.datasets);
    if g.rows.len() < 2 || g.cols.len() < 2 {
        return Err(input_err("two-way ANOVA needs at least two rows and two data sets"));
    }
    let row_name = input.params.str("row_name", "Row Factor").to_string();
    let col_name = input.params.str("col_name", "Column Factor").to_string();
    let names = (row_name.as_str(), col_name.as_str());
    let rm = input.params.str("rm", "none");
    let mut book = ResultBook::default();
    let cols = vec![
        "SS".into(),
        "DF".into(),
        "MS".into(),
        "F".into(),
        "DFd".into(),
        "P value".into(),
        "Summary".into(),
        "Share of the total variation (%)".into(),
    ];
    let mut table = ResultTab::new("ANOVA table", cols);
    // Repeated measures with unequal replicates or a non-CS covariance structure use the mixed model.
    let use_mixed = {
        let method = input.params.str("rm_method", "auto");
        let cov = input.params.str("covariance", "cs");
        let counts: Vec<usize> = g.cells.iter().flatten().map(Vec::len).collect();
        let unbalanced = counts.iter().any(|&c| c != counts[0]);
        (rm == "rows" && cov != "cs") || method == "mixed" || (method == "auto" && unbalanced)
    };
    let (mse, df_err) = if rm == "none" {
        ordinary_rows(input, &g, names, &mut table)?
    } else if use_mixed {
        mixed_rows(input, rm == "both", names, &mut table)?
    } else {
        repeated_measures_rows(&g, rm == "both", names, &mut table)?
    };
    let story = crate::narrative::factorial_anova(
        &table,
        input.params,
        &[row_name.as_str(), col_name.as_str()],
        input.params.bool("interaction", true),
    );
    book.tabs.push(table);
    // Cell means.
    let mut means = ResultTab::new("Cell means", g.cols.clone());
    for (r, name) in g.rows.iter().enumerate() {
        means.row(name.clone(), g.cells[r].iter().map(|c| num(mean(c))).collect());
    }
    book.tabs.push(means);
    let comparisons = input.params.str("comparisons", "within_rows");
    let settings = McSettings {
        test: mc_test(input.params.str("mc_test", "sidak")),
        mse,
        df_err,
        alpha,
        conf,
    };
    let mut families = comparison_families(&g, comparisons, &settings);
    if input.params.str("family", "per_row") == "all" && families.len() > 1 {
        adjust_across_families(&mut families, &settings);
    }
    if !families.is_empty() {
        let tab = comparisons_tab(input, &families, comparisons, &settings, &mut book);
        book.tabs.push(tab);
    }
    book.tabs.extend(story);
    Ok(book)
}

/// Ordinary two-way ANOVA (Type III sums of squares): fills the ANOVA table and returns the
/// mean square and the degrees of freedom of the residual.
fn ordinary_rows(
    input: &AnalysisInput<'_>,
    g: &Grouped,
    (row_name, col_name): (&str, &str),
    table: &mut ResultTab,
) -> AnalysisResult<(f64, f64)> {
    let mut obs = Vec::new();
    for (r, row) in g.cells.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            for &y in cell {
                obs.push(FactorialObs { levels: vec![r, c], y });
            }
        }
    }
    let a = factorial_anova(
        &[g.rows.len(), g.cols.len()],
        &[row_name.to_string(), col_name.to_string()],
        &obs,
        input.params.bool("interaction", true),
    )?;
    let order: Vec<usize> =
        if a.terms.len() == 3 { vec![2, 0, 1] } else { (0..a.terms.len()).collect() };
    for &i in &order {
        let tm = &a.terms[i];
        let name = if tm.factors.len() == 2 { "Interaction".to_string() } else { tm.name.clone() };
        let (n, c) = AnovaRow {
            name: &name,
            ss: tm.ss,
            df: tm.df,
            ms: tm.ms,
            f: tm.f,
            dfd: a.df_residual,
            p: tm.p,
        }
        .cells(a.ss_total);
        table.row(n, c);
    }
    table.row("Residual", vec![num(a.ss_residual), num(a.df_residual), num(a.ms_residual)]);
    table.row("Total", vec![num(a.ss_total), num(a.n as f64 - 1.0)]);
    Ok((a.ms_residual, a.df_residual))
}

/// Repeated measures by a mixed-effects model (REML), for unbalanced designs or general
/// within-subject covariance structures: fills the ANOVA table and returns the mean square
/// and degrees of freedom of the error.
fn mixed_rows(
    input: &AnalysisInput<'_>,
    both: bool,
    (row_name, col_name): (&str, &str),
    table: &mut ResultTab,
) -> AnalysisResult<(f64, f64)> {
    let cov = if both {
        variance_stats::mixed::CovarianceStructure::CompoundSymmetry
    } else {
        variance_stats::mixed::CovarianceStructure::from_key(input.params.str("covariance", "cs"))
    };
    let fit = anova2_mixed(
        input.table,
        &input.datasets,
        both,
        input.params.bool("interaction", true),
        (col_name, row_name),
        cov,
    )?;
    for (source, f, df1, df2, pv) in fit.rows {
        let [fc, dfd] = f_cells(f, df2);
        table.row(
            source,
            vec![
                ResultValue::Empty,
                num(df1),
                ResultValue::Empty,
                fc,
                dfd,
                p(pv),
                stars(pv),
                ResultValue::Empty,
            ],
        );
    }
    table.row(
        "Mixed-effects model (REML)",
        vec![txt(format!("{} subjects, {} values", fit.subjects, fit.n))],
    );
    if cov != variance_stats::mixed::CovarianceStructure::CompoundSymmetry {
        table.row("Covariance structure", vec![txt(cov.label())]);
        table.row("Restricted log-likelihood", vec![num(fit.log_lik)]);
    }
    Ok((fit.mse, fit.df))
}

/// Repeated measures on a balanced design (the replicates are the subjects): fills the ANOVA
/// table and returns the mean square and the degrees of freedom of the error.
fn repeated_measures_rows(
    g: &Grouped,
    both: bool,
    (row_name, col_name): (&str, &str),
    table: &mut ResultTab,
) -> AnalysisResult<(f64, f64)> {
    // Balanced RM design: y[col][row][subject] with subjects = replicates.
    let s = g.cells.iter().flatten().map(Vec::len).min().unwrap_or(0);
    if s < 2 {
        return Err(input_err(
            "repeated measures need at least two subjects (replicates) in every cell",
        ));
    }
    let y: Vec<Vec<Vec<f64>>> = (0..g.cols.len())
        .map(|c| (0..g.rows.len()).map(|r| g.cells[r][c][..s].to_vec()).collect())
        .collect();
    let design = if both { RmFactors::Both } else { RmFactors::BOnly };
    let r = anova::two_way_rm(&y, design, (col_name, row_name))?;
    for row in &r.rows {
        let (n, c) = AnovaRow {
            name: &row.source,
            ss: row.ss,
            df: row.df,
            ms: row.ms,
            f: row.f,
            dfd: row.f_df.1,
            p: row.p,
        }
        .cells(r.ss_total);
        table.row(n, c);
    }
    table.row("Geisser-Greenhouse's epsilon (RM factor)", vec![num(r.epsilon)]);
    Ok((r.within_error.0, r.within_error.1))
}

/// The test and the error term of the multiple comparisons.
struct McSettings {
    test: McTest,
    mse: f64,
    df_err: f64,
    alpha: f64,
    conf: f64,
}

/// The comparisons of one family: the pairs of groups within one row, within one column, or
/// of one main effect.
struct ComparisonFamily {
    title: String,
    comparisons: Vec<Comparison>,
    /// Names of the groups compared.
    names: Vec<String>,
    /// Row of the table the family compares within (comparisons within rows).
    row: Option<usize>,
}

/// The families of comparisons chosen: within each row, within each column, or of a main
/// effect. The means are those of the values minus a common value, so that the differences
/// keep their digits when the values share many leading digits.
fn comparison_families(
    g: &Grouped,
    comparisons: &str,
    settings: &McSettings,
) -> Vec<ComparisonFamily> {
    let McSettings { test, mse, df_err, alpha, conf } = *settings;
    let shift0 = g.cells.iter().flatten().flatten().copied().next().unwrap_or(0.0);
    let smean = |v: &[f64]| mean(&v.iter().map(|x| x - shift0).collect::<Vec<_>>());
    let stats_of =
        |v: &[f64]| GroupStats { mean: smean(v), n: v.len() as f64, variance: sd(v).powi(2) };
    let mut all: Vec<ComparisonFamily> = Vec::new();
    match comparisons {
        "within_rows" => {
            for (r, rname) in g.rows.iter().enumerate() {
                let st: Vec<GroupStats> = g.cells[r].iter().map(|c| stats_of(c)).collect();
                if st.iter().any(|s| s.n < 1.0) {
                    continue;
                }
                let comps = multcomp::compare(
                    &st,
                    &multcomp::all_pairs(st.len()),
                    mse,
                    df_err,
                    test,
                    alpha,
                    conf,
                );
                all.push(ComparisonFamily {
                    title: rname.clone(),
                    comparisons: comps,
                    names: g.cols.clone(),
                    row: Some(r),
                });
            }
        }
        "within_cols" => {
            for (c, cname) in g.cols.iter().enumerate() {
                let st: Vec<GroupStats> = g.cells.iter().map(|row| stats_of(&row[c])).collect();
                if st.iter().any(|s| s.n < 1.0) {
                    continue;
                }
                let comps = multcomp::compare(
                    &st,
                    &multcomp::all_pairs(st.len()),
                    mse,
                    df_err,
                    test,
                    alpha,
                    conf,
                );
                all.push(ComparisonFamily {
                    title: cname.clone(),
                    comparisons: comps,
                    names: g.rows.clone(),
                    row: None,
                });
            }
        }
        "main_cols" | "main_rows" => {
            let by_col = comparisons == "main_cols";
            let n_groups = if by_col { g.cols.len() } else { g.rows.len() };
            let st: Vec<GroupStats> = (0..n_groups)
                .map(|k| {
                    let v: Vec<f64> = if by_col {
                        g.cells.iter().flat_map(|row| row[k].iter().copied()).collect()
                    } else {
                        g.cells[k].iter().flatten().copied().collect()
                    };
                    stats_of(&v)
                })
                .collect();
            let comps = multcomp::compare(
                &st,
                &multcomp::all_pairs(n_groups),
                mse,
                df_err,
                test,
                alpha,
                conf,
            );
            all.push(ComparisonFamily {
                title: "Main effect".into(),
                comparisons: comps,
                names: if by_col { g.cols.clone() } else { g.rows.clone() },
                row: None,
            });
        }
        _ => {}
    }
    all
}

/// Adjusts the P values of every family together (one family of all the comparisons).
fn adjust_across_families(families: &mut [ComparisonFamily], settings: &McSettings) {
    let pv: Vec<f64> =
        families.iter().flat_map(|f| f.comparisons.iter().map(|x| x.p_unadjusted)).collect();
    let adj = adjust(&pv, padjust_of(settings.test));
    let mut k = 0;
    for family in families {
        for c in &mut family.comparisons {
            c.p_adjusted = adj[k];
            c.significant = adj[k] <= settings.alpha;
            k += 1;
        }
    }
}

/// The tab of the multiple comparisons, family by family; the comparisons within rows also
/// go to the graphs (pairwise comparison marks).
fn comparisons_tab(
    input: &AnalysisInput<'_>,
    families: &[ComparisonFamily],
    comparisons: &str,
    settings: &McSettings,
    book: &mut ResultBook,
) -> ResultTab {
    let mut tab = ResultTab::new(
        "Multiple comparisons",
        vec![
            "Mean Diff.".into(),
            ci_label(settings.conf),
            "Significant?".into(),
            "Summary".into(),
            "Adjusted P Value".into(),
        ],
    );
    tab.row(format!("{} multiple comparisons test", settings.test.label()), vec![]);
    for family in families {
        tab.header(family.title.clone());
        for c in &family.comparisons {
            tab.row(
                format!("{} vs. {}", family.names[c.i], family.names[c.j]),
                vec![
                    num(c.diff),
                    c.ci.map_or(ResultValue::Empty, ci),
                    txt(if c.significant { "Yes" } else { "No" }),
                    stars(c.p_adjusted),
                    p(c.p_adjusted),
                ],
            );
            if comparisons == "within_rows" {
                book.comparisons.push(PlotComparison {
                    a: input.datasets[c.i],
                    b: input.datasets[c.j],
                    row: family.row,
                    p: c.p_adjusted,
                });
            }
        }
    }
    tab
}

/// Effect (sum-to-zero) coding of level `level` of a factor with `n` levels.
fn effect_codes(level: usize, n: usize) -> Vec<f64> {
    (0..n - 1)
        .map(|j| {
            if level == j {
                1.0
            } else if level == n - 1 {
                -1.0
            } else {
                0.0
            }
        })
        .collect()
}

/// Fitted two-way repeated-measures REML mixed-effects summary.
struct MixedAnova2 {
    /// Fixed-effect Wald test rows `(source, F, DFn, DFd, P)`.
    rows: Vec<(String, f64, f64, f64, f64)>,
    /// Residual variance estimate (used by multiple comparisons).
    mse: f64,
    /// Within-subject error degrees of freedom.
    df: f64,
    /// Number of subjects in the fit.
    subjects: usize,
    /// Total number of non-missing observations.
    n: usize,
    /// Restricted log-likelihood at the REML optimum.
    log_lik: f64,
}

/// Two-way repeated-measures design fitted as a mixed-effects model (REML). Columns are
/// the levels of the column factor, rows those of the row factor, subcolumns the subjects
/// (within each column when only the row factor is repeated).
fn anova2_mixed(
    t: &DataTable,
    datasets: &[usize],
    both: bool,
    interaction: bool,
    names: (&str, &str),
    cov: variance_stats::mixed::CovarianceStructure,
) -> AnalysisResult<MixedAnova2> {
    let rows: Vec<usize> = (0..t.n_rows)
        .filter(|&r| {
            datasets.iter().any(|&d| {
                t.datasets[d]
                    .subcolumns
                    .iter()
                    .any(|s| s.get(r).and_then(variance_core::Cell::num).is_some())
            })
        })
        .collect();
    let (a, b) = (datasets.len(), rows.len());
    if a < 2 || b < 2 {
        return Err(input_err("two-way ANOVA needs at least two rows and two data sets"));
    }
    let n_ab = if interaction { (a - 1) * (b - 1) } else { 0 };
    let p = 1 + (a - 1) + (b - 1) + n_ab;
    let max_sub = datasets.iter().map(|&d| t.datasets[d].subcolumns.len()).max().unwrap_or(0);
    let (mut y, mut x, mut subject, mut occasion, mut slope) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (ci, &d) in datasets.iter().enumerate() {
        for (bi, &r) in rows.iter().enumerate() {
            for (s, col) in t.datasets[d].subcolumns.iter().enumerate() {
                let Some(v) = col.get(r).and_then(variance_core::Cell::num) else { continue };
                let ea = effect_codes(ci, a);
                let eb = effect_codes(bi, b);
                let mut row = Vec::with_capacity(p);
                row.push(1.0);
                row.extend(&ea);
                row.extend(&eb);
                if interaction {
                    for u in &ea {
                        for w in &eb {
                            row.push(u * w);
                        }
                    }
                }
                y.push(v);
                x.push(row);
                subject.push(if both { s } else { ci * max_sub + s });
                occasion.push(bi);
                slope.push(bi as f64);
            }
        }
    }
    let sm = variance_stats::mixed::fit_mixed_structured(&y, &x, &subject, &occasion, &slope, cov)?;
    let m = &sm.base;
    let within_df = if both {
        m.n as f64 - (m.subjects + p - 1) as f64
    } else {
        m.n as f64 - (m.subjects + (b - 1) + n_ab) as f64
    };
    let a_df2 = if both { within_df } else { (m.subjects - a) as f64 };
    let mut out = Vec::new();
    let mut test = |name: String, cols: std::ops::Range<usize>, df2: f64| -> AnalysisResult<()> {
        let (f, df1) = m.wald_f(&cols.collect::<Vec<_>>())?;
        out.push((name, f, df1, df2, variance_stats::dist::f_sf(f, df1, df2)));
        Ok(())
    };
    if interaction {
        test("Interaction".into(), (a + b - 1)..p, within_df)?;
    }
    test(names.1.to_string(), (a)..(a + b - 1), within_df)?;
    test(names.0.to_string(), 1..a, a_df2)?;
    Ok(MixedAnova2 {
        rows: out,
        mse: m.sigma2,
        df: within_df,
        subjects: m.subjects,
        n: m.n,
        log_lik: m.reml_log_lik,
    })
}
