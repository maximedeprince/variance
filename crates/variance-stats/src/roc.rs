//! Receiver operating characteristic (ROC) curves.

use crate::Interval;
use crate::error::{StatsResult, not_enough};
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

#[cfg(test)]
mod tests {
    use super::*;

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
