//! Nonlinear regression by the Levenberg-Marquardt method.
//!
//! Supports global fitting (parameters shared between data sets), fixed parameters,
//! bounds, several weighting schemes, robust (Cauchy M-estimator) and Poisson fitting,
//! asymptotic and profile-likelihood confidence intervals, and model comparison.

use crate::Interval;
use crate::dist::{Continuous, FisherF, StudentT, f_sf};
use crate::error::{StatsError, StatsResult, not_enough};
use crate::linalg::{Matrix, qr_solve};
use serde::{Deserialize, Serialize};

/// A model `y = f(x; θ)`.
pub trait Model: Sync {
    /// Evaluates the model at `x` with local parameters `params`.
    fn eval(&self, x: f64, params: &[f64]) -> f64;
}

impl<F: Fn(f64, &[f64]) -> f64 + Sync> Model for F {
    fn eval(&self, x: f64, params: &[f64]) -> f64 {
        self(x, params)
    }
}

/// One data set to fit.
#[derive(Debug, Clone, Default)]
pub struct FitSet {
    /// X values.
    pub x: Vec<f64>,
    /// Y values.
    pub y: Vec<f64>,
    /// Optional SD of each Y (for 1/SD² weighting).
    pub sd: Option<Vec<f64>>,
}

/// Where a local parameter of a data set gets its value.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ParamRef {
    /// Index into the vector of free (global) parameters.
    Free(usize),
    /// Constant value.
    Fixed(f64),
}

/// Weighting scheme.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Weighting {
    /// No weighting (ordinary least squares).
    #[default]
    None,
    /// Relative weighting 1/Y² (Y of the curve).
    RelativeY2,
    /// 1/|Y|^K (Y of the curve).
    PowerY(f64),
    /// 1/X.
    InvX,
    /// 1/X².
    InvX2,
    /// 1/SD² (requires SDs).
    InvSd2,
}

/// Fitting method.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FitMethod {
    /// Least squares.
    #[default]
    LeastSquares,
    /// Robust regression (outliers weigh less in the fit).
    Robust,
    /// Poisson regression (Y are counts).
    Poisson,
}

/// Options controlling a fit.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct FitOptions {
    /// Weighting.
    pub weighting: Weighting,
    /// Method.
    pub method: FitMethod,
    /// Maximum number of iterations.
    pub max_iterations: usize,
    /// Relative change of the sum of squares considered as convergence.
    pub tolerance: f64,
    /// Poisson fits: standard errors scaled by the Pearson χ²/df (quasi-Poisson, allowing
    /// overdispersion) instead of a dispersion of 1.
    #[serde(default)]
    pub quasi_poisson: bool,
}

impl Default for FitOptions {
    fn default() -> Self {
        Self {
            weighting: Weighting::None,
            method: FitMethod::LeastSquares,
            max_iterations: 1000,
            tolerance: 1e-12,
            quasi_poisson: false,
        }
    }
}

/// A (possibly global) fitting problem.
pub struct Problem<'a> {
    /// The model.
    pub model: &'a dyn Model,
    /// Data sets.
    pub sets: Vec<FitSet>,
    /// `mapping[set][local]`: source of each local parameter.
    pub mapping: Vec<Vec<ParamRef>>,
    /// Initial values of the free parameters.
    pub initial: Vec<f64>,
    /// Bounds of the free parameters (use infinities when unbounded).
    pub bounds: Vec<(f64, f64)>,
}

impl Problem<'_> {
    /// Writes into `buf` the parameters of the model for data set `set` (shared, own or fixed
    /// values) from the global parameters `theta`.
    fn locals(&self, set: usize, theta: &[f64], buf: &mut Vec<f64>) {
        buf.clear();
        for r in &self.mapping[set] {
            buf.push(match *r {
                ParamRef::Free(i) => theta[i],
                ParamRef::Fixed(v) => v,
            });
        }
    }

    /// Evaluates the curve of data set `set` at `x` for free parameters `theta`.
    pub fn curve(&self, set: usize, theta: &[f64], x: f64) -> f64 {
        let mut buf = Vec::new();
        self.locals(set, theta, &mut buf);
        self.model.eval(x, &buf)
    }

    /// Total number of points.
    pub fn n_points(&self) -> usize {
        self.sets.iter().map(|s| s.x.len()).sum()
    }
}

/// Status of a fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FitStatus {
    /// Converged normally.
    Converged,
    /// Maximum iterations reached.
    NotConverged,
    /// Converged but at least one parameter is ambiguous (dependency ≈ 1).
    Ambiguous,
    /// A parameter ended at one of its bounds.
    HitConstraint,
    /// The curve goes exactly through every point.
    PerfectFit,
    /// The initial values give an undefined curve.
    BadInitialValues,
}

impl FitStatus {
    /// Display text.
    pub fn label(self) -> &'static str {
        match self {
            Self::Converged => "Converged",
            Self::NotConverged => "Not converged",
            Self::Ambiguous => "Ambiguous",
            Self::HitConstraint => "At a bound",
            Self::PerfectFit => "Perfect fit",
            Self::BadInitialValues => "Bad initial values",
        }
    }
}

/// Result of a fit.
#[derive(Debug, Clone)]
pub struct FitResult {
    /// Best-fit free parameters.
    pub params: Vec<f64>,
    /// Asymptotic standard errors.
    pub se: Vec<f64>,
    /// Covariance matrix of the free parameters.
    pub covariance: Matrix,
    /// Weighted sum of squares (or deviance for Poisson fits).
    pub ss: f64,
    /// Number of points.
    pub n: usize,
    /// Degrees of freedom (n − number of free parameters).
    pub df: f64,
    /// Iterations used.
    pub iterations: usize,
    /// Status.
    pub status: FitStatus,
    /// Dependency of each parameter.
    pub dependency: Vec<f64>,
    /// Unweighted residuals per data set.
    pub residuals: Vec<Vec<f64>>,
    /// Robust weights per data set (all 1 for ordinary fits).
    pub robust_weights: Vec<Vec<f64>>,
}

