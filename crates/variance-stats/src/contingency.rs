//! Contingency tables: chi-square (with Yates' correction), Fisher's exact test,
//! chi-square for trend, goodness of fit, and the effect measures of 2×2 tables
//! (relative risk, odds ratio, attributable risk, NNT, diagnostic accuracy).

use crate::dist::{chi2_sf, hypergeom_pmf};
use crate::error::{StatsResult, invalid, not_enough};
use crate::padjust::{PAdjust, adjust};
use crate::proportion::{ProportionCi, binomial_test, proportion_ci};
use crate::random::Rng;
use crate::special::{ln_gamma, norm_quantile};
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
    let Some(n) = [a, b, c, d].into_iter().try_fold(0_u64, u64::checked_add) else {
        return f64::NAN;
    };
    let row1 = a + b;
    let col1 = a + c;
    let lo = col1.saturating_sub(c + d);
    let hi = row1.min(col1);
    let p_obs = hypergeom_pmf(a, n, col1, row1);
    let support = match tail {
        Tail::Two => lo..=hi,
        Tail::Greater => a..=hi,
        Tail::Less => lo..=a,
    };
    support
        .map(|k| hypergeom_pmf(k, n, col1, row1))
        .filter(|&p| tail != Tail::Two || p <= p_obs * (1.0 + 1e-7))
        .sum::<f64>()
        .min(1.0)
}

/// Default enumeration budget (DFS nodes) for exact R×C Fisher's test before switching to
/// fixed-seed Monte Carlo simulation.
pub const FISHER_RC_WORK_LIMIT: usize = 250_000;

/// Default number of Patefield Monte Carlo tables drawn when exact R×C enumeration exceeds
/// `FISHER_RC_WORK_LIMIT`.
pub const FISHER_RC_MC_REPLICATES: usize = 20_000;

/// Default fixed PRNG seed used for Monte Carlo fallback in `fisher_exact_rc`.
pub const FISHER_RC_MC_SEED: u64 = 2026_0400;

/// Result of Fisher's exact test on a general R×C contingency table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FisherRc {
    /// Two-sided P value (sum of probabilities of tables at most as likely as the observed one).
    pub p: f64,
    /// `true` when computed by exact enumeration, `false` when estimated by Monte Carlo sampling.
    pub exact: bool,
    /// Number of simulated tables (`0` when `exact` is `true`).
    pub simulations: usize,
    /// Fixed seed used for simulation (`0` when `exact` is `true`).
    pub seed: u64,
}

/// Cached log-factorials `ln(k!)` up to a modest bound, falling back to `ln_gamma` beyond it.
struct LogFact {
    cache: Vec<f64>,
}

impl LogFact {
    fn new(max_n: u64) -> Self {
        let cap = max_n.min(100_000) as usize;
        let mut cache = Vec::with_capacity(cap + 1);
        cache.push(0.0);
        let mut acc = 0.0;
        for k in 1..=cap {
            acc += (k as f64).ln();
            cache.push(acc);
        }
        Self { cache }
    }

    #[inline]
    fn get(&self, k: u64) -> f64 {
        if k < self.cache.len() as u64 { self.cache[k as usize] } else { ln_gamma(k as f64 + 1.0) }
    }
}

