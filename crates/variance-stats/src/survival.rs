//! Survival analysis: Kaplan-Meier estimator, log-rank (Mantel-Cox), Gehan-Breslow-
//! Wilcoxon and log-rank trend tests, hazard ratios and number-at-risk tables.

use crate::Interval;
use crate::dist::chi2_sf;
use crate::error::{StatsResult, invalid, not_enough};
use crate::linalg::Matrix;
use crate::special::norm_quantile;
use serde::{Deserialize, Serialize};

/// One subject: time to event or censoring.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SurvivalObs {
    /// Elapsed time.
    pub time: f64,
    /// `true` when the event (death) happened, `false` when censored.
    pub event: bool,
}

/// One step of a Kaplan-Meier curve (at a distinct time with at least one event or
/// censoring).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct KmStep {
    /// Time.
    pub time: f64,
    /// Subjects at risk just before `time`.
    pub at_risk: usize,
    /// Events at `time`.
    pub events: usize,
    /// Censored at `time`.
    pub censored: usize,
    /// Survival fraction just after `time`.
    pub survival: f64,
    /// Greenwood standard error of the survival fraction.
    pub se: f64,
    /// Lower confidence limit (log-log transform).
    pub lower: f64,
    /// Upper confidence limit (log-log transform).
    pub upper: f64,
}

/// Kaplan-Meier estimate of one group.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KaplanMeier {
    /// Steps in increasing time order.
    pub steps: Vec<KmStep>,
    /// Number of subjects.
    pub n: usize,
    /// Number of events.
    pub n_events: usize,
    /// Median survival (`None` = undefined, the curve never reaches 50 %).
    pub median: Option<f64>,
    /// Confidence interval of the median (bounds may be undefined).
    pub median_ci: (Option<f64>, Option<f64>),
}

impl KaplanMeier {
    /// Survival fraction at time `t` (right-continuous step function).
    pub fn survival_at(&self, t: f64) -> f64 {
        self.steps.iter().take_while(|s| s.time <= t).last().map_or(1.0, |s| s.survival)
    }
}

/// Computes the Kaplan-Meier curve with Greenwood standard errors and log-log
/// confidence intervals.
///
/// # Errors
///
/// Returns `NotEnoughData` without subjects, and `InvalidArgument` when a time is negative.
pub fn kaplan_meier(obs: &[SurvivalObs], confidence: f64) -> StatsResult<KaplanMeier> {
    let mut data: Vec<SurvivalObs> = obs.iter().copied().filter(|o| o.time.is_finite()).collect();
    if data.is_empty() {
        return Err(not_enough("no subjects"));
    }
    if data.iter().any(|o| o.time < 0.0) {
        return Err(invalid("survival times cannot be negative"));
    }
    data.sort_by(|a, b| a.time.total_cmp(&b.time));
    let z = norm_quantile(0.5 + confidence / 2.0);
    let n = data.len();
    let mut at_risk = n;
    let mut s = 1.0;
    let mut greenwood = 0.0;
    let mut steps = Vec::new();
    let mut i = 0;
    while i < n {
        let t = data[i].time;
        let mut d = 0;
        let mut c = 0;
        while i < n && data[i].time == t {
            if data[i].event {
                d += 1;
            } else {
                c += 1;
            }
            i += 1;
        }
        if d > 0 {
            s *= 1.0 - d as f64 / at_risk as f64;
            if at_risk > d {
                greenwood += d as f64 / (at_risk as f64 * (at_risk - d) as f64);
            }
        }
        let se = s * greenwood.sqrt();
        let (lower, upper) = if s > 0.0 && s < 1.0 {
            let se_ll = greenwood.sqrt() / s.ln().abs();
            (s.powf((z * se_ll).exp()), s.powf((-z * se_ll).exp()))
        } else {
            (s, s)
        };
        steps.push(KmStep {
            time: t,
            at_risk,
            events: d,
            censored: c,
            survival: s,
            se,
            lower,
            upper,
        });
        at_risk -= d + c;
    }
    // A survival within 1e-9 of 50 % is 50 %: the product of the factors 1 − d/n rounds,
    // e.g. to 0.5000000000000001 for 15 events among 30 subjects, which used to skip the
    // time at which the curve reaches 50 % exactly.
    let first_below = |f: &dyn Fn(&KmStep) -> f64| {
        steps.iter().find(|st| f(st) <= 0.5 + 1e-9 && st.events > 0).map(|st| st.time)
    };
    let median = first_below(&|st| st.survival);
    // The lower band reaches 50 % first (lower limit of the median), the upper band last.
    let median_ci = (first_below(&|st| st.lower), first_below(&|st| st.upper));
    let n_events = data.iter().filter(|o| o.event).count();
    Ok(KaplanMeier { steps, n, n_events, median, median_ci })
}

