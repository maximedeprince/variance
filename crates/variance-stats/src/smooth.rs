//! Curve processing: Savitzky-Golay smoothing, derivatives, cumulative integrals, area
//! under the curve with peak detection, cubic splines (natural, Akima, least-squares
//! regression splines) and LOWESS.

use crate::error::{StatsResult, invalid, not_enough};
use crate::linalg::{Matrix, least_squares};
use serde::{Deserialize, Serialize};

/// Savitzky-Golay smoothing of equally spaced values with `half` neighbours on each side
/// and a local polynomial of order `order` (0, 2, 4 or 6 are usual choices).
pub fn savitzky_golay(y: &[f64], half: usize, order: usize) -> Vec<f64> {
    let x: Vec<f64> = (0..y.len()).map(|i| i as f64).collect();
    savitzky_golay_xy(&x, y, half, order)
}

/// Savitzky-Golay smoothing at the X of the points (sorted by X): for each point, a
/// polynomial of order `order` is fitted by least squares to the point and its `half`
/// neighbours on each side, as a function of X, and evaluated at the X of the point. With
/// equally spaced X this is the classical filter; with unequal spacing the distances
/// between the points are taken into account.
pub fn savitzky_golay_xy(x: &[f64], y: &[f64], half: usize, order: usize) -> Vec<f64> {
    let n = y.len().min(x.len());
    if n == 0 || half == 0 {
        return y.to_vec();
    }
    (0..n)
        .map(|i| {
            let lo = i.saturating_sub(half);
            let hi = (i + half).min(n - 1);
            // As many distinct X as the polynomial needs (repeated X count once).
            let mut xs: Vec<f64> = x[lo..=hi].to_vec();
            xs.sort_by(f64::total_cmp);
            xs.dedup();
            let ord = order.min(xs.len().saturating_sub(1));
            // X offsets in mean spacings of the window, for a well-conditioned fit.
            let step = if hi > lo { (x[hi] - x[lo]) / (hi - lo) as f64 } else { 0.0 };
            let step = if step.is_finite() && step > 0.0 { step } else { 1.0 };
            let rows: Vec<Vec<f64>> = (lo..=hi)
                .map(|k| {
                    let t = (x[k] - x[i]) / step;
                    (0..=ord).map(|p| t.powi(p as i32)).collect()
                })
                .collect();
            let ys: Vec<f64> = (lo..=hi).map(|k| y[k]).collect();
            least_squares(&Matrix::from_rows(&rows), &ys, None)
                .map_or(y[i], |f| if f.coef[0].is_finite() { f.coef[0] } else { y[i] })
        })
        .collect()
}

/// First derivative by central differences (one-sided at the ends).
pub fn derivative(x: &[f64], y: &[f64]) -> Vec<f64> {
    let n = x.len();
    if n < 2 {
        return vec![f64::NAN; n];
    }
    (0..n)
        .map(|i| {
            let (a, b) = if i == 0 {
                (0, 1)
            } else if i == n - 1 {
                (n - 2, n - 1)
            } else {
                (i - 1, i + 1)
            };
            (y[b] - y[a]) / (x[b] - x[a])
        })
        .collect()
}

/// Cumulative integral by the trapezoid rule, starting at `y0`.
pub fn cumulative_integral(x: &[f64], y: &[f64], y0: f64) -> Vec<f64> {
    let mut out = Vec::with_capacity(x.len());
    let mut acc = y0;
    for i in 0..x.len() {
        if i > 0 {
            acc += 0.5 * (x[i] - x[i - 1]) * (y[i] + y[i - 1]);
        }
        out.push(acc);
    }
    out
}

/// A peak found by the area-under-curve analysis.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Peak {
    /// First X of the peak region.
    pub x_start: f64,
    /// Last X of the peak region.
    pub x_end: f64,
    /// X at the peak maximum.
    pub x_peak: f64,
    /// Height above the baseline at the maximum.
    pub height: f64,
    /// Area of the peak.
    pub area: f64,
    /// Whether the peak is below the baseline.
    pub below: bool,
}

