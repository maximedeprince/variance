//! Analysis of variance: one-way (ordinary, Welch, Brown-Forsythe), repeated measures
//! one-way with Geisser-Greenhouse correction, balanced two-way repeated measures designs,
//! homogeneity-of-variance tests and the test for linear trend.

use crate::descriptive::{mean, median, variance};
use crate::dist::{chi2_sf, f_sf};
use crate::error::{StatsResult, invalid, not_enough};
use serde::{Deserialize, Serialize};

/// One row of an ANOVA table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnovaRow {
    /// Source of variation.
    pub source: String,
    /// Sum of squares.
    pub ss: f64,
    /// Degrees of freedom.
    pub df: f64,
    /// Mean square.
    pub ms: f64,
    /// F ratio (NaN when not tested).
    pub f: f64,
    /// Numerator/denominator degrees of freedom for the F test.
    pub f_df: (f64, f64),
    /// P value (NaN when not tested).
    pub p: f64,
}

impl AnovaRow {
    /// A row with its sum of squares and degrees of freedom, not yet tested.
    fn new(source: &str, ss: f64, df: f64) -> Self {
        Self {
            source: source.into(),
            ss,
            df,
            ms: if df > 0.0 { ss / df } else { f64::NAN },
            f: f64::NAN,
            f_df: (f64::NAN, f64::NAN),
            p: f64::NAN,
        }
    }

    /// The row with its F ratio and P value against the error term `error`.
    fn test_against(mut self, error: &AnovaRow) -> Self {
        self.f = self.ms / error.ms;
        self.f_df = (self.df, error.df);
        self.p = f_sf(self.f, self.df, error.df);
        self
    }
}

/// Generic F test result `(F, DFn, DFd, P)`.
pub type FTest = (f64, f64, f64, f64);

/// Result of an ordinary one-way ANOVA.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OneWayAnova {
    /// Between-groups row.
    pub between: AnovaRow,
    /// Within-groups (residual) row.
    pub within: AnovaRow,
    /// Total sum of squares.
    pub ss_total: f64,
    /// Total degrees of freedom.
    pub df_total: f64,
    /// `R² = SS_between / SS_total`.
    pub r_squared: f64,
    /// Group means.
    pub means: Vec<f64>,
    /// Group sizes.
    pub n: Vec<usize>,
    /// Group variances.
    pub variances: Vec<f64>,
    /// Brown-Forsythe test for equal variances.
    pub brown_forsythe: Option<FTest>,
    /// Bartlett's test `(χ², df, P)`.
    pub bartlett: Option<(f64, f64, f64)>,
}

/// The groups minus a common value (their first value). The subtraction is exact for values
/// close to it, and every statistic below is unchanged by such a shift; computed this way,
/// differences of group means keep their digits even when the values share many leading
/// digits (NIST SmLs09, values near 1e12 differing by 0.1: the sums of squares between groups
/// kept only 3 digits).
fn shifted(groups: &[Vec<f64>]) -> (f64, Vec<Vec<f64>>) {
    let s = groups.iter().flatten().copied().find(|v| v.is_finite()).unwrap_or(0.0);
    (s, groups.iter().map(|g| g.iter().map(|v| v - s).collect()).collect())
}

/// Ordinary one-way ANOVA. Empty groups are ignored.
///
/// # Errors
///
/// Returns `NotEnoughData` when fewer than two groups hold values, or when there are no more values
/// than groups.
pub fn one_way(groups: &[Vec<f64>]) -> StatsResult<OneWayAnova> {
    let (shift, shifted_groups) = shifted(groups);
    let groups = &shifted_groups[..];
    let used: Vec<&Vec<f64>> = groups.iter().filter(|g| !g.is_empty()).collect();
    let k = used.len();
    if k < 2 {
        return Err(not_enough("at least two groups with data are needed"));
    }
    let n_total: usize = used.iter().map(|g| g.len()).sum();
    if n_total <= k {
        return Err(not_enough("need more values than groups"));
    }
    let all: Vec<f64> = used.iter().flat_map(|g| g.iter().copied()).collect();
    let gm = mean(&all);
    let means: Vec<f64> = groups.iter().map(|g| mean(g)).collect();
    let ss_between: f64 = used.iter().map(|g| g.len() as f64 * (mean(g) - gm).powi(2)).sum();
    let ss_within: f64 = used
        .iter()
        .map(|g| {
            let m = mean(g);
            g.iter().map(|v| (v - m).powi(2)).sum::<f64>()
        })
        .sum();
    let ss_total = ss_between + ss_within;
    let within = AnovaRow::new("Within groups (residual)", ss_within, (n_total - k) as f64);
    let between = AnovaRow::new("Between groups", ss_between, (k - 1) as f64).test_against(&within);
    Ok(OneWayAnova {
        between,
        within,
        ss_total,
        df_total: (n_total - 1) as f64,
        r_squared: if ss_total > 0.0 { ss_between / ss_total } else { f64::NAN },
        means: means.iter().map(|m| m + shift).collect(),
        n: groups.iter().map(Vec::len).collect(),
        variances: groups.iter().map(|g| variance(g)).collect(),
        brown_forsythe: brown_forsythe_test(groups).ok(),
        bartlett: bartlett(groups).ok(),
    })
}

