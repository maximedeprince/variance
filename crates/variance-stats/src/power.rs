//! Power and sample size of t tests, from the noncentral t distribution.

use crate::dist::{Continuous, StudentT};
use crate::special::{ln_gamma, norm_cdf};

/// Distribution function of the noncentral t distribution with `df` degrees of freedom and
/// noncentrality `ncp`: `P(T ≤ t)`, `T = (Z + ncp) / √(χ²_df / df)`. Computed by integrating
/// `Φ(t·s − ncp)` over the density of `s = √(χ²_df / df)` (Simpson's rule).
pub fn noncentral_t_cdf(t: f64, df: f64, ncp: f64) -> f64 {
    if df.is_nan() || df <= 0.0 || !t.is_finite() || !ncp.is_finite() {
        return f64::NAN;
    }
    // Density of s: 2·(df/2)^(df/2) / Γ(df/2) · s^(df − 1) · exp(−df·s²/2).
    let h = df / 2.0;
    let ln_c = std::f64::consts::LN_2 + h * h.ln() - ln_gamma(h);
    let density = |s: f64| {
        if s <= 0.0 {
            return if df == 1.0 { (ln_c).exp() } else { 0.0 };
        }
        (ln_c + (df - 1.0) * s.ln() - df * s * s / 2.0).exp()
    };
    // s has mean ≈ 1 and SD ≈ 1/√(2·df); beyond 1 + 40 SD (or s = 60) the density is nil.
    let upper = (1.0 + 40.0 / (2.0 * df).sqrt()).clamp(4.0, 60.0);
    let n = 4000;
    let step = upper / n as f64;
    let f = |s: f64| norm_cdf(t * s - ncp) * density(s);
    let mut sum = f(0.0) + f(upper);
    for i in 1..n {
        let s = i as f64 * step;
        sum += if i % 2 == 1 { 4.0 } else { 2.0 } * f(s);
    }
    (sum * step / 3.0).clamp(0.0, 1.0)
}

/// Design of the t test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerDesign {
    /// Two independent groups of `n` values each (unpaired t test).
    Unpaired,
    /// `n` pairs (paired t test; the SD is that of the differences), or one sample.
    Paired,
}

/// Power of a two-tailed t test detecting a difference `diff` with standard deviation `sd`,
/// at significance level `alpha`, with `n` values per group (or `n` pairs).
pub fn t_test_power(design: PowerDesign, diff: f64, sd: f64, n: f64, alpha: f64) -> f64 {
    let (df, se) = match design {
        PowerDesign::Unpaired => (2.0 * n - 2.0, sd * (2.0 / n).sqrt()),
        PowerDesign::Paired => (n - 1.0, sd / n.sqrt()),
    };
    let valid = df >= 1.0 && se > 0.0 && alpha > 0.0 && alpha < 1.0;
    if !valid {
        return f64::NAN;
    }
    let ncp = diff.abs() / se;
    let crit = StudentT::new(df).quantile(1.0 - alpha / 2.0);
    (1.0 - noncentral_t_cdf(crit, df, ncp) + noncentral_t_cdf(-crit, df, ncp)).clamp(0.0, 1.0)
}

