//! Negative binomial (NB2) regression for overdispersed counts, fitted by alternating
//! iteratively reweighted least squares and maximum-likelihood estimation of the dispersion
//! parameter `θ` (matching `MASS::glm.nb`, where `Var(Y) = μ + μ² / θ`).

use crate::Interval;
use crate::dist::chi2_sf;
use crate::error::{StatsResult, invalid, not_enough};
use crate::linalg::Matrix;
use crate::logistic::{Family, Standardized, fit_glm};
use crate::special::{digamma, ln_gamma, trigamma};
use crate::wald::wald_inference;
use serde::{Deserialize, Serialize};

/// Upper cap for the dispersion parameter `θ` before treating the fit as on the Poisson
/// boundary (`θ → ∞`, i.e. no overdispersion).
const THETA_MAX: f64 = 1e6;
/// Lower cap for `θ` to prevent numerical collapse.
const THETA_MIN: f64 = 1e-6;

/// Result of a negative binomial (NB2) regression fit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NegBinFit {
    /// Regression coefficients (on the log-mean scale).
    pub coef: Vec<f64>,
    /// Asymptotic standard errors from `(X' W X)⁻¹`.
    pub se: Vec<f64>,
    /// Wald z statistics.
    pub z: Vec<f64>,
    /// Two-tailed Wald P values.
    pub p: Vec<f64>,
    /// Confidence intervals of the coefficients.
    pub ci: Vec<Interval>,
    /// Rate ratios `exp(β)` with their confidence intervals.
    pub exp_coef: Vec<(f64, Interval)>,
    /// Maximum-likelihood dispersion parameter `θ` (`Var(Y) = μ + μ² / θ`).
    pub theta: f64,
    /// Asymptotic standard error of `θ` from observed Fisher information `I(θ)^(-1/2)`.
    pub se_theta: f64,
    /// Overdispersion parameter `α = 1 / θ` (`Var(Y) = μ + α μ²`).
    pub alpha: f64,
    /// Maximized NB2 log-likelihood.
    pub log_likelihood: f64,
    /// Null NB2 model log-likelihood (intercept-only, or `μ = 1` without intercept).
    pub log_likelihood_null: f64,
    /// Residual NB2 deviance at `θ`.
    pub deviance: f64,
    /// Likelihood ratio test vs the null NB2 model: `(χ², df, P)`.
    pub lrt: (f64, f64, f64),
    /// Boundary likelihood ratio test of overdispersion vs Poisson (`H0: 1/θ = 0`): `(χ², P)`.
    /// Uses the 50:50 mixture `0.5 · P(χ²_1 ≥ stat)` (Self & Liang, 1987).
    pub lrt_poisson: (f64, f64),
    /// Corrected Akaike information criterion (`k = p + 1` including `θ`).
    pub aicc: f64,
    /// Fitted expected counts `μ = exp(X β)`.
    pub fitted: Vec<f64>,
    /// Number of observations.
    pub n: usize,
    /// Outer alternation iterations performed.
    pub iterations: usize,
    /// Whether the fit reached a finite maximum of the likelihood (no separation, `θ` below the
    /// Poisson boundary).
    pub converged: bool,
    /// Whether `θ` hit the upper Poisson boundary (no evidence of overdispersion).
    pub poisson_boundary: bool,
}

/// `f(y + θ) − f(θ)` for a function whose increment `f(x + 1) − f(x)` is `step(x)`: the sum of
/// the increments, without cancellation when `θ` is large, or the difference for a large count.
fn increment(y: f64, theta: f64, f: fn(f64) -> f64, step: fn(f64) -> f64) -> f64 {
    if y <= 100.0 && y.fract() == 0.0 {
        (0..y as usize).map(|k| step(theta + k as f64)).sum()
    } else {
        f(y + theta) - f(theta)
    }
}

