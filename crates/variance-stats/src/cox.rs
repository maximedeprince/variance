//! Cox proportional hazards regression (Newton-Raphson on the partial likelihood, Breslow
//! or Efron handling of ties), with Wald, score and likelihood-ratio tests, Harrell's C
//! and the Breslow baseline cumulative hazard.

use crate::Interval;
use crate::dist::chi2_sf;
use crate::error::{StatsResult, invalid, not_enough};
use crate::linalg::Matrix;
use crate::wald::wald_inference;
use serde::{Deserialize, Serialize};

/// Handling of tied event times.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Ties {
    /// Efron approximation (recommended).
    #[default]
    Efron,
    /// Breslow approximation.
    Breslow,
}

fn converged_default() -> bool {
    true
}

/// Result of a Cox regression.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoxFit {
    /// The partial likelihood converged (within 50 Newton-Raphson iterations).
    #[serde(default = "converged_default")]
    pub converged: bool,
    /// Handling of tied event times used.
    #[serde(default)]
    pub ties: Ties,
    /// Coefficients (log hazard ratios).
    pub coef: Vec<f64>,
    /// Standard errors.
    pub se: Vec<f64>,
    /// Wald z statistics.
    pub z: Vec<f64>,
    /// P values.
    pub p: Vec<f64>,
    /// Confidence intervals of the coefficients.
    pub ci: Vec<Interval>,
    /// Hazard ratios with confidence intervals.
    pub hazard_ratios: Vec<(f64, Interval)>,
    /// Partial log-likelihood at the estimate.
    pub log_likelihood: f64,
    /// Partial log-likelihood with all coefficients zero.
    pub log_likelihood_null: f64,
    /// Likelihood ratio test `(χ², df, P)`.
    pub lrt: (f64, f64, f64),
    /// Wald test `(χ², df, P)`.
    pub wald: (f64, f64, f64),
    /// Score (log-rank) test `(χ², df, P)`.
    pub score: (f64, f64, f64),
    /// AIC.
    pub aic: f64,
    /// Harrell's concordance index.
    pub concordance: f64,
    /// Baseline cumulative hazard at each distinct event time `(time, H0)`.
    pub baseline: Vec<(f64, f64)>,
    /// Number of subjects.
    pub n: usize,
    /// Number of events.
    pub n_events: usize,
    /// Iterations.
    pub iterations: usize,
    /// Covariance matrix.
    pub covariance: Vec<Vec<f64>>,
    /// Means of the covariates: the baseline hazard is that of a subject at these means
    /// (empty in results saved before: zeros).
    #[serde(default)]
    pub centers: Vec<f64>,
}

impl CoxFit {
    /// Predicted survival curve `(time, S(t | x))` for covariates `x`.
    pub fn survival_curve(&self, x: &[f64]) -> Vec<(f64, f64)> {
        let c = |k: usize| self.centers.get(k).copied().unwrap_or(0.0);
        let lp: f64 = self.coef.iter().zip(x).enumerate().map(|(k, (b, v))| b * (v - c(k))).sum();
        let r = lp.exp();
        let mut out = vec![(0.0, 1.0)];
        out.extend(self.baseline.iter().map(|&(t, h)| (t, (-h * r).exp())));
        out
    }
}

/// Inverse of the information matrix. A direction where the information vanishes (an
/// eigenvalue below 1e-12·p of the largest, as when a coefficient goes to infinity with a
/// monotone likelihood) has an infinite variance: a pseudo-inverse would give 0 there, and
/// that coefficient would look precise.
fn covariance_of(info: &Matrix) -> Matrix {
    let p = info.rows();
    let eig = info.sym_eigen();
    let tol = eig.values.iter().fold(0.0_f64, |m, v| m.max(v.abs())) * 1e-12 * p as f64;
    let mut out = Matrix::zeros(p, p);
    for (k, &lam) in eig.values.iter().enumerate() {
        for a in 0..p {
            for b in 0..p {
                let (va, vb) = (eig.vectors[(a, k)], eig.vectors[(b, k)]);
                out[(a, b)] += if lam > tol {
                    va * vb / lam
                } else if va.abs() > 1e-8 && vb.abs() > 1e-8 {
                    f64::INFINITY * (va * vb).signum()
                } else {
                    0.0
                };
            }
        }
    }
    out
}

