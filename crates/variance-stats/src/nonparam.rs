//! Nonparametric tests: Mann-Whitney, Wilcoxon signed-rank, Kolmogorov-Smirnov (two
//! samples), Kruskal-Wallis, Friedman, and Dunn's multiple comparisons.

use crate::descriptive::{median, sorted};
use crate::dist::chi2_sf;
use crate::error::{StatsResult, invalid, not_enough};
use crate::rank::rank;
use crate::special::{norm_cdf, norm_quantile, norm_sf};
use crate::{Interval, Tail};
use serde::{Deserialize, Serialize};

/// Result of a rank test comparing two groups.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankTest {
    /// Main statistic (U, W or D).
    pub statistic: f64,
    /// P value.
    pub p: f64,
    /// Whether the P value is exact (otherwise from a normal approximation).
    pub exact: bool,
    /// Sum of ranks per group (A, B) when relevant.
    pub rank_sums: (f64, f64),
    /// Difference between medians (B − A) or median of differences.
    pub median_difference: f64,
    /// Hodges-Lehmann estimate with its confidence interval, if computable.
    pub hodges_lehmann: Option<(f64, Interval)>,
}

/// Exact null distribution of the Mann-Whitney U statistic (no ties): counts of
/// arrangements for each U value, normalised to probabilities.
fn mann_whitney_exact_pmf(n1: usize, n2: usize) -> Vec<f64> {
    // f[j][u]: number of sequences with i items of group 1 and j of group 2 giving U = u.
    let max_u = n1 * n2;
    let mut prev: Vec<Vec<f64>> = (0..=n2)
        .map(|_| {
            let mut v = vec![0.0; max_u + 1];
            v[0] = 1.0;
            v
        })
        .collect();
    for _i in 1..=n1 {
        let mut cur: Vec<Vec<f64>> = vec![vec![0.0; max_u + 1]; n2 + 1];
        cur[0][0] = 1.0;
        for j in 1..=n2 {
            for u in 0..=max_u {
                let mut v = cur[j - 1][u];
                if u >= j {
                    v += prev[j][u - j];
                }
                cur[j][u] = v;
            }
        }
        prev = cur;
    }
    let counts = &prev[n2];
    let total: f64 = counts.iter().sum();
    counts.iter().map(|c| c / total).collect()
}

/// Mann-Whitney U test. Exact P values are used when both samples are small (n ≤ 50)
/// and there are no ties. Otherwise, the normal approximation adjusts for ties.
///
/// # Errors
///
/// Returns `NotEnoughData` when a group is empty, and `InvalidArgument` when all the values are
/// identical.
pub fn mann_whitney(a: &[f64], b: &[f64], tail: Tail, confidence: f64) -> StatsResult<RankTest> {
    mann_whitney_with_correction(a, b, tail, confidence, false)
}

