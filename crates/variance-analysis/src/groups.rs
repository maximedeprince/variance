//! Group comparisons: t tests, one-sample tests, equivalence tests, one-, two- and three-way ANOVA, analysis of
//! covariance, multiple t tests, nested designs, contingency tables, agreement between raters and between
//! methods (Cohen's and Fleiss' kappas, intraclass correlation, Lin's concordance,
//! Bland-Altman) and ROC curves.

use crate::build::{int, num, p, stars, txt, xy_table};
use crate::input::Group;
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisDef, Family, GraphHint};
use variance_core::graph::GraphKind;
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue};
use variance_core::table::TableKind;
use variance_stats::descriptive::{mean, median, sd};

mod ancova;
mod anova1;
mod anova2;
mod anova3;
mod bland_altman;
mod ccc;
mod cmh;
mod cochran_q;
mod comparisons;
mod contingency;
mod cronbach;
mod equivalence;
mod fleiss;
mod icc;
mod kappa;
mod multiple_t;
mod nested;
mod one_sample;
mod roc;
mod roc_compare;
mod two_groups;

use ancova::{ancova_params, run_ancova};
use anova1::{anova1_params, run_anova1};
use anova2::{anova2_params, run_anova2};
use anova3::{anova3_params, run_anova3};
use bland_altman::{bland_params, run_bland_altman};
use ccc::{ccc_params, run_ccc};
use cmh::{cmh_params, run_cmh};
use cochran_q::{cochran_q_params, run_cochran_q};
use comparisons::{mc_params, mc_tab, mc_test, padjust_of};
use contingency::{contingency_params, mcnemar_params, run_contingency, run_mcnemar};
use cronbach::{cronbach_params, run_cronbach};
use equivalence::{equivalence_params, run_equivalence};
use fleiss::{fleiss_params, run_fleiss};
use icc::{icc_params, run_icc};
use kappa::{kappa_params, run_kappa};
use multiple_t::{multiple_t_params, run_multiple_t};
use nested::{nested_params, run_nested};
use one_sample::{one_sample_params, run_one_sample};
use roc::{roc_params, run_roc};
use roc_compare::{roc_compare_params, run_roc_compare};
use two_groups::{run_ttest, ttest_params};

