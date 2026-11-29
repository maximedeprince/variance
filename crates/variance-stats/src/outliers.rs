//! Outlier detection: Grubbs' test (single and iterative) and the ROUT method
//! (robust regression followed by a false discovery rate decision, Motulsky & Brown 2006).

use crate::descriptive::{mean, sd};
use crate::dist::{Continuous, StudentT};
use serde::{Deserialize, Serialize};

/// Result of a single Grubbs test.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct GrubbsResult {
    /// Index of the most extreme value.
    pub index: usize,
    /// G statistic.
    pub g: f64,
    /// Critical G at the requested alpha.
    pub critical: f64,
    /// Whether the value is an outlier.
    pub is_outlier: bool,
}

/// Two-sided Grubbs test for one outlier among the finite values of `data`
/// (`index` refers to the position in `data`).
pub fn grubbs(data: &[f64], alpha: f64) -> Option<GrubbsResult> {
    let idx: Vec<usize> = (0..data.len()).filter(|&i| data[i].is_finite()).collect();
    let n = idx.len();
    if n < 3 {
        return None;
    }
    // Values minus the first one (exact for values sharing their leading digits): the mean
    // of values near 1e9 rounded to a double cost 2e-8 of G.
    let vals: Vec<f64> = idx.iter().map(|&i| data[i] - data[idx[0]]).collect();
    let m = mean(&vals);
    let s = sd(&vals);
    if s <= 0.0 {
        return None;
    }
    let (k, dev) = vals
        .iter()
        .enumerate()
        .map(|(k, v)| (k, (v - m).abs()))
        .fold((0, 0.0), |b, c| if c.1 > b.1 { c } else { b });
    let g = dev / s;
    let nf = n as f64;
    let t = StudentT::new(nf - 2.0).quantile(1.0 - alpha / (2.0 * nf));
    let critical = (nf - 1.0) / nf.sqrt() * (t * t / (nf - 2.0 + t * t)).sqrt();
    Some(GrubbsResult { index: idx[k], g, critical, is_outlier: g > critical })
}

/// Iterative Grubbs: removes outliers one at a time until none is found.
pub fn iterative_grubbs(data: &[f64], alpha: f64) -> Vec<usize> {
    let mut work: Vec<f64> = data.to_vec();
    let mut out = Vec::new();
    while let Some(r) = grubbs(&work, alpha) {
        if !r.is_outlier {
            break;
        }
        out.push(r.index);
        work[r.index] = f64::NAN;
    }
    out.sort_unstable();
    out
}

/// ROUT decision on the residuals of a robust fit: a flag per residual, the robust standard
/// deviation of the residuals and the P value of each residual.
#[derive(Debug, Clone, PartialEq)]
pub struct RoutDecision {
    /// Outlier flags.
    pub flags: Vec<bool>,
    /// Robust standard deviation of the residuals (RSDR); 0 when undetermined.
    pub rsdr: f64,
    /// Two-sided P value of each residual (NaN when undetermined).
    pub p: Vec<f64>,
}

