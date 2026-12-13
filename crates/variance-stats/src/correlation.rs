//! Pearson, Spearman and Kendall tau-b correlation coefficients, and partial correlation,
//! with their tests and confidence intervals.

use crate::descriptive::mean;
use crate::dist::{Continuous, StudentT};
use crate::error::{StatsResult, invalid, not_enough};
use crate::linalg::{Matrix, least_squares};
use crate::rank::rank;
use crate::special::{norm_quantile, norm_sf};
use crate::{Interval, Tail};
use serde::{Deserialize, Serialize};

/// Result of a correlation analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Correlation {
    /// Correlation coefficient (r or rs).
    pub r: f64,
    /// r².
    pub r_squared: f64,
    /// P value.
    pub p: f64,
    /// Confidence interval of the coefficient.
    pub ci: Interval,
    /// Number of XY pairs.
    pub n: usize,
    /// t statistic of the test.
    pub t: f64,
}

fn pearson_r(x: &[f64], y: &[f64]) -> f64 {
    let (mx, my) = (mean(x), mean(y));
    let mut sxy = 0.0;
    let mut sxx = 0.0;
    let mut syy = 0.0;
    for (a, b) in x.iter().zip(y) {
        sxy += (a - mx) * (b - my);
        sxx += (a - mx).powi(2);
        syy += (b - my).powi(2);
    }
    sxy / (sxx * syy).sqrt()
}

/// Test and confidence interval of a coefficient `r` from `n` pairs (Fisher's z transform).
fn finish(r: f64, n: usize, tail: Tail, confidence: f64) -> Correlation {
    let df = n as f64 - 2.0;
    let r_c = r.clamp(-1.0, 1.0);
    let t = if r_c.abs() >= 1.0 {
        r_c.signum() * f64::INFINITY
    } else {
        r_c * (df / (1.0 - r_c * r_c)).sqrt()
    };
    let dist = StudentT::new(df);
    let p = tail.p_from_tails(dist.sf(t), dist.cdf(t));
    let ci = if n > 3 && r_c.abs() < 1.0 {
        let z = r_c.atanh();
        let se = 1.0 / (n as f64 - 3.0).sqrt();
        let zc = norm_quantile(0.5 + confidence / 2.0);
        Interval::new((z - zc * se).tanh(), (z + zc * se).tanh())
    } else {
        Interval::new(f64::NAN, f64::NAN)
    };
    Correlation { r: r_c, r_squared: r_c * r_c, p, ci, n, t }
}

/// Pearson correlation of paired values (pairs with a non-finite member are dropped).
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than three complete pairs, and `InvalidArgument` when one
/// variable has no variance.
pub fn pearson(x: &[f64], y: &[f64], tail: Tail, confidence: f64) -> StatsResult<Correlation> {
    let (xs, ys) = pairs(x, y)?;
    let r = pearson_r(&xs, &ys);
    if !r.is_finite() {
        return Err(invalid("one variable has zero variance"));
    }
    Ok(finish(r, xs.len(), tail, confidence))
}

/// Spearman rank correlation.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than three complete pairs, and `InvalidArgument` when one
/// variable has no variance.
pub fn spearman(x: &[f64], y: &[f64], tail: Tail, confidence: f64) -> StatsResult<Correlation> {
    let (xs, ys) = pairs(x, y)?;
    let rx = rank(&xs).ranks;
    let ry = rank(&ys).ranks;
    let r = pearson_r(&rx, &ry);
    if !r.is_finite() {
        return Err(invalid("one variable has zero variance"));
    }
    Ok(finish(r, xs.len(), tail, confidence))
}

/// The complete pairs (both values finite); at least three are needed.
fn pairs(x: &[f64], y: &[f64]) -> StatsResult<(Vec<f64>, Vec<f64>)> {
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for (a, b) in x.iter().zip(y) {
        if a.is_finite() && b.is_finite() {
            xs.push(*a);
            ys.push(*b);
        }
    }
    if xs.len() < 3 {
        return Err(not_enough("at least 3 XY pairs are needed"));
    }
    Ok((xs, ys))
}

// ------------------------------------------------------------------ Kendall's tau-b