/// NB2 log-likelihood `ℓ(μ, θ)` for counts `y` and fitted means `mu`.
pub fn negbin_log_lik(y: &[f64], mu: &[f64], theta: f64) -> f64 {
    y.iter()
        .zip(mu)
        .map(|(&yi, &mi)| {
            let m = mi.max(1e-300);
            let base = -theta * (m / theta).ln_1p();
            if yi == 0.0 {
                base
            } else {
                increment(yi, theta, ln_gamma, f64::ln) - ln_gamma(yi + 1.0)
                    + yi * (m / (m + theta)).ln()
                    + base
            }
        })
        .sum()
}

/// NB2 residual deviance at fixed `θ`.
fn negbin_deviance(y: &[f64], mu: &[f64], theta: f64) -> f64 {
    2.0 * y
        .iter()
        .zip(mu)
        .map(|(&yi, &mi)| {
            let m = mi.max(1e-300);
            let t2 = (yi + theta) * ((yi - m) / (m + theta)).ln_1p();
            if yi > 0.0 { yi * (yi / m).ln() - t2 } else { -t2 }
        })
        .sum::<f64>()
}

/// Score `∂ℓ/∂θ` and observed information `−∂²ℓ/∂θ²` at fixed `mu`.
fn theta_score_info(y: &[f64], mu: &[f64], theta: f64) -> (f64, f64) {
    let mut score = 0.0;
    let mut info = 0.0;
    for (&yi, &mi) in y.iter().zip(mu) {
        let m = mi.max(1e-300);
        let mt = m + theta;
        score += increment(yi, theta, digamma, f64::recip) - (m / theta).ln_1p() + (m - yi) / mt;
        info -= increment(yi, theta, trigamma, |x| -1.0 / (x * x));
        info += (m - yi) / (mt * mt) - m / (theta * mt);
    }
    (score, info)
}

/// Estimates `θ` by maximum likelihood given fixed means `mu` (as `MASS::theta.ml` does), from
/// `start` or the method of moments. Returns `θ` and whether the counts show no
/// overdispersion: the likelihood still increases at [`THETA_MAX`], the value then returned.
fn estimate_theta(y: &[f64], mu: &[f64], start: Option<f64>) -> (f64, bool) {
    if theta_score_info(y, mu, THETA_MAX).0 > 0.0 {
        return (THETA_MAX, true);
    }
    let mut theta = start.unwrap_or_else(|| {
        let s: f64 = y.iter().zip(mu).map(|(&yi, &mi)| (yi / mi.max(1e-12) - 1.0).powi(2)).sum();
        if s > 0.0 && s.is_finite() { (y.len() as f64 / s).clamp(0.1, 1e4) } else { 1e4 }
    });
    let mut ll = negbin_log_lik(y, mu, theta);
    for _ in 0..80 {
        let (score, info) = theta_score_info(y, mu, theta);
        // Newton step, or a step uphill where the likelihood is not concave; halved as long as
        // it would decrease the likelihood.
        let mut step = if info > 0.0 { score / info } else { 0.5 * theta * score.signum() };
        let mut accepted = None;
        for _ in 0..30 {
            let candidate = (theta + step).clamp(THETA_MIN, THETA_MAX);
            let candidate_ll = negbin_log_lik(y, mu, candidate);
            if candidate_ll >= ll - 1e-13 * ll.abs().max(1.0) {
                accepted = Some((candidate, candidate_ll));
                break;
            }
            step *= 0.5;
        }
        let Some((next, next_ll)) = accepted else { break };
        let change = (next - theta).abs();
        (theta, ll) = (next, next_ll);
        if change < 1e-11 * theta {
            break;
        }
    }
    (theta, false)
}

/// Fitted means `exp(X β)` clamped to avoid overflow.
fn nb_means(x: &Matrix, beta: &[f64]) -> Vec<f64> {
    (0..x.rows())
        .map(|i| {
            let eta: f64 = x.row(i).iter().zip(beta).map(|(a, b)| a * b).sum();
            eta.clamp(-700.0, 700.0).exp()
        })
        .collect()
}

