//! Confidence intervals for proportions and exact binomial tests.

use crate::dist::{binom_cdf, binom_pmf, binom_sf_ge};
use crate::special::{inv_reg_inc_beta, norm_quantile};
use crate::{Interval, Tail};
use serde::{Deserialize, Serialize};

/// Method for the confidence interval of a proportion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ProportionCi {
    /// Wilson score interval, without continuity correction (recommended by Brown, Cai and
    /// DasGupta, 2001).
    #[default]
    WilsonBrown,
    /// Exact Clopper-Pearson interval.
    ClopperPearson,
    /// Wald (normal approximation), not recommended.
    Wald,
}

/// Confidence interval of the proportion `x / n`.
pub fn proportion_ci(x: f64, n: f64, confidence: f64, method: ProportionCi) -> Interval {
    if n <= 0.0 {
        return Interval::new(f64::NAN, f64::NAN);
    }
    let p = x / n;
    let z = norm_quantile(0.5 + confidence / 2.0);
    match method {
        ProportionCi::WilsonBrown => {
            let z2 = z * z;
            let center = (p + z2 / (2.0 * n)) / (1.0 + z2 / n);
            let half = z / (1.0 + z2 / n) * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt();
            let lower = if x <= 0.0 { 0.0 } else { (center - half).max(0.0) };
            let upper = if x >= n { 1.0 } else { (center + half).min(1.0) };
            Interval::new(lower, upper)
        }
        ProportionCi::ClopperPearson => {
            let a = 1.0 - confidence;
            let lower = if x <= 0.0 { 0.0 } else { inv_reg_inc_beta(x, n - x + 1.0, a / 2.0) };
            let upper = if x >= n { 1.0 } else { inv_reg_inc_beta(x + 1.0, n - x, 1.0 - a / 2.0) };
            Interval::new(lower, upper)
        }
        ProportionCi::Wald => {
            let half = z * (p * (1.0 - p) / n).sqrt();
            Interval::new((p - half).max(0.0), (p + half).min(1.0))
        }
    }
}

/// Exact binomial test of H0: success probability = `p0`. The two-sided P value sums the
/// probabilities of all outcomes no more likely than the observed one.
pub fn binomial_test(x: u64, n: u64, p0: f64, tail: Tail) -> f64 {
    match tail {
        Tail::Greater => binom_sf_ge(x as i64, n, p0),
        Tail::Less => binom_cdf(x as i64, n, p0),
        Tail::Two => {
            let px = binom_pmf(x, n, p0);
            let tol = px * (1.0 + 1e-7);
            (0..=n).map(|k| binom_pmf(k, n, p0)).filter(|&p| p <= tol).sum::<f64>().min(1.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intervals() {
        let w = proportion_ci(7.0, 10.0, 0.95, ProportionCi::WilsonBrown);
        assert!((w.lower - 0.3968).abs() < 1e-3 && (w.upper - 0.8922).abs() < 1e-3);
        let cp = proportion_ci(7.0, 10.0, 0.95, ProportionCi::ClopperPearson);
        assert!((cp.lower - 0.3475).abs() < 1e-3 && (cp.upper - 0.9333).abs() < 1e-3);
    }

    #[test]
    fn binomial() {
        assert!((binomial_test(9, 10, 0.5, Tail::Two) - 22.0 / 1024.0).abs() < 1e-12);
    }
}
