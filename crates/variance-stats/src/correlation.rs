//! Pearson and Spearman correlation coefficients, with their tests and confidence intervals.

use crate::descriptive::mean;
use crate::dist::{Continuous, StudentT};
use crate::error::{StatsResult, invalid, not_enough};
use crate::rank::rank;
use crate::special::norm_quantile;
use crate::{Interval, Tail};
use serde::{Deserialize, Serialize};

/// Result of a correlation analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Correlation {
    /// Correlation coefficient (r or rs).
    pub r: f64,
    /// r².
    pub r_squared: f64,
    /// P value.
    pub p: f64,
    /// Confidence interval of the coefficient.
    pub ci: Interval,
    /// Number of XY pairs.
    pub n: usize,
    /// t statistic of the test.
    pub t: f64,
}

fn pearson_r(x: &[f64], y: &[f64]) -> f64 {
    let (mx, my) = (mean(x), mean(y));
    let mut sxy = 0.0;
    let mut sxx = 0.0;
    let mut syy = 0.0;
    for (a, b) in x.iter().zip(y) {
        sxy += (a - mx) * (b - my);
        sxx += (a - mx).powi(2);
        syy += (b - my).powi(2);
    }
    sxy / (sxx * syy).sqrt()
}

/// Test and confidence interval of a coefficient `r` from `n` pairs (Fisher's z transform).
fn finish(r: f64, n: usize, tail: Tail, confidence: f64) -> Correlation {
    let df = n as f64 - 2.0;
    let r_c = r.clamp(-1.0, 1.0);
    let t = if r_c.abs() >= 1.0 {
        r_c.signum() * f64::INFINITY
    } else {
        r_c * (df / (1.0 - r_c * r_c)).sqrt()
    };
    let dist = StudentT::new(df);
    let p = tail.p_from_tails(dist.sf(t), dist.cdf(t));
    let ci = if n > 3 && r_c.abs() < 1.0 {
        let z = r_c.atanh();
        let se = 1.0 / (n as f64 - 3.0).sqrt();
        let zc = norm_quantile(0.5 + confidence / 2.0);
        Interval::new((z - zc * se).tanh(), (z + zc * se).tanh())
    } else {
        Interval::new(f64::NAN, f64::NAN)
    };
    Correlation { r: r_c, r_squared: r_c * r_c, p, ci, n, t }
}

/// Pearson correlation of paired values (pairs with a non-finite member are dropped).
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than three complete pairs, and `InvalidArgument` when one
/// variable has no variance.
pub fn pearson(x: &[f64], y: &[f64], tail: Tail, confidence: f64) -> StatsResult<Correlation> {
    let (xs, ys) = pairs(x, y)?;
    let r = pearson_r(&xs, &ys);
    if !r.is_finite() {
        return Err(invalid("one variable has zero variance"));
    }
    Ok(finish(r, xs.len(), tail, confidence))
}

/// Spearman rank correlation.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than three complete pairs, and `InvalidArgument` when one
/// variable has no variance.
pub fn spearman(x: &[f64], y: &[f64], tail: Tail, confidence: f64) -> StatsResult<Correlation> {
    let (xs, ys) = pairs(x, y)?;
    let rx = rank(&xs).ranks;
    let ry = rank(&ys).ranks;
    let r = pearson_r(&rx, &ry);
    if !r.is_finite() {
        return Err(invalid("one variable has zero variance"));
    }
    Ok(finish(r, xs.len(), tail, confidence))
}

/// The complete pairs (both values finite); at least three are needed.
fn pairs(x: &[f64], y: &[f64]) -> StatsResult<(Vec<f64>, Vec<f64>)> {
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for (a, b) in x.iter().zip(y) {
        if a.is_finite() && b.is_finite() {
            xs.push(*a);
            ys.push(*b);
        }
    }
    if xs.len() < 3 {
        return Err(not_enough("at least 3 XY pairs are needed"));
    }
    Ok((xs, ys))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pearson_basic() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        let y = [2.0, 4.0, 5.0, 4.0, 5.0];
        let c = pearson(&x, &y, Tail::Two, 0.95).unwrap();
        assert!((c.r - 0.774_596_669_241_483_4).abs() < 1e-12);
        assert!((c.p - 0.124_08).abs() < 1e-4);
    }

    #[test]
    fn spearman_perfect() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        let y = [1.0, 8.0, 27.0, 64.0, 125.0];
        let c = spearman(&x, &y, Tail::Two, 0.95).unwrap();
        assert!((c.r - 1.0).abs() < 1e-12);
    }
}
