//! Simple linear regression (with optional weighting or a forced point), comparison of
//! slopes and intercepts, Deming (Model II) regression and the runs test.

use crate::Interval;
use crate::descriptive::mean;
use crate::dist::{Continuous, StudentT, f_sf};
use crate::error::{StatsResult, invalid, not_enough};
use crate::roots::find_root_expanding;
use crate::special::ln_choose;
use serde::{Deserialize, Serialize};

/// Constraint applied to the fitted line.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum LineConstraint {
    /// Free slope and intercept.
    #[default]
    None,
    /// Line forced through the point (x0, y0).
    ThroughPoint(f64, f64),
}

/// Result of a simple linear regression.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinearFit {
    /// Slope.
    pub slope: f64,
    /// Y intercept.
    pub intercept: f64,
    /// Standard error of the slope.
    pub se_slope: f64,
    /// Standard error of the intercept.
    pub se_intercept: f64,
    /// CI of the slope.
    pub ci_slope: Interval,
    /// CI of the intercept.
    pub ci_intercept: Interval,
    /// X intercept (−intercept / slope).
    pub x_intercept: f64,
    /// R² (goodness of fit).
    pub r_squared: f64,
    /// Standard deviation of the residuals (Sy.x).
    pub syx: f64,
    /// Number of points.
    pub n: usize,
    /// Residual degrees of freedom.
    pub df: f64,
    /// F statistic for slope ≠ 0.
    pub f: f64,
    /// P value for slope ≠ 0.
    pub p: f64,
    /// Residual sum of squares.
    pub ss_residual: f64,
    /// Mean of X (for bands).
    pub x_mean: f64,
    /// Σ (x − x̄)² (weighted when relevant).
    pub sxx: f64,
    /// Constraint used.
    pub constraint: LineConstraint,
    /// Confidence level used for intervals.
    pub confidence: f64,
}

impl LinearFit {
    /// Predicted Y at `x`.
    pub fn predict(&self, x: f64) -> f64 {
        self.intercept + self.slope * x
    }

    /// Two-sided critical value of Student's t for the confidence level of the fit.
    fn t_crit(&self) -> f64 {
        StudentT::new(self.df).quantile(0.5 + self.confidence / 2.0)
    }

    /// Half-width of the confidence band of the line at `x`.
    pub fn confidence_half_width(&self, x: f64) -> f64 {
        let lev = match self.constraint {
            LineConstraint::None => 1.0 / self.n as f64 + (x - self.x_mean).powi(2) / self.sxx,
            LineConstraint::ThroughPoint(x0, _) => (x - x0).powi(2) / self.sxx,
        };
        self.t_crit() * self.syx * lev.sqrt()
    }

    /// Half-width of the prediction band at `x`.
    pub fn prediction_half_width(&self, x: f64) -> f64 {
        let lev = match self.constraint {
            LineConstraint::None => {
                1.0 + 1.0 / self.n as f64 + (x - self.x_mean).powi(2) / self.sxx
            }
            LineConstraint::ThroughPoint(x0, _) => 1.0 + (x - x0).powi(2) / self.sxx,
        };
        self.t_crit() * self.syx * lev.sqrt()
    }

    /// X value corresponding to `y` on the line, with the CI obtained by intersecting the
    /// horizontal line with the confidence bands.
    pub fn interpolate_x(&self, y: f64) -> (f64, Option<Interval>) {
        if self.slope == 0.0 {
            return (f64::NAN, None);
        }
        let x = (y - self.intercept) / self.slope;
        let lo_f = |t: f64| self.predict(t) - self.confidence_half_width(t) - y;
        let hi_f = |t: f64| self.predict(t) + self.confidence_half_width(t) - y;
        let scale = x.abs().max(1.0);
        let a = find_root_expanding(lo_f, x, 0.01 * scale);
        let b = find_root_expanding(hi_f, x, 0.01 * scale);
        let ci = match (a, b) {
            (Some(a), Some(b)) => Some(Interval::new(a.min(b), a.max(b))),
            _ => None,
        };
        (x, ci)
    }
}

