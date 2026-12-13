//! Receiver operating characteristic (ROC) curves and DeLong comparisons.

use crate::Interval;
use crate::dist::{ChiSquared, Continuous, StudentT};
use crate::error::{StatsResult, invalid, not_enough};
use crate::linalg::Matrix;
use crate::padjust::{PAdjust, adjust};
use crate::proportion::{ProportionCi, proportion_ci};
use crate::special::{norm_quantile, norm_sf};
use serde::{Deserialize, Serialize};

/// One point (cutoff) of the ROC curve. The test is positive when value > cutoff.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct RocPoint {
    /// Cutoff.
    pub cutoff: f64,
    /// Sensitivity (fraction).
    pub sensitivity: f64,
    /// CI of the sensitivity.
    pub sensitivity_ci: Interval,
    /// Specificity (fraction).
    pub specificity: f64,
    /// CI of the specificity.
    pub specificity_ci: Interval,
    /// Likelihood ratio sensitivity / (1 − specificity).
    pub likelihood_ratio: f64,
}

/// ROC analysis result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Roc {
    /// Points ordered by decreasing cutoff (from (0,0) to (1,1)).
    pub points: Vec<RocPoint>,
    /// Area under the curve.
    pub auc: f64,
    /// Standard error of the AUC (Hanley & McNeil).
    pub se: f64,
    /// Confidence interval of the AUC: score type (see [`auc_score_interval`]).
    pub ci: Interval,
    /// Wald interval of the AUC, A ± z·SE(A), within [0, 1].
    pub ci_wald: Interval,
    /// P value testing AUC = 0.5.
    pub p: f64,
    /// Number of controls.
    pub n_controls: usize,
    /// Number of patients.
    pub n_patients: usize,
}

/// Variance of an area θ under the ROC curve, after Hanley and McNeil (1982), with
/// `np` patients and `nc` controls.
pub fn hanley_mcneil_variance(theta: f64, np: f64, nc: f64) -> f64 {
    let q1 = theta / (2.0 - theta);
    let q2 = 2.0 * theta * theta / (1.0 + theta);
    let t2 = theta * theta;
    ((theta * (1.0 - theta) + (np - 1.0) * (q1 - t2) + (nc - 1.0) * (q2 - t2)) / (np * nc)).max(0.0)
}

/// Score-type interval of an area A under the ROC curve (Newcombe, 2006): the bounds are
/// the areas θ with |A − θ| = z·√V(θ), V being the Hanley-McNeil variance evaluated at θ
/// (not at A). It stays within [0, 1] and keeps a width when A = 0 or 1, unlike A ± z·SE(A).
pub fn auc_score_interval(auc: f64, np: f64, nc: f64, z: f64) -> Interval {
    let gap = |theta: f64| (auc - theta).abs() - z * hanley_mcneil_variance(theta, np, nc).sqrt();
    // gap is negative at A and positive (or zero) at 0 and 1, where the variance vanishes.
    let solve = |mut inside: f64, mut outside: f64| {
        if gap(outside) <= 0.0 {
            return outside;
        }
        for _ in 0..100 {
            let mid = 0.5 * (inside + outside);
            if gap(mid) > 0.0 {
                outside = mid;
            } else {
                inside = mid;
            }
        }
        0.5 * (inside + outside)
    };
    Interval::new(solve(auc, 0.0), solve(auc, 1.0))
}

