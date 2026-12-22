//! Agreement between raters and between measurement methods: Cohen's kappa (unweighted and
//! weighted), Fleiss' kappa, intraclass correlation coefficients, Lin's concordance correlation
//! coefficient and Passing-Bablok regression.

use crate::Interval;
use crate::descriptive::median;
use crate::dist::{Continuous, FisherF};
use crate::error::{StatsResult, invalid, not_enough};
use crate::special::{norm_quantile, norm_sf};

/// Weights of Cohen's kappa. The weighted kappas give partial credit to near disagreements
/// between ordered categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KappaWeights {
    /// Only exact agreement counts (Cohen, 1960).
    None,
    /// Linear weights 1 − |i − j| / (k − 1) (Cicchetti and Allison, 1971).
    Linear,
    /// Quadratic weights 1 − (i − j)² / (k − 1)² (Fleiss and Cohen, 1973).
    Quadratic,
}

impl KappaWeights {
    /// Unscaled disagreement; integer scores keep the kappa numerator exact for
    /// ordinary integer contingency counts.
    fn loss(self, i: usize, j: usize) -> f64 {
        let distance = i.abs_diff(j) as f64;
        match self {
            Self::None => f64::from(i != j),
            Self::Linear => distance,
            Self::Quadratic => distance * distance,
        }
    }

    /// Whether the observed agreement is determined entirely by the two margins.
    /// On that support the weights are a sum of row and column effects.
    fn fixed_by_margins(self, rows: &[f64], cols: &[f64]) -> bool {
        let extent = |m: &[f64]| {
            let mut used = m.iter().enumerate().filter(|(_, p)| **p > 0.0).map(|(i, _)| i);
            let first = used.next().expect("nonempty table");
            (first, used.next_back().unwrap_or(first))
        };
        let (r1, r2) = extent(rows);
        let (c1, c2) = extent(cols);
        r1 == r2
            || c1 == c2
            || match self {
                Self::None => rows.iter().zip(cols).all(|(&r, &c)| r == 0.0 || c == 0.0),
                // |i - j| is linear on either side of the diagonal.
                Self::Linear => r2 <= c1 || c2 <= r1,
                Self::Quadratic => false,
            }
    }

    /// Agreement weight of cell (`i`, `j`) of a `k` × `k` table: 1 on the diagonal.
    pub fn weight(self, i: usize, j: usize, k: usize) -> f64 {
        if i == j {
            return 1.0;
        }
        let d = i.abs_diff(j) as f64 / (k - 1) as f64;
        match self {
            KappaWeights::None => 0.0,
            KappaWeights::Linear => 1.0 - d,
            KappaWeights::Quadratic => 1.0 - d * d,
        }
    }
}

/// Cohen's kappa of a square table of two raters.
#[derive(Debug, Clone, PartialEq)]
pub struct CohenKappa {
    /// Number of subjects (sum of the table).
    pub n: f64,
    /// Observed (weighted) proportion of agreement.
    pub observed: f64,
    /// (Weighted) proportion of agreement expected by chance from the margins.
    pub expected: f64,
    /// Kappa.
    pub kappa: f64,
    /// Standard error of kappa (Fleiss, Cohen and Everitt, 1969), used for the interval.
    pub se: f64,
    /// Confidence interval kappa ± z·SE.
    pub ci: Interval,
    /// Standard error of kappa when the true kappa is 0, used for the test.
    pub se0: f64,
    /// z = kappa / SE0 (NaN when SE0 is 0).
    pub z: f64,
    /// Two-tailed P value of z.
    pub p: f64,
    /// Largest kappa the margins allow (Cohen, 1960), unweighted kappa only.
    pub max_kappa: Option<f64>,
}

/// Cohen's kappa of a `k` × `k` table: rows = categories given by the first rater, columns =
/// the same categories, in the same order, given by the second rater. The standard errors
/// are the large-sample formulas of Fleiss, Cohen and Everitt (1969); `conf` is the level of
/// the interval (0.95 for 95%).
///
/// # Errors
///
/// `InvalidArgument` when the table is not square, holds a negative or non-finite count or
/// is empty; `NotEnoughData` with fewer than two categories, or when the margins make the
/// agreement expected by chance equal to 1 (kappa is then not defined).
pub fn cohen_kappa(
    table: &[Vec<f64>],
    weights: KappaWeights,
    conf: f64,
) -> StatsResult<CohenKappa> {
    let k = table.len();
    if k < 2 {
        return Err(not_enough("kappa needs at least two categories"));
    }
    if table.iter().any(|row| row.len() != k) {
        return Err(invalid(
            "kappa needs a square table (the same categories in rows and columns)",
        ));
    }
    if table.iter().flatten().any(|v| !v.is_finite() || *v < 0.0) {
        return Err(invalid("the table must contain counts (non-negative numbers)"));
    }
    let n: f64 = table.iter().flatten().sum();
    if !n.is_finite() {
        return Err(invalid("the total count is too large"));
    }
    if n <= 0.0 {
        return Err(invalid("table is empty"));
    }
    let w = |i: usize, j: usize| weights.weight(i, j, k);
    let p = |i: usize, j: usize| table[i][j] / n;
    let row_counts: Vec<f64> = table.iter().map(|row| row.iter().sum()).collect();
    let col_counts: Vec<f64> = (0..k).map(|j| table.iter().map(|row| row[j]).sum()).collect();
    let rows: Vec<f64> = row_counts.iter().map(|v| v / n).collect();
    let cols: Vec<f64> = col_counts.iter().map(|v| v / n).collect();
    let mut observed = 0.0;
    let mut expected = 0.0;
    let mut observed_loss = 0.0;
    let mut expected_loss = 0.0;
    for i in 0..k {
        for j in 0..k {
            observed += w(i, j) * p(i, j);
            expected += w(i, j) * rows[i] * cols[j];
            let loss = weights.loss(i, j);
            observed_loss += loss * table[i][j];
            expected_loss += loss * row_counts[i] * col_counts[j];
        }
    }
    if 1.0 - expected <= 1e-12 {
        return Err(not_enough(
            "the agreement expected by chance is 1 (a single category is used): kappa is not defined",
        ));
    }
    let fixed = weights.fixed_by_margins(&rows, &cols);
    let excess_loss = expected_loss - n * observed_loss;
    let kappa = if fixed {
        0.0
    } else if excess_loss.is_finite() && expected_loss > 0.0 {
        excess_loss / expected_loss
    } else {
        (observed - expected) / (1.0 - expected)
    };
    // Mean weights of row category i (over the column margins) and of column category j
    // (over the row margins).
    let wr: Vec<f64> = (0..k).map(|i| (0..k).map(|j| cols[j] * w(i, j)).sum()).collect();
    let wc: Vec<f64> = (0..k).map(|j| (0..k).map(|i| rows[i] * w(i, j)).sum()).collect();
    let mut s1 = 0.0;
    let mut s0 = 0.0;
    // Sum centered squared influences directly. Subtracting two second moments
    // loses all precision when the sampling variance approaches zero.
    let center = kappa - expected * (1.0 - kappa);
    for i in 0..k {
        for j in 0..k {
            s1 += p(i, j) * (w(i, j) - (wr[i] + wc[j]) * (1.0 - kappa) - center).powi(2);
            s0 += rows[i] * cols[j] * (w(i, j) - wr[i] - wc[j] + expected).powi(2);
        }
    }
    let denom = n * (1.0 - expected).powi(2);
    let se = if fixed { 0.0 } else { (s1 / denom).sqrt() };
    let se0 = if fixed { 0.0 } else { (s0 / denom).sqrt() };
    let zc = norm_quantile(0.5 + conf / 2.0);
    let z = if se0 > 0.0 { kappa / se0 } else { f64::NAN };
    let max_kappa = (weights == KappaWeights::None).then(|| {
        let most: f64 = (0..k).map(|i| rows[i].min(cols[i])).sum();
        if fixed { 0.0 } else { (most - expected) / (1.0 - expected) }
    });
    Ok(CohenKappa {
        n,
        observed,
        expected,
        kappa,
        se,
        ci: Interval::symmetric(kappa, zc * se),
        se0,
        z,
        p: if z.is_finite() { 2.0 * norm_sf(z.abs()) } else { f64::NAN },
        max_kappa,
    })
}

/// Agreement on one category in Fleiss' kappa: this category against all the others.
#[derive(Debug, Clone, PartialEq)]
pub struct FleissCategory {
    /// Proportion of all the ratings that fall in the category.
    pub proportion: f64,
    /// Kappa of the category (NaN for a category never used).
    pub kappa: f64,
    /// Standard error of the kappa of the category when its true value is 0.
    pub se0: f64,
    /// z = kappa / SE0.
    pub z: f64,
    /// Two-tailed P value of z.
    pub p: f64,
}