/// Partial log-likelihood with its gradient and information matrix at some coefficients.
struct Pl {
    ll: f64,
    grad: Vec<f64>,
    info: Matrix,
}

impl Pl {
    /// False when a coefficient is too large for the sums of `exp(β·x)`: the likelihood can
    /// still be finite while the information has overflowed, and says nothing any more.
    fn is_finite(&self) -> bool {
        let p = self.grad.len();
        self.ll.is_finite()
            && self.grad.iter().all(|g| g.is_finite())
            && (0..p).all(|a| (0..p).all(|b| self.info[(a, b)].is_finite()))
    }
}

/// Partial likelihood, gradient and information at `beta`. Data sorted by time ascending.
fn partial_likelihood(time: &[f64], event: &[bool], x: &Matrix, beta: &[f64], ties: Ties) -> Pl {
    let n = time.len();
    let p = beta.len();
    let eta: Vec<f64> =
        (0..n).map(|i| x.row(i).iter().zip(beta).map(|(a, b)| a * b).sum()).collect();
    let r: Vec<f64> = eta.iter().map(|e| e.exp()).collect();
    let mut ll = 0.0;
    let mut grad = vec![0.0; p];
    let mut info = Matrix::zeros(p, p);
    let mut s0 = 0.0;
    let mut s1 = vec![0.0; p];
    let mut s2 = Matrix::zeros(p, p);
    let mut i = n;
    // Walk from the largest time down, accumulating the risk set.
    while i > 0 {
        let t = time[i - 1];
        let mut j = i;
        while j > 0 && time[j - 1] == t {
            j -= 1;
        }
        // Rows j..i share time t: add all of them to the risk set.
        let mut d0 = 0.0;
        let mut d1 = vec![0.0; p];
        let mut d2 = Matrix::zeros(p, p);
        let mut d = 0usize;
        for k in j..i {
            let xr = x.row(k);
            s0 += r[k];
            for a in 0..p {
                s1[a] += r[k] * xr[a];
                for b in 0..p {
                    s2[(a, b)] += r[k] * xr[a] * xr[b];
                }
            }
            if event[k] {
                d += 1;
                ll += eta[k];
                d0 += r[k];
                for a in 0..p {
                    grad[a] += xr[a];
                    d1[a] += r[k] * xr[a];
                    for b in 0..p {
                        d2[(a, b)] += r[k] * xr[a] * xr[b];
                    }
                }
            }
        }
        if d > 0 {
            for l in 0..d {
                let frac = match ties {
                    Ties::Breslow => 0.0,
                    Ties::Efron => l as f64 / d as f64,
                };
                let a0 = s0 - frac * d0;
                ll -= a0.ln();
                let m: Vec<f64> = (0..p).map(|a| (s1[a] - frac * d1[a]) / a0).collect();
                for a in 0..p {
                    grad[a] -= m[a];
                    for b in 0..p {
                        info[(a, b)] += (s2[(a, b)] - frac * d2[(a, b)]) / a0 - m[a] * m[b];
                    }
                }
            }
        }
        i = j;
    }
    Pl { ll, grad, info }
}