/// Result of the area-under-curve analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AucResult {
    /// Total area (net, positive minus negative).
    pub total_area: f64,
    /// Total positive area.
    pub positive_area: f64,
    /// Total negative area (absolute value).
    pub negative_area: f64,
    /// Detected peaks.
    pub peaks: Vec<Peak>,
}

/// Area under the curve relative to a horizontal `baseline`. Peaks lower than
/// `min_height_fraction` of the largest peak or spanning fewer than `min_points` points
/// are ignored; peaks below the baseline are reported when `include_below`.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than two points.
pub fn area_under_curve(
    x: &[f64],
    y: &[f64],
    baseline: f64,
    min_height_fraction: f64,
    min_points: usize,
    include_below: bool,
) -> StatsResult<AucResult> {
    let n = x.len();
    if n < 2 || n != y.len() {
        return Err(not_enough("at least two points are needed"));
    }
    let mut pos = 0.0;
    let mut neg = 0.0;
    let mut peaks = Vec::new();
    let mut cur: Option<(usize, bool, f64)> = None; // (start, below, area)
    let flush = |start: usize, end: usize, below: bool, area: f64, peaks: &mut Vec<Peak>| {
        let (mut imax, mut hmax) = (start, 0.0_f64);
        for k in start..=end {
            let h = if below { baseline - y[k] } else { y[k] - baseline };
            if h > hmax {
                hmax = h;
                imax = k;
            }
        }
        if end + 1 - start >= min_points.max(1) {
            peaks.push(Peak {
                x_start: x[start],
                x_end: x[end],
                x_peak: x[imax],
                height: hmax,
                area,
                below,
            });
        }
    };
    for i in 0..n - 1 {
        let (a, b) = (y[i] - baseline, y[i + 1] - baseline);
        let dx = x[i + 1] - x[i];
        // Split the segment where it crosses the baseline.
        let segs: Vec<(f64, bool)> = if a * b < 0.0 {
            let t = a / (a - b);
            vec![(0.5 * a * t * dx, a < 0.0), (0.5 * b * (1.0 - t) * dx, b < 0.0)]
        } else {
            vec![(0.5 * (a + b) * dx, a + b < 0.0)]
        };
        for (k, (area, below)) in segs.into_iter().enumerate() {
            if below {
                neg += -area;
            } else {
                pos += area;
            }
            match cur {
                Some((s, bl, ar)) if bl == below => cur = Some((s, bl, ar + area.abs())),
                Some((s, bl, ar)) => {
                    flush(s, i, bl, ar, &mut peaks);
                    cur = Some((if k == 1 { i + 1 } else { i }, below, area.abs()));
                }
                None => cur = Some((i, below, area.abs())),
            }
        }
    }
    if let Some((s, bl, ar)) = cur {
        flush(s, n - 1, bl, ar, &mut peaks);
    }
    // Threshold relative to the largest of the peaks that can be listed.
    let hmax =
        peaks.iter().filter(|p| include_below || !p.below).map(|p| p.height).fold(0.0, f64::max);
    peaks.retain(|p| {
        p.height > 0.0 && p.height >= min_height_fraction * hmax && (include_below || !p.below)
    });
    Ok(AucResult { total_area: pos - neg, positive_area: pos, negative_area: neg, peaks })
}

/// Natural cubic spline through the points (x strictly increasing).
#[derive(Debug, Clone)]
pub struct CubicSpline {
    x: Vec<f64>,
    y: Vec<f64>,
    m: Vec<f64>, // second derivatives
}

