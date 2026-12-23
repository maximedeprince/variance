//! Generalized linear models fitted by iteratively reweighted least squares:
//! logistic regression (simple and multiple) and Poisson regression.

use crate::Interval;
use crate::dist::chi2_sf;
use crate::error::{StatsError, StatsResult, invalid, not_enough};
use crate::linalg::Matrix;
use crate::wald::wald_inference;
use serde::{Deserialize, Serialize};

/// Link/variance family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Family {
    /// Binomial response with logit link.
    Logistic,
    /// Count response with log link.
    Poisson,
}

/// Result of a GLM fit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlmFit {
    /// Family used.
    pub family: Family,
    /// Coefficients (first column of X is usually the intercept).
    pub coef: Vec<f64>,
    /// Standard errors.
    pub se: Vec<f64>,
    /// Wald z statistics.
    pub z: Vec<f64>,
    /// Two-tailed Wald P values.
    pub p: Vec<f64>,
    /// Wald confidence intervals of the coefficients.
    pub ci: Vec<Interval>,
    /// exp(coefficient): odds ratios (logistic) or rate ratios (Poisson), with CIs.
    pub exp_coef: Vec<(f64, Interval)>,
    /// Log-likelihood of the model.
    pub log_likelihood: f64,
    /// Log-likelihood of the null model: intercept only, or all coefficients zero when the
    /// model has no intercept.
    pub log_likelihood_null: f64,
    /// Deviance.
    pub deviance: f64,
    /// Likelihood ratio test vs the null model `(χ², df, P)`.
    pub lrt: (f64, f64, f64),
    /// AICc.
    pub aicc: f64,
    /// Fitted means (probabilities or expected counts).
    pub fitted: Vec<f64>,
    /// Number of observations.
    pub n: usize,
    /// Iterations used.
    pub iterations: usize,
    /// The deviance converged (relative change below 1e-10 within 100 iterations).
    pub converged: bool,
    /// Fitted probabilities numerically 0 or 1: complete or quasi-complete separation, where
    /// the maximum likelihood estimates do not exist (logistic regression only).
    #[serde(default)]
    pub separation: bool,
    /// Covariance matrix of the coefficients.
    pub covariance: Vec<Vec<f64>>,
}

impl GlmFit {
    /// Pseudo R² measures `(Tjur, McFadden, Cox-Snell, Nagelkerke)` for logistic fits.
    pub fn pseudo_r2(&self, y: &[f64]) -> (f64, f64, f64, f64) {
        let n = self.n as f64;
        let (mut s1, mut n1, mut s0, mut n0) = (0.0, 0.0, 0.0, 0.0);
        for (p, &yy) in self.fitted.iter().zip(y) {
            if yy > 0.5 {
                s1 += p;
                n1 += 1.0;
            } else {
                s0 += p;
                n0 += 1.0;
            }
        }
        let tjur = s1 / n1 - s0 / n0;
        let mcf = 1.0 - self.log_likelihood / self.log_likelihood_null;
        let cs = 1.0 - (2.0 * (self.log_likelihood_null - self.log_likelihood) / n).exp();
        let nag = cs / (1.0 - (2.0 * self.log_likelihood_null / n).exp());
        (tjur, mcf, cs, nag)
    }

    /// Linear predictor for a row of covariates.
    pub fn linear_predictor(&self, row: &[f64]) -> f64 {
        self.coef.iter().zip(row).map(|(b, x)| b * x).sum()
    }

    /// Predicted mean (probability or count) for a row of covariates.
    pub fn predict(&self, row: &[f64]) -> f64 {
        let eta = self.linear_predictor(row);
        match self.family {
            Family::Logistic => 1.0 / (1.0 + (-eta).exp()),
            Family::Poisson => eta.exp(),
        }
    }
}

/// Log-likelihood of the responses `y` at the fitted means `mu`.
fn log_lik(family: Family, y: &[f64], mu: &[f64]) -> f64 {
    y.iter()
        .zip(mu)
        .map(|(&y, &m)| match family {
            Family::Logistic => {
                let m = m.clamp(1e-15, 1.0 - 1e-15);
                y * m.ln() + (1.0 - y) * (1.0 - m).ln()
            }
            Family::Poisson => y * m.max(1e-300).ln() - m - crate::special::ln_gamma(y + 1.0),
        })
        .sum()
}