impl FitResult {
    /// Sy.x = sqrt(SS / df).
    pub fn syx(&self) -> f64 {
        (self.ss / self.df).sqrt()
    }

    /// Asymptotic (symmetric) confidence interval of free parameter `i`.
    pub fn asymptotic_ci(&self, i: usize, confidence: f64) -> Interval {
        let t = StudentT::new(self.df.max(1.0)).quantile(0.5 + confidence / 2.0);
        Interval::symmetric(self.params[i], t * self.se[i])
    }
}

/// Square root of the weight of a point under the weighting scheme `w`: the factor of its residual.
///
/// The curve is never squared: beyond 1e154 its square overflows, the weight would be 0 and the
/// point would no longer count, a false minimum for a run that strays that far.
fn root_weight(w: Weighting, x: f64, fit: f64, sd: Option<f64>) -> f64 {
    match w {
        Weighting::None => 1.0,
        Weighting::RelativeY2 => 1.0 / fit.abs().max(1e-150),
        Weighting::PowerY(k) => 1.0 / fit.abs().powf(k / 2.0).max(1e-150),
        Weighting::InvX => 1.0 / x.abs().max(1e-300).sqrt(),
        Weighting::InvX2 => 1.0 / x.abs().max(1e-150),
        Weighting::InvSd2 => sd.filter(|s| s.is_finite() && *s > 0.0).map_or(1.0, |s| 1.0 / s),
    }
}

/// Residual vector for the merit function. `robust` holds per-point multiplicative
/// weights (IRLS for robust fitting).
fn residuals(
    problem: &Problem<'_>,
    theta: &[f64],
    opts: &FitOptions,
    robust: &[Vec<f64>],
    out: &mut Vec<f64>,
) -> bool {
    out.clear();
    let mut buf = Vec::new();
    for (s, set) in problem.sets.iter().enumerate() {
        problem.locals(s, theta, &mut buf);
        for i in 0..set.x.len() {
            let f = problem.model.eval(set.x[i], &buf);
            if !f.is_finite() {
                return false;
            }
            let y = set.y[i];
            let r = if opts.method == FitMethod::Poisson {
                let mu = f.max(1e-12);
                let dev = if y > 0.0 { 2.0 * (y * (y / mu).ln() - (y - mu)) } else { 2.0 * mu };
                (y - mu).signum() * dev.max(0.0).sqrt()
            } else {
                let sd = set.sd.as_ref().map(|v| v[i]);
                root_weight(opts.weighting, set.x[i], f, sd) * robust[s][i].sqrt() * (y - f)
            };
            out.push(r);
        }
    }
    true
}

/// Where a Levenberg-Marquardt run stopped: parameters, sum of squares and Jacobian there.
struct LmOutput {
    theta: Vec<f64>,
    ss: f64,
    jac: Matrix,
    iterations: usize,
    converged: bool,
}

/// Brings each parameter back within its bounds.
fn clamp_bounds(theta: &mut [f64], bounds: &[(f64, f64)]) {
    for (t, (lo, hi)) in theta.iter_mut().zip(bounds) {
        *t = t.clamp(*lo, *hi);
    }
}

/// Jacobian of the residuals by central differences, kept within the bounds (a zero column where
/// the residuals cannot be computed).
fn jacobian<R: Fn(&[f64], &mut Vec<f64>) -> bool>(
    res: &R,
    theta: &[f64],
    n: usize,
    bounds: &[(f64, f64)],
) -> Matrix {
    let p = theta.len();
    let mut jac = Matrix::zeros(n, p);
    let mut plus = Vec::with_capacity(n);
    let mut minus = Vec::with_capacity(n);
    let mut t = theta.to_vec();
    for j in 0..p {
        let h = 1e-6 * theta[j].abs().max(1e-6);
        let (lo, hi) = bounds[j];
        let up = (theta[j] + h).min(hi);
        let dn = (theta[j] - h).max(lo);
        t[j] = up;
        let ok1 = res(&t, &mut plus);
        t[j] = dn;
        let ok2 = res(&t, &mut minus);
        t[j] = theta[j];
        if ok1 && ok2 && up > dn {
            for i in 0..n {
                jac[(i, j)] = (plus[i] - minus[i]) / (up - dn);
            }
        }
    }
    jac
}

/// The step −J⁺·r of Gauss and Newton, by a QR decomposition of J with its columns brought to
/// length 1. `None` when a parameter has no effect or the columns are dependent.
fn gauss_newton_step(jac: &Matrix, r: &[f64]) -> Option<Vec<f64>> {
    let (n, p) = (jac.rows(), jac.cols());
    if p == 0 || n < p {
        return None;
    }
    let mut scaled = jac.clone();
    let mut lengths = Vec::with_capacity(p);
    for j in 0..p {
        let length = jac.col(j).iter().map(|v| v * v).sum::<f64>().sqrt();
        if !(length.is_finite() && length > 0.0) {
            return None;
        }
        for i in 0..n {
            scaled[(i, j)] /= length;
        }
        lengths.push(length);
    }
    let minus_r: Vec<f64> = r.iter().map(|v| -v).collect();
    let (coef, _) = qr_solve(&scaled, &minus_r).ok()?;
    let step: Vec<f64> = coef.iter().zip(&lengths).map(|(c, l)| c / l).collect();
    step.iter().all(|s| s.is_finite()).then_some(step)
}

