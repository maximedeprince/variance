//! Multivariate distributions used by multiple-comparison procedures:
//!
//! * the **studentized range** distribution (Tukey, Newman-Keuls, Games-Howell);
//! * the **equicorrelated multivariate t** with product correlation structure
//!   (Dunnett's many-to-one comparisons, with unequal sample sizes);
//! * the **studentized maximum modulus** (Dunnett's T3), a special case of the latter.
//!
//! All of them are computed by numerical integration: an inner integral over a standard
//! normal variable and, for finite degrees of freedom, an outer integral over the scaled
//! chi variable `S = sqrt(χ²_ν / ν)`.

use crate::dist::{ChiSquared, Continuous};
use crate::quad::GaussLegendre;
use crate::roots::bisect;
use crate::special::{ln_gamma, norm_cdf, norm_pdf, norm_sf};

/// Integration range of the normal variable, in standard deviations.
const Z_LIMIT: f64 = 8.5;
/// Number of Gauss-Legendre panels over the normal variable.
const Z_PANELS: usize = 6;
/// Number of Gauss-Legendre panels over the scale (chi) variable.
const S_PANELS: usize = 8;

/// Density of `S = sqrt(χ²_ν / ν)`.
fn scaled_chi_pdf(s: f64, df: f64) -> f64 {
    if s <= 0.0 {
        return 0.0;
    }
    let h = df / 2.0;
    (2f64.ln() + h * h.ln() - ln_gamma(h) + (df - 1.0) * s.ln() - df * s * s / 2.0).exp()
}

/// Whether `df` can parameterize a distribution: positive or infinite (NaN and df ≤ 0, e.g.
/// a model without residual degrees of freedom, give NaN results at once instead of a slow
/// and meaningless numerical search).
fn valid_df(df: f64) -> bool {
    df > 0.0
}

/// E[g(S)] for the scaled chi variable with `df` degrees of freedom (`g(1)` when df is
/// infinite or very large).
fn expect_over_s<G: FnMut(f64) -> f64>(mut g: G, df: f64) -> f64 {
    if !valid_df(df) {
        return f64::NAN;
    }
    if !df.is_finite() || df > 50_000.0 {
        return g(1.0);
    }
    let chi = ChiSquared::new(df);
    let lo = (chi.quantile(1e-13) / df).sqrt();
    let hi = (chi.quantile(1.0 - 1e-13) / df).sqrt();
    if df >= 5.0 {
        return GaussLegendre::n32().integrate_panels(
            |s| scaled_chi_pdf(s, df) * g(s),
            lo,
            hi,
            S_PANELS,
        );
    }
    // With few degrees of freedom the density of S spreads over several orders of magnitude
    // towards 0, where g(c·s) also changes fastest for large c: panels equal in s resolved
    // that region to about 1e-8 only; panels equal in u = ln s do it to about 1e-10.
    GaussLegendre::n32().integrate_panels(
        |u| {
            let s = u.exp();
            scaled_chi_pdf(s, df) * g(s) * s
        },
        lo.ln(),
        hi.ln(),
        2 * S_PANELS,
    )
}

/// CDF of the range of `k` independent standard normal variables: P(R ≤ w).
fn normal_range_cdf(w: f64, k: usize) -> f64 {
    if w <= 0.0 {
        return 0.0;
    }
    let km1 = (k - 1) as i32;
    let rule = GaussLegendre::n32();
    let val = rule.integrate_panels(
        |z| {
            let d = norm_cdf(z + w) - norm_cdf(z);
            norm_pdf(z) * d.max(0.0).powi(km1)
        },
        -Z_LIMIT,
        Z_LIMIT,
        Z_PANELS,
    );
    (k as f64 * val).clamp(0.0, 1.0)
}