/// Exact two-sided Fisher's test for an R×C contingency table (Freeman–Halton), falling back
/// to fixed-seed Patefield (1981) Monte Carlo simulation when the enumeration tree exceeds
/// `work_limit` nodes.
///
/// Rows and columns whose total is zero carry no information and are removed before
/// enumeration; if only one nonzero row or column remains, there is a single valid table and
/// the exact P value is 1.
///
/// # Errors
///
/// Returns `NotEnoughData` when the input has fewer than 2 rows or 2 columns, and
/// `InvalidArgument` when an R×C table (beyond 2×2) has total count 0.
pub fn fisher_exact_rc(
    table: &[Vec<u64>],
    work_limit: usize,
    mc_replicates: usize,
    seed: u64,
) -> StatsResult<FisherRc> {
    let r0 = table.len();
    let c0 = table.first().map_or(0, Vec::len);
    if r0 < 2 || c0 < 2 || table.iter().any(|row| row.len() != c0) {
        return Err(not_enough("table must be at least 2×2"));
    }
    // Checking the grand total first also bounds every row and column sum.
    let n = table
        .iter()
        .flatten()
        .copied()
        .try_fold(0_u64, u64::checked_add)
        .ok_or_else(|| invalid("contingency table total exceeds the supported count range"))?;
    let row_sum0: Vec<u64> = table.iter().map(|row| row.iter().sum()).collect();
    let col_sum0: Vec<u64> = (0..c0).map(|j| table.iter().map(|row| row[j]).sum()).collect();
    if n == 0 {
        if r0 == 2 && c0 == 2 {
            return Ok(FisherRc { p: 1.0, exact: true, simulations: 0, seed: 0 });
        }
        return Err(invalid("table is empty"));
    }
    let keep_r: Vec<usize> = (0..r0).filter(|&i| row_sum0[i] > 0).collect();
    let keep_c: Vec<usize> = (0..c0).filter(|&j| col_sum0[j] > 0).collect();
    if keep_r.len() < 2 || keep_c.len() < 2 {
        return Ok(FisherRc { p: 1.0, exact: true, simulations: 0, seed: 0 });
    }
    if r0 == 2 && c0 == 2 {
        let p = fisher_exact(table[0][0], table[0][1], table[1][0], table[1][1], Tail::Two);
        return Ok(FisherRc { p, exact: true, simulations: 0, seed: 0 });
    }

    // Build reduced non-empty matrix, transposed if r > c so the outer row loop is shorter,
    // then sort rows and columns by ascending marginals to shrink the search tree.
    let mut rows: Vec<u64> = keep_r.iter().map(|&i| row_sum0[i]).collect();
    let mut cols: Vec<u64> = keep_c.iter().map(|&j| col_sum0[j]).collect();
    let mut mat: Vec<Vec<u64>> =
        keep_r.iter().map(|&i| keep_c.iter().map(|&j| table[i][j]).collect()).collect();
    if rows.len() > cols.len() {
        let nr = cols.len();
        let nc = rows.len();
        let mut tr = vec![vec![0_u64; nc]; nr];
        for (i, row) in mat.iter().enumerate() {
            for (j, &v) in row.iter().enumerate() {
                tr[j][i] = v;
            }
        }
        mat = tr;
        std::mem::swap(&mut rows, &mut cols);
    }
    let mut r_ord: Vec<usize> = (0..rows.len()).collect();
    r_ord.sort_by_key(|&i| rows[i]);
    let mut c_ord: Vec<usize> = (0..cols.len()).collect();
    c_ord.sort_by_key(|&j| cols[j]);
    let row_tot: Vec<u64> = r_ord.iter().map(|&i| rows[i]).collect();
    let col_tot: Vec<u64> = c_ord.iter().map(|&j| cols[j]).collect();

    let lf = LogFact::new(n);
    let log_const: f64 = row_tot.iter().map(|&v| lf.get(v)).sum::<f64>()
        + col_tot.iter().map(|&v| lf.get(v)).sum::<f64>()
        - lf.get(n);
    let obs_lf: f64 = mat.iter().flatten().map(|&v| lf.get(v)).sum();
    let log_p_obs = log_const - obs_lf;
    // Match R's fexact relative tolerance (1 + 1e-7) on table probability.
    let threshold = log_p_obs + (1.0_f64 + 1e-7).ln();

    if work_limit > 0
        && let Some(p) =
            fisher_rc_exact_dfs(&row_tot, &col_tot, &lf, log_const, threshold, work_limit)
    {
        return Ok(FisherRc { p: p.clamp(0.0, 1.0), exact: true, simulations: 0, seed: 0 });
    }
    let reps = mc_replicates.max(1);
    let p = fisher_rc_monte_carlo(&row_tot, &col_tot, &lf, log_const, threshold, reps, seed);
    Ok(FisherRc { p: p.clamp(0.0, 1.0), exact: false, simulations: reps, seed })
}

/// DFS state for exact R×C Fisher enumeration with row-level probability pruning.
struct FisherDfs<'a> {
    row_tot: &'a [u64],
    row_suf: Vec<u64>,
    row_lf_suf: Vec<f64>,
    row_xlnx_suf: Vec<f64>,
    lf: &'a LogFact,
    log_const: f64,
    threshold: f64,
    work_limit: usize,
    steps: usize,
    aborted: bool,
    sum: f64,
    comp: f64,
}

impl<'a> FisherDfs<'a> {
    fn new(
        row_tot: &'a [u64],
        lf: &'a LogFact,
        log_const: f64,
        threshold: f64,
        work_limit: usize,
    ) -> Self {
        let r = row_tot.len();
        let mut row_suf = vec![0_u64; r + 1];
        let mut row_lf_suf = vec![0.0_f64; r + 1];
        let mut row_xlnx_suf = vec![0.0_f64; r + 1];
        for i in (0..r).rev() {
            let rv = row_tot[i];
            row_suf[i] = row_suf[i + 1] + rv;
            row_lf_suf[i] = row_lf_suf[i + 1] + lf.get(rv);
            row_xlnx_suf[i] = row_xlnx_suf[i + 1] + x_ln_x(rv);
        }
        Self {
            row_tot,
            row_suf,
            row_lf_suf,
            row_xlnx_suf,
            lf,
            log_const,
            threshold,
            work_limit,
            steps: 0,
            aborted: false,
            sum: 0.0,
            comp: 0.0,
        }
    }

    #[inline]
    fn add_prob(&mut self, p: f64) {
        // Neumaier compensated sum to preserve full precision across many tables.
        let t = self.sum + p;
        if self.sum.abs() >= p.abs() {
            self.comp += (self.sum - t) + p;
        } else {
            self.comp += (p - t) + self.sum;
        }
        self.sum = t;
    }