/// Result of Kendall's tau-b rank correlation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kendall {
    /// Kendall's tau-b coefficient in `[-1, 1]`.
    pub tau: f64,
    /// Number of concordant pairs.
    pub concordant: u64,
    /// Number of discordant pairs.
    pub discordant: u64,
    /// Asymptotic standard error (Brown and Benedetti, 1977; Agresti, 2002).
    pub se: f64,
    /// Confidence interval for tau-b (`tau ± z * se`, clamped to `[-1, 1]`).
    pub ci: Interval,
    /// Normal-approximation z statistic (with tie variance correction).
    pub z: f64,
    /// P value (exact when `n < 50` without ties, normal approximation otherwise).
    pub p: f64,
    /// Whether `p` was computed from the exact null distribution.
    pub exact: bool,
    /// Number of complete XY pairs.
    pub n: usize,
}

/// Binary indexed tree (Fenwick tree) over 1-based indices `1..=size`.
struct Fenwick {
    tree: Vec<u64>,
}

impl Fenwick {
    fn new(size: usize) -> Self {
        Self { tree: vec![0; size + 1] }
    }

    fn add(&mut self, mut idx: usize, delta: u64) {
        while idx < self.tree.len() {
            self.tree[idx] += delta;
            idx += idx & idx.wrapping_neg();
        }
    }

    fn prefix_sum(&self, mut idx: usize) -> u64 {
        let mut s = 0;
        while idx > 0 {
            s += self.tree[idx];
            idx -= idx & idx.wrapping_neg();
        }
        s
    }
}

/// Exact null distribution of the number of inversions `D` for `n` untied observations
/// (Mahonian numbers scaled by `1 / n!` at each step to prevent overflow).
fn kendall_exact_probs(n: usize) -> Vec<f64> {
    let mut dp = vec![1.0_f64];
    for m in 2..=n {
        let prev_max = dp.len() - 1;
        let next_max = prev_max + m - 1;
        let mut next = vec![0.0_f64; next_max + 1];
        let mut win = 0.0_f64;
        let inv_m = 1.0 / m as f64;
        for k in 0..=next_max {
            if k <= prev_max {
                win += dp[k];
            }
            if k >= m {
                win -= dp[k - m];
            }
            next[k] = win * inv_m;
        }
        dp = next;
    }
    dp
}

/// Compresses values to dense 1-based ranks (`1..=distinct`) and returns `(ranks, tie_counts,
/// per_obs_group_size)`.
fn compress_ranks(v: &[f64]) -> (Vec<usize>, Vec<u64>, Vec<u64>) {
    let n = v.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| v[a].total_cmp(&v[b]));
    let mut ranks = vec![0usize; n];
    let mut counts = Vec::new();
    let mut per_obs = vec![0u64; n];
    let mut i = 0;
    while i < n {
        let mut j = i + 1;
        while j < n && v[order[j]] == v[order[i]] {
            j += 1;
        }
        let g = (j - i) as u64;
        counts.push(g);
        let rank_id = counts.len();
        for &idx in &order[i..j] {
            ranks[idx] = rank_id;
            per_obs[idx] = g;
        }
        i = j;
    }
    (ranks, counts, per_obs)
}

/// Computes per-observation `(c_i, d_i)` counts (number of other observations concordant and
/// discordant with observation `i`) in O(n log n) time via two Fenwick sweeps.
fn pair_counts_per_obs(x: &[f64], yr: &[usize], ny: usize) -> (Vec<u64>, Vec<u64>) {
    let n = x.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| x[a].total_cmp(&x[b]));

    let mut c_i = vec![0u64; n];
    let mut d_i = vec![0u64; n];

    // Sweep 1: ascending x -> count observations with strictly smaller x.
    let mut bit = Fenwick::new(ny);
    let mut seen = 0u64;
    let mut i = 0;
    while i < n {
        let mut j = i + 1;
        while j < n && x[order[j]] == x[order[i]] {
            j += 1;
        }
        for &idx in &order[i..j] {
            let y = yr[idx];
            let lt = bit.prefix_sum(y - 1);
            let le = bit.prefix_sum(y);
            c_i[idx] += lt;
            d_i[idx] += seen - le;
        }
        for &idx in &order[i..j] {
            bit.add(yr[idx], 1);
        }
        seen += (j - i) as u64;
        i = j;
    }

    // Sweep 2: descending x -> count observations with strictly larger x.
    let mut bit = Fenwick::new(ny);
    let mut seen = 0u64;
    let mut j = n;
    while j > 0 {
        let mut i = j - 1;
        while i > 0 && x[order[i - 1]] == x[order[j - 1]] {
            i -= 1;
        }
        for &idx in &order[i..j] {
            let y = yr[idx];
            let lt = bit.prefix_sum(y - 1);
            let le = bit.prefix_sum(y);
            c_i[idx] += seen - le;
            d_i[idx] += lt;
        }
        for &idx in &order[i..j] {
            bit.add(yr[idx], 1);
        }
        seen += (j - i) as u64;
        j = i;
    }

    (c_i, d_i)
}

