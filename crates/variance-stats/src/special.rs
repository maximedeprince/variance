//! Special functions: gamma, beta, incomplete gamma/beta, error function and the
//! standard normal distribution.
//!
//! The implementations favour *relative* accuracy in the tails, because P values as small
//! as 1e-15 must be reported faithfully (volcano plots, −log10 P transforms…).

use std::f64::consts::PI;

/// Parameter g of the Lanczos approximation of the gamma function.
const LANCZOS_G: f64 = 7.0;
/// Coefficients of the Lanczos approximation (g = 7, 9 terms).
const LANCZOS_COEF: [f64; 9] = [
    0.999_999_999_999_809_9,
    676.520_368_121_885_1,
    -1_259.139_216_722_402_8,
    771.323_428_777_653_1,
    -176.615_029_162_140_6,
    12.507_343_278_686_905,
    -0.138_571_095_265_720_12,
    9.984_369_578_019_572e-6,
    1.505_632_735_149_311_6e-7,
];

/// Natural logarithm of the absolute value of the gamma function.
pub fn ln_gamma(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x < 0.5 {
        // Reflection formula.
        let s = (PI * x).sin();
        if s == 0.0 {
            return f64::INFINITY;
        }
        return (PI / s.abs()).ln() - ln_gamma(1.0 - x);
    }
    let x = x - 1.0;
    let t = x + LANCZOS_G + 0.5;
    let mut a = LANCZOS_COEF[0];
    for (i, c) in LANCZOS_COEF.iter().enumerate().skip(1) {
        a += c / (x + i as f64);
    }
    0.5 * (2.0 * PI).ln() + (x + 0.5) * t.ln() - t + a.ln()
}

/// Gamma function.
pub fn gamma(x: f64) -> f64 {
    if x == x.floor() && x <= 0.0 {
        return f64::NAN;
    }
    if x < 0.5 {
        return PI / ((PI * x).sin() * gamma(1.0 - x));
    }
    if x <= 171.0 && x == x.floor() {
        // Exact factorial for integers keeps tests and users happy.
        let mut r = 1.0;
        let mut k = 2.0;
        while k < x {
            r *= k;
            k += 1.0;
        }
        return r;
    }
    ln_gamma(x).exp()
}

/// Natural logarithm of the beta function B(a, b).
pub fn ln_beta(a: f64, b: f64) -> f64 {
    ln_gamma(a) + ln_gamma(b) - ln_gamma(a + b)
}

/// Natural logarithm of the binomial coefficient C(n, k).
pub fn ln_choose(n: f64, k: f64) -> f64 {
    if k < 0.0 || k > n {
        return f64::NEG_INFINITY;
    }
    ln_gamma(n + 1.0) - ln_gamma(k + 1.0) - ln_gamma(n - k + 1.0)
}