    fn visit(&mut self, i: usize, j: usize, rem_r: u64, rem_c: &mut [u64], lf_acc: f64) {
        if self.aborted {
            return;
        }
        self.steps += 1;
        if self.steps > self.work_limit {
            self.aborted = true;
            return;
        }
        let r = self.row_tot.len();
        let c = rem_c.len();
        if i == r - 1 {
            let mut total_lf = lf_acc;
            for &v in rem_c.iter() {
                total_lf += self.lf.get(v);
            }
            let log_p = self.log_const - total_lf;
            if log_p <= self.threshold {
                self.add_prob(log_p.exp());
            }
            return;
        }
        // At the start of an interior row, check whether EVERY completion of rows i..r is
        // guaranteed to satisfy log_p <= threshold (Stirling + Gibbs lower bound on Σ ln(x!)).
        if j == 0 && i > 0 {
            let rem_tot = self.row_suf[i];
            let col_xlnx: f64 = rem_c.iter().map(|&v| x_ln_x(v)).sum();
            let lf_lb = self.row_xlnx_suf[i] + col_xlnx - x_ln_x(rem_tot) - rem_tot as f64;
            let log_p_ub = self.log_const - (lf_acc + lf_lb);
            if log_p_ub <= self.threshold {
                let col_lf: f64 = rem_c.iter().map(|&v| self.lf.get(v)).sum();
                let block_log_p =
                    self.log_const - lf_acc - self.row_lf_suf[i] - col_lf + self.lf.get(rem_tot);
                self.add_prob(block_log_p.exp());
                return;
            }
        }
        if j == c - 1 {
            if rem_r <= rem_c[j] {
                rem_c[j] -= rem_r;
                self.visit(i + 1, 0, self.row_tot[i + 1], rem_c, lf_acc + self.lf.get(rem_r));
                rem_c[j] += rem_r;
            }
            return;
        }
        let other_cols: u64 = rem_c[j + 1..].iter().sum();
        let other_rows = self.row_suf[i + 1];
        let lo = rem_r.saturating_sub(other_cols).max(rem_c[j].saturating_sub(other_rows));
        let hi = rem_r.min(rem_c[j]);
        for x in lo..=hi {
            rem_c[j] -= x;
            self.visit(i, j + 1, rem_r - x, rem_c, lf_acc + self.lf.get(x));
            rem_c[j] += x;
            if self.aborted {
                return;
            }
        }
    }
}

#[inline]
fn x_ln_x(x: u64) -> f64 {
    if x <= 1 { 0.0 } else { (x as f64) * (x as f64).ln() }
}

/// Runs exact R×C enumeration up to `work_limit` nodes, returning `None` if exceeded.
fn fisher_rc_exact_dfs(
    row_tot: &[u64],
    col_tot: &[u64],
    lf: &LogFact,
    log_const: f64,
    threshold: f64,
    work_limit: usize,
) -> Option<f64> {
    // One recursive frame per cell before reaching the final row. A wide, sparse
    // table can exhaust the browser stack well before it consumes the node budget.
    if (row_tot.len() - 1).saturating_mul(col_tot.len()) > 256 {
        return None;
    }
    let mut dfs = FisherDfs::new(row_tot, lf, log_const, threshold, work_limit);
    let mut rem_c = col_tot.to_vec();
    dfs.visit(0, 0, row_tot[0], &mut rem_c, 0.0);
    if dfs.aborted { None } else { Some(dfs.sum + dfs.comp) }
}

/// Draws a single `Hypergeometric(N = n_tot, K = k_col, n = n_row)` variate by walking
/// outward from the mode (Patefield 1981 AS 159 exact ratio search).
fn sample_hypergeom(rng: &mut Rng, n_tot: u64, k_col: u64, n_row: u64, lf: &LogFact) -> u64 {
    let lo = n_row.saturating_sub(n_tot - k_col);
    let hi = n_row.min(k_col);
    if lo == hi {
        return lo;
    }
    let m = (((n_row as u128 + 1) * (k_col as u128 + 1)) / (n_tot as u128 + 2)) as u64;
    let mode = m.clamp(lo, hi);
    let rem_cell = (n_tot - k_col) - (n_row - mode);
    let p_mode = (lf.get(k_col) + lf.get(n_tot - k_col) + lf.get(n_row) + lf.get(n_tot - n_row)
        - lf.get(n_tot)
        - lf.get(mode)
        - lf.get(k_col - mode)
        - lf.get(n_row - mode)
        - lf.get(rem_cell))
    .exp();
    let mut u = rng.uniform();
    if u <= p_mode {
        return mode;
    }
    u -= p_mode;
    let mut up = mode;
    let mut dn = mode;
    let mut p_up = p_mode;
    let mut p_dn = p_mode;
    let base = (n_tot as i128) - (k_col as i128) - (n_row as i128);
    loop {
        let can_up = up < hi;
        let can_dn = dn > lo;
        if can_up {
            let num = ((k_col - up) as f64) * ((n_row - up) as f64);
            let den = ((up + 1) as f64) * ((base + up as i128 + 1) as f64);
            p_up *= num / den;
            up += 1;
            if u <= p_up {
                return up;
            }
            u -= p_up;
        }
        if can_dn {
            let num = (dn as f64) * ((base + dn as i128) as f64);
            let den = ((k_col - dn + 1) as f64) * ((n_row - dn + 1) as f64);
            p_dn *= num / den;
            dn -= 1;
            if u <= p_dn {
                return dn;
            }
            u -= p_dn;
        }
        if !can_up && !can_dn {
            return if p_up >= p_dn { up } else { dn };
        }
    }
}

