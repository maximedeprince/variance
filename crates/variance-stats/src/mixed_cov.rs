//! Profiled REML estimation for general linear mixed-effects covariance structures:
//! random slopes (correlated and uncorrelated), first-order autoregressive `AR(1)`,
//! heterogeneous diagonal variances, and unstructured within-subject covariance matrices.

use crate::error::{StatsResult, invalid, not_enough};
use crate::linalg::Matrix;
use crate::mixed::{MixedModel, check_residual_variance, fit_random_intercept};

/// Within-subject covariance structure of a linear mixed-effects model fitted by REML.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CovarianceStructure {
    /// Compound symmetry via a random intercept per subject: `(1 | subject)`.
    #[default]
    CompoundSymmetry,
    /// Correlated random intercept and random slope: `(1 + t | subject)`.
    RandomSlope,
    /// Uncorrelated random intercept and random slope: `(1 + t || subject)`.
    RandomSlopeDiagonal,
    /// First-order autoregressive marginal covariance `AR(1)`: `Cov(e_j, e_k) = σ² ρ^|o_j − o_k|`.
    Ar1,
    /// Heterogeneous diagonal variances per occasion (zero within-subject correlation).
    Diagonal,
    /// Unstructured symmetric positive-definite covariance across repeated occasions.
    Unstructured,
}

impl CovarianceStructure {
    /// Parses a parameter key (`"cs"`, `"random_slope"`, `"random_slope_diag"`, `"ar1"`,
    /// `"diag"`, `"unstructured"`).
    pub fn from_key(key: &str) -> Self {
        match key {
            "random_slope" => Self::RandomSlope,
            "random_slope_diag" => Self::RandomSlopeDiagonal,
            "ar1" => Self::Ar1,
            "diag" => Self::Diagonal,
            "unstructured" => Self::Unstructured,
            _ => Self::CompoundSymmetry,
        }
    }

    /// Short description shown in results tables.
    pub fn label(self) -> &'static str {
        match self {
            Self::CompoundSymmetry => "Compound symmetry (random intercept)",
            Self::RandomSlope => "Random intercept + slope (correlated)",
            Self::RandomSlopeDiagonal => "Random intercept + slope (uncorrelated)",
            Self::Ar1 => "Autoregressive AR(1)",
            Self::Diagonal => "Diagonal (heterogeneous variances)",
            Self::Unstructured => "Unstructured",
        }
    }
}

/// Fitted linear mixed-effects model with a configurable covariance structure.
#[derive(Debug, Clone)]
pub struct StructuredMixedModel {
    /// Base fixed-effect estimates, covariance, log-likelihood, and residual variance.
    pub base: MixedModel,
    /// Covariance structure used.
    pub structure: CovarianceStructure,
    /// Random-slope variance `σ²_slope` (`NaN` unless a random-slope structure is fitted).
    pub sigma2_slope: f64,
    /// Correlation between random intercept and slope (`NaN` unless `RandomSlope`).
    pub corr_intercept_slope: f64,
    /// Autoregressive correlation `ρ` (`NaN` unless `Ar1`).
    pub rho_ar1: f64,
    /// Per-occasion variances `σ²_k` (populated for `Diagonal` and `Unstructured`).
    pub occasion_variances: Vec<f64>,
    /// Full `K × K` estimated covariance matrix (populated for `Unstructured`).
    pub covariance_matrix: Option<Matrix>,
    /// Extra covariance parameters relative to the OLS null model `σ² I`.
    pub lrt_df: f64,
}

impl StructuredMixedModel {
    /// Likelihood-ratio test of the covariance structure against OLS (`σ² I`).
    /// For compound symmetry (`σ²_s ≥ 0` on the boundary), uses the standard 50:50 mixture
    /// `0.5 * P(χ²(1) ≥ chi)`; for all other structures uses `χ²(lrt_df)`.
    pub fn covariance_lrt(&self) -> (f64, f64) {
        if self.structure == CovarianceStructure::CompoundSymmetry {
            return self.base.subject_lrt();
        }
        let chi = (2.0 * (self.base.reml_log_lik - self.base.reml_log_lik_null)).max(0.0);
        (chi, crate::dist::chi2_sf(chi, self.lrt_df.max(1.0)))
    }
}