/// Fits a straight line. `weights` are relative weights (e.g. 1/SD²) or `None`.
///
/// # Errors
///
/// Returns `InvalidArgument` when X and Y differ in length, when all X values are identical or all
/// equal the forced point, and `NotEnoughData` with too few points to fit the line.
pub fn linear(
    x: &[f64],
    y: &[f64],
    weights: Option<&[f64]>,
    confidence: f64,
    constraint: LineConstraint,
) -> StatsResult<LinearFit> {
    let n = x.len();
    if n != y.len() {
        return Err(invalid("X and Y must have the same length"));
    }
    let needed = if matches!(constraint, LineConstraint::None) { 3 } else { 2 };
    if n < needed {
        return Err(not_enough("too few points to fit a line"));
    }
    let w: Vec<f64> = weights.map_or_else(|| vec![1.0; n], <[f64]>::to_vec);
    let sw: f64 = w.iter().sum();
    // Weighted mean with a correction pass (the double nearest the exact mean).
    let wmean = |v: &[f64]| -> f64 {
        let m = v.iter().zip(&w).map(|(a, w)| a * w).sum::<f64>() / sw;
        if m.is_finite() {
            m + v.iter().zip(&w).map(|(a, w)| w * (a - m)).sum::<f64>() / sw
        } else {
            m
        }
    };
    let my = wmean(y);
    // Centre of the fit: the means, or the forced point.
    let (slope, intercept, sxx, x_mean, df, cx, cy) = match constraint {
        LineConstraint::None => {
            let mx = wmean(x);
            let sxx: f64 = x.iter().zip(&w).map(|(a, w)| w * (a - mx).powi(2)).sum();
            let sxy: f64 = x.iter().zip(y).zip(&w).map(|((a, b), w)| w * (a - mx) * (b - my)).sum();
            if sxx <= 0.0 {
                return Err(invalid("all X values are identical"));
            }
            let slope = sxy / sxx;
            (slope, my - slope * mx, sxx, mx, n as f64 - 2.0, mx, my)
        }
        LineConstraint::ThroughPoint(x0, y0) => {
            let sxx: f64 = x.iter().zip(&w).map(|(a, w)| w * (a - x0).powi(2)).sum();
            let sxy: f64 = x.iter().zip(y).zip(&w).map(|((a, b), w)| w * (a - x0) * (b - y0)).sum();
            if sxx <= 0.0 {
                return Err(invalid("all X values equal the forced point"));
            }
            let slope = sxy / sxx;
            (slope, y0 - slope * x0, sxx, x0, n as f64 - 1.0, x0, y0)
        }
    };
    // Residuals about the centre of the fit: the intercept, rounded to a double, would carry
    // its error into every residual when the values share many leading digits (Y near 1e9).
    let ss_res: f64 =
        x.iter().zip(y).zip(&w).map(|((a, b), w)| w * ((b - cy) - slope * (a - cx)).powi(2)).sum();
    let ss_tot: f64 = y.iter().zip(&w).map(|(b, w)| w * (b - my).powi(2)).sum();
    let s2 = ss_res / df;
    let syx = s2.sqrt();
    let se_slope = (s2 / sxx).sqrt();
    let se_intercept = match constraint {
        LineConstraint::None => (s2 * (1.0 / sw + x_mean * x_mean / sxx)).sqrt(),
        LineConstraint::ThroughPoint(x0, _) => (s2 * x0 * x0 / sxx).sqrt(),
    };
    let tc = StudentT::new(df).quantile(0.5 + confidence / 2.0);
    let ss_reg = (ss_tot - ss_res).max(0.0);
    let f = match constraint {
        LineConstraint::None => ss_reg / s2,
        LineConstraint::ThroughPoint(..) => slope * slope / (se_slope * se_slope),
    };
    Ok(LinearFit {
        slope,
        intercept,
        se_slope,
        se_intercept,
        ci_slope: Interval::symmetric(slope, tc * se_slope),
        ci_intercept: Interval::symmetric(intercept, tc * se_intercept),
        x_intercept: -intercept / slope,
        r_squared: if ss_tot > 0.0 { 1.0 - ss_res / ss_tot } else { f64::NAN },
        syx,
        n,
        df,
        f,
        p: f_sf(f, 1.0, df),
        ss_residual: ss_res,
        x_mean,
        sxx,
        constraint,
        confidence,
    })
}

