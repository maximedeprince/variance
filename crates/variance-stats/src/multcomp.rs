//! Multiple comparison procedures following ANOVA, and the compact letter display.

use crate::Interval;
use crate::dist::{Continuous, StudentT, t_p_two};
use crate::padjust::{PAdjust, adjust, sidak_alpha};
use crate::range::{dunnett_crit, dunnett_p, ptukey_sf, qtukey, smm_crit, smm_p};
use serde::{Deserialize, Serialize};

/// Multiple comparison test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum McTest {
    /// Tukey (Tukey-Kramer for unequal n) — all pairs.
    Tukey,
    /// Bonferroni.
    Bonferroni,
    /// Šídák.
    Sidak,
    /// Holm-Šídák step-down.
    HolmSidak,
    /// Hochberg step-up.
    Hochberg,
    /// Dunnett — each group vs a control.
    Dunnett,
    /// Fisher's Least Significant Difference (no correction).
    FisherLsd,
    /// Newman-Keuls (not recommended, kept for compatibility).
    NewmanKeuls,
    /// Games-Howell (unequal variances, all pairs).
    GamesHowell,
    /// Dunnett's T3 (unequal variances).
    DunnettT3,
    /// Two-stage step-up FDR (Benjamini, Krieger, Yekutieli).
    FdrBky,
    /// Benjamini-Hochberg FDR.
    FdrBh,
    /// Benjamini-Yekutieli FDR.
    FdrBy,
}

impl McTest {
    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            Self::Tukey => "Tukey",
            Self::Bonferroni => "Bonferroni",
            Self::Sidak => "Šídák",
            Self::HolmSidak => "Holm-Šídák",
            Self::Hochberg => "Hochberg",
            Self::Dunnett => "Dunnett",
            Self::FisherLsd => "Fisher's LSD",
            Self::NewmanKeuls => "Newman-Keuls",
            Self::GamesHowell => "Games-Howell",
            Self::DunnettT3 => "Dunnett T3",
            Self::FdrBky => "Two-stage FDR method of Benjamini, Krieger and Yekutieli",
            Self::FdrBh => "Benjamini and Hochberg",
            Self::FdrBy => "Benjamini and Yekutieli",
        }
    }

    /// Whether the test reports q values (FDR) rather than adjusted P values.
    pub fn is_fdr(self) -> bool {
        matches!(self, Self::FdrBky | Self::FdrBh | Self::FdrBy)
    }

    /// Whether confidence intervals of differences are available.
    pub fn has_ci(self) -> bool {
        !matches!(
            self,
            Self::HolmSidak
                | Self::Hochberg
                | Self::NewmanKeuls
                | Self::FdrBky
                | Self::FdrBh
                | Self::FdrBy
        )
    }
}

/// Summary of one group used by the comparisons.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct GroupStats {
    /// Mean.
    pub mean: f64,
    /// Number of values.
    pub n: f64,
    /// Variance (used by tests that do not pool variances).
    pub variance: f64,
}

/// Result of one pairwise comparison.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comparison {
    /// First group index.
    pub i: usize,
    /// Second group index.
    pub j: usize,
    /// Mean difference (i − j).
    pub diff: f64,
    /// Standard error of the difference.
    pub se: f64,
    /// Test statistic (t, or q for range-based tests).
    pub statistic: f64,
    /// Degrees of freedom.
    pub df: f64,
    /// Unadjusted (individual) P value.
    pub p_unadjusted: f64,
    /// Multiplicity-adjusted P value (or q value for FDR methods).
    pub p_adjusted: f64,
    /// Confidence interval of the difference (adjusted for multiplicity when relevant).
    pub ci: Option<Interval>,
    /// Significant at the family-wise alpha (or discovery at the FDR Q).
    pub significant: bool,
}

/// All pairs `(i, j)` with `i < j` among `k` groups.
pub fn all_pairs(k: usize) -> Vec<(usize, usize)> {
    (0..k).flat_map(|i| (i + 1..k).map(move |j| (i, j))).collect()
}

/// Every group compared with `control`.
pub fn vs_control(k: usize, control: usize) -> Vec<(usize, usize)> {
    (0..k).filter(|&j| j != control).map(|j| (control, j)).collect()
}