/// Continued fraction for the incomplete beta function (modified Lentz).
fn beta_cf(a: f64, b: f64, x: f64) -> f64 {
    const TINY: f64 = 1e-300;
    const EPS: f64 = 1e-16;
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < TINY {
        d = TINY;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..=10_000 {
        let m = m as f64;
        let m2 = 2.0 * m;
        let aa = m * (b - m) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = 1.0 + aa / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        h *= d * c;
        let aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = 1.0 + aa / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < EPS {
            break;
        }
    }
    h
}

/// Regularized incomplete beta function `I_x(a, b)`.
pub fn reg_inc_beta(a: f64, b: f64, x: f64) -> f64 {
    if x.is_nan() || a <= 0.0 || b <= 0.0 {
        return f64::NAN;
    }
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let ln_front = a * x.ln() + b * (-x).ln_1p() - ln_beta(a, b);
    if x < (a + 1.0) / (a + b + 2.0) {
        ln_front.exp() * beta_cf(a, b, x) / a
    } else {
        1.0 - ln_front.exp() * beta_cf(b, a, 1.0 - x) / b
    }
}

/// `I_x(a, b)` given both x and y = 1 − x, each computed directly by the caller: when x is close
/// to 1, y keeps the digits that 1 − x would lose (and the other way round), in the front
/// factor xᵃ·yᵇ and in the continued fraction of the complement.
pub fn reg_inc_beta_xy(a: f64, b: f64, x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() || a <= 0.0 || b <= 0.0 {
        return f64::NAN;
    }
    if x <= 0.0 {
        return 0.0;
    }
    if y <= 0.0 {
        return 1.0;
    }
    let ln_front = a * x.ln() + b * y.ln() - ln_beta(a, b);
    if x < (a + 1.0) / (a + b + 2.0) {
        ln_front.exp() * beta_cf(a, b, x) / a
    } else {
        1.0 - ln_front.exp() * beta_cf(b, a, y) / b
    }
}

/// Solves `I_x(a, b) = p` on `(0, 0.5]`, returning `0.0` when the root underflows `f64`.
fn inv_reg_inc_beta_lower(a: f64, b: f64, p: f64) -> f64 {
    let mut hi = 0.5_f64;
    let mut lo = 0.25_f64;
    // Square the lower bound to span the full exponent range in at most ten steps.
    while lo > 0.0 && reg_inc_beta(a, b, lo) >= p {
        hi = lo;
        lo *= lo;
    }
    if lo == 0.0 {
        let min_pos = f64::from_bits(1);
        if reg_inc_beta(a, b, min_pos) >= p {
            return 0.0;
        }
        lo = min_pos;
    }
    // Narrow geometrically until lo and hi share an exponent, then finish with linear bisection
    // so the final mantissa bits are not lost to log/exp rounding.
    while hi > 2.0 * lo {
        let mid = (0.5 * (lo.ln() + hi.ln())).exp();
        if mid <= lo || mid >= hi {
            break;
        }
        if reg_inc_beta(a, b, mid) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    for _ in 0..64 {
        let mid = 0.5 * (lo + hi);
        if mid <= lo || mid >= hi {
            break;
        }
        if reg_inc_beta(a, b, mid) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Inverse of the regularized incomplete beta function returning `(x, 1 − x)` such that
/// `I_x(a, b) = p`, keeping full relative precision on the smaller of `x` and `1 − x`.
pub fn inv_reg_inc_beta_xy(a: f64, b: f64, p: f64) -> (f64, f64) {
    if a.is_nan() || b.is_nan() || p.is_nan() || a <= 0.0 || b <= 0.0 {
        return (f64::NAN, f64::NAN);
    }
    if p <= 0.0 {
        return (0.0, 1.0);
    }
    if p >= 1.0 {
        return (1.0, 0.0);
    }
    let mid = reg_inc_beta(a, b, 0.5);
    if p < mid {
        let x = inv_reg_inc_beta_lower(a, b, p);
        (x, 1.0 - x)
    } else if p > mid {
        let y = inv_reg_inc_beta_lower(b, a, 1.0 - p);
        (1.0 - y, y)
    } else {
        (0.5, 0.5)
    }
}

/// Inverse of the regularized incomplete beta function: finds x with `I_x(a, b) = p`.
pub fn inv_reg_inc_beta(a: f64, b: f64, p: f64) -> f64 {
    inv_reg_inc_beta_xy(a, b, p).0
}

/// Lower regularized incomplete gamma function P(a, x).
pub fn reg_inc_gamma_p(a: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x.is_infinite() {
        return 1.0;
    }
    if x < a + 1.0 { gamma_series(a, x) } else { 1.0 - gamma_cf(a, x) }
}

/// Upper regularized incomplete gamma function Q(a, x) = 1 − P(a, x).
pub fn reg_inc_gamma_q(a: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    if x.is_infinite() {
        return 0.0;
    }
    if x < a + 1.0 { 1.0 - gamma_series(a, x) } else { gamma_cf(a, x) }
}

/// Regularized lower incomplete gamma P(a, x) by its series, for x < a + 1.
fn gamma_series(a: f64, x: f64) -> f64 {
    let mut ap = a;
    let mut del = 1.0 / a;
    let mut sum = del;
    for _ in 0..100_000 {
        ap += 1.0;
        del *= x / ap;
        sum += del;
        if del.abs() < sum.abs() * 1e-16 {
            break;
        }
    }
    sum * (-x + a * x.ln() - ln_gamma(a)).exp()
}

/// Regularized upper incomplete gamma Q(a, x) by its continued fraction, for x ≥ a + 1.
fn gamma_cf(a: f64, x: f64) -> f64 {
    const TINY: f64 = 1e-300;
    let mut b = x + 1.0 - a;
    let mut c = 1.0 / TINY;
    let mut d = 1.0 / b;
    let mut h = d;
    for i in 1..100_000 {
        let an = -(i as f64) * (i as f64 - a);
        b += 2.0;
        d = an * d + b;
        if d.abs() < TINY {
            d = TINY;
        }
        c = b + an / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < 1e-16 {
            break;
        }
    }
    (-x + a * x.ln() - ln_gamma(a)).exp() * h
}

/// Error function.
pub fn erf(x: f64) -> f64 {
    if x < 0.0 {
        return -erf(-x);
    }
    if x < 2.5 { erf_series(x) } else { 1.0 - erfc_cf(x) }
}

/// Complementary error function, accurate in the upper tail.
pub fn erfc(x: f64) -> f64 {
    if x < 0.0 {
        return 2.0 - erfc(-x);
    }
    if x < 2.5 { 1.0 - erf_series(x) } else { erfc_cf(x) }
}

/// erf(x) = 2/√π · e^{−x²} · Σ 2^n x^{2n+1} / (1·3·…·(2n+1)), all terms positive.
fn erf_series(x: f64) -> f64 {
    let x2 = x * x;
    let mut term = x;
    let mut sum = x;
    let mut n = 0.0;
    loop {
        n += 1.0;
        term *= 2.0 * x2 / (2.0 * n + 1.0);
        sum += term;
        if term < sum * 1e-17 || n > 500.0 {
            break;
        }
    }
    2.0 / PI.sqrt() * (-x2).exp() * sum
}

/// Continued fraction for erfc, valid for x ≥ ~2.
fn erfc_cf(x: f64) -> f64 {
    const TINY: f64 = 1e-300;
    // erfc(x) = e^{-x²}/√π · 1/(x + (1/2)/(x + 1/(x + (3/2)/(x + 2/(x + …)))))
    let mut f = x;
    if f == 0.0 {
        f = TINY;
    }
    let mut c = f;
    let mut d = 0.0;
    for k in 1..500 {
        let a = k as f64 / 2.0;
        d = x + a * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = x + a / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        let del = c * d;
        f *= del;
        if (del - 1.0).abs() < 1e-16 {
            break;
        }
    }
    (-x * x).exp() / PI.sqrt() / f
}

/// Standard normal density.
pub fn norm_pdf(x: f64) -> f64 {
    (-0.5 * x * x).exp() / (2.0 * PI).sqrt()
}

/// Standard normal cumulative distribution Φ(x).
pub fn norm_cdf(x: f64) -> f64 {
    0.5 * erfc(-x / std::f64::consts::SQRT_2)
}

/// Standard normal survival function 1 − Φ(x), accurate in the upper tail.
pub fn norm_sf(x: f64) -> f64 {
    0.5 * erfc(x / std::f64::consts::SQRT_2)
}

/// Standard normal quantile Φ⁻¹(p) (Acklam's rational approximation refined by one
/// Halley step, giving full double precision).
pub fn norm_quantile(p: f64) -> f64 {
    // Coefficients of Acklam's rational approximations (central region and tails).
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_690e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838,
        -2.549_732_539_343_734,
        4.374_664_141_464_968,
        2.938_163_982_698_783,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996,
        3.754_408_661_907_416,
    ];
    const P_LOW: f64 = 0.024_25;

    if p.is_nan() || !(0.0..=1.0).contains(&p) {
        return f64::NAN;
    }
    if p == 0.0 {
        return f64::NEG_INFINITY;
    }
    if p == 1.0 {
        return f64::INFINITY;
    }
    let x = if p < P_LOW {
        let q = (-2.0 * p.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= 1.0 - P_LOW {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = (-2.0 * (-p).ln_1p()).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    };
    // One step of Halley's method.
    let e = if p < 0.5 { norm_cdf(x) - p } else { (1.0 - p) - norm_sf(x) };
    let u = e * (2.0 * PI).sqrt() * (0.5 * x * x).exp();
    x - u / (1.0 + 0.5 * x * u)
}

/// Digamma function `ψ(x) = d/dx ln Γ(x)` for `x > 0`.
pub fn digamma(mut x: f64) -> f64 {
    if !x.is_finite() || x <= 0.0 {
        return f64::NAN;
    }
    let mut acc = 0.0;
    while x < 10.0 {
        acc -= 1.0 / x;
        x += 1.0;
    }
    let inv = 1.0 / x;
    let inv2 = inv * inv;
    // Asymptotic Bernoulli expansion: ln(x) - 1/(2x) - Σ B_{2k}/(2k · x^{2k}).
    let series = inv2
        * (-1.0 / 12.0
            + inv2
                * (1.0 / 120.0
                    + inv2
                        * (-1.0 / 252.0
                            + inv2
                                * (1.0 / 240.0
                                    + inv2
                                        * (-1.0 / 132.0
                                            + inv2 * (691.0 / 32_760.0 - inv2 / 12.0))))));
    acc + x.ln() - 0.5 * inv + series
}

/// Trigamma function `ψ₁(x) = d²/dx² ln Γ(x)` for `x > 0`.
pub fn trigamma(mut x: f64) -> f64 {
    if !x.is_finite() || x <= 0.0 {
        return f64::NAN;
    }
    let mut acc = 0.0;
    while x < 10.0 {
        acc += 1.0 / (x * x);
        x += 1.0;
    }
    let inv = 1.0 / x;
    let inv2 = inv * inv;
    let series = inv
        * (1.0
            + 0.5 * inv
            + inv2
                * (1.0 / 6.0
                    + inv2
                        * (-1.0 / 30.0
                            + inv2
                                * (1.0 / 42.0
                                    + inv2
                                        * (-1.0 / 30.0
                                            + inv2
                                                * (5.0 / 66.0
                                                    + inv2
                                                        * (-691.0 / 2730.0
                                                            + inv2 * (7.0 / 6.0))))))));
    acc + series
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1.0)
    }

    #[test]
    fn gamma_values() {
        // Euler-Mascheroni constant.
        const GAMMA_E: f64 = 0.577_215_664_901_532_9;
        assert!(close(gamma(5.0), 24.0, 1e-14));
        assert!(close(gamma(0.5), PI.sqrt(), 1e-13));
        assert!(close(ln_gamma(100.0), 359.134_205_369_575_4, 1e-13));
        // ψ(1) = −γ (Euler-Mascheroni), ψ(0.5) = −γ − 2 ln 2, ψ₁(1) = π²/6, ψ₁(0.5) = π²/2.
        assert!(close(digamma(1.0), -GAMMA_E, 1e-14));
        assert!(close(digamma(0.5), -GAMMA_E - 2.0 * std::f64::consts::LN_2, 1e-14));
        assert!(close(digamma(15.0), 2.674_346_661_660_793_6, 1e-14));
        assert!(close(trigamma(1.0), PI * PI / 6.0, 1e-14));
        assert!(close(trigamma(0.5), PI * PI / 2.0, 1e-14));
        assert!(close(trigamma(15.0), 0.068_938_227_847_683_82, 1e-14));
    }

    #[test]
    fn erf_values() {
        assert!(close(erf(0.5), 0.520_499_877_813_046_5, 1e-14));
        assert!(close(erfc(3.0), 2.209_049_699_858_544e-5, 1e-12));
        assert!(close(erfc(6.0), 2.151_973_671_249_892e-17, 1e-10));
    }

    #[test]
    fn normal() {
        assert!(close(norm_cdf(1.959_963_984_540_054), 0.975, 1e-13));
        assert!(close(norm_quantile(0.975), 1.959_963_984_540_054, 1e-13));
        assert!(close(norm_quantile(1e-10), -6.361_340_902_404_056, 1e-11));
        assert!(close(norm_sf(8.0), 6.220_960_574_271_785e-16, 1e-9));
    }

    #[test]
    fn incomplete() {
        // I_0.5(2, 3) = 0.6875
        assert!(close(reg_inc_beta(2.0, 3.0, 0.5), 0.6875, 1e-14));
        // P(1, 1) = 1 - e^-1
        assert!(close(reg_inc_gamma_p(1.0, 1.0), 1.0 - (-1.0f64).exp(), 1e-14));
        let x = inv_reg_inc_beta(2.5, 4.0, 0.3);
        assert!(close(reg_inc_beta(2.5, 4.0, x), 0.3, 1e-12));
        // Extreme lower tail well below 2^-200 (Reference: R 4.6.2, qbeta).
        let rel = |a: f64, b: f64, tol: f64| (a - b).abs() <= tol * b.abs();
        assert!(rel(inv_reg_inc_beta(0.01, 0.5, 0.05), 3.104_697_970_612_723e-130, 1e-11));
        assert!(rel(inv_reg_inc_beta(0.005, 0.5, 0.05), 2.468_964_400_390_087_6e-260, 1e-10));
        // Root underflows f64 cleanly to 0 rather than stalling at 2^-200.
        assert_eq!(inv_reg_inc_beta(0.003_635_635_201_044_854_7, 0.5, 0.05), 0.0);
        // Complement precision when x is close to 1: 1 - 0.5^(1e-6) = -expm1(1e-6 * ln(0.5)).
        let (_, y) = inv_reg_inc_beta_xy(1e6, 1.0, 0.5);
        assert!(rel(y, -(1e-6 * 0.5_f64.ln()).exp_m1(), 1e-11));
    }
}