/// Computes the ROC curve; patients are expected to have higher values than controls.
///
/// # Errors
///
/// Returns `NotEnoughData` when there are no controls or no patients.
pub fn roc(
    controls: &[f64],
    patients: &[f64],
    confidence: f64,
    method: ProportionCi,
) -> StatsResult<Roc> {
    let c: Vec<f64> = controls.iter().copied().filter(|v| v.is_finite()).collect();
    let p: Vec<f64> = patients.iter().copied().filter(|v| v.is_finite()).collect();
    let (nc, np) = (c.len(), p.len());
    if nc == 0 || np == 0 {
        return Err(not_enough("both controls and patients are needed"));
    }
    let mut all: Vec<f64> = c.iter().chain(&p).copied().collect();
    all.sort_by(f64::total_cmp);
    all.dedup();
    let mut cutoffs: Vec<f64> = Vec::with_capacity(all.len() + 1);
    cutoffs.push(all[0] - 1.0);
    cutoffs.extend(all.windows(2).map(|w| 0.5 * (w[0] + w[1])));
    cutoffs.push(all[all.len() - 1] + 1.0);
    cutoffs.reverse();
    let points = cutoffs
        .iter()
        .map(|&cut| {
            let tp = p.iter().filter(|&&v| v > cut).count() as f64;
            let tn = c.iter().filter(|&&v| v <= cut).count() as f64;
            let sens = tp / np as f64;
            let spec = tn / nc as f64;
            RocPoint {
                cutoff: cut,
                sensitivity: sens,
                sensitivity_ci: proportion_ci(tp, np as f64, confidence, method),
                specificity: spec,
                specificity_ci: proportion_ci(tn, nc as f64, confidence, method),
                likelihood_ratio: sens / (1.0 - spec),
            }
        })
        .collect();
    let mut wins = 0.0;
    for &a in &p {
        for &b in &c {
            if a > b {
                wins += 1.0;
            } else if a == b {
                wins += 0.5;
            }
        }
    }
    let auc = wins / (np * nc) as f64;
    let (npf, ncf) = (np as f64, nc as f64);
    let se = hanley_mcneil_variance(auc, npf, ncf).sqrt();
    let z = norm_quantile(0.5 + confidence / 2.0);
    let ci = auc_score_interval(auc, npf, ncf, z);
    let ci_wald = Interval::new((auc - z * se).max(0.0), (auc + z * se).min(1.0));
    // P value of "area = 0.5": the variance of the area under that hypothesis, i.e. that of
    // Mann-Whitney's U / (nc·np) with the correction for ties (the SE above, at the observed
    // area, is for the confidence interval).
    let nn = npf + ncf;
    let mut pooled: Vec<f64> = c.iter().chain(&p).copied().collect();
    pooled.sort_by(f64::total_cmp);
    let mut ties = 0.0;
    let mut i = 0;
    while i < pooled.len() {
        let j = (i..pooled.len()).find(|&k| pooled[k] != pooled[i]).unwrap_or(pooled.len());
        let t = (j - i) as f64;
        ties += t * t * t - t;
        i = j;
    }
    let var0 = ((nn + 1.0) - ties / (nn * (nn - 1.0))) / (12.0 * npf * ncf);
    let pval = if var0 > 0.0 { 2.0 * norm_sf(((auc - 0.5) / var0.sqrt()).abs()) } else { f64::NAN };
    Ok(Roc { points, auc, se, ci, ci_wald, p: crate::p_min1(pval), n_controls: nc, n_patients: np })
}

// ------------------------------------------------------------------ DeLong ROC comparison

/// Expected direction of a diagnostic marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RocDirection {
    /// Patients (cases) have higher marker values than controls.
    #[default]
    Higher,
    /// Patients (cases) have lower marker values than controls.
    Lower,
    /// Choose per marker so that AUC >= 0.5 (optimistic on the same data).
    Auto,
}

/// Summary of one ROC curve inside a DeLong comparison.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DelongCurve {
    /// Area under the ROC curve.
    pub auc: f64,
    /// DeLong variance of the AUC (`NaN` when fewer than 2 controls or 2 patients).
    pub variance: f64,
    /// DeLong standard error of the AUC.
    pub se: f64,
    /// DeLong Wald confidence interval, clamped to `[0, 1]`.
    pub ci: Interval,
    /// Number of controls (negative subjects).
    pub n_controls: usize,
    /// Number of patients (positive subjects).
    pub n_patients: usize,
    /// Effective direction used (`Higher` or `Lower`).
    pub direction: RocDirection,
    /// Curve points `(1 - specificity, sensitivity)` from `(0, 0)` to `(1, 1)`.
    pub points: Vec<(f64, f64)>,
}

/// One pairwise comparison of two ROC curves (`auc_i - auc_j`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DelongPair {
    /// First curve index.
    pub i: usize,
    /// Second curve index.
    pub j: usize,
    /// AUC difference (`auc_i - auc_j`).
    pub diff: f64,
    /// Standard error of the AUC difference.
    pub se: f64,
    /// Test statistic (`z` for paired curves, Student `t` for independent curves).
    pub statistic: f64,
    /// Welch-Satterthwaite degrees of freedom (independent curves only).
    pub df: Option<f64>,
    /// Unadjusted two-tailed P value.
    pub p: f64,
    /// Multiplicity-adjusted P value.
    pub p_adjusted: f64,
    /// Confidence interval for the AUC difference.
    pub ci: Interval,
}