/// Fleiss' kappa of several raters.
#[derive(Debug, Clone, PartialEq)]
pub struct FleissKappa {
    /// Number of subjects.
    pub subjects: usize,
    /// Number of ratings of each subject.
    pub raters: f64,
    /// Observed agreement: proportion of pairs of ratings of the same subject that agree,
    /// averaged over the subjects.
    pub observed: f64,
    /// Agreement expected by chance from the overall proportions of the categories.
    pub expected: f64,
    /// Kappa.
    pub kappa: f64,
    /// Standard error of kappa when the true kappa is 0 (Fleiss, Nee and Landis, 1979).
    pub se0: f64,
    /// Interval kappa ± z·SE0.
    pub ci: Interval,
    /// z = kappa / SE0.
    pub z: f64,
    /// Two-tailed P value of z.
    pub p: f64,
    /// Agreement on each category, in the order of the columns of the table.
    pub categories: Vec<FleissCategory>,
}

/// Fleiss' kappa (Fleiss, 1971) of a table of `counts[i][j]` = number of raters who put
/// subject `i` in category `j`; every subject must be rated the same number of times, but not
/// necessarily by the same raters. The standard errors are those of Fleiss, Nee and Landis
/// (1979), valid when the true kappa is 0; the interval κ ± z·SE0 uses the same standard
/// error, as `DescTools::KappaM` does. `conf` is the level of the interval (0.95 for 95%).
///
/// # Errors
///
/// `InvalidArgument` when the rows are of unequal length, hold a negative or non-finite count,
/// or when the subjects are not all rated the same number of times; `NotEnoughData` without
/// subjects, with fewer than two ratings per subject, or when every rating falls in the same
/// category (kappa is then not defined).
pub fn fleiss_kappa(counts: &[Vec<f64>], conf: f64) -> StatsResult<FleissKappa> {
    let Some(first) = counts.first() else {
        return Err(not_enough("kappa needs at least one subject"));
    };
    let k = first.len();
    if counts.iter().any(|row| row.len() != k) {
        return Err(invalid("every subject needs a count for each category"));
    }
    if counts.iter().flatten().any(|v| !v.is_finite() || *v < 0.0) {
        return Err(invalid("the table must contain counts (non-negative numbers)"));
    }
    let m: f64 = first.iter().sum();
    if counts.iter().any(|row| (row.iter().sum::<f64>() - m).abs() > 1e-9 * m.max(1.0)) {
        return Err(invalid("every subject must be rated the same number of times"));
    }
    if m < 2.0 {
        return Err(not_enough("kappa needs at least two ratings of each subject"));
    }
    let n = counts.len() as f64;
    let pj: Vec<f64> =
        (0..k).map(|j| counts.iter().map(|row| row[j]).sum::<f64>() / (n * m)).collect();
    let observed = counts
        .iter()
        .map(|row| (row.iter().map(|x| x * x).sum::<f64>() - m) / (m * (m - 1.0)))
        .sum::<f64>()
        / n;
    let expected: f64 = pj.iter().map(|p| p * p).sum();
    if 1.0 - expected <= 1e-12 {
        return Err(not_enough("every rating falls in the same category: kappa is not defined"));
    }
    let kappa = (observed - expected) / (1.0 - expected);
    let pq: f64 = pj.iter().map(|p| p * (1.0 - p)).sum();
    let pqqp: f64 = pj.iter().map(|p| p * (1.0 - p) * (1.0 - 2.0 * p)).sum();
    let pairs = n * m * (m - 1.0);
    let se0 = (2.0 * (pq * pq - pqqp) / (pq * pq * pairs)).max(0.0).sqrt();
    let z = if se0 > 0.0 { kappa / se0 } else { f64::NAN };
    let two_tailed = |z: f64| if z.is_finite() { 2.0 * norm_sf(z.abs()) } else { f64::NAN };
    let se0_category = (2.0 / pairs).sqrt();
    let categories = (0..k)
        .map(|j| {
            let p = pj[j];
            let kappa = if p > 0.0 {
                let disagree: f64 = counts.iter().map(|row| row[j] * (m - row[j])).sum();
                1.0 - disagree / (pairs * p * (1.0 - p))
            } else {
                f64::NAN
            };
            let z = kappa / se0_category;
            FleissCategory { proportion: p, kappa, se0: se0_category, z, p: two_tailed(z) }
        })
        .collect();
    let zc = norm_quantile(0.5 + conf / 2.0);
    Ok(FleissKappa {
        subjects: counts.len(),
        raters: m,
        observed,
        expected,
        kappa,
        se0,
        ci: Interval::symmetric(kappa, zc * se0),
        z,
        p: two_tailed(z),
        categories,
    })
}

/// Model of an intraclass correlation (McGraw and Wong, 1996).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IccModel {
    /// One-way random effects: each subject is rated by its own raters.
    OneWay,
    /// Two-way effects: every subject is rated by the same raters, whether they are a random
    /// sample of raters or the only raters of interest (the formulas are the same).
    TwoWay,
}

/// Type of an intraclass correlation of the two-way model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IccType {
    /// Absolute agreement: systematic differences between raters count as disagreement.
    Agreement,
    /// Consistency: systematic differences between raters are left aside.
    Consistency,
}

/// Unit of an intraclass correlation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IccUnit {
    /// Reliability of the rating of a single rater.
    Single,
    /// Reliability of the mean of the k raters.
    Average,
}

/// Mean squares of the analysis of variance of a table of n subjects × k raters.
#[derive(Debug, Clone, PartialEq)]
pub struct IccAnova {
    /// Number of subjects n.
    pub subjects: usize,
    /// Number of raters k.
    pub raters: usize,
    /// Mean square between subjects (n − 1 degrees of freedom).
    pub ms_subjects: f64,
    /// Mean square within subjects, one-way model (n (k − 1) degrees of freedom).
    pub ms_within: f64,
    /// Mean square between raters (k − 1 degrees of freedom).
    pub ms_raters: f64,
    /// Residual mean square, two-way model ((n − 1)(k − 1) degrees of freedom).
    pub ms_error: f64,
}

/// An intraclass correlation coefficient, its confidence interval and the F test of
/// ICC = r0 (one-tailed, ICC > r0).
#[derive(Debug, Clone, PartialEq)]
pub struct Icc {
    /// Coefficient.
    pub value: f64,
    /// Confidence interval.
    pub ci: Interval,
    /// F statistic of the test of ICC = r0.
    pub f: f64,
    /// Numerator degrees of freedom.
    pub df1: f64,
    /// Denominator degrees of freedom (approximate, of Satterthwaite type, for the absolute
    /// agreement when r0 > 0).
    pub df2: f64,
    /// P value of the test (upper tail of F).
    pub p: f64,
}

/// Analysis of variance of `rows[i][j]` = rating of subject `i` by rater `j`, for the
/// intraclass correlations.
///
/// A sum of squares at the level of the rounding noise of the computation, (64ε)² · Σ x², is
/// taken as exactly 0: raters who always agree then give an ICC of exactly 1.
///
/// # Errors
///
/// `InvalidArgument` when the rows are of unequal length, hold a non-finite value or all the
/// same value; `NotEnoughData` with fewer than two subjects or two raters.
pub fn icc_anova(rows: &[Vec<f64>]) -> StatsResult<IccAnova> {
    let n = rows.len();
    let k = rows.first().map_or(0, Vec::len);
    if n < 2 || k < 2 {
        return Err(not_enough("the intraclass correlation needs two subjects and two raters"));
    }
    if rows.iter().any(|r| r.len() != k) {
        return Err(invalid("every subject needs a rating by each rater"));
    }
    if rows.iter().flatten().any(|v| !v.is_finite()) {
        return Err(invalid("the ratings must be finite numbers"));
    }
    let noise = (64.0 * f64::EPSILON).powi(2) * rows.iter().flatten().map(|v| v * v).sum::<f64>();
    // The ratings minus the first one: the subtraction is exact for values close to it and
    // leaves the sums of squares unchanged, which then keep their digits even for values
    // sharing many leading digits.
    let shift = rows[0][0];
    let rows: Vec<Vec<f64>> = rows.iter().map(|r| r.iter().map(|v| v - shift).collect()).collect();
    let (nf, kf) = (n as f64, k as f64);
    let grand = rows.iter().flatten().sum::<f64>() / (nf * kf);
    let row_means: Vec<f64> = rows.iter().map(|r| r.iter().sum::<f64>() / kf).collect();
    let col_means: Vec<f64> = (0..k).map(|j| rows.iter().map(|r| r[j]).sum::<f64>() / nf).collect();
    let ss_subjects = kf * row_means.iter().map(|m| (m - grand).powi(2)).sum::<f64>();
    let ss_raters = nf * col_means.iter().map(|m| (m - grand).powi(2)).sum::<f64>();
    let mut ss_within = 0.0;
    let mut ss_error = 0.0;
    for (r, rm) in rows.iter().zip(&row_means) {
        for (x, cm) in r.iter().zip(&col_means) {
            ss_within += (x - rm).powi(2);
            ss_error += (x - rm - cm + grand).powi(2);
        }
    }
    if ss_subjects + ss_within <= noise {
        return Err(invalid("every rating is the same: the intraclass correlation is not defined"));
    }
    let clean = |ss: f64| if ss <= noise { 0.0 } else { ss };
    let (ss_within, ss_raters, ss_error) = (clean(ss_within), clean(ss_raters), clean(ss_error));
    Ok(IccAnova {
        subjects: n,
        raters: k,
        ms_subjects: ss_subjects / (nf - 1.0),
        ms_within: ss_within / (nf * (kf - 1.0)),
        ms_raters: ss_raters / (kf - 1.0),
        ms_error: ss_error / ((nf - 1.0) * (kf - 1.0)),
    })
}