/// Patefield (1981) Monte Carlo estimator for R×C Fisher's exact test:
/// `P = (1 + count(log_p_sim <= threshold)) / (B + 1)`.
fn fisher_rc_monte_carlo(
    row_tot: &[u64],
    col_tot: &[u64],
    lf: &LogFact,
    log_const: f64,
    threshold: f64,
    replicates: usize,
    seed: u64,
) -> f64 {
    let r = row_tot.len();
    let c = col_tot.len();
    let total: u64 = row_tot.iter().sum();
    let mut rng = Rng::new(seed);
    let mut rem_c = vec![0_u64; c];
    let mut hits = 0_usize;
    for _ in 0..replicates {
        rem_c.copy_from_slice(col_tot);
        let mut lf_sum = 0.0;
        let mut rem_total = total;
        for &ri in &row_tot[..r - 1] {
            let mut rem_r = ri;
            let mut rem_cols_sum = rem_total;
            for cj in &mut rem_c[..c - 1] {
                let x = if rem_r == 0 || *cj == 0 {
                    0
                } else {
                    sample_hypergeom(&mut rng, rem_cols_sum, *cj, rem_r, lf)
                };
                lf_sum += lf.get(x);
                rem_cols_sum -= *cj;
                *cj -= x;
                rem_r -= x;
            }
            lf_sum += lf.get(rem_r);
            rem_c[c - 1] -= rem_r;
            rem_total -= ri;
        }
        for &v in &rem_c {
            lf_sum += lf.get(v);
        }
        if log_const - lf_sum <= threshold {
            hits += 1;
        }
    }
    (hits + 1) as f64 / (replicates + 1) as f64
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

/// Pairwise post-hoc McNemar test variant used after Cochran's Q test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PairwiseMcNemar {
    /// Two-sided exact binomial test on the discordant pairs `(b, c)`.
    Exact,
    /// McNemar chi-square with Edwards' continuity correction.
    ChiSquareContinuity,
    /// Uncorrected McNemar chi-square.
    ChiSquare,
}

/// Summary for one binary condition in Cochran's Q test.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CochranCondition {
    /// Number of positive (`1`) responses.
    pub positives: usize,
    /// Total complete subjects.
    pub total: usize,
    /// Proportion of positive responses (`positives / total`).
    pub proportion: f64,
    /// Wilson score confidence interval for `proportion`.
    pub ci: Interval,
}

/// One pairwise McNemar comparison following Cochran's Q test.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CochranPair {
    /// First condition index.
    pub i: usize,
    /// Second condition index.
    pub j: usize,
    /// Discordant pairs positive in `i` and negative in `j`.
    pub b: usize,
    /// Discordant pairs negative in `i` and positive in `j`.
    pub c: usize,
    /// Difference between proportions (`p_i - p_j`).
    pub diff: f64,
    /// Chi-square statistic (`NaN` for the exact binomial variant).
    pub statistic: f64,
    /// Unadjusted two-sided P value.
    pub p_raw: f64,
    /// Multiplicity-adjusted P value.
    pub p_adj: f64,
}

/// Result of Cochran's Q test for matched binary responses across `k` conditions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CochranQ {
    /// Cochran's Q statistic.
    pub q: f64,
    /// Degrees of freedom (`k - 1`).
    pub df: f64,
    /// Asymptotic chi-square P value.
    pub p: f64,
    /// Number of complete subjects.
    pub subjects: usize,
    /// Number of subjects with non-constant responses across conditions (`0 < R_i < k`).
    pub discordant_subjects: usize,
    /// Per-condition positive counts, proportions and Wilson CIs.
    pub conditions: Vec<CochranCondition>,
    /// All pairwise McNemar comparisons.
    pub pairs: Vec<CochranPair>,
}