/// Core Levenberg-Marquardt loop on an arbitrary residual function.
fn lm<R: Fn(&[f64], &mut Vec<f64>) -> bool>(
    res: &R,
    theta0: &[f64],
    bounds: &[(f64, f64)],
    opts: &FitOptions,
) -> StatsResult<LmOutput> {
    let mut theta = theta0.to_vec();
    clamp_bounds(&mut theta, bounds);
    let mut r = Vec::new();
    if !res(&theta, &mut r) {
        return Err(StatsError::InvalidArgument("bad initial values".into()));
    }
    let n = r.len();
    let p = theta.len();
    let mut ss: f64 = r.iter().map(|v| v * v).sum();
    if !ss.is_finite() {
        return Err(StatsError::InvalidArgument("bad initial values".into()));
    }
    let mut lambda = 1e-3;
    let mut iterations = 0;
    let mut converged = p == 0;
    let mut small_steps = 0;
    let mut trial = Vec::with_capacity(n);
    let mut jac = jacobian(res, &theta, n, bounds);
    while !converged && iterations < opts.max_iterations {
        iterations += 1;
        let a = jac.gram();
        let mut g = jac.t_mul_vec(&r);
        for v in &mut g {
            *v = -*v;
        }
        let mut improved = false;
        while lambda < 1e16 {
            let mut aa = a.clone();
            for j in 0..p {
                // Marquardt's scaling by the diagonal itself, which makes the step independent
                // of the parameters' units. A floor (1e-12 formerly) crushed the step of a
                // parameter whose column of J is tiny (a Y0 that must reach 1e15 to multiply
                // exp(−35)): the fit stopped far from the minimum. A parameter without effect
                // (zero column) has a zero gradient and does not move whatever its scale.
                let d = if a[(j, j)] > 0.0 { a[(j, j)] } else { 1.0 };
                aa[(j, j)] += lambda * d;
            }
            let Ok(step) = aa.solve_spd(&g).or_else(|_| aa.solve(&g)) else {
                lambda *= 10.0;
                continue;
            };
            let mut cand: Vec<f64> = theta.iter().zip(&step).map(|(t, s)| t + s).collect();
            clamp_bounds(&mut cand, bounds);
            if res(&cand, &mut trial) {
                let ss_new: f64 = trial.iter().map(|v| v * v).sum();
                if ss_new.is_finite() && ss_new <= ss {
                    let rel = (ss - ss_new) / ss.max(1e-300);
                    let max_step = cand
                        .iter()
                        .zip(&theta)
                        .map(|(c, t)| (c - t).abs() / t.abs().max(1e-10))
                        .fold(0.0, f64::max);
                    theta = cand;
                    std::mem::swap(&mut r, &mut trial);
                    ss = ss_new;
                    lambda = (lambda / 10.0).max(1e-12);
                    improved = true;
                    if rel < opts.tolerance || max_step < 1e-12 || ss < 1e-300 {
                        small_steps += 1;
                    } else {
                        small_steps = 0;
                    }
                    break;
                }
            }
            lambda *= 10.0;
        }
        jac = jacobian(res, &theta, n, bounds);
        if improved && small_steps < 2 {
            continue;
        }
        // The steps above solve the normal equations, which square the condition of J: when the
        // effects of two parameters nearly cancel (Y0 and the plateau of an exponential that
        // multiplies their difference by 1e10), the direction they leave free is lost and the
        // run stops short of the minimum. A last step solved on J itself tells; the run goes
        // on from there only if it really lowers the sum of squares. It refines the point
        // reached: a step that would multiply a parameter (a plateau sent to 1e10 while the
        // rate goes to 0) leads to another valley, where the curve is lost to rounding.
        converged = true;
        let refines =
            |step: &Vec<f64>| step.iter().zip(&theta).all(|(s, t)| s.abs() <= 10.0 * t.abs());
        if let Some(step) = gauss_newton_step(&jac, &r).filter(refines) {
            let mut cand: Vec<f64> = theta.iter().zip(&step).map(|(t, s)| t + s).collect();
            clamp_bounds(&mut cand, bounds);
            if res(&cand, &mut trial) {
                let ss_new: f64 = trial.iter().map(|v| v * v).sum();
                if ss_new < ss * (1.0 - opts.tolerance.max(1e-10)) {
                    theta = cand;
                    std::mem::swap(&mut r, &mut trial);
                    ss = ss_new;
                    jac = jacobian(res, &theta, n, bounds);
                    (converged, small_steps, lambda) = (false, 0, 1e-3);
                }
            }
        }
    }
    Ok(LmOutput { theta, ss, jac, iterations, converged })
}

/// Fits the problem.
///
/// # Errors
///
/// Returns `NotEnoughData` without data points or with fewer points than parameters, and
/// `InvalidArgument` when the model cannot be evaluated at the initial values.
pub fn fit(problem: &Problem<'_>, opts: &FitOptions) -> StatsResult<FitResult> {
    let n = problem.n_points();
    let p = problem.initial.len();
    if n == 0 {
        return Err(not_enough("no data points"));
    }
    if n < p {
        return Err(not_enough("fewer data points than parameters"));
    }
    let mut robust: Vec<Vec<f64>> = problem.sets.iter().map(|s| vec![1.0; s.x.len()]).collect();
    let mut out = {
        let rw = robust.clone();
        let res = |t: &[f64], o: &mut Vec<f64>| residuals(problem, t, opts, &rw, o);
        lm(&res, &problem.initial, &problem.bounds, opts)?
    };
    if opts.method == FitMethod::Robust {
        out = robust_refit(problem, opts, out, &mut robust)?;
    }
    let df = (n - p) as f64;
    let (a, s2) = information(problem, opts, &out, df);
    let ainv = undetermined_inverse(&a);
    let mut cov = ainv.clone();
    for i in 0..p {
        for j in 0..p {
            cov[(i, j)] *= s2;
        }
    }
    let se: Vec<f64> = (0..p).map(|i| cov[(i, i)].max(0.0).sqrt()).collect();
    // A parameter without effect on the curve, or in a direction the data do not determine,
    // has a dependency of 1.
    let dependency: Vec<f64> = (0..p)
        .map(|i| {
            let (d, v) = (a[(i, i)], ainv[(i, i)]);
            if d > 0.0 && v.is_finite() { (1.0 - 1.0 / (d * v)).clamp(0.0, 1.0) } else { 1.0 }
        })
        .collect();
    let raw = raw_residuals(problem, &out.theta);
    let status = fit_status(problem, &out, &a, &dependency);
    Ok(FitResult {
        params: out.theta,
        se,
        covariance: cov,
        ss: out.ss,
        n,
        df,
        iterations: out.iterations,
        status,
        dependency,
        residuals: raw,
        robust_weights: robust,
    })
}