impl CubicSpline {
    /// Builds the natural spline.
    ///
    /// # Errors
    ///
    /// Returns `NotEnoughData` with fewer than two points, and `InvalidArgument` when the X values
    /// are not strictly increasing.
    pub fn natural(x: &[f64], y: &[f64]) -> StatsResult<Self> {
        let n = x.len();
        if n < 2 || n != y.len() {
            return Err(not_enough("a spline needs at least two points"));
        }
        if x.windows(2).any(|w| w[1] <= w[0]) {
            return Err(invalid("X values must be strictly increasing"));
        }
        let mut m = vec![0.0; n];
        if n > 2 {
            let mut a = vec![0.0; n];
            let mut b = vec![0.0; n];
            let mut c = vec![0.0; n];
            let mut d = vec![0.0; n];
            for i in 1..n - 1 {
                let h0 = x[i] - x[i - 1];
                let h1 = x[i + 1] - x[i];
                a[i] = h0;
                b[i] = 2.0 * (h0 + h1);
                c[i] = h1;
                d[i] = 6.0 * ((y[i + 1] - y[i]) / h1 - (y[i] - y[i - 1]) / h0);
            }
            // Thomas algorithm on rows 1..n-2.
            for i in 2..n - 1 {
                let w = a[i] / b[i - 1];
                b[i] -= w * c[i - 1];
                d[i] -= w * d[i - 1];
            }
            m[n - 2] = d[n - 2] / b[n - 2];
            for i in (1..n - 2).rev() {
                m[i] = (d[i] - c[i] * m[i + 1]) / b[i];
            }
        }
        Ok(Self { x: x.to_vec(), y: y.to_vec(), m })
    }

    /// Evaluates the spline (linear extrapolation outside the data range).
    pub fn eval(&self, t: f64) -> f64 {
        let n = self.x.len();
        let i = match self.x.partition_point(|&v| v <= t) {
            0 => 0,
            k if k >= n => n - 2,
            k => k - 1,
        };
        let (x0, x1) = (self.x[i], self.x[i + 1]);
        let h = x1 - x0;
        let a = (x1 - t) / h;
        let b = (t - x0) / h;
        a * self.y[i]
            + b * self.y[i + 1]
            + ((a * a * a - a) * self.m[i] + (b * b * b - b) * self.m[i + 1]) * h * h / 6.0
    }
}

/// Akima spline interpolation (less prone to overshoot than cubic splines).
///
/// # Errors
///
/// Returns `InvalidArgument` when the X values are not strictly increasing.
pub fn akima(x: &[f64], y: &[f64], at: &[f64]) -> StatsResult<Vec<f64>> {
    let n = x.len();
    if n < 3 {
        return Ok(at.iter().map(|&t| linear_interp(x, y, t)).collect());
    }
    if x.windows(2).any(|w| w[1] <= w[0]) {
        return Err(invalid("X values must be strictly increasing"));
    }
    let mut s: Vec<f64> = (0..n - 1).map(|i| (y[i + 1] - y[i]) / (x[i + 1] - x[i])).collect();
    // Extend slopes at both ends.
    let s0 = 2.0 * s[0] - s[1];
    let sm1 = 2.0 * s0 - s[0];
    let sn = 2.0 * s[n - 2] - s[n - 3];
    let sn1 = 2.0 * sn - s[n - 2];
    s.insert(0, s0);
    s.insert(0, sm1);
    s.push(sn);
    s.push(sn1);
    let t: Vec<f64> = (0..n)
        .map(|i| {
            let (m1, m2, m3, m4) = (s[i], s[i + 1], s[i + 2], s[i + 3]);
            let w1 = (m4 - m3).abs();
            let w2 = (m2 - m1).abs();
            if w1 + w2 < 1e-300 { 0.5 * (m2 + m3) } else { (w1 * m2 + w2 * m3) / (w1 + w2) }
        })
        .collect();
    Ok(at
        .iter()
        .map(|&v| {
            let i = match x.partition_point(|&q| q <= v) {
                0 => 0,
                k if k >= n => n - 2,
                k => k - 1,
            };
            let h = x[i + 1] - x[i];
            let d = (y[i + 1] - y[i]) / h;
            let u = v - x[i];
            let c2 = (3.0 * d - 2.0 * t[i] - t[i + 1]) / h;
            let c3 = (t[i] + t[i + 1] - 2.0 * d) / (h * h);
            y[i] + t[i] * u + c2 * u * u + c3 * u * u * u
        })
        .collect())
}