/// Fits a Cox model. `x` has one row per subject and no intercept column.
///
/// # Errors
///
/// Returns `InvalidArgument` when `times`, `events` and `x` differ in length, or when a covariate
/// is constant or a linear combination of the others, and `NotEnoughData` without events or with
/// fewer subjects than covariates plus two.
pub fn cox(
    times: &[f64],
    events: &[bool],
    x: &Matrix,
    ties: Ties,
    confidence: f64,
) -> StatsResult<CoxFit> {
    let n = times.len();
    let p = x.cols();
    if n != events.len() || n != x.rows() {
        return Err(invalid("inconsistent lengths"));
    }
    let n_events = events.iter().filter(|e| **e).count();
    if n_events == 0 || n < p + 2 {
        return Err(not_enough("too few subjects or events"));
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| times[a].total_cmp(&times[b]));
    let t: Vec<f64> = order.iter().map(|&i| times[i]).collect();
    let e: Vec<bool> = order.iter().map(|&i| events[i]).collect();
    let rows: Vec<Vec<f64>> = order.iter().map(|&i| x.row(i).to_vec()).collect();
    let covariates = ScaledCovariates::new(&rows)?;
    covariates.check_estimable()?;
    let xs = Matrix::from_rows(&covariates.rows);
    let null = partial_likelihood(&t, &e, &xs, &vec![0.0; p], ties);
    let NewtonOutcome { beta, at_max: cur, iterations, converged } =
        maximize_partial_likelihood(&t, &e, &xs, ties);
    // Tests on the scaled covariates (unchanged by the scaling), then the estimates and the
    // covariance of the original covariates.
    let df = p as f64;
    let lrt = 2.0 * (cur.ll - null.ll);
    let wald: f64 =
        (0..p).map(|a| (0..p).map(|b| beta[a] * cur.info[(a, b)] * beta[b]).sum::<f64>()).sum();
    let null_inv = null.info.sym_pinv();
    let score: f64 = (0..p)
        .map(|a| (0..p).map(|b| null.grad[a] * null_inv[(a, b)] * null.grad[b]).sum::<f64>())
        .sum();
    // Linear predictor of the centered covariates (the same order of risks).
    let lp: Vec<f64> =
        (0..n).map(|i| xs.row(i).iter().zip(&beta).map(|(a, b)| a * b).sum()).collect();
    let cov_s = covariance_of(&cur.info);
    let scales = &covariates.scales;
    let beta: Vec<f64> = beta.iter().zip(scales).map(|(g, s)| g / s).collect();
    let mut cov = Matrix::zeros(p, p);
    for a in 0..p {
        for b in 0..p {
            cov[(a, b)] = cov_s[(a, b)] / (scales[a] * scales[b]);
        }
    }
    let inference = wald_inference(&beta, &cov, confidence);
    Ok(CoxFit {
        converged,
        ties,
        coef: beta,
        se: inference.se,
        z: inference.z,
        p: inference.p,
        ci: inference.ci,
        hazard_ratios: inference.ratios,
        log_likelihood: cur.ll,
        log_likelihood_null: null.ll,
        lrt: (lrt, df, chi2_sf(lrt, df)),
        wald: (wald, df, chi2_sf(wald, df)),
        score: (score, df, chi2_sf(score, df)),
        aic: -2.0 * cur.ll + 2.0 * df,
        concordance: concordance(&t, &e, &lp),
        baseline: breslow_baseline(&t, &e, &lp),
        n,
        n_events,
        iterations,
        covariance: (0..p).map(|i| (0..p).map(|j| cov[(i, j)]).collect()).collect(),
        centers: covariates.centers,
    })
}

/// The covariates centered and scaled to a unit root mean square.
///
/// The partial likelihood does not change with a centering, and the scaling only rescales the
/// coefficients; the information matrix does not then depend on the offset or the scale of
/// the data (covariates near 1e9 gave standard errors of 0). Estimates and covariance are
/// moved back to the original scale at the end.
struct ScaledCovariates {
    centers: Vec<f64>,
    scales: Vec<f64>,
    /// One row per subject, in the order of the times.
    rows: Vec<Vec<f64>>,
}

impl ScaledCovariates {
    /// Fails when a covariate is constant in the rows analysed: it has no estimable
    /// coefficient.
    fn new(rows: &[Vec<f64>]) -> StatsResult<Self> {
        let p = rows[0].len();
        let nf = rows.len() as f64;
        let centers: Vec<f64> = (0..p)
            .map(|k| {
                let c = rows[0][k];
                c + rows.iter().map(|r| r[k] - c).sum::<f64>() / nf
            })
            .collect();
        let scales: Vec<f64> = (0..p)
            .map(|k| (rows.iter().map(|r| (r[k] - centers[k]).powi(2)).sum::<f64>() / nf).sqrt())
            .collect();
        if let Some(k) = scales.iter().position(|s| !(*s > 0.0 && s.is_finite())) {
            return Err(invalid(format!("covariate {} is constant in the rows analysed", k + 1)));
        }
        let scaled = rows
            .iter()
            .map(|r| (0..p).map(|k| (r[k] - centers[k]) / scales[k]).collect())
            .collect();
        Ok(ScaledCovariates { centers, scales, rows: scaled })
    }

