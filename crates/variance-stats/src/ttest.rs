//! t tests: unpaired (pooled or Welch), paired, paired ratio and one-sample, from raw data
//! or from summary data (mean, SD, N).

use crate::descriptive::{SummaryData, mean, sd};
use crate::dist::{Continuous, FisherF, StudentT};
use crate::error::{StatsResult, invalid, not_enough};
use crate::{Interval, Tail};
use serde::{Deserialize, Serialize};

/// Result of a t test.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TTest {
    /// t statistic.
    pub t: f64,
    /// Degrees of freedom.
    pub df: f64,
    /// P value (according to the requested tail).
    pub p: f64,
    /// Difference between means (B − A for unpaired tests, mean of differences for paired).
    pub difference: f64,
    /// Standard error of the difference.
    pub se: f64,
    /// Confidence interval of the difference.
    pub ci: Interval,
    /// Effect size as R² = t² / (t² + df).
    pub r_squared: f64,
    /// F test comparing variances (unpaired tests): `(F, DFn, DFd, P)`.
    pub f_test: Option<(f64, f64, f64, f64)>,
    /// Pearson correlation of the pairs (paired tests) and its one-tailed P value.
    pub pairing: Option<(f64, f64)>,
}

fn finish(t: f64, df: f64, diff: f64, se: f64, tail: Tail, confidence: f64) -> TTest {
    let dist = StudentT::new(df);
    let p = tail.p_from_tails(dist.sf(t), dist.cdf(t));
    let tc = dist.quantile(0.5 + confidence / 2.0);
    TTest {
        t,
        df,
        p,
        difference: diff,
        se,
        ci: Interval::symmetric(diff, tc * se),
        r_squared: t * t / (t * t + df),
        f_test: None,
        pairing: None,
    }
}

/// Margins of an equivalence or non-inferiority test, on the scale of the difference.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Margins {
    /// The difference must be shown to be above this margin.
    pub lower: Option<f64>,
    /// The difference must be shown to be below this margin.
    pub upper: Option<f64>,
}

/// One-sided t tests of a difference against its margins (the fields of a margin that is not
/// given are `NaN`).
#[derive(Debug, Clone, Copy)]
pub struct MarginTests {
    /// t statistic against the lower margin.
    pub t_lower: f64,
    /// P value of "the difference is not above the lower margin".
    pub p_lower: f64,
    /// t statistic against the upper margin.
    pub t_upper: f64,
    /// P value of "the difference is not below the upper margin".
    pub p_upper: f64,
    /// P value of the whole test: the larger of the two (Schuirmann, 1987), or that of the only
    /// margin given.
    pub p: f64,
}

/// One-sided t tests of a difference, given with its standard error and its degrees of freedom,
/// against a lower margin, an upper margin, or both (two one-sided tests, TOST). All the values
/// are `NaN` when the standard error or the degrees of freedom are not positive.
pub fn margin_tests(difference: f64, se: f64, df: f64, margins: Margins) -> MarginTests {
    let dist = (se > 0.0 && df > 0.0).then(|| StudentT::new(df));
    let side = |margin: Option<f64>, above: bool| match (margin, &dist) {
        (Some(m), Some(dist)) => {
            let t = (difference - m) / se;
            (t, if above { dist.sf(t) } else { dist.cdf(t) })
        }
        _ => (f64::NAN, f64::NAN),
    };
    let (t_lower, p_lower) = side(margins.lower, true);
    let (t_upper, p_upper) = side(margins.upper, false);
    // f64::max ignores a NaN: that of the margin that is not given.
    MarginTests { t_lower, p_lower, t_upper, p_upper, p: p_lower.max(p_upper) }
}

/// F test for equality of two variances (larger variance in the numerator, two-tailed).
pub fn variance_f_test(a: SummaryData, b: SummaryData) -> (f64, f64, f64, f64) {
    let (va, vb) = (a.sd * a.sd, b.sd * b.sd);
    let (f, d1, d2) =
        if va >= vb { (va / vb, a.n - 1.0, b.n - 1.0) } else { (vb / va, b.n - 1.0, a.n - 1.0) };
    let p = crate::p_min1(2.0 * FisherF::new(d1, d2).sf(f));
    (f, d1, d2, p)
}

