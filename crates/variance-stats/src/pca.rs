//! Principal component analysis with component selection rules, including Horn's
//! parallel analysis by Monte Carlo simulation.

use crate::descriptive::{mean, percentile, sd, sorted};
use crate::error::{StatsResult, not_enough};
use crate::linalg::Matrix;
use crate::random::Rng;
use serde::{Deserialize, Serialize};

/// Rule for choosing how many components to keep.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ComponentSelection {
    /// Eigenvalue greater than 1 (Kaiser criterion; standardized data).
    Kaiser,
    /// Eigenvalue greater than a threshold.
    EigenvalueAbove(f64),
    /// A fixed number of components.
    Fixed(usize),
    /// Smallest number explaining at least this fraction of the variance.
    VarianceExplained(f64),
    /// Parallel analysis: eigenvalues above the given percentile of simulated ones.
    ParallelAnalysis {
        /// Number of simulations.
        simulations: usize,
        /// Percentile (e.g. 0.95).
        percentile: f64,
        /// Random seed.
        seed: u64,
    },
}

/// Result of a PCA.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pca {
    /// Eigenvalues in decreasing order.
    pub eigenvalues: Vec<f64>,
    /// Proportion of variance of each component.
    pub proportion: Vec<f64>,
    /// Cumulative proportion of variance.
    pub cumulative: Vec<f64>,
    /// Eigenvectors: `eigenvectors[variable][component]`.
    pub eigenvectors: Vec<Vec<f64>>,
    /// Loadings (eigenvector × sqrt(eigenvalue)).
    pub loadings: Vec<Vec<f64>>,
    /// Scores: `scores[observation][component]`.
    pub scores: Vec<Vec<f64>>,
    /// Means of the variables.
    pub means: Vec<f64>,
    /// SDs of the variables.
    pub sds: Vec<f64>,
    /// Whether variables were standardized (correlation matrix PCA).
    pub standardized: bool,
    /// Number of selected components.
    pub selected: usize,
    /// Simulated eigenvalue thresholds (parallel analysis only).
    pub parallel_thresholds: Option<Vec<f64>>,
}

/// Deviations of each variable from its mean, computed on the values minus the first one
/// (exact for values near it): with values near 1e9, a mean rounded to a double would shift
/// every centered value (and every score) by its rounding error.
fn deviations(rows: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let p = rows[0].len();
    let shifted: Vec<Vec<f64>> =
        rows.iter().map(|r| (0..p).map(|j| r[j] - rows[0][j]).collect()).collect();
    let m: Vec<f64> =
        (0..p).map(|j| mean(&shifted.iter().map(|r| r[j]).collect::<Vec<_>>())).collect();
    shifted.iter().map(|r| (0..p).map(|j| r[j] - m[j]).collect()).collect()
}

/// Eigenvalues and eigenvectors of the covariance (or, with `standardize`, correlation) matrix of
/// the rows, with the means and standard deviations of the variables.
fn eigenvalues_of(rows: &[Vec<f64>], standardize: bool) -> (Vec<f64>, Matrix, Vec<f64>, Vec<f64>) {
    let n = rows.len();
    let p = rows[0].len();
    let means: Vec<f64> =
        (0..p).map(|j| mean(&rows.iter().map(|r| r[j]).collect::<Vec<_>>())).collect();
    let dev = deviations(rows);
    let sds: Vec<f64> = (0..p).map(|j| sd(&dev.iter().map(|r| r[j]).collect::<Vec<_>>())).collect();
    let mut c = Matrix::zeros(p, p);
    for r in &dev {
        for a in 0..p {
            let za = if standardize { r[a] / sds[a] } else { r[a] };
            for b in a..p {
                let zb = if standardize { r[b] / sds[b] } else { r[b] };
                c[(a, b)] += za * zb / (n - 1) as f64;
            }
        }
    }
    for a in 0..p {
        for b in 0..a {
            c[(a, b)] = c[(b, a)];
        }
    }
    let e = c.sym_eigen();
    (e.values, e.vectors, means, sds)
}