/// Kendall's tau-b rank correlation of paired values, with exact P value for `n < 50` without
/// ties (matching R's `cor.test(method = "kendall")`) and symmetric Brown-Benedetti (1977)
/// asymptotic standard error and confidence interval.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than three complete pairs, and `InvalidArgument` when
/// one variable has zero variance.
pub fn kendall(x: &[f64], y: &[f64], tail: Tail, confidence: f64) -> StatsResult<Kendall> {
    let (xs, ys) = pairs(x, y)?;
    let n = xs.len();
    let nf = n as f64;
    let (_, tx, rk) = compress_ranks(&xs);
    let (yr, ty, ck) = compress_ranks(&ys);
    let has_ties = tx.len() < n || ty.len() < n;

    let sum_rk: f64 = tx.iter().map(|&t| (t as f64).powi(2)).sum();
    let sum_ck: f64 = ty.iter().map(|&u| (u as f64).powi(2)).sum();
    let dr = nf * nf - sum_rk;
    let dc = nf * nf - sum_ck;
    if dr <= 0.0 || dc <= 0.0 {
        return Err(invalid("one variable has zero variance"));
    }

    let (c_i, d_i) = pair_counts_per_obs(&xs, &yr, ty.len());
    let sum_c: u64 = c_i.iter().sum();
    let sum_d: u64 = d_i.iter().sum();
    let concordant = sum_c / 2;
    let discordant = sum_d / 2;
    let s_stat = concordant as f64 - discordant as f64;
    let denom = (dr * dc).sqrt();
    let tau = ((sum_c as f64 - sum_d as f64) / denom).clamp(-1.0, 1.0);

    // Symmetric multinomial delta-method variance (Brown & Benedetti, 1977; Agresti, 2002).
    let mut var_tau = 0.0;
    for i in 0..n {
        let a = c_i[i] as f64 - d_i[i] as f64;
        let g = 2.0 * a / denom - tau * ((nf - rk[i] as f64) / dr + (nf - ck[i] as f64) / dc);
        var_tau += g * g;
    }
    let se = var_tau.max(0.0).sqrt();
    let zc = norm_quantile(0.5 + confidence / 2.0);
    let ci = Interval::new((tau - zc * se).clamp(-1.0, 1.0), (tau + zc * se).clamp(-1.0, 1.0));

    // Normal approximation variance of S = C - D (Kendall, 1955; matches R cor.test).
    let v0 = nf * (nf - 1.0) * (2.0 * nf + 5.0);
    let vt: f64 = tx.iter().map(|&t| t as f64 * (t as f64 - 1.0) * (2.0 * t as f64 + 5.0)).sum();
    let vu: f64 = ty.iter().map(|&u| u as f64 * (u as f64 - 1.0) * (2.0 * u as f64 + 5.0)).sum();
    let t1: f64 = tx.iter().map(|&t| t as f64 * (t as f64 - 1.0)).sum();
    let u1: f64 = ty.iter().map(|&u| u as f64 * (u as f64 - 1.0)).sum();
    let t2: f64 = tx.iter().map(|&t| t as f64 * (t as f64 - 1.0) * (t as f64 - 2.0)).sum();
    let u2: f64 = ty.iter().map(|&u| u as f64 * (u as f64 - 1.0) * (u as f64 - 2.0)).sum();
    let var_s = (v0 - vt - vu) / 18.0
        + (t1 * u1) / (2.0 * nf * (nf - 1.0))
        + (t2 * u2) / (9.0 * nf * (nf - 1.0) * (nf - 2.0));
    let z = if var_s > 0.0 { s_stat / var_s.sqrt() } else { f64::NAN };

    let exact = n < 50 && !has_ties;
    let p = if exact {
        let probs = kendall_exact_probs(n);
        let d_obs = discordant as usize;
        let m = n * (n - 1) / 2;
        let p_upper: f64 = probs[..=d_obs].iter().sum();
        let p_lower: f64 = probs[..=(m - d_obs)].iter().sum();
        tail.p_from_tails(p_upper, p_lower)
    } else if z.is_finite() {
        tail.p_from_tails(norm_sf(z), norm_sf(-z))
    } else {
        f64::NAN
    };

    Ok(Kendall { tau, concordant, discordant, se, ci, z, p, exact, n })
}

