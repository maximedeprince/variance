//! Probability distributions.
//!
//! Continuous laws implement [`Continuous`]; discrete laws are exposed as free functions.
//! Survival functions (`sf`) are computed directly rather than as `1 − cdf` so that very
//! small upper-tail probabilities keep full relative precision.

use crate::roots::bisect;
use crate::special::{
    inv_reg_inc_beta_xy, ln_choose, ln_gamma, norm_cdf, norm_pdf, norm_quantile, norm_sf,
    reg_inc_beta, reg_inc_gamma_p, reg_inc_gamma_q,
};

/// Common interface of continuous distributions.
pub trait Continuous {
    /// Probability density function.
    fn pdf(&self, x: f64) -> f64;
    /// Cumulative distribution function P(X ≤ x).
    fn cdf(&self, x: f64) -> f64;
    /// Survival function P(X > x).
    fn sf(&self, x: f64) -> f64 {
        1.0 - self.cdf(x)
    }
    /// Quantile (inverse CDF).
    fn quantile(&self, p: f64) -> f64;
}

/// Normal distribution N(mean, sd²).
#[derive(Debug, Clone, Copy)]
pub struct Normal {
    /// Mean.
    pub mean: f64,
    /// Standard deviation (> 0).
    pub sd: f64,
}

impl Normal {
    /// Standard normal N(0, 1).
    pub const STANDARD: Normal = Normal { mean: 0.0, sd: 1.0 };

    /// Creates a normal distribution.
    pub fn new(mean: f64, sd: f64) -> Self {
        Self { mean, sd }
    }
}

impl Continuous for Normal {
    fn pdf(&self, x: f64) -> f64 {
        norm_pdf((x - self.mean) / self.sd) / self.sd
    }
    fn cdf(&self, x: f64) -> f64 {
        norm_cdf((x - self.mean) / self.sd)
    }
    fn sf(&self, x: f64) -> f64 {
        norm_sf((x - self.mean) / self.sd)
    }
    fn quantile(&self, p: f64) -> f64 {
        self.mean + self.sd * norm_quantile(p)
    }
}

/// Student's t distribution.
#[derive(Debug, Clone, Copy)]
pub struct StudentT {
    /// Degrees of freedom (> 0, may be infinite).
    pub df: f64,
}

impl StudentT {
    /// Creates a t distribution.
    pub fn new(df: f64) -> Self {
        Self { df }
    }
}

impl Continuous for StudentT {
    fn pdf(&self, x: f64) -> f64 {
        let v = self.df;
        if v.is_infinite() || v > 1e7 {
            return norm_pdf(x);
        }
        (ln_gamma((v + 1.0) / 2.0)
            - ln_gamma(v / 2.0)
            - 0.5 * (v * std::f64::consts::PI).ln()
            - (v + 1.0) / 2.0 * (x * x / v).ln_1p())
        .exp()
    }
    fn cdf(&self, x: f64) -> f64 {
        if x < 0.0 { self.sf(-x) } else { 1.0 - self.sf(x) }
    }
    fn sf(&self, x: f64) -> f64 {
        let v = self.df;
        if x.is_nan() || v.is_nan() || v <= 0.0 {
            return f64::NAN;
        }
        if v.is_infinite() || v > 1e7 {
            return norm_sf(x);
        }
        if x < 0.0 {
            return 1.0 - self.sf(-x);
        }
        if x.is_infinite() {
            return 0.0;
        }
        // P(T > x) = I_y(v/2, 1/2) / 2 with y = v/(v + t²), its complement x' = t²/(v + t²)
        // being computed directly too: v/(v + t²) rounds t² away when |t| is small (P ≈ 0.5
        // was off by up to 1e-9), and 1 − I_{x'}(1/2, v/2) lost every digit of a small P
        // (t = 10.7 with 192 df gave 0 instead of 1.9e-21).
        let t2 = x * x;
        0.5 * crate::special::reg_inc_beta_xy(v / 2.0, 0.5, v / (v + t2), t2 / (v + t2))
    }
    fn quantile(&self, p: f64) -> f64 {
        let v = self.df;
        if !(0.0..=1.0).contains(&p) || v <= 0.0 {
            return f64::NAN;
        }
        if v.is_infinite() || v > 1e7 {
            return norm_quantile(p);
        }
        if p == 0.5 {
            return 0.0;
        }
        if p < 0.5 {
            return -self.quantile(1.0 - p);
        }
        if p == 1.0 {
            return f64::INFINITY;
        }
        // sf(t) = 0.5·I_x(v/2, 1/2) with x = v/(v+t²)
        let q = 1.0 - p;
        let (x, one_minus_x) = inv_reg_inc_beta_xy(v / 2.0, 0.5, 2.0 * q);
        (v * one_minus_x / x).sqrt()
    }
}

/// Chi-square distribution.
#[derive(Debug, Clone, Copy)]
pub struct ChiSquared {
    /// Degrees of freedom (> 0).
    pub df: f64,
}

impl ChiSquared {
    /// Creates a chi-square distribution.
    pub fn new(df: f64) -> Self {
        Self { df }
    }
}

