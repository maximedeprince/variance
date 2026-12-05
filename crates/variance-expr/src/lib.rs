//! # variance-expr
//!
//! The equation language used for nonlinear regression models, user-defined transforms,
//! "Plot a function" and simulations.
//!
//! ```text
//! ; Comments start with a semicolon (or //)
//! Span = Top - Bottom
//! Y = Bottom + Span/(1 + 10^((LogEC50 - X)*HillSlope))
//! ```
//!
//! * Names are case-insensitive (`HillSlope` and `Hillslope` are the same parameter).
//! * Intermediate variables are allowed; every unknown name is a **parameter**.
//! * An equation whose right-hand side uses `Y` is **implicit** and solved numerically.
//! * `Y' = …` defines a **differential** equation, integrated from `X0` (parameter, default
//!   0) with the initial value given by the parameter `Y0`.
//! * Functions: `abs sqrt exp ln log log10 log2 sin cos tan asin acos atan atan2 sinh cosh
//!   tanh int floor ceil round min max sign gamma gammaln erf erfc zdist tdist chidist
//!   fdist deg rad IF(condition, then, else)`; constant `PI`.
//! * Operators: `+ - * / ^`, comparisons `< > <= >= = <>` and `AND OR NOT`.
//!
//! The source is split into tokens and parsed (`parser`), then compiled (`program`): names
//! become slots of a flat array laid out as inputs, parameters and locals, so that evaluating
//! a model at many points (`eval`) never looks a name up.

mod ast;
mod eval;
mod parser;
mod program;
mod pycode;
mod rcode;

pub use ast::Func;
pub use program::{Equation, EquationKind, Program};

use thiserror::Error;

/// Error raised while parsing or compiling an expression.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("line {line}, column {column}: {message}")]
pub struct ExprError {
    /// Human readable message.
    pub message: String,
    /// 1-based line.
    pub line: usize,
    /// 1-based column.
    pub column: usize,
}

impl ExprError {
    /// An error at a position of the source.
    pub(crate) fn new(message: impl Into<String>, line: usize, column: usize) -> Self {
        Self { message: message.into(), line, column }
    }
}

/// Evaluates a constant expression such as `10^-3*2` (no variables allowed).
///
/// # Errors
///
/// Returns an [`ExprError`] when the text is not a valid expression or names a variable.
pub fn eval_constant(src: &str) -> Result<f64, ExprError> {
    let prog = Program::compile_expression(src, &[])?;
    if !prog.parameters().is_empty() {
        return Err(ExprError::new(format!("unknown name '{}'", prog.parameters()[0]), 1, 1));
    }
    Ok(prog.eval(&[], &[]))
}