/// Mann-Whitney U test with optional continuity correction for the normal approximation.
/// The exact P value and the Hodges-Lehmann interval are independent of this option.
///
/// # Errors
///
/// Returns `NotEnoughData` when a group is empty, and `InvalidArgument` when all the values are
/// identical.
pub fn mann_whitney_with_correction(
    a: &[f64],
    b: &[f64],
    tail: Tail,
    confidence: f64,
    continuity_correction: bool,
) -> StatsResult<RankTest> {
    let (n1, n2) = (a.len(), b.len());
    if n1 == 0 || n2 == 0 {
        return Err(not_enough("each group needs at least one value"));
    }
    let all: Vec<f64> = a.iter().chain(b).copied().collect();
    let r = rank(&all);
    let ra: f64 = r.ranks[..n1].iter().sum();
    let rb: f64 = r.ranks[n1..].iter().sum();
    let (n1f, n2f) = (n1 as f64, n2 as f64);
    let ua = ra - n1f * (n1f + 1.0) / 2.0; // number of (a > b) pairs + ties/2
    let ub = n1f * n2f - ua;
    let u = ua.min(ub);
    let (p, exact) = if !r.has_ties() && n1 <= 50 && n2 <= 50 {
        let pmf = mann_whitney_exact_pmf(n1, n2);
        // Without ties, U_A is an integer. Both tails are summed directly: 1 − P(U_A < ua)
        // lost the small upper tails to cancellation, and gave 1 − P(U_A = 0) instead of 1
        // for ua = 0 (the index −1 became 0).
        let k = ua.round() as usize;
        // ua large means A tends to be larger than B.
        let all = |v: f64, whole: bool| if whole { 1.0 } else { v };
        let p_upper = all(pmf.iter().skip(k).sum(), k == 0); // P(U_A ≥ ua)
        let p_lower = all(pmf.iter().take(k + 1).sum(), k + 1 >= pmf.len()); // P(U_A ≤ ua)
        // Alternative "Greater" means B > A, i.e. small U_A.
        let p = match tail {
            Tail::Two => crate::p_min1(2.0 * crate::nan_min(p_upper, p_lower)),
            Tail::Greater => p_lower,
            Tail::Less => p_upper,
        };
        (p, true)
    } else {
        let n = n1f + n2f;
        let mean_u = n1f * n2f / 2.0;
        let var = n1f * n2f / 12.0 * ((n + 1.0) - r.tie_sum_cubed() / (n * (n - 1.0)));
        if var <= 0.0 {
            return Err(invalid("all values are identical"));
        }
        let centered_u = ua - mean_u;
        // U_A decreases when B tends to be larger, so "Greater" uses the lower tail.
        let correction = if continuity_correction {
            match tail {
                Tail::Two => centered_u.clamp(-0.5, 0.5),
                Tail::Greater => -0.5,
                Tail::Less => 0.5,
            }
        } else {
            0.0
        };
        let z = (centered_u - correction) / var.sqrt();
        let p = match tail {
            Tail::Two => crate::p_min1(2.0 * norm_sf(z.abs())),
            Tail::Greater => norm_cdf(z),
            Tail::Less => norm_sf(z),
        };
        (p, false)
    };
    Ok(RankTest {
        statistic: u,
        p,
        exact,
        rank_sums: (ra, rb),
        median_difference: median(b) - median(a),
        hodges_lehmann: hodges_lehmann_two(a, b, confidence),
    })
}

/// Hodges-Lehmann estimate of the shift B − A with its (approximate) confidence interval.
pub fn hodges_lehmann_two(a: &[f64], b: &[f64], confidence: f64) -> Option<(f64, Interval)> {
    let (n1, n2) = (a.len(), b.len());
    if n1 == 0 || n2 == 0 || n1 * n2 > 4_000_000 {
        return None;
    }
    let mut diffs: Vec<f64> = Vec::with_capacity(n1 * n2);
    for &x in a {
        for &y in b {
            diffs.push(y - x);
        }
    }
    diffs.sort_by(f64::total_cmp);
    let est = median(&diffs);
    let (n1f, n2f) = (n1 as f64, n2 as f64);
    let z = norm_quantile(0.5 + confidence / 2.0);
    let k = (n1f * n2f / 2.0 - z * (n1f * n2f * (n1f + n2f + 1.0) / 12.0).sqrt()).floor();
    let k = (k.max(0.0) as usize).min(diffs.len() - 1);
    let m = diffs.len();
    Some((est, Interval::new(diffs[k], diffs[m - 1 - k])))
}

/// Exact null distribution of the Wilcoxon signed-rank statistic W+ for n pairs.
fn wilcoxon_exact_pmf(n: usize) -> Vec<f64> {
    let max = n * (n + 1) / 2;
    let mut counts = vec![0.0; max + 1];
    counts[0] = 1.0;
    for k in 1..=n {
        for s in (k..=max).rev() {
            counts[s] += counts[s - k];
        }
    }
    let total = 2f64.powi(n as i32);
    counts.iter().map(|c| c / total).collect()
}