/// Linear interpolation (with linear extrapolation) in sorted data.
pub fn linear_interp(x: &[f64], y: &[f64], t: f64) -> f64 {
    let n = x.len();
    if n == 0 {
        return f64::NAN;
    }
    if n == 1 {
        return y[0];
    }
    let i = match x.partition_point(|&v| v <= t) {
        0 => 0,
        k if k >= n => n - 2,
        k => k - 1,
    };
    let (x0, x1) = (x[i], x[i + 1]);
    if x1 == x0 { y[i] } else { y[i] + (y[i + 1] - y[i]) * (t - x0) / (x1 - x0) }
}

/// Gap, as a fraction of the range of X, under which two X values or knots are the same.
const SAME_X: f64 = 1e-9;

/// Least-squares cubic regression spline with interior knots placed at quantiles of X.
///
/// The fit uses the cubic B-splines of X brought to 0–1. The powers of X describe the same
/// curve, but they become collinear far from zero (days since 1900) or with very uneven X values.
#[derive(Debug, Clone)]
pub struct RegressionSpline {
    /// Smallest X value.
    origin: f64,
    /// Range of the X values.
    range: f64,
    /// Degree of the pieces: 3, or less with fewer than four distinct X values.
    degree: usize,
    /// Knots from 0 to 1, each end repeated `degree + 1` times.
    knots: Vec<f64>,
    /// One coefficient per B-spline.
    coef: Vec<f64>,
}

impl RegressionSpline {
    /// Fits the spline. Knots that coincide count as one, and a knot at an end of the range is
    /// left out. When the X values are too few to determine the curve with the others, the
    /// outermost are left out: the largest, then the smallest, and so on.
    ///
    /// # Errors
    ///
    /// Returns `NotEnoughData` with too few points for the number of knots, and the errors of
    /// [`least_squares`](crate::linalg::least_squares).
    pub fn fit(x: &[f64], y: &[f64], knots: usize) -> StatsResult<Self> {
        if x.len() < knots + 4 {
            return Err(not_enough("too few points for this number of knots"));
        }
        let mut sorted = x.to_vec();
        sorted.sort_by(f64::total_cmp);
        let origin = sorted[0];
        let range = sorted[sorted.len() - 1] - origin;
        let range = if range > 0.0 { range } else { 1.0 };
        for v in &mut sorted {
            *v = (*v - origin) / range;
        }
        let mut distinct = vec![sorted[0]];
        distinct.extend(sorted.windows(2).filter(|w| w[1] - w[0] > SAME_X).map(|w| w[1]));
        let degree = (distinct.len() - 1).min(3);
        let mut inner: Vec<f64> = Vec::new();
        for k in (1..=knots).filter(|_| degree == 3) {
            let knot = crate::descriptive::percentile(&sorted, k as f64 / (knots + 1) as f64);
            if knot - inner.last().unwrap_or(&0.0) > SAME_X && 1.0 - knot > SAME_X {
                inner.push(knot);
            }
        }
        let ends = degree + 1;
        let knots = [vec![0.0; ends], inner, vec![1.0; ends]].concat();
        let mut spline = Self { origin, range, degree, knots, coef: Vec::new() };
        let mut largest = true;
        while !spline.is_determined_by(&distinct) {
            let out = if largest { spline.knots.len() - ends - 1 } else { ends };
            spline.knots.remove(out);
            largest = !largest;
        }
        let rows: Vec<Vec<f64>> = x.iter().map(|&v| spline.basis(v)).collect();
        let fit = least_squares(&Matrix::from_rows(&rows), y, None)?;
        spline.coef = fit.coef.iter().map(|c| if c.is_finite() { *c } else { 0.0 }).collect();
        Ok(spline)
    }