impl Continuous for ChiSquared {
    fn pdf(&self, x: f64) -> f64 {
        if x < 0.0 {
            return 0.0;
        }
        let k = self.df / 2.0;
        ((k - 1.0) * x.ln() - x / 2.0 - k * 2f64.ln() - ln_gamma(k)).exp()
    }
    fn cdf(&self, x: f64) -> f64 {
        reg_inc_gamma_p(self.df / 2.0, x / 2.0)
    }
    fn sf(&self, x: f64) -> f64 {
        reg_inc_gamma_q(self.df / 2.0, x / 2.0)
    }
    fn quantile(&self, p: f64) -> f64 {
        if p.is_nan() || self.df.is_nan() || self.df <= 0.0 {
            return f64::NAN;
        }
        if p <= 0.0 {
            return 0.0;
        }
        if p >= 1.0 {
            return f64::INFINITY;
        }
        let mut hi = self.df.max(1.0);
        while self.cdf(hi) < p {
            hi *= 2.0;
        }
        if p > 0.5 {
            let q = 1.0 - p;
            bisect(|x| q - self.sf(x), 0.0, hi, 1e-14)
        } else {
            bisect(|x| self.cdf(x) - p, 0.0, hi, 1e-14)
        }
    }
}

/// Fisher–Snedecor F distribution.
#[derive(Debug, Clone, Copy)]
pub struct FisherF {
    /// Numerator degrees of freedom.
    pub d1: f64,
    /// Denominator degrees of freedom.
    pub d2: f64,
}

impl FisherF {
    /// Creates an F distribution.
    pub fn new(d1: f64, d2: f64) -> Self {
        Self { d1, d2 }
    }
}

impl Continuous for FisherF {
    fn pdf(&self, x: f64) -> f64 {
        if x <= 0.0 {
            return 0.0;
        }
        let (a, b) = (self.d1, self.d2);
        (0.5 * (a * (a * x).ln() + b * b.ln() - (a + b) * (a * x + b).ln())
            - x.ln()
            - crate::special::ln_beta(a / 2.0, b / 2.0))
        .exp()
    }
    fn cdf(&self, x: f64) -> f64 {
        if x <= 0.0 {
            return 0.0;
        }
        let (a, b) = (self.d1, self.d2);
        reg_inc_beta(a / 2.0, b / 2.0, a * x / (a * x + b))
    }
    fn sf(&self, x: f64) -> f64 {
        if x <= 0.0 {
            return 1.0;
        }
        let (a, b) = (self.d1, self.d2);
        if b.is_infinite() {
            return ChiSquared::new(a).sf(a * x);
        }
        reg_inc_beta(b / 2.0, a / 2.0, b / (b + a * x))
    }
    fn quantile(&self, p: f64) -> f64 {
        let (a, b) = (self.d1, self.d2);
        if p.is_nan() || a.is_nan() || b.is_nan() || a <= 0.0 || b <= 0.0 {
            return f64::NAN;
        }
        if p <= 0.0 {
            return 0.0;
        }
        if p >= 1.0 {
            return f64::INFINITY;
        }
        if b.is_infinite() {
            return ChiSquared::new(a).quantile(p) / a;
        }
        let (v, one_minus_v) = inv_reg_inc_beta_xy(b / 2.0, a / 2.0, 1.0 - p);
        (one_minus_v / v) * (b / a)
    }
}

/// Two-tailed P value of a t statistic.
pub fn t_p_two(t: f64, df: f64) -> f64 {
    crate::p_min1(2.0 * StudentT::new(df).sf(t.abs()))
}

/// Critical value t* such that P(|T| > t*) = alpha.
pub fn t_crit_two(alpha: f64, df: f64) -> f64 {
    StudentT::new(df).quantile(1.0 - alpha / 2.0)
}

/// Upper-tail P value of a chi-square statistic.
pub fn chi2_sf(x: f64, df: f64) -> f64 {
    ChiSquared::new(df).sf(x)
}

/// Upper-tail P value of an F statistic.
pub fn f_sf(f: f64, d1: f64, d2: f64) -> f64 {
    FisherF::new(d1, d2).sf(f)
}

/// Binomial probability mass function P(X = k), X ~ B(n, p).
pub fn binom_pmf(k: u64, n: u64, p: f64) -> f64 {
    if k > n {
        return 0.0;
    }
    if p == 0.0 {
        return if k == 0 { 1.0 } else { 0.0 };
    }
    if p == 1.0 {
        return if k == n { 1.0 } else { 0.0 };
    }
    let (k, n) = (k as f64, n as f64);
    (ln_choose(n, k) + k * p.ln() + (n - k) * (-p).ln_1p()).exp()
}

/// Binomial cumulative distribution P(X ≤ k).
pub fn binom_cdf(k: i64, n: u64, p: f64) -> f64 {
    if k < 0 {
        return 0.0;
    }
    if k as u64 >= n {
        return 1.0;
    }
    let k = k as f64;
    reg_inc_beta(n as f64 - k, k + 1.0, 1.0 - p)
}