/// ROUT decision on residuals from a robust fit with `n_params` parameters, at false
/// discovery rate `q` (as a fraction, e.g. 0.01).
pub fn rout_decision(residuals: &[f64], n_params: usize, q: f64) -> RoutDecision {
    let n = residuals.len();
    let mut out = RoutDecision { flags: vec![false; n], rsdr: 0.0, p: vec![f64::NAN; n] };
    if n <= n_params + 1 {
        return out;
    }
    let abs: Vec<f64> = residuals.iter().map(|r| r.abs()).collect();
    let mut sorted = abs.clone();
    sorted.sort_by(f64::total_cmp);
    let k = ((0.6827 * n as f64).ceil() as usize).clamp(1, n) - 1;
    let df = (n - n_params) as f64;
    let rsdr = sorted[k] * n as f64 / df;
    if rsdr <= 0.0 {
        return out;
    }
    out.rsdr = rsdr;
    let dist = StudentT::new(df);
    for (p, a) in out.p.iter_mut().zip(&abs) {
        *p = 2.0 * dist.sf(a / rsdr);
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| abs[b].total_cmp(&abs[a]));
    let mut last_outlier = None;
    for (rank, &i) in order.iter().enumerate() {
        // Benjamini-Hochberg: the largest residual (smallest P) against Q/N, the (k+1)-th
        // largest against Q(k+1)/N; every residual up to the last one below its threshold
        // is an outlier (step-up).
        let alpha_i = q * (rank + 1) as f64 / n as f64;
        if out.p[i] < alpha_i {
            last_outlier = Some(rank);
        }
    }
    if let Some(r) = last_outlier {
        for &i in order.iter().take(r + 1) {
            out.flags[i] = true;
        }
    }
    out
}

/// ROUT decision on residuals (flags only); see [`rout_decision`].
pub fn rout_flags(residuals: &[f64], n_params: usize, q: f64) -> Vec<bool> {
    rout_decision(residuals, n_params, q).flags
}

/// ROUT on a column of values: the robust center, the decision on the residuals (in the
/// order of the finite values) and the indices of the outliers in `data`.
#[derive(Debug, Clone, PartialEq)]
pub struct RoutColumn {
    /// Robust center (Cauchy M-estimate).
    pub center: f64,
    /// Decision on the residuals from the center.
    pub decision: RoutDecision,
    /// Indices of the outliers in the data.
    pub outliers: Vec<usize>,
}

/// ROUT on a column of values (robust location estimate, then FDR decision); `None` with
/// fewer than 3 values.
pub fn rout_column_detail(data: &[f64], q: f64) -> Option<RoutColumn> {
    let idx: Vec<usize> = (0..data.len()).filter(|&i| data[i].is_finite()).collect();
    if idx.len() < 3 {
        return None;
    }
    // Values minus the first one (exact for values sharing their leading digits).
    let first = data[idx[0]];
    let vals: Vec<f64> = idx.iter().map(|&i| data[i] - first).collect();
    let size = idx.iter().fold(0.0_f64, |m, &i| m.max(data[i].abs()));
    // Robust location: Cauchy M-estimate by IRLS, started at the median; it stops when a step
    // is below 1e-12 of the scale of the data (spread and distance to the first value).
    let mut loc = crate::descriptive::median(&vals);
    for _ in 0..100 {
        let mut abs: Vec<f64> = vals.iter().map(|v| (v - loc).abs()).collect();
        abs.sort_by(f64::total_cmp);
        let k = ((0.6827 * abs.len() as f64).ceil() as usize).clamp(1, abs.len()) - 1;
        let c = (2.385 * abs[k]).max(1e-12);
        let (mut sw, mut swy) = (0.0, 0.0);
        for v in &vals {
            let w = 1.0 / (1.0 + ((v - loc) / c).powi(2));
            sw += w;
            swy += w * v;
        }
        let next = swy / sw;
        if (next - loc).abs() < 1e-12 * (loc.abs() + c) {
            loc = next;
            break;
        }
        loc = next;
    }
    let res: Vec<f64> = vals.iter().map(|v| v - loc).collect();
    let mut decision = rout_decision(&res, 1, q);
    // At least 68 % of equal values: the robust SD is zero up to rounding (a residual of 1e-25
    // left by the iterations). Without a scale, no value is declared an outlier (documented).
    if decision.rsdr > 0.0 && decision.rsdr <= 64.0 * f64::EPSILON * size {
        decision =
            RoutDecision { flags: vec![false; res.len()], rsdr: 0.0, p: vec![f64::NAN; res.len()] };
    }
    let outliers =
        decision.flags.iter().enumerate().filter(|(_, f)| **f).map(|(k, _)| idx[k]).collect();
    Some(RoutColumn { center: loc + first, decision, outliers })
}