    /// Number of interior knots used, at most the number asked for.
    pub fn knot_count(&self) -> usize {
        self.knots.len() - 2 * (self.degree + 1)
    }

    /// Whether the sorted `distinct` X values (brought to 0–1) determine the curve: each
    /// B-spline needs an X value of its own where it is not zero (Schoenberg-Whitney
    /// conditions). At the ends of the range, only the first and the last are not zero.
    fn is_determined_by(&self, distinct: &[f64]) -> bool {
        let last = self.knots.len() - self.degree - 2;
        let mut values = distinct.iter();
        (0..=last).all(|j| {
            let (from, to) = (self.knots[j], self.knots[j + self.degree + 1]);
            values
                .find(|&&v| j == 0 || v > from + SAME_X)
                .is_some_and(|&v| j == last || v < to - SAME_X)
        })
    }

    /// Values of all the B-splines at `x` (recurrence of Cox and de Boor).
    fn basis(&self, x: f64) -> Vec<f64> {
        let v = (x - self.origin) / self.range;
        let (p, knots) = (self.degree, &self.knots);
        let count = knots.len() - p - 1;
        let span = p + knots[p + 1..count].partition_point(|&t| t <= v);
        // The degree + 1 B-splines that are not zero between the knots `span` and `span + 1`.
        let mut local = [1.0, 0.0, 0.0, 0.0];
        for j in 1..=p {
            let mut saved = 0.0;
            for r in 0..j {
                let (left, right) = (v - knots[span + 1 + r - j], knots[span + 1 + r] - v);
                let shared = local[r] / (right + left);
                local[r] = saved + right * shared;
                saved = left * shared;
            }
            local[j] = saved;
        }
        let mut all = vec![0.0; count];
        all[span - p..=span].copy_from_slice(&local[..=p]);
        all
    }

    /// Evaluates the spline.
    pub fn eval(&self, x: f64) -> f64 {
        self.basis(x).iter().zip(&self.coef).map(|(b, c)| b * c).sum()
    }
}