/// Upper tail P(R > w) of the range of `k` independent standard normal variables, without
/// the cancellation of 1 − P(R ≤ w): k ∫ φ(z) (a^(k−1) − b^(k−1)) dz with a = 1 − Φ(z),
/// b = Φ(z + w) − Φ(z) and a − b = 1 − Φ(z + w). For large w the integrand is centered near
/// z = −w/2, which the interval of integration follows.
fn normal_range_sf(w: f64, k: usize) -> f64 {
    if w <= 0.0 {
        return 1.0;
    }
    if w.is_infinite() {
        return 0.0;
    }
    let lo = (-Z_LIMIT).min(-0.5 * w - 6.0);
    let panels = Z_PANELS + ((-Z_LIMIT - lo) / (2.0 * Z_LIMIT / Z_PANELS as f64)).ceil() as usize;
    let rule = GaussLegendre::n32();
    let val = rule.integrate_panels(
        |z| {
            let a = norm_sf(z);
            let u = norm_sf(z + w);
            let b = (a - u).max(0.0);
            let mut s = 0.0;
            let mut ap = 1.0;
            for i in 0..k - 1 {
                s += ap * b.powi((k - 2 - i) as i32);
                ap *= a;
            }
            norm_pdf(z) * u * s
        },
        lo,
        Z_LIMIT,
        panels,
    );
    (k as f64 * val).clamp(0.0, 1.0)
}

/// CDF of the studentized range distribution P(Q ≤ q) for `k` means and `df` degrees of
/// freedom (`f64::INFINITY` allowed).
pub fn ptukey(q: f64, k: usize, df: f64) -> f64 {
    if q.is_nan() || !valid_df(df) {
        return f64::NAN;
    }
    if q <= 0.0 || k < 2 {
        return 0.0;
    }
    // An infinite statistic (a difference with a zero standard error) is beyond every
    // quantile; the integrand would turn into NaN, then 0 (its P value read 1 instead of 0).
    if q.is_infinite() {
        return 1.0;
    }
    expect_over_s(|s| normal_range_cdf(q * s, k), df).clamp(0.0, 1.0)
}

/// Upper-tail probability of the studentized range (the P value of an observed q), computed
/// directly so that small P values keep their relative precision (1 − P(Q ≤ q) lost it
/// below about 1e-10).
pub fn ptukey_sf(q: f64, k: usize, df: f64) -> f64 {
    if q.is_nan() || !valid_df(df) {
        return f64::NAN;
    }
    if q <= 0.0 || k < 2 {
        return 1.0;
    }
    if q.is_infinite() {
        return 0.0;
    }
    expect_over_s(|s| normal_range_sf(q * s, k), df).clamp(0.0, 1.0)
}

/// Quantile of the studentized range distribution.
pub fn qtukey(p: f64, k: usize, df: f64) -> f64 {
    if !valid_df(df) || !(0.0..1.0).contains(&p) {
        return f64::NAN;
    }
    let mut hi = 10.0;
    while ptukey(hi, k, df) < p && hi < 1e4 {
        hi *= 2.0;
    }
    // Brent's method needs a dozen evaluations of the (costly) distribution function where
    // bisection needs forty; bisection remains the fallback.
    let f = |q: f64| ptukey(q, k, df) - p;
    crate::roots::brent(f, 0.0, hi, 1e-10, 100).unwrap_or_else(|| bisect(f, 0.0, hi, 1e-9))
}

