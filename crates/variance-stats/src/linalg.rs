//! Small dense linear-algebra toolkit (row-major `f64` matrices).
//!
//! Only what the statistical procedures need: products, Cholesky and LU solves,
//! inversion, Householder QR least squares with rank detection and the symmetric
//! eigen-decomposition (cyclic Jacobi).

use crate::error::{StatsError, StatsResult};
use std::ops::{Index, IndexMut};

/// Dense row-major matrix.
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    rows: usize,
    cols: usize,
    data: Vec<f64>,
}

impl Matrix {
    /// Zero matrix.
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self { rows, cols, data: vec![0.0; rows * cols] }
    }

    /// Identity matrix.
    pub fn identity(n: usize) -> Self {
        let mut m = Self::zeros(n, n);
        for i in 0..n {
            m[(i, i)] = 1.0;
        }
        m
    }

    /// Builds a matrix from row vectors (all rows must have the same length).
    ///
    /// # Panics
    ///
    /// Panics when the rows do not all have the same length.
    pub fn from_rows(rows: &[Vec<f64>]) -> Self {
        let r = rows.len();
        let c = rows.first().map_or(0, Vec::len);
        let mut data = Vec::with_capacity(r * c);
        for row in rows {
            assert_eq!(row.len(), c, "ragged rows");
            data.extend_from_slice(row);
        }
        Self { rows: r, cols: c, data }
    }

    /// Number of rows.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Number of columns.
    pub fn cols(&self) -> usize {
        self.cols
    }

    /// Row `i` as a slice.
    pub fn row(&self, i: usize) -> &[f64] {
        &self.data[i * self.cols..(i + 1) * self.cols]
    }

    /// Column `j` as a vector.
    pub fn col(&self, j: usize) -> Vec<f64> {
        (0..self.rows).map(|i| self[(i, j)]).collect()
    }

    /// Transposed copy.
    #[must_use]
    pub fn transpose(&self) -> Matrix {
        let mut t = Matrix::zeros(self.cols, self.rows);
        for i in 0..self.rows {
            for j in 0..self.cols {
                t[(j, i)] = self[(i, j)];
            }
        }
        t
    }

    /// Matrix product.
    ///
    /// # Panics
    ///
    /// Panics when the number of columns of `self` differs from the number of rows of `other`.
    #[must_use]
    pub fn mul(&self, other: &Matrix) -> Matrix {
        assert_eq!(self.cols, other.rows, "dimension mismatch");
        let mut out = Matrix::zeros(self.rows, other.cols);
        for i in 0..self.rows {
            for k in 0..self.cols {
                let a = self[(i, k)];
                if a == 0.0 {
                    continue;
                }
                for j in 0..other.cols {
                    out[(i, j)] += a * other[(k, j)];
                }
            }
        }
        out
    }

    /// `Aᵀ A` (Gram matrix).
    #[must_use]
    pub fn gram(&self) -> Matrix {
        let mut g = Matrix::zeros(self.cols, self.cols);
        for r in 0..self.rows {
            let row = self.row(r);
            for i in 0..self.cols {
                let a = row[i];
                if a == 0.0 {
                    continue;
                }
                for j in i..self.cols {
                    g[(i, j)] += a * row[j];
                }
            }
        }
        for i in 0..self.cols {
            for j in 0..i {
                g[(i, j)] = g[(j, i)];
            }
        }
        g
    }

    /// `Aᵀ v`.
    ///
    /// # Panics
    ///
    /// Panics when `v` does not hold one value per row.
    pub fn t_mul_vec(&self, v: &[f64]) -> Vec<f64> {
        assert_eq!(self.rows, v.len());
        let mut out = vec![0.0; self.cols];
        for r in 0..self.rows {
            let row = self.row(r);
            for j in 0..self.cols {
                out[j] += row[j] * v[r];
            }
        }
        out
    }

    /// Diagonal entries.
    pub fn diag(&self) -> Vec<f64> {
        (0..self.rows.min(self.cols)).map(|i| self[(i, i)]).collect()
    }

    /// Cholesky factor `L` (lower triangular) of a symmetric positive-definite matrix.
    ///
    /// # Errors
    ///
    /// Returns `Singular` when the matrix is not positive definite.
    pub fn cholesky(&self) -> StatsResult<Matrix> {
        let n = self.rows;
        let mut l = Matrix::zeros(n, n);
        for i in 0..n {
            for j in 0..=i {
                let mut sum = self[(i, j)];
                for k in 0..j {
                    sum -= l[(i, k)] * l[(j, k)];
                }
                if i == j {
                    if sum <= 0.0 || !sum.is_finite() {
                        return Err(StatsError::Singular("matrix not positive definite".into()));
                    }
                    l[(i, i)] = sum.sqrt();
                } else {
                    l[(i, j)] = sum / l[(j, j)];
                }
            }
        }
        Ok(l)
    }

    /// Solves `A x = b` for symmetric positive-definite `A` via Cholesky.
    ///
    /// # Errors
    ///
    /// Returns `Singular` when the matrix is not positive definite.
    pub fn solve_spd(&self, b: &[f64]) -> StatsResult<Vec<f64>> {
        let l = self.cholesky()?;
        let n = self.rows;
        let mut y = vec![0.0; n];
        for i in 0..n {
            let mut s = b[i];
            for k in 0..i {
                s -= l[(i, k)] * y[k];
            }
            y[i] = s / l[(i, i)];
        }
        let mut x = vec![0.0; n];
        for i in (0..n).rev() {
            let mut s = y[i];
            for k in i + 1..n {
                s -= l[(k, i)] * x[k];
            }
            x[i] = s / l[(i, i)];
        }
        Ok(x)
    }

    /// LU decomposition with partial pivoting. Returns (LU, permutation, sign).
    fn lu(&self) -> StatsResult<(Matrix, Vec<usize>, f64)> {
        let n = self.rows;
        assert_eq!(n, self.cols, "LU needs a square matrix");
        let mut a = self.clone();
        let mut perm: Vec<usize> = (0..n).collect();
        let mut sign = 1.0;
        let scale = self.data.iter().fold(0.0_f64, |m, v| m.max(v.abs())).max(1e-300);
        for k in 0..n {
            let (mut p, mut max) = (k, a[(k, k)].abs());
            for i in k + 1..n {
                if a[(i, k)].abs() > max {
                    max = a[(i, k)].abs();
                    p = i;
                }
            }
            if max <= 1e-13 * scale {
                return Err(StatsError::Singular("matrix is singular".into()));
            }
            if p != k {
                for j in 0..n {
                    let tmp = a[(k, j)];
                    a[(k, j)] = a[(p, j)];
                    a[(p, j)] = tmp;
                }
                perm.swap(k, p);
                sign = -sign;
            }
            for i in k + 1..n {
                let f = a[(i, k)] / a[(k, k)];
                a[(i, k)] = f;
                for j in k + 1..n {
                    a[(i, j)] -= f * a[(k, j)];
                }
            }
        }
        Ok((a, perm, sign))
    }

    /// Solves `A x = b` for a general square matrix.
    ///
    /// # Errors
    ///
    /// Returns `Singular` when the matrix is singular.
    pub fn solve(&self, b: &[f64]) -> StatsResult<Vec<f64>> {
        let (lu, perm, _) = self.lu()?;
        Ok(lu_solve(&lu, &perm, b))
    }

    /// Inverse of a square matrix.
    ///
    /// # Errors
    ///
    /// Returns `Singular` when the matrix is singular.
    pub fn inverse(&self) -> StatsResult<Matrix> {
        let n = self.rows;
        let (lu, perm, _) = self.lu()?;
        let mut inv = Matrix::zeros(n, n);
        let mut e = vec![0.0; n];
        for j in 0..n {
            e.fill(0.0);
            e[j] = 1.0;
            let x = lu_solve(&lu, &perm, &e);
            for i in 0..n {
                inv[(i, j)] = x[i];
            }
        }
        Ok(inv)
    }

    /// Determinant.
    pub fn determinant(&self) -> f64 {
        match self.lu() {
            Ok((lu, _, sign)) => sign * lu.diag().iter().product::<f64>(),
            Err(_) => 0.0,
        }
    }

    /// Inverse of a symmetric positive semi-definite matrix, falling back to a
    /// pseudo-inverse (via eigen-decomposition) when it is singular.
    #[must_use]
    pub fn sym_pinv(&self) -> Matrix {
        // A singular matrix can pass the Cholesky factorization with a pivot that is only a
        // rounding error (e.g. 5e-9 for [[a, −a], [−a, a]]), whose inverse is meaningless:
        // such a factorization is treated as singular.
        let cholesky = self.cholesky().ok().filter(|l| {
            let d: Vec<f64> = l.diag().iter().map(|v| v * v).collect();
            let max = d.iter().fold(0.0_f64, |m, v| m.max(*v));
            d.iter().all(|v| *v > max * 1e-12 * self.rows as f64)
        });
        if let Some(l) = cholesky {
            let n = self.rows;
            // inv(L) then inv(A) = inv(L)ᵀ inv(L)
            let mut li = Matrix::zeros(n, n);
            for j in 0..n {
                li[(j, j)] = 1.0 / l[(j, j)];
                for i in j + 1..n {
                    let mut s = 0.0;
                    for k in j..i {
                        s -= l[(i, k)] * li[(k, j)];
                    }
                    li[(i, j)] = s / l[(i, i)];
                }
            }
            return li.transpose().mul(&li);
        }
        let eig = self.sym_eigen();
        let n = self.rows;
        let tol = eig.values.iter().fold(0.0_f64, |m, v| m.max(v.abs())) * 1e-12 * n as f64;
        let mut out = Matrix::zeros(n, n);
        for (k, &lam) in eig.values.iter().enumerate() {
            if lam.abs() <= tol {
                continue;
            }
            for i in 0..n {
                for j in 0..n {
                    out[(i, j)] += eig.vectors[(i, k)] * eig.vectors[(j, k)] / lam;
                }
            }
        }
        out
    }

    /// Eigen-decomposition of a symmetric matrix by the cyclic Jacobi method.
    /// Eigenvalues are sorted in decreasing order; eigenvectors are the columns of
    /// `vectors`, normalised and oriented so that their largest component is positive.
    pub fn sym_eigen(&self) -> SymEigen {
        let n = self.rows;
        let mut a = self.clone();
        let mut v = Matrix::identity(n);
        for _sweep in 0..100 {
            let off: f64 = (0..n)
                .flat_map(|i| (0..n).filter(move |&j| j != i).map(move |j| (i, j)))
                .map(|(i, j)| a[(i, j)] * a[(i, j)])
                .sum();
            if off < 1e-28 {
                break;
            }
            for p in 0..n {
                for q in p + 1..n {
                    let apq = a[(p, q)];
                    if apq.abs() < 1e-300 {
                        continue;
                    }
                    let theta = (a[(q, q)] - a[(p, p)]) / (2.0 * apq);
                    let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                    let t = if theta == 0.0 { 1.0 } else { t };
                    let c = 1.0 / (t * t + 1.0).sqrt();
                    let s = t * c;
                    for k in 0..n {
                        let akp = a[(k, p)];
                        let akq = a[(k, q)];
                        a[(k, p)] = c * akp - s * akq;
                        a[(k, q)] = s * akp + c * akq;
                    }
                    for k in 0..n {
                        let apk = a[(p, k)];
                        let aqk = a[(q, k)];
                        a[(p, k)] = c * apk - s * aqk;
                        a[(q, k)] = s * apk + c * aqk;
                    }
                    for k in 0..n {
                        let vkp = v[(k, p)];
                        let vkq = v[(k, q)];
                        v[(k, p)] = c * vkp - s * vkq;
                        v[(k, q)] = s * vkp + c * vkq;
                    }
                }
            }
        }
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&i, &j| {
            a[(j, j)].partial_cmp(&a[(i, i)]).unwrap_or(std::cmp::Ordering::Equal)
        });
        let values: Vec<f64> = order.iter().map(|&i| a[(i, i)]).collect();
        let mut vectors = Matrix::zeros(n, n);
        for (new, &old) in order.iter().enumerate() {
            let col: Vec<f64> = (0..n).map(|k| v[(k, old)]).collect();
            // The largest coordinate (in absolute value) is made positive; among coordinates
            // equal to it within 1e-9 (two standardized variables: ±0.7071 both), the first
            // one, so that rounding noise does not choose the sign.
            let big = col.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
            let imax = col.iter().position(|x| x.abs() >= big * (1.0 - 1e-9)).unwrap_or(0);
            let sign = if col[imax] < 0.0 { -1.0 } else { 1.0 };
            for k in 0..n {
                vectors[(k, new)] = sign * col[k];
            }
        }
        SymEigen { values, vectors }
    }
}

