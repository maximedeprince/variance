//! Multiplicity adjustment of P values: familywise error rate (FWER) corrections and
//! false discovery rate (FDR) procedures.

use serde::{Deserialize, Serialize};

/// P value adjustment method.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PAdjust {
    /// No correction.
    None,
    /// Bonferroni (Bonferroni-Dunn).
    Bonferroni,
    /// Šídák (Šídák-Bonferroni).
    Sidak,
    /// Holm step-down (Bonferroni-Holm).
    Holm,
    /// Holm-Šídák step-down.
    HolmSidak,
    /// Hochberg step-up.
    Hochberg,
    /// Benjamini-Hochberg FDR.
    BenjaminiHochberg,
    /// Benjamini-Yekutieli FDR (arbitrary dependence).
    BenjaminiYekutieli,
    /// Two-stage step-up of Benjamini, Krieger and Yekutieli.
    TwoStageBky,
}

impl PAdjust {
    /// Whether the method controls the FDR (adjusted values are q values).
    pub fn is_fdr(self) -> bool {
        matches!(self, Self::BenjaminiHochberg | Self::BenjaminiYekutieli | Self::TwoStageBky)
    }

    /// Human readable name.
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None (Fisher's LSD)",
            Self::Bonferroni => "Bonferroni-Dunn",
            Self::Sidak => "Šídák-Bonferroni",
            Self::Holm => "Holm",
            Self::HolmSidak => "Holm-Šídák",
            Self::Hochberg => "Hochberg",
            Self::BenjaminiHochberg => "Benjamini-Hochberg (FDR)",
            Self::BenjaminiYekutieli => "Benjamini-Yekutieli (FDR)",
            Self::TwoStageBky => "Two-stage FDR of Benjamini, Krieger and Yekutieli",
        }
    }
}

/// Indices of the P values from the smallest to the largest.
fn order_ascending(p: &[f64]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..p.len()).collect();
    idx.sort_by(|&a, &b| p[a].total_cmp(&p[b]));
    idx
}

/// Adjusts a family of P values. NaN entries are ignored (returned as NaN) and do not
/// count in the family size.
pub fn adjust(p: &[f64], method: PAdjust) -> Vec<f64> {
    let valid: Vec<usize> = (0..p.len()).filter(|&i| p[i].is_finite()).collect();
    let pv: Vec<f64> = valid.iter().map(|&i| p[i]).collect();
    let adj = adjust_finite(&pv, method);
    let mut out = vec![f64::NAN; p.len()];
    for (k, &i) in valid.iter().enumerate() {
        out[i] = adj[k];
    }
    out
}

/// Adjusted P values of finite P values by `method`.
fn adjust_finite(p: &[f64], method: PAdjust) -> Vec<f64> {
    let m = p.len();
    if m == 0 {
        return Vec::new();
    }
    let mf = m as f64;
    let ord = order_ascending(p);
    let mut out = vec![0.0; m];
    match method {
        PAdjust::None => out.copy_from_slice(p),
        PAdjust::Bonferroni => {
            for i in 0..m {
                out[i] = (p[i] * mf).min(1.0);
            }
        }
        PAdjust::Sidak => {
            for i in 0..m {
                out[i] = 1.0 - (1.0 - p[i]).powf(mf);
            }
        }
        PAdjust::Holm | PAdjust::HolmSidak => {
            let mut running = 0.0_f64;
            for (rank, &i) in ord.iter().enumerate() {
                let k = (m - rank) as f64;
                let a = if method == PAdjust::Holm {
                    (p[i] * k).min(1.0)
                } else {
                    1.0 - (1.0 - p[i]).powf(k)
                };
                running = running.max(a);
                out[i] = running;
            }
        }
        PAdjust::Hochberg => {
            let mut running = 1.0_f64;
            for (rank, &i) in ord.iter().enumerate().rev() {
                let k = (m - rank) as f64;
                running = running.min((p[i] * k).min(1.0));
                out[i] = running;
            }
        }
        PAdjust::BenjaminiHochberg | PAdjust::BenjaminiYekutieli => {
            let c = if method == PAdjust::BenjaminiYekutieli {
                (1..=m).map(|i| 1.0 / i as f64).sum::<f64>()
            } else {
                1.0
            };
            let mut running = 1.0_f64;
            for (rank, &i) in ord.iter().enumerate().rev() {
                let r = (rank + 1) as f64;
                running = running.min((p[i] * mf * c / r).min(1.0));
                out[i] = running;
            }
        }
        PAdjust::TwoStageBky => return bky_q_values(p),
    }
    out
}

