//! Normality tests: Shapiro-Wilk, D'Agostino-Pearson omnibus K², Anderson-Darling and
//! Kolmogorov-Smirnov with the Dallal-Wilkinson-Lilliefors P value.

use crate::descriptive::{mean, sd, sorted};
use crate::dist::chi2_sf;
use crate::error::{StatsResult, invalid, not_enough};
use crate::special::{norm_cdf, norm_quantile, norm_sf};
use serde::{Deserialize, Serialize};

/// Result of one normality test.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct NormalityTest {
    /// Test statistic (W, K², A²*, KS distance).
    pub statistic: f64,
    /// P value.
    pub p: f64,
    /// True when the P value is only known to exceed `p` (KS test reports "> 0.10").
    pub p_is_lower_bound: bool,
}

impl NormalityTest {
    /// Whether the sample passes the test at level `alpha` (P > alpha). A P reported as a
    /// lower bound (P > 0.10) passes for any alpha up to that bound.
    pub fn passed(&self, alpha: f64) -> bool {
        if self.p_is_lower_bound { alpha <= self.p } else { self.p > alpha }
    }
}

/// The polynomial with coefficients `c` (constant first) at `x`, by Horner's rule.
fn poly(c: &[f64], x: f64) -> f64 {
    c.iter().rev().fold(0.0, |acc, &v| acc * x + v)
}

/// The sorted finite values minus their central one. Every test here is unchanged by such
/// a shift, and the subtraction is exact for values near that one: standardized values do
/// not then carry the error of a mean rounded to a double when the values share many leading
/// digits (1e9 + a few units).
fn sorted_shifted(data: &[f64]) -> Vec<f64> {
    let x = sorted(data);
    let c = x.get(x.len() / 2).copied().unwrap_or(0.0);
    x.iter().map(|v| v - c).collect()
}

/// Shapiro-Wilk W test (Royston 1995, algorithm AS R94), valid for 3 ≤ n ≤ 5000.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than 3 values, and `InvalidArgument` with more than 5000
/// values or when all the values are identical.
pub fn shapiro_wilk(data: &[f64]) -> StatsResult<NormalityTest> {
    // Coefficients of the AS R94 polynomial approximations (weights and distribution of W).
    const C1: [f64; 6] = [0.0, 0.221_157, -0.147_981, -2.071_190, 4.434_685, -2.706_056];
    const C2: [f64; 6] = [0.0, 0.042_981, -0.293_762, -1.752_461, 5.682_633, -3.582_633];
    const C3: [f64; 4] = [0.544, -0.399_78, 0.025_054, -6.714e-4];
    const C4: [f64; 4] = [1.3822, -0.778_57, 0.062_767, -0.002_032_2];
    const C5: [f64; 4] = [-1.5861, -0.310_82, -0.083_751, 0.003_891_5];
    const C6: [f64; 3] = [-0.4803, -0.082_676, 0.003_030_2];
    const G: [f64; 2] = [-2.273, 0.459];

    let x = sorted_shifted(data);
    let n = x.len();
    if n < 3 {
        return Err(not_enough("Shapiro-Wilk needs at least 3 values"));
    }
    if n > 5000 {
        return Err(invalid("Shapiro-Wilk is limited to 5000 values"));
    }
    let range = x[n - 1] - x[0];
    if range < 1e-300 {
        return Err(invalid("all values are identical"));
    }
    let nn2 = n / 2;
    let an = n as f64;
    let mut a = vec![0.0; nn2 + 1]; // 1-based
    if n == 3 {
        a[1] = std::f64::consts::FRAC_1_SQRT_2;
    } else {
        let an25 = an + 0.25;
        let mut m = vec![0.0; nn2 + 1];
        let mut summ2 = 0.0;
        for i in 1..=nn2 {
            m[i] = norm_quantile((i as f64 - 0.375) / an25);
            summ2 += m[i] * m[i];
        }
        summ2 *= 2.0;
        let ssumm2 = summ2.sqrt();
        let rsn = 1.0 / an.sqrt();
        let a1 = poly(&C1, rsn) - m[1] / ssumm2;
        let (i1, fac) = if n > 5 {
            let a2 = -m[2] / ssumm2 + poly(&C2, rsn);
            let fac = ((summ2 - 2.0 * m[1] * m[1] - 2.0 * m[2] * m[2])
                / (1.0 - 2.0 * a1 * a1 - 2.0 * a2 * a2))
                .sqrt();
            a[2] = a2;
            (3, fac)
        } else {
            (2, ((summ2 - 2.0 * m[1] * m[1]) / (1.0 - 2.0 * a1 * a1)).sqrt())
        };
        a[1] = a1;
        for i in i1..=nn2 {
            a[i] = -m[i] / fac;
        }
    }
    // W = (Σ a_i (x_(n+1-i) − x_(i)))² / SS
    let xm = mean(&x);
    let ss: f64 = x.iter().map(|v| (v - xm).powi(2)).sum();
    let num: f64 = (1..=nn2).map(|i| a[i] * (x[n - i] - x[i - 1])).sum();
    let w = (num * num / ss).min(1.0);

    let p = if n == 3 {
        // P = 6/π (asin √W − asin √¾), written with the gaps between the values: the arcsine
        // of √W loses half of its digits when W is close to 1.
        let (d1, d2) = (x[1] - x[0], x[2] - x[1]);
        let r = 3f64.sqrt() * d1.min(d2) / (2.0 * (d1 * d1 + d1 * d2 + d2 * d2).sqrt());
        6.0 / std::f64::consts::PI * r.asin()
    } else {
        let w1 = (1.0 - w).max(1e-300);
        let mut y = w1.ln();
        let xx = an.ln();
        let (m, s) = if n <= 11 {
            let gamma = poly(&G, an);
            if y >= gamma {
                return Ok(NormalityTest { statistic: w, p: 1e-99, p_is_lower_bound: false });
            }
            y = -(gamma - y).ln();
            (poly(&C3, an), poly(&C4, an).exp())
        } else {
            (poly(&C5, xx), poly(&C6, xx).exp())
        };
        norm_sf((y - m) / s)
    };
    Ok(NormalityTest { statistic: w, p: p.clamp(0.0, 1.0), p_is_lower_bound: false })
}