/// Fits a GLM. `x` must contain the intercept column if one is wanted.
///
/// # Errors
///
/// Returns `InvalidArgument` when X and Y differ in length, when a logistic response is not 0 or 1,
/// or when a Poisson count is negative; `NotEnoughData` with no more observations than parameters;
/// and `Singular` when the predictors are collinear.
pub fn fit_glm(x: &Matrix, y: &[f64], family: Family, confidence: f64) -> StatsResult<GlmFit> {
    let n = x.rows();
    let p = x.cols();
    let has_intercept = n > 0 && (0..n).all(|i| x[(i, 0)] == 1.0);
    let standardized = Standardized::new(x, has_intercept);
    if n != y.len() {
        return Err(invalid("X and Y lengths differ"));
    }
    if n <= p {
        return Err(not_enough("more observations than parameters are needed"));
    }
    if family == Family::Logistic && y.iter().any(|&v| v != 0.0 && v != 1.0) {
        return Err(invalid("logistic regression needs Y coded as 0 or 1"));
    }
    if family == Family::Poisson && y.iter().any(|&v| v < 0.0) {
        return Err(invalid("Poisson regression needs non-negative counts"));
    }
    let irls = Irls { x: &standardized.x, y, family };
    let ybar = y.iter().sum::<f64>() / n as f64;
    let mut beta = vec![0.0; p];
    // Start from the intercept-only solution when the first column is constant.
    if has_intercept {
        beta[0] = match family {
            Family::Logistic => (ybar / (1.0 - ybar)).ln(),
            Family::Poisson => ybar.max(1e-10).ln(),
        };
        if !beta[0].is_finite() {
            beta[0] = 0.0;
        }
    }
    let IrlsOutcome { mut beta, mut mu, iterations, converged } = irls.run(beta)?;
    // A coefficient at the level of rounding noise (below 1e-10 for a scaled predictor: an
    // effect of 1e-10 on the linear predictor for a typical change of the predictor) is zero.
    // The estimate is then exactly 0 (for a single predictor, when Σ(y − ȳ)(x − x̄) = 0), and
    // rounding noise must not order tied predictions or give a value to −β0/β1.
    let mut zeroed = false;
    for b in beta.iter_mut().skip(usize::from(has_intercept)) {
        if *b != 0.0 && b.abs() < 1e-10 {
            *b = 0.0;
            zeroed = true;
        }
    }
    if zeroed {
        mu = irls.means(&beta);
    }
    // Covariance of the estimates: inverse of X'WX at the final estimates.
    let cov_s = match irls.qr_step(&beta, &mu) {
        Some((_, inv)) => inv,
        None => irls.normal_equations(&beta, &mu).0.sym_pinv(),
    };
    let (beta, cov) = standardized.back_transform(&beta, &cov_s, has_intercept);
    let separation =
        family == Family::Logistic && mu.iter().any(|&m| !(1e-10..=1.0 - 1e-10).contains(&m));
    let inference = wald_inference(&beta, &cov, confidence);
    let ll = log_lik(family, y, &mu);
    // Null model: the intercept alone, or, without intercept, all coefficients zero (η = 0),
    // the only null model nested in a model without intercept.
    let (null_mu, df) = if has_intercept {
        (vec![ybar; n], (p - 1) as f64)
    } else {
        let m0 = match family {
            Family::Logistic => 0.5,
            Family::Poisson => 1.0,
        };
        (vec![m0; n], p as f64)
    };
    let ll0 = log_lik(family, y, &null_mu);
    let lrt_stat = 2.0 * (ll - ll0);
    let deviance = match family {
        Family::Logistic => -2.0 * ll,
        Family::Poisson => {
            2.0 * y
                .iter()
                .zip(&mu)
                .map(|(&y, &m)| if y > 0.0 { y * (y / m).ln() - (y - m) } else { m })
                .sum::<f64>()
        }
    };
    let k = p as f64;
    let nf = n as f64;
    Ok(GlmFit {
        family,
        coef: beta,
        se: inference.se,
        z: inference.z,
        p: inference.p,
        ci: inference.ci,
        exp_coef: inference.ratios,
        log_likelihood: ll,
        log_likelihood_null: ll0,
        deviance,
        lrt: (lrt_stat, df, if df > 0.0 { chi2_sf(lrt_stat, df) } else { f64::NAN }),
        aicc: -2.0 * ll + 2.0 * k + 2.0 * k * (k + 1.0) / (nf - k - 1.0),
        fitted: mu,
        n,
        iterations,
        converged,
        separation,
        covariance: (0..p).map(|i| (0..p).map(|j| cov[(i, j)]).collect()).collect(),
    })
}