/// Wilcoxon signed-rank test of the differences `d` against `mu`.
/// With `pratt`, zero differences are ranked and then dropped (Pratt's method);
/// otherwise they are simply discarded (Wilcoxon's method).
///
/// # Errors
///
/// Returns `NotEnoughData` when no difference is left (zero differences are dropped unless
/// `pratt`), and `InvalidArgument` when all the differences kept are zero.
pub fn wilcoxon_signed_rank(
    d: &[f64],
    mu: f64,
    pratt: bool,
    tail: Tail,
    confidence: f64,
) -> StatsResult<RankTest> {
    let diffs: Vec<f64> = d.iter().map(|v| v - mu).collect();
    let used: Vec<f64> =
        if pratt { diffs.clone() } else { diffs.iter().copied().filter(|v| *v != 0.0).collect() };
    if used.is_empty() {
        return Err(not_enough("no non-zero differences"));
    }
    let abs: Vec<f64> = used.iter().map(|v| v.abs()).collect();
    let r = rank(&abs);
    let mut w_plus = 0.0;
    let mut w_minus = 0.0;
    for (v, rk) in used.iter().zip(&r.ranks) {
        if *v > 0.0 {
            w_plus += rk;
        } else if *v < 0.0 {
            w_minus += rk;
        }
    }
    let nonzero = used.iter().filter(|v| **v != 0.0).count();
    let has_zero_or_ties = r.has_ties() || nonzero != used.len();
    let (p, exact) = if !has_zero_or_ties && nonzero <= 50 {
        let pmf = wilcoxon_exact_pmf(nonzero);
        let wp = w_plus.round() as usize;
        let p_lower: f64 = pmf.iter().take(wp + 1).sum();
        let p_upper: f64 = pmf.iter().skip(wp).sum();
        (tail.p_from_tails(p_upper, p_lower), true)
    } else {
        let n = used.len() as f64;
        let n0 = (used.len() - nonzero) as f64;
        let mean = (n * (n + 1.0) - n0 * (n0 + 1.0)) / 4.0;
        let var = (n * (n + 1.0) * (2.0 * n + 1.0) - n0 * (n0 + 1.0) * (2.0 * n0 + 1.0)) / 24.0
            - r.tie_sum_cubed() / 48.0;
        if var <= 0.0 {
            return Err(invalid("all differences are zero"));
        }
        let z = (w_plus - mean) / var.sqrt();
        (tail.p_from_tails(norm_sf(z), norm_cdf(z)), false)
    };
    // Hodges-Lehmann (Walsh averages).
    let nz: Vec<f64> = diffs.clone();
    let hl = if nz.len() <= 3000 && !nz.is_empty() {
        let mut walsh = Vec::with_capacity(nz.len() * (nz.len() + 1) / 2);
        for i in 0..nz.len() {
            for j in i..nz.len() {
                walsh.push((nz[i] + nz[j]) / 2.0);
            }
        }
        walsh.sort_by(f64::total_cmp);
        let n = nz.len() as f64;
        let z = norm_quantile(0.5 + confidence / 2.0);
        let k = (n * (n + 1.0) / 4.0 - z * (n * (n + 1.0) * (2.0 * n + 1.0) / 24.0).sqrt()).floor();
        let k = (k.max(0.0) as usize).min(walsh.len() - 1);
        let m = walsh.len();
        Some((median(&walsh) + mu, Interval::new(walsh[k] + mu, walsh[m - 1 - k] + mu)))
    } else {
        None
    };
    Ok(RankTest {
        statistic: w_plus - w_minus,
        p,
        exact,
        rank_sums: (w_plus, w_minus),
        median_difference: median(&diffs),
        hodges_lehmann: hl,
    })
}

/// Two-sample Kolmogorov-Smirnov test (asymptotic P value with small-sample correction).
///
/// # Errors
///
/// Returns `NotEnoughData` when a group is empty.
pub fn ks_two_sample(a: &[f64], b: &[f64]) -> StatsResult<RankTest> {
    let sa = sorted(a);
    let sb = sorted(b);
    let (n1, n2) = (sa.len(), sb.len());
    if n1 == 0 || n2 == 0 {
        return Err(not_enough("each group needs at least one value"));
    }
    let (mut i, mut j) = (0, 0);
    let mut d = 0.0_f64;
    while i < n1 && j < n2 {
        let v = sa[i].min(sb[j]);
        while i < n1 && sa[i] <= v {
            i += 1;
        }
        while j < n2 && sb[j] <= v {
            j += 1;
        }
        d = d.max((i as f64 / n1 as f64 - j as f64 / n2 as f64).abs());
    }
    let ne = (n1 * n2) as f64 / (n1 + n2) as f64;
    let lambda = (ne.sqrt() + 0.12 + 0.11 / ne.sqrt()) * d;
    // Kolmogorov distribution Q_KS(λ) = 2 Σ (−1)^{k−1} e^{−2k²λ²}
    let mut p = 0.0;
    if lambda < 0.2 {
        p = 1.0;
    } else {
        for k in 1..200 {
            let kf = k as f64;
            let term = 2.0 * (-1f64).powi(k - 1) * (-2.0 * kf * kf * lambda * lambda).exp();
            p += term;
            if term.abs() < 1e-16 {
                break;
            }
        }
    }
    Ok(RankTest {
        statistic: d,
        p: p.clamp(0.0, 1.0),
        exact: false,
        rank_sums: (f64::NAN, f64::NAN),
        median_difference: median(b) - median(a),
        hodges_lehmann: None,
    })
}