/// Brown-Forsythe test for equality of variances (Levene's test on absolute deviations
/// from the group medians).
///
/// # Errors
///
/// Returns `NotEnoughData` as [`one_way`] does, and `InvalidArgument` when no group varies.
pub fn brown_forsythe_test(groups: &[Vec<f64>]) -> StatsResult<FTest> {
    let dev: Vec<Vec<f64>> = groups
        .iter()
        .filter(|g| !g.is_empty())
        .map(|g| {
            let m = median(g);
            g.iter().map(|v| (v - m).abs()).collect()
        })
        .collect();
    // Deviations equal within each group (groups of two values, for instance) leave no
    // variability: their within-group sum of squares is then only the rounding of the
    // medians, of the order of ε·|x| (it gave F ≈ 1e27).
    let noise = (64.0 * f64::EPSILON).powi(2) * groups.iter().flatten().map(|v| v * v).sum::<f64>();
    let ssw: f64 = dev
        .iter()
        .map(|d| {
            let m = mean(d);
            d.iter().map(|v| (v - m).powi(2)).sum::<f64>()
        })
        .sum();
    if ssw <= noise {
        return Err(invalid("no variability within groups"));
    }
    let a = one_way_core(&dev)?;
    Ok(a)
}

/// One-way ANOVA F test on groups already shifted near zero (see [`one_way`]).
fn one_way_core(groups: &[Vec<f64>]) -> StatsResult<FTest> {
    let k = groups.len();
    let n: usize = groups.iter().map(Vec::len).sum();
    if k < 2 || n <= k {
        return Err(not_enough("not enough data"));
    }
    let all: Vec<f64> = groups.iter().flatten().copied().collect();
    let gm = mean(&all);
    let ssb: f64 = groups.iter().map(|g| g.len() as f64 * (mean(g) - gm).powi(2)).sum();
    let ssw: f64 = groups
        .iter()
        .map(|g| {
            let m = mean(g);
            g.iter().map(|v| (v - m).powi(2)).sum::<f64>()
        })
        .sum();
    let (d1, d2) = ((k - 1) as f64, (n - k) as f64);
    if ssw <= 0.0 {
        return Err(invalid("no variability within groups"));
    }
    let f = (ssb / d1) / (ssw / d2);
    Ok((f, d1, d2, f_sf(f, d1, d2)))
}

/// Bartlett's test for equal variances `(χ², df, P)`.
///
/// # Errors
///
/// Returns `NotEnoughData` when fewer than two groups have two values or more, and
/// `InvalidArgument` when a group has zero variance.
pub fn bartlett(groups: &[Vec<f64>]) -> StatsResult<(f64, f64, f64)> {
    let used: Vec<&Vec<f64>> = groups.iter().filter(|g| g.len() >= 2).collect();
    let k = used.len();
    if k < 2 {
        return Err(not_enough("at least two groups with n ≥ 2"));
    }
    let n: f64 = used.iter().map(|g| g.len() as f64).sum();
    let vars: Vec<f64> = used.iter().map(|g| variance(g)).collect();
    if vars.iter().any(|&v| v <= 0.0) {
        return Err(invalid("a group has zero variance"));
    }
    let sp2 = used.iter().zip(&vars).map(|(g, v)| (g.len() as f64 - 1.0) * v).sum::<f64>()
        / (n - k as f64);
    let num = (n - k as f64) * sp2.ln()
        - used.iter().zip(&vars).map(|(g, v)| (g.len() as f64 - 1.0) * v.ln()).sum::<f64>();
    let c = 1.0
        + (used.iter().map(|g| 1.0 / (g.len() as f64 - 1.0)).sum::<f64>() - 1.0 / (n - k as f64))
            / (3.0 * (k as f64 - 1.0));
    let stat = num / c;
    let df = (k - 1) as f64;
    Ok((stat, df, chi2_sf(stat, df)))
}

