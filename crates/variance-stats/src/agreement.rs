//! Agreement between raters and between measurement methods: Cohen's kappa (unweighted and
//! weighted).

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
}