/// Comparison of several regression lines (analysis of covariance).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineComparison {
    /// Test of equal slopes `(F, DFn, DFd, P)`.
    pub slopes: (f64, f64, f64, f64),
    /// Test of equal intercepts given equal slopes `(F, DFn, DFd, P)` (computed only
    /// when the slopes test is not significant at the level alpha).
    pub intercepts: Option<(f64, f64, f64, f64)>,
    /// Pooled (common) slope.
    pub pooled_slope: f64,
}

/// Compares slopes, then, when the slopes do not differ significantly (P ≥ `alpha`),
/// intercepts, of lines fitted to several data sets.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than two data sets or a data set of fewer than three points,
/// and the errors of [`linear`].
pub fn compare_lines(sets: &[(Vec<f64>, Vec<f64>)], alpha: f64) -> StatsResult<LineComparison> {
    let k = sets.len();
    if k < 2 {
        return Err(not_enough("at least two data sets are needed"));
    }
    let mut ss_sep = 0.0;
    let mut n_tot = 0usize;
    let mut sxy_pool = 0.0;
    let mut sxx_pool = 0.0;
    let mut centered: Vec<(f64, f64, &Vec<f64>, &Vec<f64>)> = Vec::with_capacity(k);
    for (x, y) in sets {
        if x.len() < 3 {
            return Err(not_enough("each data set needs at least 3 points"));
        }
        let (mx, my) = (mean(x), mean(y));
        let sxx: f64 = x.iter().map(|a| (a - mx).powi(2)).sum();
        let sxy: f64 = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum();
        // Residual sums of squares computed from the residuals themselves: syy − sxy²/sxx
        // loses digits to cancellation when the lines fit closely.
        let b = sxy / sxx;
        ss_sep += x.iter().zip(y).map(|(a, v)| (v - my - b * (a - mx)).powi(2)).sum::<f64>();
        sxy_pool += sxy;
        sxx_pool += sxx;
        centered.push((mx, my, x, y));
        n_tot += x.len();
    }
    let kf = k as f64;
    let nf = n_tot as f64;
    let b_pool = sxy_pool / sxx_pool;
    let ss_common_slope: f64 = centered
        .iter()
        .map(|(mx, my, x, y)| {
            x.iter().zip(y.iter()).map(|(a, v)| (v - my - b_pool * (a - mx)).powi(2)).sum::<f64>()
        })
        .sum();
    let df_sep = nf - 2.0 * kf;
    // Sums of squares no larger than the rounding noise, (64ε)²·Σ(y − y₀)², are zero (the
    // rule of the ANOVA): lines that fit exactly give an infinite F, or an undefined one when
    // the tested difference is zero too, not a ratio of rounding errors.
    let y0 = sets[0].1.first().copied().unwrap_or(0.0);
    let noise = (64.0 * f64::EPSILON).powi(2)
        * sets.iter().flat_map(|s| s.1.iter()).map(|v| (v - y0).powi(2)).sum::<f64>();
    let clean = |ss: f64| if ss <= noise { 0.0 } else { ss };
    let (ss_sep, ss_common_slope) = (clean(ss_sep), clean(ss_common_slope));
    let p_of = |f: f64, d1: f64, d2: f64| if f.is_nan() { f64::NAN } else { f_sf(f, d1, d2) };
    let f1 = (clean(ss_common_slope - ss_sep) / (kf - 1.0)) / (ss_sep / df_sep);
    let slopes = (f1, kf - 1.0, df_sep, p_of(f1, kf - 1.0, df_sep));
    // The intercepts are compared unless the slopes differ significantly: an undefined test of
    // the slopes (identical slopes without residual variance) does not stop them.
    let intercepts = if slopes.3 < alpha {
        None
    } else {
        let all_x: Vec<f64> = sets.iter().flat_map(|s| s.0.iter().copied()).collect();
        let all_y: Vec<f64> = sets.iter().flat_map(|s| s.1.iter().copied()).collect();
        let single = linear(&all_x, &all_y, None, 0.95, LineConstraint::None)?;
        let df_c = nf - kf - 1.0;
        let f2 =
            (clean(single.ss_residual - ss_common_slope) / (kf - 1.0)) / (ss_common_slope / df_c);
        Some((f2, kf - 1.0, df_c, p_of(f2, kf - 1.0, df_c)))
    };
    Ok(LineComparison { slopes, intercepts, pooled_slope: b_pool })
}