/// Pre-grouped data for profiled REML evaluation across subject blocks.
struct StructuredData<'a> {
    y: &'a [f64],
    x: &'a [Vec<f64>],
    groups: Vec<Vec<usize>>,
    occasion: &'a [usize],
    slope: &'a [f64],
    p: usize,
    k_occ: usize,
}

/// Profiled REML evaluation at one covariance parameter vector.
struct BlockEval {
    log_lik: f64,
    beta: Vec<f64>,
    w: Matrix,
    r: f64,
}

/// Solves `L z = b` for lower-triangular `L`.
fn solve_lower(l: &Matrix, b: &[f64]) -> Vec<f64> {
    let n = b.len();
    let mut z = vec![0.0; n];
    for i in 0..n {
        let mut s = b[i];
        for j in 0..i {
            s -= l[(i, j)] * z[j];
        }
        z[i] = s / l[(i, i)];
    }
    z
}

impl StructuredData<'_> {
    /// Evaluates the exact profiled REML log-likelihood given a per-subject relative covariance
    /// matrix `V_i` (`Cov(y_i) = σ² V_i`).
    fn eval(&self, build_v: &impl Fn(&[usize]) -> Matrix) -> StatsResult<BlockEval> {
        let p = self.p;
        let mut w = Matrix::zeros(p, p);
        let mut u = vec![0.0; p];
        let mut log_det_v = 0.0;
        let mut whitened: Vec<(Vec<f64>, Vec<Vec<f64>>)> = Vec::with_capacity(self.groups.len());
        for g in &self.groups {
            let m = g.len();
            let v = build_v(g);
            let l = v.cholesky()?;
            for i in 0..m {
                log_det_v += 2.0 * l[(i, i)].ln();
            }
            let yi: Vec<f64> = g.iter().map(|&k| self.y[k]).collect();
            let yt = solve_lower(&l, &yi);
            let mut xt = Vec::with_capacity(p);
            for a in 0..p {
                let col: Vec<f64> = g.iter().map(|&k| self.x[k][a]).collect();
                xt.push(solve_lower(&l, &col));
            }
            for a in 0..p {
                u[a] += xt[a].iter().zip(&yt).map(|(c, y)| c * y).sum::<f64>();
                for b in a..p {
                    let dot: f64 = xt[a].iter().zip(&xt[b]).map(|(ca, cb)| ca * cb).sum();
                    w[(a, b)] += dot;
                    if a != b {
                        w[(b, a)] += dot;
                    }
                }
            }
            whitened.push((yt, xt));
        }
        let beta = w.solve_spd(&u)?;
        let lw = w.cholesky()?;
        let log_det_w: f64 = 2.0 * lw.diag().iter().map(|d| d.ln()).sum::<f64>();
        let mut r = 0.0;
        for (yt, xt) in &whitened {
            for i in 0..yt.len() {
                let fit: f64 = (0..p).map(|a| xt[a][i] * beta[a]).sum();
                let e = yt[i] - fit;
                r += e * e;
            }
        }
        let dof = (self.y.len() - p) as f64;
        let s2 = (r / dof).max(1e-300);
        let log_lik =
            -0.5 * (dof * (std::f64::consts::TAU * s2).ln() + log_det_v + log_det_w + dof);
        Ok(BlockEval { log_lik, beta, w, r })
    }

    /// Evaluates the OLS null model (`V_i = I`).
    fn eval_null(&self) -> f64 {
        self.eval(&|g| Matrix::identity(g.len())).map_or(f64::NEG_INFINITY, |e| e.log_lik)
    }

    /// OLS residuals (for constructing empirical covariance starting values).
    fn ols_residuals(&self) -> Vec<f64> {
        let Ok(e) = self.eval(&|g| Matrix::identity(g.len())) else {
            return vec![0.0; self.y.len()];
        };
        (0..self.y.len())
            .map(|i| self.y[i] - self.x[i].iter().zip(&e.beta).map(|(a, b)| a * b).sum::<f64>())
            .collect()
    }
}