/// The predictors centered (with an intercept) and scaled to a unit root mean square.
///
/// The model is fitted on these predictors: the same model, whose X'WX does not depend on the
/// offset or the scale of the data (X near 1e9, or of order 1e-8, made it singular). The
/// estimates and their covariance are transformed back exactly at the end.
pub(crate) struct Standardized {
    /// The design with its columns centered and scaled.
    pub(crate) x: Matrix,
    /// Value subtracted from each column (0 for the intercept, or without an intercept).
    pub(crate) center: Vec<f64>,
    /// Value each column is divided by.
    pub(crate) scale: Vec<f64>,
}

impl Standardized {
    /// Standardizes the columns of `x` (all but the intercept column).
    pub(crate) fn new(x: &Matrix, has_intercept: bool) -> Self {
        let n = x.rows();
        let p = x.cols();
        let mut center = vec![0.0; p];
        let mut scale = vec![1.0; p];
        for j in usize::from(has_intercept)..p {
            let col: Vec<f64> = (0..n).map(|i| x[(i, j)]).collect();
            if has_intercept {
                let c = col[0];
                center[j] = c + col.iter().map(|v| v - c).sum::<f64>() / n as f64;
            }
            let rms = (col.iter().map(|v| (v - center[j]).powi(2)).sum::<f64>() / n as f64).sqrt();
            if rms > 0.0 && rms.is_finite() {
                scale[j] = rms;
            }
        }
        let mut xs = Matrix::zeros(n, p);
        for i in 0..n {
            for j in 0..p {
                xs[(i, j)] = (x[(i, j)] - center[j]) / scale[j];
            }
        }
        Standardized { x: xs, center, scale }
    }

    /// Estimates and covariance of the original predictors from those of the standardized
    /// ones: β = T γ, Cov(β) = T Cov(γ) T'.
    pub(crate) fn back_transform(
        &self,
        gamma: &[f64],
        cov_s: &Matrix,
        has_intercept: bool,
    ) -> (Vec<f64>, Matrix) {
        let p = gamma.len();
        let mut t = Matrix::zeros(p, p);
        for j in 0..p {
            t[(j, j)] = 1.0 / self.scale[j];
            if has_intercept && j > 0 {
                t[(0, j)] = -self.center[j] / self.scale[j];
            }
        }
        let beta: Vec<f64> =
            (0..p).map(|a| (0..p).map(|b| t[(a, b)] * gamma[b]).sum::<f64>()).collect();
        let mut cov = Matrix::zeros(p, p);
        for a in 0..p {
            for b in 0..p {
                let mut s = 0.0;
                for c in 0..p {
                    for d in 0..p {
                        s += t[(a, c)] * cov_s[(c, d)] * t[(b, d)];
                    }
                }
                cov[(a, b)] = s;
            }
        }
        (beta, cov)
    }
}

/// Iteratively reweighted least squares for one design and response.
struct Irls<'a> {
    x: &'a Matrix,
    y: &'a [f64],
    family: Family,
}

/// Where the iterations of [`Irls::run`] stopped.
struct IrlsOutcome {
    beta: Vec<f64>,
    /// Fitted means at `beta`.
    mu: Vec<f64>,
    iterations: usize,
    converged: bool,
}