/// One weighted-QR Fisher scoring step for NB2 at fixed `θ`, returning `(new_beta, (X'WX)⁻¹)`.
fn nb_qr_step(
    x: &Matrix,
    y: &[f64],
    beta: &[f64],
    mu: &[f64],
    theta: f64,
) -> Option<(Vec<f64>, Matrix)> {
    let n = x.rows();
    let mut w = Vec::with_capacity(n);
    let mut z = Vec::with_capacity(n);
    for i in 0..n {
        let m = mu[i].max(1e-12);
        w.push((theta * m / (theta + m)).max(1e-12));
        let eta: f64 = x.row(i).iter().zip(beta).map(|(u, v)| u * v).sum();
        z.push(eta + (y[i] - mu[i]) / m);
    }
    let ls = crate::linalg::least_squares(x, &z, Some(&w)).ok()?;
    (ls.rank == x.cols()).then_some((ls.coef, ls.xtx_inv))
}

/// Iteratively reweighted least squares at fixed `θ`, from `beta`: the estimates and the
/// fitted means. Any step that would increase the deviance is halved.
fn nb_irls(x: &Matrix, y: &[f64], mut beta: Vec<f64>, theta: f64) -> (Vec<f64>, Vec<f64>) {
    let mut mu = nb_means(x, &beta);
    let mut dev = negbin_deviance(y, &mu, theta);
    for _ in 0..100 {
        // Weights crushed by separation make the weighted columns collinear: nothing to gain.
        let Some((target, _)) = nb_qr_step(x, y, &beta, &mu, theta) else { break };
        let mut step = 1.0;
        let mut accepted = None;
        for _ in 0..25 {
            let next: Vec<f64> =
                beta.iter().zip(&target).map(|(&b, &c)| b + step * (c - b)).collect();
            let next_mu = nb_means(x, &next);
            let next_dev = negbin_deviance(y, &next_mu, theta);
            if next_dev <= dev + 1e-10 * (dev.abs() + 1.0) {
                accepted = Some((next, next_mu, next_dev));
                break;
            }
            step *= 0.5;
        }
        let Some((next, next_mu, next_dev)) = accepted else { break };
        let moved = next
            .iter()
            .zip(&beta)
            .map(|(a, b)| (a - b).abs() / (b.abs() + 1.0))
            .fold(0.0, f64::max);
        let change = (next_dev - dev).abs();
        (beta, mu, dev) = (next, next_mu, next_dev);
        if change < 1e-10 * (dev.abs() + 0.1) && moved < 1e-8 {
            break;
        }
    }
    (beta, mu)
}

/// Joint Newton-Raphson on the coefficients and `ln θ`, from estimates already close to the
/// maximum (the alternation of the two steps).
///
/// The alternation only converges linearly, slowly when the likelihood is flat in `θ` (few
/// counts, or little overdispersion): it stalls before the maximum. This step uses the whole
/// observed information matrix, with its cross terms, and reaches full precision. Returns
/// whether it converged; `θ` has left its limits otherwise, or the estimates have no finite value.
fn joint_newton(x: &Matrix, y: &[f64], gamma: &mut Vec<f64>, theta: &mut f64) -> bool {
    let p = gamma.len();
    let mut mu = nb_means(x, gamma);
    let mut ll = negbin_log_lik(y, &mu, *theta);
    for _ in 0..50 {
        // Gradient and observed information in (γ, ln θ).
        let th = *theta;
        let mut gradient = vec![0.0; p + 1];
        let mut info = Matrix::zeros(p + 1, p + 1);
        for (i, (&yi, &m)) in y.iter().zip(&mu).enumerate() {
            let mt = m + th;
            let d_eta = th * (yi - m) / mt;
            let w = th * m * (yi + th) / (mt * mt);
            let cross = -th * (yi - m) * m / (mt * mt);
            for (a, &xa) in x.row(i).iter().enumerate() {
                gradient[a] += xa * d_eta;
                info[(a, p)] += xa * cross;
                for (b, &xb) in x.row(i).iter().enumerate() {
                    info[(a, b)] += xa * w * xb;
                }
            }
        }
        let (score, information) = theta_score_info(y, &mu, th);
        gradient[p] = th * score;
        info[(p, p)] = th * th * information - th * score;
        for a in 0..p {
            info[(p, a)] = info[(a, p)];
        }
        // Far from the maximum, the likelihood may not be concave in θ: θ alone then moves uphill.
        let step = info.solve_spd(&gradient).unwrap_or_else(|_| {
            let mut uphill = vec![0.0; p + 1];
            uphill[p] = gradient[p].signum();
            uphill
        });
        let moved = step
            .iter()
            .zip(gamma.iter().chain([&0.0]))
            .map(|(d, g)| d.abs() / (g.abs() + 1.0))
            .fold(0.0, f64::max);
        if !moved.is_finite() {
            return false;
        }
        let mut t = 1.0;
        let accepted = (0..30).any(|_| {
            let next: Vec<f64> = gamma.iter().zip(&step).map(|(g, d)| g + t * d).collect();
            let next_theta = (th.ln() + t * step[p]).exp();
            let next_mu = nb_means(x, &next);
            let next_ll = negbin_log_lik(y, &next_mu, next_theta);
            let better = next_ll >= ll - 1e-12 * (ll.abs() + 1.0);
            if better {
                (*gamma, *theta, mu, ll) = (next, next_theta, next_mu, next_ll);
            }
            t *= 0.5;
            better
        });
        if !accepted || !(THETA_MIN..=THETA_MAX).contains(theta) {
            return false;
        }
        if moved < 1e-9 {
            return true;
        }
    }
    false
}

