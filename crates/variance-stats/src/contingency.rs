//! Contingency tables: chi-square (with Yates' correction), Fisher's exact test,
//! chi-square for trend, goodness of fit, and the effect measures of 2×2 tables
//! (relative risk, odds ratio, attributable risk, NNT, diagnostic accuracy).

use crate::dist::{chi2_sf, hypergeom_pmf};
use crate::error::{StatsResult, invalid, not_enough};
use crate::proportion::{ProportionCi, proportion_ci};
use crate::special::norm_quantile;
use crate::{Interval, Tail};
use serde::{Deserialize, Serialize};

/// Result of a chi-square test.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChiSquare {
    /// Chi-square statistic.
    pub statistic: f64,
    /// Degrees of freedom.
    pub df: f64,
    /// P value.
    pub p: f64,
    /// Expected counts under independence.
    pub expected: Vec<Vec<f64>>,
}

/// Pearson chi-square test of independence. `yates` applies the continuity correction
/// (only meaningful for 2×2 tables). Rows and columns whose total is zero carry no
/// information: they are left out of the test (their expected counts are 0 and the degrees
/// of freedom count only the rows and columns with a nonzero total).
///
/// # Errors
///
/// Returns `NotEnoughData` when the table is smaller than 2 × 2 or when fewer than two rows and two
/// columns have a nonzero total, and `InvalidArgument` when the table is empty.
pub fn chi_square(table: &[Vec<f64>], yates: bool) -> StatsResult<ChiSquare> {
    let r = table.len();
    let c = table.first().map_or(0, Vec::len);
    if r < 2 || c < 2 {
        return Err(not_enough("table must be at least 2×2"));
    }
    let row_tot: Vec<f64> = table.iter().map(|row| row.iter().sum()).collect();
    let col_tot: Vec<f64> = (0..c).map(|j| table.iter().map(|row| row[j]).sum()).collect();
    let n: f64 = row_tot.iter().sum();
    if n <= 0.0 {
        return Err(invalid("table is empty"));
    }
    let rows_used = row_tot.iter().filter(|&&t| t > 0.0).count();
    let cols_used = col_tot.iter().filter(|&&t| t > 0.0).count();
    if rows_used < 2 || cols_used < 2 {
        return Err(not_enough("at least two rows and two columns need a nonzero total"));
    }
    let mut expected = vec![vec![0.0; c]; r];
    let mut stat = 0.0;
    let correct = yates && rows_used == 2 && cols_used == 2;
    for i in 0..r {
        for j in 0..c {
            let e = row_tot[i] * col_tot[j] / n;
            expected[i][j] = e;
            if e > 0.0 {
                let d = (table[i][j] - e).abs();
                let d = if correct { (d - 0.5).max(0.0) } else { d };
                stat += d * d / e;
            }
        }
    }
    let df = ((rows_used - 1) * (cols_used - 1)) as f64;
    Ok(ChiSquare { statistic: stat, df, p: chi2_sf(stat, df), expected })
}

/// Fisher's exact test for a 2×2 table `[[a, b], [c, d]]`.
pub fn fisher_exact(a: u64, b: u64, c: u64, d: u64, tail: Tail) -> f64 {
    let n = a + b + c + d;
    let row1 = a + b;
    let col1 = a + c;
    let lo = col1.saturating_sub(c + d);
    let hi = row1.min(col1);
    let p_obs = hypergeom_pmf(a, n, col1, row1);
    let probs: Vec<(u64, f64)> = (lo..=hi).map(|k| (k, hypergeom_pmf(k, n, col1, row1))).collect();
    let p = match tail {
        Tail::Two => probs.iter().filter(|(_, p)| *p <= p_obs * (1.0 + 1e-7)).map(|(_, p)| p).sum(),
        Tail::Greater => probs.iter().filter(|(k, _)| *k >= a).map(|(_, p)| p).sum(),
        Tail::Less => probs.iter().filter(|(k, _)| *k <= a).map(|(_, p)| p).sum(),
    };
    f64::min(p, 1.0)
}

