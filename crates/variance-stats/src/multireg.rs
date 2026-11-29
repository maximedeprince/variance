//! Multiple linear regression (ordinary or weighted least squares) with the usual
//! inference, goodness of fit and multicollinearity diagnostics.

use crate::Interval;
use crate::dist::{Continuous, StudentT, f_sf};
use crate::error::{StatsResult, invalid, not_enough};
use crate::linalg::{LeastSquares, Matrix, least_squares};
use serde::{Deserialize, Serialize};

/// Result of a multiple linear regression.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiRegFit {
    /// Coefficients (same order as the design columns; NaN when not estimable).
    pub coef: Vec<f64>,
    /// Standard errors.
    pub se: Vec<f64>,
    /// t statistics.
    pub t: Vec<f64>,
    /// Two-tailed P values.
    pub p: Vec<f64>,
    /// Confidence intervals.
    pub ci: Vec<Interval>,
    /// Variance inflation factors (NaN for the intercept).
    pub vif: Vec<f64>,
    /// R².
    pub r_squared: f64,
    /// Adjusted R².
    pub adj_r_squared: f64,
    /// Multiple R.
    pub multiple_r: f64,
    /// Sy.x.
    pub syx: f64,
    /// Residual SS.
    pub ss_residual: f64,
    /// Residual degrees of freedom.
    pub df: f64,
    /// Overall F test `(F, DFn, DFd, P)`.
    pub f_test: (f64, f64, f64, f64),
    /// AICc.
    pub aicc: f64,
    /// Fitted values.
    pub fitted: Vec<f64>,
    /// Residuals.
    pub residuals: Vec<f64>,
    /// Number of observations.
    pub n: usize,
    /// Covariance of the coefficients.
    pub covariance: Vec<Vec<f64>>,
}

/// A value close to every value of `v`: the first one plus the mean of the differences to it
/// (an exact subtraction for values that share many leading digits).
fn common_value(v: &[f64]) -> f64 {
    match v.first() {
        Some(&c) => c + v.iter().map(|x| x - c).sum::<f64>() / v.len() as f64,
        None => 0.0,
    }
}