/// Solves `A x = b` from the LU factors of `A` and its row permutation.
fn lu_solve(lu: &Matrix, perm: &[usize], b: &[f64]) -> Vec<f64> {
    let n = lu.rows;
    let mut y: Vec<f64> = perm.iter().map(|&p| b[p]).collect();
    for i in 0..n {
        for k in 0..i {
            y[i] -= lu[(i, k)] * y[k];
        }
    }
    for i in (0..n).rev() {
        for k in i + 1..n {
            y[i] -= lu[(i, k)] * y[k];
        }
        y[i] /= lu[(i, i)];
    }
    y
}

impl Index<(usize, usize)> for Matrix {
    type Output = f64;
    fn index(&self, (i, j): (usize, usize)) -> &f64 {
        &self.data[i * self.cols + j]
    }
}

impl IndexMut<(usize, usize)> for Matrix {
    fn index_mut(&mut self, (i, j): (usize, usize)) -> &mut f64 {
        &mut self.data[i * self.cols + j]
    }
}

/// Result of a symmetric eigen-decomposition.
#[derive(Debug, Clone)]
pub struct SymEigen {
    /// Eigenvalues in decreasing order.
    pub values: Vec<f64>,
    /// Eigenvectors stored as columns.
    pub vectors: Matrix,
}