// ------------------------------------------------------------------ Partial correlation

/// Result of a partial correlation between X and Y controlling for covariates Z.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartialCorrelation {
    /// Partial correlation coefficient (Pearson or Spearman).
    pub r: f64,
    /// Squared partial correlation `r²`.
    pub r_squared: f64,
    /// Student t statistic with `df = n - 2 - rank_controls`.
    pub t: f64,
    /// Residual degrees of freedom (`n - 2 - rank_controls`).
    pub df: f64,
    /// P value of the partial correlation test.
    pub p: f64,
    /// Fisher z confidence interval for the partial correlation.
    pub ci: Interval,
    /// Zero-order (simple) correlation between X and Y on the same complete rows.
    pub simple: Correlation,
    /// Number of complete rows used.
    pub n: usize,
    /// Effective rank of the centered control variables.
    pub rank_controls: usize,
    /// Number of control variables dropped due to collinearity or zero variance.
    pub dropped_controls: usize,
    /// Residuals of X regressed on Z (on the rank scale when Spearman).
    pub residuals_x: Vec<f64>,
    /// Residuals of Y regressed on Z (on the rank scale when Spearman).
    pub residuals_y: Vec<f64>,
}

/// Centers a vector accurately (preserving digits under large offsets).
fn centered(v: &[f64]) -> Vec<f64> {
    let m = mean(v);
    v.iter().map(|&x| x - m).collect()
}

/// Complete finite rows for partial correlation.
struct PartialRows {
    x: Vec<f64>,
    y: Vec<f64>,
    z: Vec<Vec<f64>>,
}

/// Collects complete rows where `x`, `y`, and every control are finite.
fn complete_partial_rows(x: &[f64], y: &[f64], controls: &[&[f64]]) -> StatsResult<PartialRows> {
    if controls.is_empty() {
        return Err(invalid("at least one control variable is needed"));
    }
    let len = x.len();
    if y.len() != len || controls.iter().any(|z| z.len() != len) {
        return Err(invalid("all variables must have the same length"));
    }
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    let mut zs: Vec<Vec<f64>> = vec![Vec::new(); controls.len()];
    for i in 0..len {
        if x[i].is_finite() && y[i].is_finite() && controls.iter().all(|z| z[i].is_finite()) {
            xs.push(x[i]);
            ys.push(y[i]);
            for (j, z) in controls.iter().enumerate() {
                zs[j].push(z[i]);
            }
        }
    }
    if xs.len() < 4 {
        return Err(not_enough("at least 4 complete rows are needed for a partial correlation"));
    }
    Ok(PartialRows { x: xs, y: ys, z: zs })
}

/// Regresses centered `xc` and `yc` on the linearly independent columns of `zv`, returning
/// `(rx, ry, rank_controls)`.
fn residualize_controls(
    xc: &[f64],
    yc: &[f64],
    zv: &[Vec<f64>],
) -> StatsResult<(Vec<f64>, Vec<f64>, usize)> {
    let n = xc.len();
    let mut z_mat = Matrix::zeros(n, zv.len());
    for (j, col) in zv.iter().enumerate() {
        let cc = centered(col);
        let norm = cc.iter().map(|v| v * v).sum::<f64>().sqrt();
        if norm > 0.0 {
            for i in 0..n {
                z_mat[(i, j)] = cc[i] / norm;
            }
        }
    }
    let ls_x = least_squares(&z_mat, xc, None)?;
    let q = ls_x.rank;
    if q == 0 {
        return Err(invalid("control variables have zero variance"));
    }
    if n <= q + 2 {
        return Err(not_enough(format!(
            "not enough complete rows ({n}) for {q} independent control variable(s): need at least {}",
            q + 3
        )));
    }
    let mut z_ind = Matrix::zeros(n, q);
    for (jj, &col_idx) in ls_x.kept.iter().enumerate() {
        for i in 0..n {
            z_ind[(i, jj)] = z_mat[(i, col_idx)];
        }
    }
    let rx1 = least_squares(&z_ind, xc, None)?.residuals;
    let rx = least_squares(&z_ind, &rx1, None)?.residuals;
    let ry1 = least_squares(&z_ind, yc, None)?.residuals;
    let ry = least_squares(&z_ind, &ry1, None)?.residuals;
    Ok((rx, ry, q))
}

