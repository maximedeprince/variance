//! Descriptive statistics.

use crate::Interval;
use crate::dist::{Continuous, StudentT, binom_cdf};
use crate::error::{StatsResult, not_enough};

/// Arithmetic mean (NaN for an empty slice), rounded to the double nearest the exact mean.
///
/// The sum is accumulated with a compensation term (Neumaier), which keeps it to about 2⁻¹⁰⁶
/// in relative value; the quotient by n is then corrected by the exact remainder of the
/// division (a fused multiply-add) and the compensation. The mean of identical values is that
/// value (a single pass gave 0.10000000000000002 for three values 0.1, so that constant groups
/// had a tiny nonzero variance), and groups with the same exact mean get the same double
/// (a correction pass done in double precision added its own rounding: 0.6363636363636361 and
/// 0.6363636363636362 for two sums of 14 over 22 values, which decided the order of tied
/// means for Newman-Keuls).
pub fn mean(x: &[f64]) -> f64 {
    if x.is_empty() {
        return f64::NAN;
    }
    let n = x.len() as f64;
    let (mut s, mut c) = (0.0f64, 0.0f64);
    for &v in x {
        let t = s + v;
        c += if s.abs() >= v.abs() { (s - t) + v } else { (v - t) + s };
        s = t;
    }
    let m = s / n;
    if !m.is_finite() || !c.is_finite() {
        return m;
    }
    m + ((-m).mul_add(n, s) + c) / n
}

/// Sample variance (n − 1 denominator).
pub fn variance(x: &[f64]) -> f64 {
    let n = x.len();
    if n < 2 {
        return f64::NAN;
    }
    let m = mean(x);
    // Corrected two-pass formula (Chan, Golub and LeVeque): the second term removes the error
    // n·δ² of the mean rounded to a double, which matters when the values share many leading
    // digits.
    let (s1, s2) = x.iter().fold((0.0, 0.0), |(s1, s2), v| {
        let d = v - m;
        (s1 + d, s2 + d * d)
    });
    let ss = s2 - s1 * s1 / n as f64;
    (if ss < 0.0 { 0.0 } else { ss }) / (n - 1) as f64
}

/// Sample standard deviation.
pub fn sd(x: &[f64]) -> f64 {
    variance(x).sqrt()
}

/// Standard error of the mean.
pub fn sem(x: &[f64]) -> f64 {
    sd(x) / (x.len() as f64).sqrt()
}

/// Sorted copy of the finite values.
pub fn sorted(x: &[f64]) -> Vec<f64> {
    let mut v: Vec<f64> = x.iter().copied().filter(|v| v.is_finite()).collect();
    v.sort_by(f64::total_cmp);
    v
}

/// Percentile using the (n + 1)·p method (NIST / "type 6"), the convention used by most
/// biostatistics software. `p` is a fraction in [0, 1]; `sorted` must be sorted.
pub fn percentile(sorted: &[f64], p: f64) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return f64::NAN;
    }
    if n == 1 {
        return sorted[0];
    }
    let h = (n as f64 + 1.0) * p;
    if h <= 1.0 {
        return sorted[0];
    }
    if h >= n as f64 {
        return sorted[n - 1];
    }
    let lo = h.floor();
    let frac = h - lo;
    let i = lo as usize - 1;
    sorted[i] + frac * (sorted[i + 1] - sorted[i])
}

/// Median of unsorted data.
pub fn median(x: &[f64]) -> f64 {
    let s = sorted(x);
    let n = s.len();
    if n == 0 {
        return f64::NAN;
    }
    if n % 2 == 1 { s[n / 2] } else { 0.5 * (s[n / 2 - 1] + s[n / 2]) }
}

/// Confidence interval of the mean (t based).
pub fn ci_mean(x: &[f64], confidence: f64) -> Option<Interval> {
    let n = x.len();
    if n < 2 {
        return None;
    }
    let t = StudentT::new((n - 1) as f64).quantile(0.5 + confidence / 2.0);
    Some(Interval::symmetric(mean(x), t * sem(x)))
}

/// Nonparametric confidence interval of the median from order statistics.
/// Returns the interval and its actual confidence level (≥ requested when possible).
pub fn ci_median(sorted: &[f64], confidence: f64) -> Option<(Interval, f64)> {
    let n = sorted.len();
    if n < 2 {
        return None;
    }
    let alpha = 1.0 - confidence;
    // Largest l such that P(B ≤ l − 1) ≤ α/2, B ~ Bin(n, 1/2).
    let mut l = 0usize;
    for cand in 1..=n / 2 {
        if binom_cdf(cand as i64 - 1, n as u64, 0.5) <= alpha / 2.0 {
            l = cand;
        } else {
            break;
        }
    }
    if l == 0 {
        let actual = 1.0 - 2.0 * 0.5f64.powi(n as i32);
        return Some((Interval::new(sorted[0], sorted[n - 1]), actual));
    }
    let actual = 1.0 - 2.0 * binom_cdf(l as i64 - 1, n as u64, 0.5);
    Some((Interval::new(sorted[l - 1], sorted[n - l]), actual))
}