/// Robust fit: iteratively reweighted least squares with Cauchy weights, starting from the
/// least-squares fit `out`. The weights of the last iteration are left in `robust`.
fn robust_refit(
    problem: &Problem<'_>,
    opts: &FitOptions,
    mut out: LmOutput,
    robust: &mut [Vec<f64>],
) -> StatsResult<LmOutput> {
    let n = problem.n_points();
    let p = problem.initial.len();
    for _ in 0..50 {
        let raw = raw_residuals(problem, &out.theta);
        let mut abs: Vec<f64> = raw.iter().flatten().map(|v| v.abs()).collect();
        abs.sort_by(f64::total_cmp);
        let k = ((0.6827 * abs.len() as f64).ceil() as usize).clamp(1, abs.len()) - 1;
        let scale = (abs[k] * n as f64 / (n as f64 - p as f64).max(1.0)).max(1e-12);
        let c = 2.385 * scale;
        for (s, set_res) in raw.iter().enumerate() {
            for (i, r) in set_res.iter().enumerate() {
                robust[s][i] = 1.0 / (1.0 + (r / c).powi(2));
            }
        }
        let rw = robust.to_vec();
        let res = |t: &[f64], o: &mut Vec<f64>| residuals(problem, t, opts, &rw, o);
        let next = lm(&res, &out.theta, &problem.bounds, opts)?;
        let change = next
            .theta
            .iter()
            .zip(&out.theta)
            .map(|(a, b)| (a - b).abs() / b.abs().max(1e-10))
            .fold(0.0, f64::max);
        out = next;
        if change < 1e-8 {
            break;
        }
    }
    Ok(out)
}

/// The information matrix of the parameters at the fit and the variance of the residuals it
/// is scaled by: `JᵀJ` and SS/df for least squares, the Fisher information with a dispersion
/// of 1 (or the Pearson χ²/df for quasi-Poisson) for Poisson regression.
fn information(problem: &Problem<'_>, opts: &FitOptions, out: &LmOutput, df: f64) -> (Matrix, f64) {
    if opts.method != FitMethod::Poisson {
        return (out.jac.gram(), if df > 0.0 { out.ss / df } else { f64::NAN });
    }
    // The inverse of the Fisher information Σ (∂μ/∂θ)(∂μ/∂θ)ᵀ / μ: the Jacobian of the
    // Pearson residuals (y − μ)/√μ̂, μ̂ fixed at the fit.
    let n = problem.n_points();
    let mut mu = Vec::with_capacity(n);
    let mut buf = Vec::new();
    for (s, set) in problem.sets.iter().enumerate() {
        problem.locals(s, &out.theta, &mut buf);
        mu.extend(set.x.iter().map(|&x| problem.model.eval(x, &buf).max(1e-12)));
    }
    let pearson = |t: &[f64], o: &mut Vec<f64>| -> bool {
        o.clear();
        let mut buf = Vec::new();
        for (s, set) in problem.sets.iter().enumerate() {
            problem.locals(s, t, &mut buf);
            for (&x, &y) in set.x.iter().zip(&set.y) {
                let f = problem.model.eval(x, &buf);
                // The point's index is the number of residuals written so far.
                let Some(m) = mu.get(o.len()) else { return false };
                if !f.is_finite() {
                    return false;
                }
                o.push((y - f) / m.sqrt());
            }
        }
        true
    };
    let mut r = Vec::new();
    let chi2 = if pearson(&out.theta, &mut r) { r.iter().map(|e| e * e).sum() } else { f64::NAN };
    let s2 = if !opts.quasi_poisson {
        1.0
    } else if df > 0.0 {
        chi2 / df
    } else {
        f64::NAN
    };
    (jacobian(&pearson, &out.theta, n, &problem.bounds).gram(), s2)
}

/// How the fit ended: not converged, a perfect fit, a parameter at a constraint, an
/// ambiguous fit (a parameter the data do not determine), or a normal convergence.
fn fit_status(problem: &Problem<'_>, out: &LmOutput, a: &Matrix, dependency: &[f64]) -> FitStatus {
    let p = problem.initial.len();
    let ys: Vec<f64> = problem.sets.iter().flat_map(|s| s.y.iter().copied()).collect();
    let ym = ys.iter().sum::<f64>() / ys.len() as f64;
    let sst: f64 = ys.iter().map(|y| (y - ym).powi(2)).sum();
    let hit = out.theta.iter().zip(&problem.bounds).any(|(t, (lo, hi))| {
        (lo.is_finite() && (t - lo).abs() <= 1e-9 * lo.abs().max(1.0))
            || (hi.is_finite() && (t - hi).abs() <= 1e-9 * hi.abs().max(1.0))
    });
    if !out.converged {
        FitStatus::NotConverged
    } else if out.ss <= 1e-20 * sst.max(1e-300) {
        FitStatus::PerfectFit
    } else if hit {
        FitStatus::HitConstraint
    } else if dependency.iter().any(|d| *d > 0.9999) || a.cholesky().is_err() && p > 0 {
        FitStatus::Ambiguous
    } else {
        FitStatus::Converged
    }
}