/// Result of a Deming regression.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemingFit {
    /// Slope.
    pub slope: f64,
    /// Intercept.
    pub intercept: f64,
    /// Jackknife standard error of the slope.
    pub se_slope: f64,
    /// Jackknife standard error of the intercept.
    pub se_intercept: f64,
    /// CI of the slope.
    pub ci_slope: Interval,
    /// CI of the intercept.
    pub ci_intercept: Interval,
    /// X intercept.
    pub x_intercept: f64,
    /// Number of points.
    pub n: usize,
}

fn deming_point(x: &[f64], y: &[f64], delta: f64) -> (f64, f64) {
    let (mx, my) = (mean(x), mean(y));
    let n = x.len() as f64;
    let sxx: f64 = x.iter().map(|a| (a - mx).powi(2)).sum::<f64>() / (n - 1.0);
    let syy: f64 = y.iter().map(|b| (b - my).powi(2)).sum::<f64>() / (n - 1.0);
    let sxy: f64 = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum::<f64>() / (n - 1.0);
    let d = syy - delta * sxx;
    let r = (d * d + 4.0 * delta * sxy * sxy).sqrt();
    // [d + r] / (2 sxy), written 2·delta·sxy / (r − d) when d < 0 (the same value, without the
    // cancellation of d + r; a slope of 0 when sxy = 0, where the first form gives 0/0).
    let slope = if d >= 0.0 { (d + r) / (2.0 * sxy) } else { 2.0 * delta * sxy / (r - d) };
    (slope, my - slope * mx)
}

/// Deming regression. `sd_x` and `sd_y` are the (relative) measurement errors; equal
/// values give orthogonal regression.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than three XY pairs.
pub fn deming(
    x: &[f64],
    y: &[f64],
    sd_x: f64,
    sd_y: f64,
    confidence: f64,
) -> StatsResult<DemingFit> {
    let n = x.len();
    if n < 3 || n != y.len() {
        return Err(not_enough("Deming regression needs at least 3 XY pairs"));
    }
    let delta = (sd_y / sd_x).powi(2);
    let (slope, intercept) = deming_point(x, y, delta);
    // Jackknife.
    let mut ps = Vec::with_capacity(n);
    let mut is = Vec::with_capacity(n);
    for i in 0..n {
        let xs: Vec<f64> = x.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, v)| *v).collect();
        let ys: Vec<f64> = y.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, v)| *v).collect();
        let (s, b) = deming_point(&xs, &ys, delta);
        ps.push(s);
        is.push(b);
    }
    let nf = n as f64;
    let jk_se = |v: &[f64]| {
        let m = mean(v);
        ((nf - 1.0) / nf * v.iter().map(|a| (a - m).powi(2)).sum::<f64>()).sqrt()
    };
    let (se_s, se_i) = (jk_se(&ps), jk_se(&is));
    let tc = StudentT::new(nf - 2.0).quantile(0.5 + confidence / 2.0);
    Ok(DemingFit {
        slope,
        intercept,
        se_slope: se_s,
        se_intercept: se_i,
        ci_slope: Interval::symmetric(slope, tc * se_s),
        ci_intercept: Interval::symmetric(intercept, tc * se_i),
        x_intercept: -intercept / slope,
        n,
    })
}