impl IccAnova {
    /// The intraclass correlation of a model, type and unit (McGraw and Wong, 1996), its
    /// interval at level `conf` and its F test of ICC = `r0` (0 ≤ r0 < 1). The type is
    /// ignored by the one-way model, whose coefficient measures absolute agreement. The
    /// interval of the mean of k raters is the Spearman-Brown transform of the interval of a
    /// single rater (Shrout and Fleiss, 1979).
    pub fn icc(&self, model: IccModel, kind: IccType, unit: IccUnit, r0: f64, conf: f64) -> Icc {
        let (n, k) = (self.subjects as f64, self.raters as f64);
        let (msr, msw, msc, mse) =
            (self.ms_subjects, self.ms_within, self.ms_raters, self.ms_error);
        let upper = 0.5 + conf / 2.0;
        let fq = |d1: f64, d2: f64| FisherF::new(d1, d2).quantile(upper);
        let sf = |f: f64, d1: f64, d2: f64| FisherF::new(d1, d2).sf(f);
        let average = unit == IccUnit::Average;
        // One-way model and consistency: an exact F distribution.
        let exact = |ms_resid: f64, df2: f64, value: f64| {
            let ratio = msr / ms_resid;
            let f = if average {
                ratio * (1.0 - r0)
            } else {
                ratio * (1.0 - r0) / (1.0 + (k - 1.0) * r0)
            };
            let fl = ratio / fq(n - 1.0, df2);
            let fu = ratio * fq(df2, n - 1.0);
            // Without residual variation, F and its bounds are infinite: the limit is 1.
            let bound = |f: f64| {
                if f.is_infinite() {
                    1.0
                } else if average {
                    1.0 - 1.0 / f
                } else {
                    (f - 1.0) / (f + k - 1.0)
                }
            };
            let ci = Interval::new(bound(fl), bound(fu));
            Icc { value, ci, f, df1: n - 1.0, df2, p: sf(f, n - 1.0, df2) }
        };
        match (model, kind) {
            (IccModel::OneWay, _) => {
                let value =
                    if average { (msr - msw) / msr } else { (msr - msw) / (msr + (k - 1.0) * msw) };
                exact(msw, n * (k - 1.0), value)
            }
            (IccModel::TwoWay, IccType::Consistency) => {
                let value =
                    if average { (msr - mse) / msr } else { (msr - mse) / (msr + (k - 1.0) * mse) };
                exact(mse, (n - 1.0) * (k - 1.0), value)
            }
            (IccModel::TwoWay, IccType::Agreement) => {
                // Satterthwaite degrees of freedom of a·MSC + b·MSE, and their limits when a
                // term vanishes.
                let dof = |a: f64, b: f64| {
                    let (x, y) = (a * msc, b * mse);
                    if x == 0.0 {
                        (n - 1.0) * (k - 1.0)
                    } else if y == 0.0 {
                        k - 1.0
                    } else {
                        (x + y).powi(2) / (x * x / (k - 1.0) + y * y / ((n - 1.0) * (k - 1.0)))
                    }
                };
                let single = (msr - mse) / (msr + (k - 1.0) * mse + k * (msc - mse) / n);
                // Test of ICC = r0, in terms of the single-rater coefficient.
                let r1 = if average { r0 / (k - r0 * (k - 1.0)) } else { r0 };
                let a = k * r1 / (n * (1.0 - r1));
                let b = 1.0 + k * r1 * (n - 1.0) / (n * (1.0 - r1));
                let f = msr / (a * msc + b * mse);
                let df2 = dof(a, b);
                // Interval of the single-rater coefficient (McGraw and Wong, 1996); raters who
                // always agree leave it at 1.
                let (lower, upper) = if msc == 0.0 && mse == 0.0 {
                    (1.0, 1.0)
                } else {
                    let a = k * single / (n * (1.0 - single));
                    let b = 1.0 + k * single * (n - 1.0) / (n * (1.0 - single));
                    let v = dof(a, b);
                    let fl = fq(n - 1.0, v);
                    let fu = fq(v, n - 1.0);
                    let c = k * msc + (k * n - k - n) * mse;
                    (
                        n * (msr - fl * mse) / (fl * c + n * msr),
                        n * (fu * msr - mse) / (c + n * fu * msr),
                    )
                };
                let (value, ci) = if average {
                    let sb = |x: f64| k * x / (1.0 + (k - 1.0) * x);
                    ((msr - mse) / (msr + (msc - mse) / n), Interval::new(sb(lower), sb(upper)))
                } else {
                    (single, Interval::new(lower, upper))
                };
                Icc { value, ci, f, df1: n - 1.0, df2, p: sf(f, n - 1.0, df2) }
            }
        }
    }
}

/// Lin's concordance correlation coefficient between two measurement methods `A` and `B`
/// (Lin, 1989; erratum Lin, 2000).
#[derive(Debug, Clone, PartialEq)]
pub struct Concordance {
    /// Number of paired measurements.
    pub n: usize,
    /// Concordance correlation ρc = r · Cb.
    pub rho_c: f64,
    /// Asymptotic standard error of ρc (Lin, 1989; corrected in Lin, 2000).
    pub se: f64,
    /// Confidence interval of ρc via the Fisher z-transformation.
    pub ci: Interval,
    /// Pearson correlation coefficient r (precision).
    pub r: f64,
    /// Bias correction factor Cb = 2 / (v + 1/v + u²) (accuracy).
    pub cb: f64,
    /// Scale shift v = SD(B) / SD(A).
    pub scale_shift: f64,
    /// Location shift u = (mean(B) − mean(A)) / √(sA · sB), using 1/n variances.
    pub location_shift: f64,
}

/// Lin's concordance correlation coefficient between paired measurements `a` (method A) and
/// `b` (method B), with a confidence interval at level `conf` computed through the Fisher
/// z-transformation (Lin, 1989; erratum Lin, 2000).
///
/// Both series are shifted by `a[0]` before computing moments: this leaves the mean
/// difference, variances and covariance unchanged while preserving precision on values that
/// share many leading digits.
///
/// # Errors
///
/// `InvalidArgument` when the slices differ in length, contain non-finite values, or either
/// method has zero variance; `NotEnoughData` with fewer than three pairs.
pub fn lin_ccc(a: &[f64], b: &[f64], conf: f64) -> StatsResult<Concordance> {
    if a.len() != b.len() {
        return Err(invalid("both methods must have the same number of measurements"));
    }
    let n = a.len();
    if n < 3 {
        return Err(not_enough("Lin's concordance correlation needs at least three pairs"));
    }
    if a.iter().chain(b).any(|v| !v.is_finite()) {
        return Err(invalid("the measurements must be finite numbers"));
    }
    if a.iter().all(|&x| x == a[0]) || b.iter().all(|&y| y == b[0]) {
        return Err(invalid("both methods must vary (zero variance in one method)"));
    }
    let shift = a[0];
    let nf = n as f64;
    let ma: f64 = a.iter().map(|&x| x - shift).sum::<f64>() / nf;
    let mb: f64 = b.iter().map(|&y| y - shift).sum::<f64>() / nf;
    let mut sa2 = 0.0;
    let mut sb2 = 0.0;
    let mut sab = 0.0;
    for (&x, &y) in a.iter().zip(b) {
        let da = (x - shift) - ma;
        let db = (y - shift) - mb;
        sa2 += da * da;
        sb2 += db * db;
        sab += da * db;
    }
    sa2 /= nf;
    sb2 /= nf;
    sab /= nf;
    if sa2 <= 0.0 || sb2 <= 0.0 {
        return Err(invalid("both methods must vary (zero variance in one method)"));
    }
    let sa = sa2.sqrt();
    let sb = sb2.sqrt();
    let r = (sab / (sa * sb)).clamp(-1.0, 1.0);
    let scale_shift = sb / sa;
    let location_shift = (mb - ma) / (sa * sb).sqrt();
    let u2 = location_shift * location_shift;
    let cb = 2.0 / (scale_shift + 1.0 / scale_shift + u2);
    let rho_c = (2.0 * sab / (sa2 + sb2 + (mb - ma).powi(2))).clamp(-1.0, 1.0);
    // Asymptotic variance of ρc (Lin 1989, erratum Lin 2000), written with Cb = ρc / r so
    // it stays well-defined even when r = 0.
    let p2 = rho_c * rho_c;
    let var_p = ((1.0 - r * r) * cb * cb * (1.0 - p2) + 2.0 * cb * p2 * (1.0 - rho_c) * u2
        - 0.5 * cb * cb * p2 * u2 * u2)
        / (nf - 2.0);
    let se = var_p.max(0.0).sqrt();
    let ci = if 1.0 - p2 <= 0.0 {
        Interval::new(rho_c.signum(), rho_c.signum())
    } else {
        let z_est = rho_c.atanh();
        let se_z = se / (1.0 - p2);
        let zc = norm_quantile(0.5 + conf / 2.0);
        Interval::new((z_est - zc * se_z).tanh(), (z_est + zc * se_z).tanh())
    };
    Ok(Concordance { n, rho_c, se, ci, r, cb, scale_shift, location_shift })
}