impl Irls<'_> {
    /// Fitted means (probabilities or expected counts) at the estimates `beta`.
    fn means(&self, beta: &[f64]) -> Vec<f64> {
        (0..self.x.rows())
            .map(|i| {
                let eta: f64 = self.x.row(i).iter().zip(beta).map(|(a, b)| a * b).sum();
                match self.family {
                    Family::Logistic => 1.0 / (1.0 + (-eta).exp()),
                    Family::Poisson => eta.min(700.0).exp(),
                }
            })
            .collect()
    }

    /// IRLS weights: the variance of each response at its mean.
    fn weights(&self, mu: &[f64]) -> Vec<f64> {
        mu.iter()
            .map(|&m| match self.family {
                Family::Logistic => (m * (1.0 - m)).max(1e-12),
                Family::Poisson => m.max(1e-12),
            })
            .collect()
    }

    /// X'WX and X'Wz, z being the working response, at the given estimates and means.
    fn normal_equations(&self, beta: &[f64], mu: &[f64]) -> (Matrix, Vec<f64>) {
        let (x, y) = (self.x, self.y);
        let (n, p) = (x.rows(), x.cols());
        let w = self.weights(mu);
        let mut xtwx = Matrix::zeros(p, p);
        let mut xtwz = vec![0.0; p];
        for i in 0..n {
            let r = x.row(i);
            let eta: f64 = r.iter().zip(beta).map(|(a, b)| a * b).sum();
            let z = eta + (y[i] - mu[i]) / w[i];
            for a in 0..p {
                xtwz[a] += r[a] * w[i] * z;
                for b in a..p {
                    xtwx[(a, b)] += r[a] * w[i] * r[b];
                }
            }
        }
        for a in 0..p {
            for b in 0..a {
                xtwx[(a, b)] = xtwx[(b, a)];
            }
        }
        (xtwx, xtwz)
    }

    /// Weighted least squares of the working response by Householder QR. X'WX is not formed:
    /// its condition number is the square of that of the weighted design, which made it
    /// singular for nearly collinear but estimable columns, as an interaction of a variable
    /// near 1e9. Returns the estimates and (X'WX)⁻¹, or `None` if the weighted columns are
    /// collinear.
    fn qr_step(&self, beta: &[f64], mu: &[f64]) -> Option<(Vec<f64>, Matrix)> {
        let (x, y) = (self.x, self.y);
        let w = self.weights(mu);
        let z: Vec<f64> = (0..x.rows())
            .map(|i| {
                let eta: f64 = x.row(i).iter().zip(beta).map(|(a, b)| a * b).sum();
                eta + (y[i] - mu[i]) / w[i]
            })
            .collect();
        let ls = crate::linalg::least_squares(x, &z, Some(&w)).ok()?;
        (ls.rank == x.cols()).then_some((ls.coef, ls.xtx_inv))
    }

    /// Deviance (−2 log-likelihood) at the fitted means `mu`.
    fn deviance(&self, mu: &[f64]) -> f64 {
        -2.0 * log_lik(self.family, self.y, mu)
    }

    /// Iterates from `beta` (Newton-Raphson for these canonical links), halving any step that
    /// would increase the deviance. Converged when the relative change of the deviance falls
    /// below 1e-10 and the estimates (scaled predictors) change by less than 1e-8: with
    /// separation, the deviance levels off while the estimates keep growing, which the second
    /// condition does not take for convergence.
    fn run(&self, mut beta: Vec<f64>) -> StatsResult<IrlsOutcome> {
        let mut mu = self.means(&beta);
        let mut dev = self.deviance(&mu);
        let mut converged = false;
        let mut full_rank = false;
        let mut iterations = 0;
        for it in 0..100 {
            iterations = it + 1;
            let mut next = if let Some((b, _)) = self.qr_step(&beta, &mu) {
                full_rank |= it == 0;
                b
            } else {
                // Weights crushed by separation can make the weighted columns look collinear:
                // the normal equations then take over, as before.
                let (xtwx, xtwz) = self.normal_equations(&beta, &mu);
                match xtwx.solve_spd(&xtwz).or_else(|_| xtwx.solve(&xtwz)) {
                    Ok(b) => b,
                    // The columns had full rank with the first weights: separation has crushed
                    // the weights since, and the estimates do not converge.
                    Err(_) if full_rank => break,
                    Err(_) => {
                        return Err(StatsError::Singular(
                            "design matrix is singular (collinear predictors?)".into(),
                        ));
                    }
                }
            };
            let mut mu_next = self.means(&next);
            let mut dev_next = self.deviance(&mu_next);
            let mut halvings = 0;
            while (dev_next.is_nan() || dev_next > dev + 1e-12 * (dev.abs() + 1.0)) && halvings < 30
            {
                for (b, old) in next.iter_mut().zip(&beta) {
                    *b = 0.5 * (*b + old);
                }
                mu_next = self.means(&next);
                dev_next = self.deviance(&mu_next);
                halvings += 1;
            }
            let change = (dev - dev_next).abs();
            let moved = next.iter().zip(&beta).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
            beta = next;
            mu = mu_next;
            dev = dev_next;
            if change < 1e-10 * (dev.abs() + 0.1) && moved < 1e-8 {
                converged = true;
                break;
            }
        }
        Ok(IrlsOutcome { beta, mu, iterations, converged })
    }
}

