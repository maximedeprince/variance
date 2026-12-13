//! # variance-analysis
//!
//! Every analysis of Variance is described by an [`AnalysisDef`]: an identifier, the
//! family it belongs to (menu *Analyze*), the table types it accepts, a declarative
//! parameter schema ([`spec::ParamSpec`]) and a pure function turning an
//! [`AnalysisInput`] into a [`ResultBook`].
//!
//! The registry ([`registry`]) is the single source of truth used by the menus, the
//! *Analyze Data* dialog, the scripts and the recalculation engine.

// Every `run_*` function has the signature of `AnalysisDef::run`, so that it can be
// registered, including the analyses that cannot fail.
#![allow(clippy::unnecessary_wraps)]

pub mod build;
pub mod equations;
pub mod input;
pub mod methods;
pub mod spec;

pub use methods::methods_paragraph;

mod cluster;
mod explore;
mod groups;
mod montecarlo;
mod narrative;
mod nonlin;
mod processing;
mod regression;
mod simulate;
mod survival;

use spec::ParamSpec;
use thiserror::Error;
use variance_core::graph::GraphKind;
use variance_core::{DataTable, ParamSet, Project, ResultBook, SheetId, TableKind};

/// Error raised by an analysis.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AnalysisError {
    /// The input does not suit the analysis.
    #[error("{0}")]
    Input(String),
    /// A statistical computation failed.
    #[error(transparent)]
    Stats(#[from] variance_stats::StatsError),
    /// The analysis panicked, a bug: the error names the analysis, and the data of the user
    /// are kept.
    #[error("internal error while running '{0}'")]
    Internal(&'static str),
}

/// Shorthand for input errors.
pub(crate) fn input_err(msg: impl Into<String>) -> AnalysisError {
    AnalysisError::Input(msg.into())
}

/// Result alias.
pub type AnalysisResult<T> = Result<T, AnalysisError>;

/// Families of analyses (sub-menus of *Analyze*).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Family {
    /// Data processing.
    DataProcessing,
    /// Data exploration and summary.
    Exploration,
    /// Regression and curves.
    Regression,
    /// Group comparison.
    GroupComparison,
    /// Agreement, reliability and diagnostic accuracy.
    AgreementDiagnostics,
    /// Survival analyses.
    Survival,
    /// Clustering.
    Clustering,
    /// Simulation.
    Simulation,
}

impl Family {
    /// All families in menu order.
    pub const ALL: [Family; 8] = [
        Family::DataProcessing,
        Family::Exploration,
        Family::Regression,
        Family::GroupComparison,
        Family::AgreementDiagnostics,
        Family::Survival,
        Family::Clustering,
        Family::Simulation,
    ];

    /// Menu label.
    pub fn label(self) -> &'static str {
        match self {
            Family::DataProcessing => "Prepare Data",
            Family::Exploration => "Describe and Explore",
            Family::Regression => "Curves and Regression",
            Family::GroupComparison => "Compare Groups",
            Family::AgreementDiagnostics => "Agreement and Diagnostics",
            Family::Survival => "Survival",
            Family::Clustering => "Clusters",
            Family::Simulation => "Simulate",
        }
    }
}

/// Graph created automatically after the analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphHint {
    /// No automatic graph.
    None,
    /// Graph of an output table with the given graph type.
    Output(usize, GraphKind),
    /// Superimpose the analysis curves on the graphs of the input table.
    CurvesOnInput,
}

/// Everything an analysis needs.
pub struct AnalysisInput<'a> {
    /// Input table.
    pub table: &'a DataTable,
    /// Data sets selected (resolved: never empty unless the table has none).
    pub datasets: Vec<usize>,
    /// Parameters (defaults merged with the user's choices).
    pub params: &'a ParamSet,
    /// Project (user equations, info constants).
    pub project: &'a Project,
    /// Name of the input sheet.
    pub input_name: &'a str,
    /// Input sheet, when the analysed data belong to the project (`None` for data
    /// produced on the fly, e.g. by a Monte Carlo simulation).
    pub input_id: Option<SheetId>,
}

/// Definition of an analysis.
pub struct AnalysisDef {
    /// Stable identifier (stored in project files and used by scripts).
    pub id: &'static str,
    /// Menu label.
    pub name: &'static str,
    /// Family.
    pub family: Family,
    /// Accepted table types (empty = any).
    pub tables: &'static [TableKind],
    /// One-line description.
    pub description: &'static str,
    /// Parameter schema.
    pub params: fn() -> Vec<ParamSpec>,
    /// Computation.
    pub run: fn(&AnalysisInput<'_>) -> AnalysisResult<ResultBook>,
    /// Automatic graph.
    pub graph: GraphHint,
}

impl AnalysisDef {
    /// Whether the analysis accepts a table type.
    pub fn accepts(&self, kind: TableKind) -> bool {
        self.tables.is_empty() || self.tables.contains(&kind)
    }

    /// Full schema (analysis parameters followed by the shared output options).
    pub fn schema(&self) -> Vec<ParamSpec> {
        let mut v = (self.params)();
        for o in spec::output_options() {
            if !v.iter().any(|s| s.key == o.key) {
                v.push(o);
            }
        }
        v
    }