/// D'Agostino-Pearson omnibus K² test (requires n ≥ 8).
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than 8 values, and `InvalidArgument` when all the values are
/// identical.
pub fn dagostino_pearson(data: &[f64]) -> StatsResult<NormalityTest> {
    let x = sorted_shifted(data);
    let n = x.len();
    if n < 8 {
        return Err(not_enough("D'Agostino-Pearson needs at least 8 values"));
    }
    let nf = n as f64;
    let m = mean(&x);
    let m2 = x.iter().map(|v| (v - m).powi(2)).sum::<f64>() / nf;
    if m2 <= 0.0 {
        return Err(invalid("all values are identical"));
    }
    let m3 = x.iter().map(|v| (v - m).powi(3)).sum::<f64>() / nf;
    let m4 = x.iter().map(|v| (v - m).powi(4)).sum::<f64>() / nf;
    let g1 = m3 / m2.powf(1.5);
    let b2 = m4 / (m2 * m2);
    // Skewness test.
    let y = g1 * ((nf + 1.0) * (nf + 3.0) / (6.0 * (nf - 2.0))).sqrt();
    let beta2 = 3.0 * (nf * nf + 27.0 * nf - 70.0) * (nf + 1.0) * (nf + 3.0)
        / ((nf - 2.0) * (nf + 5.0) * (nf + 7.0) * (nf + 9.0));
    let w2 = -1.0 + (2.0 * (beta2 - 1.0)).sqrt();
    let delta = 1.0 / (0.5 * w2.ln()).sqrt();
    let alpha = (2.0 / (w2 - 1.0)).sqrt();
    let ya = y / alpha;
    let z1 = delta * (ya + (ya * ya + 1.0).sqrt()).ln();
    // Kurtosis test (Anscombe-Glynn).
    let e = 3.0 * (nf - 1.0) / (nf + 1.0);
    let var = 24.0 * nf * (nf - 2.0) * (nf - 3.0) / ((nf + 1.0).powi(2) * (nf + 3.0) * (nf + 5.0));
    let xk = (b2 - e) / var.sqrt();
    let sqrt_beta1 = 6.0 * (nf * nf - 5.0 * nf + 2.0) / ((nf + 7.0) * (nf + 9.0))
        * (6.0 * (nf + 3.0) * (nf + 5.0) / (nf * (nf - 2.0) * (nf - 3.0))).sqrt();
    let a = 6.0
        + 8.0 / sqrt_beta1 * (2.0 / sqrt_beta1 + (1.0 + 4.0 / (sqrt_beta1 * sqrt_beta1)).sqrt());
    let term = (1.0 - 2.0 / a) / (1.0 + xk * (2.0 / (a - 4.0)).sqrt());
    let z2 =
        ((1.0 - 2.0 / (9.0 * a)) - term.signum() * term.abs().cbrt()) / (2.0 / (9.0 * a)).sqrt();
    let k2 = z1 * z1 + z2 * z2;
    Ok(NormalityTest { statistic: k2, p: chi2_sf(k2, 2.0), p_is_lower_bound: false })
}

