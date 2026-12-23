//! Internal consistency reliability: Cronbach's alpha (raw and standardized, with exact
//! Feldt confidence interval and per-item diagnostics) and McDonald's omega total from a
//! one-factor maximum-likelihood factor model.

use crate::Interval;
use crate::descriptive::{mean, sd};
use crate::dist::{Continuous, FisherF, chi2_sf};
use crate::error::{StatsResult, invalid, not_enough};
use crate::linalg::Matrix;
use serde::{Deserialize, Serialize};

/// Lower bound on uniquenesses in one-factor ML estimation (matches R's `factanal` default).
const UNIQUENESS_LOWER: f64 = 0.005;

/// Per-item reliability diagnostics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemReliability {
    /// Item mean (after reversal if `reversed` is true).
    pub mean: f64,
    /// Item sample standard deviation.
    pub sd: f64,
    /// Correlation between this item and the total score (including this item).
    pub item_total_r: f64,
    /// Corrected item-total (item-rest) correlation excluding this item.
    pub item_rest_r: f64,
    /// Raw Cronbach's alpha if this item is dropped (`NaN` when only 2 items exist).
    pub alpha_if_dropped_raw: f64,
    /// Standardized Cronbach's alpha if this item is dropped (`NaN` when only 2 items exist).
    pub alpha_if_dropped_std: f64,
    /// Standardized one-factor loading (`NaN` if the one-factor model was not fitted).
    pub loading: f64,
    /// Standardized uniqueness (`NaN` if the one-factor model was not fitted).
    pub uniqueness: f64,
    /// Whether this item has a negative item-rest correlation (candidate for reverse scoring).
    pub reverse_flag: bool,
    /// Whether this item was automatically reversed before scoring.
    pub reversed: bool,
}

/// Outcome of the one-factor ML model used to compute McDonald's omega total.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OmegaStatus {
    /// Model converged cleanly with interior uniquenesses.
    Converged,
    /// Model converged on the uniqueness boundary (`uniqueness <= 0.005`, Heywood case).
    Heywood,
    /// Fewer than 3 items: a one-factor model is underidentified.
    TooFewItems,
    /// Sample correlation matrix is singular or not positive definite.
    NotPositiveDefinite,
    /// Optimizer did not satisfy the convergence tolerance.
    DidNotConverge,
}

/// McDonald's omega total and one-factor ML fit summary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmegaFit {
    /// Status of the one-factor ML fit.
    pub status: OmegaStatus,
    /// Raw (unstandardized) McDonald's omega total (`NaN` if unavailable).
    pub omega_raw: f64,
    /// Standardized McDonald's omega total (`NaN` if unavailable).
    pub omega_std: f64,
    /// Standardized loadings `λ_i` (empty if unavailable).
    pub loadings: Vec<f64>,
    /// Standardized uniquenesses `ψ_i` (empty if unavailable).
    pub uniquenesses: Vec<f64>,
    /// Bartlett-corrected goodness-of-fit chi-square (`NaN` when `k < 4`).
    pub chi2: f64,
    /// Degrees of freedom `k * (k - 3) / 2` (`0` when `k < 4`).
    pub dof: usize,
    /// Goodness-of-fit P value (`NaN` when `k < 4`).
    pub p_fit: f64,
}

/// Result of Cronbach's alpha and McDonald's omega internal-consistency analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reliability {
    /// Raw (unstandardized) Cronbach's alpha.
    pub alpha_raw: f64,
    /// Standardized Cronbach's alpha (computed from the average inter-item correlation).
    pub alpha_std: f64,
    /// Exact Feldt (1965) confidence interval for `alpha_raw`.
    pub ci: Interval,
    /// Average inter-item Pearson correlation.
    pub mean_inter_item_r: f64,
    /// Mean of the total score (sum of items).
    pub total_mean: f64,
    /// Sample standard deviation of the total score.
    pub total_sd: f64,
    /// McDonald's omega total and one-factor ML model diagnostics.
    pub omega: OmegaFit,
    /// Per-item diagnostics in input item order.
    pub items: Vec<ItemReliability>,
    /// Number of complete respondents used.
    pub n: usize,
    /// Number of items analyzed.
    pub k: usize,
}