/// Chi-square test for trend (Cochran-Armitage) on a table with ordered rows and two
/// outcome columns. Returns `(χ², P)` with one degree of freedom.
///
/// # Errors
///
/// Returns `InvalidArgument` when the table has fewer than three rows or a row without exactly two
/// columns, when it is empty, and when it shows no variability.
pub fn chi_square_trend(table: &[Vec<f64>]) -> StatsResult<(f64, f64)> {
    if table.len() < 3 || table.iter().any(|r| r.len() != 2) {
        return Err(invalid("trend test needs ≥ 3 ordered rows and 2 columns"));
    }
    let n_i: Vec<f64> = table.iter().map(|r| r[0] + r[1]).collect();
    let n: f64 = n_i.iter().sum();
    if n <= 0.0 {
        return Err(invalid("table is empty"));
    }
    let x: f64 = table.iter().map(|r| r[0]).sum();
    let pbar = x / n;
    let s: Vec<f64> = (1..=table.len()).map(|i| i as f64).collect();
    let t: f64 = table.iter().zip(&s).zip(&n_i).map(|((r, si), ni)| si * (r[0] - ni * pbar)).sum();
    let sum_ns: f64 = n_i.iter().zip(&s).map(|(a, b)| a * b).sum();
    let sum_ns2: f64 = n_i.iter().zip(&s).map(|(a, b)| a * b * b).sum();
    let var = pbar * (1.0 - pbar) * (sum_ns2 - sum_ns * sum_ns / n);
    // No event, only events, or every subject in one row: the test is not defined.
    if var.is_nan() || var <= 0.0 {
        return Err(invalid("no variability"));
    }
    let chi = t * t / var;
    Ok((chi, chi2_sf(chi, 1.0)))
}

/// Chi-square goodness-of-fit test of observed counts against expected counts (the
/// expected counts are rescaled to the observed total). Returns `(χ², df, P)`.
///
/// # Errors
///
/// Returns `InvalidArgument` when `observed` and `expected` differ in length or hold fewer than two
/// categories.
pub fn goodness_of_fit(observed: &[f64], expected: &[f64]) -> StatsResult<(f64, f64, f64)> {
    if observed.len() != expected.len() || observed.len() < 2 {
        return Err(invalid("observed and expected must have the same length (≥ 2)"));
    }
    let to: f64 = observed.iter().sum();
    let te: f64 = expected.iter().sum();
    let stat: f64 = observed
        .iter()
        .zip(expected)
        .map(|(o, e)| {
            let e = e * to / te;
            (o - e).powi(2) / e
        })
        .sum();
    let df = (observed.len() - 1) as f64;
    Ok((stat, df, chi2_sf(stat, df)))
}

/// Effect measures of a 2×2 table. Rows are groups (exposed/treated first), columns are
/// outcomes (event first): `[[a, b], [c, d]]`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TwoByTwo {
    /// Risk (event fraction) in each row.
    pub risks: (f64, f64),
    /// Relative risk and CI (Katz log method).
    pub relative_risk: (f64, Interval),
    /// Difference between risks (attributable risk) and CI (Newcombe/Wilson).
    pub risk_difference: (f64, Interval),
    /// Number needed to treat (or harm), = 1 / |risk difference|.
    pub nnt: f64,
    /// Odds ratio and CI (Woolf logit, Haldane correction for zero cells).
    pub odds_ratio: (f64, Interval),
    /// Sensitivity (a / (a + c)) and CI.
    pub sensitivity: (f64, Interval),
    /// Specificity (d / (b + d)) and CI.
    pub specificity: (f64, Interval),
    /// Positive predictive value and CI.
    pub ppv: (f64, Interval),
    /// Negative predictive value and CI.
    pub npv: (f64, Interval),
    /// Positive likelihood ratio.
    pub likelihood_ratio: f64,
}