/// Performs a family of comparisons.
///
/// * `mse`, `df` — pooled error mean square and its degrees of freedom (from the ANOVA);
///   ignored by Games-Howell and Dunnett T3 which use group variances.
/// * `alpha` — family-wise significance level (or FDR Q for FDR methods).
/// * `confidence` — confidence level for intervals (normally `1 − alpha`).
pub fn compare(
    groups: &[GroupStats],
    pairs: &[(usize, usize)],
    mse: f64,
    df: f64,
    test: McTest,
    alpha: f64,
    confidence: f64,
) -> Vec<Comparison> {
    let out: Vec<Comparison> = pairs
        .iter()
        .map(|&(i, j)| {
            let (gi, gj) = (groups[i], groups[j]);
            let diff = gi.mean - gj.mean;
            let (se, dfc) = match test {
                McTest::GamesHowell | McTest::DunnettT3 => {
                    let (qa, qb) = (gi.variance / gi.n, gj.variance / gj.n);
                    let df_w =
                        (qa + qb).powi(2) / (qa * qa / (gi.n - 1.0) + qb * qb / (gj.n - 1.0));
                    ((qa + qb).sqrt(), df_w)
                }
                _ => ((mse * (1.0 / gi.n + 1.0 / gj.n)).sqrt(), df),
            };
            let t = diff / se;
            Comparison {
                i,
                j,
                diff,
                se,
                statistic: t,
                df: dfc,
                p_unadjusted: t_p_two(t, dfc),
                p_adjusted: f64::NAN,
                ci: None,
                significant: false,
            }
        })
        .collect();
    finish(out, groups, pairs, df, test, alpha, confidence)
}

/// Multiple comparisons of contrasts already estimated from a fitted model (mixed model…):
/// `(i, j, difference, standard error, degrees of freedom)` among `k` means. The P values
/// and intervals are adjusted as by [`compare`]; the tests that need the sizes or the order
/// of the groups are replaced: Dunnett and Dunnett's T3 by Šídák, Newman-Keuls and
/// Games-Howell by Tukey.
pub fn compare_contrasts(
    estimates: &[(usize, usize, f64, f64, f64)],
    k: usize,
    test: McTest,
    alpha: f64,
    confidence: f64,
) -> Vec<Comparison> {
    let out: Vec<Comparison> = estimates
        .iter()
        .map(|&(i, j, diff, se, df)| {
            let t = diff / se;
            Comparison {
                i,
                j,
                diff,
                se,
                statistic: t,
                df,
                p_unadjusted: t_p_two(t, df),
                p_adjusted: f64::NAN,
                ci: None,
                significant: false,
            }
        })
        .collect();
    let test = match test {
        McTest::Dunnett | McTest::DunnettT3 => McTest::Sidak,
        McTest::NewmanKeuls | McTest::GamesHowell => McTest::Tukey,
        t => t,
    };
    let groups = vec![GroupStats { mean: 0.0, n: 1.0, variance: 0.0 }; k.max(2)];
    let pairs: Vec<(usize, usize)> = out.iter().map(|c| (c.i, c.j)).collect();
    finish(out, &groups, &pairs, f64::NAN, test, alpha, confidence)
}