/// LOWESS smoother (Cleveland 1979) with smoothing fraction `frac` and `iterations`
/// robustness steps. Returns smoothed Y at each X (data must be sorted by X).
pub fn lowess(x: &[f64], y: &[f64], frac: f64, iterations: usize) -> Vec<f64> {
    let n = x.len();
    if n < 3 {
        return y.to_vec();
    }
    let (y_min, y_max) =
        y.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| (a.min(v), b.max(v)));
    let y_scale = (y_max - y_min).max(y_max.abs().max(y_min.abs())).max(1.0);
    let r = ((frac * n as f64).ceil() as usize).clamp(2, n);
    let mut robust = vec![1.0; n];
    let mut fitted = vec![0.0; n];
    for it in 0..=iterations {
        for i in 0..n {
            let d: Vec<f64> = x.iter().map(|v| (v - x[i]).abs()).collect();
            let mut ds = d.clone();
            ds.sort_by(f64::total_cmp);
            let h = ds[r - 1].max(1e-300);
            let (mut sw, mut swx, mut swy, mut swxx, mut swxy) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for j in 0..n {
                let u = d[j] / h;
                let w = if u < 1.0 { (1.0 - u * u * u).powi(3) * robust[j] } else { 0.0 };
                if w == 0.0 {
                    continue;
                }
                // Center local coordinates at (x[i], y[i]) to prevent cancellation on offset data.
                let dx = x[j] - x[i];
                let dy = y[j] - y[i];
                sw += w;
                swx += w * dx;
                swy += w * dy;
                swxx += w * dx * dx;
                swxy += w * dx * dy;
            }
            let den = sw * swxx - swx * swx;
            fitted[i] = if den.abs() > 1e-12 * sw * swxx.max(1e-300) {
                let b = (sw * swxy - swx * swy) / den;
                let a = (swy - b * swx) / sw;
                y[i] + a
            } else if sw > 0.0 {
                y[i] + swy / sw
            } else {
                y[i]
            };
        }
        if it == iterations {
            break;
        }
        let res: Vec<f64> = y.iter().zip(&fitted).map(|(a, b)| (a - b).abs()).collect();
        let mut sorted_res = res.clone();
        sorted_res.sort_by(f64::total_cmp);
        let s = sorted_res[n / 2];
        // When the median residual is at machine-precision noise (e.g. exact local fits),
        // dividing rounding noise by rounding noise would arbitrarily drop points.
        if s <= 1e-12 * y_scale {
            break;
        }
        for (w, e) in robust.iter_mut().zip(&res) {
            let u = *e / (6.0 * s);
            *w = if u < 1.0 { (1.0 - u * u).powi(2) } else { 0.0 };
        }
    }
    fitted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spline_interpolates() {
        let x = [0.0, 1.0, 2.0, 3.0];
        let y = [0.0, 1.0, 0.0, 1.0];
        let s = CubicSpline::natural(&x, &y).unwrap();
        for (a, b) in x.iter().zip(&y) {
            assert!((s.eval(*a) - b).abs() < 1e-12);
        }
        let ak = akima(&x, &y, &x).unwrap();
        assert!(ak.iter().zip(&y).all(|(a, b)| (a - b).abs() < 1e-12));
    }

    #[test]
    fn auc_triangle() {
        let r = area_under_curve(&[0.0, 1.0, 2.0], &[0.0, 2.0, 0.0], 0.0, 0.0, 1, false).unwrap();
        assert!((r.total_area - 2.0).abs() < 1e-12);
        assert_eq!(r.peaks.len(), 1);
        assert_eq!(r.peaks[0].x_peak, 1.0);
    }

    #[test]
    fn smoothing_and_calculus() {
        let x: Vec<f64> = (0..21).map(|i| i as f64 * 0.1).collect();
        let y: Vec<f64> = x.iter().map(|v| v * v).collect();
        let d = derivative(&x, &y);
        assert!((d[10] - 2.0).abs() < 1e-9);
        let integ = cumulative_integral(&x, &y, 0.0);
        assert!((integ[20] - 8.0 / 3.0).abs() < 0.01);
        let sg = savitzky_golay(&y, 3, 2);
        assert!((sg[10] - y[10]).abs() < 1e-9);
        // Unequally spaced X: a parabola is kept exactly only when the X are used.
        let xu = [0.0, 0.1, 0.3, 0.35, 0.8, 1.0, 1.7, 1.75, 2.6];
        let yu: Vec<f64> = xu.iter().map(|v| v * v).collect();
        let sgx = savitzky_golay_xy(&xu, &yu, 2, 2);
        assert!(sgx.iter().zip(&yu).all(|(a, b)| (a - b).abs() < 1e-9));
        assert!((savitzky_golay(&yu, 2, 2)[4] - yu[4]).abs() > 1e-3);
        let lw = lowess(&x, &y, 0.5, 2);
        assert!((lw[10] - y[10]).abs() < 0.05);
        let rs = RegressionSpline::fit(&x, &y, 3).unwrap();
        assert!((rs.eval(1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn lowess_stops_robustness_when_median_residual_is_rounding_noise() {
        // Nine unequally spaced points with frac = 0.33 (r = 3): local 2-point fits leave
        // rounding-noise residuals; robustness weights must not drop an endpoint.
        let x = [0.32, 1.37, 2.54, 3.94, 5.96, 7.57, 9.17, 10.45, 13.30];
        let y = [17.82, 16.64, 14.34, 8.51, 2.11, 0.58, 1.68, 2.03, -0.07];
        let sm = lowess(&x, &y, 0.33, 3);
        assert!((sm[8] - y[8]).abs() < 1e-12, "endpoint must not be dropped: {}", sm[8]);
    }

    #[test]
    fn regression_spline_matches_exact_values() {
        // Computed with 60 digits; the powers of X only gave 9 correct digits.
        let x = [0.0, 0.0, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0];
        let y = [
            6.5696592, 3.0738896, 4.7346111, 5.003595, 3.9318635, 4.6823031, 2.8503278, 6.0585498,
            3.9975581, 1.9556382, 0.46957213,
        ];
        let spline = RegressionSpline::fit(&x, &y, 4).unwrap();
        for (i, exact) in [
            (1.0, 0.017_785_932_998_565_228),
            (2.0, 1.441_026_088_731_243_4),
            (3.0, 3.140_956_855_838_721_8),
        ] {
            let value = spline.eval(5.0 * i / 24.0);
            assert!((value - exact).abs() < 1e-12, "{value} instead of {exact}");
        }
    }

    #[test]
    fn regression_spline_ignores_the_origin_and_the_unit_of_x() {
        // Forty days, as numbers of days and as dates of a spreadsheet, then in seconds.
        let days: Vec<f64> = (0..40).map(f64::from).collect();
        let y: Vec<f64> = days.iter().map(|d| 50.0 + 20.0 * (d / 4.0).sin() + d % 3.0).collect();
        let spline = RegressionSpline::fit(&days, &y, 4).unwrap();
        for (origin, unit) in [(46_000.0, 1.0), (1_767_225_600.0, 86_400.0), (0.0, 1e-9)] {
            let x: Vec<f64> = days.iter().map(|d| origin + unit * d).collect();
            let moved = RegressionSpline::fit(&x, &y, 4).unwrap();
            for d in 0..=78 {
                let d = f64::from(d) / 2.0;
                let gap = (moved.eval(origin + unit * d) - spline.eval(d)).abs();
                assert!(gap < 1e-9, "origin {origin}, unit {unit}, day {d}: {gap}");
            }
        }
    }

    #[test]
    fn regression_spline_leaves_out_the_knots_that_the_data_cannot_support() {
        // Replicates at a few X values: the curve goes through the means, without oscillating.
        let fit = |values: &[f64], replicates: usize, knots: usize| {
            let (mut x, mut y) = (Vec::new(), Vec::new());
            for v in values {
                let u = v / values[values.len() - 1];
                for r in 0..replicates {
                    x.push(*v);
                    y.push(100.0 * u * (2.0 - u) + (r % 3) as f64 - 1.0);
                }
            }
            let spline = RegressionSpline::fit(&x, &y, knots).unwrap();
            for v in values {
                let u = v / values[values.len() - 1];
                assert!((spline.eval(*v) - 100.0 * u * (2.0 - u)).abs() < 1e-10, "{v}");
            }
            let curve =
                (0..=200).map(|i| spline.eval(values[values.len() - 1] * f64::from(i) / 200.0));
            assert!(curve.clone().all(|v| (-1.0..=101.0).contains(&v)), "{values:?}");
            (spline.degree, spline.knot_count())
        };
        assert_eq!(fit(&[0.0, 1.0, 2.0, 3.0, 4.0], 3, 4), (3, 1));
        assert_eq!(fit(&[0.0, 1.0, 2.0, 3.0], 3, 4), (3, 0));
        assert_eq!(fit(&[0.0, 1.0, 5.0], 3, 4), (2, 0));
        assert_eq!(fit(&[0.0, 1.0], 3, 2), (1, 0));
        // Nine days, six animals, eight knots: the curve used to reach ten billion.
        let days = [0.0, 3.0, 7.0, 10.0, 14.0, 17.0, 21.0, 24.0, 28.0];
        assert_eq!(fit(&days, 6, 8), (3, 5));
        // All X equal: the mean.
        let mean = RegressionSpline::fit(&[7.0; 5], &[1.0, 2.0, 3.0, 4.0, 5.0], 1).unwrap();
        assert!((mean.eval(7.0) - 3.0).abs() < 1e-14 && mean.knot_count() == 0);
    }
}