// ------------------------------------------------------------------ Passing-Bablok regression

/// Relative size under which a gap between two numbers is only rounding. Decimals are not exact
/// in binary: `36.9 - 36.6` and `37.1 - 36.8` differ by their last digits.
const ROUNDING: f64 = 1e-12;

/// `a - b`, or 0 when the two values are equal up to rounding.
fn gap(a: f64, b: f64) -> f64 {
    let d = a - b;
    if d.abs() < ROUNDING * f64::midpoint(a.abs(), b.abs()) { 0.0 } else { d }
}

/// Power of ten that turns all the values into whole numbers, which are exact in binary, or 1 when
/// some have too many digits.
fn whole_number_unit(x: &[f64], y: &[f64]) -> f64 {
    let whole = |v: f64| {
        v.abs() <= 1.0 / f64::EPSILON && (v - v.round()).abs() <= 4.0 * f64::EPSILON * v.abs()
    };
    let suits = |unit: &f64| x.iter().chain(y).all(|v| whole(v * unit));
    (0..=15).map(|k| 10f64.powi(k)).find(suits).unwrap_or(1.0)
}

/// Result of a Passing-Bablok (1983) nonparametric method-comparison regression.
#[derive(Debug, Clone, PartialEq)]
pub struct PassingBablok {
    /// Number of paired observations.
    pub n: usize,
    /// Number of valid pairwise slopes `S_ij` (excluding ties `dx = dy = 0` and slopes equal to
    /// `-1`, or `+1` when the Kendall correlation is negative).
    pub n_slopes: usize,
    /// Estimated slope (shifted median of valid pairwise slopes).
    pub slope: f64,
    /// Analytical distribution-free confidence interval of the slope (unbounded `(-∞, ∞)` when
    /// the sample is too small for the chosen confidence level).
    pub ci_slope: Interval,
    /// Estimated Y-intercept `median(y - slope * x)`.
    pub intercept: f64,
    /// Analytical confidence interval of the Y-intercept.
    pub ci_intercept: Interval,
    /// Estimated X-intercept `-intercept / slope` (`NaN` when `slope == 0`).
    pub x_intercept: f64,
    /// Cusum linearity statistic `H = max |cumsum(scores)| / sqrt(n_pos + n_neg)`.
    pub cusum_h: f64,
    /// Two-sided asymptotic Kolmogorov-Smirnov P value of the cusum linearity test.
    pub cusum_p: f64,
    /// Number of observations strictly above the fitted line (`residual > 0`).
    pub cusum_pos: usize,
    /// Number of observations strictly below the fitted line (`residual < 0`).
    pub cusum_neg: usize,
    /// Vertical residuals `(y - slope * x) - intercept` for each input pair.
    pub residuals: Vec<f64>,
}

/// Passing-Bablok nonparametric linear regression (`tangent` formulation of Passing and
/// Bablok, 1983) with distribution-free confidence intervals and the cusum test of linearity.
///
/// Requires at least 3 finite `(x, y)` pairs with variation in both variables. When the Kendall
/// correlation between `x` and `y` is strictly negative, the procedure is applied to `(x, -y)`
/// and the fitted line and intervals are reflected back (matching R's `mcr::mcreg` with
/// `method.reg = "PaBa", method.ci = "analytical", slope.measure = "tangent"`).
///
/// # Errors
///
/// Returns an error if lengths differ, fewer than 3 pairs are given, any value is non-finite,
/// either variable is constant, `confidence` is outside `(0, 1)`, or no finite slope exists.
pub fn passing_bablok(x: &[f64], y: &[f64], confidence: f64) -> StatsResult<PassingBablok> {
    if x.len() != y.len() {
        return Err(invalid("X and Y must have the same length"));
    }
    let n = x.len();
    if n < 3 {
        return Err(not_enough("Passing-Bablok regression requires at least 3 XY pairs"));
    }
    if !confidence.is_finite() || confidence <= 0.0 || confidence >= 1.0 {
        return Err(invalid("confidence level must be between 0 and 1"));
    }
    if x.iter().chain(y).any(|v| !v.is_finite()) {
        return Err(invalid("values must be finite"));
    }
    if x.iter().all(|&v| v == x[0]) || y.iter().all(|&v| v == y[0]) {
        return Err(invalid("both X and Y must vary"));
    }
    // The slopes are those of whole numbers: exact where those of decimals are not.
    let unit = whole_number_unit(x, y);
    let whole = |v: &f64| if unit > 1.0 { (v * unit).round() } else { *v };
    let xw: Vec<f64> = x.iter().map(whole).collect();
    let mut yw: Vec<f64> = y.iter().map(whole).collect();
    let (mut conc, mut disc) = (0usize, 0usize);
    for i in 0..n {
        for j in (i + 1)..n {
            let prod = gap(xw[j], xw[i]) * gap(yw[j], yw[i]);
            if prod > 0.0 {
                conc += 1;
            } else if prod < 0.0 {
                disc += 1;
            }
        }
    }
    let pos_cor = conc >= disc;
    if !pos_cor {
        for v in &mut yw {
            *v = -*v;
        }
    }
    let (n_slopes, mut slope, mut ci_slope, mut intercept, mut ci_intercept) =
        passing_bablok_positive(&xw, &yw, confidence)?;
    intercept /= unit;
    ci_intercept = Interval::new(ci_intercept.lower / unit, ci_intercept.upper / unit);
    if !pos_cor {
        slope = -slope;
        ci_slope = Interval::new(-ci_slope.upper, -ci_slope.lower);
        intercept = -intercept;
        ci_intercept = Interval::new(-ci_intercept.upper, -ci_intercept.lower);
    }
    let x_intercept = if slope == 0.0 { f64::NAN } else { -intercept / slope };
    let residuals: Vec<f64> =
        x.iter().zip(y).map(|(&xi, &yi)| (yi - slope * xi) - intercept).collect();
    let (cusum_h, cusum_p, cusum_pos, cusum_neg) =
        passing_bablok_cusum(x, y, slope, intercept, &residuals);
    Ok(PassingBablok {
        n,
        n_slopes,
        slope,
        ci_slope,
        intercept,
        ci_intercept,
        x_intercept,
        cusum_h,
        cusum_p,
        cusum_pos,
        cusum_neg,
        residuals,
    })
}