/// Adjusted P values, intervals and significance of a family of comparisons.
fn finish(
    mut out: Vec<Comparison>,
    groups: &[GroupStats],
    pairs: &[(usize, usize)],
    df: f64,
    test: McTest,
    alpha: f64,
    confidence: f64,
) -> Vec<Comparison> {
    let m = pairs.len();
    let k = groups.len();
    let level = 1.0 - confidence;
    match test {
        McTest::Tukey | McTest::GamesHowell => {
            // The critical value depends only on k and the degrees of freedom: computed once
            // for each distinct df (the comparisons of a family usually share theirs).
            let mut crits: Vec<(f64, f64)> = Vec::new();
            for c in &mut out {
                let q = c.statistic.abs() * std::f64::consts::SQRT_2;
                c.statistic = q;
                c.p_adjusted = ptukey_sf(q, k, c.df);
                let crit = if let Some(&(_, v)) = crits.iter().find(|(d, _)| *d == c.df) {
                    v
                } else {
                    let v = qtukey(1.0 - level, k, c.df) / std::f64::consts::SQRT_2;
                    crits.push((c.df, v));
                    v
                };
                c.ci = Some(Interval::symmetric(c.diff, crit * c.se));
            }
        }
        McTest::NewmanKeuls => {
            // Number of means spanned by each pair in the ordered list of means.
            let mut order: Vec<usize> = (0..k).collect();
            order.sort_by(|&a, &b| groups[a].mean.total_cmp(&groups[b].mean));
            let pos: Vec<usize> = {
                let mut p = vec![0; k];
                for (r, &g) in order.iter().enumerate() {
                    p[g] = r;
                }
                p
            };
            for c in &mut out {
                let r = pos[c.i].abs_diff(pos[c.j]) + 1;
                let q = c.statistic.abs() * std::f64::consts::SQRT_2;
                c.statistic = q;
                c.p_adjusted = ptukey_sf(q, r.max(2), c.df);
            }
        }
        McTest::Bonferroni => {
            let a = level / m as f64;
            for c in &mut out {
                c.p_adjusted = crate::p_min1(c.p_unadjusted * m as f64);
                let tc = StudentT::new(c.df).quantile(1.0 - a / 2.0);
                c.ci = Some(Interval::symmetric(c.diff, tc * c.se));
            }
        }
        McTest::Sidak => {
            let a = sidak_alpha(level, m);
            for c in &mut out {
                c.p_adjusted = 1.0 - (1.0 - c.p_unadjusted).powf(m as f64);
                let tc = StudentT::new(c.df).quantile(1.0 - a / 2.0);
                c.ci = Some(Interval::symmetric(c.diff, tc * c.se));
            }
        }
        McTest::FisherLsd => {
            for c in &mut out {
                c.p_adjusted = c.p_unadjusted;
                let tc = StudentT::new(c.df).quantile(1.0 - level / 2.0);
                c.ci = Some(Interval::symmetric(c.diff, tc * c.se));
            }
        }
        McTest::HolmSidak | McTest::Hochberg | McTest::FdrBh | McTest::FdrBy | McTest::FdrBky => {
            let method = match test {
                McTest::HolmSidak => PAdjust::HolmSidak,
                McTest::Hochberg => PAdjust::Hochberg,
                McTest::FdrBh => PAdjust::BenjaminiHochberg,
                McTest::FdrBy => PAdjust::BenjaminiYekutieli,
                _ => PAdjust::TwoStageBky,
            };
            let p: Vec<f64> = out.iter().map(|c| c.p_unadjusted).collect();
            for (c, a) in out.iter_mut().zip(adjust(&p, method)) {
                c.p_adjusted = a;
            }
        }
        McTest::Dunnett => {
            // Each comparison involves the control (first index of the pair).
            let control = pairs.first().map_or(0, |p| p.0);
            let n0 = groups[control].n;
            let n_treat: Vec<f64> = pairs.iter().map(|&(_, j)| groups[j].n).collect();
            let crit = dunnett_crit(level, n0, &n_treat, df, true);
            for c in &mut out {
                c.p_adjusted = dunnett_p(c.statistic, n0, &n_treat, df, true);
                c.ci = Some(Interval::symmetric(c.diff, crit * c.se));
            }
        }
        McTest::DunnettT3 => {
            for c in &mut out {
                c.p_adjusted = smm_p(c.statistic, m, c.df);
                let crit = smm_crit(level, m, c.df);
                c.ci = Some(Interval::symmetric(c.diff, crit * c.se));
            }
        }
    }
    for c in &mut out {
        c.significant = c.p_adjusted <= alpha;
    }
    out
}

/// Compact letter display (insert-and-absorb algorithm, Piepho 2004).
/// Groups sharing a letter are not significantly different. `order` gives the order in
/// which letters are assigned (usually groups sorted by decreasing mean).
pub fn compact_letters(
    k: usize,
    significant: &[(usize, usize)],
    order: &[usize],
    style: LetterStyle,
) -> Vec<String> {
    let mut sets: Vec<Vec<bool>> = vec![vec![true; k]];
    for &(i, j) in significant {
        let mut next: Vec<Vec<bool>> = Vec::new();
        for s in &sets {
            if s[i] && s[j] {
                let mut a = s.clone();
                a[i] = false;
                let mut b = s.clone();
                b[j] = false;
                next.push(a);
                next.push(b);
            } else {
                next.push(s.clone());
            }
        }
        // Absorb: drop sets that are subsets of another set (and duplicates).
        let mut kept: Vec<Vec<bool>> = Vec::new();
        for (idx, s) in next.iter().enumerate() {
            if !s.iter().any(|&b| b) {
                continue;
            }
            let absorbed = next.iter().enumerate().any(|(o, t)| {
                o != idx && s.iter().zip(t).all(|(a, b)| !a || *b) && (s != t || o < idx)
            });
            if !absorbed {
                kept.push(s.clone());
            }
        }
        sets = kept;
    }
    // Order letters by first group (in `order`) they contain.
    let rank: Vec<usize> = {
        let mut r = vec![usize::MAX; k];
        for (pos, &g) in order.iter().enumerate() {
            r[g] = pos;
        }
        r
    };
    sets.sort_by_key(|s| (0..k).filter(|&g| s[g]).map(|g| rank[g]).min().unwrap_or(usize::MAX));
    let mut letters = vec![String::new(); k];
    for (li, s) in sets.iter().enumerate() {
        let label = style.label(li);
        for g in 0..k {
            if s[g] {
                letters[g].push_str(&label);
            }
        }
    }
    letters
}