/// Result of a k-sample rank test (Kruskal-Wallis or Friedman).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KSampleRankTest {
    /// Statistic (H or Fr), corrected for ties.
    pub statistic: f64,
    /// Degrees of freedom.
    pub df: f64,
    /// P value.
    pub p: f64,
    /// Mean rank of each group.
    pub mean_ranks: Vec<f64>,
    /// Rank sums of each group.
    pub rank_sums: Vec<f64>,
    /// Group sizes.
    pub n: Vec<usize>,
    /// Variance term used by Dunn's test: N(N+1)/12 − tie correction (Kruskal-Wallis),
    /// or k(k+1)/(6n) (Friedman).
    pub dunn_variance: f64,
}

/// Kruskal-Wallis test.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than two groups or too few values, and `InvalidArgument` when
/// all the values are identical.
pub fn kruskal_wallis(groups: &[Vec<f64>]) -> StatsResult<KSampleRankTest> {
    let k = groups.len();
    if k < 2 {
        return Err(not_enough("at least two groups are needed"));
    }
    let all: Vec<f64> = groups.iter().flatten().copied().collect();
    let n = all.len() as f64;
    if all.len() < 3 {
        return Err(not_enough("too few values"));
    }
    let r = rank(&all);
    let mut offset = 0;
    let mut rank_sums = Vec::with_capacity(k);
    for g in groups {
        rank_sums.push(r.ranks[offset..offset + g.len()].iter().sum::<f64>());
        offset += g.len();
    }
    // Centred form, Σ (R_j − n_j (N + 1)/2)² / n_j: the rank sums and n_j (N + 1)/2 are exact
    // (integers or halves), so H is exactly 0 when the mean ranks are equal. The expanded
    // form 12/(N(N + 1)) Σ R_j²/n_j − 3(N + 1) left a rounding noise there (H = 1e-14), which
    // moves P away from 1 (P = 1 − 1e-7 with 1 df).
    let h: f64 = 12.0 / (n * (n + 1.0))
        * groups
            .iter()
            .zip(&rank_sums)
            .filter(|(g, _)| !g.is_empty())
            .map(|(g, s)| {
                let ng = g.len() as f64;
                (s - ng * (n + 1.0) / 2.0).powi(2) / ng
            })
            .sum::<f64>();
    let correction = 1.0 - r.tie_sum_cubed() / (n * n * n - n);
    // All values tied: the ranks carry no information (this used to give H = 0, P = 1).
    if correction <= 0.0 {
        return Err(invalid("all values are identical"));
    }
    let h = h / correction;
    let df = (groups.iter().filter(|g| !g.is_empty()).count() - 1) as f64;
    let mean_ranks = groups.iter().zip(&rank_sums).map(|(g, s)| s / g.len() as f64).collect();
    let dunn_variance = n * (n + 1.0) / 12.0 - r.tie_sum_cubed() / (12.0 * (n - 1.0));
    Ok(KSampleRankTest {
        statistic: h,
        df,
        p: chi2_sf(h, df),
        mean_ranks,
        rank_sums,
        n: groups.iter().map(Vec::len).collect(),
        dunn_variance,
    })
}