/// Fits `y = Xβ`. When `intercept_col` is `Some(i)`, column `i` is the constant term
/// (used for R² and the overall F test).
///
/// With a constant term, the other columns and Y are fitted minus a common value of each
/// (the same model): the residuals then come from values of the size of their spread, so that
/// their rounding no longer depends on an offset of the data (Y or a predictor near 1e9), and
/// the estimates and their covariance are moved back exactly (the slopes do not change, the
/// constant becomes ȳ + β₀′ − Σ mⱼβⱼ). The regression sum of squares is computed from the
/// fitted values, Σ w(ŷ − ȳ)² (Σ wŷ² without a constant term): a small R² keeps its digits,
/// which 1 − SSres/SStot loses.
///
/// # Errors
///
/// Returns `InvalidArgument` when X and Y differ in length, `NotEnoughData` with no more
/// observations than coefficients, and the errors of
/// [`least_squares`](crate::linalg::least_squares).
pub fn multiple_linear(
    x: &Matrix,
    y: &[f64],
    weights: Option<&[f64]>,
    intercept_col: Option<usize>,
    confidence: f64,
) -> StatsResult<MultiRegFit> {
    let n = x.rows();
    let p = x.cols();
    if n != y.len() {
        return Err(invalid("X and Y lengths differ"));
    }
    if n <= p {
        return Err(not_enough("more observations than coefficients are needed"));
    }
    let mut centers = vec![0.0; p];
    let mut xc = x.clone();
    let mut y_center = 0.0;
    if let Some(ic) = intercept_col {
        for (j, c) in centers.iter_mut().enumerate() {
            if j != ic {
                *c = common_value(&column(x, j));
                for i in 0..n {
                    xc[(i, j)] = x[(i, j)] - *c;
                }
            }
        }
        y_center = common_value(y);
    }
    let yc: Vec<f64> = y.iter().map(|v| v - y_center).collect();
    let fit_c = least_squares(&xc, &yc, weights)?;
    let (coef, xtx_inv) = uncentered(&fit_c, &centers, y_center, intercept_col);
    let residuals = fit_c.residuals.clone();
    let fitted: Vec<f64> = y.iter().zip(&residuals).map(|(a, e)| a - e).collect();
    let rank = fit_c.rank;
    let rss = fit_c.rss;
    let df = (n - rank) as f64;
    let s2 = rss / df;
    let tc = StudentT::new(df).quantile(0.5 + confidence / 2.0);
    let se: Vec<f64> = (0..p)
        .map(
            |i| if coef[i].is_finite() { (s2 * xtx_inv[(i, i)]).max(0.0).sqrt() } else { f64::NAN },
        )
        .collect();
    let t: Vec<f64> = coef.iter().zip(&se).map(|(b, s)| b / s).collect();
    let pv: Vec<f64> = t
        .iter()
        .map(|t| if t.is_finite() { crate::dist::t_p_two(*t, df) } else { f64::NAN })
        .collect();
    let ci: Vec<Interval> =
        coef.iter().zip(&se).map(|(b, s)| Interval::symmetric(*b, tc * s)).collect();
    let w: Vec<f64> = weights.map_or_else(|| vec![1.0; n], <[f64]>::to_vec);
    // Fitted values of the centered problem: yc − e.
    let fitted_c: Vec<f64> = yc.iter().zip(&residuals).map(|(a, e)| a - e).collect();
    let k_pred = rank as f64 - if intercept_col.is_some() { 1.0 } else { 0.0 };
    let (sst, ss_reg) = if intercept_col.is_some() {
        let sw: f64 = w.iter().sum();
        let ym = yc.iter().zip(&w).map(|(a, b)| a * b).sum::<f64>() / sw;
        let sst: f64 = yc.iter().zip(&w).map(|(v, wi)| wi * (v - ym).powi(2)).sum();
        let reg: f64 = fitted_c.iter().zip(&w).map(|(v, wi)| wi * (v - ym).powi(2)).sum();
        (sst, if k_pred > 0.0 { reg } else { 0.0 })
    } else {
        let sst: f64 = y.iter().zip(&w).map(|(v, wi)| wi * v * v).sum();
        let reg: f64 = fitted.iter().zip(&w).map(|(v, wi)| wi * v * v).sum();
        (sst, if k_pred > 0.0 { reg } else { 0.0 })
    };
    let r2 = ss_reg / sst;
    let adj = 1.0 - (rss / sst) * (n as f64 - if intercept_col.is_some() { 1.0 } else { 0.0 }) / df;
    // The F test needs at least one predictor kept besides the constant term.
    let (f, f_p) = if k_pred > 0.0 {
        let f = (ss_reg / k_pred) / s2;
        (f, if f.is_nan() { f64::NAN } else { f_sf(f, k_pred, df) })
    } else {
        (f64::NAN, f64::NAN)
    };
    let vif = variance_inflation(x, &fit_c.kept, &coef, intercept_col);
    let nf = n as f64;
    let k = rank as f64 + 1.0;
    Ok(MultiRegFit {
        se,
        t,
        p: pv,
        ci,
        vif,
        r_squared: r2,
        adj_r_squared: adj,
        multiple_r: r2.max(0.0).sqrt(),
        syx: s2.sqrt(),
        ss_residual: rss,
        df,
        f_test: (f, k_pred, df, f_p),
        aicc: nf * (rss / nf).ln() + 2.0 * k + 2.0 * k * (k + 1.0) / (nf - k - 1.0),
        fitted,
        residuals,
        n,
        covariance: (0..p).map(|i| (0..p).map(|j| s2 * xtx_inv[(i, j)]).collect()).collect(),
        coef,
    })
}