/// Collects complete rows across all items (`items[j][r]` finite for every `j`).
fn complete_item_matrix(items: &[&[f64]]) -> StatsResult<Vec<Vec<f64>>> {
    let k = items.len();
    if k < 2 {
        return Err(not_enough("reliability analysis needs at least 2 items"));
    }
    let len = items[0].len();
    if items.iter().any(|c| c.len() != len) {
        return Err(invalid("all items must have the same number of rows"));
    }
    let mut cols: Vec<Vec<f64>> = vec![Vec::new(); k];
    for r in 0..len {
        if items.iter().all(|c| c[r].is_finite()) {
            for (j, c) in items.iter().enumerate() {
                cols[j].push(c[r]);
            }
        }
    }
    if cols[0].len() < 3 {
        return Err(not_enough("at least 3 complete respondents are needed"));
    }
    Ok(cols)
}

/// Centered item values and second-order matrices.
struct ItemMoments {
    centered: Vec<Vec<f64>>,
    vars: Vec<f64>,
    cov: Matrix,
    corr: Matrix,
}

/// Computes shift-centered columns, sample variances, covariance matrix `S` and correlation
/// matrix `R`.
fn cov_and_corr(cols: &[Vec<f64>]) -> StatsResult<ItemMoments> {
    let k = cols.len();
    let n = cols[0].len();
    let denom = (n - 1) as f64;
    let mut centered: Vec<Vec<f64>> = Vec::with_capacity(k);
    let mut vars = Vec::with_capacity(k);
    for col in cols {
        let base = col[0];
        let shifted: Vec<f64> = col.iter().map(|&v| v - base).collect();
        let m = mean(&shifted);
        let c: Vec<f64> = shifted.iter().map(|&v| v - m).collect();
        let v = c.iter().map(|&x| x * x).sum::<f64>() / denom;
        if !(v.is_finite() && v > 0.0) {
            return Err(invalid("every item must vary (zero-variance item found)"));
        }
        centered.push(c);
        vars.push(v);
    }
    let mut cov = Matrix::zeros(k, k);
    let mut corr = Matrix::zeros(k, k);
    for i in 0..k {
        cov[(i, i)] = vars[i];
        corr[(i, i)] = 1.0;
        for j in (i + 1)..k {
            let s: f64 =
                centered[i].iter().zip(&centered[j]).map(|(&a, &b)| a * b).sum::<f64>() / denom;
            let r = (s / (vars[i] * vars[j]).sqrt()).clamp(-1.0, 1.0);
            cov[(i, j)] = s;
            cov[(j, i)] = s;
            corr[(i, j)] = r;
            corr[(j, i)] = r;
        }
    }
    Ok(ItemMoments { centered, vars, cov, corr })
}

/// Determines which items to reverse based on the first principal component of `corr`
/// (matching `psych::alpha(check.keys = TRUE)`).
fn detect_reversed_items(corr: &Matrix) -> Vec<bool> {
    let k = corr.rows();
    let eig = corr.sym_eigen();
    let mut v1: Vec<f64> = (0..k).map(|i| eig.vectors[(i, 0)]).collect();
    let sum: f64 = v1.iter().sum();
    if sum < 0.0 || (sum == 0.0 && v1.iter().copied().find(|&x| x != 0.0).is_some_and(|x| x < 0.0))
    {
        for x in &mut v1 {
            *x = -*x;
        }
    }
    v1.into_iter().map(|x| x < 0.0).collect()
}

