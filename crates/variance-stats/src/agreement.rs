//! Agreement between raters and between measurement methods: Cohen's kappa (unweighted and
//! weighted), Fleiss' kappa and the intraclass correlation coefficients.

use crate::Interval;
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
    if n <= 0.0 {
        return Err(invalid("table is empty"));
    }
    let w = |i: usize, j: usize| weights.weight(i, j, k);
    let p = |i: usize, j: usize| table[i][j] / n;
    let rows: Vec<f64> = (0..k).map(|i| (0..k).map(|j| p(i, j)).sum()).collect();
    let cols: Vec<f64> = (0..k).map(|j| (0..k).map(|i| p(i, j)).sum()).collect();
    let mut observed = 0.0;
    let mut expected = 0.0;
    for i in 0..k {
        for j in 0..k {
            observed += w(i, j) * p(i, j);
            expected += w(i, j) * rows[i] * cols[j];
        }
    }
    if 1.0 - expected <= 1e-12 {
        return Err(not_enough(
            "the agreement expected by chance is 1 (a single category is used): kappa is not defined",
        ));
    }
    let kappa = (observed - expected) / (1.0 - expected);
    // Mean weights of row category i (over the column margins) and of column category j
    // (over the row margins).
    let wr: Vec<f64> = (0..k).map(|i| (0..k).map(|j| cols[j] * w(i, j)).sum()).collect();
    let wc: Vec<f64> = (0..k).map(|j| (0..k).map(|i| rows[i] * w(i, j)).sum()).collect();
    let mut s1 = 0.0;
    let mut s0 = 0.0;
    for i in 0..k {
        for j in 0..k {
            s1 += p(i, j) * (w(i, j) - (wr[i] + wc[j]) * (1.0 - kappa)).powi(2);
            s0 += rows[i] * cols[j] * (w(i, j) - (wr[i] + wc[j])).powi(2);
        }
    }
    let denom = n * (1.0 - expected).powi(2);
    let se = ((s1 - (kappa - expected * (1.0 - kappa)).powi(2)) / denom).max(0.0).sqrt();
    let se0 = ((s0 - expected * expected) / denom).max(0.0).sqrt();
    let zc = norm_quantile(0.5 + conf / 2.0);
    let z = if se0 > 0.0 { kappa / se0 } else { f64::NAN };
    let max_kappa = (weights == KappaWeights::None).then(|| {
        let most: f64 = (0..k).map(|i| rows[i].min(cols[i])).sum();
        (most - expected) / (1.0 - expected)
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
}