/// Fits a negative binomial (NB2) generalized linear model with log link (`Var(Y) = μ + μ²/θ`).
///
/// `x` must contain the intercept column (`1.0` in column 0) if an intercept is wanted.
///
/// # Errors
///
/// Returns `InvalidArgument` when `x` and `y` differ in length or Y is not made of counts,
/// `NotEnoughData` when `n <= p`, and `Singular` when predictors are collinear.
pub fn fit_negbin(x: &Matrix, y: &[f64], confidence: f64) -> StatsResult<NegBinFit> {
    let (n, p) = (x.rows(), x.cols());
    if n != y.len() {
        return Err(invalid("X and Y lengths differ"));
    }
    if n <= p {
        return Err(not_enough("more observations than parameters are needed"));
    }
    if y.iter().any(|&v| !v.is_finite() || v < 0.0 || v.fract() != 0.0) {
        return Err(invalid("negative binomial regression needs counts (whole numbers from 0)"));
    }
    let has_intercept = n > 0 && (0..n).all(|i| x[(i, 0)] == 1.0);
    let pois = fit_glm(x, y, Family::Poisson, confidence)?;
    let standardized = Standardized::new(x, has_intercept);
    // Transform Poisson starting coefficients into the standardized coordinate system.
    let mut gamma = vec![0.0; p];
    for j in 0..p {
        gamma[j] = pois.coef[j] * standardized.scale[j];
    }
    if has_intercept {
        for j in 1..p {
            gamma[0] += pois.coef[j] * standardized.center[j];
        }
    }
    let xs = &standardized.x;
    let mut mu = nb_means(xs, &gamma);
    let (mut theta, mut boundary) = estimate_theta(y, &mu, None);
    let mut ll = negbin_log_lik(y, &mu, theta);
    let mut iterations = 0usize;
    while !boundary && iterations < 50 {
        iterations += 1;
        (gamma, mu) = nb_irls(xs, y, gamma, theta);
        (theta, boundary) = estimate_theta(y, &mu, Some(theta));
        let previous = ll;
        ll = negbin_log_lik(y, &mu, theta);
        if (ll - previous).abs() < 1e-8 * (ll.abs() + 1.0) {
            break;
        }
    }
    // A finite estimate exists for the same designs and zero counts as in Poisson regression,
    // whose coefficients did not settle in case of separation.
    let converged = !boundary && pois.converged && joint_newton(xs, y, &mut gamma, &mut theta);
    if theta > THETA_MAX {
        (theta, boundary) = (THETA_MAX, true);
    }
    mu = nb_means(xs, &gamma);
    ll = negbin_log_lik(y, &mu, theta);
    let information = theta_score_info(y, &mu, theta).1;
    let se_theta = if information > 0.0 { 1.0 / information.sqrt() } else { f64::NAN };
    let cov_s = nb_qr_step(xs, y, &gamma, &mu, theta)
        .map_or_else(|| Matrix::from_rows(&vec![vec![f64::NAN; p]; p]), |(_, inverse)| inverse);
    let (beta, cov) = standardized.back_transform(&gamma, &cov_s, has_intercept);
    let inference = wald_inference(&beta, &cov, confidence);
    // Null NB2 model: intercept-only (μ = ybar) or μ = 1 without intercept, with its own MLE θ₀.
    let ybar = y.iter().sum::<f64>() / n as f64;
    let (null_mu, df_null) = if has_intercept {
        (vec![ybar.max(1e-300); n], (p - 1) as f64)
    } else {
        (vec![1.0; n], p as f64)
    };
    let (theta0, b0) = estimate_theta(y, &null_mu, None);
    let ll0 = if b0 {
        // On the Poisson boundary, the exact null limit is the Poisson log-likelihood.
        y.iter()
            .zip(&null_mu)
            .map(|(&yi, &mi)| yi * mi.max(1e-300).ln() - mi - ln_gamma(yi + 1.0))
            .sum()
    } else {
        negbin_log_lik(y, &null_mu, theta0)
    };
    let lrt_stat = (2.0 * (ll - ll0)).max(0.0);
    let lrt_p = if df_null > 0.0 { chi2_sf(lrt_stat, df_null) } else { f64::NAN };
    let lrt_pois_stat = (2.0 * (ll - pois.log_likelihood)).max(0.0);
    let lrt_pois_p = if lrt_pois_stat > 0.0 { 0.5 * chi2_sf(lrt_pois_stat, 1.0) } else { 1.0 };
    let deviance = negbin_deviance(y, &mu, theta);
    let k = (p + 1) as f64;
    let nf = n as f64;
    let aicc = if nf > k + 1.0 {
        -2.0 * ll + 2.0 * k + 2.0 * k * (k + 1.0) / (nf - k - 1.0)
    } else {
        f64::NAN
    };
    Ok(NegBinFit {
        coef: beta,
        se: inference.se,
        z: inference.z,
        p: inference.p,
        ci: inference.ci,
        exp_coef: inference.ratios,
        theta,
        se_theta,
        alpha: 1.0 / theta,
        log_likelihood: ll,
        log_likelihood_null: ll0,
        deviance,
        lrt: (lrt_stat, df_null, lrt_p),
        lrt_poisson: (lrt_pois_stat, lrt_pois_p),
        aicc,
        fitted: mu,
        n,
        iterations,
        converged,
        poisson_boundary: boundary,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logistic::design_with_intercept;

    // 60 simulated counts Y (R, set.seed(42)) with two predictors.
    const X1: [f64; 60] = [
        1.37095844714667,
        -0.564698171396089,
        0.363128411337339,
        0.63286260496104,
        0.404268323140999,
        -0.106124516091484,
        1.51152199743894,
        -0.0946590384130976,
        2.01842371387704,
        -0.062714099052421,
        1.30486965422349,
        2.28664539270111,
        -1.38886070111234,
        -0.278788766817371,
        -0.133321336393658,
        0.635950398070074,
        -0.284252921416072,
        -2.65645542090478,
        -2.44046692857552,
        1.32011334573019,
        -0.306638594078475,
        -1.78130843398,
        -0.171917355759621,
        1.2146746991726,
        1.89519346126402,
        -0.430469131606236,
        -0.257269382756013,
        -1.76316308519963,
        0.46009735482925,
        -0.639994873308857,
        0.455450120780876,
        0.704837338909873,
        1.0351035215564,
        -0.60892637835398,
        0.504955120319784,
        -1.7170086776273,
        -0.784459011258283,
        -0.850907591426612,
        -2.41420764501083,
        0.0361226105579415,
        0.205998597779035,
        -0.361057298483956,
        0.758163240417811,
        -0.726704827227616,
        -1.36828103865458,
        0.432818026853191,
        -0.811393183892174,
        1.44410125629392,
        -0.431446197562564,
        0.655647876953912,
        0.32192527031797,
        -0.783838938239209,
        1.57572751621095,
        0.642899305532946,
        0.0897606506704728,
        0.276550746809853,
        0.679288823309614,
        0.0898328889408346,
        -2.99309007567568,
        0.284882948653802,
    ];
    const X2: [f64; 60] = [
        -0.367234636895922,
        0.185230558632744,
        0.581823734525808,
        1.39973683447926,
        -0.727292060246078,
        1.30254263235081,
        0.335848120284998,
        1.03850609731237,
        0.92072856737569,
        0.720878161174099,
        0.509295902939095,
        -0.658010202636535,
        1.40421599945388,
        0.850043472546662,
        0.491042177822303,
        0.715808057044699,
        0.228661467827029,
        0.892004681845695,
        -0.585478402023306,
        0.172688081421562,
        0.264709392900936,
        -0.562939081437311,
        1.07246273923928,
        -0.427278942701988,
        -0.773353407731564,
        0.409401839637268,
        0.678803582811433,
        1.71425919529728,
        0.140278218109242,
        -1.4974266586546,
        0.220600818084587,
        -0.351396187718889,
        0.696862616462849,
        0.181160027413792,
        0.531846061396603,
        0.125730221077842,
        -0.252855068115091,
        1.54694922905582,
        -0.252437781512967,
        1.15893291993748,
        0.24497009128545,
        -0.453497173462763,
        -0.233544946134935,
        -0.265145056775405,
        -0.630754980330594,
        -0.175525891867874,
        0.534372665173717,
        -0.0250925504691079,
        0.896606620188164,
        0.642241313763218,
        0.597313085432814,
        -2.18396675803402,
        0.240817257825457,
        -0.259355413283155,
        0.215926466524271,
        0.379639482725777,
        -0.502323453240207,
        -0.333207384245053,
        -1.01857538314842,
        -1.07179122608956,
    ];
    const Y: [f64; 60] = [
        12.0, 2.0, 2.0, 1.0, 6.0, 3.0, 7.0, 1.0, 6.0, 1.0, 11.0, 24.0, 0.0, 2.0, 4.0, 4.0, 0.0,
        0.0, 0.0, 6.0, 2.0, 0.0, 2.0, 15.0, 19.0, 2.0, 3.0, 1.0, 1.0, 4.0, 2.0, 15.0, 9.0, 1.0,
        5.0, 0.0, 0.0, 2.0, 0.0, 2.0, 1.0, 1.0, 5.0, 3.0, 2.0, 6.0, 1.0, 15.0, 1.0, 3.0, 3.0, 2.0,
        17.0, 3.0, 1.0, 1.0, 4.0, 1.0, 0.0, 2.0,
    ];

    /// Equality to the digits printed by R.
    fn close(value: f64, reference: f64) {
        assert!((value / reference - 1.0).abs() < 1e-9, "{value} instead of {reference}");
    }

    #[test]
    fn negbin_matches_mass_glm_nb() {
        // The values are those of validation/r/reference.R
        // (MASS::glm.nb completed by nlminb), which MASS::glm.nb(y ~ x1 + x2) gives to 5 digits.
        let x = design_with_intercept(&[X1.to_vec(), X2.to_vec()]);
        let fit = fit_negbin(&x, &Y, 0.95).unwrap();
        assert!(fit.converged && !fit.poisson_boundary);
        close(fit.theta, 14.836_985_078_8);
        close(fit.se_theta, 11.539_610_021_6);
        close(fit.log_likelihood, -111.424_919_731);
        close(fit.deviance, 55.128_902_452);
        close(fit.aicc, 231.577_112_19);
        close(fit.lrt.0, 81.244_982_407_5);
        close(fit.lrt.2, 2.279_692_282_74e-18);
        close(fit.lrt_poisson.0, 2.874_897_388_15);
        close(fit.lrt_poisson.1, 0.044_985_354_833);
        for (b, r) in
            fit.coef.iter().zip([0.953_459_492_508, 0.963_169_395_257, -0.326_629_438_508])
        {
            close(*b, r);
        }
        for (se, r) in
            fit.se.iter().zip([0.102_320_751_353, 0.086_003_198_809_7, 0.117_432_793_828])
        {
            close(*se, r);
        }
    }

    #[test]
    fn finds_the_maximum_where_glm_nb_oscillates() {
        // Mostly zeros and one large count. MASS::glm.nb, which does not shorten its steps,
        // stops at θ = 133440 with a log-likelihood of -109.1; nlminb in R finds -25.49.
        let y = [0.0, 58.0, 0.0, 0.0, 0.0, 0.0, 11.0, 0.0, 0.0, 2.0, 4.0, 3.0];
        let x = design_with_intercept(&[(1..=12).map(f64::from).collect()]);
        let fit = fit_negbin(&x, &y, 0.95).unwrap();
        assert!(fit.converged);
        close(fit.theta, 0.165_946_016_718);
        close(fit.se_theta, 0.092_376_294_986_2);
        close(fit.log_likelihood, -25.492_325_950_7);
        close(fit.coef[0], 2.846_264_049_61);
        close(fit.coef[1], -0.194_499_698_341);
        close(fit.se[1], 0.210_184_420_878);
    }

    #[test]
    fn counts_less_variable_than_poisson_are_at_the_boundary() {
        let y = [3.0, 4.0, 3.0, 5.0, 4.0, 4.0, 5.0, 4.0, 5.0, 5.0];
        let x = design_with_intercept(&[(1..=10).map(f64::from).collect()]);
        let fit = fit_negbin(&x, &y, 0.95).unwrap();
        assert!(fit.poisson_boundary && !fit.converged);
        // The estimates are then those of the Poisson regression, without overdispersion.
        let poisson = fit_glm(&x, &y, Family::Poisson, 0.95).unwrap();
        assert!((fit.coef[1] - poisson.coef[1]).abs() < 1e-6);
        assert!(fit.lrt_poisson.0 < 1e-4 && fit.lrt_poisson.1 > 0.49);
    }

    #[test]
    fn a_very_small_overdispersion_still_has_a_finite_estimate() {
        // The likelihood gains only 5e-5 over the Poisson model, at a θ far from the one that
        // suits the Poisson means (R: nlminb, then Newton steps).
        let y = [4.0, 2.0, 2.0, 3.0, 9.0, 10.0, 5.0, 7.0, 1.0, 1.0, 11.0, 3.0, 9.0];
        let age = [
            40.5278, 58.1588, 55.0256, 57.9898, 51.9879, 42.9192, 46.774, 33.7497, 49.605, 46.9054,
            32.2738, 59.2558, 46.8093,
        ];
        let is = |name: char| -> Vec<f64> {
            "BCCBBBCABCBBA".chars().map(|g| f64::from(u8::from(g == name))).collect()
        };
        let by_age = |group: &[f64]| group.iter().zip(&age).map(|(g, a)| g * a).collect();
        let (b, c) = (is('B'), is('C'));
        let (age_b, age_c) = (by_age(&b), by_age(&c));
        let x = design_with_intercept(&[age.to_vec(), b, c, age_b, age_c]);
        let fit = fit_negbin(&x, &y, 0.95).unwrap();
        assert!(fit.converged && !fit.poisson_boundary);
        assert!((fit.theta / 1_068.752_086_637_5 - 1.0).abs() < 1e-6, "{}", fit.theta);
        assert!((fit.coef[0] / 1.296_442_588_015_76 - 1.0).abs() < 1e-7, "{}", fit.coef[0]);
        assert!((fit.se[0] / 1.611_094_250_353_96 - 1.0).abs() < 1e-7, "{}", fit.se[0]);
    }

    #[test]
    fn a_group_without_any_event_has_no_finite_estimate() {
        // All the counts of the second group are 0: its coefficient tends to -infinity.
        let y = [3.0, 9.0, 1.0, 14.0, 2.0, 6.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let group: Vec<f64> = (0..12).map(|i| f64::from(u8::from(i >= 6))).collect();
        let fit = fit_negbin(&design_with_intercept(&[group]), &y, 0.95).unwrap();
        assert!(!fit.converged && !fit.poisson_boundary);
    }
}