/// `P(max_i |T_i| ≤ c)` (two-sided) or `P(max_i T_i ≤ c)` (one-sided) where the `T_i` are
/// multivariate t with correlations `ρ_ij = λ_i λ_j` and `df` degrees of freedom.
pub fn product_corr_max_cdf(c: f64, lambdas: &[f64], df: f64, two_sided: bool) -> f64 {
    if c.is_nan() || !valid_df(df) {
        return f64::NAN;
    }
    if c == f64::INFINITY {
        return 1.0;
    }
    if c <= 0.0 && two_sided {
        return 0.0;
    }
    let factors: Vec<(f64, f64)> = lambdas
        .iter()
        .map(|&l| {
            let l = l.clamp(0.0, 0.999_999_999);
            (l, (1.0 - l * l).sqrt())
        })
        .collect();
    let rule = GaussLegendre::n32();
    let inner = |cs: f64| -> f64 {
        rule.integrate_panels(
            |z| {
                let mut prod = norm_pdf(z);
                for &(l, r) in &factors {
                    let upper = norm_cdf((cs - l * z) / r);
                    let term = if two_sided { upper - norm_cdf((-cs - l * z) / r) } else { upper };
                    prod *= term.max(0.0);
                    if prod == 0.0 {
                        break;
                    }
                }
                prod
            },
            -Z_LIMIT,
            Z_LIMIT,
            Z_PANELS,
        )
    };
    expect_over_s(|s| inner(c * s), df).clamp(0.0, 1.0)
}

/// Adjusted P value of Dunnett's test for an observed statistic `t` (absolute value used
/// for two-sided tests). `n_control` and `n_treat` are the group sizes.
pub fn dunnett_p(t: f64, n_control: f64, n_treat: &[f64], df: f64, two_sided: bool) -> f64 {
    let lambdas: Vec<f64> = n_treat.iter().map(|&n| (n / (n + n_control)).sqrt()).collect();
    let c = if two_sided { t.abs() } else { t };
    (1.0 - product_corr_max_cdf(c, &lambdas, df, two_sided)).clamp(0.0, 1.0)
}

/// Critical value of Dunnett's test at familywise level `alpha`.
pub fn dunnett_crit(alpha: f64, n_control: f64, n_treat: &[f64], df: f64, two_sided: bool) -> f64 {
    if !valid_df(df) {
        return f64::NAN;
    }
    let lambdas: Vec<f64> = n_treat.iter().map(|&n| (n / (n + n_control)).sqrt()).collect();
    let target = 1.0 - alpha;
    let mut hi = 5.0;
    while product_corr_max_cdf(hi, &lambdas, df, two_sided) < target && hi < 1e3 {
        hi *= 2.0;
    }
    let lo = if two_sided { 0.0 } else { -5.0 };
    bisect(|c| product_corr_max_cdf(c, &lambdas, df, two_sided) - target, lo, hi, 1e-9)
}

/// P value from the studentized maximum modulus distribution with `k` comparisons.
pub fn smm_p(t: f64, k: usize, df: f64) -> f64 {
    let lambdas = vec![0.0; k];
    (1.0 - product_corr_max_cdf(t.abs(), &lambdas, df, true)).clamp(0.0, 1.0)
}

