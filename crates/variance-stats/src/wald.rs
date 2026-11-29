//! Wald inference shared by the likelihood-based regressions (logistic, Poisson and Cox):
//! standard errors, z tests and confidence intervals from the covariance of the estimates.

use crate::Interval;
use crate::linalg::Matrix;
use crate::special::{norm_quantile, norm_sf};

/// Wald inference on each coefficient of a fit.
pub(crate) struct WaldInference {
    /// Standard errors.
    pub se: Vec<f64>,
    /// z statistics.
    pub z: Vec<f64>,
    /// Two-tailed P values.
    pub p: Vec<f64>,
    /// Confidence intervals of the coefficients.
    pub ci: Vec<Interval>,
    /// exp(coefficient) with its interval: odds, rate or hazard ratios.
    pub ratios: Vec<(f64, Interval)>,
}

/// Wald inference on the estimates `beta` with covariance `cov`, at the level `confidence`.
pub(crate) fn wald_inference(beta: &[f64], cov: &Matrix, confidence: f64) -> WaldInference {
    let zc = norm_quantile(0.5 + confidence / 2.0);
    let se: Vec<f64> = (0..beta.len()).map(|i| cov[(i, i)].max(0.0).sqrt()).collect();
    let z: Vec<f64> = beta.iter().zip(&se).map(|(b, s)| b / s).collect();
    let p = z.iter().map(|z| crate::p_min1(2.0 * norm_sf(z.abs()))).collect();
    let ci: Vec<Interval> =
        beta.iter().zip(&se).map(|(b, s)| Interval::symmetric(*b, zc * s)).collect();
    let ratios = beta
        .iter()
        .zip(&ci)
        .map(|(b, c)| (b.exp(), Interval::new(c.lower.exp(), c.upper.exp())))
        .collect();
    WaldInference { se, z, p, ci, ratios }
}