    /// Fails when a covariate is an exact linear combination of the others (with the
    /// baseline, the centered covariates): it has no estimable coefficient. Gram-Schmidt on
    /// the scaled columns.
    fn check_estimable(&self) -> StatsResult<()> {
        let p = self.centers.len();
        let nf = self.rows.len() as f64;
        let mut basis: Vec<Vec<f64>> = Vec::new();
        for k in 0..p {
            let mut v: Vec<f64> = self.rows.iter().map(|r| r[k]).collect();
            for b in &basis {
                let dot: f64 = v.iter().zip(b).map(|(a, c)| a * c).sum();
                for (vi, bi) in v.iter_mut().zip(b) {
                    *vi -= dot * bi;
                }
            }
            let norm2: f64 = v.iter().map(|a| a * a).sum();
            if norm2 < 1e-10 * nf {
                return Err(invalid(format!(
                    "covariate {} is a linear combination of the others in the rows analysed",
                    k + 1
                )));
            }
            let norm = norm2.sqrt();
            basis.push(v.iter().map(|a| a / norm).collect());
        }
        Ok(())
    }
}

/// Where the Newton-Raphson iterations stopped.
struct NewtonOutcome {
    /// Coefficients of the scaled covariates.
    beta: Vec<f64>,
    /// Partial likelihood, gradient and information at `beta`.
    at_max: Pl,
    iterations: usize,
    converged: bool,
}

/// Maximizes the partial likelihood by Newton-Raphson from zero, halving any step that does
/// not increase it (at most 50 iterations).
fn maximize_partial_likelihood(
    time: &[f64],
    event: &[bool],
    x: &Matrix,
    ties: Ties,
) -> NewtonOutcome {
    let mut beta = vec![0.0; x.cols()];
    let mut cur = partial_likelihood(time, event, x, &beta, ties);
    let mut iterations = 0;
    let mut converged = false;
    for it in 0..50 {
        iterations = it + 1;
        let Ok(step) = cur.info.solve_spd(&cur.grad).or_else(|_| cur.info.solve(&cur.grad)) else {
            break;
        };
        let mut factor = 1.0;
        let mut accepted = false;
        for _ in 0..20 {
            let cand: Vec<f64> = beta.iter().zip(&step).map(|(b, s)| b + factor * s).collect();
            let next = partial_likelihood(time, event, x, &cand, ties);
            if next.is_finite() && next.ll >= cur.ll - 1e-12 {
                let gain = next.ll - cur.ll;
                // Converged when the gain is below 1e-10 and the coefficients (scaled
                // covariates) move by less than 1e-8: with a monotone likelihood the gain
                // vanishes while a coefficient keeps growing.
                let moved = step.iter().map(|s| (factor * s).abs()).fold(0.0, f64::max);
                beta = cand;
                cur = next;
                accepted = true;
                if gain.abs() < 1e-10 && moved < 1e-8 {
                    factor = 0.0;
                }
                break;
            }
            factor /= 2.0;
        }
        if !accepted || factor == 0.0 {
            // No step improves the partial likelihood any more: maximum reached.
            converged = true;
            break;
        }
    }
    NewtonOutcome { beta, at_max: cur, iterations, converged }
}

/// Harrell's concordance index of the linear predictor `lp` (data sorted by time): among the
/// pairs where the first subject has an event before the other's time, the proportion where
/// that subject has the higher risk (ties count one half).
fn concordance(time: &[f64], event: &[bool], lp: &[f64]) -> f64 {
    let n = time.len();
    let (mut conc, mut comparable) = (0.0, 0.0);
    for i in 0..n {
        if !event[i] {
            continue;
        }
        for j in 0..n {
            if time[j] > time[i] {
                comparable += 1.0;
                if lp[i] > lp[j] {
                    conc += 1.0;
                } else if lp[i] == lp[j] {
                    conc += 0.5;
                }
            }
        }
    }
    if comparable > 0.0 { conc / comparable } else { f64::NAN }
}

