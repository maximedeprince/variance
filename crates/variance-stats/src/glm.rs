//! General linear model for factorial designs (two-way, three-way… ANOVA) with
//! Type III sums of squares, valid for unbalanced data.
//!
//! Factors are effect-coded (sum-to-zero contrasts); the SS of a term is the increase in
//! residual SS when the columns of that term are removed from the full model.

use crate::dist::f_sf;
use crate::error::{StatsResult, not_enough};
use crate::linalg::{Matrix, least_squares};
use serde::{Deserialize, Serialize};

/// One observation of a factorial design.
#[derive(Debug, Clone)]
pub struct FactorialObs {
    /// Level index of each factor.
    pub levels: Vec<usize>,
    /// Response.
    pub y: f64,
}

/// A term of the model: the set of factors it involves (main effect or interaction).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TermResult {
    /// Display name (e.g. "Row Factor × Column Factor").
    pub name: String,
    /// Factor indices of the term.
    pub factors: Vec<usize>,
    /// Type III sum of squares.
    pub ss: f64,
    /// Degrees of freedom.
    pub df: f64,
    /// Mean square.
    pub ms: f64,
    /// F ratio.
    pub f: f64,
    /// P value.
    pub p: f64,
    /// Percentage of total variation.
    pub percent: f64,
}

/// Result of a factorial ANOVA.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactorialAnova {
    /// Model terms (main effects first, then interactions by order).
    pub terms: Vec<TermResult>,
    /// Residual SS.
    pub ss_residual: f64,
    /// Residual degrees of freedom.
    pub df_residual: f64,
    /// Residual mean square (MSE used by multiple comparisons).
    pub ms_residual: f64,
    /// Total SS (corrected).
    pub ss_total: f64,
    /// Number of observations.
    pub n: usize,
    /// Fitted values.
    pub fitted: Vec<f64>,
    /// Residuals.
    pub residuals: Vec<f64>,
}

fn effect_columns(level: usize, n_levels: usize) -> Vec<f64> {
    (0..n_levels - 1)
        .map(|j| {
            if level == n_levels - 1 {
                -1.0
            } else if level == j {
                1.0
            } else {
                0.0
            }
        })
        .collect()
}

/// All non-empty subsets of `0..k` ordered by size then lexicographically.
fn term_list(k: usize, interactions: bool) -> Vec<Vec<usize>> {
    let mut terms: Vec<Vec<usize>> = Vec::new();
    for mask in 1u32..(1 << k) {
        let set: Vec<usize> = (0..k).filter(|i| mask & (1 << i) != 0).collect();
        if !interactions && set.len() > 1 {
            continue;
        }
        terms.push(set);
    }
    terms.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    terms
}

/// Effect-coded columns of one term for an observation at `levels`: the products of the
/// effect columns of the factors of the term.
fn term_columns(term: &[usize], levels: &[usize], n_levels: &[usize]) -> Vec<f64> {
    let mut cols: Vec<f64> = vec![1.0];
    for &f in term {
        let e = effect_columns(levels[f], n_levels[f]);
        cols = cols.iter().flat_map(|c| e.iter().map(move |v| c * v)).collect();
    }
    cols
}

/// Design of a factorial model in effect coding, as built by [`factorial_design`].
#[derive(Debug, Clone)]
pub struct FactorialDesign {
    /// The terms: sets of factors, sorted by size.
    pub terms: Vec<Vec<usize>>,
    /// The design row of each observation, intercept first.
    pub rows: Vec<Vec<f64>>,
    /// The columns of each term in a row.
    pub columns: Vec<std::ops::Range<usize>>,
}

/// Design of a factorial model in effect coding, as fitted by [`factorial_anova`];
/// `levels[i][f]` is the level of factor `f` of observation `i`.
pub fn factorial_design(
    n_levels: &[usize],
    levels: &[Vec<usize>],
    interactions: bool,
) -> FactorialDesign {
    let terms = term_list(n_levels.len(), interactions);
    let mut ranges = Vec::with_capacity(terms.len());
    let mut start = 1;
    for term in &terms {
        let width: usize = term.iter().map(|&f| n_levels[f].saturating_sub(1)).product();
        ranges.push(start..start + width);
        start += width;
    }
    let rows = levels
        .iter()
        .map(|lv| {
            let mut row = vec![1.0];
            for term in &terms {
                row.extend(term_columns(term, lv, n_levels));
            }
            row
        })
        .collect();
    FactorialDesign { terms, rows, columns: ranges }
}