/// Evaluates the one-factor ML profile objective `f(psi)`, gradient `g(psi)`, leading
/// eigenvalue `theta1`, and standardized loadings `lambda`.
fn fa1_eval(r: &Matrix, ln_det_r: f64, psi: &[f64]) -> (f64, Vec<f64>, Vec<f64>) {
    let p = psi.len();
    let inv_sqrt: Vec<f64> = psi.iter().map(|&u| 1.0 / u.sqrt()).collect();
    let mut s_star = Matrix::zeros(p, p);
    for i in 0..p {
        s_star[(i, i)] = 1.0 / psi[i];
        for j in (i + 1)..p {
            let v = r[(i, j)] * inv_sqrt[i] * inv_sqrt[j];
            s_star[(i, j)] = v;
            s_star[(j, i)] = v;
        }
    }
    let eig = s_star.sym_eigen();
    let th1 = eig.values[0];
    let sum_ln: f64 = psi.iter().map(|&u| u.ln()).sum();
    let sum_inv: f64 = psi.iter().map(|&u| 1.0 / u).sum();
    let mut lambda = vec![0.0; p];
    let (obj, grad) = if th1 > 1.0 {
        let scale = (th1 - 1.0).sqrt();
        for i in 0..p {
            lambda[i] = scale * psi[i].sqrt() * eig.vectors[(i, 0)];
        }
        let f = sum_ln + th1.ln() + 1.0 + sum_inv - th1 - ln_det_r - p as f64;
        let g =
            (0..p).map(|i| (psi[i] + lambda[i] * lambda[i] - 1.0) / (psi[i] * psi[i])).collect();
        (f, g)
    } else {
        let f = sum_ln + sum_inv - ln_det_r - p as f64;
        let g = (0..p).map(|i| (psi[i] - 1.0) / (psi[i] * psi[i])).collect();
        (f, g)
    };
    (obj, grad, lambda)
}

/// Which uniquenesses can still move: those that the gradient `g` does not push out of their
/// bounds. Also returns the largest component of the gradient among them.
fn free_uniquenesses(psi: &[f64], g: &[f64]) -> (Vec<bool>, f64) {
    let free: Vec<bool> = psi
        .iter()
        .zip(g)
        .map(|(&u, &gi)| {
            !((u <= UNIQUENESS_LOWER + 1e-12 && gi > 0.0) || (u >= 1.0 - 1e-12 && gi < 0.0))
        })
        .collect();
    let largest = g.iter().zip(&free).filter(|(_, f)| **f).fold(0.0, |m, (gi, _)| gi.abs().max(m));
    (free, largest)
}

/// Projected two-loop L-BFGS direction restricted to free coordinates.
fn projected_lbfgs_dir(
    g: &[f64],
    free: &[bool],
    hist_s: &[Vec<f64>],
    hist_y: &[Vec<f64>],
) -> Vec<f64> {
    let p = g.len();
    let mut q: Vec<f64> = (0..p).map(|i| if free[i] { g[i] } else { 0.0 }).collect();
    let m = hist_s.len();
    let mut alphas = vec![0.0; m];
    let mut rhos = vec![0.0; m];
    for idx in (0..m).rev() {
        let sy: f64 = (0..p).filter(|&i| free[i]).map(|i| hist_s[idx][i] * hist_y[idx][i]).sum();
        if sy > 1e-14 {
            let rho = 1.0 / sy;
            rhos[idx] = rho;
            let a: f64 =
                rho * (0..p).filter(|&i| free[i]).map(|i| hist_s[idx][i] * q[i]).sum::<f64>();
            alphas[idx] = a;
            for i in 0..p {
                if free[i] {
                    q[i] -= a * hist_y[idx][i];
                }
            }
        }
    }
    let gamma = if let (Some(s), Some(y)) = (hist_s.last(), hist_y.last()) {
        let sy: f64 = (0..p).filter(|&i| free[i]).map(|i| s[i] * y[i]).sum();
        let yy: f64 = (0..p).filter(|&i| free[i]).map(|i| y[i] * y[i]).sum();
        if sy > 1e-14 && yy > 1e-14 { sy / yy } else { 1.0 }
    } else {
        1.0
    };
    let mut r: Vec<f64> = q.iter().map(|&v| gamma * v).collect();
    for idx in 0..m {
        if rhos[idx] > 0.0 {
            let beta =
                rhos[idx] * (0..p).filter(|&i| free[i]).map(|i| hist_y[idx][i] * r[i]).sum::<f64>();
            for i in 0..p {
                if free[i] {
                    r[i] += hist_s[idx][i] * (alphas[idx] - beta);
                }
            }
        }
    }
    let mut d: Vec<f64> = (0..p).map(|i| if free[i] { -r[i] } else { 0.0 }).collect();
    let dg: f64 = d.iter().zip(g).map(|(&di, &gi)| di * gi).sum();
    if !(dg.is_finite() && dg < 0.0) {
        d = (0..p).map(|i| if free[i] { -g[i] } else { 0.0 }).collect();
    }
    d
}