/// Column `j` of a matrix.
fn column(m: &Matrix, j: usize) -> Vec<f64> {
    (0..m.rows()).map(|i| m[(i, j)]).collect()
}

/// The values minus their common value ([`common_value`]).
fn centered(v: &[f64]) -> Vec<f64> {
    let c = common_value(v);
    v.iter().map(|x| x - c).collect()
}

/// Estimates and (X'WX)⁻¹ of the original columns from the fit of the centered problem:
/// β = T β′ (plus the center of Y on the constant term) and Cov = T Cov′ Tᵀ, with T the
/// identity except T[ic][j] = −mⱼ for the columns kept.
fn uncentered(
    fit_c: &LeastSquares,
    centers: &[f64],
    y_center: f64,
    intercept_col: Option<usize>,
) -> (Vec<f64>, Matrix) {
    let mut coef = fit_c.coef.clone();
    let mut xtx_inv = fit_c.xtx_inv.clone();
    if let Some(ic) = intercept_col {
        let mut t = Matrix::identity(coef.len());
        for &j in &fit_c.kept {
            if j != ic {
                t[(ic, j)] = -centers[j];
            }
        }
        if coef[ic].is_finite() {
            coef[ic] = y_center + coef[ic]
                - fit_c
                    .kept
                    .iter()
                    .filter(|&&j| j != ic)
                    .map(|&j| centers[j] * fit_c.coef[j])
                    .sum::<f64>();
        }
        xtx_inv = t.mul(&fit_c.xtx_inv).mul(&t.transpose());
    }
    (coef, xtx_inv)
}