/// 1D maximization over `[lo, hi]` using a uniform grid followed by golden-section search.
fn maximize_1d(lo: f64, hi: f64, steps: usize, f: &impl Fn(f64) -> f64) -> (f64, f64) {
    let mut best_x = 0.0f64.clamp(lo, hi);
    let mut best_v = f(best_x);
    let step = (hi - lo) / steps as f64;
    for i in 0..=steps {
        let x = lo + step * i as f64;
        let v = f(x);
        if v > best_v {
            best_v = v;
            best_x = x;
        }
    }
    let (mut a, mut b) = ((best_x - step).max(lo), (best_x + step).min(hi));
    let phi = (5f64.sqrt() - 1.0) / 2.0;
    let (mut c, mut d) = (b - phi * (b - a), a + phi * (b - a));
    let (mut fc, mut fd) = (f(c), f(d));
    for _ in 0..90 {
        if fc > fd {
            b = d;
            d = c;
            fd = fc;
            c = b - phi * (b - a);
            fc = f(c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + phi * (b - a);
            fd = f(d);
        }
        if (b - a).abs() < 1e-11 {
            break;
        }
    }
    let xm = 0.5 * (a + b);
    let fm = f(xm);
    if fm > best_v { (xm, fm) } else { (best_x, best_v) }
}

/// Projects `x` onto `[lb_j, +∞)`.
fn clamp_lower(x: &mut [f64], lb: &[f64]) {
    for (v, &lo) in x.iter_mut().zip(lb) {
        if *v < lo {
            *v = lo;
        }
    }
}

/// Projected BFGS maximizer with central-difference gradients and Armijo backtracking.
fn bfgs_maximize(start: &[f64], lb: &[f64], f: &impl Fn(&[f64]) -> f64) -> (Vec<f64>, f64) {
    let d = start.len();
    let mut x = start.to_vec();
    clamp_lower(&mut x, lb);
    let mut fx = f(&x);
    if !fx.is_finite() {
        return (x, fx);
    }
    let mut h_inv = Matrix::identity(d);
    let grad = |pt: &[f64]| -> Vec<f64> {
        let mut g = vec![0.0; d];
        for j in 0..d {
            let eps = 1e-5 * pt[j].abs().max(1.0);
            let mut xp = pt.to_vec();
            let mut xm = pt.to_vec();
            xp[j] += eps;
            xm[j] = (pt[j] - eps).max(lb[j]);
            let dx = xp[j] - xm[j];
            if dx > 0.0 {
                let (fp, fm) = (f(&xp), f(&xm));
                if fp.is_finite() && fm.is_finite() {
                    g[j] = (fp - fm) / dx;
                }
            }
        }
        g
    };
    let mut g = grad(&x);
    for _ in 0..120 {
        let mut dir = vec![0.0; d];
        for i in 0..d {
            for j in 0..d {
                dir[i] += h_inv[(i, j)] * g[j];
            }
            if x[i] <= lb[i] + 1e-12 && dir[i] < 0.0 {
                dir[i] = 0.0;
            }
        }
        let mut slope: f64 = dir.iter().zip(&g).map(|(a, b)| a * b).sum();
        if slope <= 0.0 {
            h_inv = Matrix::identity(d);
            dir = g.clone();
            for i in 0..d {
                if x[i] <= lb[i] + 1e-12 && dir[i] < 0.0 {
                    dir[i] = 0.0;
                }
            }
            slope = dir.iter().zip(&g).map(|(a, b)| a * b).sum();
            if slope <= 1e-14 {
                break;
            }
        }
        let mut alpha = 1.0;
        let mut accepted = None;
        for _ in 0..35 {
            let mut cand: Vec<f64> = x.iter().zip(&dir).map(|(xi, di)| xi + alpha * di).collect();
            clamp_lower(&mut cand, lb);
            let fc = f(&cand);
            if fc.is_finite() && fc > fx {
                accepted = Some((cand, fc));
                break;
            }
            alpha *= 0.5;
        }
        let Some((x_new, f_new)) = accepted else { break };
        let g_new = grad(&x_new);
        let s: Vec<f64> = x_new.iter().zip(&x).map(|(a, b)| a - b).collect();
        let y: Vec<f64> = g_new.iter().zip(&g).map(|(a, b)| b - a).collect();
        let sy: f64 = s.iter().zip(&y).map(|(a, b)| a * b).sum();
        let step_norm = s.iter().map(|v| v * v).sum::<f64>().sqrt();
        let df = (f_new - fx).abs();
        x = x_new;
        fx = f_new;
        g = g_new;
        if sy > 1e-14 {
            let rho = 1.0 / sy;
            let mut hy = vec![0.0; d];
            for i in 0..d {
                for j in 0..d {
                    hy[i] += h_inv[(i, j)] * y[j];
                }
            }
            let yhy: f64 = y.iter().zip(&hy).map(|(a, b)| a * b).sum();
            for i in 0..d {
                for j in 0..d {
                    h_inv[(i, j)] +=
                        (1.0 + rho * yhy) * rho * s[i] * s[j] - rho * (s[i] * hy[j] + hy[i] * s[j]);
                }
            }
        }
        if step_norm < 1e-9 && df < 1e-11 {
            break;
        }
    }
    (x, fx)
}

/// Projected Nelder-Mead polish to handle boundary solutions cleanly.
fn nelder_mead_polish(start: &[f64], lb: &[f64], f: &impl Fn(&[f64]) -> f64) -> (Vec<f64>, f64) {
    let d = start.len();
    let mut simplex: Vec<(Vec<f64>, f64)> = Vec::with_capacity(d + 1);
    let mut x0 = start.to_vec();
    clamp_lower(&mut x0, lb);
    simplex.push((x0.clone(), f(&x0)));
    for j in 0..d {
        let mut p = x0.clone();
        p[j] += 0.05 * p[j].abs().max(0.2);
        clamp_lower(&mut p, lb);
        simplex.push((p.clone(), f(&p)));
    }
    for _ in 0..400 * d.min(6) {
        simplex.sort_by(|a, b| b.1.total_cmp(&a.1));
        if (simplex[0].1 - simplex[d].1).abs() < 1e-11 {
            let spread: f64 = (1..=d)
                .map(|i| {
                    simplex[i]
                        .0
                        .iter()
                        .zip(&simplex[0].0)
                        .map(|(a, b)| (a - b).abs())
                        .fold(0.0, f64::max)
                })
                .fold(0.0, f64::max);
            if spread < 1e-8 {
                break;
            }
        }
        let mut cen = vec![0.0; d];
        for (p, _) in &simplex[..d] {
            for j in 0..d {
                cen[j] += p[j] / d as f64;
            }
        }
        let mut xr: Vec<f64> = (0..d).map(|j| 2.0 * cen[j] - simplex[d].0[j]).collect();
        clamp_lower(&mut xr, lb);
        let fr = f(&xr);
        if fr > simplex[0].1 {
            let mut xe: Vec<f64> = (0..d).map(|j| 3.0 * cen[j] - 2.0 * simplex[d].0[j]).collect();
            clamp_lower(&mut xe, lb);
            let fe = f(&xe);
            simplex[d] = if fe > fr { (xe, fe) } else { (xr, fr) };
        } else if fr > simplex[d - 1].1 {
            simplex[d] = (xr, fr);
        } else {
            let mut xc: Vec<f64> = if fr > simplex[d].1 {
                (0..d).map(|j| 0.5 * (cen[j] + xr[j])).collect()
            } else {
                (0..d).map(|j| 0.5 * (cen[j] + simplex[d].0[j])).collect()
            };
            clamp_lower(&mut xc, lb);
            let fc = f(&xc);
            if fc > simplex[d].1 {
                simplex[d] = (xc, fc);
            } else {
                let best = simplex[0].0.clone();
                for (p, val) in &mut simplex[1..] {
                    for j in 0..d {
                        p[j] = 0.5 * (best[j] + p[j]);
                    }
                    clamp_lower(p, lb);
                    *val = f(p);
                }
            }
        }
    }
    simplex.sort_by(|a, b| b.1.total_cmp(&a.1));
    simplex.remove(0)
}

/// Multi-start optimization combining projected BFGS and Nelder-Mead polish.
fn multi_start_max(starts: &[Vec<f64>], lb: &[f64], f: &impl Fn(&[f64]) -> f64) -> (Vec<f64>, f64) {
    let mut best_x = starts[0].clone();
    clamp_lower(&mut best_x, lb);
    let mut best_v = f(&best_x);
    for st in starts {
        let (x1, v1) = bfgs_maximize(st, lb, f);
        if v1 > best_v {
            best_x = x1;
            best_v = v1;
        }
    }
    let (xp, vp) = nelder_mead_polish(&best_x, lb, f);
    if vp > best_v { (xp, vp) } else { (best_x, best_v) }
}

/// Builds subject covariance `V_i = I + Z_i (Λ Λ') Z_i'` for `RandomSlope` (`(l00, l10, l11)`).
fn build_random_slope_v(g: &[usize], slope: &[f64], l00: f64, l10: f64, l11: f64) -> Matrix {
    let m = g.len();
    let g00 = l00 * l00;
    let g01 = l00 * l10;
    let g11 = l10 * l10 + l11 * l11;
    let mut v = Matrix::zeros(m, m);
    for i in 0..m {
        let ti = slope[g[i]];
        for j in 0..m {
            let tj = slope[g[j]];
            v[(i, j)] = g00 + g01 * (ti + tj) + g11 * ti * tj + if i == j { 1.0 } else { 0.0 };
        }
    }
    v
}

/// Builds the full `K × K` relative covariance matrix `L L'` from unconstrained Cholesky vector
/// `theta` (length `K*(K+1)/2 - 1`, with `L[0,0] = 1`, `L[k,k] = exp(eta_k)`, lower off-diagonals).
fn unstructured_rel_cov(k_occ: usize, theta: &[f64]) -> Matrix {
    let mut l = Matrix::zeros(k_occ, k_occ);
    l[(0, 0)] = 1.0;
    let mut idx = 0usize;
    for i in 1..k_occ {
        for j in 0..i {
            l[(i, j)] = theta[idx];
            idx += 1;
        }
        l[(i, i)] = theta[idx].clamp(-12.0, 12.0).exp();
        idx += 1;
    }
    l.mul(&l.transpose())
}

/// Extracts the initial relative Cholesky vector from OLS residuals for `Unstructured`.
fn empirical_unstructured_start(data: &StructuredData<'_>) -> Vec<f64> {
    let k = data.k_occ;
    let res = data.ols_residuals();
    let mut s = Matrix::zeros(k, k);
    let mut cnt = vec![vec![0.0; k]; k];
    for g in &data.groups {
        for &a in g {
            let oa = data.occasion[a];
            for &b in g {
                let ob = data.occasion[b];
                s[(oa, ob)] += res[a] * res[b];
                cnt[oa][ob] += 1.0;
            }
        }
    }
    let mut mean_diag = 0.0;
    for i in 0..k {
        for j in 0..k {
            if cnt[i][j] > 0.0 {
                s[(i, j)] /= cnt[i][j];
            }
        }
        mean_diag += s[(i, i)].max(1e-6);
    }
    mean_diag /= k as f64;
    for i in 0..k {
        for j in 0..k {
            s[(i, j)] *= 0.9;
        }
        s[(i, i)] += 0.1 * mean_diag;
    }
    let Ok(l) = s.cholesky() else {
        return vec![0.0; k * (k + 1) / 2 - 1];
    };
    let scale = l[(0, 0)].max(1e-6);
    let mut theta = Vec::with_capacity(k * (k + 1) / 2 - 1);
    for i in 1..k {
        for j in 0..i {
            theta.push(l[(i, j)] / scale);
        }
        theta.push((l[(i, i)] / scale).max(1e-4).ln());
    }
    theta
}

/// Converts a solved [`BlockEval`] into a [`MixedModel`].
fn finalize_base(
    data: &StructuredData<'_>,
    eval: &BlockEval,
    null_ll: f64,
    shift: f64,
    sigma2_subject: f64,
) -> StatsResult<MixedModel> {
    let w_inv = eval.w.inverse()?;
    let dof = (data.y.len() - data.p) as f64;
    let sigma2 = eval.r / dof;
    let mut cov = Matrix::zeros(data.p, data.p);
    for i in 0..data.p {
        for j in 0..data.p {
            cov[(i, j)] = sigma2 * w_inv[(i, j)];
        }
    }
    let beta =
        eval.beta.iter().enumerate().map(|(i, b)| if i == 0 { b + shift } else { *b }).collect();
    Ok(MixedModel {
        beta,
        cov_beta: cov,
        sigma2,
        sigma2_subject,
        reml_log_lik: eval.log_lik,
        reml_log_lik_null: null_ll,
        n: data.y.len(),
        subjects: data.groups.len(),
        p: data.p,
    })
}

/// Fits a random-slope model (correlated or diagonal) via exact profiled REML.
fn fit_random_slope(
    data: &StructuredData<'_>,
    null_ll: f64,
    shift: f64,
    correlated: bool,
) -> StatsResult<StructuredMixedModel> {
    let cs = fit_random_intercept(data.y, data.x, &subject_vector(data))?;
    let l0_cs = (cs.sigma2_subject / cs.sigma2.max(1e-300)).sqrt();
    let (l00, l10, l11) = if correlated {
        let f = |th: &[f64]| {
            data.eval(&|g| build_random_slope_v(g, data.slope, th[0], th[1], th[2]))
                .map_or(f64::NEG_INFINITY, |e| e.log_lik)
        };
        let lb = [0.0, f64::NEG_INFINITY, 0.0];
        let starts = vec![
            vec![l0_cs.max(0.1), 0.0, 0.2],
            vec![l0_cs.max(0.1), 0.1, 0.2],
            vec![l0_cs.max(0.1), -0.1, 0.2],
            vec![0.5, 0.0, 0.5],
            vec![l0_cs, 0.0, 0.0],
            vec![0.0, 0.0, 0.0],
        ];
        let (mut opt, mut best) = multi_start_max(&starts, &lb, &f);
        for cand in [vec![l0_cs, 0.0, 0.0], vec![0.0, 0.0, 0.0]] {
            let v = f(&cand);
            if v > best {
                best = v;
                opt = cand;
            }
        }
        (opt[0], opt[1], opt[2])
    } else {
        let f = |th: &[f64]| {
            data.eval(&|g| build_random_slope_v(g, data.slope, th[0], 0.0, th[1]))
                .map_or(f64::NEG_INFINITY, |e| e.log_lik)
        };
        let lb = [0.0, 0.0];
        let starts = vec![
            vec![l0_cs.max(0.1), 0.2],
            vec![0.5, 0.5],
            vec![0.0, 0.5],
            vec![l0_cs, 0.0],
            vec![0.0, 0.0],
        ];
        let (mut opt, mut best) = multi_start_max(&starts, &lb, &f);
        for cand in [vec![l0_cs, 0.0], vec![0.0, 0.0]] {
            let v = f(&cand);
            if v > best {
                best = v;
                opt = cand;
            }
        }
        (opt[0], 0.0, opt[1])
    };
    let eval = data.eval(&|g| build_random_slope_v(g, data.slope, l00, l10, l11))?;
    let dof = (data.y.len() - data.p) as f64;
    let s2 = eval.r / dof;
    let var_int = s2 * l00 * l00;
    let var_slope = s2 * (l10 * l10 + l11 * l11);
    let corr = if correlated && l00 > 1e-10 && (l10 * l10 + l11 * l11) > 1e-20 {
        l10 / (l10 * l10 + l11 * l11).sqrt()
    } else {
        f64::NAN
    };
    let base = finalize_base(data, &eval, null_ll, shift, var_int)?;
    Ok(StructuredMixedModel {
        base,
        structure: if correlated {
            CovarianceStructure::RandomSlope
        } else {
            CovarianceStructure::RandomSlopeDiagonal
        },
        sigma2_slope: var_slope,
        corr_intercept_slope: corr,
        rho_ar1: f64::NAN,
        occasion_variances: Vec::new(),
        covariance_matrix: None,
        lrt_df: if correlated { 3.0 } else { 2.0 },
    })
}

/// Reconstructs per-observation subject indices from `data.groups`.
fn subject_vector(data: &StructuredData<'_>) -> Vec<usize> {
    let mut s = vec![0usize; data.y.len()];
    for (sid, g) in data.groups.iter().enumerate() {
        for &k in g {
            s[k] = sid;
        }
    }
    s
}

/// Fits a first-order autoregressive `AR(1)` marginal covariance model via profiled REML.
fn fit_ar1(
    data: &StructuredData<'_>,
    null_ll: f64,
    shift: f64,
) -> StatsResult<StructuredMixedModel> {
    let build = |rho: f64| {
        move |g: &[usize]| -> Matrix {
            let m = g.len();
            let mut v = Matrix::zeros(m, m);
            for i in 0..m {
                for j in 0..m {
                    let lag = data.occasion[g[i]].abs_diff(data.occasion[g[j]]) as i32;
                    v[(i, j)] = if lag == 0 { 1.0 } else { rho.powi(lag) };
                }
            }
            v
        }
    };
    let (rho, _) = maximize_1d(-0.995, 0.995, 40, &|r| {
        data.eval(&build(r)).map_or(f64::NEG_INFINITY, |e| e.log_lik)
    });
    let eval = data.eval(&build(rho))?;
    let base = finalize_base(data, &eval, null_ll, shift, 0.0)?;
    Ok(StructuredMixedModel {
        base,
        structure: CovarianceStructure::Ar1,
        sigma2_slope: f64::NAN,
        corr_intercept_slope: f64::NAN,
        rho_ar1: rho,
        occasion_variances: Vec::new(),
        covariance_matrix: None,
        lrt_df: 1.0,
    })
}

/// Builds a diagonal heterogeneous covariance block `V_i` for one subject.
fn build_diagonal_v(g: &[usize], occasion: &[usize], delta: &[f64]) -> Matrix {
    let m = g.len();
    let mut v = Matrix::zeros(m, m);
    for i in 0..m {
        let o = occasion[g[i]];
        let d = if o == 0 { 0.0 } else { delta[o - 1].clamp(-12.0, 12.0) };
        v[(i, i)] = (2.0 * d).exp();
    }
    v
}

/// Fits heterogeneous diagonal variances per occasion via profiled REML.
fn fit_diagonal(
    data: &StructuredData<'_>,
    null_ll: f64,
    shift: f64,
) -> StatsResult<StructuredMixedModel> {
    let k = data.k_occ;
    if k < 2 {
        return Err(not_enough("diagonal covariance needs at least two occasions"));
    }
    let res = data.ols_residuals();
    let mut emp = vec![0.0_f64; k];
    let mut cnt = vec![0.0_f64; k];
    for (i, &r) in res.iter().enumerate() {
        let o = data.occasion[i];
        emp[o] += r * r;
        cnt[o] += 1.0;
    }
    let v0 = (emp[0] / cnt[0].max(1.0)).max(1e-12);
    let st_emp: Vec<f64> = (1..k)
        .map(|o| 0.5 * ((emp[o] / cnt[o].max(1.0)).max(1e-12) / v0).ln().clamp(-6.0, 6.0))
        .collect();
    let lb = vec![f64::NEG_INFINITY; k - 1];
    let starts = vec![st_emp, vec![0.0; k - 1]];
    let (delta, _) = multi_start_max(&starts, &lb, &|d| {
        data.eval(&|g| build_diagonal_v(g, data.occasion, d))
            .map_or(f64::NEG_INFINITY, |e| e.log_lik)
    });
    let eval = data.eval(&|g| build_diagonal_v(g, data.occasion, &delta))?;
    let base = finalize_base(data, &eval, null_ll, shift, 0.0)?;
    let mut occ_vars = Vec::with_capacity(k);
    occ_vars.push(base.sigma2);
    for &d in &delta {
        occ_vars.push(base.sigma2 * (2.0 * d.clamp(-12.0, 12.0)).exp());
    }
    Ok(StructuredMixedModel {
        base,
        structure: CovarianceStructure::Diagonal,
        sigma2_slope: f64::NAN,
        corr_intercept_slope: f64::NAN,
        rho_ar1: f64::NAN,
        occasion_variances: occ_vars,
        covariance_matrix: None,
        lrt_df: (k - 1) as f64,
    })
}

/// Fits an unstructured `K × K` within-subject covariance matrix via profiled REML.
fn fit_unstructured(
    data: &StructuredData<'_>,
    null_ll: f64,
    shift: f64,
) -> StatsResult<StructuredMixedModel> {
    let k = data.k_occ;
    if k < 2 {
        return Err(not_enough("unstructured covariance needs at least two occasions"));
    }
    if k > 12 {
        return Err(invalid("unstructured covariance supports at most 12 repeated occasions"));
    }
    if data.groups.len() <= k {
        return Err(not_enough(
            "unstructured covariance needs more subjects than repeated-measures occasions",
        ));
    }
    let build = |theta: &[f64]| {
        let full = unstructured_rel_cov(k, theta);
        move |g: &[usize]| -> Matrix {
            let m = g.len();
            let mut v = Matrix::zeros(m, m);
            for i in 0..m {
                let oi = data.occasion[g[i]];
                for j in 0..m {
                    v[(i, j)] = full[(oi, data.occasion[g[j]])];
                }
            }
            v
        }
    };
    let n_par = k * (k + 1) / 2 - 1;
    let lb = vec![f64::NEG_INFINITY; n_par];
    let starts = vec![empirical_unstructured_start(data), vec![0.0; n_par]];
    let (theta, _) = multi_start_max(&starts, &lb, &|th| {
        data.eval(&build(th)).map_or(f64::NEG_INFINITY, |e| e.log_lik)
    });
    let rel = unstructured_rel_cov(k, &theta);
    let eval = data.eval(&build(&theta))?;
    let base = finalize_base(data, &eval, null_ll, shift, 0.0)?;
    let mut cov_mat = Matrix::zeros(k, k);
    let mut occ_vars = Vec::with_capacity(k);
    for i in 0..k {
        for j in 0..k {
            cov_mat[(i, j)] = base.sigma2 * rel[(i, j)];
        }
        occ_vars.push(cov_mat[(i, i)]);
    }
    Ok(StructuredMixedModel {
        base,
        structure: CovarianceStructure::Unstructured,
        sigma2_slope: f64::NAN,
        corr_intercept_slope: f64::NAN,
        rho_ar1: f64::NAN,
        occasion_variances: occ_vars,
        covariance_matrix: Some(cov_mat),
        lrt_df: n_par as f64,
    })
}

/// Fits a linear mixed-effects model with the requested covariance structure by exact REML.
///
/// `occasion` gives the 0-based repeated-measures occasion index of each observation, and
/// `slope` gives the continuous covariate for random slopes (typically `occasion as f64`).
///
/// # Errors
///
/// Returns `InvalidArgument` on mismatched lengths, non-finite inputs, or unsupported matrix
/// sizes; `NotEnoughData` when degrees of freedom or subjects are insufficient; and `Singular`
/// if the model cannot be solved.
pub fn fit_mixed_structured(
    y: &[f64],
    x: &[Vec<f64>],
    subject: &[usize],
    occasion: &[usize],
    slope: &[f64],
    structure: CovarianceStructure,
) -> StatsResult<StructuredMixedModel> {
    if structure == CovarianceStructure::CompoundSymmetry {
        let base = fit_random_intercept(y, x, subject)?;
        return Ok(StructuredMixedModel {
            base,
            structure,
            sigma2_slope: f64::NAN,
            corr_intercept_slope: f64::NAN,
            rho_ar1: f64::NAN,
            occasion_variances: Vec::new(),
            covariance_matrix: None,
            lrt_df: 1.0,
        });
    }
    let n = y.len();
    let p = x.first().map_or(0, Vec::len);
    if x.len() != n || subject.len() != n || occasion.len() != n || slope.len() != n {
        return Err(invalid("inputs must all have the same length"));
    }
    if p == 0 || n <= p {
        return Err(not_enough("more values than fixed effects are needed"));
    }
    if y.iter().chain(x.iter().flatten()).chain(slope.iter()).any(|v| !v.is_finite()) {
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
    let k_occ = occasion.iter().copied().max().map_or(0, |m| m + 1);
    let has_intercept = x.iter().all(|r| r[0] == 1.0);
    let shift = if has_intercept { y[0] } else { 0.0 };
    let shifted_y: Vec<f64> = y.iter().map(|v| v - shift).collect();
    if matches!(
        structure,
        CovarianceStructure::RandomSlope | CovarianceStructure::RandomSlopeDiagonal
    ) {
        check_residual_variance(&shifted_y, x, &groups)?;
    }
    let data = StructuredData { y: &shifted_y, x, groups, occasion, slope, p, k_occ };
    let null_ll = data.eval_null();
    match structure {
        CovarianceStructure::CompoundSymmetry => unreachable!(),
        CovarianceStructure::RandomSlope => fit_random_slope(&data, null_ll, shift, true),
        CovarianceStructure::RandomSlopeDiagonal => fit_random_slope(&data, null_ll, shift, false),
        CovarianceStructure::Ar1 => fit_ar1(&data, null_ll, shift),
        CovarianceStructure::Diagonal => fit_diagonal(&data, null_ll, shift),
        CovarianceStructure::Unstructured => fit_unstructured(&data, null_ll, shift),
    }
}