/// Runs box-constrained projected L-BFGS on `psi in [UNIQUENESS_LOWER, 1.0]` from `start`.
fn optimize_fa1(r: &Matrix, ln_det_r: f64, start: Vec<f64>) -> (f64, Vec<f64>, Vec<f64>, bool) {
    let p = start.len();
    let mut psi = start;
    let (mut f, mut g, mut lambda) = fa1_eval(r, ln_det_r, &psi);
    let mut hist_s: Vec<Vec<f64>> = Vec::new();
    let mut hist_y: Vec<Vec<f64>> = Vec::new();
    let mut converged = false;

    for _ in 0..400 {
        let (free, largest) = free_uniquenesses(&psi, &g);
        if largest < 1e-11 {
            converged = true;
            break;
        }
        let d = projected_lbfgs_dir(&g, &free, &hist_s, &hist_y);
        let mut step = 1.0;
        let mut accepted = None;
        for _ in 0..40 {
            let cand: Vec<f64> =
                (0..p).map(|i| (psi[i] + step * d[i]).clamp(UNIQUENESS_LOWER, 1.0)).collect();
            let dir_deriv: f64 = (0..p).map(|i| g[i] * (cand[i] - psi[i])).sum();
            let (fc, gc, lc) = fa1_eval(r, ln_det_r, &cand);
            if fc.is_finite() && fc <= f + 1e-4 * dir_deriv {
                accepted = Some((cand, fc, gc, lc));
                break;
            }
            step *= 0.5;
        }
        let Some((cand, fc, gc, lc)) = accepted else {
            if !hist_s.is_empty() {
                hist_s.clear();
                hist_y.clear();
                continue;
            }
            break;
        };
        let s: Vec<f64> = (0..p).map(|i| cand[i] - psi[i]).collect();
        let y: Vec<f64> = (0..p).map(|i| gc[i] - g[i]).collect();
        let step_inf = s.iter().map(|v| v.abs()).fold(0.0_f64, f64::max);
        let sy: f64 = s.iter().zip(&y).map(|(&a, &b)| a * b).sum();
        if sy > 1e-14 {
            if hist_s.len() == 10 {
                hist_s.remove(0);
                hist_y.remove(0);
            }
            hist_s.push(s);
            hist_y.push(y);
        }
        psi = cand;
        f = fc;
        g = gc;
        lambda = lc;
        if step_inf < 1e-13 {
            converged = true;
            break;
        }
    }
    (f, psi, lambda, converged)
}

/// Last Newton steps on the gradient, from the uniquenesses found by [`optimize_fa1`]; returns
/// the uniquenesses and the loadings.
///
/// The objective is flat at its minimum: comparing its values leaves errors of about 1e-7 on the
/// uniquenesses, which an omega close to 0 amplifies.
fn finish_fa1(r: &Matrix, ln_det_r: f64, start: Vec<f64>) -> (Vec<f64>, Vec<f64>) {
    const STEP: f64 = 1e-5;
    let mut psi = start;
    let (_, mut g, mut lambda) = fa1_eval(r, ln_det_r, &psi);
    for _ in 0..10 {
        let (free, largest) = free_uniquenesses(&psi, &g);
        if largest < 1e-14 {
            break;
        }
        let free: Vec<usize> = (0..psi.len()).filter(|&i| free[i]).collect();
        let mut hessian = Matrix::zeros(free.len(), free.len());
        for (c, &j) in free.iter().enumerate() {
            let gradient_at = |shift: f64| {
                let mut moved = psi.clone();
                moved[j] += shift;
                fa1_eval(r, ln_det_r, &moved).1
            };
            let (up, down) = (gradient_at(STEP), gradient_at(-STEP));
            for (l, &i) in free.iter().enumerate() {
                hessian[(l, c)] = (up[i] - down[i]) / (2.0 * STEP);
            }
        }
        let rhs: Vec<f64> = free.iter().map(|&i| g[i]).collect();
        let Ok(step) = hessian.solve(&rhs) else { break };
        let mut cand = psi.clone();
        for (&i, s) in free.iter().zip(&step) {
            cand[i] -= s;
        }
        if cand.iter().any(|u| !(UNIQUENESS_LOWER..=1.0).contains(u)) {
            break;
        }
        let (_, gc, lc) = fa1_eval(r, ln_det_r, &cand);
        if free_uniquenesses(&cand, &gc).1 >= largest {
            break;
        }
        (psi, g, lambda) = (cand, gc, lc);
    }
    (psi, lambda)
}