/// Global omnibus Wald chi-square test of equality of all AUCs (DeLong, 1988).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct DelongGlobal {
    /// Wald chi-square statistic.
    pub chi_square: f64,
    /// Degrees of freedom (rank of the contrast covariance matrix).
    pub df: usize,
    /// P value.
    pub p: f64,
}

/// Complete DeLong comparison of two or more ROC curves.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DelongComparison {
    /// Whether the curves were measured on the same subjects.
    pub paired: bool,
    /// Summary of each curve.
    pub curves: Vec<DelongCurve>,
    /// DeLong covariance matrix of the AUCs (diagonal for independent curves).
    pub covariance: Vec<Vec<f64>>,
    /// All pairwise comparisons `(i < j)`.
    pub pairs: Vec<DelongPair>,
    /// Global equality test across all curves.
    pub global: DelongGlobal,
}

/// Placement values (structural components) of one ROC curve (DeLong 1988; Sun & Xu 2014).
struct Placements {
    auc: f64,
    v10: Vec<f64>,
    v01: Vec<f64>,
    direction: RocDirection,
    points: Vec<(f64, f64)>,
}

/// Computes the ROC curve breakpoints `(1 - specificity, sensitivity)` in O(N log N) time
/// where patients are expected to have higher values than controls (`sign` already applied).
fn roc_curve_points(controls: &[f64], patients: &[f64]) -> Vec<(f64, f64)> {
    let nc = controls.len() as f64;
    let np = patients.len() as f64;
    let mut all: Vec<(f64, bool)> = Vec::with_capacity(controls.len() + patients.len());
    all.extend(controls.iter().map(|&v| (v, false)));
    all.extend(patients.iter().map(|&v| (v, true)));
    // Descending score order: ties at the same value are aggregated into one diagonal segment.
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut pts = Vec::with_capacity(all.len() + 1);
    pts.push((0.0, 0.0));
    let (mut tp, mut fp) = (0usize, 0usize);
    let mut i = 0;
    while i < all.len() {
        let val = all[i].0;
        while i < all.len() && all[i].0 == val {
            if all[i].1 {
                tp += 1;
            } else {
                fp += 1;
            }
            i += 1;
        }
        pts.push((fp as f64 / nc, tp as f64 / np));
    }
    pts
}

/// Computes exact DeLong placement values (`v10` for cases, `v01` for controls), AUC and
/// curve points in O((m + n) log(m + n)) time without midrank subtraction cancellation.
fn placements(controls: &[f64], patients: &[f64], direction: RocDirection) -> Placements {
    let n = controls.len();
    let m = patients.len();
    let mut c_sorted = controls.to_vec();
    let mut p_sorted = patients.to_vec();
    c_sorted.sort_by(f64::total_cmp);
    p_sorted.sort_by(f64::total_cmp);

    let mut v10 = Vec::with_capacity(m);
    let mut two_wins: u128 = 0;
    for &x in patients {
        let lt = c_sorted.partition_point(|&v| v < x);
        let le = c_sorted.partition_point(|&v| v <= x);
        two_wins += (lt + le) as u128;
        let val = (lt as f64 + 0.5 * (le - lt) as f64) / n as f64;
        v10.push(val);
    }
    let mut v01 = Vec::with_capacity(n);
    for &y in controls {
        let lt = p_sorted.partition_point(|&v| v < y);
        let le = p_sorted.partition_point(|&v| v <= y);
        // Count of cases strictly greater than y, plus half of those equal to y.
        let val = ((m - le) as f64 + 0.5 * (le - lt) as f64) / m as f64;
        v01.push(val);
    }
    let mn = (m as u128) * (n as u128);
    let auc_hi = two_wins as f64 / (2 * mn) as f64;
    let flip = match direction {
        RocDirection::Higher => false,
        RocDirection::Lower => true,
        RocDirection::Auto => two_wins < mn,
    };
    if flip {
        for v in &mut v10 {
            *v = 1.0 - *v;
        }
        for v in &mut v01 {
            *v = 1.0 - *v;
        }
        let nc: Vec<f64> = controls.iter().map(|&v| -v).collect();
        let np: Vec<f64> = patients.iter().map(|&v| -v).collect();
        Placements {
            auc: 1.0 - auc_hi,
            v10,
            v01,
            direction: RocDirection::Lower,
            points: roc_curve_points(&nc, &np),
        }
    } else {
        Placements {
            auc: auc_hi,
            v10,
            v01,
            direction: RocDirection::Higher,
            points: roc_curve_points(controls, patients),
        }
    }
}