/// Computes the partial correlation (Pearson or Spearman) between `x` and `y` after adjusting
/// linearly for one or more `controls`, along with the zero-order correlation on the same
/// complete rows and the residuals for plotting.
///
/// Collinear or constant control columns are automatically dropped via Householder QR rank
/// detection; `rank_controls` reports the effective number of linearly independent controls.
///
/// # Errors
///
/// Returns `InvalidArgument` if vectors differ in length, no controls are supplied, all
/// controls are constant, X or Y has zero variance, or X or Y lies completely in the span of
/// the controls. Returns `NotEnoughData` if fewer than `rank_controls + 3` complete rows exist.
pub fn partial_correlation(
    x: &[f64],
    y: &[f64],
    controls: &[&[f64]],
    use_spearman: bool,
    tail: Tail,
    confidence: f64,
) -> StatsResult<PartialCorrelation> {
    let PartialRows { x: xs, y: ys, z: zs } = complete_partial_rows(x, y, controls)?;
    let n = xs.len();
    let simple = if use_spearman {
        spearman(&xs, &ys, tail, confidence)?
    } else {
        pearson(&xs, &ys, tail, confidence)?
    };

    // On the Spearman scale, replace X, Y and every control variable by midranks.
    let xv = if use_spearman { rank(&xs).ranks } else { xs };
    let yv = if use_spearman { rank(&ys).ranks } else { ys };
    let zv: Vec<Vec<f64>> =
        if use_spearman { zs.iter().map(|z| rank(z).ranks).collect() } else { zs };

    let xc = centered(&xv);
    let yc = centered(&yv);
    let norm_x = xc.iter().map(|v| v * v).sum::<f64>().sqrt();
    let norm_y = yc.iter().map(|v| v * v).sum::<f64>().sqrt();
    if norm_x == 0.0 || norm_y == 0.0 {
        return Err(invalid("one variable has zero variance"));
    }

    let (rx, ry, q) = residualize_controls(&xc, &yc, &zv)?;
    let res_norm_x = rx.iter().map(|v| v * v).sum::<f64>().sqrt();
    let res_norm_y = ry.iter().map(|v| v * v).sum::<f64>().sqrt();
    // Matches least_squares's documented 1e-9 collinearity threshold (1 - R² <= 1e-18).
    let noise_tol = 1e-9;
    if res_norm_x <= noise_tol * norm_x || res_norm_y <= noise_tol * norm_y {
        return Err(invalid("X or Y is completely explained by the control variables"));
    }

    let mut r = pearson_r(&rx, &ry).clamp(-1.0, 1.0);
    if (1.0 - r.abs()) < 1e-13 {
        r = r.signum();
    }
    let df = (n - 2 - q) as f64;
    let t =
        if r.abs() >= 1.0 { r.signum() * f64::INFINITY } else { r * (df / (1.0 - r * r)).sqrt() };
    let dist = StudentT::new(df);
    let p = tail.p_from_tails(dist.sf(t), dist.cdf(t));
    let ci = if n > q + 3 && r.abs() < 1.0 {
        let z = r.atanh();
        let se = (1.0 / (n - 3 - q) as f64).sqrt();
        let zc = norm_quantile(0.5 + confidence / 2.0);
        Interval::new((z - zc * se).tanh(), (z + zc * se).tanh())
    } else {
        Interval::new(f64::NAN, f64::NAN)
    };

    Ok(PartialCorrelation {
        r,
        r_squared: r * r,
        t,
        df,
        p,
        ci,
        simple,
        n,
        rank_controls: q,
        dropped_controls: controls.len() - q,
        residuals_x: rx,
        residuals_y: ry,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kendall_matches_r_exact_and_ties() {
        // Untied n = 8: verified against R cor.test(method = "kendall").
        let x1 = [1., 2., 3., 4., 5., 6., 7., 8.];
        let y1 = [2., 1., 4., 3., 6., 5., 8., 7.];
        let k1 = kendall(&x1, &y1, Tail::Two, 0.95).unwrap();
        assert!(k1.exact);
        assert!((k1.tau - 20.0 / 28.0).abs() < 1e-12);
        assert!((k1.p - 0.014_136_904_761_904_656).abs() < 1e-12);
        let k1g = kendall(&x1, &y1, Tail::Greater, 0.95).unwrap();
        let k1l = kendall(&x1, &y1, Tail::Less, 0.95).unwrap();
        assert!((k1g.p - 0.007_068_452_380_952_328).abs() < 1e-12);
        assert!((k1l.p - 0.997_247_023_809_523_8).abs() < 1e-12);

        // With ties n = 10: verified against R cor.test(method = "kendall").
        let x2 = [1., 1., 2., 3., 3., 4., 5., 6., 6., 7.];
        let y2 = [2., 3., 2., 4., 4., 5., 3., 6., 7., 7.];
        let k2 = kendall(&x2, &y2, Tail::Two, 0.95).unwrap();
        assert!(!k2.exact);
        assert!((k2.tau - 0.747_042_173_703_413_9).abs() < 1e-12);
        assert!((k2.z - 2.850_562_158_999_946_6).abs() < 1e-12);
        assert!((k2.p - 0.004_364_201_921_688_301).abs() < 1e-12);
        // Symmetric Brown-Benedetti CI: exchanging x and y gives the exact same bounds.
        let k2_rev = kendall(&y2, &x2, Tail::Two, 0.95).unwrap();
        assert!((k2.ci.lower - k2_rev.ci.lower).abs() < 1e-15);
        assert!((k2.ci.upper - k2_rev.ci.upper).abs() < 1e-15);
    }

    #[test]
    fn partial_correlation_removes_confounder_and_handles_collinearity() {
        // Confounder z drives both x and y independently -> strong simple r, near-zero partial r.
        let z = [10., 15., 20., 25., 30., 35., 40., 45., 50., 55., 60., 65.];
        let x = [11.2, 14.5, 21.1, 24.0, 30.8, 34.2, 41.3, 44.1, 50.9, 54.0, 61.2, 64.5];
        let y = [10.4, 16.2, 19.3, 26.1, 29.1, 35.9, 39.2, 46.0, 49.0, 56.1, 59.3, 65.8];
        let pc = partial_correlation(&x, &y, &[&z], false, Tail::Two, 0.95).unwrap();
        assert!(pc.simple.r > 0.99);
        assert!(pc.r.abs() < 0.99 && pc.r < 0.0);
        assert_eq!(pc.df, 9.0);
        assert_eq!(pc.dropped_controls, 0);

        // Collinear duplicate control z2 = 2 * z + 5 must be dropped with same partial r and df.
        let z2: Vec<f64> = z.iter().map(|&v| 2.0 * v + 5.0).collect();
        let pc2 = partial_correlation(&x, &y, &[&z, &z2], false, Tail::Two, 0.95).unwrap();
        assert_eq!(pc2.rank_controls, 1);
        assert_eq!(pc2.dropped_controls, 1);
        assert!((pc2.r - pc.r).abs() < 1e-12);
        assert_eq!(pc2.df, pc.df);
    }

    #[test]
    fn pearson_basic() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        let y = [2.0, 4.0, 5.0, 4.0, 5.0];
        let c = pearson(&x, &y, Tail::Two, 0.95).unwrap();
        assert!((c.r - 0.774_596_669_241_483_4).abs() < 1e-12);
        assert!((c.p - 0.124_08).abs() < 1e-4);
    }

    #[test]
    fn spearman_perfect() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        let y = [1.0, 8.0, 27.0, 64.0, 125.0];
        let c = spearman(&x, &y, Tail::Two, 0.95).unwrap();
        assert!((c.r - 1.0).abs() < 1e-12);
    }
}