/// Welch's ANOVA (does not assume equal variances).
///
/// # Errors
///
/// Returns `NotEnoughData` when fewer than two groups have two values or more, and
/// `InvalidArgument` when a group has zero variance.
pub fn welch_anova(groups: &[Vec<f64>]) -> StatsResult<FTest> {
    let (_, shifted_groups) = shifted(groups);
    let groups = &shifted_groups[..];
    let used: Vec<&Vec<f64>> = groups.iter().filter(|g| g.len() >= 2).collect();
    let k = used.len() as f64;
    if used.len() < 2 {
        return Err(not_enough("at least two groups with n ≥ 2"));
    }
    let w: Vec<f64> = used.iter().map(|g| g.len() as f64 / variance(g)).collect();
    if w.iter().any(|v| !v.is_finite()) {
        return Err(invalid("a group has zero variance"));
    }
    let sw: f64 = w.iter().sum();
    let m: Vec<f64> = used.iter().map(|g| mean(g)).collect();
    let mw: f64 = w.iter().zip(&m).map(|(a, b)| a * b).sum::<f64>() / sw;
    let a: f64 = w.iter().zip(&m).map(|(wi, mi)| wi * (mi - mw).powi(2)).sum::<f64>() / (k - 1.0);
    let lam: f64 =
        used.iter().zip(&w).map(|(g, wi)| (1.0 - wi / sw).powi(2) / (g.len() as f64 - 1.0)).sum();
    let b = 1.0 + 2.0 * (k - 2.0) / (k * k - 1.0) * lam;
    let f = a / b;
    let d1 = k - 1.0;
    let d2 = (k * k - 1.0) / (3.0 * lam);
    Ok((f, d1, d2, f_sf(f, d1, d2)))
}

/// Brown-Forsythe ANOVA (F* test, does not assume equal variances).
///
/// # Errors
///
/// Returns `NotEnoughData` when fewer than two groups have two values or more, and
/// `InvalidArgument` when no group varies.
pub fn brown_forsythe_anova(groups: &[Vec<f64>]) -> StatsResult<FTest> {
    let (_, shifted_groups) = shifted(groups);
    let groups = &shifted_groups[..];
    let used: Vec<&Vec<f64>> = groups.iter().filter(|g| g.len() >= 2).collect();
    if used.len() < 2 {
        return Err(not_enough("at least two groups with n ≥ 2"));
    }
    let n: f64 = used.iter().map(|g| g.len() as f64).sum();
    let all: Vec<f64> = used.iter().flat_map(|g| g.iter().copied()).collect();
    let gm = mean(&all);
    let num: f64 = used.iter().map(|g| g.len() as f64 * (mean(g) - gm).powi(2)).sum();
    let terms: Vec<f64> = used.iter().map(|g| (1.0 - g.len() as f64 / n) * variance(g)).collect();
    let den: f64 = terms.iter().sum();
    if den <= 0.0 {
        return Err(invalid("no variability within groups"));
    }
    let f = num / den;
    let d1 = used.len() as f64 - 1.0;
    let d2 = 1.0
        / used
            .iter()
            .zip(&terms)
            .map(|(g, t)| (t / den).powi(2) / (g.len() as f64 - 1.0))
            .sum::<f64>();
    Ok((f, d1, d2, f_sf(f, d1, d2)))
}

/// Result of a one-way repeated-measures ANOVA.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RmOneWay {
    /// Treatment row.
    pub treatment: AnovaRow,
    /// Subjects (matching) row, tested against the residual.
    pub subjects: AnovaRow,
    /// Residual row.
    pub residual: AnovaRow,
    /// Total sum of squares.
    pub ss_total: f64,
    /// Geisser-Greenhouse epsilon.
    pub epsilon: f64,
    /// P value of the treatment effect with Geisser-Greenhouse corrected df.
    pub p_gg: f64,
    /// R² (treatment SS relative to treatment + residual SS).
    pub r_squared: f64,
    /// Treatment means.
    pub means: Vec<f64>,
    /// Number of subjects.
    pub n_subjects: usize,
}

/// Geisser-Greenhouse epsilon of a set of repeated measures (`rows[i][j]` = subject i,
/// treatment j).
pub fn geisser_greenhouse(rows: &[Vec<f64>]) -> f64 {
    let (_, shifted_rows) = shifted(rows);
    let rows = &shifted_rows[..];
    let n = rows.len();
    let k = rows.first().map_or(0, Vec::len);
    if n < 2 || k < 2 {
        return 1.0;
    }
    let means: Vec<f64> =
        (0..k).map(|j| mean(&rows.iter().map(|r| r[j]).collect::<Vec<_>>())).collect();
    let mut s = vec![vec![0.0; k]; k];
    for a in 0..k {
        for b in 0..k {
            s[a][b] = rows.iter().map(|r| (r[a] - means[a]) * (r[b] - means[b])).sum::<f64>()
                / (n - 1) as f64;
        }
    }
    // ε = (tr C)² / ((k − 1) · Σ c_ab²) with C the doubly centered covariance matrix: the
    // same value as k²(s̄_d − s̄)² / ((k − 1)(Σ s_ab² − 2k Σ s̄_a.² + k² s̄²)), without the
    // cancellation of the expanded denominator.
    let kf = k as f64;
    let all_mean = s.iter().flatten().sum::<f64>() / (kf * kf);
    let row_means: Vec<f64> = s.iter().map(|r| r.iter().sum::<f64>() / kf).collect();
    let c = |a: usize, b: usize| s[a][b] - row_means[a] - row_means[b] + all_mean;
    let trace: f64 = (0..k).map(|a| c(a, a)).sum();
    let sum_sq: f64 =
        (0..k).flat_map(|a| (0..k).map(move |b| (a, b))).map(|(a, b)| c(a, b).powi(2)).sum();
    let num = trace * trace;
    let den = (kf - 1.0) * sum_sq;
    // A centered matrix that vanishes up to rounding (data additive in subjects and
    // conditions) leaves ε undefined: 1 by convention, as for an exactly zero matrix.
    let noise = (64.0 * f64::EPSILON).powi(2) * s.iter().flatten().map(|v| v * v).sum::<f64>();
    if sum_sq <= noise { 1.0 } else { (num / den).clamp(1.0 / (kf - 1.0), 1.0) }
}

