//! Regression and curves: nonlinear and linear regression, logistic regression, splines
//! and LOWESS, Deming and Passing-Bablok regression, multiple linear/logistic regression, Cox
//! regression and "Function Curve".

use crate::nonlin::{params as nonlin_params, run_nonlin};
use crate::{AnalysisDef, Family, GraphHint};
use variance_core::graph::GraphKind;
use variance_core::table::TableKind;

mod cox;
mod deming;
mod function;
mod linear;
mod logistic;
mod model;
mod multiple_linear;
mod multiple_logistic;
mod passing_bablok;
mod spline;

use cox::{cox_params, run_cox};
use deming::{deming_params, run_deming};
use function::{function_params, run_function};
use linear::{linear_params, run_linear};
use logistic::{logistic_simple_params, run_logistic_simple};
use model::{Design, comparison_tab, lr_rows, model_designs, predictors_of};
pub(crate) use model::{forest_table, resolved_terms};
use multiple_linear::{multi_params, run_multiple_linear};
use multiple_logistic::{multi_logistic_params, run_multiple_logistic};
use passing_bablok::{passing_bablok_params, run_passing_bablok};
use spline::{run_spline, spline_params};

/// The definitions of the analyses of this module, for the [`registry`](crate::registry).
#[expect(clippy::too_many_lines, reason = "a declarative registry, one entry per analysis")]
pub(crate) fn defs() -> Vec<AnalysisDef> {
    vec![
        AnalysisDef {
            id: "nonlin",
            name: "Nonlinear Regression",
            family: Family::Regression,
            tables: &[TableKind::XY],
            description: "Fit a model (library or custom equation) to XY data.",
            params: || nonlin_params(false, crate::nonlin::DEFAULT_EQUATION),
            run: run_nonlin,
            graph: GraphHint::CurvesOnInput,
        },
        AnalysisDef {
            id: "interpolate",
            name: "Standard Curve Interpolation",
            family: Family::Regression,
            tables: &[TableKind::XY],
            description: "Fit a standard curve and interpolate unknown X values from Y.",
            params: || nonlin_params(true, "Standard curve: 4PL, log dose"),
            run: run_nonlin,
            graph: GraphHint::CurvesOnInput,
        },
        AnalysisDef {
            id: "linear",
            name: "Simple Linear Regression",
            family: Family::Regression,
            tables: &[TableKind::XY],
            description: "Fit a straight line, compare slopes and intercepts.",
            params: linear_params,
            run: run_linear,
            graph: GraphHint::CurvesOnInput,
        },
        AnalysisDef {
            id: "logistic_simple",
            name: "Simple Logistic Regression",
            family: Family::Regression,
            tables: &[TableKind::XY],
            description: "Binary Y (0/1) as a function of X.",
            params: logistic_simple_params,
            run: run_logistic_simple,
            graph: GraphHint::CurvesOnInput,
        },
        AnalysisDef {
            id: "spline",
            name: "Smoothing Curve (Spline, LOWESS)",
            family: Family::Regression,
            tables: &[TableKind::XY],
            description: "Cubic, Akima or smoothing spline, LOWESS or point-to-point.",
            params: spline_params,
            run: run_spline,
            graph: GraphHint::CurvesOnInput,
        },
        AnalysisDef {
            id: "deming",
            name: "Deming Regression",
            family: Family::Regression,
            tables: &[TableKind::XY],
            description: "Line fit when both X and Y have errors.",
            params: deming_params,
            run: run_deming,
            graph: GraphHint::CurvesOnInput,
        },
        AnalysisDef {
            id: "passing_bablok",
            name: "Passing-Bablok Regression",
            family: Family::Regression,
            tables: &[TableKind::XY],
            description: "Nonparametric method-comparison line fit, resistant to outliers, with cusum linearity test.",
            params: passing_bablok_params,
            run: run_passing_bablok,
            graph: GraphHint::CurvesOnInput,
        },
        AnalysisDef {
            id: "multiple_linear",
            name: "Multiple Linear Regression",
            family: Family::Regression,
            tables: &[TableKind::MultipleVariables],
            description: "Least squares, Poisson or negative binomial regression with several predictors.",
            params: multi_params,
            run: run_multiple_linear,
            graph: GraphHint::Output(0, GraphKind::XyPoints),
        },
        AnalysisDef {
            id: "multiple_logistic",
            name: "Multiple Logistic Regression",
            family: Family::Regression,
            tables: &[TableKind::MultipleVariables],
            description: "Binary outcome with several predictors; odds ratios, ROC.",
            params: multi_logistic_params,
            run: run_multiple_logistic,
            graph: GraphHint::Output(0, GraphKind::XyPointsLines),
        },
        AnalysisDef {
            id: "cox",
            name: "Cox Proportional Hazards Regression",
            family: Family::Regression,
            tables: &[TableKind::MultipleVariables],
            description: "Hazard ratios of several covariates on survival.",
            params: cox_params,
            run: run_cox,
            graph: GraphHint::Output(0, GraphKind::XyStaircase),
        },
        AnalysisDef {
            id: "plot_function",
            name: "Function Curve",
            family: Family::Regression,
            tables: &[],
            description: "Plot an equation (or a family of curves) over a range of X.",
            params: function_params,
            run: run_function,
            graph: GraphHint::Output(0, GraphKind::XyLines),
        },
    ]
}

// ------------------------------------------------------------------ simple logistic
/// Warning about a GLM fit whose estimates cannot be trusted, if any.
fn glm_warning(g: &variance_stats::logistic::GlmFit) -> Option<String> {
    if g.separation {
        Some("Predicted probabilities of 0 or 1 (separation): the estimates are unreliable".into())
    } else if !g.converged {
        Some(format!(
            "No convergence after {} iterations: the estimates are unreliable",
            g.iterations
        ))
    } else {
        None
    }
}
