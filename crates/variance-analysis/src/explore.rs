//! Data exploration and summary: descriptive and row statistics, correlation, frequency
//! distributions, normality tests, observed vs expected, curve smoothing/differentiation/
//! integration, area under the curve, PCA and analysis of a stack of P values.

use crate::{AnalysisDef, Family, GraphHint};
use variance_core::graph::GraphKind;
use variance_core::table::TableKind;

mod auc;
mod correlation;
mod descriptive;
mod expected;
mod frequency;
mod normality;
mod partial_corr;
mod pca;
mod pstack;
mod row_stats;
mod smooth;

use auc::{auc_params, run_auc};
use correlation::{correlation_params, run_correlation};
use descriptive::{descriptive_params, run_descriptive};
use expected::{expected_params, run_expected};
use frequency::{frequency_params, run_frequency};
use normality::{normality_params, run_normality};
use partial_corr::{partial_corr_params, run_partial_corr};
use pca::{pca_params, run_pca};
use pstack::{pstack_params, run_pstack};
use row_stats::{row_stats_params, run_row_stats};
use smooth::{run_smooth, smooth_params};

/// The definitions of the analyses of this module, for the [`registry`](crate::registry).
#[expect(clippy::too_many_lines, reason = "a declarative registry, one entry per analysis")]
pub(crate) fn defs() -> Vec<AnalysisDef> {
    vec![
        AnalysisDef {
            id: "descriptive",
            name: "Descriptive Statistics",
            family: Family::Exploration,
            tables: &[
                TableKind::Column,
                TableKind::XY,
                TableKind::Grouped,
                TableKind::Nested,
                TableKind::MultipleVariables,
            ],
            description: "Mean, SD, quartiles, confidence intervals, geometric/harmonic/quadratic means…",
            params: descriptive_params,
            run: run_descriptive,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "row_stats",
            name: "Per-Row Summary",
            family: Family::Exploration,
            tables: &[TableKind::XY, TableKind::Grouped, TableKind::Column],
            description: "Mean, SD and N of each row.",
            params: row_stats_params,
            run: run_row_stats,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "correlation",
            name: "Correlation",
            family: Family::Exploration,
            tables: &[TableKind::XY, TableKind::Column, TableKind::MultipleVariables],
            description: "Pearson, Spearman or Kendall's tau-b correlation (matrix or pairs).",
            params: correlation_params,
            run: run_correlation,
            graph: GraphHint::Output(0, GraphKind::GroupedHeatmap),
        },
        AnalysisDef {
            id: "partial_corr",
            name: "Partial Correlation",
            family: Family::Exploration,
            tables: &[TableKind::MultipleVariables],
            description: "Pearson or Spearman correlation between two variables adjusted for one or more control variables.",
            params: partial_corr_params,
            run: run_partial_corr,
            graph: GraphHint::Output(0, GraphKind::XyPoints),
        },
        AnalysisDef {
            id: "frequency",
            name: "Frequency Distribution",
            family: Family::Exploration,
            tables: &[TableKind::Column, TableKind::XY, TableKind::Grouped],
            description: "Histogram or cumulative distribution.",
            params: frequency_params,
            run: run_frequency,
            graph: GraphHint::Output(0, GraphKind::XyBars),
        },
        AnalysisDef {
            id: "normality",
            name: "Normality Tests",
            family: Family::Exploration,
            tables: &[TableKind::Column],
            description: "Four normality tests and a QQ plot, for normal or lognormal data.",
            params: normality_params,
            run: run_normality,
            graph: GraphHint::Output(0, GraphKind::XyPoints),
        },
        AnalysisDef {
            id: "compare_expected",
            name: "Observed vs. Expected Frequencies",
            family: Family::Exploration,
            tables: &[TableKind::PartsOfWhole, TableKind::Column],
            description: "Chi-square goodness of fit or binomial test.",
            params: expected_params,
            run: run_expected,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "smooth",
            name: "Curve Smoothing, Derivative and Integral",
            family: Family::Exploration,
            tables: &[TableKind::XY],
            description: "Savitzky-Golay smoothing, first/second derivative, integral.",
            params: smooth_params,
            run: run_smooth,
            graph: GraphHint::Output(0, GraphKind::XyLines),
        },
        AnalysisDef {
            id: "auc",
            name: "Area Under Curve",
            family: Family::Exploration,
            tables: &[TableKind::XY],
            description: "Total area and peaks above (or below) a baseline.",
            params: auc_params,
            run: run_auc,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "pca",
            name: "Principal Component Analysis (PCA)",
            family: Family::Exploration,
            tables: &[TableKind::MultipleVariables],
            description: "Eigenvalues, loadings, scores; Kaiser or parallel analysis.",
            params: pca_params,
            run: run_pca,
            graph: GraphHint::Output(0, GraphKind::XyPoints),
        },
        AnalysisDef {
            id: "pstack",
            name: "Multiple P Values (FDR)",
            family: Family::Exploration,
            tables: &[TableKind::Column],
            description: "FDR (q values) or familywise correction of many P values.",
            params: pstack_params,
            run: run_pstack,
            graph: GraphHint::Output(0, GraphKind::XyPoints),
        },
    ]
}