/// Result of a comparison of survival curves.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurvivalComparison {
    /// Chi-square statistic.
    pub chi_square: f64,
    /// Degrees of freedom.
    pub df: f64,
    /// P value.
    pub p: f64,
    /// Observed events per group.
    pub observed: Vec<f64>,
    /// Expected events per group.
    pub expected: Vec<f64>,
    /// Variance of O − E for each group (diagonal of V).
    pub variance: Vec<f64>,
}

/// Weighting of the k-sample test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SurvivalTest {
    /// Log-rank (Mantel-Cox), weight 1.
    LogRank,
    /// Gehan-Breslow-Wilcoxon, weight = number at risk.
    GehanBreslowWilcoxon,
}

fn o_e_v(groups: &[Vec<SurvivalObs>], weighting: SurvivalTest) -> (Vec<f64>, Vec<f64>, Matrix) {
    let k = groups.len();
    let mut times: Vec<f64> = groups.iter().flatten().filter(|o| o.event).map(|o| o.time).collect();
    times.sort_by(f64::total_cmp);
    times.dedup();
    let mut o = vec![0.0; k];
    let mut e = vec![0.0; k];
    let mut v = Matrix::zeros(k, k);
    for &t in &times {
        let n_j: Vec<f64> =
            groups.iter().map(|g| g.iter().filter(|x| x.time >= t).count() as f64).collect();
        let d_j: Vec<f64> = groups
            .iter()
            .map(|g| g.iter().filter(|x| x.time == t && x.event).count() as f64)
            .collect();
        let n: f64 = n_j.iter().sum();
        let d: f64 = d_j.iter().sum();
        if n < 1.0 {
            continue;
        }
        let w = match weighting {
            SurvivalTest::LogRank => 1.0,
            SurvivalTest::GehanBreslowWilcoxon => n,
        };
        for a in 0..k {
            o[a] += w * d_j[a];
            e[a] += w * d * n_j[a] / n;
            if n > 1.0 {
                for b in 0..k {
                    let delta = if a == b { 1.0 } else { 0.0 };
                    v[(a, b)] +=
                        w * w * d * (n - d) / (n - 1.0) * n_j[a] / n * (delta - n_j[b] / n);
                }
            }
        }
    }
    (o, e, v)
}

/// k-sample comparison of survival curves (log-rank or Gehan-Breslow-Wilcoxon).
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than two groups.
pub fn compare_survival(
    groups: &[Vec<SurvivalObs>],
    test: SurvivalTest,
) -> StatsResult<SurvivalComparison> {
    let k = groups.len();
    if k < 2 {
        return Err(not_enough("at least two groups are needed"));
    }
    let (o, e, v) = o_e_v(groups, test);
    // Use the first k − 1 groups.
    let m = k - 1;
    let mut vr = Matrix::zeros(m, m);
    for a in 0..m {
        for b in 0..m {
            vr[(a, b)] = v[(a, b)];
        }
    }
    let diff: Vec<f64> = (0..m).map(|a| o[a] - e[a]).collect();
    let vinv = vr.sym_pinv();
    let chi: f64 =
        (0..m).map(|a| (0..m).map(|b| diff[a] * vinv[(a, b)] * diff[b]).sum::<f64>()).sum();
    // For the Gehan weighting, report O and E unweighted for readability.
    let (o_u, e_u, v_u) = if test == SurvivalTest::LogRank {
        (o, e, v)
    } else {
        o_e_v(groups, SurvivalTest::LogRank)
    };
    // A group with no subject at risk at any event time (no expected event) brings no
    // information: the degrees of freedom count the groups with expected events, minus 1
    // (V is then singular and the pseudo-inverse is used).
    let informative = e_u.iter().filter(|&&x| x > 0.0).count();
    let df = informative.saturating_sub(1) as f64;
    Ok(SurvivalComparison {
        chi_square: chi,
        df,
        p: if df > 0.0 { chi2_sf(chi, df) } else { f64::NAN },
        observed: o_u,
        expected: e_u,
        variance: v_u.diag(),
    })
}

/// Log-rank test for trend (groups in order, scores 1, 2, 3…).
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than three groups, and `InvalidArgument` when the groups show
/// no variability.
pub fn logrank_trend(groups: &[Vec<SurvivalObs>]) -> StatsResult<(f64, f64)> {
    if groups.len() < 3 {
        return Err(not_enough("trend test needs at least three groups"));
    }
    let (o, e, v) = o_e_v(groups, SurvivalTest::LogRank);
    let k = groups.len();
    let s: Vec<f64> = (1..=k).map(|i| i as f64).collect();
    let num: f64 = (0..k).map(|a| s[a] * (o[a] - e[a])).sum();
    let den: f64 = (0..k).map(|a| (0..k).map(|b| s[a] * v[(a, b)] * s[b]).sum::<f64>()).sum();
    if den <= 0.0 {
        return Err(invalid("no variability"));
    }
    let chi = num * num / den;
    Ok((chi, chi2_sf(chi, 1.0)))
}

