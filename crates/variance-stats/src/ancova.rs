//! Analysis of covariance: groups compared after adjustment for a covariate, the lines of the
//! groups being parallel (a common slope), with the test of that assumption.
//!
//! The model is `y = aᵢ + b·x + error`. Every sum of squares below is written as a sum of
//! positive terms (never as a difference between two residual sums of squares), and the values
//! are taken relative to the first one: the results keep their digits when the lines fit
//! closely or when the values share many leading digits.

use crate::Interval;
use crate::descriptive::mean;
use crate::dist::{Continuous, StudentT, f_sf};
use crate::error::{StatsResult, invalid, not_enough};
use serde::{Deserialize, Serialize};

/// An effect of the model and its F test against the residual variance.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Effect {
    /// Sum of squares of the effect, adjusted for the other one (Type II, the same as Type
    /// III in this model without interaction).
    pub ss: f64,
    /// Degrees of freedom of the effect.
    pub df: f64,
    /// F ratio; NaN when it is undefined (neither effect nor residual variance).
    pub f: f64,
    /// P value.
    pub p: f64,
    /// Partial eta squared: share of the effect in the sum of its variation and the residual
    /// variation.
    pub partial_eta2: f64,
}

/// Test of the assumption of parallel lines (the interaction between group and covariate).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SlopesTest {
    /// F ratio.
    pub f: f64,
    /// Numerator degrees of freedom.
    pub df1: f64,
    /// Denominator degrees of freedom (one line per group).
    pub df2: f64,
    /// P value.
    pub p: f64,
}

/// A group of an analysis of covariance.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct AncovaGroup {
    /// Number of points.
    pub n: usize,
    /// Mean of the covariate.
    pub mean_x: f64,
    /// Mean of the response, not adjusted.
    pub mean_y: f64,
    /// Slope of the line fitted to this group alone; NaN when its covariate does not vary.
    pub slope: f64,
    /// Mean of the covariate minus [`Ancova::x_ref`].
    dx: f64,
    /// Mean of the response minus [`Ancova::y_ref`].
    dy: f64,
}

/// Result of an analysis of covariance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ancova {
    /// The groups, in the order given.
    pub groups: Vec<AncovaGroup>,
    /// Total number of points.
    pub n: usize,
    /// Differences between the groups, adjusted for the covariate.
    pub group: Effect,
    /// Effect of the covariate, adjusted for the groups.
    pub covariate: Effect,
    /// Residual sum of squares of the parallel lines.
    pub ss_residual: f64,
    /// Residual degrees of freedom, N − k − 1.
    pub df_residual: f64,
    /// Total sum of squares of the response.
    pub ss_total: f64,
    /// Common slope.
    pub slope: f64,
    /// Standard error of the common slope.
    pub se_slope: f64,
    /// Share of the variation of the response accounted for by the model.
    pub r_squared: f64,
    /// Mean of the covariate over all the points.
    pub grand_mean_x: f64,
    /// Test of parallel lines; `None` when fewer than two groups have a slope, or without
    /// residual degrees of freedom around separate lines.
    pub slopes: Option<SlopesTest>,
    /// Residuals of the parallel lines, group after group.
    pub residuals: Vec<f64>,
    /// Sum of the squared deviations of the covariate from the mean of its group.
    sxx: f64,
    /// Value of the covariate from which `dx` is counted.
    x_ref: f64,
    /// Value of the response from which `dy` is counted.
    y_ref: f64,
    /// Sum of squares at or below which a variation is rounding noise.
    noise: f64,
}

/// Squared deviations of one group from its means.
struct Within {
    sxx: f64,
    sxy: f64,
    /// Deviations (x, y) of each point.
    points: Vec<(f64, f64)>,
}

impl Within {
    /// Deviations of the points from their means, and the means counted from the first point.
    fn new(x: &[f64], y: &[f64]) -> (f64, f64, Self) {
        // Relative to the first point: identical values give deviations of exactly zero.
        let shift = |v: &[f64]| -> (f64, Vec<f64>) {
            let first = v[0];
            let d: Vec<f64> = v.iter().map(|a| a - first).collect();
            let m = mean(&d);
            (m, d.iter().map(|a| a - m).collect())
        };
        let (mx, dx) = shift(x);
        let (my, dy) = shift(y);
        let points: Vec<(f64, f64)> = dx.into_iter().zip(dy).collect();
        let sxx = points.iter().map(|(a, _)| a * a).sum();
        let sxy = points.iter().map(|(a, b)| a * b).sum();
        (mx, my, Self { sxx, sxy, points })
    }

