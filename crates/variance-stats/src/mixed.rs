//! Linear mixed model with a random intercept per subject, fitted by restricted maximum
//! likelihood (REML): the "mixed-effects model" alternative to repeated-measures ANOVA. It
//! uses every value, so subjects with missing values are kept.
//!
//! Model: `y = Xβ + Zu + e` with `u ~ N(0, σ²_s I)` (one level per subject) and
//! `e ~ N(0, σ² I)`. With `λ = σ²_s / σ²`, the covariance of the values of one subject is
//! `σ²(I + λJ)`, whose inverse and determinant are explicit; σ² is profiled out and the
//! REML likelihood is maximized over λ ≥ 0.

use crate::descriptive::mean;
use crate::error::{StatsResult, invalid, not_enough};
use crate::linalg::{Matrix, dot};
use crate::roots::brent;

pub use crate::mixed_cov::{CovarianceStructure, StructuredMixedModel, fit_mixed_structured};

/// A fitted random-intercept model.
#[derive(Debug, Clone)]
pub struct MixedModel {
    /// Fixed-effect estimates.
    pub beta: Vec<f64>,
    /// Covariance matrix of the estimates.
    pub cov_beta: Matrix,
    /// Residual variance σ².
    pub sigma2: f64,
    /// Between-subject variance `σ²_s`.
    pub sigma2_subject: f64,
    /// Restricted log-likelihood at the optimum.
    pub reml_log_lik: f64,
    /// Restricted log-likelihood without the random effect (`σ²_s = 0`).
    pub reml_log_lik_null: f64,
    /// Number of values.
    pub n: usize,
    /// Number of subjects.
    pub subjects: usize,
    /// Number of fixed effects.
    pub p: usize,
}

/// The data as the criterion uses them: the mean of each subject, and the deviations of its
/// values from that mean, on which λ has no effect. Keeping the two apart avoids subtracting
/// nearly equal sums of squares when λ is large.
struct Prepared {
    subjects: Vec<SubjectMean>,
    /// Deviations from the subject's mean: values and design rows.
    y_within: Vec<f64>,
    x_within: Vec<Vec<f64>>,
    /// Cross products of these deviations.
    xx_within: Matrix,
    xy_within: Vec<f64>,
    p: usize,
}

/// Number of values of a subject, with the means of its values and of its design rows.
struct SubjectMean {
    n: f64,
    y: f64,
    x: Vec<f64>,
}

/// Value of the profiled REML criterion at λ, with the estimates it implies.
struct Eval {
    log_lik: f64,
    beta: Vec<f64>,
    w: Matrix,
    r: f64,
}

impl Prepared {
    fn new(y: &[f64], x: &[Vec<f64>], groups: &[Vec<usize>], p: usize) -> Self {
        let mut prep = Prepared {
            subjects: Vec::with_capacity(groups.len()),
            y_within: Vec::with_capacity(y.len()),
            x_within: Vec::with_capacity(y.len()),
            xx_within: Matrix::zeros(p, p),
            xy_within: vec![0.0; p],
            p,
        };
        for g in groups {
            let of = |f: &dyn Fn(usize) -> f64| mean(&g.iter().map(|&k| f(k)).collect::<Vec<_>>());
            let my = of(&|k| y[k]);
            let mx: Vec<f64> = (0..p).map(|a| of(&|k| x[k][a])).collect();
            for &k in g {
                let dy = y[k] - my;
                let dx: Vec<f64> = x[k].iter().zip(&mx).map(|(v, m)| v - m).collect();
                for a in 0..p {
                    prep.xy_within[a] += dx[a] * dy;
                    for b in 0..p {
                        prep.xx_within[(a, b)] += dx[a] * dx[b];
                    }
                }
                prep.y_within.push(dy);
                prep.x_within.push(dx);
            }
            prep.subjects.push(SubjectMean { n: g.len() as f64, y: my, x: mx });
        }
        prep
    }