/// Inverse of `JᵀJ` for the covariance of the parameters. `JᵀJ` is first scaled to a unit
/// diagonal (the parameters have different units); a direction whose eigenvalue is below 1e-10
/// of the largest is not determined by the data (a slope going to infinity with a single point
/// on the steep part of the curve, a parameter without effect) and gets an infinite variance:
/// a pseudo-inverse would give 0 there, and the parameters involved would look precise, with a
/// dependency of 0 instead of 1.
fn undetermined_inverse(a: &Matrix) -> Matrix {
    let p = a.rows();
    let d: Vec<f64> = (0..p).map(|i| a[(i, i)]).collect();
    let scale: Vec<f64> = d.iter().map(|v| if *v > 0.0 { 1.0 / v.sqrt() } else { 0.0 }).collect();
    let mut s = Matrix::zeros(p, p);
    for i in 0..p {
        for j in 0..p {
            s[(i, j)] = a[(i, j)] * scale[i] * scale[j];
        }
    }
    let eig = s.sym_eigen();
    let tol = eig.values.iter().fold(0.0_f64, |m, v| m.max(v.abs())) * 1e-10;
    let mut out = Matrix::zeros(p, p);
    for (k, &lam) in eig.values.iter().enumerate() {
        for i in 0..p {
            for j in 0..p {
                let (vi, vj) = (eig.vectors[(i, k)], eig.vectors[(j, k)]);
                out[(i, j)] += if lam > tol {
                    vi * vj / lam
                } else if vi.abs() > 1e-8 && vj.abs() > 1e-8 {
                    f64::INFINITY * (vi * vj).signum()
                } else {
                    0.0
                };
            }
        }
    }
    for i in 0..p {
        for j in 0..p {
            out[(i, j)] = if d[i] > 0.0 && d[j] > 0.0 {
                out[(i, j)] * scale[i] * scale[j]
            } else if i == j {
                f64::INFINITY
            } else {
                0.0
            };
        }
    }
    out
}

/// Unweighted residuals `y − f` per data set.
pub fn raw_residuals(problem: &Problem<'_>, theta: &[f64]) -> Vec<Vec<f64>> {
    let mut buf = Vec::new();
    problem
        .sets
        .iter()
        .enumerate()
        .map(|(s, set)| {
            problem.locals(s, theta, &mut buf);
            set.x.iter().zip(&set.y).map(|(x, y)| y - problem.model.eval(*x, &buf)).collect()
        })
        .collect()
}

/// Profile-likelihood (asymmetric) confidence interval of free parameter `index`.
/// Returns `None` for a bound that could not be determined ("very wide").
pub fn profile_ci(
    problem: &Problem<'_>,
    opts: &FitOptions,
    best: &FitResult,
    index: usize,
    confidence: f64,
) -> (Option<f64>, Option<f64>) {
    let p = best.params.len();
    if best.df <= 0.0 || p == 0 {
        return (None, None);
    }
    let fcrit = FisherF::new(1.0, best.df).quantile(confidence);
    // Beyond 100 asymptotic half-widths (100·t*·SE, t* = √F*) the profile is nearly flat:
    // where it crosses the target depends on rounding and on how far each refit went, and a
    // bound found there would be an arbitrary number. Such a bound is unknown.
    let reach = 100.0 * fcrit.sqrt() * best.se[index];
    let reach = if reach.is_finite() && reach > 0.0 { reach } else { f64::INFINITY };
    let others: Vec<usize> = (0..p).filter(|&j| j != index).collect();
    let center = best.params[index];
    let profile = Profile {
        problem,
        opts: FitOptions {
            max_iterations: 1000,
            method: if opts.method == FitMethod::Robust {
                FitMethod::LeastSquares
            } else {
                opts.method
            },
            ..*opts
        },
        robust: best.robust_weights.clone(),
        index,
        bounds: others.iter().map(|&j| problem.bounds[j]).collect(),
        best_others: others.iter().map(|&j| best.params[j]).collect(),
        others,
        target: best.ss * (1.0 + fcrit / best.df),
        center,
        step0: if best.se[index].is_finite() && best.se[index] > 0.0 {
            best.se[index]
        } else {
            center.abs().max(1.0) * 0.1
        },
        reach,
    };
    (profile.search(-1.0), profile.search(1.0))
}

/// The profile of the sum of squares along one parameter: the other parameters are refitted
/// at each value of it, and the bounds lie where the minimum reaches `target`.
struct Profile<'a> {
    problem: &'a Problem<'a>,
    /// Options of the refits (least squares, many iterations).
    opts: FitOptions,
    /// Weights of the robust fit, kept fixed.
    robust: Vec<Vec<f64>>,
    /// The parameter profiled.
    index: usize,
    /// The other parameters, their bounds and their values at the best fit.
    others: Vec<usize>,
    bounds: Vec<(f64, f64)>,
    best_others: Vec<f64>,
    /// Sum of squares at the confidence limits.
    target: f64,
    /// Best-fit value of the parameter, and the first step of the search away from it.
    center: f64,
    step0: f64,
    /// Farthest distance from `center` where a bound is looked for.
    reach: f64,
}

