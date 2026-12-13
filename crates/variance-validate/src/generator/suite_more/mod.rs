//! Generators of the analyses beyond the core suite (`more`), grouped by statistical
//! domain: group tests, regressions, exploratory/clustering analyses, and data processing.

mod agreement;
mod cmh;
mod cochran_q;
mod covariance;
mod cronbach;
mod equivalence;
mod explore;
mod groups;
mod partial_corr;
mod processing;
mod regression;
mod roc_compare;
mod simulate;

use super::{Built, Draw, Factor, Generator, present};
use crate::case::{MvVar, TableSpec};
use crate::rng::{Rng, round_dec, round_sig};

/// Shorthand constructor for a [`Generator`] table entry.
fn entry(
    analysis: &'static str,
    weight: f64,
    factors: fn() -> Vec<Factor>,
    build: fn(&mut Rng, &Draw) -> Built,
) -> Generator {
    Generator { analysis, weight, factors, build }
}

/// Generators of the `more` suite, in the canonical order used for deterministic seeding.
pub fn generators() -> Vec<Generator> {
    vec![
        entry("normality", 8.0, groups::norm_factors, groups::norm_build),
        entry("mcnemar", 4.0, groups::mcn_factors, groups::mcn_build),
        entry("bland_altman", 6.0, groups::ba_factors, groups::ba_build),
        entry("deming", 6.0, regression::dem_factors, regression::dem_build),
        entry("roc", 6.0, groups::roc_factors, groups::roc_build),
        entry("logistic_simple", 6.0, regression::logit_factors, regression::logit_build),
        entry("cox", 6.0, regression::cox_factors, regression::cox_build),
        entry("multiple_logistic", 6.0, regression::mlogit_factors, regression::mlogit_build),
        entry("pca", 6.0, explore::pca_factors, explore::pca_build),
        entry("nonlin", 8.0, regression::nl_factors, regression::nl_build),
        entry("nested_t", 5.0, groups::nest_factors, groups::nest_t_build),
        entry("nested_anova", 5.0, groups::nest_factors, groups::nest_anova_build),
        entry("fraction_total", 3.0, groups::frac_factors, groups::frac_build),
        entry("row_stats", 3.0, groups::rows_factors, groups::rows_build),
        entry("outliers", 4.0, groups::out_factors, groups::out_build),
        entry("pstack", 3.0, groups::pst_factors, groups::pst_build),
        entry("compare_expected", 3.0, groups::exp_factors, groups::exp_build),
        entry("frequency", 4.0, explore::freq_factors, explore::freq_build),
        entry("auc", 4.0, explore::auc_factors, explore::auc_build),
        entry("multiple_linear", 8.0, regression::mlin_factors, regression::mlin_build),
        entry("anova3", 8.0, groups::a3_factors, groups::a3_build),
        entry("multiple_t", 6.0, groups::mt_factors, groups::mt_build),
        entry("transform", 6.0, processing::tr_factors, processing::tr_build),
        entry("normalize", 3.0, processing::norm_proc_factors, processing::norm_proc_build),
        entry("baseline", 3.0, processing::base_factors, processing::base_build),
        entry("transform_conc", 2.0, processing::conc_factors, processing::conc_build),
        entry("smooth", 5.0, processing::smooth_factors, processing::smooth_build),
        entry("interpolate", 5.0, regression::interp_factors, regression::interp_build),
        entry("prune", 2.0, processing::prune_factors, processing::prune_build),
        entry("transpose", 2.0, processing::transpose_factors, processing::transpose_build),
        entry("extract", 2.0, processing::extract_factors, processing::extract_build),
        entry("select_transform", 2.0, processing::select_factors, processing::select_build),
        entry("hclust", 4.0, explore::hc_factors, explore::hc_build),
        entry("kmeans", 3.0, explore::km_factors, explore::km_build),
        entry("spline", 4.0, simulate::spline_factors, simulate::spline_build),
        entry("plot_function", 4.0, simulate::fn_factors, simulate::fn_build),
        entry("sim_xy", 2.0, simulate::sim_xy_factors, simulate::sim_xy_build),
        entry("sim_column", 2.0, simulate::sim_col_factors, simulate::sim_col_build),
        entry("sim_contingency", 2.0, simulate::sim_cont_factors, simulate::sim_cont_build),
        entry("monte_carlo", 1.5, simulate::mc_factors, simulate::mc_build),
        entry("kappa", 5.0, agreement::kappa_factors, agreement::kappa_build),
        entry("fleiss_kappa", 5.0, agreement::fleiss_factors, agreement::fleiss_build),
        entry("icc", 5.0, agreement::icc_factors, agreement::icc_build),
        entry("ccc", 5.0, agreement::ccc_factors, agreement::ccc_build),
        entry("passing_bablok", 5.0, agreement::paba_factors, agreement::paba_build),
        entry("ancova", 6.0, covariance::ancova_factors, covariance::ancova_build),
        entry("equivalence", 6.0, equivalence::equivalence_factors, equivalence::equivalence_build),
        entry("roc_compare", 6.0, roc_compare::roc_compare_factors, roc_compare::roc_compare_build),
        entry(
            "partial_corr",
            6.0,
            partial_corr::partial_corr_factors,
            partial_corr::partial_corr_build,
        ),
        entry("cronbach", 6.0, cronbach::cronbach_factors, cronbach::cronbach_build),
        entry("cochran_q", 6.0, cochran_q::cochran_q_factors, cochran_q::cochran_q_build),
        entry("cmh", 6.0, cmh::cmh_factors, cmh::cmh_build),
    ]
}

/// Shorthand for a column table without explicit column titles.
pub(super) fn column(cols: Vec<Vec<Option<f64>>>) -> TableSpec {
    TableSpec::Column { columns: cols, titles: Vec::new() }
}

/// Rounds a derived value like the generated ones of its shape.
pub(super) fn round_like(shape: &str, v: f64) -> f64 {
    match shape {
        "ties" | "signs" | "constant" => round_dec(v, 0),
        _ => round_sig(v, 10),
    }
}

/// Builds a numeric multivariate variable with no missing values or text labels.
pub(super) fn mv_num(name: &str, v: Vec<f64>) -> MvVar {
    MvVar { name: name.into(), values: present(v), labels: Vec::new(), levels: Vec::new() }
}