    /// Residuals around a line of slope `b` through the means (the product is not rounded, which
    /// matters when the line fits closely).
    fn residuals(&self, b: f64) -> impl Iterator<Item = f64> + '_ {
        self.points.iter().map(move |(a, v)| (-b).mul_add(*a, *v))
    }

    /// What to add to the slope `b` to get the slope of these points alone; zero when their
    /// covariate does not vary. Read from the residuals, it keeps its digits when the two slopes
    /// are nearly equal.
    fn slope_change(&self, b: f64) -> f64 {
        if self.sxx > 0.0 {
            self.points.iter().zip(self.residuals(b)).map(|((a, _), r)| a * r).sum::<f64>()
                / self.sxx
        } else {
            0.0
        }
    }
}

/// F ratio and P value of an effect; both are undefined without effect nor residual variance.
fn f_test(ss: f64, df1: f64, ss_residual: f64, df2: f64) -> (f64, f64) {
    let f = (ss / df1) / (ss_residual / df2);
    (f, if f.is_nan() { f64::NAN } else { f_sf(f, df1, df2) })
}

/// Analysis of covariance of several groups of points `(x, y)`, x being the covariate.
///
/// # Errors
///
/// `NotEnoughData` with fewer than two groups, a group of fewer than two points or no residual
/// degree of freedom; `InvalidArgument` when the covariate is constant within every group.
pub fn ancova(groups: &[(Vec<f64>, Vec<f64>)]) -> StatsResult<Ancova> {
    let k = groups.len();
    if k < 2 {
        return Err(not_enough("the analysis of covariance needs at least two groups"));
    }
    if groups.iter().any(|(x, y)| x.len() < 2 || x.len() != y.len()) {
        return Err(not_enough("each group needs at least two points with X and Y"));
    }
    let n: usize = groups.iter().map(|g| g.0.len()).sum();
    let (kf, nf) = (k as f64, n as f64);
    let df_residual = nf - kf - 1.0;
    if df_residual < 1.0 {
        return Err(not_enough("the analysis of covariance needs more points than parameters"));
    }
    let (x_ref, y_ref) = (groups[0].0[0], groups[0].1[0]);
    // A sum of squares at the level of the rounding noise is zero (the rule of the ANOVA).
    let noise = (64.0 * f64::EPSILON).powi(2)
        * groups.iter().flat_map(|g| g.1.iter()).map(|v| v * v).sum::<f64>();
    let clean = |ss: f64| if ss <= noise { 0.0 } else { ss };

    let mut out = Vec::with_capacity(k);
    let mut within = Vec::with_capacity(k);
    for (x, y) in groups {
        let (mx, my, w) = Within::new(x, y);
        out.push(AncovaGroup {
            n: x.len(),
            mean_x: x[0] + mx,
            mean_y: y[0] + my,
            slope: if w.sxx > 0.0 { w.sxy / w.sxx } else { f64::NAN },
            dx: (x[0] - x_ref) + mx,
            dy: (y[0] - y_ref) + my,
        });
        within.push(w);
    }
    let sxx: f64 = within.iter().map(|w| w.sxx).sum();
    if sxx <= 0.0 {
        return Err(invalid("the covariate (X) does not vary within the groups"));
    }
    let sxy: f64 = within.iter().map(|w| w.sxy).sum();
    let ss_covariate = clean(sxy * sxy / sxx);
    let slope = if ss_covariate == 0.0 { 0.0 } else { sxy / sxx };
    let residuals: Vec<f64> = within.iter().flat_map(|w| w.residuals(slope)).collect();
    let ss_residual = clean(residuals.iter().map(|r| r * r).sum());

    // Groups: a single line for all the points has the slope b + δ and leaves, beyond the
    // parallel lines, Σ nᵢ (aᵢ − ā − δ uᵢ)² + Sxx δ², where aᵢ are the heights of the parallel
    // lines at the general mean of X and uᵢ the deviations of the means of X.
    let grand = |f: &dyn Fn(&AncovaGroup) -> f64| -> f64 {
        out.iter().map(|g| g.n as f64 * f(g)).sum::<f64>() / nf
    };
    let mx = grand(&|g| g.dx);
    let my = grand(&|g| g.dy);
    let dev: Vec<(f64, f64, f64)> =
        out.iter().map(|g| (g.n as f64, g.dx - mx, (g.dy - my) - slope * (g.dx - mx))).collect();
    let between_x: f64 = dev.iter().map(|(w, u, _)| w * u * u).sum();
    let delta = dev.iter().map(|(w, u, a)| w * u * a).sum::<f64>() / (sxx + between_x);
    let ss_group = clean(
        dev.iter().map(|(w, u, a)| w * (a - delta * u).powi(2)).sum::<f64>() + sxx * delta * delta,
    );

    let effect = |ss: f64, df: f64| {
        let (f, p) = f_test(ss, df, ss_residual, df_residual);
        Effect { ss, df, f, p, partial_eta2: ss / (ss + ss_residual) }
    };
    let ss_total = clean(
        within.iter().flat_map(|w| w.points.iter()).map(|(_, v)| v * v).sum::<f64>()
            + out.iter().map(|g| g.n as f64 * (g.dy - my).powi(2)).sum::<f64>(),
    );
    let slopes = slopes_test(&within, slope, nf - kf, &clean);
    Ok(Ancova {
        n,
        group: effect(ss_group, kf - 1.0),
        covariate: effect(ss_covariate, 1.0),
        ss_residual,
        df_residual,
        ss_total,
        slope,
        se_slope: (ss_residual / df_residual / sxx).sqrt(),
        r_squared: if ss_total > 0.0 { 1.0 - ss_residual / ss_total } else { f64::NAN },
        grand_mean_x: x_ref + mx,
        slopes,
        residuals,
        groups: out,
        sxx,
        x_ref,
        y_ref,
        noise,
    })
}