/// Fits the one-factor ML model on correlation matrix `corr` and computes McDonald's omega.
fn fit_omega(corr: &Matrix, sds: &[f64], n: usize) -> OmegaFit {
    let k = corr.rows();
    let empty = |status| OmegaFit {
        status,
        omega_raw: f64::NAN,
        omega_std: f64::NAN,
        loadings: Vec::new(),
        uniquenesses: Vec::new(),
        chi2: f64::NAN,
        dof: 0,
        p_fit: f64::NAN,
    };
    if k < 3 {
        return empty(OmegaStatus::TooFewItems);
    }
    let eig = corr.sym_eigen();
    let max_ev = eig.values[0];
    let min_ev = *eig.values.last().unwrap_or(&0.0);
    if !(max_ev > 0.0 && min_ev > 1e-10 * max_ev) {
        return empty(OmegaStatus::NotPositiveDefinite);
    }
    let ln_det_r: f64 = eig.values.iter().map(|&v| v.ln()).sum();
    let smc_start: Vec<f64> = match corr.inverse() {
        Ok(rinv) => (0..k)
            .map(|i| ((1.0 - 0.5 / k as f64) / rinv[(i, i)]).clamp(UNIQUENESS_LOWER, 1.0))
            .collect(),
        Err(_) => vec![0.5; k],
    };
    let mut starts = vec![smc_start, vec![0.5; k], vec![0.2; k]];
    for j in 0..k {
        let mut st = vec![0.8; k];
        st[j] = 0.05;
        starts.push(st);
    }
    let mut best: Option<(f64, Vec<f64>, Vec<f64>, bool)> = None;
    for st in starts {
        let res = optimize_fa1(corr, ln_det_r, st);
        if best.as_ref().is_none_or(|b| (res.3 && !b.3) || (res.3 == b.3 && res.0 < b.0)) {
            best = Some(res);
        }
    }
    let Some((f_min, psi, _, true)) = best else {
        return empty(OmegaStatus::DidNotConverge);
    };
    let (psi, mut lambda) = finish_fa1(corr, ln_det_r, psi);
    // Orient loadings so weighted sum is non-negative.
    let sum_l_raw: f64 = lambda.iter().zip(sds).map(|(&l, &s)| l * s).sum();
    if sum_l_raw < 0.0 {
        for l in &mut lambda {
            *l = -*l;
        }
    }
    let sum_l_std: f64 = lambda.iter().sum();
    let sum_u_std: f64 = psi.iter().sum();
    let sum_l_raw: f64 = lambda.iter().zip(sds).map(|(&l, &s)| l * s).sum();
    let sum_u_raw: f64 = psi.iter().zip(sds).map(|(&u, &s)| u * s * s).sum();
    let omega_std = (sum_l_std * sum_l_std) / (sum_l_std * sum_l_std + sum_u_std);
    let omega_raw = (sum_l_raw * sum_l_raw) / (sum_l_raw * sum_l_raw + sum_u_raw);
    let heywood = psi.iter().any(|&u| u <= UNIQUENESS_LOWER + 1e-5);
    let dof = if k >= 4 { k * (k - 3) / 2 } else { 0 };
    let (chi2, p_fit) = if dof > 0 && n > k {
        let scale = (n as f64 - 1.0) - (2.0 * k as f64 + 5.0) / 6.0 - 2.0 / 3.0;
        let stat = (scale * f_min).max(0.0);
        (stat, chi2_sf(stat, dof as f64))
    } else {
        (f64::NAN, f64::NAN)
    };
    OmegaFit {
        status: if heywood { OmegaStatus::Heywood } else { OmegaStatus::Converged },
        omega_raw,
        omega_std,
        loadings: lambda,
        uniquenesses: psi,
        chi2,
        dof,
        p_fit,
    }
}