/// Sample covariance `sum (a_i - ma)(b_i - mb) / (n - 1)`, or `NaN` when `n < 2`.
fn sample_cov(a: &[f64], ma: f64, b: &[f64], mb: f64) -> f64 {
    let n = a.len();
    if n < 2 {
        return f64::NAN;
    }
    let s: f64 = a.iter().zip(b).map(|(&x, &y)| (x - ma) * (y - mb)).sum();
    s / (n - 1) as f64
}

/// DeLong Wald confidence interval clamped to `[0, 1]`.
fn delong_ci(auc: f64, se: f64, z: f64) -> Interval {
    if !se.is_finite() {
        return Interval::new(f64::NAN, f64::NAN);
    }
    Interval::new((auc - z * se).clamp(0.0, 1.0), (auc + z * se).clamp(0.0, 1.0))
}

/// Global omnibus Wald test of `auc_0 = auc_1 = ... = auc_{k-1}` from contrast differences
/// `d` (length `k - 1`) and their symmetric covariance matrix `c`.
fn delong_global_test(d: &[f64], c: &Matrix) -> DelongGlobal {
    let q = d.len();
    if q == 0 {
        return DelongGlobal { chi_square: f64::NAN, df: 0, p: f64::NAN };
    }
    for i in 0..q {
        if !d[i].is_finite() || (0..q).any(|j| !c[(i, j)].is_finite()) {
            return DelongGlobal { chi_square: f64::NAN, df: q, p: f64::NAN };
        }
    }
    let eig = c.sym_eigen();
    let max_eig = eig.values.iter().copied().fold(0.0_f64, f64::max);
    let tol = 1e-12 * max_eig.max(1e-30);
    let mut chi2 = 0.0;
    let mut rank = 0usize;
    let mut null_nonzero = false;
    for k in 0..q {
        let proj: f64 = (0..q).map(|i| eig.vectors[(i, k)] * d[i]).sum();
        let lam = eig.values[k];
        if lam > tol {
            chi2 += proj * proj / lam;
            rank += 1;
        } else if proj.abs() > 1e-12 {
            null_nonzero = true;
        }
    }
    if null_nonzero {
        return DelongGlobal { chi_square: f64::INFINITY, df: q, p: 0.0 };
    }
    if rank == 0 {
        return DelongGlobal { chi_square: 0.0, df: 0, p: 1.0 };
    }
    let pv = ChiSquared::new(rank as f64).sf(chi2);
    DelongGlobal { chi_square: chi2, df: rank, p: crate::p_min1(pv) }
}

/// Compares two or more correlated ROC curves measured on the same subjects using DeLong's
/// nonparametric covariance estimator (DeLong, DeLong & Clarke-Pearson, 1988).
///
/// Rows with any non-finite marker value are omitted across all markers (complete-case).
///
/// # Errors
///
/// Returns `InvalidInput` if markers have different lengths from `is_case`, or
/// `NotEnoughData` if fewer than two markers are supplied or if either controls or
/// patients are missing.
pub fn delong_paired(
    is_case: &[bool],
    markers: &[&[f64]],
    direction: RocDirection,
    confidence: f64,
    p_adjust: PAdjust,
) -> StatsResult<DelongComparison> {
    let k = markers.len();
    if k < 2 {
        return Err(not_enough("at least two markers are needed to compare ROC curves"));
    }
    let n_total = is_case.len();
    if markers.iter().any(|m| m.len() != n_total) {
        return Err(invalid("every marker must have the same length as the diagnosis vector"));
    }
    let mut ctrl_rows = Vec::new();
    let mut case_rows = Vec::new();
    for r in 0..n_total {
        if markers.iter().all(|m| m[r].is_finite()) {
            if is_case[r] {
                case_rows.push(r);
            } else {
                ctrl_rows.push(r);
            }
        }
    }
    let (nc, np) = (ctrl_rows.len(), case_rows.len());
    if nc == 0 || np == 0 {
        return Err(not_enough("both controls and patients are needed"));
    }
    let pls: Vec<Placements> = markers
        .iter()
        .map(|m| {
            let c: Vec<f64> = ctrl_rows.iter().map(|&r| m[r]).collect();
            let p: Vec<f64> = case_rows.iter().map(|&r| m[r]).collect();
            placements(&c, &p, direction)
        })
        .collect();

    let z_crit = norm_quantile(0.5 + confidence / 2.0);
    let mut cov = vec![vec![f64::NAN; k]; k];
    if nc >= 2 && np >= 2 {
        for r in 0..k {
            for s in r..k {
                let s10 = sample_cov(&pls[r].v10, pls[r].auc, &pls[s].v10, pls[s].auc);
                let s01 = sample_cov(&pls[r].v01, pls[r].auc, &pls[s].v01, pls[s].auc);
                let v = s10 / np as f64 + s01 / nc as f64;
                cov[r][s] = v;
                cov[s][r] = v;
            }
        }
    }
    let curves: Vec<DelongCurve> = (0..k)
        .map(|r| {
            let var = if cov[r][r].is_finite() { cov[r][r].max(0.0) } else { f64::NAN };
            let se = var.sqrt();
            DelongCurve {
                auc: pls[r].auc,
                variance: var,
                se,
                ci: delong_ci(pls[r].auc, se, z_crit),
                n_controls: nc,
                n_patients: np,
                direction: pls[r].direction,
                points: pls[r].points.clone(),
            }
        })
        .collect();

    let pairs = paired_pairs(&pls, nc, np, z_crit, p_adjust);
    let global = paired_global(&pls, nc, np);
    Ok(DelongComparison { paired: true, curves, covariance: cov, pairs, global })
}