/// Ordinary least-squares solution computed with a Householder QR decomposition.
#[derive(Debug, Clone)]
pub struct LeastSquares {
    /// Coefficients (NaN for columns dropped because of collinearity).
    pub coef: Vec<f64>,
    /// Fitted values.
    pub fitted: Vec<f64>,
    /// Residuals.
    pub residuals: Vec<f64>,
    /// Residual sum of squares.
    pub rss: f64,
    /// Numerical rank of the design matrix.
    pub rank: usize,
    /// `(XᵀX)⁻¹` restricted to the estimable columns (zeros elsewhere).
    pub xtx_inv: Matrix,
    /// Indices of columns kept in the fit.
    pub kept: Vec<usize>,
}

/// Solves `min ‖W^{1/2}(y − Xb)‖²`. `weights` may be `None` for unweighted fits.
///
/// # Errors
///
/// Returns `NotEnoughData` without observations, and `Singular` when the columns kept are still
/// rank deficient.
pub fn least_squares(x: &Matrix, y: &[f64], weights: Option<&[f64]>) -> StatsResult<LeastSquares> {
    let n = x.rows();
    let p = x.cols();
    if n == 0 {
        return Err(StatsError::NotEnoughData("no observations".into()));
    }
    // Apply weights.
    let mut a = x.clone();
    let mut b = y.to_vec();
    if let Some(w) = weights {
        for i in 0..n {
            let sw = w[i].max(0.0).sqrt();
            for j in 0..p {
                a[(i, j)] *= sw;
            }
            b[i] *= sw;
        }
    }
    // Detect collinear columns greedily (Gram-Schmidt style on normalised columns).
    let mut kept: Vec<usize> = Vec::new();
    let mut basis: Vec<Vec<f64>> = Vec::new();
    for j in 0..p {
        let mut v = a.col(j);
        let norm0 = v.iter().map(|t| t * t).sum::<f64>().sqrt();
        if norm0 == 0.0 {
            continue;
        }
        for q in &basis {
            let d: f64 = v.iter().zip(q).map(|(s, t)| s * t).sum();
            v.iter_mut().zip(q).for_each(|(s, t)| *s -= d * t);
        }
        let norm = v.iter().map(|t| t * t).sum::<f64>().sqrt();
        if norm > 1e-9 * norm0 {
            for t in &mut v {
                *t /= norm;
            }
            basis.push(v);
            kept.push(j);
        }
    }
    let r = kept.len();
    let mut sub = Matrix::zeros(n, r);
    for (jj, &j) in kept.iter().enumerate() {
        for i in 0..n {
            sub[(i, jj)] = a[(i, j)];
        }
    }
    let (coef_sub, xtx_inv_sub) = qr_solve(&sub, &b)?;
    let mut coef = vec![f64::NAN; p];
    let mut xtx_inv = Matrix::zeros(p, p);
    for (ii, &i) in kept.iter().enumerate() {
        coef[i] = coef_sub[ii];
        for (jj, &j) in kept.iter().enumerate() {
            xtx_inv[(i, j)] = xtx_inv_sub[(ii, jj)];
        }
    }
    let fitted: Vec<f64> =
        (0..n).map(|i| kept.iter().map(|&j| x[(i, j)] * coef[j]).sum::<f64>()).collect();
    let residuals: Vec<f64> = y.iter().zip(&fitted).map(|(a, b)| a - b).collect();
    let rss = match weights {
        Some(w) => residuals.iter().zip(w).map(|(e, w)| w * e * e).sum(),
        None => residuals.iter().map(|e| e * e).sum(),
    };
    Ok(LeastSquares { coef, fitted, residuals, rss, rank: r, xtx_inv, kept })
}

