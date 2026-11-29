//! The parameters of the nonlinear regression dialog, tab by tab, and the fitting options
//! they give.

use crate::AnalysisInput;
use crate::spec::{ParamKind, ParamSpec, confidence_param};
use variance_stats::nonlin::{FitMethod, FitOptions, Weighting};

/// The options of the nonlinear regression, with the interpolation of unknowns on by default for a
/// standard curve and the equation `default_eq`.
pub(crate) fn params(interpolate_default: bool, default_eq: &'static str) -> Vec<ParamSpec> {
    let mut v = model_params(interpolate_default, default_eq);
    v.extend(method_params());
    v.extend(constraint_params());
    v.extend(compare_params());
    v.extend(range_and_confidence_params());
    v.extend(diagnostic_params());
    v.extend(output_params());
    v
}

/// The Model tab: the equation fitted, and the interpolation of unknowns.
fn model_params(interpolate_default: bool, default_eq: &'static str) -> Vec<ParamSpec> {
    vec![
        ParamSpec::new("equation", "Equation", "Model", ParamKind::Equation(default_eq)),
        ParamSpec {
            help: "Optional custom equation, e.g. Y = Bottom + (Top-Bottom)/(1+exp(-K*X)). Overrides the library equation.",
            ..ParamSpec::new(
                "custom_equation",
                "Custom equation",
                "Model",
                ParamKind::MultiText(""),
            )
        },
        ParamSpec::new(
            "interpolate",
            "Interpolate the unknowns on the standard curve",
            "Model",
            ParamKind::Bool(interpolate_default),
        ),
    ]
}

/// The Method tab: fitting method, weighting, replicates, outliers and convergence.
fn method_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "method",
            "Fitting method",
            "Method",
            ParamKind::Choice {
                default: "ls",
                options: &[
                    ("ls", "Least squares regression"),
                    ("robust", "Robust regression"),
                    ("poisson", "Poisson regression"),
                    ("none", "No fit: draw the curve of the initial values"),
                ],
            },
        ),
        ParamSpec {
            help: "Poisson regression: standard errors with a dispersion of 1 (Poisson), or scaled by the Pearson chi-square / df (quasi-Poisson) when the counts vary more than a Poisson distribution allows.",
            ..ParamSpec::new(
                "quasi_poisson",
                "Allow overdispersion (quasi-Poisson standard errors)",
                "Method",
                ParamKind::Bool(false),
            )
        }
        .disabled_when(&[("method", &["ls", "robust", "none"])]),
        ParamSpec::new(
            "weighting",
            "Weighting",
            "Method",
            ParamKind::Choice {
                default: "none",
                options: &[
                    ("none", "No weighting"),
                    ("rel", "Weights 1/Y²"),
                    ("powk", "Weights 1/Y^K"),
                    ("invx", "Weights 1/X"),
                    ("invx2", "Weights 1/X²"),
                    ("sd", "Weights 1/SD²"),
                ],
            },
        ),
        ParamSpec::new(
            "weight_k",
            "K for 1/Y^K weighting",
            "Method",
            ParamKind::Number { default: 1.0, min: 0.0, max: 10.0 },
        ),
        ParamSpec::new(
            "replicates",
            "Replicates",
            "Method",
            ParamKind::Choice {
                default: "each",
                options: &[
                    ("each", "Each replicate as a separate point"),
                    ("mean", "The mean of the replicates only"),
                ],
            },
        ),
        ParamSpec::new(
            "outliers",
            "Outliers",
            "Method",
            ParamKind::Choice {
                default: "none",
                options: &[
                    ("none", "Keep every point"),
                    ("eliminate", "Remove outliers (ROUT)"),
                    ("flag", "Detect and flag outliers (ROUT), fit all data"),
                ],
            },
        ),
        ParamSpec::new(
            "rout_q",
            "ROUT coefficient Q (%)",
            "Method",
            ParamKind::Number { default: 1.0, min: 0.0001, max: 10.0 },
        ),
        ParamSpec::new(
            "strict",
            "Convergence",
            "Method",
            ParamKind::Choice {
                default: "medium",
                options: &[("quick", "Quick"), ("medium", "Medium"), ("strict", "Strict")],
            },
        ),
    ]
}

/// The Constrain and Initial values tabs.
fn constraint_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec {
            help: "One constraint per line: 'Bottom = 0', 'HillSlope < 0', 'Top > 50', 'LogEC50 shared', 'B = column title'.",
            ..ParamSpec::new("constraints", "Constraints", "Constrain", ParamKind::MultiText(""))
        },
        ParamSpec {
            help: "One value per line, e.g. 'LogEC50 = -6'. Parameters not listed use automatic rules.",
            ..ParamSpec::new(
                "initial",
                "Initial values",
                "Initial values",
                ParamKind::MultiText(""),
            )
        },
    ]
}

