//! Power and sample size calculations:
//!
//! * two-tailed unpaired and paired t tests (exact noncentral t distribution);
//! * comparison of two proportions (Fleiss normal approximation);
//! * balanced one-way ANOVA (exact noncentral F distribution);
//! * Pearson correlation r (arctanh transformation with bias correction, matching `pwr::pwr.r.test`);
//! * log-rank survival comparison (Schoenfeld's hazard-ratio formula).

use crate::dist::{Continuous, FisherF, Normal, StudentT};
use crate::special::{ln_gamma, norm_cdf, reg_inc_beta_xy};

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

/// Smallest integer `n >= min_n` for which `predicate(n)` holds; `None` beyond `max_n`.
fn find_min_n(min_n: u64, max_n: u64, predicate: impl Fn(u64) -> bool) -> Option<u64> {
    if predicate(min_n) {
        return Some(min_n);
    }
    let mut hi = min_n.saturating_mul(2).max(min_n + 1);
    while !predicate(hi) {
        if hi >= max_n {
            return None;
        }
        hi = hi.saturating_mul(2).min(max_n);
    }
    let mut lo = (hi / 2).max(min_n);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if predicate(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Some(hi)
}

/// Distribution function of the noncentral F distribution with `(df1, df2)` degrees of freedom
/// and noncentrality `ncp >= 0`: `P(F ≤ x)`. Computed from the Poisson mixture of central
/// beta integrals, summed outward from the Poisson mode `floor(ncp / 2)`.
pub fn noncentral_f_cdf(x: f64, df1: f64, df2: f64, ncp: f64) -> f64 {
    if !x.is_finite() || !df1.is_finite() || !df2.is_finite() || !ncp.is_finite() {
        return f64::NAN;
    }
    if df1 <= 0.0 || df2 <= 0.0 || ncp < 0.0 {
        return f64::NAN;
    }
    if x <= 0.0 {
        return 0.0;
    }
    if ncp == 0.0 {
        return FisherF::new(df1, df2).cdf(x);
    }
    let denom = df1 * x + df2;
    let y = (df1 * x) / denom;
    let om_y = df2 / denom;
    let lam = 0.5 * ncp;
    let half_d1 = 0.5 * df1;
    let half_d2 = 0.5 * df2;
    let j0 = lam.floor() as u64;
    let ln_w0 = -lam + (j0 as f64) * lam.ln() - ln_gamma(j0 as f64 + 1.0);
    let w0 = ln_w0.exp();
    let term0 = w0 * reg_inc_beta_xy(half_d1 + j0 as f64, half_d2, y, om_y);
    let mut sum = term0;
    // Sum upward from j0 + 1: both Poisson weights and incomplete beta values decrease.
    let mut w = w0;
    let mut j = j0;
    loop {
        j += 1;
        w *= lam / j as f64;
        if w == 0.0 {
            break;
        }
        let term = w * reg_inc_beta_xy(half_d1 + j as f64, half_d2, y, om_y);
        sum += term;
        if term <= 1e-16 * sum {
            break;
        }
    }
    // Sum downward from j0 - 1: incomplete beta increases as j decreases, so keep stepping
    // past the peak of `w_j * I_y(...)` before applying the relative tail stopping rule.
    if j0 > 0 {
        let mut w = w0;
        let mut prev = term0;
        for k in (0..j0).rev() {
            w *= (k + 1) as f64 / lam;
            if w == 0.0 {
                break;
            }
            let term = w * reg_inc_beta_xy(half_d1 + k as f64, half_d2, y, om_y);
            sum += term;
            if term <= prev && term <= 1e-16 * sum {
                break;
            }
            prev = term;
        }
    }
    sum.clamp(0.0, 1.0)
}

/// Power of a balanced one-way ANOVA with `groups >= 2` groups of `n` values each, Cohen's
/// effect size `f = σ_means / σ_within`, and significance level `alpha`.
///
/// Matches `pwr::pwr.anova.test(k = groups, n = n, f = f, sig.level = alpha)` and base R's
/// `power.anova.test` with `between.var / within.var = groups / (groups - 1) * f²`.
pub fn anova_power(groups: usize, effect_f: f64, n: f64, alpha: f64) -> f64 {
    if groups < 2
        || !effect_f.is_finite()
        || effect_f < 0.0
        || !n.is_finite()
        || n <= 1.0
        || !alpha.is_finite()
        || alpha <= 0.0
        || alpha >= 1.0
    {
        return f64::NAN;
    }
    let k = groups as f64;
    let df1 = k - 1.0;
    let df2 = k * (n - 1.0);
    let crit = FisherF::new(df1, df2).quantile(1.0 - alpha);
    let ncp = k * n * effect_f * effect_f;
    (1.0 - noncentral_f_cdf(crit, df1, df2, ncp)).clamp(0.0, 1.0)
}

/// Smallest sample size per group giving at least `power` to a balanced one-way ANOVA;
/// `None` beyond ten million.
pub fn anova_sample_size(groups: usize, effect_f: f64, alpha: f64, power: f64) -> Option<u64> {
    if groups < 2
        || !effect_f.is_finite()
        || effect_f <= 0.0
        || !alpha.is_finite()
        || alpha <= 0.0
        || alpha >= 1.0
        || !power.is_finite()
        || power <= 0.0
        || power >= 1.0
    {
        return None;
    }
    find_min_n(2, 10_000_000, |n| anova_power(groups, effect_f, n as f64, alpha) >= power)
}

/// Power of a two-tailed Pearson correlation test (`H0: ρ = 0`) with true correlation `r`
/// (`|r| < 1`), sample size `n >= 4`, and significance level `alpha`.
///
/// Uses Fisher's arctanh transformation with the second-order bias adjustment
/// `atanh(|r|) + |r| / (2(n - 1))`, matching `pwr::pwr.r.test`.
pub fn correlation_power(r: f64, n: f64, alpha: f64) -> f64 {
    if !r.is_finite()
        || r.abs() >= 1.0
        || !n.is_finite()
        || n < 4.0
        || !alpha.is_finite()
        || alpha <= 0.0
        || alpha >= 1.0
    {
        return f64::NAN;
    }
    let ra = r.abs();
    let ttt = StudentT::new(n - 2.0).quantile(1.0 - alpha / 2.0);
    let rc = (ttt * ttt / (ttt * ttt + n - 2.0)).sqrt();
    let zr = ra.atanh() + ra / (2.0 * (n - 1.0));
    let zrc = rc.atanh();
    let s = (n - 3.0).sqrt();
    (norm_cdf((zr - zrc) * s) + norm_cdf((-zr - zrc) * s)).clamp(0.0, 1.0)
}

/// Smallest sample size `n >= 4` giving at least `power` to a two-tailed Pearson correlation
/// test; `None` beyond ten million.
pub fn correlation_sample_size(r: f64, alpha: f64, power: f64) -> Option<u64> {
    if !r.is_finite()
        || r == 0.0
        || r.abs() >= 1.0
        || !alpha.is_finite()
        || alpha <= 0.0
        || alpha >= 1.0
        || !power.is_finite()
        || power <= 0.0
        || power >= 1.0
    {
        return None;
    }
    find_min_n(4, 10_000_000, |n| correlation_power(r, n as f64, alpha) >= power)
}

/// Power of a two-tailed log-rank test comparing two survival curves with hazard ratio `hr`,
/// `events` total observed events, allocation proportion `allocation` in group 1 (`0.5` for
/// equal 1:1 groups), and significance level `alpha` (Schoenfeld, 1983).
pub fn survival_power(hr: f64, events: f64, allocation: f64, alpha: f64) -> f64 {
    if !hr.is_finite()
        || hr <= 0.0
        || !events.is_finite()
        || events <= 0.0
        || !allocation.is_finite()
        || allocation <= 0.0
        || allocation >= 1.0
        || !alpha.is_finite()
        || alpha <= 0.0
        || alpha >= 1.0
    {
        return f64::NAN;
    }
    let z = Normal::STANDARD.quantile(1.0 - alpha / 2.0);
    let mu = (events * allocation * (1.0 - allocation)).sqrt() * hr.ln().abs();
    (norm_cdf(mu - z) + norm_cdf(-mu - z)).clamp(0.0, 1.0)
}

/// Smallest total number of events giving at least `power` to a two-tailed log-rank test
/// (Schoenfeld, 1983); `None` if `hr == 1` or beyond ten million events.
pub fn survival_events_needed(hr: f64, allocation: f64, alpha: f64, power: f64) -> Option<u64> {
    if !hr.is_finite()
        || hr <= 0.0
        || (hr - 1.0).abs() < 1e-12
        || !allocation.is_finite()
        || allocation <= 0.0
        || allocation >= 1.0
        || !alpha.is_finite()
        || alpha <= 0.0
        || alpha >= 1.0
        || !power.is_finite()
        || power <= 0.0
        || power >= 1.0
    {
        return None;
    }
    find_min_n(1, 10_000_000, |d| survival_power(hr, d as f64, allocation, alpha) >= power)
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
    fn noncentral_f_matches_reference() {
        // SciPy: ncf.cdf(3.0, 3, 40, 12.5) = 0.206296930541338 (R pf truncates at ~4e-10).
        let v = noncentral_f_cdf(3.0, 3.0, 40.0, 12.5);
        assert!((v - 0.206296930541338).abs() < 1e-13, "got {v:.15}");
        // SciPy: ncf.cdf(1.5, 5, 100, 80.0) = 5.183040547633610e-11 (peak below Poisson mode).
        let v = noncentral_f_cdf(1.5, 5.0, 100.0, 80.0);
        assert!((v - 5.183040547633610e-11).abs() < 1e-22, "got {v:.15e}");
        // Central F (ncp = 0): pf(2.0, 2, 10) = 0.814065567918129.
        let v = noncentral_f_cdf(2.0, 2.0, 10.0, 0.0);
        assert!((v - 0.814065567918129).abs() < 1e-12, "got {v:.15}");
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

    #[test]
    fn anova_correlation_and_survival_power_match_r() {
        // R: pwr::pwr.anova.test(k = 4, n = 20, f = 0.25, sig.level = 0.05) → 0.4203901
        let p = anova_power(4, 0.25, 20.0, 0.05);
        assert!((p - 0.4203901).abs() < 1e-6, "{p}");
        // R: pwr::pwr.anova.test(k = 4, f = 0.25, sig.level = 0.05, power = 0.80) → n = 44.60 → 45
        assert_eq!(anova_sample_size(4, 0.25, 0.05, 0.80), Some(45));
        // With k = 2 groups, ANOVA f = d / 2 matches unpaired t test exactly.
        let pa = anova_power(2, 0.5, 20.0, 0.05);
        let pt = t_test_power(PowerDesign::Unpaired, 1.0, 1.0, 20.0, 0.05);
        assert!((pa - pt).abs() < 1e-5, "anova={pa} t={pt}");

        // R: pwr::pwr.r.test(n = 50, r = 0.3, sig.level = 0.05) → 0.5715558
        let pr = correlation_power(0.3, 50.0, 0.05);
        assert!((pr - 0.5715558).abs() < 1e-6, "{pr}");
        // R: pwr::pwr.r.test(r = 0.3, sig.level = 0.05, power = 0.80) → n = 84.07 → 85
        assert_eq!(correlation_sample_size(0.3, 0.05, 0.80), Some(85));
        // Negative r gives identical two-tailed power.
        assert!((correlation_power(-0.3, 50.0, 0.05) - pr).abs() < 1e-12);

        // Schoenfeld (1983): HR = 0.7, 1:1 allocation, alpha = 0.05, 80% power → 247 events.
        assert_eq!(survival_events_needed(0.7, 0.5, 0.05, 0.80), Some(247));
        let ps = survival_power(0.7, 247.0, 0.5, 0.05);
        assert!((0.80..0.805).contains(&ps), "{ps}");
        // Reciprocal HR gives identical two-tailed power.
        assert!((survival_power(1.0 / 0.7, 247.0, 0.5, 0.05) - ps).abs() < 1e-12);
    }
}