/// Suffix minima of `sorted[i] / (i + 1)`: a step-up procedure rejects the hypotheses of
/// rank ≤ k where k is the length of the prefix of suffix minima below the threshold.
fn suffix_min_ratios(sorted: &[f64]) -> Vec<f64> {
    let m = sorted.len();
    let mut smin = vec![0.0; m];
    let mut running = f64::INFINITY;
    for i in (0..m).rev() {
        running = running.min(sorted[i] / (i + 1) as f64);
        smin[i] = running;
    }
    smin
}

/// Number of step-up rejections with per-rank threshold `rank · thr`.
fn step_up_count(smin: &[f64], thr: f64) -> usize {
    smin.partition_point(|&v| v <= thr)
}

/// Number of discoveries of the BKY two-stage procedure at FDR level `q`.
fn bky_count(smin: &[f64], q: f64) -> usize {
    let m = smin.len();
    let q1 = q / (1.0 + q);
    let r1 = step_up_count(smin, q1 / m as f64);
    if r1 == 0 || r1 == m {
        return r1;
    }
    step_up_count(smin, q1 / (m - r1) as f64)
}

/// Discoveries of the BKY two-stage procedure at level `q` (true = discovery).
pub fn bky_discoveries(p: &[f64], q: f64) -> Vec<bool> {
    let ord = order_ascending(p);
    let sorted: Vec<f64> = ord.iter().map(|&i| p[i]).collect();
    let r = bky_count(&suffix_min_ratios(&sorted), q);
    let mut out = vec![false; p.len()];
    for &i in ord.iter().take(r) {
        out[i] = true;
    }
    out
}

/// q values of the BKY two-stage procedure: the smallest FDR level at which each
/// hypothesis is rejected. Computed by bisection on the (monotone) discovery count.
fn bky_q_values(p: &[f64]) -> Vec<f64> {
    let m = p.len();
    let ord = order_ascending(p);
    let sorted: Vec<f64> = ord.iter().map(|&i| p[i]).collect();
    let smin = suffix_min_ratios(&sorted);
    let mut q_sorted = vec![1.0; m];
    // q values are non-decreasing with rank; bisection per rank with a narrowing lower bound.
    let mut lower = 0.0_f64;
    let max_count = bky_count(&smin, 1.0);
    for k in 0..m {
        let needed = k + 1;
        if max_count < needed {
            for v in q_sorted.iter_mut().skip(k) {
                *v = 1.0;
            }
            break;
        }
        let (mut lo, mut hi) = (lower, 1.0_f64);
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if bky_count(&smin, mid) >= needed {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        q_sorted[k] = hi.min(1.0);
        lower = lo;
    }
    let mut out = vec![1.0; m];
    for (k, &i) in ord.iter().enumerate() {
        out[i] = q_sorted[k];
    }
    out
}

/// Šídák per-comparison significance threshold for a family of `k` comparisons.
pub fn sidak_alpha(alpha: f64, k: usize) -> f64 {
    1.0 - (1.0 - alpha).powf(1.0 / k as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bh_and_holm() {
        let p = [0.01, 0.04, 0.03, 0.005];
        let bh = adjust(&p, PAdjust::BenjaminiHochberg);
        assert!((bh[3] - 0.02).abs() < 1e-12);
        assert!((bh[0] - 0.02).abs() < 1e-12);
        assert!((bh[1] - 0.04).abs() < 1e-12);
        let holm = adjust(&p, PAdjust::Holm);
        assert!((holm[3] - 0.02).abs() < 1e-12);
        assert!((holm[0] - 0.03).abs() < 1e-12);
        assert!((holm[2] - 0.06).abs() < 1e-12);
        assert!((holm[1] - 0.06).abs() < 1e-12);
        // Hochberg (step-up): sorted 0.005, 0.01, 0.03, 0.04 → min over the larger P of
        // (m − j + 1)·p(j): 0.02, 0.03, 0.04, 0.04 — never larger than Holm's.
        let hb = adjust(&p, PAdjust::Hochberg);
        assert!((hb[3] - 0.02).abs() < 1e-12);
        assert!((hb[0] - 0.03).abs() < 1e-12);
        assert!((hb[2] - 0.04).abs() < 1e-12 && (hb[1] - 0.04).abs() < 1e-12);
    }

    #[test]
    fn bky_two_stage() {
        // Hand computation at Q = 5 %: stage 1 rejects 5 (m0 = 2), stage 2 keeps 5.
        let p = [0.001, 0.002, 0.003, 0.004, 0.02, 0.5, 0.8];
        let d = bky_discoveries(&p, 0.05);
        assert_eq!(d.iter().filter(|x| **x).count(), 5);
        let q = adjust(&p, PAdjust::TwoStageBky);
        assert!(q[4] <= 0.05 && q[5] > 0.05, "{q:?}");
        assert!(q.windows(2).all(|w| w[0] <= w[1] + 1e-12));
    }
}