/// Computes per-item statistics (item-total, item-rest, alpha-if-dropped, loadings).
#[expect(clippy::too_many_arguments, reason = "internal summary helper")]
fn item_diagnostics(
    cols: &[Vec<f64>],
    m: &ItemMoments,
    sds: &[f64],
    total_var: f64,
    sum_var: f64,
    sum_off_r: f64,
    omega: &OmegaFit,
    reversed: &[bool],
) -> Vec<ItemReliability> {
    let k = cols.len();
    let kf = k as f64;
    let mut out = Vec::with_capacity(k);
    for j in 0..k {
        let cov_jt: f64 = (0..k).map(|i| m.cov[(j, i)]).sum();
        let item_total_r = (cov_jt / (sds[j] * total_var.sqrt())).clamp(-1.0, 1.0);
        let rest_var = (total_var - 2.0 * cov_jt + m.vars[j]).max(0.0);
        let item_rest_r = if rest_var > 0.0 {
            ((cov_jt - m.vars[j]) / (sds[j] * rest_var.sqrt())).clamp(-1.0, 1.0)
        } else {
            f64::NAN
        };
        let (drop_raw, drop_std) = if k > 2 {
            let dr = if rest_var > 0.0 {
                ((kf - 1.0) / (kf - 2.0)) * (1.0 - (sum_var - m.vars[j]) / rest_var)
            } else {
                f64::NAN
            };
            let row_off_r: f64 = (0..k).filter(|&i| i != j).map(|i| m.corr[(j, i)]).sum();
            let rb = (sum_off_r - 2.0 * row_off_r) / ((kf - 1.0) * (kf - 2.0));
            let d = 1.0 + (kf - 2.0) * rb;
            let ds = if d > 0.0 { (kf - 1.0) * rb / d } else { f64::NAN };
            (dr, ds)
        } else {
            (f64::NAN, f64::NAN)
        };
        out.push(ItemReliability {
            mean: mean(&cols[j]),
            sd: sds[j],
            item_total_r,
            item_rest_r,
            alpha_if_dropped_raw: drop_raw,
            alpha_if_dropped_std: drop_std,
            loading: omega.loadings.get(j).copied().unwrap_or(f64::NAN),
            uniqueness: omega.uniquenesses.get(j).copied().unwrap_or(f64::NAN),
            reverse_flag: item_rest_r.is_finite() && item_rest_r < 0.0,
            reversed: reversed[j],
        });
    }
    out
}