/// Anderson-Darling test with estimated mean and SD (D'Agostino & Stephens 1986).
/// The returned statistic is the adjusted A²*.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than 8 values, and `InvalidArgument` when all the values are
/// identical.
pub fn anderson_darling(data: &[f64]) -> StatsResult<NormalityTest> {
    let x = sorted_shifted(data);
    let n = x.len();
    if n < 8 {
        return Err(not_enough("Anderson-Darling needs at least 8 values"));
    }
    let m = mean(&x);
    let s = sd(&x);
    if s <= 0.0 {
        return Err(invalid("all values are identical"));
    }
    let nf = n as f64;
    let mut sum = 0.0;
    for i in 0..n {
        let zi = (x[i] - m) / s;
        let zj = (x[n - 1 - i] - m) / s;
        let lf = norm_cdf(zi).max(1e-300).ln();
        let ls = norm_sf(zj).max(1e-300).ln();
        sum += (2.0 * i as f64 + 1.0) * (lf + ls);
    }
    let a2 = -nf - sum / nf;
    let a = a2 * (1.0 + 0.75 / nf + 2.25 / (nf * nf));
    let p = if a >= 0.6 {
        (1.2937 - 5.709 * a + 0.0186 * a * a).exp()
    } else if a >= 0.34 {
        (0.9177 - 4.279 * a - 1.38 * a * a).exp()
    } else if a >= 0.2 {
        1.0 - (-8.318 + 42.796 * a - 59.938 * a * a).exp()
    } else {
        1.0 - (-13.436 + 101.14 * a - 223.73 * a * a).exp()
    };
    Ok(NormalityTest { statistic: a, p: p.clamp(0.0, 1.0), p_is_lower_bound: false })
}

/// Kolmogorov-Smirnov test against a normal distribution with estimated parameters,
/// P value from the Dallal-Wilkinson approximation of the Lilliefors distribution.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than 5 values, and `InvalidArgument` when all the values are
/// identical.
pub fn kolmogorov_smirnov(data: &[f64]) -> StatsResult<NormalityTest> {
    let x = sorted_shifted(data);
    let n = x.len();
    if n < 5 {
        return Err(not_enough("Kolmogorov-Smirnov needs at least 5 values"));
    }
    let m = mean(&x);
    let s = sd(&x);
    if s <= 0.0 {
        return Err(invalid("all values are identical"));
    }
    let nf = n as f64;
    let mut d = 0.0_f64;
    for (i, v) in x.iter().enumerate() {
        let f = norm_cdf((v - m) / s);
        d = d.max((i as f64 + 1.0) / nf - f).max(f - i as f64 / nf);
    }
    let (dd, nd) = if n > 100 { (d * (nf / 100.0).powf(0.49), 100.0) } else { (d, nf) };
    let p = (-7.012_56 * dd * dd * (nd + 2.780_19) + 2.995_87 * dd * (nd + 2.780_19).sqrt()
        - 0.122_119
        + 0.974_598 / nd.sqrt()
        + 1.679_97 / nd)
        .exp();
    if p > 0.1 {
        Ok(NormalityTest { statistic: d, p: 0.1, p_is_lower_bound: true })
    } else {
        Ok(NormalityTest { statistic: d, p, p_is_lower_bound: false })
    }
}

/// Relative likelihood comparison of normal vs lognormal models (log-likelihoods of the
/// two fitted distributions). Returns (probability normal, probability lognormal).
pub fn normal_vs_lognormal(data: &[f64]) -> Option<(f64, f64)> {
    let x: Vec<f64> = data.iter().copied().filter(|v| v.is_finite()).collect();
    if x.len() < 3 || x.iter().any(|&v| v <= 0.0) {
        return None;
    }
    let n = x.len() as f64;
    let ll_norm = |v: &[f64]| {
        let m = mean(v);
        let var = v.iter().map(|t| (t - m).powi(2)).sum::<f64>() / n;
        -0.5 * n * ((2.0 * std::f64::consts::PI * var).ln() + 1.0)
    };
    let ln_x: Vec<f64> = x.iter().map(|v| v.ln()).collect();
    // The variances do not change with a shift: values minus the first one, logarithms
    // relative to it (they keep their digits when the values share many leading digits).
    let shifted: Vec<f64> = x.iter().map(|v| v - x[0]).collect();
    let l1 = ll_norm(&shifted);
    let l2 = ll_norm(&crate::ln_relative(&x, x[0])) - ln_x.iter().sum::<f64>();
    let mx = l1.max(l2);
    let (e1, e2) = ((l1 - mx).exp(), (l2 - mx).exp());
    Some((e1 / (e1 + e2), e2 / (e1 + e2)))
}