/// Householder QR solve of a full-column-rank system; returns (coefficients, (RᵀR)⁻¹).
pub(crate) fn qr_solve(a: &Matrix, b: &[f64]) -> StatsResult<(Vec<f64>, Matrix)> {
    let n = a.rows();
    let p = a.cols();
    let mut r = a.clone();
    let mut qtb = b.to_vec();
    for k in 0..p {
        let norm: f64 = (k..n).map(|i| r[(i, k)] * r[(i, k)]).sum::<f64>().sqrt();
        if norm == 0.0 {
            return Err(StatsError::Singular("rank deficient design".into()));
        }
        let alpha = if r[(k, k)] > 0.0 { -norm } else { norm };
        let mut v: Vec<f64> = (k..n).map(|i| r[(i, k)]).collect();
        v[0] -= alpha;
        let vnorm2: f64 = v.iter().map(|t| t * t).sum();
        if vnorm2 > 0.0 {
            for j in k..p {
                let d: f64 = (k..n).map(|i| v[i - k] * r[(i, j)]).sum::<f64>() * 2.0 / vnorm2;
                for i in k..n {
                    r[(i, j)] -= d * v[i - k];
                }
            }
            let d: f64 = (k..n).map(|i| v[i - k] * qtb[i]).sum::<f64>() * 2.0 / vnorm2;
            for i in k..n {
                qtb[i] -= d * v[i - k];
            }
        }
    }
    // Back substitution.
    let mut coef = vec![0.0; p];
    for i in (0..p).rev() {
        let mut s = qtb[i];
        for j in i + 1..p {
            s -= r[(i, j)] * coef[j];
        }
        coef[i] = s / r[(i, i)];
    }
    // (RᵀR)⁻¹ = R⁻¹ R⁻ᵀ
    let mut rinv = Matrix::zeros(p, p);
    for j in 0..p {
        rinv[(j, j)] = 1.0 / r[(j, j)];
        for i in (0..j).rev() {
            let mut s = 0.0;
            for k in i + 1..=j {
                s += r[(i, k)] * rinv[(k, j)];
            }
            rinv[(i, j)] = -s / r[(i, i)];
        }
    }
    let xtx_inv = rinv.mul(&rinv.transpose());
    Ok((coef, xtx_inv))
}

