//! Agreement between raters and between measurement methods: Cohen's kappa (unweighted and
//! weighted) and Fleiss' kappa.

use crate::Interval;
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
}