/// Test of parallel lines: the lines fitted to each group alone against the parallel lines.
/// A group whose covariate does not vary has no slope and does not count; `df` is the number
/// of points minus the number of groups.
fn slopes_test(
    within: &[Within],
    common: f64,
    df: f64,
    clean: &dyn Fn(f64) -> f64,
) -> Option<SlopesTest> {
    let sloped: Vec<&Within> = within.iter().filter(|w| w.sxx > 0.0).collect();
    let df1 = sloped.len() as f64 - 1.0;
    let df2 = df - sloped.len() as f64;
    if df1 < 1.0 || df2 < 1.0 {
        return None;
    }
    let ss: f64 = sloped.iter().map(|w| w.sxx * w.slope_change(common).powi(2)).sum();
    let separate: f64 = within
        .iter()
        .flat_map(|w| {
            let change = w.slope_change(common);
            w.points.iter().zip(w.residuals(common)).map(move |((a, _), r)| r - change * a)
        })
        .map(|r| r * r)
        .sum();
    let (f, p) = f_test(clean(ss), df1, clean(separate), df2);
    Some(SlopesTest { f, df1, df2, p })
}

impl Ancova {
    /// Residual mean square.
    pub fn ms_residual(&self) -> f64 {
        self.ss_residual / self.df_residual
    }

    /// Mean of the response of group `i` adjusted to the value `x0` of the covariate (the
    /// height of its line at `x0`), and its standard error.
    pub fn adjusted_mean(&self, i: usize, x0: f64) -> (f64, f64) {
        let g = &self.groups[i];
        let d = (x0 - self.x_ref) - g.dx;
        let se = (self.ms_residual() * (1.0 / g.n as f64 + d * d / self.sxx)).sqrt();
        (self.y_ref + (g.dy + self.slope * d), se)
    }

    /// Difference between the adjusted means of groups `i` and `j` (the same at every value of
    /// the covariate, the lines being parallel), and its standard error. A difference whose sum
    /// of squares is at the level of the rounding noise is zero: two equal groups have no t
    /// ratio when the lines pass through every point, instead of an infinite one.
    pub fn difference(&self, i: usize, j: usize) -> (f64, f64) {
        let (a, b) = (&self.groups[i], &self.groups[j]);
        let dx = a.dx - b.dx;
        let var = 1.0 / a.n as f64 + 1.0 / b.n as f64 + dx * dx / self.sxx;
        let d = (a.dy - b.dy) - self.slope * dx;
        let d = if d * d / var <= self.noise { 0.0 } else { d };
        (d, (self.ms_residual() * var).sqrt())
    }