/// Mean of a slice (NaN when empty).
pub fn mean(v: &[f64]) -> f64 {
    if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 }
}

/// Dot product.
pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_and_solve() {
        let a = Matrix::from_rows(&[vec![4.0, 1.0], vec![2.0, 3.0]]);
        let inv = a.inverse().unwrap();
        let id = a.mul(&inv);
        assert!((id[(0, 0)] - 1.0).abs() < 1e-12 && id[(0, 1)].abs() < 1e-12);
        let x = a.solve(&[1.0, 2.0]).unwrap();
        assert!((x[0] - 0.1).abs() < 1e-12 && (x[1] - 0.6).abs() < 1e-12);
        assert!((a.determinant() - 10.0).abs() < 1e-12);
    }

    #[test]
    fn eigen() {
        let a = Matrix::from_rows(&[vec![2.0, 1.0], vec![1.0, 2.0]]);
        let e = a.sym_eigen();
        assert!((e.values[0] - 3.0).abs() < 1e-12 && (e.values[1] - 1.0).abs() < 1e-12);
    }

    #[test]
    fn ols_line() {
        let x =
            Matrix::from_rows(&[vec![1.0, 1.0], vec![1.0, 2.0], vec![1.0, 3.0], vec![1.0, 4.0]]);
        let y = [3.0, 5.0, 7.0, 9.0];
        let fit = least_squares(&x, &y, None).unwrap();
        assert!((fit.coef[0] - 1.0).abs() < 1e-12 && (fit.coef[1] - 2.0).abs() < 1e-12);
        assert!(fit.rss < 1e-20);
    }

    #[test]
    fn ols_collinear() {
        let x = Matrix::from_rows(&[
            vec![1.0, 1.0, 2.0],
            vec![1.0, 2.0, 4.0],
            vec![1.0, 3.0, 6.0],
            vec![1.0, 5.0, 10.0],
        ]);
        let fit = least_squares(&x, &[1.0, 2.0, 3.0, 5.0], None).unwrap();
        assert_eq!(fit.rank, 2);
        assert!(fit.coef[2].is_nan());
    }
}