/// Complete descriptive summary of a sample.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Descriptive {
    /// Number of values.
    pub n: usize,
    /// Minimum.
    pub min: f64,
    /// 25th percentile.
    pub q1: f64,
    /// Median.
    pub median: f64,
    /// 75th percentile.
    pub q3: f64,
    /// Maximum.
    pub max: f64,
    /// Range (max − min).
    pub range: f64,
    /// 10th percentile.
    pub p10: f64,
    /// 90th percentile.
    pub p90: f64,
    /// Mean.
    pub mean: f64,
    /// Standard deviation.
    pub sd: f64,
    /// Standard error of the mean.
    pub sem: f64,
    /// Variance.
    pub variance: f64,
    /// Coefficient of variation (fraction).
    pub cv: f64,
    /// Sum.
    pub sum: f64,
    /// Skewness (adjusted Fisher-Pearson G1).
    pub skewness: f64,
    /// Excess kurtosis (G2).
    pub kurtosis: f64,
    /// Geometric mean (NaN if any value ≤ 0).
    pub geo_mean: f64,
    /// Geometric SD factor.
    pub geo_sd_factor: f64,
    /// Harmonic mean (NaN if any value ≤ 0).
    pub harmonic_mean: f64,
    /// Quadratic mean (root mean square).
    pub quadratic_mean: f64,
    /// CI of the mean.
    pub ci_mean: Option<Interval>,
    /// CI of the median.
    pub ci_median: Option<Interval>,
    /// Actual confidence level of the median CI.
    pub ci_median_level: f64,
    /// CI of the geometric mean.
    pub ci_geo_mean: Option<Interval>,
    /// CI of the harmonic mean.
    pub ci_harmonic_mean: Option<Interval>,
    /// CI of the quadratic mean.
    pub ci_quadratic_mean: Option<Interval>,
    /// Median absolute deviation from the median (MAD, unscaled: not multiplied by 1.4826).
    pub mad: f64,
}

/// Computes all descriptive statistics of the finite values of `data`.
///
/// # Errors
///
/// Returns `NotEnoughData` when `data` holds no finite value.
pub fn describe(data: &[f64], confidence: f64) -> StatsResult<Descriptive> {
    let s = sorted(data);
    let n = s.len();
    if n == 0 {
        return Err(not_enough("no values"));
    }
    let nf = n as f64;
    let m = mean(&s);
    // Moments of the values minus a central value (exact for values near it): deviations
    // from the mean rounded to a double would carry its error when the values share many
    // leading digits (1e9 + a few units).
    let center = s[n / 2];
    let sc: Vec<f64> = s.iter().map(|v| v - center).collect();
    let mc = mean(&sc);
    let var = variance(&sc);
    let sdv = var.sqrt();
    let mut d = Descriptive {
        n,
        min: s[0],
        max: s[n - 1],
        range: s[n - 1] - s[0],
        q1: percentile(&s, 0.25),
        median: median(&s),
        q3: percentile(&s, 0.75),
        p10: percentile(&s, 0.10),
        p90: percentile(&s, 0.90),
        mean: m,
        sd: sdv,
        sem: sdv / nf.sqrt(),
        variance: var,
        cv: sdv / m,
        sum: s.iter().sum(),
        ..Default::default()
    };
    if n >= 3 && sdv > 0.0 {
        let m3: f64 = sc.iter().map(|v| ((v - mc) / sdv).powi(3)).sum();
        d.skewness = nf / ((nf - 1.0) * (nf - 2.0)) * m3;
    } else {
        d.skewness = f64::NAN;
    }
    if n >= 4 && sdv > 0.0 {
        let m4: f64 = sc.iter().map(|v| ((v - mc) / sdv).powi(4)).sum();
        d.kurtosis = nf * (nf + 1.0) / ((nf - 1.0) * (nf - 2.0) * (nf - 3.0)) * m4
            - 3.0 * (nf - 1.0).powi(2) / ((nf - 2.0) * (nf - 3.0));
    } else {
        d.kurtosis = f64::NAN;
    }
    let all_positive = s[0] > 0.0;
    if all_positive {
        let logs: Vec<f64> = s.iter().map(|v| v.ln()).collect();
        d.geo_mean = mean(&logs).exp();
        d.geo_sd_factor = sd(&logs).exp();
        d.ci_geo_mean =
            ci_mean(&logs, confidence).map(|ci| Interval::new(ci.lower.exp(), ci.upper.exp()));
        let recips: Vec<f64> = s.iter().map(|v| 1.0 / v).collect();
        d.harmonic_mean = 1.0 / mean(&recips);
        d.ci_harmonic_mean = ci_mean(&recips, confidence)
            .and_then(|ci| (ci.lower > 0.0).then(|| Interval::new(1.0 / ci.upper, 1.0 / ci.lower)));
    } else {
        d.geo_mean = f64::NAN;
        d.geo_sd_factor = f64::NAN;
        d.harmonic_mean = f64::NAN;
    }
    let squares: Vec<f64> = s.iter().map(|v| v * v).collect();
    d.quadratic_mean = mean(&squares).sqrt();
    d.ci_quadratic_mean = ci_mean(&squares, confidence)
        .map(|ci| Interval::new(ci.lower.max(0.0).sqrt(), ci.upper.sqrt()));
    d.ci_mean = ci_mean(&s, confidence);
    if let Some((ci, level)) = ci_median(&s, confidence) {
        d.ci_median = Some(ci);
        d.ci_median_level = level;
    }
    let med = d.median;
    let dev: Vec<f64> = s.iter().map(|v| (v - med).abs()).collect();
    d.mad = median(&dev);
    Ok(d)
}