    /// Student interval of an estimate with the residual degrees of freedom.
    pub fn interval(&self, estimate: f64, se: f64, confidence: f64) -> Interval {
        let t = StudentT::new(self.df_residual).quantile(0.5 + confidence / 2.0);
        Interval::symmetric(estimate, t * se)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) {
        assert!((a - b).abs() <= tol * b.abs().max(1e-300), "{a} vs {b}");
    }

    /// Weights (lb) of young women before (X) and after (Y) a treatment of anorexia: the first
    /// eight patients without treatment, under cognitive therapy and under family therapy (Hand
    /// et al., 1993; `MASS::anorexia` in R).
    fn weights() -> Vec<(Vec<f64>, Vec<f64>)> {
        vec![
            (
                vec![80.7, 89.4, 91.8, 74.0, 78.1, 88.3, 87.3, 75.1],
                vec![80.2, 80.1, 86.4, 86.3, 76.1, 78.1, 75.1, 86.7],
            ),
            (
                vec![80.5, 84.9, 81.5, 82.6, 79.9, 88.7, 94.9, 76.3],
                vec![82.2, 85.6, 81.4, 81.9, 76.4, 103.6, 98.4, 93.4],
            ),
            (
                vec![83.8, 83.3, 86.0, 82.5, 86.7, 79.6, 76.9, 94.2],
                vec![95.2, 94.3, 91.5, 91.9, 100.3, 76.7, 76.8, 101.6],
            ),
        ]
    }

    #[test]
    fn matches_car_and_emmeans() {
        // R 4.6.2: car::Anova(lm(y ~ x + g), type = 2), anova() against lm(y ~ x * g) and
        // emmeans::emmeans(); intervals with qt(0.975, 20).
        let a = ancova(&weights()).unwrap();
        close(a.group.ss, 358.971_658_994_962_6, 1e-12);
        close(a.group.f, 3.129_334_097_116_226, 1e-12);
        close(a.group.p, 0.065_701_154_656_099_06, 1e-10);
        close(a.covariate.ss, 280.994_142_373_163_2, 1e-12);
        close(a.covariate.f, 4.899_130_774_168_5, 1e-12);
        close(a.covariate.p, 0.038_657_388_893_273_33, 1e-10);
        close(a.ss_residual, 1_147.118_357_626_837, 1e-12);
        assert_eq!(a.df_residual, 20.0);
        close(a.r_squared, 0.375_909_797_734_663_04, 1e-12);
        close(a.slope, 0.606_959_426_018_610_3, 1e-12);
        close(a.se_slope, 0.274_220_642_568_980_4, 1e-12);
        let s = a.slopes.unwrap();
        close(s.f, 5.278_551_088_791_31, 1e-12);
        close(s.p, 0.015_704_543_862_413_76, 1e-10);
        assert_eq!((s.df1, s.df2), (2.0, 18.0));
        let (m, se) = a.adjusted_mean(0, a.grand_mean_x);
        close(m, 81.451_240_691_485, 1e-12);
        close(se, 2.681_644_012_005_856, 1e-12);
        let ci = a.interval(m, se, 0.95);
        close(ci.lower, 75.857_429_303_861_39, 1e-10);
        close(ci.upper, 87.045_052_079_108_6, 1e-10);
        let (m, se) = a.adjusted_mean(2, 75.0);
        close(m, 85.498_995_237_580_18, 1e-12);
        close(se, 3.664_807_181_174_94, 1e-12);
        let (d, se) = a.difference(0, 2);
        close(d, -9.282_779_595_505_698, 1e-12);
        close(se, 3.797_357_232_198_911, 1e-12);
    }

    #[test]
    fn closely_fitting_lines_keep_their_digits() {
        // y = line + a tiny noise: the sum of squares of the groups would be lost to
        // cancellation if it were the difference between two residual sums of squares.
        let x: Vec<f64> = (0..10).map(|i| f64::from(i) * 0.7 + 0.1).collect();
        let noise = [1.0, -2.0, 0.5, 1.5, -1.0, 0.25, -0.75, 2.0, -1.5, 0.0];
        let line = |shift: f64, eps: f64| -> Vec<f64> {
            x.iter().zip(noise).map(|(v, e)| shift + 3.0 * v + eps * e).collect()
        };
        let data =
            |scale: f64| vec![(x.clone(), line(0.0, scale)), (x.clone(), line(1e-6, -scale))];
        let a = ancova(&data(1e-7)).unwrap();
        let (d, se) = a.difference(0, 1);
        close(a.group.f, (d / se).powi(2), 1e-9);
        assert!(a.group.f.is_finite() && a.group.ss > 0.0);
    }