/// Variance inflation factors: `VIF_j = 1 / (1 − R²_j) = SS_j / RSS_j`, `R²_j` regressing
/// column `j` (centered) on the other columns kept in the model and a constant (also when the
/// model itself has no intercept). The constant term, a column dropped from the model and a
/// column without variance have no VIF (NaN).
fn variance_inflation(
    x: &Matrix,
    kept: &[usize],
    coef: &[f64],
    intercept_col: Option<usize>,
) -> Vec<f64> {
    let n = x.rows();
    (0..x.cols())
        .map(|j| {
            if Some(j) == intercept_col || !coef[j].is_finite() {
                return f64::NAN;
            }
            let target = centered(&column(x, j));
            let tss: f64 = target.iter().map(|v| v * v).sum();
            if tss == 0.0 {
                return f64::NAN;
            }
            let others: Vec<Vec<f64>> = kept
                .iter()
                .filter(|&&k| k != j && Some(k) != intercept_col)
                .map(|&k| centered(&column(x, k)))
                .collect();
            let rows: Vec<Vec<f64>> = (0..n)
                .map(|i| std::iter::once(1.0).chain(others.iter().map(|o| o[i])).collect())
                .collect();
            // A column that is, with the constant, a linear combination of the others up to
            // the tolerance of the collinearity detection (a residual below 1e-9 of the
            // column) has an infinite VIF: a larger ratio would only measure rounding noise.
            match least_squares(&Matrix::from_rows(&rows), &target, None) {
                Ok(f) if f.rss > 1e-18 * tss => tss / f.rss,
                _ => f64::INFINITY,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_predictors() {
        let rows: Vec<Vec<f64>> = (0..12)
            .map(|i| {
                let a = i as f64;
                let b = ((i * 7) % 5) as f64;
                vec![1.0, a, b]
            })
            .collect();
        let y: Vec<f64> = rows
            .iter()
            .map(|r| 3.0 + 2.0 * r[1] - 1.5 * r[2] + 0.01 * (r[1] * 3.0).sin())
            .collect();
        let fit = multiple_linear(&Matrix::from_rows(&rows), &y, None, Some(0), 0.95).unwrap();
        assert!((fit.coef[1] - 2.0).abs() < 0.01 && (fit.coef[2] + 1.5).abs() < 0.01);
        assert!(fit.r_squared > 0.999);
        assert!(fit.vif[1] >= 1.0 && fit.vif[0].is_nan());
    }

    /// Data given to a quarter, so that adding 1e9 is exact in double precision.
    fn quarter_data() -> Vec<(f64, f64, f64)> {
        (0..15)
            .map(|i| {
                let a = ((i * 7) % 11) as f64;
                let b = ((i * 3) % 5) as f64;
                let noise = (((i * 13) % 7) as f64 - 3.0) * 0.25;
                (a, b, 2.0 + 0.5 * a - 1.25 * b + noise)
            })
            .collect()
    }

    #[test]
    fn offset_values_keep_their_digits() {
        // Y and a predictor near 1e9: the same slopes, standard errors and F as without the
        // offset (the fit used to lose 1e-8 to the rounding of residuals formed near 1e9).
        let data = quarter_data();
        let fit = |off_x: f64, off_y: f64| {
            let rows: Vec<Vec<f64>> =
                data.iter().map(|(a, b, _)| vec![1.0, a + off_x, *b]).collect();
            let y: Vec<f64> = data.iter().map(|(_, _, y)| y + off_y).collect();
            multiple_linear(&Matrix::from_rows(&rows), &y, None, Some(0), 0.95).unwrap()
        };
        let (r, o) = (fit(0.0, 0.0), fit(1e9, 1e9));
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-12 * a.abs().max(b.abs());
        for j in 1..3 {
            assert!(close(o.coef[j], r.coef[j]), "{} {}", o.coef[j], r.coef[j]);
            assert!(close(o.se[j], r.se[j]), "{} {}", o.se[j], r.se[j]);
        }
        assert!(close(o.f_test.0, r.f_test.0) && close(o.ss_residual, r.ss_residual));
        assert!(close(o.r_squared, r.r_squared) && close(o.vif[1], r.vif[1]));
    }

    #[test]
    fn dropped_and_constant_columns() {
        let data = quarter_data();
        let design = |cols: &dyn Fn(f64, f64) -> Vec<f64>| -> Matrix {
            Matrix::from_rows(&data.iter().map(|(a, b, _)| cols(*a, *b)).collect::<Vec<_>>())
        };
        let y: Vec<f64> = data.iter().map(|d| d.2).collect();
        // a + b is removed as collinear: the VIF of a and b are those of the model without it
        // (they were infinite, the removed column taking part in their regressions).
        let with =
            multiple_linear(&design(&|a, b| vec![1.0, a, b, a + b]), &y, None, Some(0), 0.95)
                .unwrap();
        let without =
            multiple_linear(&design(&|a, b| vec![1.0, a, b]), &y, None, Some(0), 0.95).unwrap();
        assert!(with.coef[3].is_nan() && with.vif[3].is_nan());
        for j in 1..3 {
            assert!((with.vif[j] - without.vif[j]).abs() <= 1e-12 * without.vif[j]);
        }
        // Without a constant term: a constant column has no VIF (it was 0); a column that is,
        // with a constant, a combination of another one has an infinite VIF.
        let nc = multiple_linear(&design(&|a, b| vec![a, b, 3.0]), &y, None, None, 0.95).unwrap();
        assert!(nc.vif[2].is_nan() && nc.vif[0].is_finite());
        let comb =
            multiple_linear(&design(&|a, b| vec![a, 10.0 - a, b]), &y, None, None, 0.95).unwrap();
        assert!(comb.vif[0].is_infinite() && comb.vif[1].is_infinite() && comb.vif[2].is_finite());
        // Only the constant term left: R² = 0 and no F test (its P value read 1).
        let one =
            multiple_linear(&design(&|_, _| vec![1.0, 3.0]), &y, None, Some(0), 0.95).unwrap();
        assert_eq!(one.r_squared, 0.0);
        assert_eq!(one.multiple_r, 0.0);
        assert!(one.f_test.0.is_nan() && one.f_test.3.is_nan());
    }
}