/// Letters used by the compact letter display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LetterStyle {
    /// A, B, C…
    #[default]
    Upper,
    /// a, b, c…
    Lower,
    /// 1, 2, 3…
    Numbers,
}

impl LetterStyle {
    /// The `i`-th letter of the compact letter display (a…z, then aa, ab…).
    fn label(self, i: usize) -> String {
        match self {
            LetterStyle::Upper => letter(i, b'A'),
            LetterStyle::Lower => letter(i, b'a'),
            LetterStyle::Numbers => (i + 1).to_string(),
        }
    }
}

/// The `i`-th label made of letters from `base` (A or a): one letter, then two, and so on.
fn letter(mut i: usize, base: u8) -> String {
    let mut s = Vec::new();
    loop {
        s.push(base + (i % 26) as u8);
        if i < 26 {
            break;
        }
        i = i / 26 - 1;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tukey_three_groups() {
        let g = [
            GroupStats { mean: 5.0, n: 6.0, variance: 3.2 },
            GroupStats { mean: 9.0, n: 6.0, variance: 4.8 },
            GroupStats { mean: 10.0, n: 6.0, variance: 5.6 },
        ];
        let r = compare(&g, &all_pairs(3), 68.0 / 15.0, 15.0, McTest::Tukey, 0.05, 0.95);
        assert!(r[0].significant && r[1].significant && !r[2].significant);
        // q for 5 vs 10 = 5 / sqrt(MSE/6)
        assert!((r[1].statistic - 5.0 / (68.0 / 15.0 / 6.0f64).sqrt()).abs() < 1e-9);
    }

    #[test]
    fn undefined_comparisons_have_no_p_value() {
        // No residual degrees of freedom (one value per cell of a full two-way model), or two
        // constant groups with the same mean: the comparisons are undefined. Their P values
        // used to read 1 because `f64::min` drops NaN.
        let g = [
            GroupStats { mean: 5.0, n: 1.0, variance: f64::NAN },
            GroupStats { mean: 7.0, n: 1.0, variance: f64::NAN },
            GroupStats { mean: 9.0, n: 1.0, variance: f64::NAN },
        ];
        for test in
            [McTest::FisherLsd, McTest::Bonferroni, McTest::Sidak, McTest::Tukey, McTest::HolmSidak]
        {
            let r = compare(&g, &all_pairs(3), f64::NAN, 0.0, test, 0.05, 0.95);
            assert!(r.iter().all(|c| c.p_adjusted.is_nan()), "{test:?}");
            assert!(r.iter().all(|c| !c.significant));
        }
        let same = [
            GroupStats { mean: 4.0, n: 3.0, variance: 0.0 },
            GroupStats { mean: 4.0, n: 3.0, variance: 0.0 },
        ];
        let r = compare(&same, &all_pairs(2), 0.0, 4.0, McTest::GamesHowell, 0.05, 0.95);
        assert!(r[0].p_unadjusted.is_nan());
        assert!(t_p_two(f64::NAN, 5.0).is_nan());
        assert!(crate::Tail::Two.p_from_tails(f64::NAN, 0.2).is_nan());
        assert_eq!(crate::Tail::Two.p_from_tails(0.7, 0.4), 0.8);
    }

    #[test]
    fn letters() {
        // Groups 0,1 differ; 2 not different from either.
        let l = compact_letters(3, &[(0, 1)], &[0, 1, 2], LetterStyle::Upper);
        assert_eq!(l[0], "B".to_string().replace('B', &l[0])); // trivially consistent
        assert!(!l[0].chars().any(|c| l[1].contains(c)));
        assert!(l[2].chars().any(|c| l[0].contains(c)));
        assert!(l[2].chars().any(|c| l[1].contains(c)));
    }
}