/// The Compare tab: another equation, or the data sets compared with each other.
fn compare_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "compare",
            "Compare",
            "Compare",
            ParamKind::Choice {
                default: "none",
                options: &[
                    ("none", "No comparison"),
                    ("f_test", "Extra sum-of-squares F test"),
                    ("aicc", "Akaike's Information Criterion (AICc)"),
                ],
            },
        ),
        ParamSpec::new(
            "equation2",
            "Alternative equation (model 2)",
            "Compare",
            ParamKind::Equation("Agonist, log dose, slope 1 (3 parameters)"),
        ),
        ParamSpec::new(
            "compare_sets",
            "Compare the data sets",
            "Compare",
            ParamKind::Choice {
                default: "none",
                options: &[
                    ("none", "No comparison of data sets"),
                    ("one_curve", "Single curve for all data sets"),
                    ("parameter", "Does the value of a parameter differ between data sets?"),
                ],
            },
        ),
        ParamSpec {
            help: "Name of the parameter compared between data sets, e.g. LogEC50.",
            ..ParamSpec::new(
                "compare_param",
                "Parameter compared between data sets",
                "Compare",
                ParamKind::Text("LogEC50"),
            )
        },
        ParamSpec::new(
            "alpha",
            "Significance level (alpha) of the F tests",
            "Compare",
            ParamKind::Number { default: 0.05, min: 0.0001, max: 0.5 },
        ),
    ]
}

/// The Range and Confidence tabs: the X values fitted and plotted, the confidence intervals
/// and bands.
fn range_and_confidence_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new("range_min", "Ignore points with X below", "Range", ParamKind::Text("")),
        ParamSpec::new("range_max", "Ignore points with X above", "Range", ParamKind::Text("")),
        ParamSpec::new(
            "curve_points",
            "Points defining the curve",
            "Range",
            ParamKind::Integer { default: 150, min: 10, max: 5000 },
        ),
        ParamSpec::new(
            "ci_method",
            "Confidence intervals of parameters",
            "Confidence",
            ParamKind::Choice {
                default: "profile",
                options: &[
                    ("profile", "Asymmetric (profile likelihood, recommended)"),
                    ("asymptotic", "Symmetric (asymptotic approximate)"),
                ],
            },
        ),
        ParamSpec::new(
            "bands",
            "Plot",
            "Confidence",
            ParamKind::Choice {
                default: "none",
                options: &[
                    ("none", "No bands"),
                    ("confidence", "Confidence bands"),
                    ("prediction", "Prediction bands"),
                ],
            },
        ),
        confidence_param(),
    ]
}

/// The Diagnostics and Flag tabs: tests of the residuals, properties of the parameters, the
/// fits flagged, and the table of residuals.
fn diagnostic_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new("runs_test", "Runs test", "Diagnostics", ParamKind::Bool(false)),
        ParamSpec::new(
            "normality",
            "Normality of residuals (D'Agostino-Pearson)",
            "Diagnostics",
            ParamKind::Bool(false),
        ),
        ParamSpec::new(
            "replicates_test",
            "Lack-of-fit test (replicates)",
            "Diagnostics",
            ParamKind::Bool(false),
        ),
        ParamSpec::new(
            "homoscedasticity",
            "Test for homoscedasticity (Breusch-Pagan on the residuals)",
            "Diagnostics",
            ParamKind::Bool(false),
        ),
        ParamSpec::new(
            "hougaard",
            "Hougaard's skewness of the parameters",
            "Diagnostics",
            ParamKind::Bool(false),
        ),
        ParamSpec {
            help: "Between 0 and 1: how redundant each parameter is with the others (near 1, other combinations of parameters fit the data almost as well).",
            ..ParamSpec::new(
                "dependency",
                "Dependency of each parameter",
                "Diagnostics",
                ParamKind::Bool(false),
            )
        },
        ParamSpec {
            help: "0 = do not flag on this criterion.",
            ..ParamSpec::new(
                "flag_r2",
                "Flag fits with R squared below",
                "Flag",
                ParamKind::Number { default: 0.0, min: 0.0, max: 1.0 },
            )
        },
        ParamSpec {
            help: "0 = do not flag on this criterion.",
            ..ParamSpec::new(
                "flag_points",
                "Flag fits with fewer points than",
                "Flag",
                ParamKind::Integer { default: 0, min: 0, max: 100_000 },
            )
        },
        ParamSpec {
            help: "0 = do not flag on this criterion (typical: 0.9999).",
            ..ParamSpec::new(
                "flag_dependency",
                "Flag fits with a parameter dependency above",
                "Flag",
                ParamKind::Number { default: 0.0, min: 0.0, max: 1.0 },
            )
        },
        ParamSpec::new(
            "flag_normality",
            "Flag fits whose residuals fail the normality test",
            "Flag",
            ParamKind::Bool(false),
        ),
        ParamSpec::new(
            "flag_runs",
            "Flag fits that fail the runs test",
            "Flag",
            ParamKind::Bool(false),
        ),
        ParamSpec::new(
            "flag_alpha",
            "Significance level of the normality and runs tests",
            "Flag",
            ParamKind::Number { default: 0.05, min: 0.0001, max: 0.5 },
        ),
        ParamSpec {
            help: "0 = do not flag on this criterion.",
            ..ParamSpec::new(
                "flag_outliers",
                "Flag fits with more outliers than",
                "Flag",
                ParamKind::Integer { default: 0, min: 0, max: 100_000 },
            )
        },
        ParamSpec::new(
            "residuals_table",
            "Table of residuals",
            "Diagnostics",
            ParamKind::Bool(true),
        ),
    ]
}