/// Critical value of the studentized maximum modulus distribution.
pub fn smm_crit(alpha: f64, k: usize, df: f64) -> f64 {
    if !valid_df(df) {
        return f64::NAN;
    }
    let lambdas = vec![0.0; k];
    let mut hi = 5.0;
    while product_corr_max_cdf(hi, &lambdas, df, true) < 1.0 - alpha && hi < 1e3 {
        hi *= 2.0;
    }
    bisect(|c| product_corr_max_cdf(c, &lambdas, df, true) - (1.0 - alpha), 0.0, hi, 1e-9)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dist::{StudentT, t_p_two};

    #[test]
    fn tukey_two_groups_matches_t() {
        // With k = 2, Q = sqrt(2)·|T|.
        let df = 12.0;
        let t: f64 = 2.3;
        let p_t = t_p_two(t, df);
        let p_q = ptukey_sf(t * 2f64.sqrt(), 2, df);
        assert!((p_t - p_q).abs() < 1e-6, "{p_t} vs {p_q}");
    }

    #[test]
    fn tukey_quantiles() {
        assert!((qtukey(0.95, 3, 10.0) - 3.877).abs() < 2e-3);
        assert!((qtukey(0.95, 2, f64::INFINITY) - 2.772).abs() < 2e-3);
        assert!((qtukey(0.95, 5, 20.0) - 4.232).abs() < 3e-3);
    }

    #[test]
    fn dunnett_single_comparison_is_t() {
        let df = 15.0;
        let c = dunnett_crit(0.05, 6.0, &[6.0], df, true);
        let t = StudentT::new(df).quantile(0.975);
        assert!((c - t).abs() < 1e-5, "{c} vs {t}");
    }

    #[test]
    fn no_degrees_of_freedom_is_immediate() {
        // A model without residual degrees of freedom (one value per cell of a full two-way
        // model) used to make these searches run for minutes before giving NaN.
        let t = std::time::Instant::now();
        for df in [0.0, -1.0, f64::NAN] {
            assert!(ptukey(3.0, 3, df).is_nan());
            assert!(qtukey(0.95, 3, df).is_nan());
            assert!(dunnett_crit(0.05, 4.0, &[4.0, 4.0], df, true).is_nan());
            assert!(dunnett_p(2.0, 4.0, &[4.0, 4.0], df, true).is_nan());
            assert!(smm_crit(0.05, 3, df).is_nan());
        }
        assert!(t.elapsed().as_secs_f64() < 1.0);
    }

    #[test]
    fn tukey_two_groups_is_t_exactly() {
        // With k = 2 means, Q = √2·|T|: exact relation. The numerical integration is accurate
        // to 1e-12 in absolute value, or 1e-9 relative, over small and large df.
        for df in [1.5, 2.0, 4.0, 10.0, 50.0, 400.0] {
            for t in [0.3, 1.0, 3.0, 6.6, 12.0] {
                let p_t = t_p_two(t, df);
                let p_q = ptukey_sf(t * 2f64.sqrt(), 2, df);
                assert!(
                    (p_t - p_q).abs() <= 1e-12f64.max(1e-9 * p_t),
                    "df = {df}, t = {t}: {p_q} vs {p_t}"
                );
            }
        }
        // Very small P values keep a relative precision of about 1e-2 (computed as
        // 1 − P(Q ≤ q), P = 2.5e-16 came out as 0).
        let (p_t, p_q) = (t_p_two(12.0, 50.0), ptukey_sf(12.0 * 2f64.sqrt(), 2, 50.0));
        assert!((p_t - p_q).abs() / p_t < 1e-2, "{p_q} vs {p_t}");
    }

    #[test]
    fn studentized_maximum_modulus_small_df() {
        // Reference: adaptive integration in R 4.6.2 (integrate, rel.tol 1e-13) of
        // E[(2Φ(cS) − 1)^m] over the scaled chi variable S.
        for (c, m, df, sf) in [
            (8.0, 6, 1.7, 0.065_552_681_691_390_169),
            (25.0, 3, 1.1, 0.032_344_059_728_171_337),
            (4.0, 10, 3.0, 0.132_103_695_394_629_63),
            (3.0, 2, 12.0, 0.021_583_729_941_465_735),
            (60.0, 6, 1.05, 0.018_559_291_525_670_929),
            (2.5, 3, 40.0, 0.048_546_918_995_266_53),
        ] {
            let got = smm_p(c, m, df);
            assert!((got - sf).abs() / sf < 1e-9, "c = {c}, m = {m}, df = {df}: {got} vs {sf}");
        }
    }

    #[test]
    fn infinite_statistics() {
        // A difference with a zero standard error: t = ∞, P = 0 (Tukey used to give 1).
        assert_eq!(ptukey_sf(f64::INFINITY, 3, 12.0), 0.0);
        assert_eq!(dunnett_p(f64::INFINITY, 4.0, &[4.0, 4.0], 12.0, true), 0.0);
        assert_eq!(smm_p(f64::INFINITY, 3, 12.0), 0.0);
    }

    #[test]
    fn dunnett_infinite_df() {
        // Classic table value: k = 2 treatments, equal n, df = inf, two-sided 5 % -> 2.212
        let c = dunnett_crit(0.05, 10.0, &[10.0, 10.0], f64::INFINITY, true);
        assert!((c - 2.212).abs() < 3e-3, "{c}");
    }
}