/// Largest gap between two predicted probabilities that are equal up to rounding.
const SAME_PROBABILITY: f64 = 1e-12;

/// The predicted probabilities, where those equal up to rounding take the same value.
///
/// The equations of the fit can give exactly the same probability to subjects whose predictors
/// differ; rounding would hide these ties from the ROC curve.
pub fn tied_probabilities(prob: &[f64]) -> Vec<f64> {
    let mut idx: Vec<usize> = (0..prob.len()).collect();
    idx.sort_by(|&a, &b| prob[a].total_cmp(&prob[b]));
    let mut tied = prob.to_vec();
    for pair in idx.windows(2) {
        if prob[pair[1]] - prob[pair[0]] <= SAME_PROBABILITY {
            tied[pair[1]] = tied[pair[0]];
        }
    }
    tied
}

/// Whether a predicted probability reaches the `cutoff`, up to rounding: the probability of a
/// group with one half of events is 0.5, which the fit can compute as 0.4999999999999999.
pub fn reaches_cutoff(prob: f64, cutoff: f64) -> bool {
    prob >= cutoff - SAME_PROBABILITY
}

/// Hosmer-Lemeshow goodness-of-fit test with `groups` groups of predicted probability.
/// Returns `(χ², df, P)`.
pub fn hosmer_lemeshow(y: &[f64], prob: &[f64], groups: usize) -> Option<(f64, f64, f64)> {
    let n = y.len();
    if n < groups * 2 || groups < 3 {
        return None;
    }
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_by(|&a, &b| prob[a].total_cmp(&prob[b]));
    // Groups of equal size by increasing predicted probability; with fewer distinct
    // predicted probabilities than groups, one group per distinct value (tied subjects are
    // never split). At least 3 groups are needed (DF = groups − 2).
    let tie = |k: usize| prob[idx[k]] - prob[idx[k - 1]] <= SAME_PROBABILITY;
    let distinct = 1 + (1..n).filter(|&k| !tie(k)).count();
    let bounds: Vec<(usize, usize)> = if distinct < groups {
        let mut v = Vec::new();
        let mut lo = 0;
        for k in 1..=n {
            if k == n || !tie(k) {
                v.push((lo, k));
                lo = k;
            }
        }
        v
    } else {
        (0..groups).map(|g| (g * n / groups, (g + 1) * n / groups)).collect()
    };
    if bounds.len() < 3 {
        return None;
    }
    let mut stat = 0.0;
    for &(lo, hi) in &bounds {
        let (mut obs, mut exp) = (0.0, 0.0);
        for &i in &idx[lo..hi] {
            obs += y[i];
            exp += prob[i];
        }
        let ng = (hi - lo) as f64;
        let denom = exp * (1.0 - exp / ng);
        if denom > 0.0 {
            stat += (obs - exp).powi(2) / denom;
        }
    }
    let df = (bounds.len() - 2) as f64;
    Some((stat, df, chi2_sf(stat, df)))
}