/// Breslow baseline cumulative hazard `(time, H0)` at each distinct event time, of a subject
/// at the means of the covariates (data sorted by time, `lp` from the centered covariates).
fn breslow_baseline(time: &[f64], event: &[bool], lp: &[f64]) -> Vec<(f64, f64)> {
    let n = time.len();
    let risk: Vec<f64> = lp.iter().map(|v| v.exp()).collect();
    let mut baseline = Vec::new();
    let mut h = 0.0;
    let mut k = 0;
    while k < n {
        let tk = time[k];
        let mut m = k;
        let mut d = 0.0;
        while m < n && time[m] == tk {
            if event[m] {
                d += 1.0;
            }
            m += 1;
        }
        if d > 0.0 {
            let denom: f64 = risk[k..].iter().sum();
            h += d / denom;
            baseline.push((tk, h));
        }
        k = m;
    }
    baseline
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cox_detects_harmful_covariate() {
        // Treated subjects (x = 1) die earlier.
        let times = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0];
        let events = [true; 12];
        let x: Vec<Vec<f64>> = [1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0]
            .iter()
            .map(|v| vec![*v])
            .collect();
        let fit = cox(&times, &events, &Matrix::from_rows(&x), Ties::Efron, 0.95).unwrap();
        assert!(fit.coef[0] > 0.0);
        assert!(fit.concordance > 0.5);
        assert!(fit.lrt.0 > 0.0 && fit.score.0 > 0.0 && fit.wald.0 > 0.0);
        let curve = fit.survival_curve(&[1.0]);
        assert!(curve.last().unwrap().1 < 0.2);
    }

    fn data() -> (Vec<f64>, Vec<bool>, Vec<f64>, Vec<f64>) {
        let times = vec![3.3, 5.9, 4.0, 3.8, 7.6, 18.9, 0.5, 12.7, 9.9, 13.3, 3.5, 6.2, 2.4, 8.8];
        let events = vec![
            true, true, true, false, false, true, true, true, false, true, true, false, true, true,
        ];
        let age = vec![
            50.5, 60.6, 45.9, 57.5, 44.6, 38.7, 58.9, 52.1, 47.3, 66.0, 49.2, 55.8, 61.4, 43.0,
        ];
        let dose = vec![1.2, 0.4, 2.2, 1.9, 0.7, 2.5, 1.1, 0.3, 1.6, 2.0, 0.9, 1.4, 2.8, 0.6];
        (times, events, age, dose)
    }

    #[test]
    fn offset_and_tiny_covariates_give_the_same_fit() {
        // A covariate near 1e9 (and the same minus 1e9, exact), or of order 1e-8: the same
        // estimates, standard errors and test of proportional hazards.
        let (times, events, age, dose) = data();
        let fit = |a: &[f64]| {
            let x: Vec<Vec<f64>> = a.iter().zip(&dose).map(|(a, d)| vec![*a, *d]).collect();
            let m = Matrix::from_rows(&x);
            let f = cox(&times, &events, &m, Ties::Efron, 0.95).unwrap();
            let s = schoenfeld(&times, &events, &m, &f).unwrap();
            (f, s)
        };
        let big: Vec<f64> = age.iter().map(|a| 1e9 + a).collect();
        let shifted: Vec<f64> = big.iter().map(|a| a - 1e9).collect();
        let (fb, sb) = fit(&big);
        let (fs, ss) = fit(&shifted);
        let rel = |a: f64, b: f64| (a - b).abs() / b.abs();
        for k in 0..2 {
            assert!(rel(fb.coef[k], fs.coef[k]) < 1e-9, "{} vs {}", fb.coef[k], fs.coef[k]);
            assert!(rel(fb.se[k], fs.se[k]) < 1e-9);
            assert!(
                rel(sb.tests[k].1, ss.tests[k].1) < 1e-9,
                "{:?} vs {:?}",
                sb.tests[k],
                ss.tests[k]
            );
        }
        let tiny: Vec<f64> = age.iter().map(|a| a * 1e-8).collect();
        let (ft, _) = fit(&tiny);
        let (f0, _) = fit(&age);
        assert!(rel(ft.coef[0] * 1e-8, f0.coef[0]) < 1e-9);
        assert!(rel(ft.se[0] * 1e-8, f0.se[0]) < 1e-9);
    }

    #[test]
    fn constant_and_collinear_covariates_are_refused() {
        let (times, events, age, dose) = data();
        let rows = |f: &dyn Fn(usize) -> Vec<f64>| {
            Matrix::from_rows(&(0..times.len()).map(f).collect::<Vec<_>>())
        };
        let constant = rows(&|i| vec![age[i], 1.0]);
        assert!(cox(&times, &events, &constant, Ties::Efron, 0.95).is_err());
        let collinear = rows(&|i| vec![age[i], dose[i], 2.0 * age[i] - dose[i]]);
        assert!(cox(&times, &events, &collinear, Ties::Efron, 0.95).is_err());
    }

    #[test]
    fn overflowing_information_is_never_a_standard_error_of_zero() {
        // Seven subjects and four covariates that order the events perfectly: the coefficients
        // grew until the information matrix overflowed, and every SE was shown as 0.
        let t = [6.01661, 0.488546, 5.94146, 0.251649, 16.842, 3.15218, 9.49103];
        let e = [true, true, true, true, false, false, true];
        let x = Matrix::from_rows(&[
            vec![52.5088, 1.0, 0.0, 0.0],
            vec![54.5487, 1.0, 0.0, 1.0],
            vec![42.0935, 0.0, 1.0, 0.0],
            vec![74.9746, 0.0, 1.0, 0.0],
            vec![49.0609, 0.0, 0.0, 1.0],
            vec![34.4399, 1.0, 0.0, 1.0],
            vec![51.2444, 1.0, 0.0, 0.0],
        ]);
        let r = cox(&t, &e, &x, Ties::Efron, 0.95).unwrap();
        assert!(r.se.iter().all(|&s| s > 100.0), "SE {:?}", r.se);
    }

    #[test]
    fn coefficient_going_to_infinity_is_not_precise() {
        // The covariate is 1 exactly for the events: the likelihood keeps growing with its
        // coefficient; its standard error must not look small (a pseudo-inverse gave 1e-16).
        let (times, events, age, _) = data();
        let x: Vec<Vec<f64>> =
            (0..times.len()).map(|i| vec![age[i], f64::from(u8::from(events[i]))]).collect();
        let f = cox(&times, &events, &Matrix::from_rows(&x), Ties::Efron, 0.95).unwrap();
        assert!(
            f.se[1].is_infinite() || f.se[1] * 0.5 > 50.0 || f.coef[1].abs() * 0.5 > 15.0,
            "{:?}",
            f.se
        );
    }
}

