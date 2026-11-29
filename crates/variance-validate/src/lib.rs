//! # variance-validate
//!
//! Differential validation of Variance's analyses. Test cases are generated
//! deterministically from a seed (`generator`), run through Variance's analysis registry
//! (`runner`, `extract`), computed again by R (`validation/r/reference.R`, called by
//! `rbridge`) or compared with NIST certified values, then compared quantity by quantity
//! with tolerances suited to each quantity (`compare`). The campaign ends with a report
//! (`report`); a divergent case can be replayed and reduced to a minimal form (`shrink`); a
//! frozen sample of R results (`golden`) lets `cargo test` catch regressions without R.

use thiserror::Error;

/// Errors returned by the validation pipeline (file I/O, JSON parsing, R invocation,
/// result extraction or case shrinking).
#[derive(Debug, Error)]
pub enum ValidateError {
    /// Reading or writing a validation file failed.
    #[error("{0}")]
    Io(String),
    /// Parsing a JSONL record failed.
    #[error("{0}")]
    Parse(String),
    /// Finding or invoking `Rscript` failed.
    #[error("{0}")]
    Rscript(String),
    /// Extracting a quantity from a Variance result book failed.
    #[error("{0}")]
    Extract(String),
    /// Other validation error.
    #[error("{0}")]
    Other(String),
}

impl From<String> for ValidateError {
    fn from(message: String) -> Self {
        Self::Other(message)
    }
}

impl From<&str> for ValidateError {
    fn from(message: &str) -> Self {
        Self::Other(message.to_string())
    }
}

/// Result alias for validation operations.
pub type ValidateResult<T> = Result<T, ValidateError>;

pub mod case;
pub mod compare;
pub mod extract;
pub mod generator;
pub mod golden;
pub mod num;
pub mod rbridge;
pub mod report;
pub mod rng;
pub mod runner;
pub mod shrink;
pub mod tables;