/// Hazard ratio of group A relative to group B by two methods.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct HazardRatio {
    /// Mantel-Haenszel estimate and CI.
    pub mantel_haenszel: (f64, Interval),
    /// Log-rank (O/E ratio) estimate and CI.
    pub logrank: (f64, Interval),
}

/// Hazard ratios comparing two groups.
///
/// # Errors
///
/// Returns `InvalidArgument` when there are too few events to compute the ratio.
pub fn hazard_ratio(
    a: &[SurvivalObs],
    b: &[SurvivalObs],
    confidence: f64,
) -> StatsResult<HazardRatio> {
    let (o, e, v) = o_e_v(&[a.to_vec(), b.to_vec()], SurvivalTest::LogRank);
    let z = norm_quantile(0.5 + confidence / 2.0);
    let var = v[(0, 0)];
    if var <= 0.0 || e[0] <= 0.0 || e[1] <= 0.0 {
        return Err(invalid("not enough events to compute a hazard ratio"));
    }
    let l = (o[0] - e[0]) / var;
    let mh = (l.exp(), Interval::new((l - z / var.sqrt()).exp(), (l + z / var.sqrt()).exp()));
    let hr = (o[0] / e[0]) / (o[1] / e[1]);
    let se = (1.0 / e[0] + 1.0 / e[1]).sqrt();
    let lr = (hr, Interval::new((hr.ln() - z * se).exp(), (hr.ln() + z * se).exp()));
    Ok(HazardRatio { mantel_haenszel: mh, logrank: lr })
}

/// Number of subjects still at risk at time `t` (time ≥ t).
pub fn at_risk(obs: &[SurvivalObs], t: f64) -> usize {
    obs.iter().filter(|o| o.time >= t).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(v: &[(f64, bool)]) -> Vec<SurvivalObs> {
        v.iter().map(|&(time, event)| SurvivalObs { time, event }).collect()
    }

    #[test]
    fn km_textbook() {
        let o = obs(&[
            (6.0, true),
            (6.0, true),
            (6.0, true),
            (6.0, false),
            (7.0, true),
            (9.0, false),
            (10.0, true),
            (10.0, false),
        ]);
        let km = kaplan_meier(&o, 0.95).unwrap();
        assert!((km.steps[0].survival - 5.0 / 8.0).abs() < 1e-12);
        assert!((km.steps[1].survival - 5.0 / 8.0 * 3.0 / 4.0).abs() < 1e-12);
        // S(7) = 0.46875 is the first value ≤ 50 %.
        assert_eq!(km.median, Some(7.0));
    }

    #[test]
    fn group_without_subject_at_risk() {
        // Group C is censored before the first event: it brings no information. By hand
        // (and R's survdiff): O − E = (2/3, −2/3, 0), V = 2/9 for A and B, χ² = 2 on 1 df.
        // A singular V passed the Cholesky factorization and gave χ² = 4 on 2 df.
        let a = obs(&[(4.2, false), (8.0, true), (7.5, false)]);
        let b = obs(&[(28.0, true), (29.3, true)]);
        let c = obs(&[(1.0, false), (4.5, false), (4.7, false)]);
        let r = compare_survival(&[a, b, c], SurvivalTest::LogRank).unwrap();
        assert!((r.chi_square - 2.0).abs() < 1e-12, "{}", r.chi_square);
        assert_eq!(r.df, 1.0);
        assert!((r.p - chi2_sf(2.0, 1.0)).abs() < 1e-15);
    }

    #[test]
    fn median_when_the_curve_reaches_exactly_half() {
        // 30 subjects, all events at distinct times: S = 15/30 = 0.5 exactly at the 15th time,
        // computed 0.5000000000000001 by the product; the median is that time.
        let times: Vec<(f64, bool)> = (1..=30).map(|i| (f64::from(i), true)).collect();
        let km = kaplan_meier(&obs(&times), 0.95).unwrap();
        assert_eq!(km.median, Some(15.0));
    }

    #[test]
    fn logrank_two_groups() {
        let a = obs(&[(1.0, true), (2.0, true), (3.0, true), (4.0, true), (5.0, true)]);
        let b = obs(&[(6.0, true), (7.0, true), (8.0, true), (9.0, true), (10.0, true)]);
        let r = compare_survival(&[a.clone(), b.clone()], SurvivalTest::LogRank).unwrap();
        assert!(r.p < 0.01);
        assert!((r.observed[0] - 5.0).abs() < 1e-12);
        let hr = hazard_ratio(&a, &b, 0.95).unwrap();
        assert!(hr.logrank.0 > 1.0 && hr.mantel_haenszel.0 > 1.0);
    }
}