    /// Default parameters.
    pub fn default_params(&self) -> ParamSet {
        spec::defaults(&self.schema())
    }
}

/// All analyses, in menu order.
pub fn registry() -> &'static [AnalysisDef] {
    use std::sync::OnceLock;
    static REG: OnceLock<Vec<AnalysisDef>> = OnceLock::new();
    REG.get_or_init(|| {
        let mut v = Vec::new();
        v.extend(processing::defs());
        v.extend(explore::defs());
        v.extend(regression::defs());
        v.extend(groups::defs());
        v.extend(survival::defs());
        v.extend(cluster::defs());
        v.extend(simulate::defs());
        v.extend(montecarlo::defs());
        v
    })
}

/// Finds an analysis by identifier.
pub fn find(id: &str) -> Option<&'static AnalysisDef> {
    registry().iter().find(|d| d.id == id)
}

/// Initial value rule of a parameter of a custom equation that has no rule of its own,
/// guessed from its name (YMAX for Top, XATYMID for EC50…).
pub fn automatic_initial_rule(parameter: &str) -> &'static str {
    nonlin::generic_rule(parameter)
}

/// The parameters of an equation written by the user ("Y = …").
///
/// # Errors
///
/// Returns why the equation cannot be read.
pub fn equation_parameters(source: &str) -> Result<Vec<String>, String> {
    variance_expr::Equation::parse(source)
        .map(|e| e.parameters().to_vec())
        .map_err(|e| e.to_string())
}

pub use nonlin::{NonlinGroupInfo, NonlinInfo};

/// Resolves an equation chosen by name or custom text (`plot_function`, `sim_xy`, `nonlin`).
///
/// # Errors
///
/// Returns an [`AnalysisError`] if the equation is unknown or fails to parse.
pub fn resolve_equation(
    input: &AnalysisInput<'_>,
    key: &str,
    custom_key: &str,
) -> AnalysisResult<(variance_expr::Equation, String)> {
    let m = nonlin::resolve_model(input, key, custom_key)?;
    Ok((m.eq, m.name))
}

/// Resolves the nonlinear-regression equation, filtered data sets, constraints, and documented
/// starting values for an analysis input.
///
/// # Errors
///
/// Returns an [`AnalysisError`] if the equation, constraints, or data are invalid.
pub fn nonlin_info(input: &AnalysisInput<'_>) -> AnalysisResult<NonlinInfo> {
    nonlin::inspect_nonlin(input)
}

/// One term of a multiple-regression model: a product of `(variable_index, power)` factors.
pub type ModelTerm = Vec<(usize, u32)>;

/// Resolves the full (and optional simpler) model terms for a multiple-regression analysis as
/// lists of `(variable_index, power)` factors.
///
/// # Errors
///
/// Returns an [`AnalysisError`] if the term specification is invalid or empty.
pub fn model_terms(
    input: &AnalysisInput<'_>,
    y_var: usize,
) -> AnalysisResult<(Vec<ModelTerm>, Option<Vec<ModelTerm>>)> {
    regression::resolved_terms(input, y_var)
}

/// Parameters whose default depends on the table analysed (the dialog of a new analysis
/// starts with them): the grouping and response variables of Extract and Rearrange.
pub fn table_defaults(analysis: &str, t: &DataTable) -> Vec<(&'static str, f64)> {
    match analysis {
        "extract" => {
            let (group, response) = processing::extract_defaults(t);
            vec![("group", group as f64), ("response", response as f64)]
        }
        _ => Vec::new(),
    }
}

/// Runs an analysis with parameters merged over its defaults. Panics inside an
/// analysis are caught and reported as errors so that user data is never lost.
///
/// # Errors
///
/// The error of the analysis: data that do not suit it ([`AnalysisError::Input`]), a
/// computation that failed ([`AnalysisError::Stats`]), or a panic caught
/// ([`AnalysisError::Internal`]).
pub fn run(
    def: &AnalysisDef,
    table: &DataTable,
    datasets: &[usize],
    params: &ParamSet,
    project: &Project,
    input_name: &str,
    input_id: Option<SheetId>,
) -> AnalysisResult<ResultBook> {
    let merged = def.default_params().merged(params);
    let datasets = if datasets.is_empty() {
        (0..table.datasets.len()).collect()
    } else {
        datasets.iter().copied().filter(|&d| d < table.datasets.len()).collect()
    };
    let input = AnalysisInput { table, datasets, params: &merged, project, input_name, input_id };
    let (digits, style) = spec::read_output(&merged);
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (def.run)(&input)));
    match outcome {
        Ok(Ok(mut book)) => {
            book.digits = digits;
            book.p_style = style;
            // Narrative results of the analyses that do not write their own.
            if !book.tabs.iter().any(|t| t.name == narrative::TAB)
                && let Some(tab) = narrative::from_book(def.id, &book, &merged)
            {
                book.tabs.push(tab);
            }
            Ok(book)
        }
        Ok(Err(e)) => Err(e),
        Err(_) => Err(AnalysisError::Internal(def.name)),
    }
}

#[cfg(test)]
mod tests;