/// Friedman test. `rows[i][j]` is subject i under treatment j (complete rows only).
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than two subjects, and `InvalidArgument` when the rows do not
/// all have the same number (two or more) of treatments.
pub fn friedman(rows: &[Vec<f64>]) -> StatsResult<KSampleRankTest> {
    let n = rows.len();
    if n < 2 {
        return Err(not_enough("at least two subjects are needed"));
    }
    let k = rows[0].len();
    if k < 2 || rows.iter().any(|r| r.len() != k) {
        return Err(invalid("rows must all have the same number (≥ 2) of treatments"));
    }
    let mut rank_sums = vec![0.0; k];
    let mut tie_term = 0.0;
    for row in rows {
        let r = rank(row);
        for j in 0..k {
            rank_sums[j] += r.ranks[j];
        }
        tie_term += r.tie_sum_cubed();
    }
    let (nf, kf) = (n as f64, k as f64);
    let ss: f64 = rank_sums.iter().map(|r| r * r).sum();
    let num = 12.0 * ss - 3.0 * nf * nf * kf * (kf + 1.0).powi(2);
    let den = nf * kf * (kf + 1.0) - tie_term / (kf - 1.0);
    let fr = num / den;
    let df = kf - 1.0;
    Ok(KSampleRankTest {
        statistic: fr,
        df,
        p: chi2_sf(fr, df),
        mean_ranks: rank_sums.iter().map(|r| r / nf).collect(),
        rank_sums,
        n: vec![n; k],
        dunn_variance: kf * (kf + 1.0) / (6.0 * nf),
    })
}

/// One Dunn comparison: difference of mean ranks, z, and unadjusted two-tailed P value.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct DunnComparison {
    /// Index of the first group.
    pub i: usize,
    /// Index of the second group.
    pub j: usize,
    /// Mean rank difference (i − j).
    pub mean_rank_diff: f64,
    /// z statistic.
    pub z: f64,
    /// Unadjusted P value.
    pub p: f64,
}

/// Result of the Jonckheere-Terpstra test for a monotone trend across ordered independent groups.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JonckheereTerpstra {
    /// Jonckheere-Terpstra statistic `J = Σ_{i<j} U_{ij}`.
    pub statistic: f64,
    /// Null expectation `(N² − Σ n_i²) / 4`.
    pub mean: f64,
    /// Null standard deviation (exact tie-corrected formula).
    pub sd: f64,
    /// Standardized statistic `(J − mean) / sd`.
    pub z: f64,
    /// P value (exact Harding convolution when untied and `N ≤ 100`, normal approximation otherwise).
    pub p: f64,
    /// Whether the P value was computed from the exact null distribution.
    pub exact: bool,
    /// Mean overall rank of each group.
    pub mean_ranks: Vec<f64>,
    /// Group sizes.
    pub n: Vec<usize>,
    /// Tied-rank variance factor for Dunn's post-hoc comparisons.
    pub dunn_variance: f64,
}

/// Exact null distribution of the Jonckheere-Terpstra statistic `J` when there are no ties,
/// computed by convolving the exact Mann-Whitney U distributions of sizes `(N_1, n_2)`,
/// `(N_1 + n_2, n_3)`, ..., `(N - n_k, n_k)` (Harding, 1984).
fn jt_exact_pmf(sizes: &[usize]) -> Vec<f64> {
    let mut pmf = vec![1.0_f64];
    let mut acc = sizes[0];
    for &nj in &sizes[1..] {
        if nj == 0 {
            continue;
        }
        let step = mw_exact_pmf_compact(acc, nj);
        let mut next = vec![0.0_f64; pmf.len() + step.len() - 1];
        for (i, &p) in pmf.iter().enumerate() {
            if p == 0.0 {
                continue;
            }
            for (j, &q) in step.iter().enumerate() {
                next[i + j] += p * q;
            }
        }
        pmf = next;
        acc += nj;
    }
    pmf
}

/// Compact non-negative DP for the exact Mann-Whitney U probability mass function of `(a, b)`.
/// Bounds the inner `u` loop to `i * j`, avoiding subtraction and preserving full relative
/// precision in extreme tails.
fn mw_exact_pmf_compact(a: usize, b: usize) -> Vec<f64> {
    let (s, t) = if a <= b { (a, b) } else { (b, a) };
    let max_u = s * t;
    let mut prev: Vec<Vec<f64>> = vec![vec![1.0]; s + 1];
    for i in 1..=t {
        let mut cur: Vec<Vec<f64>> = Vec::with_capacity(s + 1);
        cur.push(vec![1.0]);
        for j in 1..=s {
            let lim = i * j;
            let mut row = vec![0.0_f64; lim + 1];
            let left = &cur[j - 1];
            for (u, &v) in left.iter().enumerate() {
                row[u] += v;
            }
            let up = &prev[j];
            for (u, &v) in up.iter().enumerate() {
                row[u + j] += v;
            }
            cur.push(row);
        }
        prev = cur;
    }
    let counts = &prev[s];
    debug_assert_eq!(counts.len(), max_u + 1);
    let total: f64 = counts.iter().sum();
    counts.iter().map(|&c| c / total).collect()
}