/// Pairwise paired DeLong comparisons computed directly from placement differences so that
/// identical or strictly monotone markers produce exact zero variance.
fn paired_pairs(
    pls: &[Placements],
    nc: usize,
    np: usize,
    z_crit: f64,
    p_adjust: PAdjust,
) -> Vec<DelongPair> {
    let k = pls.len();
    let mut pairs = Vec::with_capacity(k * (k - 1) / 2);
    for i in 0..k {
        for j in (i + 1)..k {
            let diff = pls[i].auc - pls[j].auc;
            let (se, stat, pv, ci) = if nc < 2 || np < 2 {
                (f64::NAN, f64::NAN, f64::NAN, Interval::new(f64::NAN, f64::NAN))
            } else {
                let d10: Vec<f64> =
                    pls[i].v10.iter().zip(&pls[j].v10).map(|(&a, &b)| a - b).collect();
                let d01: Vec<f64> =
                    pls[i].v01.iter().zip(&pls[j].v01).map(|(&a, &b)| a - b).collect();
                let s10 = sample_cov(&d10, diff, &d10, diff);
                let s01 = sample_cov(&d01, diff, &d01, diff);
                let var = (s10 / np as f64 + s01 / nc as f64).max(0.0);
                let se = var.sqrt();
                if se == 0.0 {
                    if diff == 0.0 {
                        (0.0, 0.0, 1.0, Interval::new(0.0, 0.0))
                    } else {
                        (0.0, diff.signum() * f64::INFINITY, 0.0, Interval::new(diff, diff))
                    }
                } else {
                    let z = diff / se;
                    let pv = crate::p_min1(2.0 * norm_sf(z.abs()));
                    (se, z, pv, Interval::symmetric(diff, z_crit * se))
                }
            };
            pairs.push(DelongPair {
                i,
                j,
                diff,
                se,
                statistic: stat,
                df: None,
                p: pv,
                p_adjusted: pv,
                ci,
            });
        }
    }
    let raw: Vec<f64> = pairs.iter().map(|pair| pair.p).collect();
    let adj = adjust(&raw, p_adjust);
    for (pair, a) in pairs.iter_mut().zip(adj) {
        pair.p_adjusted = a;
    }
    pairs
}

/// Global paired DeLong omnibus test using placement-difference contrasts against curve 0.
fn paired_global(pls: &[Placements], nc: usize, np: usize) -> DelongGlobal {
    let q = pls.len() - 1;
    if nc < 2 || np < 2 {
        return DelongGlobal { chi_square: f64::NAN, df: q, p: f64::NAN };
    }
    let diffs: Vec<f64> = (1..pls.len()).map(|r| pls[0].auc - pls[r].auc).collect();
    let d10: Vec<Vec<f64>> = (1..pls.len())
        .map(|r| pls[0].v10.iter().zip(&pls[r].v10).map(|(&a, &b)| a - b).collect())
        .collect();
    let d01: Vec<Vec<f64>> = (1..pls.len())
        .map(|r| pls[0].v01.iter().zip(&pls[r].v01).map(|(&a, &b)| a - b).collect())
        .collect();
    let mut c = Matrix::zeros(q, q);
    for r in 0..q {
        for s in r..q {
            let s10 = sample_cov(&d10[r], diffs[r], &d10[s], diffs[s]);
            let s01 = sample_cov(&d01[r], diffs[r], &d01[s], diffs[s]);
            let v = s10 / np as f64 + s01 / nc as f64;
            c[(r, s)] = v;
            c[(s, r)] = v;
        }
    }
    delong_global_test(&diffs, &c)
}

