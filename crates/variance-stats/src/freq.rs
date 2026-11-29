//! Frequency distributions (histograms) and "nice" number helpers.

use crate::descriptive::{percentile, sorted};
use serde::{Deserialize, Serialize};

/// Rounds `x` to a "nice" value of the form {1, 2, 2.5, 5} × 10ⁿ.
pub fn nice_number(x: f64, round: bool) -> f64 {
    if x <= 0.0 || !x.is_finite() {
        return 1.0;
    }
    let exp = x.log10().floor();
    let f = x / 10f64.powf(exp);
    let nf = if round {
        if f < 1.5 {
            1.0
        } else if f < 2.25 {
            2.0
        } else if f < 3.5 {
            2.5
        } else if f < 7.5 {
            5.0
        } else {
            10.0
        }
    } else if f <= 1.0 {
        1.0
    } else if f <= 2.0 {
        2.0
    } else if f <= 2.5 {
        2.5
    } else if f <= 5.0 {
        5.0
    } else {
        10.0
    };
    nf * 10f64.powf(exp)
}

/// Automatic bin width (Freedman-Diaconis rule rounded to a nice number; falls back to
/// Sturges when the interquartile range is zero).
pub fn auto_bin_width(data: &[f64]) -> f64 {
    let s = sorted(data);
    let n = s.len();
    if n < 2 {
        return 1.0;
    }
    let iqr = percentile(&s, 0.75) - percentile(&s, 0.25);
    let range = s[n - 1] - s[0];
    let w =
        if iqr > 0.0 { 2.0 * iqr / (n as f64).cbrt() } else { range / ((n as f64).log2() + 1.0) };
    if w > 0.0 { nice_number(w, true) } else { 1.0 }
}

/// What to tabulate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FreqOutput {
    /// Counts.
    #[default]
    Counts,
    /// Relative frequencies (fractions).
    Fractions,
    /// Relative frequencies (percentages).
    Percentages,
}

/// One bin.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Bin {
    /// Bin center.
    pub center: f64,
    /// Lower limit (inclusive).
    pub lower: f64,
    /// Upper limit (exclusive, except for the last bin).
    pub upper: f64,
    /// Number of values.
    pub count: f64,
}

/// Frequency distribution with bins of width `width` whose first center is
/// `first_center` (automatically chosen when `None`).
pub fn frequency_distribution(data: &[f64], width: f64, first_center: Option<f64>) -> Vec<Bin> {
    let s = sorted(data);
    if s.is_empty() || width <= 0.0 {
        return Vec::new();
    }
    let first = first_center.unwrap_or_else(|| (s[0] / width).round() * width);
    let start = first - width / 2.0;
    let last = s[s.len() - 1];
    // Position of a value in bin widths from the first lower limit; a value within rounding
    // errors of a limit is on that limit (0.3 with limits every 0.1 is not 2.9999…).
    let position = |v: f64| {
        let f = (v - start) / width;
        let r = f.round();
        if (f - r).abs() <= 1e-9 * r.abs().max(1.0) { r } else { f }
    };
    let n_bins = (position(last).floor() as usize + 1).min(100_000);
    let mut bins: Vec<Bin> = (0..n_bins)
        .map(|i| {
            let lower = start + i as f64 * width;
            Bin { center: lower + width / 2.0, lower, upper: lower + width, count: 0.0 }
        })
        .collect();
    for v in s {
        let f = position(v);
        if f < 0.0 {
            continue;
        }
        let i = (f.floor() as usize).min(n_bins - 1);
        bins[i].count += 1.0;
    }
    bins
}

/// Converts counts to the requested output, optionally cumulative.
pub fn transform_counts(counts: &[f64], output: FreqOutput, cumulative: bool) -> Vec<f64> {
    let total: f64 = counts.iter().sum();
    let mut acc = 0.0;
    counts
        .iter()
        .map(|&c| {
            let v = if cumulative {
                acc += c;
                acc
            } else {
                c
            };
            match output {
                FreqOutput::Counts => v,
                FreqOutput::Fractions => v / total,
                FreqOutput::Percentages => 100.0 * v / total,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn histogram() {
        let d = [1.0, 1.2, 1.9, 2.1, 2.2, 3.7];
        let b = frequency_distribution(&d, 1.0, Some(1.0));
        assert_eq!(b.len(), 4);
        assert_eq!(b[0].count, 2.0); // [0.5, 1.5)
        assert_eq!(b[1].count, 3.0); // [1.5, 2.5)
        assert_eq!(b[3].count, 1.0);
        let cum = transform_counts(&[1.0, 2.0, 1.0], FreqOutput::Percentages, true);
        assert_eq!(cum, vec![25.0, 75.0, 100.0]);
        assert_eq!(nice_number(0.37, true), 0.5);
        // A value on a limit goes to the bin it opens, despite binary rounding (0.3 / 0.1
        // is 2.9999… in floating point).
        let b = frequency_distribution(&[0.05, 0.3, 0.7], 0.1, Some(0.05));
        assert_eq!(b[3].count, 1.0); // [0.3, 0.4)
        assert_eq!(b[2].count, 0.0);
        assert_eq!(b.last().map(|b| b.count), Some(1.0)); // [0.7, 0.8)
    }
}