/// ROUT on a column of values: the indices of the outliers.
pub fn rout_column(data: &[f64], q: f64) -> Vec<usize> {
    rout_column_detail(data, q).map(|r| r.outliers).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_values_and_tied_columns() {
        // The same column with an offset of 1e9: the same G to 1e-12 (2e-8 with the mean of
        // the raw values). Mostly equal values: no robust scale, no ROUT outlier (the iterations
        // left a robust SD of 1e-25 and two "outliers").
        // (Quarters: the values plus 1e9 stay exact, so the inputs are the same.)
        let base = [0.0, 1.0, 1.0, 1.0, -1.5, -1.25, 1.0, 2.0, -1.75, 1.0, -0.5, -0.75, 10.0];
        let off: Vec<f64> = base.iter().map(|v| v + 1e9).collect();
        let (g0, g1) = (grubbs(&base, 0.05).unwrap(), grubbs(&off, 0.05).unwrap());
        assert!((g0.g - g1.g).abs() < 1e-12 * g0.g, "{} {}", g0.g, g1.g);
        let tied = [29.8, 29.8, 29.8, 29.8, 29.8, 29.8, 29.8, 29.8, 31.0, 28.0, 29.8];
        let r = rout_column_detail(&tied, 0.01).unwrap();
        assert!(r.outliers.is_empty() && r.decision.rsdr == 0.0, "{:?}", r.decision);
        assert!((r.center - 29.8).abs() < 1e-12);
    }

    #[test]
    fn grubbs_finds_outlier() {
        let d = [10.1, 9.9, 10.0, 10.2, 9.8, 10.1, 9.9, 15.0];
        let r = grubbs(&d, 0.05).unwrap();
        assert!(r.is_outlier && r.index == 7);
        assert_eq!(iterative_grubbs(&d, 0.05), vec![7]);
    }

    #[test]
    fn rout_details_match_the_guide() {
        // Chapter 12, first example: the value 5.718 entered as 57.18.
        let d =
            [4.432, 4.836, 5.128, 5.206, 5.235, 5.238, 5.303, 5.348, 5.378, 5.584, 5.605, 57.18];
        let r = rout_column_detail(&d, 0.01).unwrap();
        assert!((r.center - 5.2411).abs() < 5e-4, "{}", r.center);
        assert!((r.decision.rsdr - 0.36389 * 12.0 / 11.0).abs() < 1e-4, "{}", r.decision.rsdr);
        assert_eq!(r.outliers, vec![11]);
        let pmin = r.decision.p.iter().copied().fold(f64::NAN, f64::min);
        assert!(pmin < 1e-10 && r.decision.p[11] == pmin);
    }

    #[test]
    fn rout_finds_outlier() {
        let d = [10.1, 9.9, 10.0, 10.2, 9.8, 10.1, 9.9, 10.05, 9.95, 30.0];
        assert_eq!(rout_column(&d, 0.01), vec![9]);
        let clean = [10.1, 9.9, 10.0, 10.2, 9.8, 10.1, 9.9, 10.05];
        assert!(rout_column(&clean, 0.01).is_empty());
    }

    #[test]
    fn rout_thresholds_follow_benjamini_hochberg() {
        // The largest residual (t = 2.71, P = 0.014 with 19 df) is below Q = 10 % but above
        // Q/N = 0.005: it is not an outlier.
        let mut res: Vec<f64> = (1..20)
            .map(|i| if i % 2 == 0 { 0.1 * f64::from(i) } else { -0.1 * f64::from(i) })
            .collect();
        res.push(4.0);
        assert!(rout_flags(&res, 1, 0.1).iter().all(|f| !f));
        // A much larger one is.
        res[19] = 9.0;
        assert_eq!(rout_flags(&res, 1, 0.1).iter().filter(|f| **f).count(), 1);
    }
}