/// Unpaired t test from summary data. `welch` selects the Welch-Satterthwaite version
/// that does not assume equal variances. The difference is `b.mean − a.mean`.
///
/// # Errors
///
/// Returns `NotEnoughData` when a group has fewer than 2 values, and `InvalidArgument` when both
/// groups have zero variance.
pub fn unpaired_summary(
    a: SummaryData,
    b: SummaryData,
    welch: bool,
    tail: Tail,
    confidence: f64,
) -> StatsResult<TTest> {
    if a.n < 2.0 || b.n < 2.0 {
        return Err(not_enough("each group needs at least 2 values"));
    }
    let diff = b.mean - a.mean;
    let (va, vb) = (a.sd * a.sd, b.sd * b.sd);
    let (se, df) = if welch {
        let (qa, qb) = (va / a.n, vb / b.n);
        let se = (qa + qb).sqrt();
        let df = (qa + qb).powi(2) / (qa * qa / (a.n - 1.0) + qb * qb / (b.n - 1.0));
        (se, df)
    } else {
        let df = a.n + b.n - 2.0;
        let pooled = ((a.n - 1.0) * va + (b.n - 1.0) * vb) / df;
        ((pooled * (1.0 / a.n + 1.0 / b.n)).sqrt(), df)
    };
    if se <= 0.0 || !se.is_finite() {
        return Err(invalid("zero variance in both groups"));
    }
    let mut r = finish(diff / se, df, diff, se, tail, confidence);
    r.f_test = Some(variance_f_test(a, b));
    Ok(r)
}

/// Unpaired t test on raw data.
///
/// The test depends only on the differences between values: it is computed on the values
/// minus a common value (an exact subtraction for values that share many leading digits), so
/// that the difference of the means keeps the digits that two means rounded near 1e9 lose.
///
/// # Errors
///
/// Returns the errors of [`unpaired_summary`].
pub fn unpaired(
    a: &[f64],
    b: &[f64],
    welch: bool,
    tail: Tail,
    confidence: f64,
) -> StatsResult<TTest> {
    let s = a.first().or(b.first()).copied().unwrap_or(0.0);
    let shifted = |v: &[f64]| v.iter().map(|x| x - s).collect::<Vec<f64>>();
    unpaired_summary(
        SummaryData::from_values(&shifted(a)),
        SummaryData::from_values(&shifted(b)),
        welch,
        tail,
        confidence,
    )
}

/// One-sample t test of H0: mean = `mu`.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than 2 values, and `InvalidArgument` when all the values are
/// identical.
pub fn one_sample(x: &[f64], mu: f64, tail: Tail, confidence: f64) -> StatsResult<TTest> {
    let n = x.len();
    if n < 2 {
        return Err(not_enough("at least 2 values are needed"));
    }
    // The discrepancy is the mean of x − μ: subtracting μ from each value first keeps the
    // digits that mean(x) − μ loses when the values share many leading digits with μ.
    let d: Vec<f64> = x.iter().map(|v| v - mu).collect();
    let diff = mean(&d);
    let se = sd(&d) / (n as f64).sqrt();
    if se <= 0.0 {
        return Err(invalid("all values are identical"));
    }
    Ok(finish(diff / se, (n - 1) as f64, diff, se, tail, confidence))
}

/// Paired t test on the differences `b[i] − a[i]` (pairs with a missing member must have
/// been removed beforehand).
///
/// # Errors
///
/// Returns `InvalidArgument` when the samples differ in length, and the errors of [`one_sample`] on
/// the differences.
pub fn paired(a: &[f64], b: &[f64], tail: Tail, confidence: f64) -> StatsResult<TTest> {
    if a.len() != b.len() {
        return Err(invalid("paired samples must have equal length"));
    }
    let d: Vec<f64> = a.iter().zip(b).map(|(x, y)| y - x).collect();
    let mut r = one_sample(&d, 0.0, tail, confidence)?;
    if let Ok(c) = crate::correlation::pearson(a, b, Tail::Greater, 0.95) {
        r.pairing = Some((c.r, c.p));
    }
    Ok(r)
}

/// Ratio paired t test: paired t test on log(b/a). The difference and CI are reported as
/// a geometric mean ratio (back-transformed).
///
/// # Errors
///
/// Returns `InvalidArgument` when a value is not positive, and the errors of [`paired`] on the
/// logarithms.
pub fn paired_ratio(a: &[f64], b: &[f64], tail: Tail, confidence: f64) -> StatsResult<TTest> {
    if a.iter().chain(b).any(|&v| v <= 0.0) {
        return Err(invalid("ratio t test requires positive values"));
    }
    // Logarithms relative to a common value (neither the ratios b/a nor the correlation of
    // the logarithms depend on it): values sharing many leading digits keep the digits of
    // their ratios.
    let s = a.first().copied().unwrap_or(1.0);
    let la = crate::log10_relative(a, s);
    let lb = crate::log10_relative(b, s);
    let mut r = paired(&la, &lb, tail, confidence)?;
    r.difference = 10f64.powf(r.difference);
    r.ci = Interval::new(10f64.powf(r.ci.lower), 10f64.powf(r.ci.upper));
    Ok(r)
}