/// One-way repeated-measures ANOVA on complete rows.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than two complete subjects, and `InvalidArgument` when a
/// subject lacks the value of a treatment.
pub fn rm_one_way(rows: &[Vec<f64>]) -> StatsResult<RmOneWay> {
    let (shift, shifted_rows) = shifted(rows);
    let rows = &shifted_rows[..];
    let n = rows.len();
    if n < 2 {
        return Err(not_enough("at least two complete subjects are needed"));
    }
    let k = rows[0].len();
    if k < 2 || rows.iter().any(|r| r.len() != k) {
        return Err(invalid("each subject needs a value for every treatment"));
    }
    let (nf, kf) = (n as f64, k as f64);
    let all: Vec<f64> = rows.iter().flatten().copied().collect();
    let gm = mean(&all);
    let col_means: Vec<f64> =
        (0..k).map(|j| mean(&rows.iter().map(|r| r[j]).collect::<Vec<_>>())).collect();
    let row_means: Vec<f64> = rows.iter().map(|r| mean(r)).collect();
    // Sums of squares at the level of rounding noise are zero (constant data have no
    // residual variance: F is infinite or undefined, not a ratio of rounding errors).
    let noise = (64.0 * f64::EPSILON).powi(2) * all.iter().map(|v| v * v).sum::<f64>();
    let clean = |ss: f64| if ss <= noise { 0.0 } else { ss };
    let ss_total: f64 = all.iter().map(|v| (v - gm).powi(2)).sum();
    let ss_treat = clean(nf * col_means.iter().map(|m| (m - gm).powi(2)).sum::<f64>());
    let ss_subj = clean(kf * row_means.iter().map(|m| (m - gm).powi(2)).sum::<f64>());
    // Residuals computed directly (SS_total − SS_treatment − SS_subjects kept their
    // cancellation error, e.g. F ≈ 1e16 for constant data).
    let ss_res = clean(
        rows.iter()
            .zip(&row_means)
            .map(|(r, rm)| {
                r.iter().zip(&col_means).map(|(v, cm)| (v - rm - cm + gm).powi(2)).sum::<f64>()
            })
            .sum(),
    );
    let residual = AnovaRow::new("Residual", ss_res, (nf - 1.0) * (kf - 1.0));
    let treatment = AnovaRow::new("Between groups", ss_treat, kf - 1.0).test_against(&residual);
    let subjects =
        AnovaRow::new("Between subjects (rows)", ss_subj, nf - 1.0).test_against(&residual);
    let eps = geisser_greenhouse(rows);
    let p_gg = f_sf(treatment.f, eps * treatment.df, eps * residual.df);
    Ok(RmOneWay {
        r_squared: ss_treat / (ss_treat + ss_res),
        treatment,
        subjects,
        residual,
        ss_total,
        epsilon: eps,
        p_gg,
        means: col_means.iter().map(|m| m + shift).collect(),
        n_subjects: n,
    })
}

/// Result of the post test for linear trend.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct LinearTrend {
    /// Slope of group means vs group order (1, 2, 3…).
    pub slope: f64,
    /// Fraction of total variance explained by the trend.
    pub r_squared: f64,
    /// F statistic.
    pub f: f64,
    /// Degrees of freedom (1, df residual).
    pub df: (f64, f64),
    /// P value.
    pub p: f64,
}

/// Test for linear trend between group means (groups taken in order).
pub fn linear_trend(
    groups: &[Vec<f64>],
    ms_within: f64,
    df_within: f64,
    ss_total: f64,
) -> Option<LinearTrend> {
    let (_, shifted_groups) = shifted(groups);
    let groups = &shifted_groups[..];
    let used: Vec<(f64, &Vec<f64>)> = groups
        .iter()
        .enumerate()
        .filter(|(_, g)| !g.is_empty())
        .map(|(i, g)| ((i + 1) as f64, g))
        .collect();
    if used.len() < 3 {
        return None;
    }
    let ntot: f64 = used.iter().map(|(_, g)| g.len() as f64).sum();
    let xw = used.iter().map(|(x, g)| x * g.len() as f64).sum::<f64>() / ntot;
    let all: Vec<f64> = used.iter().flat_map(|(_, g)| g.iter().copied()).collect();
    let gm = mean(&all);
    let sxy: f64 = used.iter().map(|(x, g)| g.len() as f64 * (x - xw) * (mean(g) - gm)).sum();
    let sxx: f64 = used.iter().map(|(x, g)| g.len() as f64 * (x - xw).powi(2)).sum();
    let ss_trend = sxy * sxy / sxx;
    let f = ss_trend / ms_within;
    Some(LinearTrend {
        slope: sxy / sxx,
        r_squared: ss_trend / ss_total,
        f,
        df: (1.0, df_within),
        p: f_sf(f, 1.0, df_within),
    })
}