    /// Profiled restricted log-likelihood at the variance ratio `lambda`, with the estimates it
    /// implies. The mean of a subject with n values counts with the weight n / (1 + λn).
    fn eval(&self, lambda: f64) -> StatsResult<Eval> {
        let p = self.p;
        let mut w = self.xx_within.clone();
        let mut u = self.xy_within.clone();
        let mut log_det_v = 0.0;
        for s in &self.subjects {
            let k = s.n / (1.0 + lambda * s.n);
            log_det_v += (lambda * s.n).ln_1p();
            for a in 0..p {
                u[a] += k * s.x[a] * s.y;
                for b in 0..p {
                    w[(a, b)] += k * s.x[a] * s.x[b];
                }
            }
        }
        let beta = w.solve_spd(&u)?;
        let l = w.cholesky()?;
        let log_det_w: f64 = 2.0 * l.diag().iter().map(|d| d.ln()).sum::<f64>();
        let within: f64 = self
            .y_within
            .iter()
            .zip(&self.x_within)
            .map(|(y, x)| (y - dot(x, &beta)).powi(2))
            .sum();
        let between: f64 = self
            .subjects
            .iter()
            .map(|s| s.n / (1.0 + lambda * s.n) * (s.y - dot(&s.x, &beta)).powi(2))
            .sum();
        let r = within + between;
        let dof = (self.y_within.len() - p) as f64;
        let s2 = (r / dof).max(1e-300);
        // Full restricted log-likelihood, constant included (−(n − p)/2 · ln 2π), as given
        // by other software (lme4, SAS PROC MIXED); the likelihood ratio test is unchanged.
        let log_lik =
            -0.5 * (dof * (std::f64::consts::TAU * s2).ln() + log_det_v + log_det_w + dof);
        Ok(Eval { log_lik, beta, w, r })
    }

    /// Derivative of the profiled restricted log-likelihood with respect to λ (NaN where the
    /// fit cannot be solved). β being the best at each λ, only the weights k = n / (1 + λn) of
    /// the subjects' means vary, with dk/dλ = −k².
    fn slope(&self, lambda: f64) -> f64 {
        let Ok((e, w_inv)) = self.eval(lambda).and_then(|e| e.w.inverse().map(|wi| (e, wi))) else {
            return f64::NAN;
        };
        let dof = (self.y_within.len() - self.p) as f64;
        let (mut d_r, mut d_log_det) = (0.0, 0.0);
        for s in &self.subjects {
            let k = s.n / (1.0 + lambda * s.n);
            let leverage: f64 = (0..self.p).map(|a| s.x[a] * dot(w_inv.row(a), &s.x)).sum();
            d_r -= (k * (s.y - dot(&s.x, &e.beta))).powi(2);
            d_log_det += k - k * k * leverage;
        }
        -0.5 * (dof * d_r / e.r + d_log_det)
    }

    /// The maximum of the criterion near `theta` (= ln λ), where its slope is zero. Around the
    /// maximum the likelihood itself varies by less than rounding over about 1e-7, and
    /// comparing its values cannot locate λ better; its slope changes sign there.
    fn refine(&self, theta: f64) -> f64 {
        let slope = |t: f64| self.slope(t.exp());
        [1e-4, 1e-3, 1e-2, 1e-1, 0.5]
            .into_iter()
            .map(|h| (theta - h, theta + h))
            .find(|&(a, b)| slope(a) > 0.0 && slope(b) < 0.0)
            .and_then(|(a, b)| brent(slope, a, b, 1e-15, 100))
            .unwrap_or(theta)
    }
}