/// The definitions of the analyses of this module, for the [`registry`](crate::registry).
#[expect(clippy::too_many_lines, reason = "a declarative registry, one entry per analysis")]
pub(crate) fn defs() -> Vec<AnalysisDef> {
    vec![
        AnalysisDef {
            id: "ttest",
            name: "Two-Group Comparisons",
            family: Family::GroupComparison,
            tables: &[TableKind::Column],
            description: "Compare two groups: unpaired, Welch, paired, ratio, Mann-Whitney, Wilcoxon, Kolmogorov-Smirnov.",
            params: ttest_params,
            run: run_ttest,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "one_sample",
            name: "One-Sample Tests",
            family: Family::GroupComparison,
            tables: &[TableKind::Column],
            description: "Compare each column with a hypothetical value.",
            params: one_sample_params,
            run: run_one_sample,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "equivalence",
            name: "Equivalence and Non-Inferiority Tests",
            family: Family::GroupComparison,
            tables: &[TableKind::Column],
            description: "Show that a group is equivalent or not inferior to a reference, within a margin: independent, paired or crossover data, difference or ratio (TOST).",
            params: equivalence_params,
            run: run_equivalence,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "anova1",
            name: "One-Way ANOVA",
            family: Family::GroupComparison,
            tables: &[TableKind::Column],
            description: "Compare three or more groups, with multiple comparisons.",
            params: anova1_params,
            run: run_anova1,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "anova2",
            name: "Two-Way ANOVA",
            family: Family::GroupComparison,
            tables: &[TableKind::Grouped],
            description: "Two factors (rows × columns), ordinary or repeated measures.",
            params: anova2_params,
            run: run_anova2,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "anova3",
            name: "Three-Way ANOVA",
            family: Family::GroupComparison,
            tables: &[TableKind::Grouped],
            description: "Three factors: rows × two groupings of data sets.",
            params: anova3_params,
            run: run_anova3,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "ancova",
            name: "Analysis of Covariance (ANCOVA)",
            family: Family::GroupComparison,
            tables: &[TableKind::XY],
            description: "Compare groups after adjusting for a covariate: X = covariate, one data set per group; adjusted means, multiple comparisons, test of parallel lines.",
            params: ancova_params,
            run: run_ancova,
            graph: GraphHint::CurvesOnInput,
        },
        AnalysisDef {
            id: "multiple_t",
            name: "Row-by-Row t Tests",
            family: Family::GroupComparison,
            tables: &[TableKind::Grouped],
            description: "One t test per row with FDR or familywise correction; volcano plot.",
            params: multiple_t_params,
            run: run_multiple_t,
            graph: GraphHint::Output(0, GraphKind::XyPoints),
        },
        AnalysisDef {
            id: "nested_t",
            name: "Nested t Test",
            family: Family::GroupComparison,
            tables: &[TableKind::Nested],
            description: "Compare two groups of experimental units with technical replicates.",
            params: nested_params,
            run: run_nested,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "nested_anova",
            name: "Nested One-way ANOVA",
            family: Family::GroupComparison,
            tables: &[TableKind::Nested],
            description: "Compare several groups of experimental units with technical replicates.",
            params: nested_params,
            run: run_nested,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "contingency",
            name: "Contingency Table Tests",
            family: Family::GroupComparison,
            tables: &[TableKind::Contingency],
            description: "Association in a contingency table; relative risk, odds ratio, sensitivity.",
            params: contingency_params,
            run: run_contingency,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "mcnemar",
            name: "McNemar's Test (Paired Proportions)",
            family: Family::GroupComparison,
            tables: &[TableKind::Contingency],
            description: "Paired 2×2 table (rows: first condition +/−, columns: second condition +/−): compares the two paired proportions from the discordant pairs.",
            params: mcnemar_params,
            run: run_mcnemar,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "cochran_q",
            name: "Cochran's Q Test (Repeated Proportions)",
            family: Family::GroupComparison,
            tables: &[TableKind::MultipleVariables, TableKind::Column],
            description: "Compare binary (0/1) responses across three or more matched conditions on the same subjects: Cochran's Q test with pairwise McNemar comparisons.",
            params: cochran_q_params,
            run: run_cochran_q,
            graph: GraphHint::Output(0, GraphKind::GroupedInterleaved),
        },
        AnalysisDef {
            id: "cmh",
            name: "Stratified 2×2 Tables (Cochran-Mantel-Haenszel)",
            family: Family::GroupComparison,
            tables: &[TableKind::MultipleVariables],
            description: "Association across stratified 2×2 tables (center, sex, age group): Cochran-Mantel-Haenszel test, common odds ratio (Robins-Breslow-Greenland CI), and Breslow-Day test of homogeneity.",
            params: cmh_params,
            run: run_cmh,
            graph: GraphHint::Output(0, GraphKind::Forest),
        },
        AnalysisDef {
            id: "kappa",
            name: "Cohen's Kappa (Two Raters)",
            family: Family::AgreementDiagnostics,
            tables: &[TableKind::Contingency],
            description: "Agreement between two raters beyond chance: square table, rows = first rater, columns = second rater; weighted kappa for ordered categories.",
            params: kappa_params,
            run: run_kappa,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "fleiss_kappa",
            name: "Fleiss' Kappa (Several Raters)",
            family: Family::AgreementDiagnostics,
            tables: &[TableKind::MultipleVariables],
            description: "Agreement between several raters beyond chance: one variable per rater, one row per subject, categories as text or numbers; kappa of each category.",
            params: fleiss_params,
            run: run_fleiss,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "icc",
            name: "Intraclass Correlation (ICC)",
            family: Family::AgreementDiagnostics,
            tables: &[TableKind::Column],
            description: "Reliability of quantitative ratings: one data set per rater, one row per subject; the ICC chosen by its model, type and unit, and the six forms of Shrout and Fleiss.",
            params: icc_params,
            run: run_icc,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "ccc",
            name: "Lin's Concordance Correlation",
            family: Family::AgreementDiagnostics,
            tables: &[TableKind::Column],
            description: "Agreement between two measurement methods around the line of identity: Lin's concordance correlation ρc, precision (Pearson r), accuracy (Cb), scale and location shifts.",
            params: ccc_params,
            run: run_ccc,
            graph: GraphHint::Output(0, GraphKind::XyPoints),
        },
        AnalysisDef {
            id: "cronbach",
            name: "Cronbach's Alpha and McDonald's Omega",
            family: Family::AgreementDiagnostics,
            tables: &[TableKind::MultipleVariables, TableKind::Column],
            description: "Internal consistency of a questionnaire or scale: raw and standardized Cronbach's alpha with exact Feldt CI, McDonald's omega total, item-rest correlations and reverse-item detection.",
            params: cronbach_params,
            run: run_cronbach,
            graph: GraphHint::Output(0, GraphKind::GroupedInterleaved),
        },
        AnalysisDef {
            id: "bland_altman",
            name: "Bland-Altman Agreement",
            family: Family::AgreementDiagnostics,
            tables: &[TableKind::Column],
            description: "Agreement between two measurement methods.",
            params: bland_params,
            run: run_bland_altman,
            graph: GraphHint::Output(0, GraphKind::XyPoints),
        },
        AnalysisDef {
            id: "roc",
            name: "ROC Curve",
            family: Family::AgreementDiagnostics,
            tables: &[TableKind::Column],
            description: "Receiver operating characteristic curve of a diagnostic test.",
            params: roc_params,
            run: run_roc,
            graph: GraphHint::Output(0, GraphKind::XyLines),
        },
        AnalysisDef {
            id: "roc_compare",
            name: "Compare ROC Curves (DeLong)",
            family: Family::AgreementDiagnostics,
            tables: &[TableKind::MultipleVariables],
            description: "Compare the areas under two or more ROC curves with DeLong's test: several markers on the same subjects, or one marker in independent groups.",
            params: roc_compare_params,
            run: run_roc_compare,
            graph: GraphHint::Output(0, GraphKind::XyLines),
        },
    ]
}