/// Smallest number of values per group (or of pairs) giving at least `power` (as a fraction)
/// to the two-tailed t test; `None` beyond ten million.
pub fn t_test_sample_size(
    design: PowerDesign,
    diff: f64,
    sd: f64,
    alpha: f64,
    power: f64,
) -> Option<u64> {
    if !(diff.abs() > 0.0 && sd > 0.0 && power > 0.0 && power < 1.0) {
        return None;
    }
    let ok = |n: u64| t_test_power(design, diff, sd, n as f64, alpha) >= power;
    let mut hi = 2_u64;
    while !ok(hi) {
        hi *= 2;
        if hi > 10_000_000 {
            return None;
        }
    }
    let mut lo = hi / 2;
    if lo < 2 {
        return Some(2);
    }
    // ok(hi), not ok(lo): the smallest n in (lo, hi].
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if ok(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Some(hi)
}

/// Power of the two-tailed comparison of two proportions `p1` and `p2` with `n` subjects
/// per group (normal approximation without continuity correction, Fleiss 1981):
/// Φ( (|p1 − p2|·√n − z·√(2·p̄·q̄)) / √(p1·q1 + p2·q2) ), p̄ = (p1 + p2)/2.
pub fn proportions_power(p1: f64, p2: f64, n: f64, alpha: f64) -> f64 {
    use crate::dist::Normal;
    let valid = (0.0..=1.0).contains(&p1)
        && (0.0..=1.0).contains(&p2)
        && p1 != p2
        && n > 0.0
        && alpha > 0.0
        && alpha < 1.0;
    if !valid {
        return f64::NAN;
    }
    let z = Normal::STANDARD.quantile(1.0 - alpha / 2.0);
    let pm = (p1 + p2) / 2.0;
    let spread = (p1 * (1.0 - p1) + p2 * (1.0 - p2)).sqrt();
    if spread <= 0.0 {
        return 1.0;
    }
    norm_cdf(((p1 - p2).abs() * n.sqrt() - z * (2.0 * pm * (1.0 - pm)).sqrt()) / spread)
}

/// Subjects per group giving at least `power` to the comparison of two proportions (same
/// approximation): `[z·√(2·p̄·q̄) + z_β·√(p1·q1 + p2·q2)]² / (p1 − p2)²`, rounded up.
pub fn proportions_sample_size(p1: f64, p2: f64, alpha: f64, power: f64) -> Option<u64> {
    use crate::dist::Normal;
    if !(power > 0.0 && power < 1.0 && alpha > 0.0 && alpha < 1.0) || p1 == p2 {
        return None;
    }
    if !(0.0..=1.0).contains(&p1) || !(0.0..=1.0).contains(&p2) {
        return None;
    }
    let z = Normal::STANDARD.quantile(1.0 - alpha / 2.0);
    let zb = Normal::STANDARD.quantile(power);
    let pm = (p1 + p2) / 2.0;
    let n = (z * (2.0 * pm * (1.0 - pm)).sqrt() + zb * (p1 * (1.0 - p1) + p2 * (1.0 - p2)).sqrt())
        .powi(2)
        / (p1 - p2).powi(2);
    (n.is_finite() && n < 1e9).then(|| n.ceil().max(2.0) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noncentral_t_reduces_to_student_and_normal() {
        let t = StudentT::new(7.0);
        for x in [-2.0, -0.5, 0.0, 1.3, 3.0] {
            assert!((noncentral_t_cdf(x, 7.0, 0.0) - t.cdf(x)).abs() < 1e-7);
        }
        // With many degrees of freedom, T ≈ Z + ncp.
        assert!((noncentral_t_cdf(2.5, 5000.0, 1.0) - norm_cdf(1.5)).abs() < 1e-3);
    }

    #[test]
    fn power_matches_reference_values() {
        // R: power.t.test(n = 20, delta = 1, sd = 1) → power = 0.8689528.
        let p = t_test_power(PowerDesign::Unpaired, 1.0, 1.0, 20.0, 0.05);
        assert!((p - 0.8689528).abs() < 1e-5, "{p}");
        // R: power.t.test(delta = 1, sd = 1, power = 0.8) → n = 16.71477, i.e. 17 per group.
        assert_eq!(t_test_sample_size(PowerDesign::Unpaired, 1.0, 1.0, 0.05, 0.8), Some(17));
        // R: power.t.test(n = 10, delta = 1, sd = 1, type = "paired") → 0.8030962.
        let p = t_test_power(PowerDesign::Paired, 1.0, 1.0, 10.0, 0.05);
        assert!((p - 0.8030962).abs() < 1e-5, "{p}");
        // Chapter 10: 0.15 against 0.32 needs 96.5, i.e. 97 per group for 80 %.
        assert_eq!(proportions_sample_size(0.15, 0.32, 0.05, 0.8), Some(97));
        let p = proportions_power(0.15, 0.32, 97.0, 0.05);
        assert!(p > 0.80 && p < 0.81, "{p}");
    }
}