/// Cochran's Q test for repeated binary outcomes across `k >= 2` matched conditions on the
/// same `n >= 2` subjects, with pairwise McNemar comparisons and multiplicity adjustment.
///
/// `rows[i][j]` is the binary response of subject `i` under condition `j`.
///
/// # Errors
///
/// Returns `NotEnoughData` when fewer than 2 subjects or 2 conditions are provided, and
/// `InvalidArgument` when rows differ in length or when every subject has identical responses
/// across all conditions (zero denominator).
pub fn cochran_q(
    rows: &[Vec<bool>],
    pairwise: PairwiseMcNemar,
    method: PAdjust,
    confidence: f64,
) -> StatsResult<CochranQ> {
    let n = rows.len();
    if n < 2 {
        return Err(not_enough("Cochran's Q test needs at least two complete subjects"));
    }
    let k = rows[0].len();
    if k < 2 || rows.iter().any(|r| r.len() != k) {
        return Err(invalid("Cochran's Q test needs at least two conditions of equal length"));
    }
    let mut col_sums = vec![0_usize; k];
    let mut discordant_subjects = 0_usize;
    let mut den = 0.0_f64;
    for row in rows {
        let mut r_sum = 0_usize;
        for (j, &v) in row.iter().enumerate() {
            if v {
                col_sums[j] += 1;
                r_sum += 1;
            }
        }
        if r_sum > 0 && r_sum < k {
            discordant_subjects += 1;
            den += (r_sum * (k - r_sum)) as f64;
        }
    }
    if den <= 0.0 {
        return Err(invalid("all subjects have identical responses across all conditions"));
    }
    let kf = k as f64;
    let total: usize = col_sums.iter().sum();
    let mean_c = total as f64 / kf;
    let ss_c: f64 = col_sums.iter().map(|&c| (c as f64 - mean_c).powi(2)).sum();
    let q = kf * (kf - 1.0) * ss_c / den;
    let df = kf - 1.0;
    let p = chi2_sf(q, df);

    let conditions: Vec<CochranCondition> = col_sums
        .iter()
        .map(|&c| {
            let prop = c as f64 / n as f64;
            let ci = proportion_ci(c as f64, n as f64, confidence, ProportionCi::WilsonBrown);
            CochranCondition { positives: c, total: n, proportion: prop, ci }
        })
        .collect();

    let mut pairs = Vec::with_capacity(k * (k - 1) / 2);
    let mut raw_ps = Vec::with_capacity(k * (k - 1) / 2);
    for i in 0..k {
        for j in (i + 1)..k {
            let mut b = 0_usize;
            let mut c = 0_usize;
            for row in rows {
                match (row[i], row[j]) {
                    (true, false) => b += 1,
                    (false, true) => c += 1,
                    _ => {}
                }
            }
            let disc = b + c;
            let diff = (col_sums[i] as f64 - col_sums[j] as f64) / n as f64;
            let (stat, p_raw) = match pairwise {
                PairwiseMcNemar::Exact => {
                    let pv = if disc > 0 {
                        binomial_test(b as u64, disc as u64, 0.5, Tail::Two)
                    } else {
                        1.0
                    };
                    (f64::NAN, pv)
                }
                PairwiseMcNemar::ChiSquareContinuity => {
                    if disc > 0 {
                        let s = ((b as f64 - c as f64).abs() - 1.0).max(0.0).powi(2) / disc as f64;
                        (s, chi2_sf(s, 1.0))
                    } else {
                        (0.0, 1.0)
                    }
                }
                PairwiseMcNemar::ChiSquare => {
                    if disc > 0 {
                        let s = (b as f64 - c as f64).powi(2) / disc as f64;
                        (s, chi2_sf(s, 1.0))
                    } else {
                        (0.0, 1.0)
                    }
                }
            };
            raw_ps.push(p_raw);
            pairs.push(CochranPair { i, j, b, c, diff, statistic: stat, p_raw, p_adj: p_raw });
        }
    }
    let adj = adjust(&raw_ps, method);
    for (pair, pa) in pairs.iter_mut().zip(adj) {
        pair.p_adj = pa;
    }

    Ok(CochranQ { q, df, p, subjects: n, discordant_subjects, conditions, pairs })
}

/// Per-stratum counts and odds ratio in a Cochran–Mantel–Haenszel analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CmhStratum {
    /// Cell counts `[a, b, c, d]` (`row1/col1`, `row1/col2`, `row2/col1`, `row2/col2`).
    pub counts: [f64; 4],
    /// Stratum total `a + b + c + d`.
    pub total: f64,
    /// Stratum odds ratio `a·d / (b·c)` (`NaN` when any margin is zero).
    pub odds_ratio: f64,
    /// Woolf logit confidence interval (with 0.5 Haldane correction when a cell is zero;
    /// `NaN` when any margin is zero).
    pub odds_ratio_ci: Interval,
    /// Whether all four marginal totals are positive (contributes to CMH and Breslow–Day).
    pub informative: bool,
}

/// Breslow–Day test of homogeneity of odds ratios across strata (with optional Tarone adjustment).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreslowDay {
    /// Chi-square test statistic.
    pub statistic: f64,
    /// Degrees of freedom (`informative_strata - 1`).
    pub df: f64,
    /// Upper-tail chi-square P value.
    pub p: f64,
    /// Whether Tarone's adjustment was applied.
    pub tarone: bool,
}

/// Result of a stratified 2×2 Cochran–Mantel–Haenszel analysis with Breslow–Day homogeneity test.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CmhResult {
    /// Mantel–Haenszel chi-square statistic (`df = 1`).
    pub statistic: f64,
    /// Degrees of freedom (always `1.0`).
    pub df: f64,
    /// Two-sided chi-square P value.
    pub p: f64,
    /// Whether the 0.5 continuity correction was applied to the CMH statistic.
    pub continuity: bool,
    /// Mantel–Haenszel common odds ratio `Σ(a_k d_k / n_k) / Σ(b_k c_k / n_k)`.
    pub common_or: f64,
    /// Robins–Breslow–Greenland (1986) confidence interval for `common_or`.
    pub common_or_ci: Interval,
    /// Pooled (unstratified) counts `[A, B, C, D]`.
    pub pooled: [f64; 4],
    /// Crude (unstratified) odds ratio of the pooled 2×2 table.
    pub crude_or: f64,
    /// Woolf confidence interval for `crude_or`.
    pub crude_or_ci: Interval,
    /// Breslow–Day homogeneity test (`None` if fewer than 2 informative strata or common OR is
    /// not strictly positive and finite).
    pub breslow_day: Option<BreslowDay>,
    /// Per-stratum summaries in input order.
    pub strata: Vec<CmhStratum>,
    /// Number of strata with all four margins positive.
    pub informative_strata: usize,
    /// Total observations summed across all strata.
    pub total_n: f64,
}