/// Result of the runs test (Wald-Wolfowitz) on residual signs.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct RunsTest {
    /// Number of runs.
    pub runs: usize,
    /// Points above the curve.
    pub n_above: usize,
    /// Points below the curve.
    pub n_below: usize,
    /// One-tailed P value of observing so few runs (deviation from the model).
    pub p: f64,
}

/// Runs test of residuals ordered by X. Zero residuals are ignored.
pub fn runs_test(residuals: &[f64]) -> Option<RunsTest> {
    let signs: Vec<bool> =
        residuals.iter().filter(|r| **r != 0.0 && r.is_finite()).map(|r| *r > 0.0).collect();
    let n1 = signs.iter().filter(|s| **s).count();
    let n2 = signs.len() - n1;
    if n1 == 0 || n2 == 0 {
        return None;
    }
    let runs = 1 + signs.windows(2).filter(|w| w[0] != w[1]).count();
    let lnc = ln_choose((n1 + n2) as f64, n1 as f64);
    let prob = |r: usize| -> f64 {
        let c = |n: usize, k: isize| {
            if k < 0 || k as usize > n { f64::NEG_INFINITY } else { ln_choose(n as f64, k as f64) }
        };
        if r.is_multiple_of(2) {
            let k = (r / 2) as isize;
            (2f64.ln() + c(n1 - 1, k - 1) + c(n2 - 1, k - 1) - lnc).exp()
        } else {
            let k = ((r - 1) / 2) as isize;
            (c(n1 - 1, k) + c(n2 - 1, k - 1) - lnc).exp()
                + (c(n1 - 1, k - 1) + c(n2 - 1, k) - lnc).exp()
        }
    };
    let p: f64 = (2..=runs).map(prob).sum();
    Some(RunsTest { runs, n_above: n1, n_below: n2, p: crate::p_min1(p) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deming_with_constant_y() {
        // Y constant: the Deming line is horizontal (the direct formula gave 0/0); the
        // jackknife standard errors are 0.
        let x = [1.0, 2.5, 3.0, 4.2, 5.1];
        let y = [7.0; 5];
        let f = deming(&x, &y, 1.0, 1.0, 0.95).unwrap();
        assert_eq!(f.slope, 0.0);
        assert_eq!(f.intercept, 7.0);
        assert_eq!(f.se_slope, 0.0);
    }

    #[test]
    fn offset_values_keep_their_residuals() {
        // Y near 1e9, line forced through a point: the results equal those of the values
        // minus 1e9 (exact subtraction); the intercept rounded to a double does not leak
        // into the residuals.
        let x: Vec<f64> = (0..12).map(|i| f64::from(i) * 0.75 + 0.3).collect();
        let dy = [0.4, -1.3, 2.2, 0.9, -0.6, 3.1, 1.7, -2.4, 0.2, 2.9, -0.8, 1.1];
        let y: Vec<f64> = dy.iter().zip(&x).map(|(d, x)| 1e9 + 0.7 * x + d).collect();
        let ys: Vec<f64> = y.iter().map(|v| v - 1e9).collect();
        let rel = |a: f64, b: f64| (a - b).abs() / b.abs();
        for (c, cs) in [
            (LineConstraint::ThroughPoint(4.0, 1e9 + 2.0), LineConstraint::ThroughPoint(4.0, 2.0)),
            (LineConstraint::None, LineConstraint::None),
        ] {
            let f = linear(&x, &y, None, 0.95, c).unwrap();
            let g = linear(&x, &ys, None, 0.95, cs).unwrap();
            assert!(rel(f.ss_residual, g.ss_residual) < 1e-12, "{c:?}");
            assert!(rel(f.f, g.f) < 1e-12, "{c:?}: F {} vs {}", f.f, g.f);
            assert!(rel(f.se_slope, g.se_slope) < 1e-12, "{c:?}");
            assert!(rel(f.r_squared, g.r_squared) < 1e-12, "{c:?}");
        }
    }

    #[test]
    fn exactly_horizontal_lines_compare_their_intercepts() {
        // Two horizontal lines through all their points: the test of the slopes is undefined
        // (0/0) and is no longer taken for significant, so the intercepts are compared, with
        // an infinite F and P = 0 (the rounding noise of the sums of squares counts as zero).
        let x: Vec<f64> = (0..10).map(|i| 0.3 + 0.7 * i as f64).collect();
        let c = compare_lines(&[(x.clone(), vec![33.0; 10]), (x, vec![44.0; 10])], 0.05).unwrap();
        assert!(c.slopes.0.is_nan() && c.slopes.3.is_nan());
        let i = c.intercepts.expect("the intercepts are compared");
        assert!(i.0.is_infinite() && i.3 == 0.0);
        assert_eq!(c.pooled_slope, 0.0);
    }

    #[test]
    fn comparison_of_closely_fitting_lines() {
        // Two nearly parallel lines fitting their points closely. Reference: R 4.6.2,
        // anova(lm(Y ~ X + G), lm(Y ~ X * G)): F = 0.12317785146250873. The residual sums of
        // squares computed as syy − sxy²/sxx gave F = 0.123177853636515 (2e-8 off).
        let x = [
            0.429_231_63,
            1.535_897_8,
            2.445_057_4,
            3.430_380_5,
            4.058_683_1,
            5.769_611_9,
            6.706_720_9,
            7.037_934_8,
            8.671_908_4,
            9.810_173_1,
            10.306_407,
            11.376_732,
            12.955_367,
            13.538_795,
            14.967_634,
            15.076_479,
            16.215_4,
            17.510_645,
            18.294_078,
            19.490_07,
            20.115_429,
            21.815_663,
        ];
        let t = |v: f64| v / 3.0;
        let y1 = [
            58.0,
            82.0,
            102.0,
            123.0,
            t(412.0),
            t(523.0),
            194.0,
            t(607.0),
            t(712.0),
            262.0,
            t(820.0),
            t(889.0),
            330.0,
            t(1030.0),
            374.0,
            t(1129.0),
            t(1204.0),
            429.0,
            446.0,
            473.0,
            t(1459.0),
            t(1570.0),
        ];
        let y2 = [
            69.0,
            93.0,
            112.0,
            t(403.0),
            148.0,
            185.0,
            205.0,
            t(637.0),
            248.0,
            t(820.0),
            284.0,
            307.0,
            341.0,
            354.0,
            385.0,
            387.0,
            412.0,
            440.0,
            457.0,
            483.0,
            497.0,
            534.0,
        ];
        let c =
            compare_lines(&[(x.to_vec(), y1.to_vec()), (x.to_vec(), y2.to_vec())], 0.05).unwrap();
        let f = 0.123_177_851_462_508_73;
        assert!((c.slopes.0 - f).abs() / f < 1e-9, "{}", c.slopes.0);
    }

    #[test]
    fn simple_line() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        let y = [2.1, 3.9, 6.2, 7.8, 10.1];
        let f = linear(&x, &y, None, 0.95, LineConstraint::None).unwrap();
        assert!((f.slope - 1.99).abs() < 1e-9);
        assert!((f.intercept - 0.05).abs() < 1e-9);
        assert!(f.r_squared > 0.99);
        let (xi, ci) = f.interpolate_x(6.0);
        assert!((xi - (6.0 - 0.05) / 1.99).abs() < 1e-9);
        assert!(ci.unwrap().contains(xi));
    }

    #[test]
    fn deming_symmetric() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        let y = [1.0, 2.0, 3.0, 4.0, 5.0];
        let d = deming(&x, &y, 1.0, 1.0, 0.95).unwrap();
        assert!((d.slope - 1.0).abs() < 1e-12);
    }

    #[test]
    fn runs() {
        let r = runs_test(&[1.0, 1.0, 1.0, -1.0, -1.0, -1.0]).unwrap();
        assert_eq!(r.runs, 2);
        assert!((r.p - 0.1).abs() < 1e-12); // 2/C(6,3)
    }
}