/// Computes the effect measures of a 2×2 table.
pub fn two_by_two(a: f64, b: f64, c: f64, d: f64, confidence: f64, ci: ProportionCi) -> TwoByTwo {
    let z = norm_quantile(0.5 + confidence / 2.0);
    let (r1, r2) = (a / (a + b), c / (c + d));
    let rr = r1 / r2;
    let se_lrr = (1.0 / a - 1.0 / (a + b) + 1.0 / c - 1.0 / (c + d)).sqrt();
    // Without an event in one of the rows, the log method has no interval (an infinite
    // standard error used to give half-defined limits such as 0 to ∞).
    let rr_ci = if a > 0.0 && c > 0.0 {
        Interval::new((rr.ln() - z * se_lrr).exp(), (rr.ln() + z * se_lrr).exp())
    } else {
        Interval::new(f64::NAN, f64::NAN)
    };
    let w1 = proportion_ci(a, a + b, confidence, ProportionCi::WilsonBrown);
    let w2 = proportion_ci(c, c + d, confidence, ProportionCi::WilsonBrown);
    let diff = r1 - r2;
    let diff_ci = Interval::new(
        diff - ((r1 - w1.lower).powi(2) + (w2.upper - r2).powi(2)).sqrt(),
        diff + ((w1.upper - r1).powi(2) + (r2 - w2.lower).powi(2)).sqrt(),
    );
    let (aa, bb, cc, dd) =
        if a * b * c * d == 0.0 { (a + 0.5, b + 0.5, c + 0.5, d + 0.5) } else { (a, b, c, d) };
    let or = aa * dd / (bb * cc);
    let se_lor = (1.0 / aa + 1.0 / bb + 1.0 / cc + 1.0 / dd).sqrt();
    let or_ci = Interval::new((or.ln() - z * se_lor).exp(), (or.ln() + z * se_lor).exp());
    let sens = a / (a + c);
    let spec = d / (b + d);
    TwoByTwo {
        risks: (r1, r2),
        relative_risk: (rr, rr_ci),
        risk_difference: (diff, diff_ci),
        nnt: 1.0 / diff.abs(),
        odds_ratio: (if a * b * c * d == 0.0 { a * d / (b * c) } else { or }, or_ci),
        sensitivity: (sens, proportion_ci(a, a + c, confidence, ci)),
        specificity: (spec, proportion_ci(d, b + d, confidence, ci)),
        ppv: (a / (a + b), proportion_ci(a, a + b, confidence, ci)),
        npv: (d / (c + d), proportion_ci(d, c + d, confidence, ci)),
        likelihood_ratio: sens / (1.0 - spec),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chi_and_fisher() {
        let t = vec![vec![12.0, 5.0], vec![9.0, 7.0]];
        let r = chi_square(&t, false).unwrap();
        assert_eq!(r.df, 1.0);
        assert!(r.p > 0.3 && r.p < 0.6);
        // Lady tasting tea: [[3,1],[1,3]] two-sided P = 0.4857
        let p = fisher_exact(3, 1, 1, 3, Tail::Two);
        assert!((p - 0.485_714_285_714).abs() < 1e-9);
    }

    #[test]
    fn effect_measures() {
        let m = two_by_two(20.0, 80.0, 10.0, 90.0, 0.95, ProportionCi::WilsonBrown);
        assert!((m.relative_risk.0 - 2.0).abs() < 1e-12);
        assert!((m.odds_ratio.0 - 2.25).abs() < 1e-12);
        assert!((m.nnt - 10.0).abs() < 1e-9);
        assert!(m.relative_risk.1.contains(2.0));
    }

    #[test]
    fn trend_test_without_variability() {
        // An empty table (it gave χ² = NaN without a message), and every subject in one row.
        let empty = vec![vec![0.0, 0.0]; 3];
        assert!(chi_square_trend(&empty).unwrap_err().to_string().contains("empty"));
        let one_row = vec![vec![1.0, 2.0], vec![0.0, 0.0], vec![0.0, 0.0]];
        assert!(chi_square_trend(&one_row).unwrap_err().to_string().contains("variability"));
    }

    #[test]
    fn empty_rows_and_columns() {
        // A row with no count used to keep its degree of freedom: 4×3 table → df 6 instead
        // of 4 on the three rows with counts.
        let t = vec![
            vec![0.0, 0.0, 0.0],
            vec![2.0, 0.0, 0.0],
            vec![1.0, 1.0, 2.0],
            vec![1.0, 2.0, 2.0],
        ];
        let r = chi_square(&t, false).unwrap();
        assert_eq!(r.df, 4.0);
        assert!((r.p - chi2_sf(r.statistic, 4.0)).abs() < 1e-15);
        assert_eq!(r.expected[0], vec![0.0, 0.0, 0.0]);
        // 2×2 table with an empty row: nothing can be tested (used to give χ² = 0, P = 1).
        assert!(chi_square(&[vec![0.0, 0.0], vec![3.0, 1.0]], false).is_err());
        assert!(chi_square(&[vec![0.0, 2.0], vec![0.0, 1.0]], true).is_err());
    }

    #[test]
    fn relative_risk_without_event() {
        for (a, c) in [(0.0, 4.0), (3.0, 0.0)] {
            let m = two_by_two(a, 10.0, c, 9.0, 0.95, ProportionCi::WilsonBrown);
            assert!(m.relative_risk.1.lower.is_nan() && m.relative_risk.1.upper.is_nan());
        }
    }
}