/// Fits the model. `x` holds one row of fixed-effect regressors per value (include an
/// intercept column), `subject` the subject of each value (any identifiers).
///
/// # Errors
///
/// Returns `InvalidArgument` when the lengths differ, when a value is missing, or when the values
/// are exactly additive in subjects and conditions (no residual variance); `NotEnoughData` with no
/// more values than fixed effects or fewer than two subjects; and `Singular` when no fit can be
/// solved.
pub fn fit_random_intercept(
    y: &[f64],
    x: &[Vec<f64>],
    subject: &[usize],
) -> StatsResult<MixedModel> {
    let n = y.len();
    let p = x.first().map_or(0, Vec::len);
    if x.len() != n || subject.len() != n {
        return Err(invalid("values, design rows and subjects must have the same length"));
    }
    if p == 0 || n <= p {
        return Err(not_enough("more values than fixed effects are needed"));
    }
    if y.iter().chain(x.iter().flatten()).any(|v| !v.is_finite()) {
        return Err(invalid("missing values must be removed before fitting"));
    }
    let mut ids: Vec<usize> = subject.to_vec();
    ids.sort_unstable();
    ids.dedup();
    let groups: Vec<Vec<usize>> =
        ids.iter().map(|id| (0..n).filter(|&k| subject[k] == *id).collect()).collect();
    if groups.len() < 2 {
        return Err(not_enough("at least two subjects are needed"));
    }
    // With an intercept (first column of ones), the model is fitted to the values minus the
    // first one, which changes only the intercept and keeps the digits of values sharing many
    // leading digits.
    let has_intercept = x.iter().all(|r| r[0] == 1.0);
    let shift = if has_intercept { y[0] } else { 0.0 };
    let shifted_y: Vec<f64> = y.iter().map(|v| v - shift).collect();
    let y = &shifted_y[..];
    check_residual_variance(y, x, &groups)?;
    let prep = Prepared::new(y, x, &groups, p);
    let at = |theta: f64| prep.eval(theta.exp()).map(|e| e.log_lik).unwrap_or(f64::NEG_INFINITY);
    let theta_opt = prep.refine(maximize_profile(&at));
    // λ = 0 (no random effect) unless the profile maximum raises the likelihood by more than
    // rounding: with a single subject per group, for example, λ has no effect on it and any
    // value would come out.
    let null = prep.eval(0.0).map(|e| e.log_lik).unwrap_or(f64::NEG_INFINITY);
    let best = at(theta_opt);
    let raised = !null.is_finite() || best > null + 1e-12 * null.abs();
    let mut lambda = if best.is_finite() && raised { theta_opt.exp() } else { 0.0 };
    // Without residual variance (data exactly additive in subjects and conditions) the
    // likelihood rises up to the edge of the search, where X'V⁻¹X becomes singular: λ is
    // brought back to the largest value whose fit can be solved.
    let mut tries = 0;
    let (e, w_inv) = loop {
        match prep.eval(lambda).and_then(|e| e.w.inverse().map(|wi| (e, wi))) {
            Ok(found) => break found,
            Err(err) => {
                if lambda == 0.0 || tries >= 80 {
                    return Err(err);
                }
                lambda = (lambda.ln() - 0.5).exp();
                tries += 1;
            }
        }
    };
    let dof = (n - p) as f64;
    let sigma2 = e.r / dof;
    let mut cov = Matrix::zeros(p, p);
    for i in 0..p {
        for j in 0..p {
            cov[(i, j)] = sigma2 * w_inv[(i, j)];
        }
    }
    Ok(MixedModel {
        beta: e.beta.iter().enumerate().map(|(i, b)| if i == 0 { b + shift } else { *b }).collect(),
        cov_beta: cov,
        sigma2,
        sigma2_subject: lambda * sigma2,
        reml_log_lik: e.log_lik,
        reml_log_lik_null: null,
        n,
        subjects: groups.len(),
        p,
    })
}

/// Fails when the values are exactly additive in subjects and fixed effects: they leave no
/// residual variance, the restricted likelihood then grows without bound as σ² → 0 and the
/// fit has no maximum (each optimizer stopped at its own limit). Detected with the residual
/// sum of squares of the model with fixed subject effects (within-subject deviations), zero
/// up to rounding.
pub(crate) fn check_residual_variance(
    y: &[f64],
    x: &[Vec<f64>],
    groups: &[Vec<usize>],
) -> StatsResult<()> {
    let n = y.len();
    let p = x.first().map_or(0, Vec::len);
    let mut yc = Vec::with_capacity(n);
    let mut xc = Vec::with_capacity(n);
    for g in groups {
        let ni = g.len() as f64;
        let my = g.iter().map(|&k| y[k]).sum::<f64>() / ni;
        let mx: Vec<f64> = (0..p).map(|a| g.iter().map(|&k| x[k][a]).sum::<f64>() / ni).collect();
        for &k in g {
            yc.push(y[k] - my);
            xc.push((0..p).map(|a| x[k][a] - mx[a]).collect::<Vec<f64>>());
        }
    }
    let noise = (64.0 * f64::EPSILON).powi(2) * y.iter().map(|v| v * v).sum::<f64>();
    if let Ok(fit) = crate::linalg::least_squares(&Matrix::from_rows(&xc), &yc, None)
        && fit.rss <= noise
    {
        return Err(invalid(
            "no residual variance: the values are exactly additive in subjects and conditions",
        ));
    }
    Ok(())
}