/// Balanced two-way ANOVA with repeated measures.
/// `y[a][b][s]`: level `a` of the first factor, level `b` of the second, subject `s`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TwoWayRm {
    /// ANOVA rows (factor effects, interaction, subjects, residuals).
    pub rows: Vec<AnovaRow>,
    /// Mean square and df of the error term used for comparisons within the RM factor.
    pub within_error: (f64, f64),
    /// Mean square and df of the error term of the between-subjects factor.
    pub between_error: (f64, f64),
    /// Geisser-Greenhouse epsilon of the within-subjects factor.
    pub epsilon: f64,
    /// Total SS.
    pub ss_total: f64,
}

/// Which factors are repeated in a two-way design.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RmFactors {
    /// Only factor B is within-subjects (subjects nested in levels of A).
    BOnly,
    /// Both factors are within-subjects.
    Both,
}

/// Two-way repeated-measures ANOVA on a balanced, complete design.
///
/// # Errors
///
/// Returns `NotEnoughData` when a factor has fewer than two levels or there are fewer than two
/// subjects, and `InvalidArgument` when the design is not complete and balanced or holds a
/// non-finite value.
pub fn two_way_rm(
    y: &[Vec<Vec<f64>>],
    design: RmFactors,
    names: (&str, &str),
) -> StatsResult<TwoWayRm> {
    let a = y.len();
    let b = y.first().map_or(0, Vec::len);
    let s = y.first().and_then(|r| r.first()).map_or(0, Vec::len);
    if a < 2 || b < 2 || s < 2 {
        return Err(not_enough("two-way RM ANOVA needs ≥ 2 levels per factor and ≥ 2 subjects"));
    }
    if y.iter()
        .any(|r| r.len() != b || r.iter().any(|c| c.len() != s || c.iter().any(|v| !v.is_finite())))
    {
        return Err(invalid("repeated-measures design must be complete and balanced"));
    }
    // Values minus the first one (exact for values sharing their leading digits): with a large
    // common offset, means of the raw values rounded to doubles cost about 1e-6 of F.
    let first = y[0][0][0];
    let shifted: Vec<Vec<Vec<f64>>> = y
        .iter()
        .map(|r| r.iter().map(|c| c.iter().map(|v| v - first).collect()).collect())
        .collect();
    let design_ss = RmDesign::new(&shifted, a, b, s);
    Ok(match design {
        RmFactors::BOnly => design_ss.subjects_nested_in_a(names),
        RmFactors::Both => design_ss.both_factors_repeated(names),
    })
}

/// A balanced two-way repeated-measures design `y[a][b][s]`, with the means and the sums of
/// squares that both kinds of design share.
struct RmDesign<'a> {
    y: &'a [Vec<Vec<f64>>],
    a: usize,
    b: usize,
    s: usize,
    gm: f64,
    ss_total: f64,
    /// Sums of squares at or below this level are rounding noise.
    noise: f64,
    /// Means of the levels of A, of B, and of each cell.
    ma: Vec<f64>,
    mb: Vec<f64>,
    mab: Vec<Vec<f64>>,
    ss_a: f64,
    ss_b: f64,
    ss_ab: f64,
}

impl<'a> RmDesign<'a> {
    /// Means and sums of squares of a design with `a` and `b` levels and `s` subjects.
    fn new(y: &'a [Vec<Vec<f64>>], a: usize, b: usize, s: usize) -> Self {
        let (af, bf, sf) = (a as f64, b as f64, s as f64);
        let all: Vec<f64> = y.iter().flatten().flatten().copied().collect();
        let gm = mean(&all);
        let ss_total: f64 = all.iter().map(|v| (v - gm).powi(2)).sum();
        // Sums of squares at the level of rounding noise are zero (documented, as for the
        // other ANOVAs): constant data give an infinite or undefined F, not a ratio of
        // rounding errors.
        let noise = (64.0 * f64::EPSILON).powi(2) * all.iter().map(|v| v * v).sum::<f64>();
        let clean = |ss: f64| if ss <= noise { 0.0 } else { ss };
        let ma: Vec<f64> = (0..a).map(|i| y[i].iter().flatten().sum::<f64>() / (bf * sf)).collect();
        let mb: Vec<f64> =
            (0..b).map(|j| (0..a).flat_map(|i| y[i][j].iter()).sum::<f64>() / (af * sf)).collect();
        let mab: Vec<Vec<f64>> = (0..a).map(|i| (0..b).map(|j| mean(&y[i][j])).collect()).collect();
        let ss_a = clean(bf * sf * ma.iter().map(|m| (m - gm).powi(2)).sum::<f64>());
        let ss_b = clean(af * sf * mb.iter().map(|m| (m - gm).powi(2)).sum::<f64>());
        let ss_ab = clean(
            sf * (0..a)
                .flat_map(|i| (0..b).map(move |j| (i, j)))
                .map(|(i, j)| (mab[i][j] - ma[i] - mb[j] + gm).powi(2))
                .sum::<f64>(),
        );
        RmDesign { y, a, b, s, gm, ss_total, noise, ma, mb, mab, ss_a, ss_b, ss_ab }
    }