/// Computes the odds ratio and Woolf CI (with Haldane 0.5 continuity adjustment for zero cells)
/// of a 2×2 table `[a, b, c, d]`. Returns `NaN` when any row or column margin is zero.
fn stratum_or_ci([a, b, c, d]: [f64; 4], z: f64) -> (f64, Interval, bool) {
    let informative = a + b > 0.0 && c + d > 0.0 && a + c > 0.0 && b + d > 0.0;
    if !informative {
        return (f64::NAN, Interval::new(f64::NAN, f64::NAN), false);
    }
    let raw_or = (a * d) / (b * c);
    let (aa, bb, cc, dd) =
        if a * b * c * d == 0.0 { (a + 0.5, b + 0.5, c + 0.5, d + 0.5) } else { (a, b, c, d) };
    let adj_or = (aa * dd) / (bb * cc);
    let se = (1.0 / aa + 1.0 / bb + 1.0 / cc + 1.0 / dd).sqrt();
    let ci = Interval::new((adj_or.ln() - z * se).exp(), (adj_or.ln() + z * se).exp());
    (raw_or, ci, true)
}

/// Computes the Breslow–Day homogeneity test (optionally with Tarone's adjustment) over all
/// informative strata for a strictly positive finite `common_or`.
fn breslow_day_homogeneity(
    strata: &[CmhStratum],
    common_or: f64,
    tarone: bool,
) -> Option<BreslowDay> {
    if !common_or.is_finite() || common_or <= 0.0 {
        return None;
    }
    let inf: Vec<[f64; 4]> = strata.iter().filter(|s| s.informative).map(|s| s.counts).collect();
    if inf.len() < 2 {
        return None;
    }
    let mut x2_raw = 0.0;
    let mut sum_diff = 0.0;
    let mut sum_var = 0.0;
    for [a, b, c, d] in inf {
        let (n1, n2, m1) = (a + b, c + d, a + c);
        let qa = 1.0 - common_or;
        let qb = n2 - m1 + common_or * (n1 + m1);
        let qc = -common_or * m1 * n1;
        let disc = (qb * qb - 4.0 * qa * qc).max(0.0).sqrt();
        let tilde_a = if qb >= 0.0 { (-2.0 * qc) / (qb + disc) } else { (-qb + disc) / (2.0 * qa) };
        let (tilde_b, tilde_c, tilde_d) = (n1 - tilde_a, m1 - tilde_a, n2 - m1 + tilde_a);
        if tilde_a <= 0.0 || tilde_b <= 0.0 || tilde_c <= 0.0 || tilde_d <= 0.0 {
            return None;
        }
        let var_a = 1.0 / (1.0 / tilde_a + 1.0 / tilde_b + 1.0 / tilde_c + 1.0 / tilde_d);
        let diff = a - tilde_a;
        x2_raw += diff * diff / var_a;
        sum_diff += diff;
        sum_var += var_a;
    }
    if sum_var <= 0.0 {
        return None;
    }
    let stat = if tarone { (x2_raw - sum_diff * sum_diff / sum_var).max(0.0) } else { x2_raw };
    let df = (strata.iter().filter(|s| s.informative).count() - 1) as f64;
    Some(BreslowDay { statistic: stat, df, p: chi2_sf(stat, df), tarone })
}