/// The Output tab: the summary table of a parameter, Ki values and the Schild plot.
fn output_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec {
            help: "Name of a parameter or of a value of the results (LogEC50, EC50, Top…): its best-fit value in each data set, with its standard error, in a table ready to graph. Empty: no summary table.",
            ..ParamSpec::new("summary_param", "Table and graph of", "Output", ParamKind::Text(""))
        },
        ParamSpec::new(
            "summary_x",
            "The titles of the data sets are",
            "Output",
            ParamKind::Choice {
                default: "labels",
                options: &[
                    ("labels", "Labels: a bar graph, one bar per data set"),
                    ("x", "X values: an XY graph, X read from the titles"),
                ],
            },
        )
        .disabled_when(&[("summary_param", &[""])]),
        ParamSpec {
            help: "Cheng-Prusoff: Ki = IC50 / (1 + [radioligand]/Kd), for equations with an IC50 or a LogIC50. The concentration and the Kd are in the units of IC50 (molar when X is the log of a molar concentration), for example 1e-9.",
            ..ParamSpec::new(
                "ki",
                "Compute Ki from IC50 (Cheng-Prusoff)",
                "Output",
                ParamKind::Bool(false),
            )
        },
        ParamSpec::new("ki_ligand", "Radioligand concentration", "Output", ParamKind::Text(""))
            .disabled_when(&[("ki", &["false"])]),
        ParamSpec::new("ki_kd", "Kd of the radioligand", "Output", ParamKind::Text(""))
            .disabled_when(&[("ki", &["false"])]),
        ParamSpec {
            help: "Agonist curves with increasing concentrations of an antagonist: the first data set is the control (no antagonist), the titles of the others are the antagonist concentrations. Needs an equation with an EC50 or a LogEC50.",
            ..ParamSpec::new(
                "schild",
                "Dose ratios and Schild plot",
                "Output",
                ParamKind::Bool(false),
            )
        },
        ParamSpec::new(
            "schild_titles",
            "Antagonist concentrations in the titles",
            "Output",
            ParamKind::Choice {
                default: "conc",
                options: &[("conc", "As concentrations"), ("log", "As logarithms")],
            },
        )
        .disabled_when(&[("schild", &["false"])]),
    ]
}

/// The fitting options of the solver: method, weighting, convergence and outliers.
pub(super) fn options(input: &AnalysisInput<'_>) -> FitOptions {
    let method = match input.params.str("method", "ls") {
        "robust" => FitMethod::Robust,
        "poisson" => FitMethod::Poisson,
        _ => FitMethod::LeastSquares,
    };
    let weighting = match input.params.str("weighting", "none") {
        "rel" => Weighting::RelativeY2,
        "powk" => Weighting::PowerY(input.params.f64("weight_k", 1.0)),
        "invx" => Weighting::InvX,
        "invx2" => Weighting::InvX2,
        "sd" => Weighting::InvSd2,
        _ => Weighting::None,
    };
    // The sum of squares varies as the square of the distance to the minimum: a relative
    // decrease of 1e-12 leaves the parameters about 1e-6·√df standard errors from it (1e-8
    // left them 1e-4 standard errors away, visible in the fifth digit of an ill-determined
    // parameter).
    let tolerance = match input.params.str("strict", "medium") {
        "quick" => 1e-4,
        "strict" => 1e-15,
        _ => 1e-12,
    };
    FitOptions {
        weighting,
        method,
        max_iterations: 1000,
        tolerance,
        quasi_poisson: input.params.bool("quasi_poisson", false),
    }
}