/// Counts `2 * U(a < b)` on two already-sorted slices: `+2` for every pair with `a[i] < b[j]`
/// and `+1` for every tie `a[i] == b[j]`.
fn two_u_sorted(a: &[f64], b: &[f64]) -> u64 {
    let nb = b.len();
    let mut lo = 0_usize;
    let mut hi = 0_usize;
    let mut acc = 0_u64;
    for &x in a {
        while lo < nb && b[lo] < x {
            lo += 1;
        }
        if hi < lo {
            hi = lo;
        }
        while hi < nb && b[hi] == x {
            hi += 1;
        }
        let ties = (hi - lo) as u64;
        let greater = (nb - hi) as u64;
        acc += 2 * greater + ties;
    }
    acc
}

/// Jonckheere-Terpstra test for an ordered monotone trend across `k >= 2` independent groups
/// (in the order supplied).
///
/// Uses the exact null distribution (Harding 1984 convolution) when there are no ties and the
/// total sample size is at most 100; otherwise uses the normal approximation with the exact
/// tie-corrected variance (Kendall 1975; Hollander, Wolfe & Chicken 2014).
///
/// `Tail::Greater` tests an increasing trend across groups (larger `J`), `Tail::Less` tests a
/// decreasing trend (smaller `J`), and `Tail::Two` tests a trend in either direction.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than two non-empty groups or fewer than three total values,
/// and `InvalidArgument` when all observations are identical.
pub fn jonckheere_terpstra(groups: &[Vec<f64>], tail: Tail) -> StatsResult<JonckheereTerpstra> {
    let k = groups.len();
    if k < 2 || groups.iter().filter(|g| !g.is_empty()).count() < 2 {
        return Err(not_enough("at least two non-empty groups are needed"));
    }
    let all: Vec<f64> = groups.iter().flat_map(|g| g.iter().copied()).collect();
    let n_total = all.len();
    if n_total < 3 {
        return Err(not_enough("too few values"));
    }
    let sorted_groups: Vec<Vec<f64>> = groups.iter().map(|g| sorted(g)).collect();
    let mut two_j = 0_u64;
    for i in 0..k {
        for j in (i + 1)..k {
            two_j += two_u_sorted(&sorted_groups[i], &sorted_groups[j]);
        }
    }
    let j_stat = (two_j as f64) * 0.5;

    let nf = n_total as f64;
    let ns: Vec<f64> = groups.iter().map(|g| g.len() as f64).collect();
    let mean_j = (nf * nf - ns.iter().map(|&ni| ni * ni).sum::<f64>()) / 4.0;

    let r = rank(&all);
    let mut offset = 0;
    let mut mean_ranks = Vec::with_capacity(k);
    for g in groups {
        let s: f64 = r.ranks[offset..offset + g.len()].iter().sum();
        mean_ranks.push(if g.is_empty() { f64::NAN } else { s / g.len() as f64 });
        offset += g.len();
    }
    let dunn_variance = nf * (nf + 1.0) / 12.0 - r.tie_sum_cubed() / (12.0 * (nf - 1.0));

    // Exact tie-corrected null variance of J.
    let mut all_sorted = all;
    all_sorted.sort_by(f64::total_cmp);
    let mut tie_sizes: Vec<f64> = Vec::new();
    let mut idx = 0;
    while idx < n_total {
        let mut end = idx + 1;
        while end < n_total && all_sorted[end] == all_sorted[idx] {
            end += 1;
        }
        tie_sizes.push((end - idx) as f64);
        idx = end;
    }
    let n_t1: f64 = ns.iter().map(|&m| m * (m - 1.0) * (2.0 * m + 5.0)).sum();
    let n_t2: f64 = ns.iter().map(|&m| m * (m - 1.0) * (m - 2.0)).sum();
    let n_t3: f64 = ns.iter().map(|&m| m * (m - 1.0)).sum();
    let t_t1: f64 = tie_sizes.iter().map(|&m| m * (m - 1.0) * (2.0 * m + 5.0)).sum();
    let t_t2: f64 = tie_sizes.iter().map(|&m| m * (m - 1.0) * (m - 2.0)).sum();
    let t_t3: f64 = tie_sizes.iter().map(|&m| m * (m - 1.0)).sum();

    let var_j = (nf * (nf - 1.0) * (2.0 * nf + 5.0) - n_t1 - t_t1) / 72.0
        + (n_t2 * t_t2) / (36.0 * nf * (nf - 1.0) * (nf - 2.0))
        + (n_t3 * t_t3) / (8.0 * nf * (nf - 1.0));
    // With a single value, rounding can leave this variance slightly above zero.
    if tie_sizes.len() == 1 || !var_j.is_finite() || var_j <= 0.0 {
        return Err(invalid("all values are identical"));
    }
    let sd_j = var_j.sqrt();
    let z = (j_stat - mean_j) / sd_j;

    let sizes: Vec<usize> = groups.iter().map(Vec::len).filter(|&s| s > 0).collect();
    let (p, exact) = if !r.has_ties() && n_total <= 100 {
        let pmf = jt_exact_pmf(&sizes);
        let k_idx = (two_j / 2) as usize;
        let p_inc = if k_idx == 0 { 1.0 } else { pmf[k_idx..].iter().sum::<f64>().min(1.0) };
        let p_dec =
            if k_idx + 1 >= pmf.len() { 1.0 } else { pmf[..=k_idx].iter().sum::<f64>().min(1.0) };
        let pv = match tail {
            Tail::Two => crate::p_min1(2.0 * crate::nan_min(p_inc, p_dec)),
            Tail::Greater => p_inc,
            Tail::Less => p_dec,
        };
        (pv, true)
    } else {
        let pv = match tail {
            Tail::Two => crate::p_min1(2.0 * norm_sf(z.abs())),
            Tail::Greater => norm_sf(z),
            Tail::Less => norm_cdf(z),
        };
        (pv, false)
    };

    Ok(JonckheereTerpstra {
        statistic: j_stat,
        mean: mean_j,
        sd: sd_j,
        z,
        p,
        exact,
        mean_ranks,
        n: groups.iter().map(Vec::len).collect(),
        dunn_variance,
    })
}