/// Runs a PCA on complete observations (`rows[i]` = observation i).
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than three complete rows or two variables.
pub fn pca(
    rows: &[Vec<f64>],
    standardize: bool,
    selection: ComponentSelection,
) -> StatsResult<Pca> {
    let rows: Vec<Vec<f64>> =
        rows.iter().filter(|r| r.iter().all(|v| v.is_finite())).cloned().collect();
    let n = rows.len();
    let p = rows.first().map_or(0, Vec::len);
    if n < 3 || p < 2 {
        return Err(not_enough("PCA needs at least 3 complete rows and 2 variables"));
    }
    let (vals, vecs, means, sds) = eigenvalues_of(&rows, standardize);
    // A negative eigenvalue due to rounding is 0, and so is one at the level of the rounding
    // noise (below 1e-12 of the largest: a rank-deficient matrix, fewer rows than variables),
    // whose square root would otherwise give loadings of 1e-8 made of noise.
    let top = vals.iter().fold(0.0_f64, |m, v| m.max(*v));
    let vals: Vec<f64> = vals.iter().map(|&v| if v > 1e-12 * top { v } else { 0.0 }).collect();
    let total: f64 = vals.iter().sum();
    let proportion: Vec<f64> = vals.iter().map(|v| v / total).collect();
    let cumulative: Vec<f64> = proportion
        .iter()
        .scan(0.0, |acc, v| {
            *acc += v;
            Some(*acc)
        })
        .collect();
    let eigenvectors: Vec<Vec<f64>> =
        (0..p).map(|a| (0..p).map(|k| vecs[(a, k)]).collect()).collect();
    let loadings: Vec<Vec<f64>> =
        (0..p).map(|a| (0..p).map(|k| vecs[(a, k)] * vals[k].sqrt()).collect()).collect();
    let dev = deviations(&rows);
    let scores: Vec<Vec<f64>> = dev
        .iter()
        .map(|r| {
            (0..p)
                .map(|k| {
                    (0..p)
                        .map(|a| {
                            let z = if standardize { r[a] / sds[a] } else { r[a] };
                            z * vecs[(a, k)]
                        })
                        .sum()
                })
                .collect()
        })
        .collect();
    let mut parallel_thresholds = None;
    let selected = match selection {
        ComponentSelection::Kaiser => vals.iter().filter(|v| **v > 1.0).count(),
        ComponentSelection::EigenvalueAbove(t) => vals.iter().filter(|v| **v > t).count(),
        ComponentSelection::Fixed(k) => k.min(p),
        ComponentSelection::VarianceExplained(f) => {
            cumulative.iter().position(|c| *c >= f).map_or(p, |i| i + 1)
        }
        ComponentSelection::ParallelAnalysis { simulations, percentile: q, seed } => {
            let th = parallel_analysis(n, p, simulations.max(10), q, seed, standardize, &sds);
            let k = vals.iter().zip(&th).take_while(|(v, t)| v > t).count();
            parallel_thresholds = Some(th);
            k
        }
    };
    // At least one component is selected (documented).
    let selected = selected.max(1);
    Ok(Pca {
        eigenvalues: vals,
        proportion,
        cumulative,
        eigenvectors,
        loadings,
        scores,
        means,
        sds,
        standardized: standardize,
        selected,
        parallel_thresholds,
    })
}

/// Percentile of eigenvalues obtained from random normal data of the same shape.
pub fn parallel_analysis(
    n: usize,
    p: usize,
    simulations: usize,
    q: f64,
    seed: u64,
    standardize: bool,
    sds: &[f64],
) -> Vec<f64> {
    let mut rng = Rng::new(seed);
    let mut sims: Vec<Vec<f64>> = vec![Vec::with_capacity(simulations); p];
    for _ in 0..simulations {
        let rows: Vec<Vec<f64>> = (0..n)
            .map(|_| {
                (0..p).map(|j| rng.normal() * if standardize { 1.0 } else { sds[j] }).collect()
            })
            .collect();
        let (vals, _, _, _) = eigenvalues_of(&rows, standardize);
        for (k, v) in vals.into_iter().enumerate() {
            sims[k].push(v);
        }
    }
    sims.iter().map(|s| percentile(&sorted(s), q)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_of_tied_coordinates_and_offset_values() {
        // Two standardized variables: eigenvectors (±0.7071, ±0.7071), the first coordinate is
        // made positive (rounding noise used to choose). Values near 1e9: the same scores as
        // the values minus 1e9 (exact subtraction).
        let a = [1.2, 3.4, 2.2, 5.1, 4.4, 0.7, 2.9, 3.8];
        let b = [2.0, 2.9, 3.3, 4.8, 3.9, 1.5, 2.2, 4.1];
        let rows = |off: f64| -> Vec<Vec<f64>> {
            a.iter().zip(&b).map(|(x, y)| vec![off + x, *y]).collect()
        };
        let big = pca(&rows(1e9), true, ComponentSelection::Kaiser).unwrap();
        let shifted: Vec<Vec<f64>> = rows(1e9).iter().map(|r| vec![r[0] - 1e9, r[1]]).collect();
        let small = pca(&shifted, true, ComponentSelection::Kaiser).unwrap();
        for k in 0..2 {
            assert!(big.eigenvectors[0][k] > 0.0, "{:?}", big.eigenvectors);
        }
        for (r1, r2) in big.scores.iter().zip(&small.scores) {
            for k in 0..2 {
                assert!((r1[k] - r2[k]).abs() < 1e-12 * r2[k].abs().max(1.0), "{r1:?} vs {r2:?}");
            }
        }
        // At least one component is selected, even when no eigenvalue passes the rule.
        let none = pca(&rows(0.0), true, ComponentSelection::EigenvalueAbove(10.0)).unwrap();
        assert_eq!(none.selected, 1);
    }

    #[test]
    fn pca_two_correlated_variables() {
        let rows: Vec<Vec<f64>> = (0..20)
            .map(|i| {
                let x = i as f64;
                vec![x, 2.0 * x + (x * 0.7).sin(), (x * 1.3).cos()]
            })
            .collect();
        let r = pca(&rows, true, ComponentSelection::Kaiser).unwrap();
        assert!(r.proportion[0] > 0.6);
        assert!((r.cumulative[2] - 1.0).abs() < 1e-9);
        assert!(r.selected >= 1);
        let pa = pca(
            &rows,
            true,
            ComponentSelection::ParallelAnalysis { simulations: 50, percentile: 0.95, seed: 1 },
        )
        .unwrap();
        assert_eq!(pa.selected, 1);
    }
}
