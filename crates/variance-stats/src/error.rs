//! Error type shared by all statistical procedures.

use thiserror::Error;

/// Errors raised by statistical procedures.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum StatsError {
    /// Not enough observations for the requested computation.
    #[error("not enough data: {0}")]
    NotEnoughData(String),
    /// A parameter is outside its admissible domain.
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    /// A matrix is singular (or numerically singular).
    #[error("singular matrix: {0}")]
    Singular(String),
    /// An iterative algorithm failed to converge.
    #[error("did not converge: {0}")]
    NoConvergence(String),
}

/// Convenience alias.
pub type StatsResult<T> = Result<T, StatsError>;

/// Shortcut constructor for [`StatsError::NotEnoughData`].
pub fn not_enough(msg: impl Into<String>) -> StatsError {
    StatsError::NotEnoughData(msg.into())
}

/// Shortcut constructor for [`StatsError::InvalidArgument`].
pub fn invalid(msg: impl Into<String>) -> StatsError {
    StatsError::InvalidArgument(msg.into())
}