/// Core Passing-Bablok slope, intercept and analytical CIs assuming non-negative Kendall
/// correlation (cut point at slope `-1`, vertical ties at `+∞`).
///
/// A slope is `-1` when `dx + dy = 0` up to rounding. Computed as `dy / dx` from decimals, such a
/// slope falls at random just below or just above `-1`, which would shift the median.
fn passing_bablok_positive(
    x: &[f64],
    y: &[f64],
    confidence: f64,
) -> StatsResult<(usize, f64, Interval, f64, Interval)> {
    let n = x.len();
    let mut slopes = Vec::with_capacity(n * (n - 1) / 2);
    for i in 0..n {
        for j in (i + 1)..n {
            let (dx, dy) = (gap(x[j], x[i]), gap(y[j], y[i]));
            if dx == 0.0 {
                if dy != 0.0 {
                    slopes.push(f64::INFINITY);
                }
                continue;
            }
            let size = x[i].abs().max(x[j].abs()).max(y[i].abs()).max(y[j].abs());
            if dy == 0.0 || (dx + dy).abs() > ROUNDING * size {
                slopes.push(dy / dx);
            }
        }
    }
    let n_slopes = slopes.len();
    if n_slopes == 0 {
        return Err(invalid("no valid pairwise slopes"));
    }
    slopes.sort_by(f64::total_cmp);
    let k_neg = slopes.iter().take_while(|&&s| s < -1.0).count();
    let at_pos = |pos: f64| -> f64 {
        let i1 = pos.floor() as usize;
        let i2 = pos.ceil() as usize;
        0.5 * (slopes[i1 - 1] + slopes[i2 - 1])
    };
    let b_pos = (n_slopes + 1) as f64 / 2.0 + k_neg as f64;
    if (b_pos.ceil() as usize) > n_slopes {
        return Err(invalid("Passing-Bablok slope is not finite"));
    }
    let slope = at_pos(b_pos);
    if !slope.is_finite() {
        return Err(invalid("Passing-Bablok slope is not finite"));
    }
    let intercept_for = |b: f64| -> f64 {
        let vals: Vec<f64> = x.iter().zip(y).map(|(&xi, &yi)| yi - b * xi).collect();
        median(&vals)
    };
    let intercept = intercept_for(slope);
    let nf = n as f64;
    let z = norm_quantile(0.5 + confidence / 2.0);
    let c_int = (z * (nf * (nf - 1.0) * (2.0 * nf + 5.0) / 18.0).sqrt() + 0.5).floor();
    let lo_pos = (n_slopes as f64 - c_int + 1.0) / 2.0 + k_neg as f64;
    let hi_pos = (n_slopes as f64 + c_int + 1.0) / 2.0 + k_neg as f64;
    let (ci_slope, ci_intercept) = if lo_pos.floor() < 1.0 || (hi_pos.ceil() as usize) > n_slopes {
        (
            Interval::new(f64::NEG_INFINITY, f64::INFINITY),
            Interval::new(f64::NEG_INFINITY, f64::INFINITY),
        )
    } else {
        let b_lo = at_pos(lo_pos);
        let b_hi = at_pos(hi_pos);
        let a_lo = if b_hi.is_finite() { intercept_for(b_hi) } else { f64::NEG_INFINITY };
        let a_hi = if b_lo.is_finite() { intercept_for(b_lo) } else { f64::INFINITY };
        (Interval::new(b_lo, b_hi), Interval::new(a_lo, a_hi))
    };
    Ok((n_slopes, slope, ci_slope, intercept, ci_intercept))
}

/// Passing-Bablok (1983) cusum test of linearity, returning `(H, P, n_pos, n_neg)`.
///
/// Residuals within floating-point rounding noise (`1e-12` of `max(|y_i| + |b * x_i|, |a|)`) are
/// treated as zero so points lying mathematically on the fitted line (such as the defining pair
/// of an odd-sample median slope) are not assigned spurious signs. Observations with nonzero
/// residuals are ordered by their projection along the fitted line
/// `D_i = (x_i - x_0) + b * (y_i - y_0)`. Evaluating the cumulative score at the end of each
/// block of tied `D_i` (equal up to the same rounding noise) makes `H` invariant to row order and
/// equal to the two-sample Kolmogorov-Smirnov statistic
/// `sqrt(n_pos * n_neg / (n_pos + n_neg)) * D_KS`.
fn passing_bablok_cusum(
    x: &[f64],
    y: &[f64],
    slope: f64,
    intercept: f64,
    residuals: &[f64],
) -> (f64, f64, usize, usize) {
    let scale = x
        .iter()
        .zip(y)
        .map(|(&xi, &yi)| yi.abs() + (slope * xi).abs())
        .fold(intercept.abs(), f64::max);
    let tol = ROUNDING * scale;
    let n_pos = residuals.iter().filter(|&&r| r > tol).count();
    let n_neg = residuals.iter().filter(|&&r| r < -tol).count();
    if n_pos == 0 || n_neg == 0 {
        return (0.0, 1.0, n_pos, n_neg);
    }
    let s_pos = (n_neg as f64 / n_pos as f64).sqrt();
    let s_neg = -(n_pos as f64 / n_neg as f64).sqrt();
    let (x0, y0) = (x[0], y[0]);
    let mut ranked: Vec<(f64, f64)> = residuals
        .iter()
        .enumerate()
        .filter_map(|(i, &r)| {
            let sc = if r > tol {
                s_pos
            } else if r < -tol {
                s_neg
            } else {
                return None;
            };
            Some(((x[i] - x0) + slope * (y[i] - y0), sc))
        })
        .collect();
    ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
    let same = ROUNDING
        * x.iter().zip(y).map(|(&xi, &yi)| xi.abs() + (slope * yi).abs()).fold(0.0, f64::max);
    let mut sum = 0.0;
    let mut max_abs = 0.0_f64;
    for (k, &(d, score)) in ranked.iter().enumerate() {
        sum += score;
        if ranked.get(k + 1).is_none_or(|next| next.0 - d > same) {
            max_abs = max_abs.max(sum.abs());
        }
    }
    let h = max_abs / ((n_pos + n_neg) as f64).sqrt();
    (h, ks_sf(h), n_pos, n_neg)
}