/// Dunn's comparisons for the given pairs, after a Kruskal-Wallis or Friedman test.
pub fn dunn(
    test: &KSampleRankTest,
    pairs: &[(usize, usize)],
    friedman_design: bool,
) -> Vec<DunnComparison> {
    pairs
        .iter()
        .map(|&(i, j)| {
            let diff = test.mean_ranks[i] - test.mean_ranks[j];
            let se = if friedman_design {
                test.dunn_variance.sqrt()
            } else {
                (test.dunn_variance * (1.0 / test.n[i] as f64 + 1.0 / test.n[j] as f64)).sqrt()
            };
            let z = diff / se;
            DunnComparison {
                i,
                j,
                mean_rank_diff: diff,
                z,
                p: crate::p_min1(2.0 * norm_sf(z.abs())),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mann_whitney_exact() {
        let a = [1.1, 2.2, 3.3, 4.4];
        let b = [5.5, 6.6, 7.7, 8.8];
        let r = mann_whitney(&a, &b, Tail::Two, 0.95).unwrap();
        assert!(r.exact);
        assert_eq!(r.statistic, 0.0);
        // P = 2 / C(8,4) = 2/70
        assert!((r.p - 2.0 / 70.0).abs() < 1e-12);
    }

    #[test]
    fn kruskal_wallis_with_equal_mean_ranks() {
        // Groups of 27 and 8 values with the same mean rank (18): H is exactly 0 and P is 1
        // (the expanded form gave H = 1.4e-14 and P = 1 − 9.5e-8).
        let a: Vec<f64> = (5..=31).map(f64::from).collect();
        let b: Vec<f64> = [1, 2, 3, 4, 32, 33, 34, 35].iter().map(|&v| f64::from(v)).collect();
        let r = kruskal_wallis(&[a, b]).unwrap();
        assert_eq!(r.statistic, 0.0);
        assert_eq!(r.p, 1.0);
    }

    #[test]
    fn kruskal_wallis_all_tied() {
        // Every value identical: the ranks carry no information (H = 0, P = 1 used to be shown).
        assert!(kruskal_wallis(&[vec![5.0, 5.0, 5.0], vec![5.0, 5.0], vec![5.0; 4]]).is_err());
    }

    #[test]
    fn mann_whitney_exact_tails() {
        // A entirely below B: P(U_A ≥ 0) = 1 for "second group smaller" (was 1 − 1/70).
        let a = [1.1, 2.2, 3.3, 4.4];
        let b = [5.5, 6.6, 7.7, 8.8];
        assert_eq!(mann_whitney(&a, &b, Tail::Less, 0.95).unwrap().p, 1.0);
        // A entirely above B, 20 + 20 values: two-sided P = 2 / C(40, 20) ≈ 1.45e-11, which
        // 1 − P(U_A < u_A) could not resolve.
        let a: Vec<f64> = (0..20).map(|i| 100.0 + f64::from(i)).collect();
        let b: Vec<f64> = (0..20).map(f64::from).collect();
        let r = mann_whitney(&a, &b, Tail::Two, 0.95).unwrap();
        let expected = 2.0 / 137_846_528_820.0;
        assert!((r.p - expected).abs() / expected < 1e-12, "{} vs {expected}", r.p);
    }

    #[test]
    fn wilcoxon_exact() {
        let d = [1.0, 2.0, 3.0, 4.0, 5.0];
        let r = wilcoxon_signed_rank(&d, 0.0, false, Tail::Two, 0.95).unwrap();
        assert!(r.exact);
        assert!((r.p - 2.0 / 32.0).abs() < 1e-12);
    }

    #[test]
    fn kruskal_and_friedman() {
        let g = vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0], vec![7.0, 8.0, 9.0]];
        let kw = kruskal_wallis(&g).unwrap();
        assert!((kw.statistic - 7.2).abs() < 1e-12);
        let rows = vec![
            vec![1.0, 2.0, 3.0],
            vec![1.0, 3.0, 2.0],
            vec![1.0, 2.0, 3.0],
            vec![2.0, 1.0, 3.0],
        ];
        let fr = friedman(&rows).unwrap();
        assert!((fr.statistic - 4.5).abs() < 1e-12);
    }

    #[test]
    fn jonckheere_terpstra_exact_and_tied() {
        // Untied 3×3: J = 25, exact P(J >= 25) = 8/1680 = 0.004761904761904762,
        // two-sided exact = 16/1680 = 0.009523809523809525.
        let g = vec![vec![1.1, 2.3, 3.0], vec![2.8, 4.1, 5.2], vec![4.9, 6.3, 7.5]];
        let two = jonckheere_terpstra(&g, Tail::Two).unwrap();
        assert!(two.exact);
        assert_eq!(two.statistic, 25.0);
        assert!((two.p - 16.0 / 1680.0).abs() < 1e-12);
        let inc = jonckheere_terpstra(&g, Tail::Greater).unwrap();
        assert!((inc.p - 8.0 / 1680.0).abs() < 1e-12);
        let dec = jonckheere_terpstra(&g, Tail::Less).unwrap();
        assert!((dec.p - 1677.0 / 1680.0).abs() < 1e-12);

        // Tied 3×4: J = 44.5, tie-corrected normal P = 0.001820204711141.
        let gt = vec![vec![1.0, 2.0, 2.0, 2.0], vec![2.0, 3.0, 4.0, 4.0], vec![4.0, 4.0, 5.0, 6.0]];
        let tied = jonckheere_terpstra(&gt, Tail::Two).unwrap();
        assert!(!tied.exact);
        assert_eq!(tied.statistic, 44.5);
        assert!((tied.p - 0.001_820_204_711_141).abs() < 1e-12);
    }

    #[test]
    fn jonckheere_terpstra_all_tied() {
        // The variance of J is zero, but its rounded value depends on the group sizes: 5.7e-14
        // with 15 and 25 values (this used to give z = 0 and P = 1).
        for (n, m) in (2..=40).flat_map(|n| (2..=40).map(move |m| (n, m))) {
            let groups = [vec![45.0; n], vec![45.0; m]];
            assert!(jonckheere_terpstra(&groups, Tail::Two).is_err(), "{n} and {m} values");
        }
    }
}