    /// A sum of squares, or zero when it is rounding noise.
    fn clean(&self, ss: f64) -> f64 {
        if ss <= self.noise { 0.0 } else { ss }
    }

    /// Only B is repeated: the subjects are nested in the levels of A.
    fn subjects_nested_in_a(&self, names: (&str, &str)) -> TwoWayRm {
        let (y, a, b, s) = (self.y, self.a, self.b, self.s);
        let (af, bf, sf) = (a as f64, b as f64, s as f64);
        let (ma, mb, mab) = (&self.ma, &self.mb, &self.mab);
        let ms_subj: Vec<Vec<f64>> = (0..a)
            .map(|i| (0..s).map(|k| (0..b).map(|j| y[i][j][k]).sum::<f64>() / bf).collect())
            .collect();
        let ss_subj = self.clean(
            bf * (0..a)
                .flat_map(|i| (0..s).map(move |k| (i, k)))
                .map(|(i, k)| (ms_subj[i][k] - ma[i]).powi(2))
                .sum::<f64>(),
        );
        // Residuals computed directly: y − cell mean − (subject mean − group mean). The
        // difference SS_total − … kept the cancellation error of the larger terms.
        let ss_res = self.clean(
            (0..a)
                .flat_map(|i| (0..b).flat_map(move |j| (0..s).map(move |k| (i, j, k))))
                .map(|(i, j, k)| (y[i][j][k] - mab[i][j] - ms_subj[i][k] + ma[i]).powi(2))
                .sum::<f64>(),
        );
        let subj = AnovaRow::new("Subject", ss_subj, af * (sf - 1.0));
        let res = AnovaRow::new("Residual", ss_res, af * (sf - 1.0) * (bf - 1.0));
        let row_a = AnovaRow::new(names.0, self.ss_a, af - 1.0).test_against(&subj);
        let row_b = AnovaRow::new(names.1, self.ss_b, bf - 1.0).test_against(&res);
        let row_ab =
            AnovaRow::new("Interaction", self.ss_ab, (af - 1.0) * (bf - 1.0)).test_against(&res);
        let subj_t = subj.clone().test_against(&res);
        // Epsilon from pooled within-group covariance of B levels.
        let rows_b: Vec<Vec<f64>> = (0..a)
            .flat_map(|i| (0..s).map(move |k| (i, k)))
            .map(|(i, k)| (0..b).map(|j| y[i][j][k] - mab[i][j] + mb[j]).collect())
            .collect();
        let eps = geisser_greenhouse(&rows_b);
        TwoWayRm {
            within_error: (res.ms, res.df),
            between_error: (subj.ms, subj.df),
            rows: vec![row_ab, row_b, row_a, subj_t, res],
            epsilon: eps,
            ss_total: self.ss_total,
        }
    }