/// Schoenfeld residuals of a Cox fit and the Grambsch-Therneau test of proportional
/// hazards (time transform: rank of the event times).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schoenfeld {
    /// Event times (one residual per event).
    pub times: Vec<f64>,
    /// Raw residuals `x_i − x̄(β, t_i)` (one row per event, one column per covariate).
    pub raw: Vec<Vec<f64>>,
    /// Scaled residuals `β + d·V·r_i`, whose smooth against time estimates β(t).
    pub scaled: Vec<Vec<f64>>,
    /// Test per covariate: (correlation with time, χ², P).
    pub tests: Vec<(f64, f64, f64)>,
    /// Global test: (χ², df, P).
    pub global: (f64, f64, f64),
}

/// Schoenfeld residuals and proportional-hazards tests of a fit.
///
/// # Errors
///
/// Returns `InvalidArgument` when `fit` does not match the data, and `NotEnoughData` with fewer
/// than three events.
pub fn schoenfeld(
    times: &[f64],
    events: &[bool],
    x: &Matrix,
    fit: &CoxFit,
) -> StatsResult<Schoenfeld> {
    let n = times.len();
    let p = x.cols();
    if p == 0 || fit.coef.len() != p {
        return Err(invalid("inconsistent Cox fit"));
    }
    // Covariates minus their means: exp(β·x) overflows for covariates near 1e9, and their
    // weighted means x̄(t) would carry a rounding error of ε·1e9 into the residuals x − x̄(t),
    // which do not change with that shift.
    let c: Vec<f64> = (0..p)
        .map(|k| {
            let c0 = x[(0, k)];
            c0 + (0..n).map(|i| x[(i, k)] - c0).sum::<f64>() / n as f64
        })
        .collect();
    let risk: Vec<f64> = (0..n)
        .map(|i| (0..p).map(|k| (x[(i, k)] - c[k]) * fit.coef[k]).sum::<f64>().exp())
        .collect();
    let mut idx: Vec<usize> = (0..n).filter(|&i| events[i]).collect();
    idx.sort_by(|&a, &b| times[a].total_cmp(&times[b]));
    let d = idx.len();
    if d < 3 {
        return Err(not_enough("at least three events are needed"));
    }
    let mut raw = Vec::with_capacity(d);
    let mut g: Vec<f64> = Vec::with_capacity(d);
    let mut a = 0;
    while a < d {
        // The events tied at this time: idx[a..b].
        let t0 = times[idx[a]];
        let b = (a..d).find(|&k| times[idx[k]] != t0).unwrap_or(d);
        let m = (b - a) as f64;
        let (mut den, mut num) = (0.0, vec![0.0; p]);
        for j in (0..n).filter(|&j| times[j] >= t0) {
            den += risk[j];
            for (k, v) in num.iter_mut().enumerate() {
                *v += risk[j] * (x[(j, k)] - c[k]);
            }
        }
        // Expected covariates: the risk set's weighted mean (Breslow) or, with Efron's
        // method, the average of the means where the tied events' weights are reduced by
        // r/m (r = 0 … m − 1).
        let expected: Vec<f64> = if fit.ties == Ties::Efron && b - a > 1 {
            let (mut dden, mut dnum) = (0.0, vec![0.0; p]);
            for &j in &idx[a..b] {
                dden += risk[j];
                for (k, v) in dnum.iter_mut().enumerate() {
                    *v += risk[j] * (x[(j, k)] - c[k]);
                }
            }
            (0..p)
                .map(|k| {
                    (0..b - a)
                        .map(|r| {
                            let w = r as f64 / m;
                            (num[k] - w * dnum[k]) / (den - w * dden)
                        })
                        .sum::<f64>()
                        / m
                })
                .collect()
        } else {
            num.iter().map(|v| v / den).collect()
        };
        for &i in &idx[a..b] {
            // Residual of the centered covariate (the expected value is centered too).
            raw.push((0..p).map(|k| (x[(i, k)] - c[k]) - expected[k]).collect::<Vec<f64>>());
            // Time transform: average rank of the tied event times.
            g.push((a + b + 1) as f64 / 2.0);
        }
        a = b;
    }
    let v = &fit.covariance;
    let scaled: Vec<Vec<f64>> = raw
        .iter()
        .map(|r| {
            (0..p)
                .map(|k| fit.coef[k] + d as f64 * (0..p).map(|l| v[k][l] * r[l]).sum::<f64>())
                .collect()
        })
        .collect();
    // Time transform g = rank of the event time (average for ties), centered.
    let gm = g.iter().sum::<f64>() / d as f64;
    let gc: Vec<f64> = g.iter().map(|v| v - gm).collect();
    let sgg: f64 = gc.iter().map(|v| v * v).sum();
    let u: Vec<f64> = (0..p).map(|k| gc.iter().zip(&raw).map(|(gi, r)| gi * r[k]).sum()).collect();
    let tests: Vec<(f64, f64, f64)> = (0..p)
        .map(|k| {
            let col: Vec<f64> = scaled.iter().map(|r| r[k]).collect();
            let cm = col.iter().sum::<f64>() / d as f64;
            let scc: f64 = col.iter().map(|c| (c - cm).powi(2)).sum();
            let sgc: f64 = gc.iter().zip(&col).map(|(a, c)| a * (c - cm)).sum();
            let rho = if scc > 0.0 { sgc / (sgg * scc).sqrt() } else { 0.0 };
            let chi =
                d as f64 * (0..p).map(|l| v[k][l] * u[l]).sum::<f64>().powi(2) / (v[k][k] * sgg);
            (rho, chi, chi2_sf(chi, 1.0))
        })
        .collect();
    let vu: Vec<f64> = (0..p).map(|k| (0..p).map(|l| v[k][l] * u[l]).sum()).collect();
    let global_chi = d as f64 * u.iter().zip(&vu).map(|(a, b)| a * b).sum::<f64>() / sgg;
    let times_ev: Vec<f64> = idx.iter().map(|&i| times[i]).collect();
    Ok(Schoenfeld {
        times: times_ev,
        raw,
        scaled,
        tests,
        global: (global_chi, p as f64, chi2_sf(global_chi, p as f64)),
    })
}
