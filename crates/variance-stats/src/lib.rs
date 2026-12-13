//! # variance-stats
//!
//! Self-contained numerical and statistical engine used by Variance.
//!
//! The crate is organised in layers:
//!
//! * **numerics**: special functions ([`special`]), quadrature ([`quad`]), dense linear
//!   algebra ([`linalg`]) and a reproducible random generator ([`random`]);
//! * **distributions**: continuous and discrete laws ([`dist`]) plus the multivariate
//!   distributions needed by multiple-comparison procedures ([`range`]);
//! * **procedures**: descriptive statistics, hypothesis tests, regression, survival,
//!   multivariate methods, smoothing…
//!
//! Every procedure takes plain slices and returns plain result structures; there is no
//! knowledge of data tables or user interface here, which keeps the engine easy to test.

pub mod agreement;
pub mod ancova;
pub mod anova;
pub mod cluster;
pub mod contingency;
pub mod correlation;
pub mod cox;
pub mod descriptive;
pub mod dist;
pub mod error;
pub mod freq;
pub mod glm;
pub mod linalg;
pub mod linreg;
pub mod logistic;
pub mod mixed;
mod mixed_cov;
pub mod multcomp;
pub mod multireg;
pub mod negbin;
pub mod nonlin;
pub mod nonparam;
pub mod normality;
pub mod outliers;
pub mod padjust;
pub mod pca;
pub mod power;
pub mod proportion;
pub mod quad;
pub mod random;
pub mod range;
pub mod rank;
pub mod reliability;
pub mod roc;
pub mod roots;
pub mod smooth;
pub mod special;
pub mod survival;
pub mod ttest;
mod wald;

pub use error::{StatsError, StatsResult};

/// Confidence interval `[lower, upper]`.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Interval {
    /// Lower bound.
    pub lower: f64,
    /// Upper bound.
    pub upper: f64,
}

impl Interval {
    /// Creates a new interval.
    pub fn new(lower: f64, upper: f64) -> Self {
        Self { lower, upper }
    }

    /// Symmetric interval `center ± half_width`.
    pub fn symmetric(center: f64, half_width: f64) -> Self {
        Self { lower: center - half_width, upper: center + half_width }
    }

    /// Whether `value` lies inside the closed interval.
    pub fn contains(&self, value: f64) -> bool {
        value >= self.lower && value <= self.upper
    }
}

/// Tail of a hypothesis test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Tail {
    /// Two-tailed (default).
    #[default]
    Two,
    /// One-tailed, alternative "greater than".
    Greater,
    /// One-tailed, alternative "less than".
    Less,
}

impl Tail {
    /// Converts an upper-tail and lower-tail probability pair into the P value of this tail.
    pub fn p_from_tails(self, p_upper: f64, p_lower: f64) -> f64 {
        match self {
            Tail::Two => p_min1(2.0 * nan_min(p_upper, p_lower)),
            Tail::Greater => p_upper,
            Tail::Less => p_lower,
        }
    }
}

/// `min(p, 1)` for a P value, keeping NaN: an undefined P value (no degrees of freedom, zero
/// standard error…) must stay undefined, whereas `f64::min` would return 1.
pub fn p_min1(p: f64) -> f64 {
    if p.is_nan() { p } else { p.min(1.0) }
}

/// The smaller of two values, NaN if either is NaN (`f64::min` returns the other one).
pub fn nan_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) }
}

/// Base-10 logarithm of `v / s` (both positive). For a ratio between 1/2 and 2 it is
/// computed as `ln_1p((v − s) / s) / ln 10`, from the exact difference v − s: the logarithms of
/// values sharing many leading digits then keep the digits of their ratios, which
/// log10 v − log10 s loses (log10 of values near 1e9 differing by units keeps only 6
/// significant digits of their differences). Elsewhere, log10 v − log10 s.
pub fn log10_ratio(v: f64, s: f64) -> f64 {
    let r = v / s;
    if (0.5..=2.0).contains(&r) {
        ((v - s) / s).ln_1p() / std::f64::consts::LN_10
    } else {
        v.log10() - s.log10()
    }
}

/// [`log10_ratio`] of each value against `s`: logarithms relative to a common value, for the
/// statistics of log-transformed data that a common factor does not change.
pub fn log10_relative(values: &[f64], s: f64) -> Vec<f64> {
    values.iter().map(|&v| log10_ratio(v, s)).collect()
}

/// Natural logarithms relative to `s`, ln(v / s), computed as [`log10_ratio`] is.
pub fn ln_relative(values: &[f64], s: f64) -> Vec<f64> {
    values.iter().map(|&v| log10_ratio(v, s) * std::f64::consts::LN_10).collect()
}

/// Returns the values of `data` that are finite, in order.
pub fn finite(data: &[f64]) -> Vec<f64> {
    data.iter().copied().filter(|v| v.is_finite()).collect()
}