    /// Both factors are repeated: every subject has a value in every cell.
    fn both_factors_repeated(&self, names: (&str, &str)) -> TwoWayRm {
        let (y, a, b, s, gm) = (self.y, self.a, self.b, self.s, self.gm);
        let (af, bf, sf) = (a as f64, b as f64, s as f64);
        let (ma, mb, mab) = (&self.ma, &self.mb, &self.mab);
        let msub: Vec<f64> = (0..s)
            .map(|k| {
                (0..a)
                    .flat_map(|i| (0..b).map(move |j| (i, j)))
                    .map(|(i, j)| y[i][j][k])
                    .sum::<f64>()
                    / (af * bf)
            })
            .collect();
        let mas: Vec<Vec<f64>> = (0..a)
            .map(|i| (0..s).map(|k| (0..b).map(|j| y[i][j][k]).sum::<f64>() / bf).collect())
            .collect();
        let mbs: Vec<Vec<f64>> = (0..b)
            .map(|j| (0..s).map(|k| (0..a).map(|i| y[i][j][k]).sum::<f64>() / af).collect())
            .collect();
        let ss_s = self.clean(af * bf * msub.iter().map(|m| (m - gm).powi(2)).sum::<f64>());
        let ss_as = self.clean(
            bf * (0..a)
                .flat_map(|i| (0..s).map(move |k| (i, k)))
                .map(|(i, k)| (mas[i][k] - ma[i] - msub[k] + gm).powi(2))
                .sum::<f64>(),
        );
        let ss_bs = self.clean(
            af * (0..b)
                .flat_map(|j| (0..s).map(move |k| (j, k)))
                .map(|(j, k)| (mbs[j][k] - mb[j] - msub[k] + gm).powi(2))
                .sum::<f64>(),
        );
        // The three-way residual computed directly (one value per cell and subject).
        let ss_abs = self.clean(
            (0..a)
                .flat_map(|i| (0..b).flat_map(move |j| (0..s).map(move |k| (i, j, k))))
                .map(|(i, j, k)| {
                    (y[i][j][k] - mab[i][j] - mas[i][k] - mbs[j][k] + ma[i] + mb[j] + msub[k] - gm)
                        .powi(2)
                })
                .sum::<f64>(),
        );
        let e_a = AnovaRow::new(&format!("{} × Subject", names.0), ss_as, (af - 1.0) * (sf - 1.0));
        let e_b = AnovaRow::new(&format!("{} × Subject", names.1), ss_bs, (bf - 1.0) * (sf - 1.0));
        let e_ab = AnovaRow::new("Residual", ss_abs, (af - 1.0) * (bf - 1.0) * (sf - 1.0));
        let row_a = AnovaRow::new(names.0, self.ss_a, af - 1.0).test_against(&e_a);
        let row_b = AnovaRow::new(names.1, self.ss_b, bf - 1.0).test_against(&e_b);
        let row_ab =
            AnovaRow::new("Interaction", self.ss_ab, (af - 1.0) * (bf - 1.0)).test_against(&e_ab);
        let subj = AnovaRow::new("Subject", ss_s, sf - 1.0).test_against(&e_ab);
        let rows_b: Vec<Vec<f64>> = (0..s).map(|k| (0..b).map(|j| mbs[j][k]).collect()).collect();
        TwoWayRm {
            within_error: (e_ab.ms, e_ab.df),
            between_error: (e_a.ms, e_a.df),
            rows: vec![row_ab, row_b, row_a, subj, e_a, e_b, e_ab],
            epsilon: geisser_greenhouse(&rows_b),
            ss_total: self.ss_total,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_way_rm_with_a_large_offset_and_constant_cells() {
        // The same design with and without an offset of 1e9: the same F to 1e-12 (the means of
        // the raw values cost 1e-6). Values constant in every cell: zero sums of squares.
        let base: Vec<Vec<Vec<f64>>> = vec![
            vec![vec![3.0, 5.0, 4.0], vec![6.0, 9.0, 7.0], vec![2.0, 8.0, 5.0]],
            vec![vec![4.0, 4.0, 6.0], vec![8.0, 7.0, 9.0], vec![5.0, 6.0, 3.0]],
        ];
        let off: Vec<Vec<Vec<f64>>> = base
            .iter()
            .map(|r| r.iter().map(|c| c.iter().map(|v| v + 1e9).collect()).collect())
            .collect();
        for design in [RmFactors::BOnly, RmFactors::Both] {
            let (r0, r1) = (
                two_way_rm(&base, design, ("A", "B")).unwrap(),
                two_way_rm(&off, design, ("A", "B")).unwrap(),
            );
            for (x, z) in r0.rows.iter().zip(&r1.rows) {
                assert!(
                    (x.ss - z.ss).abs() <= 1e-12 * x.ss.abs().max(1.0),
                    "{} {} {}",
                    x.source,
                    x.ss,
                    z.ss
                );
                if x.f.is_finite() {
                    assert!(
                        (x.f - z.f).abs() <= 1e-12 * x.f.abs(),
                        "{} F {} {}",
                        x.source,
                        x.f,
                        z.f
                    );
                }
            }
        }
        let constant = vec![vec![vec![5.0; 3]; 2]; 2];
        let r = two_way_rm(&constant, RmFactors::Both, ("A", "B")).unwrap();
        assert!(r.rows.iter().all(|x| x.ss == 0.0), "{:?}", r.rows);
    }

    #[test]
    fn values_sharing_twelve_leading_digits() {
        // NIST StRD SmLs07: nine groups of 21 values 1e12 + c ± 0.1. F computed exactly
        // (rational arithmetic) from these doubles: 21.00081188781877 (the certified 21 is
        // that of the exact decimals). Without the shift, F kept only 4 digits.
        let v = |tenths: u32| format!("1000000000000.{tenths}").parse::<f64>().unwrap();
        let groups: Vec<Vec<f64>> = [4, 3, 5, 3, 5, 3, 5, 3, 5]
            .iter()
            .map(|&c| {
                let mut g = vec![v(c)];
                for _ in 0..10 {
                    g.push(v(c - 1));
                    g.push(v(c + 1));
                }
                g
            })
            .collect();
        let r = one_way(&groups).unwrap();
        let exact = 21.000_811_887_818_77;
        assert!((r.between.f - exact).abs() < 1e-9 * exact, "F = {}", r.between.f);
        let ss_between = 1.680_156_269_401_469_6;
        assert!((r.between.ss - ss_between).abs() < 1e-9 * ss_between);
        // Bartlett's statistic, exact from the doubles: 3.251007002910183e-5 (a difference of
        // logarithms near 830: absolute precision of a few ε · 830).
        let (chi2, _, _) = r.bartlett.unwrap();
        assert!((chi2 - 3.251_007_002_910_183e-5).abs() < 1e-12, "chi2 = {chi2}");
    }

    #[test]
    fn one_way_textbook() {
        let g = vec![
            vec![6.0, 8.0, 4.0, 5.0, 3.0, 4.0],
            vec![8.0, 12.0, 9.0, 11.0, 6.0, 8.0],
            vec![13.0, 9.0, 11.0, 8.0, 7.0, 12.0],
        ];
        let r = one_way(&g).unwrap();
        assert!((r.between.ss - 84.0).abs() < 1e-9);
        assert!((r.within.ss - 68.0).abs() < 1e-9);
        assert!((r.between.f - 9.264_705_882_352_94).abs() < 1e-9);
        assert!((r.between.p - 0.002_398).abs() < 1e-5);
    }

    #[test]
    fn rm_one_way_basic() {
        let rows = vec![
            vec![45.0, 50.0, 55.0],
            vec![42.0, 42.0, 45.0],
            vec![36.0, 41.0, 43.0],
            vec![39.0, 35.0, 40.0],
            vec![51.0, 55.0, 59.0],
            vec![44.0, 49.0, 56.0],
        ];
        let r = rm_one_way(&rows).unwrap();
        assert!((r.treatment.ss - 143.444_444_444).abs() < 1e-6);
        assert!((r.treatment.f - 12.534).abs() < 1e-3);
        assert!(r.epsilon <= 1.0 && r.epsilon >= 0.5);
    }

    #[test]
    fn welch_and_bf_run() {
        let g = vec![vec![1.0, 2.0, 3.0, 4.0], vec![2.0, 4.0, 6.0, 8.0, 10.0], vec![5.0, 6.0, 7.0]];
        assert!(welch_anova(&g).unwrap().3 > 0.0);
        assert!(brown_forsythe_anova(&g).unwrap().3 > 0.0);
        assert!(bartlett(&g).unwrap().2 > 0.0);
    }

    #[test]
    fn rm_without_residual_variance() {
        // Each subject is shifted by a constant: the residual sum of squares is exactly zero
        // (it used to be a rounding error giving F ≈ 1e16).
        let rows = vec![vec![47.1, 49.1, 52.1], vec![40.3, 42.3, 45.3], vec![55.7, 57.7, 60.7]];
        let r = rm_one_way(&rows).unwrap();
        assert_eq!(r.residual.ss, 0.0);
        assert!(r.treatment.f.is_infinite() && r.treatment.p == 0.0);
    }

    #[test]
    fn brown_forsythe_with_pairs() {
        // Groups of two values: both absolute deviations from the median are equal, the test
        // has no variability to work with (it used to return F ≈ 1e27 from rounding).
        // (Logarithms of a campaign case: the within sum of squares came out as 4.9e-32.)
        let g = vec![
            vec![1.574_215_221_037_544_4, 1.593_247_159_804_238],
            vec![1.615_698_624_492_274_4, 1.622_751_166_974_975_5],
        ];
        assert!(brown_forsythe_test(&g).is_err());
    }

    #[test]
    fn epsilon_of_additive_data() {
        // Subjects shifted by constants: the centered covariance matrix is zero, up to the
        // rounding of the row means (it gave ε = 1/(k − 1) instead of the convention 1).
        let rows = vec![
            vec![47.0, 47.0, 47.0, 47.0],
            vec![40.0, 40.0, 40.0, 40.0],
            vec![55.0, 55.0, 55.0, 55.0],
            vec![51.0, 51.0, 51.0, 51.0],
        ];
        assert_eq!(geisser_greenhouse(&rows), 1.0);
        let shifted: Vec<Vec<f64>> = rows
            .iter()
            .map(|r| r.iter().enumerate().map(|(j, v)| v + 0.1 * j as f64).collect())
            .collect();
        assert_eq!(geisser_greenhouse(&shifted), 1.0);
    }

    #[test]
    fn epsilon_of_a_rank_one_centered_covariance() {
        // Doubly centered covariance matrix of rank one: ε = 1/(k − 1) = 1/3 exactly (rational
        // arithmetic). The expanded formula gave 0.3333333330226651, 9e-10 off.
        let base = [
            67.0, 59.0, 66.0, 61.0, 67.0, 52.0, 70.0, 57.0, 71.0, 60.0, 68.0, 71.0, 60.0, 71.0,
            58.0,
        ];
        let rows: Vec<Vec<f64>> = base
            .iter()
            .enumerate()
            .map(|(i, &b)| vec![b, b, b, b + if i == 10 { 12.0 } else { 11.0 }])
            .collect();
        let e = geisser_greenhouse(&rows);
        assert!((e - 1.0 / 3.0).abs() < 1e-11, "{e}");
    }
}