/// Summary computed from (mean, SD, N) entered directly by the user.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SummaryData {
    /// Mean.
    pub mean: f64,
    /// Standard deviation.
    pub sd: f64,
    /// Sample size.
    pub n: f64,
}

impl SummaryData {
    /// Builds the summary of raw values.
    pub fn from_values(x: &[f64]) -> Self {
        Self { mean: mean(x), sd: sd(x), n: x.len() as f64 }
    }

    /// Standard error of the mean.
    pub fn sem(&self) -> f64 {
        self.sd / self.n.sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_is_the_nearest_double() {
        // Two groups whose sums are both 14 over 22 values: the same mean, 14/22 rounded (the
        // correction pass gave 0.6363636363636362 and 0.6363636363636361).
        let a = [
            0.0, -2.0, -3.0, 0.0, 3.0, 7.0, 7.0, -1.0, 2.0, -2.0, 4.0, 4.0, -6.0, -3.0, 3.0, -2.0,
            2.0, 0.0, 0.0, 1.0, 3.0, -3.0,
        ];
        let b = [
            1.0, -3.0, -4.0, 1.0, 1.0, 7.0, 6.0, 0.0, 2.0, -1.0, 5.0, 5.0, -6.0, 0.0, 3.0, 0.0,
            0.0, 2.0, 0.0, -2.0, 1.0, -4.0,
        ];
        assert_eq!(mean(&a), 14.0 / 22.0);
        assert_eq!(mean(&b), 14.0 / 22.0);
        assert_eq!(mean(&[0.1, 0.1, 0.1]), 0.1);
        assert_eq!(mean(&[1e9 + 1.0, 1e9 + 2.0, 1e9 + 2.0]), (3e9 + 5.0) / 3.0);
    }

    #[test]
    fn mean_of_identical_values_is_exact() {
        assert_eq!(mean(&[0.1, 0.1, 0.1]), 0.1);
        assert_eq!(variance(&[0.1, 0.1, 0.1]), 0.0);
        let x = [1e9 + 0.1; 7];
        assert_eq!(mean(&x), 1e9 + 0.1);
        assert_eq!(sd(&[0.7f64.log10(); 5]), 0.0);
    }

    #[test]
    fn basic_summary() {
        let d = describe(&[2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0], 0.95).unwrap();
        assert_eq!(d.n, 8);
        assert!((d.mean - 5.0).abs() < 1e-12);
        assert!((d.sd - 2.138_089_935_299_395).abs() < 1e-12);
        assert!((d.median - 4.5).abs() < 1e-12);
        assert!((d.q1 - 4.0).abs() < 1e-12);
        assert!((d.q3 - 6.5).abs() < 1e-12);
        assert!(d.geo_mean > 0.0 && d.geo_mean < d.mean);
        assert!(d.harmonic_mean < d.geo_mean);
    }

    #[test]
    fn offset_values_keep_their_moments() {
        // Values near 1e12 differing by tenths: the results equal those of the values minus
        // 1e12 (exact subtraction), the mean rounded to a double does not leak into them.
        let base = [0.4, 0.3, 0.5, 0.3, 0.4, 0.5, 0.4, 0.3, 0.9, 0.6];
        let x: Vec<f64> = base.iter().map(|v| 1e12 + v).collect();
        let shifted: Vec<f64> = x.iter().map(|v| v - 1e12).collect();
        let rel = |a: f64, b: f64| (a - b).abs() / b.abs();
        assert!(rel(variance(&x), variance(&shifted)) < 1e-12);
        let (d, e) = (describe(&x, 0.95).unwrap(), describe(&shifted, 0.95).unwrap());
        assert!(rel(d.sd, e.sd) < 1e-12, "{} vs {}", d.sd, e.sd);
        assert!(rel(d.skewness, e.skewness) < 1e-12, "{} vs {}", d.skewness, e.skewness);
        assert!(rel(d.kurtosis, e.kurtosis) < 1e-12, "{} vs {}", d.kurtosis, e.kurtosis);
    }

    #[test]
    fn median_ci_level() {
        let s: Vec<f64> = (1..=20).map(f64::from).collect();
        let (ci, level) = ci_median(&s, 0.95).unwrap();
        assert!(level >= 0.95);
        assert_eq!(ci.lower, 6.0);
        assert_eq!(ci.upper, 15.0);
    }
}