    #[test]
    fn a_common_offset_changes_nothing() {
        let a = ancova(&weights()).unwrap();
        let shifted: Vec<_> = weights()
            .into_iter()
            .map(|(x, y)| {
                // 2^30 and 2^31: the sums are exact to the last digits of the data.
                let up = |v: Vec<f64>, by: f64| v.into_iter().map(|q| q + by).collect::<Vec<_>>();
                (up(x, 1_073_741_824.0), up(y, 2_147_483_648.0))
            })
            .collect();
        let b = ancova(&shifted).unwrap();
        close(b.group.f, a.group.f, 1e-6);
        close(b.covariate.f, a.covariate.f, 1e-6);
        close(b.slopes.unwrap().f, a.slopes.unwrap().f, 1e-6);
        let (m, _) = b.adjusted_mean(1, b.grand_mean_x);
        close(m - 2_147_483_648.0, a.adjusted_mean(1, a.grand_mean_x).0, 1e-6);
    }

    #[test]
    fn exact_and_constant_data_follow_the_rule_of_the_noise() {
        let x: Vec<f64> = (0..6).map(|i| 0.3 + 0.7 * f64::from(i)).collect();
        // Two parallel lines through every point: infinite F, P = 0.
        let y = |s: f64| x.iter().map(|v| s + 2.0 * v).collect::<Vec<f64>>();
        let a = ancova(&[(x.clone(), y(1.0)), (x.clone(), y(4.0))]).unwrap();
        assert_eq!(a.ss_residual, 0.0);
        assert!(a.group.f.is_infinite() && a.group.p == 0.0);
        assert!(a.slopes.unwrap().f.is_nan());
        // Two of three exact lines are the same one: their difference is zero whatever the
        // rounding of the decimals, and has no t ratio.
        let z: Vec<f64> = x.iter().map(|v| v + 0.35).collect();
        let same: Vec<f64> = z.iter().map(|v| 1.0 + 2.0 * v).collect();
        let e = ancova(&[(x.clone(), y(1.0)), (z, same), (x.clone(), y(4.0))]).unwrap();
        assert_eq!(e.difference(0, 1), (0.0, 0.0));
        close(e.difference(2, 0).0, 3.0, 1e-14);
        // Decimals near 259 are rounded more coarsely than their differences: exact lines all
        // the same.
        let w = [33.0, 34.0, 35.0, 36.0, 37.0, 40.0];
        let line = |s: f64| w.iter().map(|v| ((s + 0.4 * v) * 10.0).round() / 10.0).collect();
        let d = ancova(&[(w.to_vec(), line(244.5)), (w.to_vec(), line(244.9))]).unwrap();
        assert_eq!(d.ss_residual, 0.0);
        assert!(d.group.p == 0.0);
        // A constant response: nothing to test.
        let c = ancova(&[(x.clone(), vec![5.0; 6]), (x.clone(), vec![5.0; 6])]).unwrap();
        assert!(c.group.f.is_nan() && c.covariate.f.is_nan() && c.r_squared.is_nan());
        assert_eq!(c.slope, 0.0);
    }

    #[test]
    fn groups_without_a_slope_do_not_count_in_the_test_of_the_slopes() {
        let g = |x: &[f64], y: &[f64]| (x.to_vec(), y.to_vec());
        let data = [
            g(&[1.0, 2.0, 3.0, 4.0], &[1.1, 1.9, 3.2, 3.9]),
            g(&[2.0, 3.0, 4.0, 5.0], &[3.0, 4.4, 4.9, 6.3]),
            g(&[3.0, 3.0, 3.0], &[2.0, 2.5, 2.2]),
        ];
        let a = ancova(&data).unwrap();
        assert!(a.groups[2].slope.is_nan());
        let s = a.slopes.unwrap();
        assert_eq!((s.df1, s.df2), (1.0, 6.0));
        // Only one group with a slope: no test.
        assert!(ancova(&[data[0].clone(), data[2].clone()]).unwrap().slopes.is_none());
        // No slope at all: no adjustment possible.
        assert!(ancova(&[data[2].clone(), data[2].clone()]).is_err());
    }
}