impl Profile<'_> {
    /// Minimum sum of squares with the parameter at `value`, the others refitted from `start`
    /// (left at their new values).
    fn refit_from(&self, value: f64, start: &mut Vec<f64>) -> Option<f64> {
        let p = self.others.len() + 1;
        let res = |t: &[f64], o: &mut Vec<f64>| {
            let mut full = vec![0.0; p];
            full[self.index] = value;
            for (k, &j) in self.others.iter().enumerate() {
                full[j] = t[k];
            }
            residuals(self.problem, &full, &self.opts, &self.robust, o)
        };
        let out = lm(&res, start, &self.bounds, &self.opts).ok()?;
        *start = out.theta.clone();
        Some(out.ss)
    }

    /// The refit at `value`, from `first` (the refit at the last value inside the interval);
    /// when it reaches the target, again from other starts, the lowest sum of squares
    /// counting. A refit can stop in another valley of the sum of squares (a slope going to
    /// infinity), or short of the minimum when a parameter's effect on the curve has fallen
    /// below rounding (its numerical derivative is zero): either would put a false bound
    /// there. A value where the curve cannot be computed from either start (an exponential
    /// that overflows) leaves the bound unknown: the target is not reached within the values
    /// the curve can take.
    fn refit(&self, value: f64, first: &[f64]) -> Option<(f64, Vec<f64>)> {
        let mut st = first.to_vec();
        let mut best = self.refit_from(value, &mut st).map(|s| (s, st));
        if best.as_ref().is_some_and(|(s, _)| *s < self.target) {
            return best;
        }
        // Again from the best fit, then from the best fit with one other parameter multiplied
        // or divided by 10 (the profile is a minimum over the other parameters: with weights
        // 1/Y² and few points, a lower valley can lie far from the path), until a refit falls
        // below the target.
        let mut starts = vec![self.best_others.clone()];
        for j in 0..self.best_others.len() {
            for f in [10.0, 0.1] {
                let mut s0 = self.best_others.clone();
                s0[j] *= f;
                starts.push(s0);
            }
        }
        for mut s0 in starts {
            if let Some(s) = self.refit_from(value, &mut s0)
                && best.as_ref().is_none_or(|(b, _)| s < *b)
            {
                best = Some((s, s0));
            }
            if best.as_ref().is_some_and(|(s, _)| *s < self.target) {
                break;
            }
        }
        best
    }

    /// The bound on the side `dir` (−1 or +1), or `None` when it is unknown.
    fn search(&self, dir: f64) -> Option<f64> {
        let (lo_b, hi_b) = self.problem.bounds[self.index];
        // Every refit starts from the refit at the last value inside the interval, never from
        // one beyond the bound.
        let mut inside = self.best_others.clone();
        let mut prev = self.center;
        let mut step = self.step0;
        for _ in 0..40 {
            let last = step >= self.reach;
            let cand = self.center + dir * step.min(self.reach);
            if cand < lo_b || cand > hi_b {
                return None;
            }
            let (ss, st) = self.refit(cand, &inside)?;
            if ss < self.target {
                if last {
                    return None;
                }
                inside = st;
                prev = cand;
                step *= 1.6;
                continue;
            }
            // Bisection between prev (inside) and cand (outside).
            let (mut a, mut b) = (prev, cand);
            for _ in 0..40 {
                let m = 0.5 * (a + b);
                let (s, st) = self.refit(m, &inside)?;
                if s >= self.target {
                    b = m;
                } else {
                    a = m;
                    inside = st;
                }
                if (b - a).abs() <= 1e-7 * m.abs().max(1e-12) {
                    break;
                }
            }
            // The crossing stands if the refit at b from the refit just inside it confirms
            // it; otherwise the search goes on outward from b.
            let (sb, st) = self.refit(b, &inside)?;
            if sb >= self.target {
                return Some(0.5 * (a + b));
            }
            if last {
                return None;
            }
            inside = st;
            prev = b;
            step *= 1.6;
        }
        None
    }
}

/// Corrected Akaike information criterion of a least-squares fit with `k` parameters
/// (one is added for the variance, as is conventional).
pub fn aicc(ss: f64, n: usize, k: usize) -> f64 {
    let n = n as f64;
    let k = k as f64 + 1.0;
    n * (ss / n).ln() + 2.0 * k + 2.0 * k * (k + 1.0) / (n - k - 1.0)
}

/// Comparison of two nested models by the extra sum-of-squares F test.
/// Returns `(F, DFn, DFd, P)`.
pub fn extra_ss_f_test(
    ss_simple: f64,
    df_simple: f64,
    ss_complex: f64,
    df_complex: f64,
) -> (f64, f64, f64, f64) {
    let dfn = df_simple - df_complex;
    let f = ((ss_simple - ss_complex) / dfn) / (ss_complex / df_complex);
    (f, dfn, df_complex, f_sf(f, dfn, df_complex))
}

/// AICc comparison. Returns `(AICc simple, AICc complex, probability simple is correct)`.
pub fn compare_aicc(ss1: f64, k1: usize, ss2: f64, k2: usize, n: usize) -> (f64, f64, f64) {
    let a1 = aicc(ss1, n, k1);
    let a2 = aicc(ss2, n, k2);
    let d = a2 - a1;
    let p1 = (0.5 * d).exp() / (1.0 + (0.5 * d).exp());
    (
        a1,
        a2,
        if p1.is_finite() {
            p1
        } else if d > 0.0 {
            1.0
        } else {
            0.0
        },
    )
}