/// Descriptive statistics of each group: number of values, mean, SD, SEM and the other summaries.
fn descriptive_tab(gs: &[Group]) -> ResultTab {
    let mut tab =
        ResultTab::new("Descriptive statistics", gs.iter().map(|g| g.name.clone()).collect());
    tab.row("Number of values", gs.iter().map(|g| num(g.summary.n)).collect());
    tab.row("Mean", gs.iter().map(|g| num(g.summary.mean)).collect());
    tab.row("Std. Deviation", gs.iter().map(|g| num(g.summary.sd)).collect());
    tab.row("Standard error of the mean", gs.iter().map(|g| num(g.summary.sem())).collect());
    tab.row(
        "Median",
        gs.iter()
            .map(|g| if g.from_summary { ResultValue::Empty } else { num(median(&g.values)) })
            .collect(),
    );
    tab
}

/// Residuals tab of the parametric tests: normality tests of the residuals (each value minus
/// the mean of its group, or the paired differences minus their mean), and the residuals
/// with their normal quantiles for a QQ plot.
fn residuals_tab(book: &mut ResultBook, residuals: &[f64], alpha: f64) {
    use variance_stats::normality::{anderson_darling, dagostino_pearson, shapiro_wilk};
    let r: Vec<f64> = residuals.iter().copied().filter(|v| v.is_finite()).collect();
    let mut tab = ResultTab::new("Residuals", vec!["Value".into()]);
    tab.header("Normality of residuals");
    for (name, test) in [
        ("D'Agostino-Pearson (K²)", dagostino_pearson(&r)),
        ("Anderson-Darling (A2*)", anderson_darling(&r)),
        ("Shapiro-Wilk (W)", shapiro_wilk(&r)),
    ] {
        match test {
            Ok(t) => {
                tab.header(name);
                tab.row("Test statistic", vec![num(t.statistic)]);
                tab.row("P value", vec![if t.p_is_lower_bound { txt(">0.1000") } else { p(t.p) }]);
                tab.row(
                    format!("Passed normality test (alpha = {alpha})?"),
                    vec![txt(if t.passed(alpha) { "Yes" } else { "No" })],
                );
            }
            Err(_) => {
                tab.row(name, vec![txt("Not enough residuals")]);
            }
        }
    }
    tab.header("Residuals");
    tab.row("Number of residuals", vec![int(r.len())]);
    tab.row("Mean", vec![num(mean(&r))]);
    tab.row("SD", vec![num(sd(&r))]);
    book.tabs.push(tab);
    // QQ plot: residuals sorted against the quantiles of the normal distribution.
    if r.len() >= 3 {
        let mut sorted = r.clone();
        sorted.sort_by(f64::total_cmp);
        let n = sorted.len() as f64;
        let q: Vec<f64> = (0..sorted.len())
            .map(|i| variance_stats::special::norm_quantile((i as f64 + 0.625) / (n + 0.25)))
            .collect();
        book.outputs.push(OutputTable {
            name: "Residuals: QQ plot".into(),
            table: xy_table("Actual residual", &sorted, &[("Predicted normal quantile".into(), q)]),
        });
    }
}