/// Asymptotic Kolmogorov-Smirnov survival function `P(K >= h)` (Smirnov 1948), accurate to full
/// double precision across both tails via the Jacobi theta dual series for `h < 1`.
fn ks_sf(h: f64) -> f64 {
    if !h.is_finite() || h <= 0.0 {
        return 1.0;
    }
    let p = if h < 1.0 {
        let factor = std::f64::consts::PI * std::f64::consts::PI / (8.0 * h * h);
        let mut s = 0.0;
        for k in 1..=20 {
            let odd = f64::from(2 * k - 1);
            let term = (-odd * odd * factor).exp();
            s += term;
            if term < 1e-18 * s {
                break;
            }
        }
        1.0 - (2.0 * std::f64::consts::PI).sqrt() / h * s
    } else {
        let mut s = 0.0;
        for k in 1..=50 {
            let kf = f64::from(k);
            let term = (-2.0 * kf * kf * h * h).exp();
            s += if k % 2 == 1 { term } else { -term };
            if term < 1e-18 * s.abs() {
                break;
            }
        }
        2.0 * s
    };
    p.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) {
        assert!((a - b).abs() <= tol * b.abs().max(1.0), "{a} vs {b}");
    }

    /// Reference values: R 4.6.2, `DescTools::CohenKappa` (kappa and interval) and
    /// `irr::kappa2` (z).
    #[test]
    fn cohen_kappa_matches_r() {
        let t = vec![vec![22.0, 5.0, 2.0], vec![4.0, 17.0, 6.0], vec![1.0, 3.0, 25.0]];
        for (w, kappa, lo, hi, z) in [
            (
                KappaWeights::None,
                0.628_898_128_898_129,
                0.492_186_611_014_925,
                0.765_609_646_781_333,
                8.214_547_883_178_58,
            ),
            (
                KappaWeights::Linear,
                0.688_549_618_320_611,
                0.563_479_167_587_216,
                0.813_620_069_054_005,
                7.955_898_213_993_72,
            ),
            (
                KappaWeights::Quadratic,
                0.745_762_711_864_407,
                0.618_892_966_535_172,
                0.872_632_457_193_641,
                6.900_979_811_739_91,
            ),
        ] {
            let r = cohen_kappa(&t, w, 0.95).unwrap();
            close(r.kappa, kappa, 1e-12);
            close(r.ci.lower, lo, 1e-12);
            close(r.ci.upper, hi, 1e-12);
            close(r.z, z, 1e-11);
            assert_eq!(r.n, 85.0);
        }
    }

    #[test]
    fn perfect_agreement_and_undefined_kappa() {
        let r = cohen_kappa(&[vec![10.0, 0.0], vec![0.0, 5.0]], KappaWeights::None, 0.95).unwrap();
        close(r.kappa, 1.0, 1e-15);
        close(r.max_kappa.unwrap(), 1.0, 1e-15);
        assert!(r.se.abs() < 1e-12);
        // Both raters always choose the first category.
        let e = cohen_kappa(&[vec![9.0, 0.0], vec![0.0, 0.0]], KappaWeights::None, 0.95);
        assert!(e.is_err());
        assert!(
            cohen_kappa(&[vec![1.0, 2.0, 3.0], vec![1.0, 2.0, 3.0]], KappaWeights::None, 0.95)
                .is_err()
        );
    }

    #[test]
    fn maximum_kappa_follows_the_margins() {
        // Margins (0.6, 0.4) and (0.5, 0.5): at most 0.9 of agreement.
        let t = vec![vec![40.0, 20.0], vec![10.0, 30.0]];
        let r = cohen_kappa(&t, KappaWeights::None, 0.95).unwrap();
        close(r.expected, 0.5, 1e-15);
        close(r.max_kappa.unwrap(), 0.8, 1e-14);
        assert!(cohen_kappa(&t, KappaWeights::Linear, 0.95).unwrap().max_kappa.is_none());
    }

    #[test]
    fn kappa_determined_by_margins_has_zero_variance() {
        let cases = [
            (KappaWeights::Quadratic, vec![vec![0.0, 4.0], vec![0.0, 6.0]]),
            (KappaWeights::None, vec![vec![0.0; 3], vec![0.0, 4.0, 3.0], vec![0.0; 3]]),
            (
                KappaWeights::Linear,
                vec![
                    vec![0.0; 4],
                    vec![1.0, 1.0, 0.0, 0.0],
                    vec![0.0, 1.0, 0.0, 0.0],
                    vec![0.0; 4],
                ],
            ),
        ];
        for (weight, table) in cases {
            let r = cohen_kappa(&table, weight, 0.99).unwrap();
            assert_eq!((r.kappa, r.se, r.se0, r.ci.lower, r.ci.upper), (0.0, 0.0, 0.0, 0.0, 0.0));
            assert!(r.z.is_nan() && r.p.is_nan());
        }
    }

    #[test]
    fn exact_chance_agreement_keeps_a_nonzero_standard_error() {
        let counts = vec![
            vec![11.0, 15.0, 1.0, 3.0],
            vec![8.0, 10.0, 3.0, 3.0],
            vec![5.0, 2.0, 4.0, 0.0],
            vec![6.0, 1.0, 0.0, 1.0],
        ];
        let r = cohen_kappa(&counts, KappaWeights::Linear, 0.95).unwrap();
        assert_eq!((r.kappa, r.z, r.p), (0.0, 0.0, 1.0));
        assert!(r.se > 0.0 && r.se0 > 0.0);
    }

    /// Fleiss (1971): 30 patients, each diagnosed by 6 psychiatrists among 5 categories
    /// (depression, personality disorder, schizophrenia, neurosis, other).
    fn diagnoses() -> Vec<Vec<f64>> {
        vec![
            vec![0.0, 0.0, 0.0, 6.0, 0.0],
            vec![0.0, 3.0, 0.0, 0.0, 3.0],
            vec![0.0, 1.0, 4.0, 0.0, 1.0],
            vec![0.0, 0.0, 0.0, 0.0, 6.0],
            vec![0.0, 3.0, 0.0, 3.0, 0.0],
            vec![2.0, 0.0, 4.0, 0.0, 0.0],
            vec![0.0, 0.0, 4.0, 0.0, 2.0],
            vec![2.0, 0.0, 3.0, 1.0, 0.0],
            vec![2.0, 0.0, 0.0, 4.0, 0.0],
            vec![0.0, 0.0, 0.0, 0.0, 6.0],
            vec![1.0, 0.0, 0.0, 5.0, 0.0],
            vec![1.0, 1.0, 0.0, 4.0, 0.0],
            vec![0.0, 3.0, 3.0, 0.0, 0.0],
            vec![1.0, 0.0, 0.0, 5.0, 0.0],
            vec![0.0, 2.0, 0.0, 3.0, 1.0],
            vec![0.0, 0.0, 5.0, 0.0, 1.0],
            vec![3.0, 0.0, 0.0, 1.0, 2.0],
            vec![5.0, 1.0, 0.0, 0.0, 0.0],
            vec![0.0, 2.0, 0.0, 4.0, 0.0],
            vec![1.0, 0.0, 2.0, 0.0, 3.0],
            vec![0.0, 0.0, 0.0, 0.0, 6.0],
            vec![0.0, 1.0, 0.0, 5.0, 0.0],
            vec![0.0, 2.0, 0.0, 1.0, 3.0],
            vec![2.0, 0.0, 0.0, 4.0, 0.0],
            vec![1.0, 0.0, 0.0, 4.0, 1.0],
            vec![0.0, 5.0, 0.0, 1.0, 0.0],
            vec![4.0, 0.0, 0.0, 0.0, 2.0],
            vec![0.0, 2.0, 0.0, 4.0, 0.0],
            vec![1.0, 0.0, 5.0, 0.0, 0.0],
            vec![0.0, 0.0, 0.0, 0.0, 6.0],
        ]
    }

    /// Reference values: R 4.6.2, `irr::kappam.fleiss` (kappa, z, and the kappas of the
    /// categories) and `DescTools::KappaM` (interval).
    #[test]
    fn fleiss_kappa_matches_r() {
        let r = fleiss_kappa(&diagnoses(), 0.95).unwrap();
        assert_eq!(r.subjects, 30);
        assert_eq!(r.raters, 6.0);
        close(r.kappa, 0.430_244_520_060_141, 1e-13);
        close(r.z, 17.651_830_582_991_4, 1e-12);
        close(r.ci.lower, 0.382_472_490_983_670, 1e-13);
        close(r.ci.upper, 0.478_016_549_136_611, 1e-13);
        let r90 = fleiss_kappa(&diagnoses(), 0.90).unwrap();
        close(r90.ci.lower, 0.390_152_969_443_355, 1e-13);
        close(r90.ci.upper, 0.470_336_070_676_926, 1e-13);
        for (c, (p, kappa, z)) in r.categories.iter().zip([
            (0.144_444_444_444_444, 0.244_755_244_755_245, 5.192_042_798_922_203),
            (0.144_444_444_444_444, 0.244_755_244_755_245, 5.192_042_798_922_203),
            (0.166_666_666_666_667, 0.52, 11.030_865_786_510_143),
            (0.305_555_555_555_556, 0.471_127_272_727_273, 9.994_118_680_421_357),
            (0.238_888_888_888_889, 0.566_117_806_823_969, 12.009_172_204_670_527),
        ]) {
            close(c.proportion, p, 1e-13);
            close(c.kappa, kappa, 1e-13);
            close(c.z, z, 1e-12);
        }
    }

    #[test]
    fn fleiss_kappa_refuses_unusable_tables() {
        // Unequal numbers of ratings.
        assert!(fleiss_kappa(&[vec![2.0, 1.0], vec![1.0, 1.0]], 0.95).is_err());
        // A single rating per subject.
        assert!(fleiss_kappa(&[vec![1.0, 0.0], vec![0.0, 1.0]], 0.95).is_err());
        // Every rating in the same category.
        assert!(fleiss_kappa(&[vec![3.0, 0.0], vec![3.0, 0.0]], 0.95).is_err());
        assert!(fleiss_kappa(&[], 0.95).is_err());
        // A category never used gets no kappa, the others are unaffected.
        let r = fleiss_kappa(&[vec![3.0, 0.0, 0.0], vec![0.0, 0.0, 3.0]], 0.95).unwrap();
        close(r.kappa, 1.0, 1e-15);
        assert!(r.categories[1].kappa.is_nan());
        close(r.categories[2].kappa, 1.0, 1e-15);
    }

    /// Shrout and Fleiss (1979), table 2: 6 subjects rated by 4 judges.
    fn shrout_fleiss() -> IccAnova {
        let rows = [
            [9.0, 2.0, 5.0, 8.0],
            [6.0, 1.0, 3.0, 2.0],
            [8.0, 4.0, 6.0, 8.0],
            [7.0, 1.0, 2.0, 6.0],
            [10.0, 5.0, 6.0, 9.0],
            [6.0, 2.0, 4.0, 7.0],
        ];
        icc_anova(&rows.iter().map(|r| r.to_vec()).collect::<Vec<_>>()).unwrap()
    }

    /// Reference values: R 4.6.2, `irr::icc` (coefficients, intervals, F tests with r0 = 0
    /// and 0.3) and `DescTools::ICC` (interval of the mean of k raters, absolute agreement,
    /// Spearman-Brown transform of the single-rater interval).
    #[test]
    fn icc_matches_r() {
        use IccModel::{OneWay, TwoWay};
        use IccType::{Agreement, Consistency};
        use IccUnit::{Average, Single};
        let a = shrout_fleiss();
        // (model, type, unit, ICC, lower, upper, F and P for r0 = 0, then F, df2, P for 0.3)
        let cases = [
            (
                OneWay,
                Agreement,
                Single,
                0.165_741_768_405_475,
                -0.132_932_324_874_751,
                0.722_560_062_328_121,
                1.794_678_492_239_468,
                0.164_768_808_344_64,
                0.661_197_339_246_12,
                18.0,
                0.657_381_805_694_722,
            ),
            (
                OneWay,
                Consistency,
                Average,
                0.442_797_133_679_269,
                -0.884_442_155_238_12,
                0.912_415_420_340_775,
                1.794_678_492_239_468,
                0.164_768_808_344_64,
                1.256_274_944_567_627,
                18.0,
                0.324_897_498_969_677,
            ),
            (
                TwoWay,
                Consistency,
                Single,
                0.714_840_714_840_715,
                0.342_464_765_033_925,
                0.945_858_259_955_36,
                11.027_247_956_403_277,
                0.000_134_566_516_484_336,
                4.062_670_299_727_523,
                15.0,
                0.015_664_494_744_421_1,
            ),
            (
                TwoWay,
                Consistency,
                Average,
                0.909_315_542_377_069,
                0.675_674_713_816_305,
                0.985_891_678_169_062,
                11.027_247_956_403_277,
                0.000_134_566_516_484_336,
                7.719_073_569_482_294,
                15.0,
                0.000_904_989_322_855_665,
            ),
            (
                TwoWay,
                Agreement,
                Single,
                0.289_763_779_527_559,
                0.018_786_513_374_712,
                0.761_084_369_648_953,
                11.027_247_956_403_277,
                0.000_134_566_516_484_336,
                0.956_124_067_636_437,
                4.746_335_374_335_477,
                0.521_967_232_843_368,
            ),
            (
                TwoWay,
                Agreement,
                Average,
                0.620_050_547_598_989,
                0.071_136_815_302_503_5,
                0.927_232_040_167_722,
                11.027_247_956_403_277,
                0.000_134_566_516_484_336,
                3.035_033_211_913_436,
                7.136_518_826_153_8,
                0.088_392_566_424_519_4,
            ),
        ];
        for (model, kind, unit, value, lo, hi, f0, p0, f3, df3, p3) in cases {
            let r = a.icc(model, kind, unit, 0.0, 0.95);
            close(r.value, value, 1e-13);
            close(r.ci.lower, lo, 1e-11);
            close(r.ci.upper, hi, 1e-11);
            close(r.f, f0, 1e-12);
            close(r.p, p0, 1e-9);
            let r = a.icc(model, kind, unit, 0.3, 0.95);
            close(r.f, f3, 1e-12);
            close(r.df2, df3, 1e-12);
            close(r.p, p3, 1e-9);
        }
    }

    #[test]
    fn icc_refuses_tables_too_small() {
        assert!(icc_anova(&[vec![1.0, 2.0]]).is_err());
        assert!(icc_anova(&[vec![1.0], vec![2.0]]).is_err());
        assert!(icc_anova(&[vec![1.0, 2.0], vec![3.0]]).is_err());
        assert!(icc_anova(&[vec![1.0, f64::NAN], vec![3.0, 4.0]]).is_err());
        // Every rating the same, up to the rounding of the means.
        assert!(icc_anova(&[vec![0.1; 3], vec![0.1; 3], vec![0.1; 3]]).is_err());
    }

    /// Raters who always agree give 1 with an interval reduced to 1; raters shifted by a
    /// constant are perfectly consistent but not in absolute agreement.
    #[test]
    fn icc_of_raters_without_residual_variation() {
        use IccModel::{OneWay, TwoWay};
        use IccType::{Agreement, Consistency};
        use IccUnit::{Average, Single};
        let same = icc_anova(&[vec![0.1, 0.1], vec![0.7, 0.7], vec![0.3, 0.3]]).unwrap();
        assert_eq!((same.ms_within, same.ms_raters, same.ms_error), (0.0, 0.0, 0.0));
        for (model, kind) in [(OneWay, Agreement), (TwoWay, Agreement), (TwoWay, Consistency)] {
            for unit in [Single, Average] {
                let r = same.icc(model, kind, unit, 0.3, 0.95);
                close(r.value, 1.0, 1e-15);
                assert_eq!((r.ci.lower, r.ci.upper, r.p), (1.0, 1.0, 0.0));
                assert!(r.f.is_infinite() && r.df2.is_finite());
            }
        }
        let rows: Vec<Vec<f64>> = [3.0, 8.0, 5.0, 9.0].iter().map(|&x| vec![x, x + 2.0]).collect();
        let shifted = icc_anova(&rows).unwrap();
        let c = shifted.icc(TwoWay, Consistency, Single, 0.0, 0.95);
        assert_eq!((c.value, c.ci.lower, c.ci.upper), (1.0, 1.0, 1.0));
        let a = shifted.icc(TwoWay, Agreement, Single, 0.0, 0.95);
        // Subject means 4, 9, 6, 10: MSR = 2 · 22.75 / 3 = 91 / 6; MSC = 8; MSE = 0.
        close(a.value, (91.0 / 6.0) / (91.0 / 6.0 + 2.0 * 8.0 / 4.0), 1e-14);
        assert!(a.ci.lower > 0.0 && a.ci.upper < 1.0 && a.ci.lower < a.value);
        assert_eq!((a.f, a.df2, a.p), (f64::INFINITY, 3.0, 0.0));
    }

    /// Reference values: R 4.6.2, `DescTools::CCC` on Bland-Altman (1986) peak expiratory
    /// flow data and on a shifted/scaled pair.
    #[test]
    fn lin_ccc_matches_r() {
        let wright = [
            494.0, 395.0, 516.0, 434.0, 476.0, 557.0, 413.0, 442.0, 650.0, 433.0, 417.0, 656.0,
            267.0, 478.0, 178.0, 423.0, 427.0,
        ];
        let mini = [
            512.0, 430.0, 520.0, 428.0, 500.0, 600.0, 364.0, 380.0, 658.0, 445.0, 432.0, 626.0,
            260.0, 477.0, 259.0, 350.0, 451.0,
        ];
        let r95 = lin_ccc(&wright, &mini, 0.95).unwrap();
        assert_eq!(r95.n, 17);
        close(r95.rho_c, 0.942_742_431_427_484_5, 1e-13);
        close(r95.ci.lower, 0.850_491_873_168_560_5, 1e-12);
        close(r95.ci.upper, 0.978_726_279_170_122_5, 1e-12);
        close(r95.se, 0.028_616_737_460_649_04, 1e-13);
        close(r95.r, 0.943_279_446_890_946_1, 1e-13);
        close(r95.cb, 0.999_430_693_136_342_9, 1e-13);
        close(r95.scale_shift, 0.972_509_121_336_188_4, 1e-13);
        close(r95.location_shift, 0.019_030_250_091_597_076, 1e-13);
        let r90 = lin_ccc(&wright, &mini, 0.90).unwrap();
        close(r90.ci.lower, 0.871_430_224_644_911_6, 1e-12);
        close(r90.ci.upper, 0.975_028_565_697_133_8, 1e-12);

        let a = [10.0, 14.0, 18.0, 22.0, 26.0, 30.0, 34.0, 38.0];
        let b = [15.5, 22.0, 27.5, 34.0, 41.0, 45.5, 53.0, 58.0];
        let s = lin_ccc(&a, &b, 0.95).unwrap();
        close(s.rho_c, 0.569_172_151_021_822_1, 1e-13);
        close(s.ci.lower, 0.233_975_832_247_312_44, 1e-12);
        close(s.ci.upper, 0.783_435_199_433_738, 1e-12);
        close(s.r, 0.999_305_758_379_934_1, 1e-13);
        close(s.cb, 0.569_567_568_533_337_7, 1e-13);
        close(s.scale_shift, 1.529_335_537_905_269_5, 1e-13);
        close(s.location_shift, 1.152_484_969_600_207_3, 1e-13);

        // Common offset preserves every digit.
        let a_off: Vec<f64> = a.iter().map(|x| x + 1e7).collect();
        let b_off: Vec<f64> = b.iter().map(|y| y + 1e7).collect();
        let s_off = lin_ccc(&a_off, &b_off, 0.95).unwrap();
        close(s_off.rho_c, s.rho_c, 1e-12);
        close(s_off.ci.lower, s.ci.lower, 1e-11);
        close(s_off.ci.upper, s.ci.upper, 1e-11);
    }

    #[test]
    fn lin_ccc_edge_cases() {
        let same = lin_ccc(&[1.0, 2.0, 3.0, 4.0], &[1.0, 2.0, 3.0, 4.0], 0.95).unwrap();
        close(same.rho_c, 1.0, 1e-15);
        assert_eq!((same.ci.lower, same.ci.upper), (1.0, 1.0));
        assert!(lin_ccc(&[1.0, 2.0], &[1.0, 2.0], 0.95).is_err());
        assert!(lin_ccc(&[1.0, 2.0, 3.0], &[1.0, 2.0], 0.95).is_err());
        assert!(lin_ccc(&[5.0, 5.0, 5.0], &[1.0, 2.0, 3.0], 0.95).is_err());
        assert!(lin_ccc(&[1.0, f64::NAN, 3.0], &[1.0, 2.0, 3.0], 0.95).is_err());
    }

    /// Reference values: R 4.6.2, `mcr::mcreg(..., method.reg = "PaBa", method.ci =
    /// "analytical", slope.measure = "tangent")` and `stats::ks.test(..., exact = FALSE)`.
    #[test]
    fn passing_bablok_matches_r() {
        let x = [
            68.0, 74.0, 82.0, 88.0, 95.0, 102.0, 110.0, 118.0, 126.0, 134.0, 145.0, 156.0, 168.0,
            180.0, 194.0, 208.0, 222.0, 236.0, 250.0, 265.0,
        ];
        let y = [
            69.0, 73.0, 84.0, 86.0, 94.0, 107.0, 113.0, 124.0, 127.0, 136.0, 152.0, 160.0, 177.0,
            184.0, 204.0, 213.0, 234.0, 243.0, 298.0, 274.0,
        ];
        let r95 = passing_bablok(&x, &y, 0.95).unwrap();
        assert_eq!(r95.n, 20);
        assert_eq!(r95.n_slopes, 190);
        close(r95.slope, 1.060_708_435_708_435_5, 1e-13);
        close(r95.ci_slope.lower, 1.040_574_838_798_189, 1e-13);
        close(r95.ci_slope.upper, 1.089_572_192_513_369, 1e-13);
        close(r95.intercept, -4.574_221_949_221_929, 1e-12);
        close(r95.ci_intercept.lower, -7.756_684_491_978_618, 1e-12);
        close(r95.ci_intercept.upper, -1.755_710_659_898_462, 1e-12);
        close(r95.x_intercept, -r95.intercept / r95.slope, 1e-14);
        assert_eq!((r95.cusum_pos, r95.cusum_neg), (10, 10));
        close(r95.cusum_h, 0.447_213_595_499_958, 1e-13);
        close(r95.cusum_p, 0.988_261_077_643_524, 1e-12);

        let r90 = passing_bablok(&x, &y, 0.90).unwrap();
        close(r90.ci_slope.lower, 1.046_511_627_906_976_8, 1e-13);
        close(r90.ci_slope.upper, 1.083_333_333_333_333_3, 1e-13);
        close(r90.ci_intercept.lower, -6.833_333_333_333_314, 1e-12);
        close(r90.ci_intercept.upper, -2.709_302_325_581_397_5, 1e-12);

        // Negative correlation reflects cleanly.
        let xn = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let yn = [20.0, 18.2, 16.5, 14.1, 12.8, 10.9, 8.7, 7.1, 5.2, 3.0];
        let rn = passing_bablok(&xn, &yn, 0.95).unwrap();
        close(rn.slope, -1.883_333_333_333_333_5, 1e-13);
        close(rn.ci_slope.lower, -1.9, 1e-13);
        close(rn.ci_slope.upper, -1.8, 1e-13);
        close(rn.intercept, 22.058_333_333_333_33, 1e-12);
        close(rn.ci_intercept.lower, 21.6, 1e-12);
        close(rn.ci_intercept.upper, 22.1, 1e-12);
    }

    /// Regression test: with decimals, rounding put the slopes equal to -1 on either side of -1
    /// (slope 1 instead of 1.25 here) and split the ties of the cusum test, whose result then
    /// depended on the order of the rows. Reference values: exact rational arithmetic; the
    /// multiples of 0.1 are the whole numbers divided by 10.
    #[test]
    fn passing_bablok_of_decimals_is_that_of_whole_numbers() {
        let x = [44.0, 46.0, 47.0, 49.0, 51.0, 53.0, 64.0];
        let y = [47.0, 53.0, 52.0, 61.0, 58.0, 54.0, 65.0];
        for unit in [1.0, 10.0, 100.0, 1000.0] {
            let of = |v: &[f64]| v.iter().map(|a| a / unit).collect::<Vec<f64>>();
            let r = passing_bablok(&of(&x), &of(&y), 0.95).unwrap();
            assert_eq!(r.n_slopes, 20, "unit {unit}");
            close(r.slope, 1.25, 1e-12);
            close(r.ci_slope.lower, 7.0 / 13.0, 1e-12);
            close(r.ci_slope.upper, 4.5, 1e-12);
            close(r.intercept * unit, -6.75, 1e-10);
            assert_eq!((r.cusum_pos, r.cusum_neg), (3, 3));
            close(r.cusum_h, 1.0 / 6f64.sqrt(), 1e-12);
        }
        // Thirds have no whole number in base 10: equality up to rounding.
        let thirds = |v: &[f64]| v.iter().map(|a| a / 3.0).collect::<Vec<f64>>();
        let r = passing_bablok(&thirds(&x), &thirds(&y), 0.95).unwrap();
        assert_eq!(r.n_slopes, 20);
        close(r.slope, 1.25, 1e-12);
        // Values far from zero keep every digit (passing_bablok-16-572).
        assert_eq!(whole_number_unit(&[500_000.17, 3.0], &[508_642.98]), 100.0);
        assert_eq!(whole_number_unit(&[0.1], &[1.0 / 3.0]), 1.0);
        let x = [5.8, 3.8, 5.5, 3.0, 3.2, 4.7, 3.2];
        let y = [6.1, 4.1, 5.9, 3.6, 3.4, 5.3, 3.6];
        let r = passing_bablok(&x, &y, 0.95).unwrap();
        close(r.slope, 1.0, 1e-12);
        close(r.cusum_h, (2.0_f64 / 15.0).sqrt(), 1e-12);
        for k in 1..x.len() {
            let (mut a, mut b) = (x, y);
            a.rotate_left(k);
            b.rotate_left(k);
            close(passing_bablok(&a, &b, 0.95).unwrap().cusum_h, r.cusum_h, 1e-12);
        }
    }

    #[test]
    fn passing_bablok_edge_cases() {
        // n = 3 has unbounded 95% CI.
        let tiny = passing_bablok(&[1.0, 2.0, 4.0], &[2.0, 4.0, 8.0], 0.95).unwrap();
        close(tiny.slope, 2.0, 1e-14);
        close(tiny.intercept, 0.0, 1e-14);
        assert!(tiny.ci_slope.lower.is_infinite() && tiny.ci_slope.lower.is_sign_negative());
        assert!(tiny.ci_slope.upper.is_infinite() && tiny.ci_slope.upper.is_sign_positive());
        assert_eq!((tiny.cusum_pos, tiny.cusum_neg), (0, 0));
        close(tiny.cusum_p, 1.0, 1e-15);

        // Regression test: on n = 3 non-collinear points, the two endpoints define the median
        // slope and lie mathematically on the fitted line; 1-ULP rounding dust in y - b*x must
        // not produce a spurious nonzero residual (passing_bablok-100-1365).
        let three = passing_bablok(
            &[65.779_495, 126.859, 181.701_57],
            &[52.242_147, 124.396_85, 196.337_17],
            0.95,
        )
        .unwrap();
        assert_eq!((three.cusum_pos, three.cusum_neg), (0, 1));
        close(three.cusum_h, 0.0, 1e-15);
        close(three.cusum_p, 1.0, 1e-15);

        // Vertical ties (dx == 0) are kept as +Inf slopes; identical pairs (dx == dy == 0) are skipped.
        let ties = passing_bablok(
            &[1.0, 1.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
            &[1.0, 2.0, 3.0, 2.1, 3.2, 4.1, 5.3, 6.0, 7.1, 8.2],
            0.95,
        )
        .unwrap();
        close(ties.slope, 1.0, 1e-13);
        close(ties.ci_slope.lower, 0.8, 1e-13);
        close(ties.ci_slope.upper, 1.066_666_666_666_666_7, 1e-13);
        close(ties.intercept, 0.15, 1e-13);

        // Errors on unusable inputs.
        assert!(passing_bablok(&[1.0, 2.0], &[1.0, 2.0], 0.95).is_err());
        assert!(passing_bablok(&[1.0, 2.0, 3.0], &[1.0, 2.0], 0.95).is_err());
        assert!(passing_bablok(&[2.0, 2.0, 2.0], &[1.0, 2.0, 3.0], 0.95).is_err());
        assert!(passing_bablok(&[1.0, 2.0, 3.0], &[4.0, 4.0, 4.0], 0.95).is_err());
        assert!(passing_bablok(&[1.0, f64::NAN, 3.0], &[1.0, 2.0, 3.0], 0.95).is_err());
    }
}