/// Fits a factorial ANOVA. `n_levels[f]` is the number of levels of factor `f`;
/// `names[f]` its display name.
///
/// # Errors
///
/// Returns `NotEnoughData` with too few observations for the model, and the errors of
/// [`least_squares`](crate::linalg::least_squares).
pub fn factorial_anova(
    n_levels: &[usize],
    names: &[String],
    obs: &[FactorialObs],
    interactions: bool,
) -> StatsResult<FactorialAnova> {
    let k = n_levels.len();
    let n = obs.len();
    if n < 2 {
        return Err(not_enough("too few observations"));
    }
    let terms = term_list(k, interactions);
    // Build per-term column blocks.
    let mut blocks: Vec<Vec<Vec<f64>>> = Vec::new(); // blocks[t][row] = columns of term t
    for term in &terms {
        blocks.push(obs.iter().map(|o| term_columns(term, &o.levels, n_levels)).collect());
    }
    // Fitted to the values minus their first one: the sums of squares do not change, and the
    // least squares solution keeps its digits when the values share many leading digits.
    let shift = obs.first().map_or(0.0, |o| o.y);
    let y: Vec<f64> = obs.iter().map(|o| o.y - shift).collect();
    let build = |skip: Option<usize>| -> Matrix {
        let mut rows = Vec::with_capacity(n);
        for i in 0..n {
            let mut r = vec![1.0];
            for (t, b) in blocks.iter().enumerate() {
                if Some(t) != skip {
                    r.extend_from_slice(&b[i]);
                }
            }
            rows.push(r);
        }
        Matrix::from_rows(&rows)
    };
    // Residual sums of squares at the level of the rounding noise of the fit (residuals of
    // the order of ε·|y|) are zero: data constant within cells, for instance, have no
    // residual variance, and their F ratios are infinite (or undefined), not ratios of two
    // rounding errors.
    let noise = (64.0 * f64::EPSILON).powi(2) * y.iter().map(|v| v * v).sum::<f64>();
    let clean = |rss: f64| if rss <= noise { 0.0 } else { rss };
    let mut full = least_squares(&build(None), &y, None)?;
    full.rss = clean(full.rss);
    let df_res = n as f64 - full.rank as f64;
    let ym = crate::descriptive::mean(&y);
    let ss_total: f64 = y.iter().map(|v| (v - ym).powi(2)).sum();
    let ms_res = if df_res > 0.0 { full.rss / df_res } else { f64::NAN };
    let mut results = Vec::with_capacity(terms.len());
    for (t, term) in terms.iter().enumerate() {
        let reduced = least_squares(&build(Some(t)), &y, None)?;
        // Squared distance between the fitted values of the full and reduced models: equal
        // to the difference of their residual sums of squares (nested least squares fits),
        // without its cancellation (an effect exactly zero gave ε·RSS, and P = 0.99999993).
        let ss = clean(
            full.fitted.iter().zip(&reduced.fitted).map(|(a, b)| (a - b).powi(2)).sum::<f64>(),
        );
        let df = (full.rank - reduced.rank) as f64;
        let ms = if df > 0.0 { ss / df } else { f64::NAN };
        let f = ms / ms_res;
        let name = term.iter().map(|&i| names[i].as_str()).collect::<Vec<_>>().join(" × ");
        results.push(TermResult {
            name,
            factors: term.clone(),
            ss,
            df,
            ms,
            f,
            p: if df > 0.0 && df_res > 0.0 { f_sf(f, df, df_res) } else { f64::NAN },
            percent: if ss_total > 0.0 { 100.0 * ss / ss_total } else { f64::NAN },
        });
    }
    Ok(FactorialAnova {
        terms: results,
        ss_residual: full.rss,
        df_residual: df_res,
        ms_residual: ms_res,
        ss_total,
        n,
        fitted: full.fitted.iter().map(|v| v + shift).collect(),
        residuals: full.residuals,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_two_way_matches_hand_computation() {
        // 2 × 2 with 2 replicates.
        let data = [
            ((0, 0), [4.0, 6.0]),
            ((0, 1), [8.0, 10.0]),
            ((1, 0), [5.0, 7.0]),
            ((1, 1), [14.0, 16.0]),
        ];
        let mut obs = Vec::new();
        for ((a, b), ys) in data {
            for y in ys {
                obs.push(FactorialObs { levels: vec![a, b], y });
            }
        }
        let names = vec!["A".to_string(), "B".to_string()];
        let r = factorial_anova(&[2, 2], &names, &obs, true).unwrap();
        // Cell means 5, 9, 6, 15; grand 8.75
        assert!((r.terms[0].ss - 24.5).abs() < 1e-9); // A
        assert!((r.terms[1].ss - 84.5).abs() < 1e-9); // B
        assert!((r.terms[2].ss - 12.5).abs() < 1e-9); // A×B
        assert!((r.ss_residual - 8.0).abs() < 1e-9);
        assert_eq!(r.df_residual, 4.0);
    }

    #[test]
    fn effect_exactly_zero() {
        // Columns with exactly the same means, no interaction: SS = 0 and P = 1.
        let mut obs = Vec::new();
        for (a, b, ys) in
            [(0, 0, [1.0, 3.0]), (0, 1, [2.0, 2.0]), (1, 0, [5.0, 7.0]), (1, 1, [6.0, 6.0])]
        {
            for y in ys {
                obs.push(FactorialObs { levels: vec![a, b], y });
            }
        }
        let names = vec!["Rows".to_string(), "Columns".to_string()];
        let r = factorial_anova(&[2, 2], &names, &obs, true).unwrap();
        assert_eq!(r.terms[1].ss, 0.0);
        assert_eq!(r.terms[1].p, 1.0);
        assert!((r.ss_residual - 4.0).abs() < 1e-12);
        assert!((r.terms[0].ss - 32.0).abs() < 1e-12);
    }

    #[test]
    fn constant_cells_have_no_residual_variance() {
        // Replicates identical within each cell; the rows do not differ, the columns do.
        // The residual sum of squares used to be a rounding error (F ≈ 1e29 for the columns,
        // and F = 0, P = 1 for the rows instead of an undefined ratio 0 / 0).
        let mut obs = Vec::new();
        for (a, b, y) in
            [(0, 0, 47.1), (0, 1, 52.3), (1, 0, 47.1), (1, 1, 52.3), (2, 0, 47.1), (2, 1, 52.3)]
        {
            for _ in 0..3 {
                obs.push(FactorialObs { levels: vec![a, b], y });
            }
        }
        let names = vec!["Rows".to_string(), "Columns".to_string()];
        let r = factorial_anova(&[3, 2], &names, &obs, true).unwrap();
        assert_eq!(r.ss_residual, 0.0);
        let col = &r.terms[1];
        assert!(col.f.is_infinite() && col.p == 0.0, "{} {}", col.f, col.p);
        let row = &r.terms[0];
        assert!(row.f.is_nan() && row.p.is_nan(), "{} {}", row.f, row.p);
    }
}