/// Binomial survival P(X ≥ k).
pub fn binom_sf_ge(k: i64, n: u64, p: f64) -> f64 {
    if k <= 0 {
        return 1.0;
    }
    if k as u64 > n {
        return 0.0;
    }
    let k = k as f64;
    reg_inc_beta(k, n as f64 - k + 1.0, p)
}

/// Poisson cumulative distribution P(X ≤ k).
pub fn poisson_cdf(k: i64, lambda: f64) -> f64 {
    if k < 0 {
        return 0.0;
    }
    reg_inc_gamma_q(k as f64 + 1.0, lambda)
}

/// Hypergeometric probability: drawing `k` successes in `n` draws from a population of
/// `total` containing `successes` successes.
pub fn hypergeom_pmf(k: u64, total: u64, successes: u64, n: u64) -> f64 {
    let (k, t, s, n) = (k as f64, total as f64, successes as f64, n as f64);
    if k > s || k > n || n - k > t - s {
        return 0.0;
    }
    (ln_choose(s, k) + ln_choose(t - s, n - k) - ln_choose(t, n)).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1e-300)
    }

    #[test]
    fn student_upper_tail_for_small_t() {
        // Reference values: R 4.6.2, pt(t, df, lower.tail = FALSE). For t ≈ 1.6e-7 the tail
        // used to read 0.49999993406026044 (t² lost in v / (v + t²)).
        for (t, df, sf) in [
            (1.642_896_789_015_973e-7, 21.0, 0.499_999_935_233_247_26),
            (1e-12, 100.0, 0.499_999_999_999_602_04),
            (1e-3, 5.0, 0.499_620_393_386_098_82),
            (0.5, 3.0, 0.325_723_982_424_075_52),
            (2.0, 10.0, 0.036_694_017_385_370_196),
            (30.0, 4.0, 3.676_428_048_830_661_7e-6),
        ] {
            let got = StudentT::new(df).sf(t);
            assert!(close(got, sf, 1e-13), "t = {t}, df = {df}: {got} vs {sf}");
        }
    }

    #[test]
    fn student_small_tails_with_t_squared_below_df() {
        // Reference values: R 4.6.2, pt(t, df, lower.tail = FALSE). With t² < df the tail was
        // computed as 1 − I(1/2, df/2) and every digit of a small P was lost (0 for t = 10.66
        // with 192 df, a row of the row-by-row t tests with a common SD).
        for (t, df, sf) in [
            (10.662_618_651_629_989, 192.0, 1.903_237_479_036_666_1e-21),
            (8.0, 100.0, 1.136_432_403_864_040_1e-12),
            (40.0, 5000.0, 4.207_425_235_968_770_9e-304),
            (5.0, 30.0, 1.164_834_273_350_389_3e-5),
            (12.0, 200.0, 1.211_068_002_623_295_7e-25),
            (3.0, 1e4, 0.001_353_224_094_998_832_7),
        ] {
            let got = StudentT::new(df).sf(t);
            assert!(close(got, sf, 1e-12), "t = {t}, df = {df}: {got} vs {sf}");
        }
    }

    #[test]
    fn t_distribution() {
        let t = StudentT::new(10.0);
        assert!(close(t.quantile(0.975), 2.228_138_851_986_274, 1e-10));
        assert!(close(t.cdf(2.228_138_851_986_274), 0.975, 1e-10));
        // Closed form for df = 5: P = 1 − 2(asin(2/3) + (2√5/9)(37/27))/π ≈ 0.10193948
        assert!(close(t_p_two(2.0, 5.0), 0.101_939_48, 1e-6));
        let t1 = StudentT::new(1.0);
        assert!(close(t1.cdf(1.0), 0.75, 1e-12));
    }

    #[test]
    fn chi_square_and_f() {
        assert!(close(ChiSquared::new(1.0).quantile(0.95), 3.841_458_820_694_124, 1e-9));
        assert!(close(chi2_sf(3.841_458_820_694_124, 1.0), 0.05, 1e-9));
        assert!(close(FisherF::new(2.0, 10.0).quantile(0.95), 4.102_821_015_130_4, 1e-8));
        assert!(close(f_sf(4.102_821_015_130_4, 2.0, 10.0), 0.05, 1e-8));
        // Very small denominator df: accurate in the far upper tail and overflows cleanly to Inf.
        assert!(close(FisherF::new(1.0, 0.02).quantile(0.95), 6.441_850_443_845_666_5e127, 1e-11));
        assert!(close(FisherF::new(1.0, 0.01).quantile(0.95), 4.050_281_161_777_117_4e257, 1e-10));
        assert!(FisherF::new(1.0, 0.007_271_270_402_089_709).quantile(0.95).is_infinite());
    }

    #[test]
    fn discrete() {
        assert!(close(binom_pmf(3, 10, 0.5), 120.0 / 1024.0, 1e-12));
        assert!(close(binom_cdf(3, 10, 0.5), 176.0 / 1024.0, 1e-12));
        assert!(close(binom_sf_ge(8, 10, 0.5), 56.0 / 1024.0, 1e-12));
        assert!(close(poisson_cdf(2, 1.0), 2.5 * (-1.0f64).exp(), 1e-12));
    }
}