/// Rows of an F test in a one-column tab: the statistic (named `name`), then its numerator
/// and denominator degrees of freedom, each in a numeric cell.
fn f_rows(tab: &mut ResultTab, name: &str, f: f64, dfn: f64, dfd: f64) {
    tab.row(name, vec![num(f)]);
    tab.row("DFn", vec![num(dfn)]);
    tab.row("DFd", vec![num(dfd)]);
}

/// Cells "F" and `DFd` of a row of an ANOVA table (the numerator degrees of freedom are those
/// of the row, column "DF"); F is empty when it is not defined, `DFd` stays (0 without any
/// residual degree of freedom).
fn f_cells(f: f64, dfd: f64) -> [ResultValue; 2] {
    [num(f), num(dfd)]
}

/// A row of an ANOVA table: a source of variation and its F test.
struct AnovaRow<'a> {
    name: &'a str,
    ss: f64,
    df: f64,
    ms: f64,
    f: f64,
    /// Denominator degrees of freedom of F (those of its error term).
    dfd: f64,
    p: f64,
}

impl AnovaRow<'_> {
    /// Label and cells of the row; the last cell is its share of the total sum of squares
    /// `ss_total`, in percent.
    fn cells(&self, ss_total: f64) -> (String, Vec<ResultValue>) {
        let [fc, dfd] = f_cells(self.f, self.dfd);
        (
            self.name.to_string(),
            vec![
                num(self.ss),
                num(self.df),
                num(self.ms),
                fc,
                dfd,
                p(self.p),
                stars(self.p),
                num(100.0 * self.ss / ss_total),
            ],
        )
    }
}

/// "Analysis method" of repeated measures: RM ANOVA (GLM) or mixed-effects model.
fn rm_method_param() -> ParamSpec {
    ParamSpec::new(
        "rm_method",
        "Repeated measures: analysis method",
        "RM Design",
        ParamKind::Choice {
            default: "auto",
            options: &[
                (
                    "auto",
                    "Mixed-effects model when values are missing, else RM ANOVA (recommended)",
                ),
                ("glm", "Repeated measures ANOVA (GLM): subjects with missing values are excluded"),
                ("mixed", "Mixed-effects model (REML)"),
            ],
        },
    )
}

/// Within-subject covariance structure for REML mixed-effects models.
fn covariance_param() -> ParamSpec {
    ParamSpec::new(
        "covariance",
        "Mixed model: covariance structure",
        "RM Design",
        ParamKind::Choice {
            default: "cs",
            options: &[
                ("cs", "Compound symmetry (random intercept)"),
                ("random_slope", "Random intercept + slope (correlated)"),
                ("random_slope_diag", "Random intercept + slope (uncorrelated)"),
                ("ar1", "Autoregressive AR(1)"),
                ("diag", "Diagonal (heterogeneous variances)"),
                ("unstructured", "Unstructured covariance"),
            ],
        },
    )
}