/// One-sample t test on log values (geometric mean vs hypothetical ratio).
///
/// # Errors
///
/// Returns `InvalidArgument` when a value or the hypothetical ratio is not positive, and the errors
/// of [`one_sample`] on the logarithms.
pub fn one_sample_ratio(
    x: &[f64],
    hypothetical: f64,
    tail: Tail,
    confidence: f64,
) -> StatsResult<TTest> {
    if hypothetical <= 0.0 || x.iter().any(|&v| v <= 0.0) {
        return Err(invalid("ratio t test requires positive values"));
    }
    // Logarithms of the ratios to the hypothetical value, computed so that values sharing
    // many leading digits with it keep their digits.
    let lx = crate::log10_relative(x, hypothetical);
    let mut r = one_sample(&lx, 0.0, tail, confidence)?;
    r.difference = 10f64.powf(mean(&lx));
    r.ci = Interval::new(10f64.powf(r.ci.lower), 10f64.powf(r.ci.upper));
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logarithms_of_values_sharing_leading_digits() {
        // log10((1e9 + k) / 1e9) = (e − e²/2 + e³/3) / ln 10 with e = k·1e-9; log10(1e9 + k) − 9
        // keeps only 6 digits of it.
        let series = |e: f64| (e - e * e / 2.0 + e * e * e / 3.0) / std::f64::consts::LN_10;
        for k in [1.0, -3.0, 17.0] {
            let l = crate::log10_ratio(1e9 + k, 1e9);
            let exact = series(k * 1e-9);
            assert!((l - exact).abs() <= 1e-14 * exact.abs(), "{k}: {l} vs {exact}");
        }
        assert!((crate::log10_ratio(1e-10, 1.0) + 10.0).abs() < 1e-14);
        // Ratio t test of values near 1e9 against 1e9: that of the exact logarithms.
        let k = [3.0, -1.0, 4.0, 1.0, -5.0, 9.0, 2.0, 6.0];
        let x: Vec<f64> = k.iter().map(|k| 1e9 + k).collect();
        let l: Vec<f64> = k.iter().map(|k| series(k * 1e-9)).collect();
        let r = one_sample_ratio(&x, 1e9, Tail::Two, 0.95).unwrap();
        let e = one_sample(&l, 0.0, Tail::Two, 0.95).unwrap();
        assert!((r.t - e.t).abs() <= 1e-12 * e.t.abs(), "t = {} vs {}", r.t, e.t);
        let ratio = 10f64.powf(mean(&l));
        assert!((r.difference - ratio).abs() <= 1e-15, "{} vs {ratio}", r.difference);
    }

    #[test]
    fn margins_are_tested_one_side_at_a_time() {
        // R: t.test(b, a, mu = -3, alternative = "greater") and mu = 4, alternative = "less".
        let a = [10.1, 9.4, 11.2, 10.8, 9.9, 10.5];
        let b = [10.9, 11.4, 10.2, 12.1, 11.0];
        let r = unpaired(&a, &b, true, Tail::Two, 0.90).unwrap();
        let both = Margins { lower: Some(-3.0), upper: Some(4.0) };
        let e = margin_tests(r.difference, r.se, r.df, both);
        assert!(
            (e.t_lower - 9.288_094_702_390_966).abs() < 1e-12
                && (e.p_lower - 5.430_003_646_137_336e-6).abs() < 1e-14
        );
        assert!(
            (e.t_upper + 7.806_558_124_095_476).abs() < 1e-12
                && (e.p_upper - 2.027_785_469_349_336e-5).abs() < 1e-14
        );
        assert_eq!(e.p, e.p_lower.max(e.p_upper));
        // The test at level α decides as the interval at 1 − 2α does: a margin placed on its
        // limit gives P = α.
        let at_limit = Margins { lower: Some(r.ci.lower), upper: None };
        let one = margin_tests(r.difference, r.se, r.df, at_limit);
        assert!((one.p - 0.05).abs() < 1e-12 && one.p_upper.is_nan());
        assert!(margin_tests(1.0, 0.0, 5.0, both).p.is_nan());
    }

    #[test]
    fn unpaired_student() {
        // Reference: classic textbook data, pooled t = -2.0, df = 8
        let a = [1.0, 2.0, 3.0, 4.0, 5.0];
        let b = [3.0, 4.0, 5.0, 6.0, 7.0];
        let r = unpaired(&a, &b, false, Tail::Two, 0.95).unwrap();
        assert!((r.t - 2.0).abs() < 1e-12);
        assert_eq!(r.df, 8.0);
        assert!((r.p - 0.080_516_238_178_814_1).abs() < 1e-8);
        let w = unpaired(&a, &b, true, Tail::Two, 0.95).unwrap();
        assert!((w.df - 8.0).abs() < 1e-9);
    }

    #[test]
    fn paired_and_one_sample() {
        let a = [10.0, 12.0, 9.0, 11.0, 13.0];
        let b = [12.0, 13.0, 11.0, 12.0, 16.0];
        let r = paired(&a, &b, Tail::Two, 0.95).unwrap();
        assert!((r.difference - 1.8).abs() < 1e-12);
        assert_eq!(r.df, 4.0);
        let o = one_sample(&[5.1, 4.9, 5.3, 5.0, 4.8], 5.0, Tail::Two, 0.95).unwrap();
        assert!(o.p > 0.5);
    }
}