/// Computes Cronbach's alpha (raw and standardized, with exact Feldt CI), per-item
/// diagnostics, and McDonald's omega total from a one-factor ML model.
///
/// If `auto_reverse` is `true`, items with negative loading on the first principal component
/// of the correlation matrix are reversed (`min + max - x`) before computing the scale
/// statistics, matching `psych::alpha(..., check.keys = TRUE)`.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than 2 items or fewer than 3 complete respondents, and
/// `InvalidArgument` if item lengths differ, any item has zero variance, or the total score
/// has zero variance.
pub fn cronbach_omega(
    items: &[&[f64]],
    auto_reverse: bool,
    confidence: f64,
) -> StatsResult<Reliability> {
    let mut cols = complete_item_matrix(items)?;
    let k = cols.len();
    let n = cols[0].len();
    let init = cov_and_corr(&cols)?;
    let reversed = if auto_reverse { detect_reversed_items(&init.corr) } else { vec![false; k] };
    for (j, &rev) in reversed.iter().enumerate() {
        if rev {
            let lo = cols[j].iter().copied().fold(f64::INFINITY, f64::min);
            let hi = cols[j].iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let shift = lo + hi;
            for v in &mut cols[j] {
                *v = shift - *v;
            }
        }
    }

    let m = cov_and_corr(&cols)?;
    let sds: Vec<f64> = m.vars.iter().map(|&v| v.sqrt()).collect();
    let kf = k as f64;
    let total_centered: Vec<f64> =
        (0..n).map(|r| (0..k).map(|j| m.centered[j][r]).sum::<f64>()).collect();
    let total_var = total_centered.iter().map(|&x| x * x).sum::<f64>() / (n - 1) as f64;
    if !(total_var.is_finite() && total_var > 0.0) {
        return Err(invalid("the total score has zero variance"));
    }
    let sum_var: f64 = m.vars.iter().sum();
    let alpha_raw = (kf / (kf - 1.0)) * (1.0 - sum_var / total_var);

    let mut sum_off_r = 0.0;
    for i in 0..k {
        for j in 0..k {
            if i != j {
                sum_off_r += m.corr[(i, j)];
            }
        }
    }
    let r_bar = sum_off_r / (kf * (kf - 1.0));
    let denom_std = 1.0 + (kf - 1.0) * r_bar;
    let alpha_std = if denom_std > 0.0 { kf * r_bar / denom_std } else { f64::NAN };

    // Exact Feldt (1965) confidence interval for Cronbach's alpha.
    let df1 = (n - 1) as f64;
    let df2 = ((n - 1) * (k - 1)) as f64;
    let f_dist = FisherF::new(df1, df2);
    let tail_p = (1.0 - confidence) / 2.0;
    let ci = if alpha_raw < 1.0 {
        Interval::new(
            1.0 - (1.0 - alpha_raw) * f_dist.quantile(1.0 - tail_p),
            1.0 - (1.0 - alpha_raw) * f_dist.quantile(tail_p),
        )
    } else {
        Interval::new(1.0, 1.0)
    };

    let totals: Vec<f64> = (0..n).map(|r| (0..k).map(|j| cols[j][r]).sum::<f64>()).collect();
    let total_mean = mean(&totals);
    let total_sd = sd(&totals);
    let omega = fit_omega(&m.corr, &sds, n);
    let item_stats =
        item_diagnostics(&cols, &m, &sds, total_var, sum_var, sum_off_r, &omega, &reversed);

    Ok(Reliability {
        alpha_raw,
        alpha_std,
        ci,
        mean_inter_item_r: r_bar,
        total_mean,
        total_sd,
        omega,
        items: item_stats,
        n,
        k,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Regression test: the fit stopped when the likelihood no longer changed, which left seven
    /// digits, and four for an omega of 2e-6 (cronbach-3001-2020). With three items, the model
    /// reproduces the correlations exactly: `l1^2 = r12 r13 / r23`.
    #[test]
    fn omega_of_three_items_has_a_closed_form() {
        for (r12, r13, r23) in
            [(-0.17, -0.05, 0.07), (0.3, 0.2, 0.25), (0.6, 0.5, 0.4), (-0.27, 0.1, -0.28)]
        {
            let corr =
                Matrix::from_rows(&[vec![1.0, r12, r13], vec![r12, 1.0, r23], vec![r13, r23, 1.0]]);
            let sds = [1.2, 0.6, 0.7];
            let fit = fit_omega(&corr, &sds, 30);
            let l1 = f64::sqrt(r12 * r13 / r23);
            let l = [l1, r12 / l1, r13 / l1];
            let ratio = |sum: f64, unique: f64| sum * sum / (sum * sum + unique);
            let raw = ratio(
                l.iter().zip(&sds).map(|(a, s)| a * s).sum(),
                l.iter().zip(&sds).map(|(a, s)| (1.0 - a * a) * s * s).sum(),
            );
            let std = ratio(l.iter().sum(), l.iter().map(|a| 1.0 - a * a).sum());
            assert!((fit.omega_raw / raw - 1.0).abs() < 1e-11, "{} vs {raw}", fit.omega_raw);
            assert!((fit.omega_std / std - 1.0).abs() < 1e-11, "{} vs {std}", fit.omega_std);
            for (u, a) in fit.uniquenesses.iter().zip(&l) {
                assert!((u - (1.0 - a * a)).abs() < 1e-11, "{u} vs {}", 1.0 - a * a);
            }
        }
    }

    #[test]
    fn cronbach_and_omega_match_r_psych_and_factanal() {
        // 5-item questionnaire verified against psych::alpha and stats::factanal(factors = 1).
        let q1 = [4.0, 5.0, 2.0, 3.0, 4.0, 1.0, 5.0, 4.0, 2.0, 3.0, 5.0, 4.0];
        let q2 = [4.0, 4.0, 2.0, 4.0, 3.0, 1.0, 5.0, 3.0, 2.0, 3.0, 5.0, 4.0];
        let q3 = [5.0, 5.0, 1.0, 3.0, 4.0, 2.0, 4.0, 4.0, 2.0, 4.0, 5.0, 3.0];
        let q4 = [3.0, 4.0, 3.0, 2.0, 4.0, 2.0, 4.0, 3.0, 3.0, 2.0, 4.0, 4.0];
        let q5 = [2.0, 1.0, 5.0, 3.0, 2.0, 5.0, 1.0, 3.0, 4.0, 3.0, 1.0, 2.0]; // reversed

        // Without auto-reverse: q5 is flagged as negatively correlated with the rest.
        let r_raw = cronbach_omega(&[&q1, &q2, &q3, &q4, &q5], false, 0.95).unwrap();
        assert!(r_raw.items[4].reverse_flag);
        assert!(!r_raw.items[0].reverse_flag);

        // With auto-reverse: exact match to R psych::alpha and stats::factanal.
        let r_rev = cronbach_omega(&[&q1, &q2, &q3, &q4, &q5], true, 0.95).unwrap();
        assert!(r_rev.items[4].reversed);
        assert!(!r_rev.items[4].reverse_flag);
        assert!((r_rev.alpha_raw - 0.942_622_950_820).abs() < 1e-10);
        assert!((r_rev.alpha_std - 0.941_816_842_511).abs() < 1e-10);
        assert!((r_rev.ci.lower - 0.867_945_346_773).abs() < 1e-10);
        assert!((r_rev.ci.upper - 0.981_161_435_779).abs() < 1e-10);
        assert!((r_rev.items[3].alpha_if_dropped_raw - 0.963_317_384_370).abs() < 1e-10);
        assert!((r_rev.omega.omega_raw - 0.963_959_523_006).abs() < 1e-6);
        assert!((r_rev.omega.omega_std - 0.952_719_246_738).abs() < 1e-6);
        assert!((r_rev.omega.chi2 - 12.447_345_464_883).abs() < 1e-5);
        assert_eq!(r_rev.omega.dof, 5);
        assert!((r_rev.omega.p_fit - 0.029_146_514_905).abs() < 1e-6);

        // Collinear items: alpha still computes, omega cleanly reports NotPositiveDefinite.
        let q5_exact = [2.0, 1.0, 4.0, 3.0, 2.0, 5.0, 1.0, 2.0, 4.0, 3.0, 1.0, 2.0];
        let r_sing = cronbach_omega(&[&q1, &q2, &q3, &q4, &q5_exact], true, 0.95).unwrap();
        assert!(r_sing.alpha_raw > 0.90);
        assert!(matches!(r_sing.omega.status, OmegaStatus::NotPositiveDefinite));

        // 2 items: alpha works, omega cleanly reports TooFewItems.
        let r2 = cronbach_omega(&[&q1, &q2], false, 0.95).unwrap();
        assert!(r2.alpha_raw > 0.85);
        assert!(matches!(r2.omega.status, OmegaStatus::TooFewItems));
        assert!(r2.omega.omega_raw.is_nan());
    }
}