/// Compares two or more independent ROC curves (different groups of subjects) using DeLong's
/// variance estimator. Pairwise tests follow pROC's Student t approximation with
/// Welch-Satterthwaite degrees of freedom.
///
/// # Errors
///
/// Returns `NotEnoughData` if fewer than two groups are provided or any group lacks controls
/// or patients.
pub fn delong_unpaired(
    groups: &[(&[f64], &[f64])],
    direction: RocDirection,
    confidence: f64,
    p_adjust: PAdjust,
) -> StatsResult<DelongComparison> {
    let k = groups.len();
    if k < 2 {
        return Err(not_enough("at least two groups are needed to compare ROC curves"));
    }
    let z_crit = norm_quantile(0.5 + confidence / 2.0);
    let mut curves = Vec::with_capacity(k);
    let mut cov = vec![vec![0.0; k]; k];
    for (r, &(controls, patients)) in groups.iter().enumerate() {
        let c: Vec<f64> = controls.iter().copied().filter(|v| v.is_finite()).collect();
        let p: Vec<f64> = patients.iter().copied().filter(|v| v.is_finite()).collect();
        let (nc, np) = (c.len(), p.len());
        if nc == 0 || np == 0 {
            return Err(not_enough("each group needs both controls and patients"));
        }
        let pl = placements(&c, &p, direction);
        let var = if nc >= 2 && np >= 2 {
            let s10 = sample_cov(&pl.v10, pl.auc, &pl.v10, pl.auc);
            let s01 = sample_cov(&pl.v01, pl.auc, &pl.v01, pl.auc);
            (s10 / np as f64 + s01 / nc as f64).max(0.0)
        } else {
            f64::NAN
        };
        let se = var.sqrt();
        cov[r][r] = var;
        curves.push(DelongCurve {
            auc: pl.auc,
            variance: var,
            se,
            ci: delong_ci(pl.auc, se, z_crit),
            n_controls: nc,
            n_patients: np,
            direction: pl.direction,
            points: pl.points,
        });
    }

    let pairs = unpaired_pairs(&curves, confidence, p_adjust);
    let q = k - 1;
    let diffs: Vec<f64> = (1..k).map(|r| curves[0].auc - curves[r].auc).collect();
    let mut c = Matrix::zeros(q, q);
    for r in 0..q {
        for s in 0..q {
            c[(r, s)] = curves[0].variance + if r == s { curves[r + 1].variance } else { 0.0 };
        }
    }
    let global = delong_global_test(&diffs, &c);
    Ok(DelongComparison { paired: false, curves, covariance: cov, pairs, global })
}