/// Theoretical normal quantiles for a QQ plot (Blom plotting positions), paired with the
/// sorted data.
pub fn qq_points(data: &[f64]) -> Vec<(f64, f64)> {
    let x = sorted(data);
    let n = x.len() as f64;
    x.iter()
        .enumerate()
        .map(|(i, &v)| (norm_quantile((i as f64 + 1.0 - 0.375) / (n + 0.25)), v))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_values_give_the_same_tests() {
        type Test = fn(&[f64]) -> StatsResult<NormalityTest>;
        // Values near 1e9 and the same values minus 1e9 (exact subtraction): the tests do
        // not change with a shift, the mean rounded to a double must not leak into them.
        let d = [0.3, -1.2, 2.5, 0.8, -0.4, 1.9, -2.2, 0.1, 3.4, -0.9, 0.6, -1.7, 2.2, 0.0];
        let x: Vec<f64> = d.iter().map(|v| 1e9 + v).collect();
        let shifted: Vec<f64> = x.iter().map(|v| v - 1e9).collect();
        let rel = |a: f64, b: f64| (a - b).abs() / b.abs().max(1e-300);
        let tests: [Test; 4] =
            [shapiro_wilk, dagostino_pearson, anderson_darling, kolmogorov_smirnov];
        for t in tests {
            let (a, b) = (t(&x).unwrap(), t(&shifted).unwrap());
            assert!(rel(a.statistic, b.statistic) < 1e-12, "{} vs {}", a.statistic, b.statistic);
            assert!(rel(a.p, b.p) < 1e-12, "{} vs {}", a.p, b.p);
        }
    }

    #[test]
    fn shapiro_wilk_with_three_values() {
        // Exact P of the values as they are stored (60-digit arithmetic).
        let r = shapiro_wilk(&[999_999_999.8, 999_999_999.7, 999_999_999.6]).unwrap();
        assert!((r.p - 0.999_999_342_764_505_6).abs() < 1e-14, "{}", r.p);
        // Equidistant values (W = 1), then two equal values (W = 3/4, the lowest possible).
        assert!((shapiro_wilk(&[1.0, 2.0, 3.0]).unwrap().p - 1.0).abs() < 1e-15);
        assert_eq!(shapiro_wilk(&[1.0, 1.0, 2.0]).unwrap().p, 0.0);
        // R: shapiro.test(c(1, 2, 4)): W = 0.9642857, p-value = 0.6368868.
        let r = shapiro_wilk(&[1.0, 2.0, 4.0]).unwrap();
        assert!((r.statistic - 0.964_285_714_285_714_3).abs() < 1e-14, "{}", r.statistic);
        assert!((r.p - 0.636_886_8).abs() < 1e-7, "{}", r.p);
    }

    #[test]
    fn shapiro_uniform_sequence() {
        let x: Vec<f64> = (1..=10).map(f64::from).collect();
        let r = shapiro_wilk(&x).unwrap();
        assert!((r.statistic - 0.9702).abs() < 1e-3, "{}", r.statistic);
        assert!((r.p - 0.8924).abs() < 5e-3, "{}", r.p);
    }

    #[test]
    fn skewed_data_fails() {
        let x: Vec<f64> = (1..=30).map(|i| (i as f64 * 0.25).exp()).collect();
        assert!(shapiro_wilk(&x).unwrap().p < 0.001);
        assert!(dagostino_pearson(&x).unwrap().p < 0.01);
        assert!(anderson_darling(&x).unwrap().p < 0.01);
        assert!(kolmogorov_smirnov(&x).unwrap().p < 0.05);
    }

    #[test]
    fn normal_scores_pass() {
        let x: Vec<f64> = (1..=40).map(|i| norm_quantile((i as f64 - 0.5) / 40.0)).collect();
        assert!(shapiro_wilk(&x).unwrap().p > 0.5);
        assert!(dagostino_pearson(&x).unwrap().p > 0.5);
        assert!(anderson_darling(&x).unwrap().p > 0.5);
        assert!(kolmogorov_smirnov(&x).unwrap().p_is_lower_bound);
    }
}