/// Maximizes the profiled criterion over θ = ln λ: a coarse grid, then a golden-section
/// refinement around its best point. Returns the θ found.
fn maximize_profile(at: &impl Fn(f64) -> f64) -> f64 {
    let mut best_theta = -12.0;
    let mut best = at(best_theta);
    let mut theta = -12.0;
    while theta <= 8.0 {
        let v = at(theta);
        if v > best {
            best = v;
            best_theta = theta;
        }
        theta += 0.5;
    }
    // When the subjects explain almost all the variance (tiny residual variance), the
    // maximum lies beyond λ = e⁸: the grid is extended while the likelihood still rises
    // (it used to stop at the edge, far from the maximum).
    while best_theta >= theta - 0.5 - 1e-12 && theta <= 60.0 {
        let v = at(theta);
        if v > best {
            best = v;
            best_theta = theta;
        }
        theta += 0.5;
    }
    let (mut a, mut b) = (best_theta - 0.5, best_theta + 0.5);
    let phi = (5f64.sqrt() - 1.0) / 2.0;
    let (mut c, mut d) = (b - phi * (b - a), a + phi * (b - a));
    let (mut fc, mut fd) = (at(c), at(d));
    for _ in 0..80 {
        if fc > fd {
            b = d;
            d = c;
            fd = fc;
            c = b - phi * (b - a);
            fc = at(c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + phi * (b - a);
            fd = at(d);
        }
        if (b - a).abs() < 1e-9 {
            break;
        }
    }
    (a + b) / 2.0
}

impl MixedModel {
    /// Likelihood-ratio test of the random effect (`σ²_s = 0` lies on the boundary: the P
    /// value is half the χ²(1) tail). Returns (χ², P).
    pub fn subject_lrt(&self) -> (f64, f64) {
        let chi = (2.0 * (self.reml_log_lik - self.reml_log_lik_null)).max(0.0);
        (chi, 0.5 * crate::dist::chi2_sf(chi, 1.0))
    }

    /// Wald F statistic for the hypothesis that the coefficients `cols` are all zero,
    /// with its numerator degrees of freedom.
    ///
    /// # Errors
    ///
    /// Returns `InvalidArgument` when `cols` is empty, and `Singular` when the covariance of the
    /// tested coefficients is singular.
    pub fn wald_f(&self, cols: &[usize]) -> StatsResult<(f64, f64)> {
        let q = cols.len();
        if q == 0 {
            return Err(invalid("no coefficient to test"));
        }
        let b: Vec<f64> = cols.iter().map(|&c| self.beta[c]).collect();
        let mut v = Matrix::zeros(q, q);
        for (i, &ci) in cols.iter().enumerate() {
            for (j, &cj) in cols.iter().enumerate() {
                v[(i, j)] = self.cov_beta[(ci, cj)];
            }
        }
        let vb = v.solve_spd(&b)?;
        let chi: f64 = b.iter().zip(&vb).map(|(a, c)| a * c).sum();
        Ok((chi / q as f64, q as f64))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anova::rm_one_way;

    /// Treatment-coded design: intercept + (k − 1) indicators.
    fn design(k: usize, level: usize) -> Vec<f64> {
        let mut row = vec![0.0; k];
        row[0] = 1.0;
        if level > 0 {
            row[level] = 1.0;
        }
        row
    }

    #[test]
    fn complete_data_match_repeated_measures_anova() {
        // 6 subjects × 3 treatments with a strong subject effect.
        let rows = vec![
            vec![10.0, 12.0, 15.0],
            vec![14.0, 15.0, 19.0],
            vec![9.0, 12.5, 13.0],
            vec![12.0, 13.0, 17.5],
            vec![16.0, 18.0, 20.0],
            vec![11.0, 13.5, 14.0],
        ];
        let rm = rm_one_way(&rows).unwrap();
        let (mut y, mut x, mut s) = (Vec::new(), Vec::new(), Vec::new());
        for (i, r) in rows.iter().enumerate() {
            for (j, v) in r.iter().enumerate() {
                y.push(*v);
                x.push(design(3, j));
                s.push(i);
            }
        }
        let m = fit_random_intercept(&y, &x, &s).unwrap();
        let (f, df1) = m.wald_f(&[1, 2]).unwrap();
        // With complete balanced data the REML Wald F equals the RM ANOVA F.
        assert!((f - rm.treatment.f).abs() / rm.treatment.f < 1e-11, "{f} vs {}", rm.treatment.f);
        assert_eq!(df1, 2.0);
        assert!(m.sigma2_subject > 0.0);
        assert!((m.sigma2 - rm.residual.ms).abs() / rm.residual.ms < 1e-11);
        // Restricted log-likelihood of lme4 (R 4.6.2, lme4 2.1-0) for these data; the
        // constant −(n − p)/2 · ln 2π used to be left out.
        assert!((m.reml_log_lik - (-29.983_852_008_565)).abs() < 1e-6, "{}", m.reml_log_lik);
    }

    #[test]
    fn small_residual_variance() {
        // Within-subject noise of 1e-3: λ = σ²_s / σ² ≈ 3.4e6, beyond the initial grid
        // (ln λ ≤ 8) where the fit used to stop, far from the maximum. For complete balanced
        // data, REML gives σ² = MS_residual = 2.4e-6 and σ²_s = (MS_subjects − MS_residual) / k
        // = 8.1999992 of the repeated measures ANOVA.
        let rows = [
            [10.001, 11.998, 15.001],
            [14.0, 16.001, 18.999],
            [9.002, 10.999, 13.999],
            [11.999, 14.0, 17.001],
            [16.001, 18.001, 20.998],
        ];
        let (mut y, mut x, mut s) = (Vec::new(), Vec::new(), Vec::new());
        for (i, r) in rows.iter().enumerate() {
            for (j, v) in r.iter().enumerate() {
                y.push(*v);
                x.push(design(3, j));
                s.push(i);
            }
        }
        let m = fit_random_intercept(&y, &x, &s).unwrap();
        assert!((m.sigma2 - 2.4e-6).abs() / 2.4e-6 < 1e-8, "{}", m.sigma2);
        assert!((m.sigma2_subject - 8.199_999_2).abs() / 8.2 < 1e-8, "{}", m.sigma2_subject);
    }

    #[test]
    fn the_maximum_is_located_to_machine_precision() {
        // Case nested_t-1009-1796 of the weekly campaign: two nearly equal groups of units.
        // Reference values: golden-section search of the criterion in 60-digit arithmetic.
        // Comparing likelihoods in double precision located λ to about 1e-7 only, hence a
        // difference off in its fifth digit.
        let units: [(usize, &[f64]); 7] = [
            (0, &[35.757_216_32, 39.713_218_64, 39.183_389_17, 26.324_986_52, 44.805_187_11]),
            (0, &[16.316_010_24]),
            (0, &[21.351_047_22, 31.949_221_52, 28.094_457_12]),
            (1, &[38.105_612_43, 30.849_609_6, 20.648_343_76, 21.828_911_38]),
            (1, &[36.319_804_84, 43.171_595_42, 24.983_095_78]),
            (1, &[25.273_232_6, 41.681_123_2, 26.074_419_25]),
            (1, &[39.783_256_46, 29.835_216_15, 27.256_847_25]),
        ];
        let last: (usize, &[f64]) =
            (1, &[37.487_688_94, 23.554_990_99, 32.630_391_97, 19.176_621_64]);
        let (mut y, mut x, mut s) = (Vec::new(), Vec::new(), Vec::new());
        for (i, (group, values)) in units.into_iter().chain([last]).enumerate() {
            for v in values {
                y.push(*v);
                x.push(design(2, group));
                s.push(i);
            }
        }
        let m = fit_random_intercept(&y, &x, &s).unwrap();
        let (diff, se) = (-0.008_969_442_363_916_494, 3.914_454_028_618_996_6);
        assert!((m.beta[1] - diff).abs() < 1e-12, "{}", m.beta[1]);
        assert!((m.cov_beta[(1, 1)].sqrt() - se).abs() < 1e-11, "{}", m.cov_beta[(1, 1)].sqrt());
        let lambda = m.sigma2_subject / m.sigma2;
        assert!((lambda - 0.119_549_019_160_972_82).abs() < 1e-11, "{lambda}");
    }

    #[test]
    fn a_single_subject_per_group_leaves_no_variance_between_subjects() {
        // Case nested_t-1009-1273: the likelihood does not depend on λ, which must not be
        // chosen by the rounding of the calculations.
        let y = [91.000_485_12, 80.219_198_52, 95.118_074_52];
        let z = [115.983_218_4, 113.247_568_6, 106.404_792, 127.780_933];
        let values: Vec<f64> = y.iter().chain(&z).copied().collect();
        let x: Vec<Vec<f64>> = (0..7).map(|i| design(2, usize::from(i >= 3))).collect();
        let s: Vec<usize> = (0..7).map(|i| usize::from(i >= 3)).collect();
        let m = fit_random_intercept(&values, &x, &s).unwrap();
        assert_eq!(m.sigma2_subject, 0.0);
        assert_eq!(m.subject_lrt().0, 0.0);
    }

    #[test]
    fn exactly_additive_data_have_no_fit() {
        // Subjects shifted by constants, no residual noise, one missing value: the restricted
        // likelihood has no maximum (σ² → 0). The fit is refused explicitly instead of
        // stopping wherever the search of λ ends (or failing on a singular matrix).
        let data =
            [[47.0, 49.0, 52.0], [40.0, 42.0, 45.0], [55.0, f64::NAN, 60.0], [51.0, 53.0, 56.0]];
        let (mut y, mut x, mut s) = (Vec::new(), Vec::new(), Vec::new());
        for (i, r) in data.iter().enumerate() {
            for (j, v) in r.iter().enumerate() {
                if v.is_finite() {
                    y.push(*v);
                    x.push(design(3, j));
                    s.push(i);
                }
            }
        }
        let err = fit_random_intercept(&y, &x, &s).unwrap_err().to_string();
        assert!(err.contains("no residual variance"), "{err}");
    }

    #[test]
    fn missing_values_are_used() {
        let (mut y, mut x, mut s) = (Vec::new(), Vec::new(), Vec::new());
        let data = [[5.0, 7.0], [6.0, 8.5], [4.0, f64::NAN], [7.0, 9.0], [f64::NAN, 6.5]];
        for (i, r) in data.iter().enumerate() {
            for (j, v) in r.iter().enumerate() {
                if v.is_finite() {
                    y.push(*v);
                    x.push(design(2, j));
                    s.push(i);
                }
            }
        }
        let m = fit_random_intercept(&y, &x, &s).unwrap();
        assert_eq!(m.n, 8);
        assert_eq!(m.subjects, 5);
        assert!(m.beta[1] > 1.5 && m.beta[1] < 3.0, "{:?}", m.beta);
    }

    #[test]
    fn structured_covariance_models_match_r_lme4_and_nlme() {
        // Reference values from R 4.6.2 (lme4 2.1.0 & nlme 3.1.171), 8 subjects × 4 occasions.
        let y = [
            10.2, 11.8, 14.1, 15.5, 13.5, 14.2, 16.9, 18.0, 9.1, 11.5, 12.8, 14.9, 12.0, 13.4,
            16.1, 19.2, 15.8, 17.1, 18.5, 20.4, 11.2, 12.0, 14.6, 15.8, 10.5, 13.0, 15.2, 17.9,
            14.1, 15.9, 18.3, 21.5,
        ];
        let mut x = Vec::with_capacity(32);
        let mut subj = Vec::with_capacity(32);
        let mut occ = Vec::with_capacity(32);
        let mut slope = Vec::with_capacity(32);
        for s in 0..8 {
            for k in 0..4 {
                x.push(design(4, k));
                subj.push(s);
                occ.push(k);
                slope.push(k as f64);
            }
        }
        // 1. Correlated random intercept + slope: lmer(y ~ trt + (1 + time | subj))
        let rs =
            fit_mixed_structured(&y, &x, &subj, &occ, &slope, CovarianceStructure::RandomSlope)
                .unwrap();
        let (f_rs, _) = rs.base.wald_f(&[1, 2, 3]).unwrap();
        assert!(
            (rs.base.reml_log_lik - (-40.273_803_790_5)).abs() < 1e-5,
            "{}",
            rs.base.reml_log_lik
        );
        assert!((f_rs - 65.583_687_14).abs() / 65.583_687_14 < 1e-4, "{f_rs}");
        assert!((rs.base.sigma2_subject - 4.514_012).abs() < 5e-3, "{}", rs.base.sigma2_subject);
        assert!((rs.sigma2_slope - 0.131_261).abs() < 2e-3, "{}", rs.sigma2_slope);
        assert!((rs.base.sigma2 - 0.157_126).abs() < 2e-3, "{}", rs.base.sigma2);

        // 2. Uncorrelated random intercept + slope: lmer(y ~ trt + (1 | subj) + (0 + time | subj))
        let rsd = fit_mixed_structured(
            &y,
            &x,
            &subj,
            &occ,
            &slope,
            CovarianceStructure::RandomSlopeDiagonal,
        )
        .unwrap();
        let (f_rsd, _) = rsd.base.wald_f(&[1, 2, 3]).unwrap();
        assert!(
            (rsd.base.reml_log_lik - (-40.354_171_377_0)).abs() < 1e-5,
            "{}",
            rsd.base.reml_log_lik
        );
        assert!((f_rsd - 66.649_772_51).abs() / 66.649_772_51 < 1e-4, "{f_rsd}");
        assert!((rsd.sigma2_slope - 0.128_292).abs() < 2e-3, "{}", rsd.sigma2_slope);

        // 3. AR(1): nlme::gls(y ~ trt, correlation = corAR1(form = ~ occ | subj))
        let ar1 =
            fit_mixed_structured(&y, &x, &subj, &occ, &slope, CovarianceStructure::Ar1).unwrap();
        let (f_ar1, _) = ar1.base.wald_f(&[1, 2, 3]).unwrap();
        assert!(
            (ar1.base.reml_log_lik - (-41.861_854_981_8)).abs() < 1e-6,
            "{}",
            ar1.base.reml_log_lik
        );
        assert!((f_ar1 - 67.070_084_61).abs() / 67.070_084_61 < 1e-5, "{f_ar1}");
        assert!((ar1.rho_ar1 - 0.954_324_94).abs() < 1e-5, "{}", ar1.rho_ar1);
        assert!((ar1.base.sigma2 - 5.297_902_10).abs() / 5.298 < 1e-4, "{}", ar1.base.sigma2);

        // 4. Diagonal heterogeneous variances: nlme::gls(y ~ trt, weights = varIdent(form = ~ 1 | occ))
        let diag = fit_mixed_structured(&y, &x, &subj, &occ, &slope, CovarianceStructure::Diagonal)
            .unwrap();
        let (f_d, _) = diag.base.wald_f(&[1, 2, 3]).unwrap();
        assert!(
            (diag.base.reml_log_lik - (-65.523_598_427_9)).abs() < 1e-6,
            "{}",
            diag.base.reml_log_lik
        );
        assert!((f_d - 10.027_517_78).abs() / 10.027_517_78 < 1e-5, "{f_d}");
        assert!((diag.base.sigma2 - 5.088_557_46).abs() / 5.089 < 1e-5, "{}", diag.base.sigma2);

        // 5. Unstructured covariance: nlme::gls(y ~ trt, correlation = corSymm, weights = varIdent)
        let un =
            fit_mixed_structured(&y, &x, &subj, &occ, &slope, CovarianceStructure::Unstructured)
                .unwrap();
        let (f_u, _) = un.base.wald_f(&[1, 2, 3]).unwrap();
        assert!(
            (un.base.reml_log_lik - (-34.442_617_264_1)).abs() < 1e-5,
            "{}",
            un.base.reml_log_lik
        );
        assert!((f_u - 114.167_938_98).abs() / 114.167_938_98 < 1e-4, "{f_u}");
        assert!((un.base.sigma2 - 5.088_571_96).abs() / 5.089 < 1e-4, "{}", un.base.sigma2);
    }
}