/// Pairwise unpaired DeLong comparisons using pROC's Welch-Satterthwaite Student t test.
fn unpaired_pairs(curves: &[DelongCurve], confidence: f64, p_adjust: PAdjust) -> Vec<DelongPair> {
    let k = curves.len();
    let mut pairs = Vec::with_capacity(k * (k - 1) / 2);
    for i in 0..k {
        for j in (i + 1)..k {
            let ci_g = &curves[i];
            let cj_g = &curves[j];
            let diff = ci_g.auc - cj_g.auc;
            let (vi, vj) = (ci_g.variance, cj_g.variance);
            let (se, stat, df, pv, ci) = if !vi.is_finite() || !vj.is_finite() {
                (f64::NAN, f64::NAN, f64::NAN, f64::NAN, Interval::new(f64::NAN, f64::NAN))
            } else {
                let var = vi + vj;
                let se = var.sqrt();
                if var == 0.0 {
                    let stat = if diff == 0.0 { f64::NAN } else { diff.signum() * f64::INFINITY };
                    (0.0, stat, f64::NAN, f64::NAN, Interval::new(f64::NAN, f64::NAN))
                } else {
                    let ni = (ci_g.n_controls + ci_g.n_patients) as f64;
                    let nj = (cj_g.n_controls + cj_g.n_patients) as f64;
                    let df = var * var / (vi * vi / (ni - 1.0) + vj * vj / (nj - 1.0));
                    let t = diff / se;
                    let dist = StudentT::new(df);
                    let pv = crate::p_min1(2.0 * dist.sf(t.abs()));
                    let t_crit = dist.quantile(0.5 + confidence / 2.0);
                    (se, t, df, pv, Interval::symmetric(diff, t_crit * se))
                }
            };
            pairs.push(DelongPair {
                i,
                j,
                diff,
                se,
                statistic: stat,
                df: Some(df),
                p: pv,
                p_adjusted: pv,
                ci,
            });
        }
    }
    let raw: Vec<f64> = pairs.iter().map(|pair| pair.p).collect();
    let adj = adjust(&raw, p_adjust);
    for (pair, a) in pairs.iter_mut().zip(adj) {
        pair.p_adjusted = a;
    }
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delong_paired_and_unpaired_match_proc() {
        let y = [
            false, false, false, false, false, false, false, false, true, true, true, true, true,
            true, true, true,
        ];
        let m1 = [1., 2., 3., 4., 2., 3., 5., 4., 4., 6., 7., 8., 5., 9., 8., 10.];
        let m2 = [2., 3., 2., 5., 4., 3., 4., 6., 3., 5., 6., 5., 7., 6., 7., 8.];
        let res = delong_paired(&y, &[&m1, &m2], RocDirection::Higher, 0.95, PAdjust::None)
            .expect("paired DeLong");
        // Verified against pROC 1.19.1.
        assert!((res.curves[0].auc - 0.9609375).abs() < 1e-12);
        assert!((res.curves[0].variance - 0.0015171595982142857).abs() < 1e-12);
        assert!((res.curves[1].auc - 0.859375).abs() < 1e-12);
        assert!((res.curves[1].variance - 0.008998325892857144).abs() < 1e-12);
        assert!((res.covariance[0][1] - 0.002476283482142857).abs() < 1e-12);
        let pair = &res.pairs[0];
        assert!((pair.statistic - 1.3617018671212981).abs() < 1e-12);
        assert!((pair.p - 0.17329199178962268).abs() < 1e-12);
        assert!((pair.ci.lower - (-0.04462136519559451)).abs() < 1e-12);
        assert!((pair.ci.upper - 0.24774636519559451).abs() < 1e-12);
        // For k = 2 paired curves, global chi2 == z^2 and global P == pairwise P.
        assert!((res.global.chi_square - pair.statistic * pair.statistic).abs() < 1e-10);
        assert!((res.global.p - pair.p).abs() < 1e-10);

        // Unpaired against pROC 1.19.1.
        let c1 = &m1[..8];
        let p1 = &m1[8..];
        let c3 = [1., 3., 2., 4., 5., 3.];
        let p3 = [4., 5., 6., 7., 4.];
        let u = delong_unpaired(&[(c1, p1), (&c3, &p3)], RocDirection::Higher, 0.95, PAdjust::None)
            .expect("unpaired DeLong");
        assert!((u.curves[1].auc - 0.8833333333333333).abs() < 1e-12);
        assert!((u.pairs[0].statistic - 0.7188021).abs() < 1e-6);
        assert!((u.pairs[0].df.unwrap() - 13.02228).abs() < 1e-4);
        assert!((u.pairs[0].p - 0.4849618).abs() < 1e-6);
    }

    #[test]
    fn delong_edge_cases() {
        let y = [false, false, false, false, true, true, true, true];
        let perf = [1., 2., 3., 4., 5., 6., 7., 8.];
        let rev = [5., 6., 7., 8., 1., 2., 3., 4.];
        let mid = [1., 2., 4., 5., 3., 6., 7., 8.];
        // Identical markers: zero difference, zero SE, P = 1.
        let id = delong_paired(&y, &[&mid, &mid], RocDirection::Higher, 0.95, PAdjust::None)
            .expect("identical markers");
        assert_eq!(id.pairs[0].diff, 0.0);
        assert_eq!(id.pairs[0].se, 0.0);
        assert_eq!(id.pairs[0].statistic, 0.0);
        assert_eq!(id.pairs[0].p, 1.0);
        assert_eq!(id.global.df, 0);
        assert_eq!(id.global.p, 1.0);

        // Perfect (AUC = 1) vs reversed (AUC = 0): zero variance, non-zero diff -> Inf, P = 0.
        let sep = delong_paired(&y, &[&perf, &rev], RocDirection::Higher, 0.95, PAdjust::None)
            .expect("perfect vs reversed");
        assert_eq!(sep.curves[0].auc, 1.0);
        assert_eq!(sep.curves[0].variance, 0.0);
        assert!(sep.pairs[0].statistic.is_infinite());
        assert_eq!(sep.pairs[0].p, 0.0);
        assert_eq!(sep.global.p, 0.0);

        // Auto direction flips reversed marker so AUC = 1.
        let auto = delong_paired(&y, &[&perf, &rev], RocDirection::Auto, 0.95, PAdjust::None)
            .expect("auto direction");
        assert_eq!(auto.curves[1].direction, RocDirection::Lower);
        assert_eq!(auto.curves[1].auc, 1.0);
        assert_eq!(auto.pairs[0].p, 1.0);

        // Single patient: AUC computed, variance and tests undefined (NaN).
        let y1 = [false, false, false, false, true];
        let a1 = [1., 2., 3., 4., 5.];
        let b1 = [1., 2., 4., 5., 3.];
        let s1 = delong_paired(&y1, &[&a1, &b1], RocDirection::Higher, 0.95, PAdjust::None)
            .expect("single patient");
        assert_eq!(s1.curves[0].auc, 1.0);
        assert_eq!(s1.curves[1].auc, 0.5);
        assert!(s1.curves[0].variance.is_nan());
        assert!(s1.pairs[0].p.is_nan());
        assert!(s1.global.p.is_nan());
    }

    #[test]
    fn score_and_wald_intervals_of_the_area() {
        // 12 controls, 10 patients, 3 pairs lost: A = 117/120 = 0.975 (chapter 19).
        let controls: Vec<f64> = (1..=12).map(f64::from).collect();
        let mut patients = vec![9.5];
        patients.extend((13..=21).map(f64::from));
        let r = roc(&controls, &patients, 0.95, ProportionCi::WilsonBrown).unwrap();
        assert!((r.auc - 0.975).abs() < 1e-12);
        assert!((r.se - 0.03675).abs() < 1e-5);
        assert!((r.ci.lower - 0.76883).abs() < 1e-4 && (r.ci.upper - 0.99755).abs() < 1e-4);
        assert!((r.ci_wald.lower - 0.9030).abs() < 1e-3 && r.ci_wald.upper == 1.0);
    }

    #[test]
    fn perfect_and_random() {
        let r = roc(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0], 0.95, ProportionCi::WilsonBrown).unwrap();
        assert_eq!(r.auc, 1.0);
        // A complete separation still has an interval: θ with 1 − θ = z·√V(θ).
        assert_eq!(r.ci.upper, 1.0);
        assert!(r.ci.lower > 0.3 && r.ci.lower < 0.95, "{:?}", r.ci);
        let v = hanley_mcneil_variance(r.ci.lower, 3.0, 3.0);
        assert!((1.0 - r.ci.lower - 1.959964 * v.sqrt()).abs() < 1e-6);
        let r = roc(&[1.0, 2.0, 3.0, 4.0], &[1.0, 2.0, 3.0, 4.0], 0.95, ProportionCi::WilsonBrown)
            .unwrap();
        assert!((r.auc - 0.5).abs() < 1e-12);
        assert_eq!(r.points.first().unwrap().sensitivity, 0.0);
        assert_eq!(r.points.last().unwrap().sensitivity, 1.0);
    }

    #[test]
    fn p_value_uses_the_variance_under_the_null_hypothesis() {
        // Area 0.80 with 10 + 10 subjects, no ties: z = 0.3 / sqrt(21 / 1200).
        let controls: Vec<f64> = (0..10).map(f64::from).collect();
        let patients: Vec<f64> =
            [3, 6, 9, 10, 11, 12, 13, 14, 15, 16].iter().map(|&v| f64::from(v) + 0.5).collect();
        let r = roc(&controls, &patients, 0.95, ProportionCi::WilsonBrown).unwrap();
        let z = (r.auc - 0.5) / (21.0f64 / 1200.0).sqrt();
        assert!((r.p - 2.0 * norm_sf(z.abs())).abs() < 1e-12, "{} {}", r.auc, r.p);
    }
}