/// Stratified 2×2 Cochran–Mantel–Haenszel test of conditional independence, common Mantel–Haenszel
/// odds ratio with Robins–Breslow–Greenland (1986) confidence interval, and Breslow–Day test of
/// homogeneity across strata (with optional Tarone adjustment).
///
/// Each stratum is given as `[a, b, c, d]` corresponding to `[[a, b], [c, d]]`. Matches R's
/// `stats::mantelhaen.test()` and `DescTools::BreslowDayTest()`.
///
/// # Errors
///
/// Returns `NotEnoughData` when fewer than two strata are supplied, and `InvalidArgument` when
/// counts are negative/non-integer or when no stratum has positive hypergeometric variance.
pub fn cmh_test(
    strata: &[[f64; 4]],
    continuity: bool,
    tarone: bool,
    confidence: f64,
) -> StatsResult<CmhResult> {
    if strata.len() < 2 {
        return Err(not_enough("Cochran-Mantel-Haenszel test requires at least two strata"));
    }
    for s in strata {
        if s.iter().any(|v| !v.is_finite() || *v < 0.0 || v.fract() != 0.0) {
            return Err(invalid("contingency counts must be non-negative integers"));
        }
    }
    let z = norm_quantile(0.5 + confidence / 2.0);
    let mut sum_a = 0.0;
    let mut sum_e = 0.0;
    let mut sum_v = 0.0;
    let mut s_num = 0.0;
    let mut s_den = 0.0;
    let mut sum_pr = 0.0;
    let mut sum_ps_qr = 0.0;
    let mut sum_qs = 0.0;
    let mut pooled = [0.0; 4];
    let mut details = Vec::with_capacity(strata.len());

    for &counts @ [a, b, c, d] in strata {
        let n = a + b + c + d;
        for j in 0..4 {
            pooled[j] += counts[j];
        }
        let (or, or_ci, informative) = stratum_or_ci(counts, z);
        details.push(CmhStratum {
            counts,
            total: n,
            odds_ratio: or,
            odds_ratio_ci: or_ci,
            informative,
        });
        if n > 0.0 {
            let (r1, r2, c1, c2) = (a + b, c + d, a + c, b + d);
            sum_a += a;
            sum_e += r1 * c1 / n;
            if n > 1.0 {
                sum_v += r1 * r2 * c1 * c2 / (n * n * (n - 1.0));
            }
            let r_k = a * d / n;
            let s_k = b * c / n;
            let p_k = (a + d) / n;
            let q_k = (b + c) / n;
            s_num += r_k;
            s_den += s_k;
            sum_pr += p_k * r_k;
            sum_ps_qr += p_k * s_k + q_k * r_k;
            sum_qs += q_k * s_k;
        }
    }
    if sum_v <= 0.0 {
        return Err(invalid(
            "no stratum has positive variance (every stratum has an empty row or column)",
        ));
    }
    let diff = (sum_a - sum_e).abs();
    let corr = if continuity { 0.5 } else { 0.0 };
    let statistic = (diff - corr).max(0.0).powi(2) / sum_v;
    let common_or = s_num / s_den;
    let common_or_ci = if s_num > 0.0 && s_den > 0.0 {
        let var_log = sum_pr / (2.0 * s_num * s_num)
            + sum_ps_qr / (2.0 * s_num * s_den)
            + sum_qs / (2.0 * s_den * s_den);
        let se = var_log.max(0.0).sqrt();
        Interval::new((common_or.ln() - z * se).exp(), (common_or.ln() + z * se).exp())
    } else {
        Interval::new(f64::NAN, f64::NAN)
    };
    let (crude_or, crude_or_ci, _) = stratum_or_ci(pooled, z);
    let informative_strata = details.iter().filter(|s| s.informative).count();
    let total_n = pooled.iter().sum();
    let breslow_day = breslow_day_homogeneity(&details, common_or, tarone);

    Ok(CmhResult {
        statistic,
        df: 1.0,
        p: chi2_sf(statistic, 1.0),
        continuity,
        common_or,
        common_or_ci,
        pooled,
        crude_or,
        crude_or_ci,
        breslow_day,
        strata: details,
        informative_strata,
        total_n,
    })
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

    #[test]
    fn fisher_rc_wide_and_overflowing_tables() {
        let wide = vec![vec![1; 400]; 2];
        let result = fisher_exact_rc(&wide, FISHER_RC_WORK_LIMIT, 20, 42).unwrap();
        assert!(!result.exact);
        assert_eq!(result.p, 1.0);
        // Removing a zero margin from a general table still respects its work budget.
        let zero_margin = vec![vec![3, 1, 0], vec![1, 3, 0]];
        let result = fisher_exact_rc(&zero_margin, 1, 100, 42).unwrap();
        assert!(!result.exact);
        assert_eq!(result.simulations, 100);
        let overflow = vec![vec![u64::MAX, 1, 0], vec![0, 0, 1]];
        assert!(fisher_exact_rc(&overflow, FISHER_RC_WORK_LIMIT, 20, 42).is_err());
    }

    #[test]
    fn fisher_rc_exact_and_mc_match_r() {
        // Values computed with R 4.6.2 stats::fisher.test().
        let cases: &[(&str, Vec<Vec<u64>>, f64)] = &[
            ("2x3", vec![vec![1, 5, 3], vec![7, 4, 2]], 0.158_176_189_135_939),
            ("3x3", vec![vec![2, 0, 1], vec![1, 3, 2], vec![0, 2, 4]], 0.300_699_300_699_301),
            (
                "3x4",
                vec![vec![1, 2, 0, 1], vec![3, 1, 2, 0], vec![0, 2, 3, 2]],
                0.301_727_684_080_625,
            ),
            ("zero_row", vec![vec![0, 0, 0], vec![2, 1, 3], vec![1, 4, 2]], 0.475_524_475_524_475),
            ("3x2_zero_row", vec![vec![0, 0], vec![3, 1], vec![1, 3]], 0.485_714_285_714_285),
            ("one_row", vec![vec![0, 0, 0], vec![2, 1, 3], vec![0, 0, 0]], 1.0),
        ];
        for (name, tab, expected) in cases {
            let res = fisher_exact_rc(
                tab,
                FISHER_RC_WORK_LIMIT,
                FISHER_RC_MC_REPLICATES,
                FISHER_RC_MC_SEED,
            )
            .unwrap();
            assert!(res.exact, "{name} should be exact");
            assert!(
                (res.p - expected).abs() < 1e-12,
                "{name}: got {:.15}, expected {:.15}",
                res.p,
                expected
            );
        }
        // All-zero R×C is refused.
        assert!(fisher_exact_rc(&vec![vec![0; 3]; 3], 10_000, 1_000, FISHER_RC_MC_SEED).is_err());
        // Monte Carlo fallback (work_limit = 0) agrees closely with exact P and is deterministic.
        let m34 = vec![vec![1, 2, 0, 1], vec![3, 1, 2, 0], vec![0, 2, 3, 2]];
        let mc1 = fisher_exact_rc(&m34, 0, 20_000, FISHER_RC_MC_SEED).unwrap();
        let mc2 = fisher_exact_rc(&m34, 0, 20_000, FISHER_RC_MC_SEED).unwrap();
        assert!(!mc1.exact);
        assert_eq!(mc1.simulations, 20_000);
        assert_eq!(mc1.p, mc2.p);
        assert!((mc1.p - 0.301_727_684_080_625).abs() < 0.015, "mc={}", mc1.p);
        // High-overlap table exercising lo > 0 in sample_hypergeom.
        let big = vec![vec![40, 35, 30], vec![35, 40, 30], vec![30, 30, 45]];
        let mc_big = fisher_exact_rc(&big, 0, 10_000, FISHER_RC_MC_SEED).unwrap();
        assert!(mc_big.p > 0.0 && mc_big.p <= 1.0);
    }

    #[test]
    fn cochran_q_matches_r_desctools() {
        // Verified against DescTools::CochranQTest (Q = 10.111111111111111, df = 3, P = 0.017644883057473).
        let raw = [
            [1, 1, 0, 0],
            [1, 0, 0, 0],
            [1, 1, 1, 0],
            [0, 0, 0, 0],
            [1, 0, 1, 0],
            [1, 1, 0, 1],
            [0, 1, 0, 0],
            [1, 1, 1, 1],
            [1, 1, 0, 0],
            [1, 0, 0, 0],
        ];
        let rows: Vec<Vec<bool>> =
            raw.iter().map(|r| r.iter().map(|&v| v != 0).collect()).collect();
        let res = cochran_q(&rows, PairwiseMcNemar::Exact, PAdjust::Holm, 0.95).unwrap();
        assert!((res.q - 91.0 / 9.0).abs() < 1e-12);
        assert_eq!(res.df, 3.0);
        assert!((res.p - 0.017_644_883_057_473).abs() < 1e-12);
        assert_eq!(res.subjects, 10);
        assert_eq!(res.discordant_subjects, 8);
        assert_eq!(res.pairs.len(), 6);
        // Pair (0, 3): b = 6, c = 0, exact two-sided binomial P = 2 / 64 = 0.03125
        let p03 = res.pairs.iter().find(|p| p.i == 0 && p.j == 3).unwrap();
        assert_eq!((p03.b, p03.c), (6, 0));
        assert!((p03.p_raw - 0.03125).abs() < 1e-12);
        // All-concordant subjects are cleanly refused.
        let same = vec![vec![true, true, true], vec![false, false, false]];
        assert!(cochran_q(&same, PairwiseMcNemar::Exact, PAdjust::Holm, 0.95).is_err());
    }

    #[test]
    fn cmh_and_breslow_day_match_r() {
        // 4-hospital multicenter trial (Simpson's paradox), verified against R 4.6.2
        // stats::mantelhaen.test() and DescTools::BreslowDayTest().
        let strata = [
            [22.0, 3.0, 48.0, 17.0],
            [25.0, 10.0, 30.0, 30.0],
            [24.0, 36.0, 6.0, 24.0],
            [14.0, 51.0, 2.0, 18.0],
        ];
        let r_cc = cmh_test(&strata, true, true, 0.95).unwrap();
        assert!((r_cc.statistic - 10.198_731_356_632).abs() < 1e-10);
        assert!((r_cc.p - 0.001_405_373_031_01).abs() < 1e-11);
        assert!((r_cc.common_or - 2.562_247_905_039).abs() < 1e-10);
        assert!((r_cc.common_or_ci.lower - 1.459_169_628_166).abs() < 1e-10);
        assert!((r_cc.common_or_ci.upper - 4.499_212_565_938).abs() < 1e-10);
        assert!((r_cc.crude_or - 0.879_651_162_790_698).abs() < 1e-10);
        let bd_t = r_cc.breslow_day.as_ref().unwrap();
        assert!((bd_t.statistic - 0.011_124_793_622).abs() < 1e-10);
        assert_eq!(bd_t.df, 3.0);
        assert!((bd_t.p - 0.999_688_966_06).abs() < 1e-10);

        let r_nc = cmh_test(&strata, false, false, 0.95).unwrap();
        assert!((r_nc.statistic - 11.027_089_454_622).abs() < 1e-10);
        assert!((r_nc.p - 0.000_897_900_141_378).abs() < 1e-11);
        let bd_u = r_nc.breslow_day.as_ref().unwrap();
        assert!((bd_u.statistic - 0.011_124_793_909).abs() < 1e-10);

        // Zero-margin stratum is ignored by CMH and excluded from Breslow-Day df.
        let with_zero = [[10.0, 5.0, 4.0, 12.0], [8.0, 7.0, 5.0, 9.0], [0.0, 0.0, 5.0, 4.0]];
        let rz = cmh_test(&with_zero, true, true, 0.95).unwrap();
        assert_eq!(rz.informative_strata, 2);
        assert_eq!(rz.breslow_day.as_ref().unwrap().df, 1.0);
        assert!(rz.strata[2].odds_ratio.is_nan());

        // Infinite common OR (s_den == 0): CMH still runs, CI is NaN, Breslow-Day is None.
        let inf_or = [[5.0, 0.0, 0.0, 4.0], [3.0, 0.0, 0.0, 6.0]];
        let ri = cmh_test(&inf_or, true, true, 0.95).unwrap();
        assert!(ri.common_or.is_infinite() && ri.common_or.is_sign_positive());
        assert!(ri.common_or_ci.lower.is_nan());
        assert!(ri.breslow_day.is_none());

        // Refusals: < 2 strata, all-zero variance.
        assert!(cmh_test(&[[10.0, 5.0, 4.0, 12.0]], true, true, 0.95).is_err());
        assert!(cmh_test(&[[0.0, 0.0, 3.0, 4.0], [5.0, 2.0, 0.0, 0.0]], true, true, 0.95).is_err());
    }
}