/// Builds a design matrix `[1, x]` for simple logistic regression.
pub fn design_with_intercept(columns: &[Vec<f64>]) -> Matrix {
    let n = columns.first().map_or(0, Vec::len);
    let mut rows = Vec::with_capacity(n);
    for i in 0..n {
        let mut r = vec![1.0];
        r.extend(columns.iter().map(|c| c[i]));
        rows.push(r);
    }
    Matrix::from_rows(&rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logistic_simple() {
        let x: Vec<f64> = (0..20).map(f64::from).collect();
        let y: Vec<f64> = x
            .iter()
            .map(|&v| {
                if v < 7.0 {
                    0.0
                } else if v > 12.0 || (v as i32) % 2 == 0 {
                    1.0
                } else {
                    0.0
                }
            })
            .collect();
        let fit =
            fit_glm(&design_with_intercept(std::slice::from_ref(&x)), &y, Family::Logistic, 0.95)
                .unwrap();
        assert!(fit.converged);
        assert!(fit.coef[1] > 0.0);
        assert!(fit.lrt.2 < 0.01);
        let (tjur, mcf, cs, nag) = fit.pseudo_r2(&y);
        assert!(tjur > 0.0 && mcf > 0.0 && cs > 0.0 && nag >= cs);
    }

    #[test]
    fn poisson_recovers_rate() {
        let x: Vec<f64> = (0..30).map(|i| i as f64 / 10.0).collect();
        let y: Vec<f64> = x.iter().map(|&v| (1.0 + 0.5 * v).exp().round()).collect();
        let fit = fit_glm(&design_with_intercept(&[x]), &y, Family::Poisson, 0.95).unwrap();
        assert!((fit.coef[1] - 0.5).abs() < 0.05, "{:?}", fit.coef);
    }

    /// Score equations of a fit: `Σ (y − μ) x_j = 0` for every column `j`.
    fn score_is_zero(x: &Matrix, y: &[f64], g: &GlmFit) -> bool {
        (0..x.cols()).all(|j| {
            let s: f64 = (0..y.len()).map(|i| (y[i] - g.fitted[i]) * x[(i, j)]).sum();
            let scale: f64 = (0..y.len()).map(|i| x[(i, j)].abs()).sum();
            s.abs() < 1e-7 * scale
        })
    }

    #[test]
    fn large_intercept_converges() {
        // X far from 0: the intercept is about −100 at the maximum of the likelihood.
        let xs: Vec<f64> = (400..420).map(f64::from).collect();
        let y = [0., 0., 0., 1., 0., 0., 1., 0., 1., 0., 1., 1., 0., 1., 1., 1., 0., 1., 1., 1.];
        let x = design_with_intercept(&[xs]);
        let g = fit_glm(&x, &y, Family::Logistic, 0.95).unwrap();
        assert!(g.converged && !g.separation);
        assert!(g.coef[0] < -50.0, "{:?}", g.coef);
        assert!(score_is_zero(&x, &y, &g));
    }

    #[test]
    fn offset_and_tiny_predictors_give_the_same_fit() {
        // The same data with X near 1e9, or X of order 1e-8: the slope, its standard error
        // and the deviance follow (X'WX of the raw predictor was singular).
        let d = [0.3, -1.2, 2.5, 0.8, -0.4, 1.9, -2.2, 0.1, 3.4, -0.9, 0.6, -1.7, 2.2, 0.0];
        let y = [1., 0., 1., 0., 0., 1., 0., 1., 1., 1., 0., 0., 1., 0.];
        let fit = |x: Vec<f64>| {
            fit_glm(&design_with_intercept(&[x]), &y, Family::Logistic, 0.95).unwrap()
        };
        let base = fit(d.to_vec());
        let xo: Vec<f64> = d.iter().map(|v| 1e9 + v).collect();
        // The same values minus 1e9 (exact subtraction): the reference of the offset fit.
        let shifted = fit(xo.iter().map(|v| v - 1e9).collect());
        let offset = fit(xo);
        let tiny = fit(d.iter().map(|v| v * 1e-8).collect());
        let rel = |a: f64, b: f64| (a - b).abs() / b.abs();
        assert!(
            rel(offset.coef[1], shifted.coef[1]) < 1e-9,
            "{} vs {}",
            offset.coef[1],
            shifted.coef[1]
        );
        assert!(rel(offset.se[1], shifted.se[1]) < 1e-9);
        assert!(rel(offset.deviance, shifted.deviance) < 1e-12);
        assert!(rel(tiny.coef[1] * 1e-8, base.coef[1]) < 1e-9);
        assert!(rel(tiny.se[1] * 1e-8, base.se[1]) < 1e-9);
        assert!(rel(tiny.coef[0], base.coef[0]) < 1e-9);
    }

    #[test]
    fn nearly_collinear_but_estimable_columns() {
        // An interaction of a variable near 1e8 with a binary one: the column x·t is nearly
        // collinear with t (condition number ~1e8), X'WX was singular; the model is the same
        // as with x − 1e8 (exact subtraction), whose deviance it must give.
        let d =
            [0.3, -1.2, 2.5, 0.8, -0.4, 1.9, -2.2, 0.1, 3.4, -0.9, 0.6, -1.7, 2.2, 0.0, 1.1, -0.6];
        let t = [1., 0., 1., 1., 0., 0., 1., 0., 1., 1., 0., 0., 1., 0., 1., 0.];
        let y = [1., 0., 1., 0., 0., 1., 0., 1., 1., 1., 0., 0., 1., 0., 1., 1.];
        let design = |x: &[f64]| {
            Matrix::from_rows(
                &(0..x.len()).map(|i| vec![1.0, x[i], t[i], x[i] * t[i]]).collect::<Vec<_>>(),
            )
        };
        let big: Vec<f64> = d.iter().map(|v| 1e8 + v).collect();
        let small: Vec<f64> = big.iter().map(|v| v - 1e8).collect();
        let a = fit_glm(&design(&big), &y, Family::Logistic, 0.95).unwrap();
        let b = fit_glm(&design(&small), &y, Family::Logistic, 0.95).unwrap();
        assert!(
            (a.deviance - b.deviance).abs() < 1e-9 * b.deviance,
            "{} vs {}",
            a.deviance,
            b.deviance
        );
        assert!((a.coef[3] - b.coef[3]).abs() < 1e-6 * b.coef[3].abs().max(1.0));
    }

    #[test]
    fn quasi_separation_is_reported() {
        // One point alone at the largest X, with Y = 1: the slope grows without bound while
        // the deviance levels off (it used to stop there, without a warning).
        let mut x = vec![48.0; 24];
        x[16] = 49.0;
        let y = [
            0., 0., 1., 0., 0., 1., 1., 1., 1., 1., 0., 1., 1., 0., 0., 0., 1., 0., 0., 0., 1., 0.,
            0., 0.,
        ];
        let g = fit_glm(&design_with_intercept(&[x]), &y, Family::Logistic, 0.95).unwrap();
        assert!(g.separation || !g.converged);
    }

    #[test]
    fn slope_of_zero_is_exact() {
        // Σ(y − ȳ)(x − x̄) = 0: the estimate of the slope is 0, the predictions all equal.
        let x = [1.0, 2.0, 3.0, 4.0, 1.0, 2.0, 3.0, 4.0];
        let y = [0., 1., 0., 1., 1., 0., 1., 0.];
        let g = fit_glm(&design_with_intercept(&[x.to_vec()]), &y, Family::Logistic, 0.95).unwrap();
        assert_eq!(g.coef[1], 0.0);
        assert!(g.fitted.iter().all(|&m| m == g.fitted[0]));
    }

    #[test]
    fn separation_of_counts_is_not_taken_for_collinearity() {
        // Four treated subjects and four coefficients of their own, one count of 0: its fitted
        // mean tends to 0, and the weighted columns end up looking collinear.
        let y = [2., 6., 1., 1., 3., 1., 2., 2., 2., 7., 4., 4., 0., 6., 2.];
        let age = [
            54.5419, 41.0216, 50.4282, 64.9131, 58.5148, 63.1937, 54.2664, 52.1667, 49.7674,
            42.4822, 48.3148, 58.1264, 37.902, 47.5528, 49.6288,
        ];
        let weight = [
            84.9067, 57.8885, 85.6989, 84.9213, 72.4952, 62.6841, 66.7244, 73.1103, 77.0213,
            63.1062, 68.1756, 60.2825, 66.9502, 72.7252, 68.7193,
        ];
        let treated = [0., 0., 0., 0., 0., 0., 0., 1., 0., 0., 1., 0., 1., 0., 1.];
        let dose =
            [6.2, 9.06, 9.9, 7.52, 3.1, 0.97, 2.49, 4.92, 4.71, 2.44, 2.69, 1.23, 6.91, 4.32, 1.1];
        let times = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(u, v)| u * v).collect::<Vec<_>>();
        let aw = times(&age, &weight);
        let x = design_with_intercept(&[
            age.to_vec(),
            weight.to_vec(),
            treated.to_vec(),
            dose.to_vec(),
            aw.clone(),
            times(&age, &treated),
            times(&weight, &treated),
            times(&aw, &treated),
        ]);
        let g = fit_glm(&x, &y, Family::Poisson, 0.95).unwrap();
        assert!(g.separation || !g.converged);
        // A truly collinear column is still refused.
        let x = design_with_intercept(&[age.to_vec(), times(&age, &[2.0; 15])]);
        assert!(fit_glm(&x, &y, Family::Poisson, 0.95).is_err());
    }

    #[test]
    fn separation_is_reported() {
        let xs: Vec<f64> = (1..=10).map(f64::from).collect();
        let y = [0., 0., 0., 0., 0., 1., 1., 1., 1., 1.];
        let g = fit_glm(&design_with_intercept(&[xs]), &y, Family::Logistic, 0.95).unwrap();
        assert!(g.separation);
    }

    #[test]
    fn null_model_without_intercept() {
        // Poisson without intercept: the null model is μ = 1 (η = 0), with p degrees of freedom.
        let x = Matrix::from_rows(&[vec![1.0], vec![2.0], vec![3.0], vec![4.0], vec![5.0]]);
        let y = [2.0, 3.0, 6.0, 7.0, 12.0];
        let g = fit_glm(&x, &y, Family::Poisson, 0.95).unwrap();
        assert_eq!(g.lrt.1, 1.0);
        let ll0: f64 = y.iter().map(|&v| -1.0 - crate::special::ln_gamma(v + 1.0)).sum();
        assert!((g.log_likelihood_null - ll0).abs() < 1e-9);
        assert!(score_is_zero(&x, &y, &g));
    }

    #[test]
    fn probabilities_equal_up_to_rounding() {
        let third = 1.0 / 3.0;
        let prob = [0.7, third + 2e-16, 0.2, third, third + 3e-13, 0.7 + 1e-11];
        assert_eq!(tied_probabilities(&prob), [0.7, third, 0.2, third, third, 0.7 + 1e-11]);
        assert!(reaches_cutoff(0.5 - 2e-16, 0.5) && reaches_cutoff(0.5, 0.5));
        assert!(!reaches_cutoff(0.5 - 1e-9, 0.5));
    }

    #[test]
    fn hosmer_lemeshow_needs_three_groups() {
        let y = [0., 1., 0., 1., 0., 1., 1., 0., 1., 1., 0., 1., 0., 1., 1., 0., 1., 0., 1., 1.];
        let two: Vec<f64> = (0..20).map(|i| if i < 10 { 0.4 } else { 0.6 }).collect();
        assert!(hosmer_lemeshow(&y, &two, 10).is_none());
        let four: Vec<f64> = (0..20).map(|i| 0.2 + 0.2 * f64::from(i / 5)).collect();
        assert_eq!(hosmer_lemeshow(&y, &four, 10).unwrap().1, 2.0);
    }
}