/// Lack-of-fit test from the replicates. `groups` are the residuals grouped by identical X.
/// Returns `(F, DFn, DFd, P)` or `None` when there are no replicates.
pub fn replicates_test(
    y_groups: &[Vec<f64>],
    ss_residual: f64,
    n_params: usize,
) -> Option<(f64, f64, f64, f64)> {
    let n: usize = y_groups.iter().map(Vec::len).sum();
    let k = y_groups.len();
    let ss_pe: f64 = y_groups
        .iter()
        .map(|g| {
            let m = g.iter().sum::<f64>() / g.len() as f64;
            g.iter().map(|v| (v - m).powi(2)).sum::<f64>()
        })
        .sum();
    let df_pe = (n - k) as f64;
    let df_lack = k as f64 - n_params as f64;
    if df_pe <= 0.0 || df_lack <= 0.0 || ss_pe <= 0.0 {
        return None;
    }
    let f = ((ss_residual - ss_pe) / df_lack) / (ss_pe / df_pe);
    Some((f, df_lack, df_pe, f_sf(f, df_lack, df_pe)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exp_decay(x: f64, p: &[f64]) -> f64 {
        p[0] * (-p[1] * x).exp() + p[2]
    }

    #[test]
    fn fits_exponential_decay() {
        let xs: Vec<f64> = (0..20).map(|i| i as f64 * 0.5).collect();
        let ys: Vec<f64> = xs
            .iter()
            .enumerate()
            .map(|(i, &x)| 100.0 * (-0.3 * x).exp() + 10.0 + if i % 2 == 0 { 0.5 } else { -0.5 })
            .collect();
        let model = exp_decay;
        let problem = Problem {
            model: &model,
            sets: vec![FitSet { x: xs, y: ys, sd: None }],
            mapping: vec![vec![ParamRef::Free(0), ParamRef::Free(1), ParamRef::Free(2)]],
            initial: vec![50.0, 1.0, 0.0],
            bounds: vec![(f64::NEG_INFINITY, f64::INFINITY); 3],
        };
        let r = fit(&problem, &FitOptions::default()).unwrap();
        assert_eq!(r.status, FitStatus::Converged);
        assert!((r.params[0] - 100.0).abs() < 1.0);
        assert!((r.params[1] - 0.3).abs() < 0.01);
        assert!((r.params[2] - 10.0).abs() < 0.5);
        let (lo, hi) = profile_ci(&problem, &FitOptions::default(), &r, 1, 0.95);
        let (lo, hi) = (lo.unwrap(), hi.unwrap());
        assert!(lo < r.params[1] && hi > r.params[1]);
    }

    #[test]
    fn a_parameter_with_a_tiny_column_of_the_jacobian_still_moves() {
        // Y = A·1e-15·X + B with A = 3e15: the column of A in J is 1e-15·X, so diag(JᵀJ) is
        // about 1e-28. A floor of 1e-12 on the damping divided its steps by thousands and the
        // fit crept and stopped short; Marquardt's scaling by the diagonal itself reaches the
        // solution in a few steps.
        let model = |x: f64, p: &[f64]| p[0] * 1e-15 * x + p[1];
        let xs: Vec<f64> = (0..10).map(f64::from).collect();
        let ys: Vec<f64> = xs.iter().map(|x| 3.0 * x + 1.0 + 0.01 * (x * 2.3).sin()).collect();
        let problem = Problem {
            model: &model,
            sets: vec![FitSet { x: xs, y: ys, sd: None }],
            mapping: vec![vec![ParamRef::Free(0), ParamRef::Free(1)]],
            initial: vec![1e15, 0.0],
            bounds: vec![(f64::NEG_INFINITY, f64::INFINITY); 2],
        };
        let r = fit(&problem, &FitOptions::default()).unwrap();
        assert_eq!(r.status, FitStatus::Converged);
        assert!((r.params[0] / 3e15 - 1.0).abs() < 1e-3, "A = {}", r.params[0]);
        assert!(r.iterations < 20, "{} iterations", r.iterations);
    }

    #[test]
    fn profile_reaches_the_bound_when_two_parameters_nearly_cancel() {
        // Case nonlin-1009-1230 of the weekly campaign: Y = (Y0 − P)·exp(−K·X) + P, 99%
        // profile interval of K. At its lower bound (K = −2.6997) the curve is flat but for
        // the last point, Y0 − P is about 1e-11 and the columns of Y0 and P in J are opposite
        // to 11 digits. At a given K the model is linear, which gives the bound exactly.
        let model = |x: f64, p: &[f64]| (p[0] - p[2]) * (-p[1] * x).exp() + p[2];
        let problem = Problem {
            model: &model,
            sets: vec![FitSet {
                x: vec![
                    0.0, 1.4285714, 2.8571429, 4.2857143, 5.7142857, 7.1428571, 8.5714286, 10.0,
                ],
                y: vec![
                    105.79589, 50.558535, 28.922675, 64.473235, 7.2697291, 11.577942, 10.320524,
                    13.448282,
                ],
                sd: None,
            }],
            mapping: vec![vec![ParamRef::Free(0), ParamRef::Free(1), ParamRef::Free(2)]],
            initial: vec![112.4, 0.5872, 9.1],
            bounds: vec![(f64::NEG_INFINITY, f64::INFINITY); 3],
        };
        let r = fit(&problem, &FitOptions::default()).unwrap();
        let (lo, hi) = profile_ci(&problem, &FitOptions::default(), &r, 1, 0.99);
        assert!((lo.unwrap() + 2.699_664_9).abs() < 1e-5, "{lo:?}");
        assert_eq!(hi, None);
    }

    /// Regression test (nonlin-2049-302): with weights 1/Y², a refit that strays beyond 1e154 squared
    /// the curve into infinity. The weight was 0, the points no longer counted, and the false
    /// minimum pushed the bounds outward: 43.957 instead of 53.852 for Y0 of the second data set.
    /// Reference values: global search on the same criterion.
    #[test]
    fn profile_ignores_curves_whose_square_overflows() {
        let model = |x: f64, p: &[f64]| (p[0] - p[1]) * (-p[2] * x).exp() + p[1];
        let set = |x: &[f64], y: &[f64]| FitSet { x: x.to_vec(), y: y.to_vec(), sd: None };
        let free = ParamRef::Free;
        let problem = Problem {
            model: &model,
            sets: vec![
                set(
                    &[1.4285714, 2.8571429, 4.2857143, 5.7142857, 10.0],
                    &[49.891087, 37.958238, 18.040011, 18.945729, 13.115924],
                ),
                set(
                    &[1.4285714, 2.8571429, 4.2857143, 5.7142857, 7.1428571, 8.5714286, 10.0],
                    &[62.772858, 39.141201, 15.626579, 18.942924, 24.960855, 19.298672, 14.616419],
                ),
            ],
            mapping: vec![vec![free(0), free(1), free(2)], vec![free(3), free(4), free(2)]],
            initial: vec![88.82, 13.48, 0.4674, 97.37, 14.65],
            bounds: vec![(f64::NEG_INFINITY, f64::INFINITY); 5],
        };
        let opts = FitOptions { weighting: Weighting::RelativeY2, ..Default::default() };
        let r = fit(&problem, &opts).unwrap();
        for (index, exact) in [(0, 46.350_90), (1, -5.616_78), (3, 53.852_37)] {
            let (lo, _) = profile_ci(&problem, &opts, &r, index, 0.95);
            assert!((lo.unwrap() - exact).abs() < 1e-4, "{index}: {lo:?} instead of {exact}");
        }
        // A point far below a huge curve counts for 1, as in exact arithmetic.
        for w in [Weighting::RelativeY2, Weighting::PowerY(2.0)] {
            assert!((root_weight(w, 1.0, -1e200, None) * 1e200 - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn poisson_standard_errors_are_those_of_the_fisher_information() {
        // Counts μ = A·exp(k·x): SE from I = Σ (∂μ/∂θ)(∂μ/∂θ)ᵀ / μ, dispersion 1; the
        // quasi-Poisson option scales them by √(Pearson χ²/df).
        let model = |x: f64, p: &[f64]| p[0] * (p[1] * x).exp();
        let xs: Vec<f64> = (0..10).map(f64::from).collect();
        let ys = vec![3.0, 4.0, 4.0, 7.0, 6.0, 11.0, 12.0, 15.0, 22.0, 26.0];
        let problem = Problem {
            model: &model,
            sets: vec![FitSet { x: xs.clone(), y: ys.clone(), sd: None }],
            mapping: vec![vec![ParamRef::Free(0), ParamRef::Free(1)]],
            initial: vec![3.0, 0.2],
            bounds: vec![(f64::NEG_INFINITY, f64::INFINITY); 2],
        };
        let opts = FitOptions { method: FitMethod::Poisson, ..Default::default() };
        let r = fit(&problem, &opts).unwrap();
        let (a, k) = (r.params[0], r.params[1]);
        let (mut i00, mut i01, mut i11) = (0.0, 0.0, 0.0);
        for &x in &xs {
            let e = (k * x).exp();
            let mu = a * e;
            i00 += e * e / mu;
            i01 += e * a * x * e / mu;
            i11 += (a * x * e).powi(2) / mu;
        }
        let det = i00 * i11 - i01 * i01;
        let (se_a, se_k) = ((i11 / det).sqrt(), (i00 / det).sqrt());
        assert!((r.se[0] - se_a).abs() < 1e-4 * se_a, "{} {se_a}", r.se[0]);
        assert!((r.se[1] - se_k).abs() < 1e-4 * se_k, "{} {se_k}", r.se[1]);
        let chi2: f64 = xs
            .iter()
            .zip(&ys)
            .map(|(&x, &y)| {
                let mu = a * (k * x).exp();
                (y - mu).powi(2) / mu
            })
            .sum();
        let q = fit(&problem, &FitOptions { quasi_poisson: true, ..opts }).unwrap();
        let scale = (chi2 / 8.0).sqrt();
        assert!((q.se[1] - se_k * scale).abs() < 1e-4 * se_k * scale);
    }

    #[test]
    fn global_fit_shares_parameter() {
        let model = |x: f64, p: &[f64]| p[0] * x + p[1];
        let problem = Problem {
            model: &model,
            sets: vec![
                FitSet { x: vec![0.0, 1.0, 2.0], y: vec![1.0, 3.0, 5.0], sd: None },
                FitSet { x: vec![0.0, 1.0, 2.0], y: vec![2.0, 4.0, 6.0], sd: None },
            ],
            mapping: vec![
                vec![ParamRef::Free(0), ParamRef::Free(1)],
                vec![ParamRef::Free(0), ParamRef::Free(2)],
            ],
            initial: vec![1.0, 0.0, 0.0],
            bounds: vec![(f64::NEG_INFINITY, f64::INFINITY); 3],
        };
        let r = fit(&problem, &FitOptions::default()).unwrap();
        assert!((r.params[0] - 2.0).abs() < 1e-6);
        assert!((r.params[1] - 1.0).abs() < 1e-6);
        assert!((r.params[2] - 2.0).abs() < 1e-6);
    }

    #[test]
    fn robust_ignores_outlier() {
        let model = |x: f64, p: &[f64]| p[0] * x + p[1];
        let x: Vec<f64> = (0..12).map(f64::from).collect();
        let mut y: Vec<f64> = x.iter().map(|v| 2.0 * v + 1.0 + 0.1 * (v * 1.7).sin()).collect();
        y[6] = 60.0;
        let problem = Problem {
            model: &model,
            sets: vec![FitSet { x, y, sd: None }],
            mapping: vec![vec![ParamRef::Free(0), ParamRef::Free(1)]],
            initial: vec![1.0, 0.0],
            bounds: vec![(f64::NEG_INFINITY, f64::INFINITY); 2],
        };
        let opts = FitOptions { method: FitMethod::Robust, ..Default::default() };
        let r = fit(&problem, &opts).unwrap();
        assert!((r.params[0] - 2.0).abs() < 0.1, "{:?}", r.params);
    }
}
