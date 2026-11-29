//! Diagnostics of a fit beyond the residuals: the Breusch-Pagan test of
//! homoscedasticity and Hougaard's skewness of the parameters.

use super::Model;
use super::problem::{GroupFit, point_weight};
use crate::input::XySet;
use variance_stats::nonlin::{FitResult, ParamRef, Weighting};

/// Breusch-Pagan test: are the squared residuals related to the fitted values? Returns
/// the P value of n·R² against χ²(1).
pub(super) fn breusch_pagan(fitted: &[f64], residuals: &[f64]) -> Option<f64> {
    let n = fitted.len().min(residuals.len());
    if n < 5 {
        return None;
    }
    let e2: Vec<f64> = residuals[..n].iter().map(|e| e * e).collect();
    let (mx, my) = (fitted[..n].iter().sum::<f64>() / n as f64, e2.iter().sum::<f64>() / n as f64);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (dx, dy) = (fitted[i] - mx, e2[i] - my);
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    if sxx <= 0.0 || syy <= 0.0 {
        return None;
    }
    let r2 = sxy * sxy / (sxx * syy);
    Some(variance_stats::dist::chi2_sf(n as f64 * r2, 1.0))
}

/// Hougaard's standardized skewness of each free parameter of a fit (Ratkowsky 1990):
/// `γ_i = −s⁴ Σ L_ij L_ik L_il (W_jkl + W_kjl + W_ljk) / (s² L_ii)^{3/2}` with
/// `L = (J'J)⁻¹` and `W_jkl = Σ_t J_tj H_t,kl`, derivatives taken numerically.
pub(super) fn hougaard(
    model: &Model,
    g: &GroupFit,
    xy: &[XySet],
    r: &FitResult,
    weighting: Weighting,
) -> Option<Vec<f64>> {
    let p = r.params.len();
    if p == 0 || r.df <= 0.0 {
        return None;
    }
    let local = |k: usize, theta: &[f64]| -> Vec<f64> {
        g.mapping[k]
            .iter()
            .map(|m| match *m {
                ParamRef::Free(i) => theta[i],
                ParamRef::Fixed(v) => v,
            })
            .collect()
    };
    let points: Vec<(usize, f64, f64)> = g
        .sets
        .iter()
        .enumerate()
        .flat_map(|(k, &s)| xy[s].x.iter().zip(&xy[s].sd).map(move |(&x, &sd)| (k, x, sd)))
        .collect();
    let f = |k: usize, x: f64, theta: &[f64]| model.eq.eval(x, &local(k, theta));
    let h: Vec<f64> = r.params.iter().map(|v| 1e-4 * v.abs().max(1e-3)).collect();
    let shifted = |deltas: &[(usize, f64)]| -> Vec<f64> {
        let mut t = r.params.clone();
        for &(i, d) in deltas {
            t[i] += d;
        }
        t
    };
    let n = points.len();
    let mut jac = vec![vec![0.0; p]; n];
    let mut hess = vec![vec![vec![0.0; p]; p]; n];
    for (t, &(k, x, sd)) in points.iter().enumerate() {
        let f0 = f(k, x, &r.params);
        for a in 0..p {
            let fp = f(k, x, &shifted(&[(a, h[a])]));
            let fm = f(k, x, &shifted(&[(a, -h[a])]));
            jac[t][a] = (fp - fm) / (2.0 * h[a]);
            hess[t][a][a] = (fp - 2.0 * f0 + fm) / (h[a] * h[a]);
            for b in 0..a {
                let fpp = f(k, x, &shifted(&[(a, h[a]), (b, h[b])]));
                let fpm = f(k, x, &shifted(&[(a, h[a]), (b, -h[b])]));
                let fmp = f(k, x, &shifted(&[(a, -h[a]), (b, h[b])]));
                let fmm = f(k, x, &shifted(&[(a, -h[a]), (b, -h[b])]));
                let v = (fpp - fpm - fmp + fmm) / (4.0 * h[a] * h[b]);
                hess[t][a][b] = v;
                hess[t][b][a] = v;
            }
        }
        // Weighted least squares: the derivatives of each point scaled by √weight.
        let sw = point_weight(weighting, x, f0, sd).sqrt();
        for (j, hrow) in jac[t].iter_mut().zip(hess[t].iter_mut()) {
            *j *= sw;
            for h in hrow.iter_mut() {
                *h *= sw;
            }
        }
    }
    let mut jtj = variance_stats::linalg::Matrix::zeros(p, p);
    for row in &jac {
        for a in 0..p {
            for b in 0..p {
                jtj[(a, b)] += row[a] * row[b];
            }
        }
    }
    let l = jtj.inverse().ok()?;
    let s2 = r.ss / r.df;
    let w =
        |j: usize, k: usize, m: usize| -> f64 { (0..n).map(|t| jac[t][j] * hess[t][k][m]).sum() };
    let mut wt = vec![vec![vec![0.0; p]; p]; p];
    for (j, plane) in wt.iter_mut().enumerate() {
        for (k, row) in plane.iter_mut().enumerate() {
            for (m, cell) in row.iter_mut().enumerate() {
                *cell = w(j, k, m);
            }
        }
    }
    let out: Vec<f64> = (0..p)
        .map(|i| {
            let mut sum = 0.0;
            for j in 0..p {
                for k in 0..p {
                    for m in 0..p {
                        sum += l[(i, j)]
                            * l[(i, k)]
                            * l[(i, m)]
                            * (wt[j][k][m] + wt[k][j][m] + wt[m][j][k]);
                    }
                }
            }
            let skew = -s2 * s2 * sum;
            skew / (s2 * l[(i, i)]).powf(1.5)
        })
        .collect();
    out.iter().all(|v| v.is_finite()).then_some(out)
}
