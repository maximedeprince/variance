//! Comparison of Variance's results with the reference (R or NIST certified values).
//!
//! Tolerance of a quantity, for values `g` (Variance) and `r` (reference):
//!
//! ```text
//! |g − r| ≤ rel · max(|g|, |r|) + floor
//! ```
//!
//! - `rel` = 1e-9 for closed-form results, 1e-6 for results of numerical integration or
//!   iteration (studentized range, multivariate t, REML, iterative fits);
//! - `floor` is the rounding noise that no algorithm can avoid in double precision, scaled to
//!   the data: 1000 · ε · n times the magnitude of the quantity. A location (mean, median,
//!   CI limit of a mean, intercept, time) is a number of the size of the data, whose rounding
//!   is unavoidable: largest absolute value. Every quantity that does not change when a
//!   constant is added to the data (difference, SD, SE, interval of a difference, sum of
//!   squares, slope, statistic, P value) can be computed to the precision of the spread of the
//!   data, whatever their offset: its floor uses the spread (and nothing for a dimensionless
//!   statistic). The floor only matters for quantities close to zero; it is never widened to
//!   absorb a discrepancy;
//! - P values are also accepted when |ln g − ln r| ≤ rel (relative error on the log scale,
//!   which keeps very small P values comparable); P values below 1e-300 on both sides agree;
//! - a value Variance displays only as text with `k` significant digits is accepted
//!   within half a unit of its last displayed digit (plus `rel`);
//! - NaN, NA and infinite values agree with each other (Variance leaves non-finite results
//!   empty), except +∞ against −∞; a finite value never agrees with a non-finite one.

use crate::case::{Case, Outcome, Scales, Status};
use crate::num::Num;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Relative tolerance of closed-form results.
pub const REL_EXACT: f64 = 1e-9;
/// Relative tolerance of numerical (integration, iteration) results.
pub const REL_NUMERIC: f64 = 1e-6;

/// Relative tolerance of a nonlinear least-squares fit: it stops when the relative decrease of
/// the sum of squares falls below 1e-12, which leaves the parameters about 1e-6·√df standard
/// errors from the minimum; the standard errors, intervals and goodness of fit inherit that
/// precision.
pub const REL_FIT: f64 = 1e-5;

/// Whether a key holds a P value.
pub fn is_p(key: &str) -> bool {
    let base = key.split('.').next().unwrap_or(key);
    base == "p"
        || base.starts_with("p_")
        || base.ends_with("_p")
        || base.contains("_p_")
        || base == "pw_padj"
}

/// Relative tolerance of a quantity of a case.
pub fn rel_tolerance(case: &Case, key: &str) -> f64 {
    let base = key.split('.').next().unwrap_or(key);
    let mc = case.params.get("mc_test").and_then(|v| v.as_str()).unwrap_or("");
    let numeric_mc =
        matches!(mc, "tukey" | "dunnett" | "games_howell" | "dunnett_t3" | "newman_keuls");
    let comparisons = case.params.get("comparisons").and_then(|v| v.as_str()).unwrap_or("all");
    let mc_numeric_key = matches!(base, "mc_p" | "mc_ci_lo" | "mc_ci_hi");
    let dunnett_default = comparisons == "control" && mc == "tukey";
    if mc_numeric_key && (numeric_mc || dunnett_default) {
        return REL_NUMERIC;
    }
    if case.analysis == "anova1" && (case.variant.starts_with("mixed model")) {
        return REL_NUMERIC;
    }
    if case.analysis == "anova2" && case.variant.contains("mixed") {
        return REL_NUMERIC;
    }
    // Three-way ANOVA with a matched factor: mixed model (REML).
    if case.analysis == "anova3"
        && ["rm_a", "rm_b", "rm_c"]
            .iter()
            .any(|k| case.params.get(*k).and_then(serde_json::Value::as_bool) == Some(true))
    {
        return REL_NUMERIC;
    }
    // Maximum likelihood by iterations (IRLS, Newton-Raphson).
    if matches!(
        case.analysis.as_str(),
        "logistic_simple" | "multiple_logistic" | "cox" | "nested_t" | "nested_anova"
    ) {
        return REL_NUMERIC;
    }
    // One-factor ML factor analysis inside Cronbach's alpha / McDonald's omega.
    if case.analysis == "cronbach" && matches!(base, "omega_raw" | "omega_std" | "chi2" | "p_fit") {
        return REL_NUMERIC;
    }
    if case.analysis == "multiple_linear"
        && matches!(case.params.get("method").and_then(|v| v.as_str()), Some("poisson" | "negbin"))
    {
        return REL_NUMERIC;
    }
    // Least squares by Levenberg-Marquardt with numerical derivatives.
    if matches!(case.analysis.as_str(), "nonlin" | "interpolate") {
        return REL_FIT;
    }
    REL_EXACT
}

/// Scale of an interval bound computed as an estimate ± a numerical half-width (a multiple
/// comparison interval whose critical value comes from an integration): the precision of
/// the critical value applies to the half-width, so a bound close to zero is compared at the
/// scale of its interval, the larger absolute bound. Zero for other keys.
pub fn interval_scale(case: &Case, key: &str, reference: &BTreeMap<String, Num>) -> f64 {
    let base = key.split('.').next().unwrap_or(key);
    // A parameter of an iterative fit, and its interval bounds, are known to a fraction of
    // their standard error (the fit stops near the minimum, not on it): a value close to zero
    // is compared at the scale of its standard error.
    // An interpolated X and its interval bounds follow the parameters: compared at the scale
    // of the half-width of the interval, which R passes.
    if case.analysis == "interpolate" && matches!(base, "ix" | "ix_lo" | "ix_hi") {
        let rest = key.split_once('.').map_or("", |(_, r)| r);
        return match reference.get(&format!("__ix_scale.{rest}")) {
            Some(Num::Value(v)) if v.is_finite() => v.abs(),
            _ => 0.0,
        };
    }
    if matches!(case.analysis.as_str(), "nonlin" | "interpolate") {
        let name = ["b_", "ci_lo_", "ci_hi_"].iter().find_map(|p| base.strip_prefix(p));
        return match name {
            Some(n) => {
                let rest = key.split_once('.').map_or("", |(_, r)| r);
                match reference.get(&format!("se_{n}.{rest}")) {
                    Some(Num::Value(v)) if v.is_finite() => v.abs(),
                    _ => 0.0,
                }
            }
            None => 0.0,
        };
    }
    // A contrast estimated by the mixed model of a matched three-way design, and its interval
    // bounds, are known to a fraction of its standard error, which R passes.
    if case.analysis == "anova3" && matches!(base, "mc_diff" | "mc_ci_lo" | "mc_ci_hi") {
        let rest = key.split_once('.').map_or("", |(_, r)| r);
        if let Some(Num::Value(se)) = reference.get(&format!("__mc_se.{rest}"))
            && se.is_finite()
        {
            return se.abs();
        }
    }
    // A Wald F of a mixed model, F = z'z / q with z the q standardized effects, is known to an
    // absolute precision of about 2·sqrt(F/q) times the precision of the fit (in standard
    // errors), which a relative tolerance on F misses when F is close to 0 (an effect of 0.004
    // standard error gives F = 1.3e-5).
    if wald_f_key(case, base) {
        let rest = key.split_once('.').map(|(_, r)| format!(".{r}")).unwrap_or_default();
        let df_key = match base {
            "mixed_f" => "mixed_df1".to_string(),
            "f" if case.analysis.starts_with("nested") => "dfn".to_string(),
            _ => format!("df{rest}"),
        };
        let q = match reference.get(&df_key) {
            Some(Num::Value(v)) if *v >= 1.0 => *v,
            _ => 1.0,
        };
        return match reference.get(key) {
            Some(Num::Value(f)) if f.is_finite() => 2.0 * (f.max(0.0) / q).sqrt(),
            _ => 0.0,
        };
    }
    let nested = matches!(case.analysis.as_str(), "nested_t" | "nested_anova");
    let partner = match base {
        "mc_ci_lo" => key.replacen("mc_ci_lo", "mc_ci_hi", 1),
        "mc_ci_hi" => key.replacen("mc_ci_hi", "mc_ci_lo", 1),
        // The interval of a mixed model: difference ± t·SE, the SE known to the precision of
        // the REML fit.
        "ci_lo" if nested => key.replacen("ci_lo", "ci_hi", 1),
        "ci_hi" if nested => key.replacen("ci_hi", "ci_lo", 1),
        _ => return 0.0,
    };
    if rel_tolerance(case, key) < REL_NUMERIC {
        return 0.0;
    }
    let mag = |k: &str| match reference.get(k) {
        Some(Num::Value(v)) => v.abs(),
        _ => 0.0,
    };
    mag(key).max(mag(&partner))
}

/// Whether a key holds the Wald F of a mixed model (REML): one-way and two-way ANOVA with the
/// mixed model, matched three-way ANOVA, nested analyses.
fn wald_f_key(case: &Case, base: &str) -> bool {
    let mixed = match case.analysis.as_str() {
        "anova1" => case.variant.starts_with("mixed model"),
        "anova2" => case.variant.contains("mixed"),
        "anova3" => ["rm_a", "rm_b", "rm_c"]
            .iter()
            .any(|k| case.params.get(*k).and_then(serde_json::Value::as_bool) == Some(true)),
        "nested_t" | "nested_anova" => true,
        _ => false,
    };
    mixed && matches!(base, "f" | "mixed_f")
}

/// Absolute floor of a quantity (rounding noise of double precision at the data's scale).
/// Units: `d` location in data units, `ds` shift-invariant quantity in data units, `d2`
/// squared data units, `x` location in X units, `s` slope; none: dimensionless.
pub fn floor(unit: Option<&str>, s: &Scales) -> f64 {
    let n = s.n.max(1) as f64;
    let c = 1e3 * f64::EPSILON * n;
    match unit {
        Some("d") => c * s.y,
        Some("ds") => c * s.spread,
        Some("d2") => c * n * s.spread * s.spread,
        Some("x") => c * s.x,
        Some("s") => {
            if s.x_range > 0.0 {
                c * s.spread / s.x_range
            } else {
                0.0
            }
        }
        _ => c,
    }
}

/// Effect of the rounding of the input values (ε·|y| each) on a quantity, for a reference
/// computed from exact decimal data (NIST certified values).
pub fn input_rounding(unit: Option<&str>, s: &Scales) -> f64 {
    let c = 1e3 * f64::EPSILON * (s.n.max(1) as f64);
    let kappa = if s.spread > 0.0 { (s.y / s.spread).max(1.0) } else { 1.0 };
    match unit {
        Some("d" | "ds") => c * s.y,
        Some("d2") => c * s.y * s.spread * s.n.max(1) as f64,
        Some("x") => c * s.x,
        Some("s") => {
            if s.x_range > 0.0 {
                c * s.y / s.x_range
            } else {
                0.0
            }
        }
        _ => c * kappa,
    }
}

/// Unit used for the floor of a quantity: the unit recorded by the extractor, except that
/// quantities which do not change when a constant is added to the data are measured with
/// the spread ("ds") even when they are in data units.
pub fn floor_unit<'a>(case: &Case, key: &str, recorded: Option<&'a str>) -> Option<&'a str> {
    if recorded != Some("d") {
        return recorded;
    }
    if case.analysis == "bland_altman" {
        return Some("ds");
    }
    let base = key.split('.').next().unwrap_or(key);
    let wilcoxon_location = case.analysis == "one_sample"
        && case.params.get("test").and_then(|v| v.as_str()) == Some("wilcoxon");
    let shift_invariant = match base {
        "diff" | "se" | "sd_diff" | "mean_diff" | "median_diff" | "hl" | "hl_ci_lo"
        | "hl_ci_hi" | "tost_ci_lo" | "tost_ci_hi" | "sd" | "sem" | "range" | "mad" | "mc_diff"
        | "mc_se" | "mc_ci_lo" | "mc_ci_hi" | "trend_slope" | "syx" | "se_intercept" | "adj_se"
        | "discrepancy" => true,
        "ci_lo" | "ci_hi" => {
            matches!(case.analysis.as_str(), "ttest" | "nested_t" | "nested_anova" | "equivalence")
                || (case.analysis == "one_sample" && !wilcoxon_location)
        }
        _ => false,
    };
    if shift_invariant { Some("ds") } else { recorded }
}

/// Verdict on one quantity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyCheck {
    /// Key.
    pub key: String,
    /// Variance's value.
    pub variance: Num,
    /// Reference value.
    pub reference: Num,
    /// Within tolerance.
    pub ok: bool,
    /// Error divided by the tolerance (> 1: outside).
    pub ratio: f64,
    /// Relative error |v − r| / max(|v|, |r|).
    pub rel_error: f64,
    /// How the values were compared.
    pub how: String,
}

/// Compares one value.
pub fn check_value(
    key: &str,
    variance: Num,
    reference: Num,
    rel: f64,
    floor: f64,
    shown: Option<u8>,
) -> KeyCheck {
    let mk = |ok: bool, ratio: f64, rel_error: f64, how: &str| KeyCheck {
        key: key.to_string(),
        variance,
        reference,
        ok,
        ratio,
        rel_error,
        how: how.to_string(),
    };
    let finite = |n: Num| matches!(n, Num::Value(_));
    match (finite(variance), finite(reference)) {
        (false, false) => {
            let opposite = matches!(
                (variance, reference),
                (Num::PosInf, Num::NegInf) | (Num::NegInf, Num::PosInf)
            );
            return if opposite {
                mk(false, f64::INFINITY, f64::INFINITY, "opposite infinities")
            } else {
                mk(true, 0.0, 0.0, "non-finite on both sides")
            };
        }
        (true, false) => {
            return mk(false, f64::INFINITY, f64::INFINITY, "Variance finite, reference not");
        }
        (false, true) => {
            return mk(false, f64::INFINITY, f64::INFINITY, "reference finite, Variance not");
        }
        _ => {}
    }
    let (g, r) = (variance.f64(), reference.f64());
    let diff = (g - r).abs();
    let big = g.abs().max(r.abs());
    let rel_error = if big > 0.0 { diff / big } else { 0.0 };
    let mut tol = rel * big + floor;
    let mut how = "relative";
    if let Some(sig) = shown
        && big > 0.0
    {
        let mag = big.log10().floor();
        let half_unit = 0.5 * 10f64.powf(mag - (f64::from(sig) - 1.0));
        tol += half_unit * (1.0 + 1e-9);
        how = "displayed digits";
    }
    if is_p(key) {
        if g < 1e-300 && r < 1e-300 {
            return mk(true, 0.0, rel_error, "P below 1e-300 on both sides");
        }
        if g > 0.0 && r > 0.0 && shown.is_none() {
            let log_err = (g.ln() - r.ln()).abs();
            if log_err <= rel {
                return mk(true, log_err / rel, rel_error, "P, log scale");
            }
        }
    }
    let ratio = if tol > 0.0 {
        diff / tol
    } else if diff == 0.0 {
        0.0
    } else {
        f64::INFINITY
    };
    mk(diff <= tol, ratio, rel_error, how)
}

/// Overall verdict on a case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// Every compared quantity agrees.
    Agree,
    /// At least one quantity differs (or is missing from Variance's results).
    Differ,
    /// Both engines refuse the data.
    BothRefuse,
    /// Only Variance refuses the data.
    VarianceRefuses,
    /// Only the reference refuses the data.
    ReferenceRefuses,
    /// The reference does not cover this variant.
    NotCovered,
    /// Variance's results could not be read (validator problem).
    Unreadable,
}

impl Verdict {
    /// Whether the verdict counts as a discrepancy.
    pub fn is_discrepancy(self) -> bool {
        matches!(
            self,
            Verdict::Differ
                | Verdict::VarianceRefuses
                | Verdict::ReferenceRefuses
                | Verdict::Unreadable
        )
    }

    /// Label for the report.
    pub fn label(self) -> &'static str {
        match self {
            Verdict::Agree => "agree",
            Verdict::Differ => "differ",
            Verdict::BothRefuse => "both refuse",
            Verdict::VarianceRefuses => "Variance refuses only",
            Verdict::ReferenceRefuses => "reference refuses only",
            Verdict::NotCovered => "not covered by reference",
            Verdict::Unreadable => "unreadable results",
        }
    }
}

/// Comparison of one case.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaseCheck {
    /// Case identifier.
    pub id: String,
    /// Analysis.
    pub analysis: String,
    /// Variant.
    pub variant: String,
    /// Shape of the data.
    pub shape: String,
    /// Reference: `R` or `NIST`.
    pub oracle: String,
    /// Verdict.
    pub verdict: Verdict,
    /// Quantities compared (all of them for a discrepancy, none for an agreement).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<KeyCheck>,
    /// Number of quantities compared.
    pub compared: usize,
    /// Quantities Variance gives but the reference does not.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub only_variance: Vec<String>,
    /// Largest error / tolerance ratio and its key.
    pub worst: Option<(String, f64)>,
    /// Messages (errors of either side).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub message: String,
}

/// Formats any non-empty error messages from Variance and the reference oracle.
fn combine_messages(variance: &Outcome, reference: &Outcome, oracle: &str) -> String {
    let mut m = Vec::new();
    if !variance.message.is_empty() {
        m.push(format!("Variance: {}", variance.message));
    }
    if !reference.message.is_empty() {
        m.push(format!("{oracle}: {}", reference.message));
    }
    m.join(" | ")
}

/// Checks whether a case ends early before comparing values (unsupported, unreadable or error).
fn status_verdict(
    variance: &Outcome,
    reference: &Outcome,
    oracle: &str,
) -> Option<(Verdict, String)> {
    if reference.status == Status::Unsupported {
        return Some((Verdict::NotCovered, reference.message.clone()));
    }
    if variance.status == Status::Error && variance.message.starts_with("extraction:") {
        return Some((Verdict::Unreadable, variance.message.clone()));
    }
    match (variance.status, reference.status) {
        (Status::Error, Status::Error) => {
            Some((Verdict::BothRefuse, combine_messages(variance, reference, oracle)))
        }
        (Status::Error, _) => {
            Some((Verdict::VarianceRefuses, combine_messages(variance, reference, oracle)))
        }
        (_, Status::Error) => {
            Some((Verdict::ReferenceRefuses, combine_messages(variance, reference, oracle)))
        }
        _ => None,
    }
}

/// Compares a single quantity `key` (reference value `r`) against Variance's outcome.
#[expect(
    clippy::too_many_arguments,
    reason = "compares one reference quantity given case metadata, outcomes, scales and precision"
)]
fn check_key(
    case: &Case,
    variance: &Outcome,
    reference: &Outcome,
    oracle: &str,
    scales: &Scales,
    attainable: f64,
    key: &str,
    r: Num,
) -> KeyCheck {
    let mut rel = rel_tolerance(case, key).max(attainable);
    // An exponentiated estimate (odds or hazard ratio and its CI limits) carries the
    // absolute error of its exponent as a relative error: the relative tolerance of the
    // estimate is multiplied by |ln value| (exp(186) from an exponent known to 1e-8).
    let base = key.split('.').next().unwrap_or(key);
    if matches!(
        base,
        "or" | "or_ci_lo"
            | "or_ci_hi"
            | "hr"
            | "hr_ci_lo"
            | "hr_ci_hi"
            | "rr"
            | "rr_ci_lo"
            | "rr_ci_hi"
    ) && let Num::Value(v) = r
        && v > 0.0
        && v.is_finite()
    {
        rel *= v.ln().abs().max(1.0);
    }
    if let Some(&bound) = variance.above.get(key) {
        let ok = matches!(r, Num::Value(v) if v >= bound * (1.0 - rel));
        return KeyCheck {
            key: key.to_string(),
            variance: Num::Value(bound),
            reference: r,
            ok,
            ratio: if ok { 0.0 } else { f64::INFINITY },
            rel_error: 0.0,
            how: "Variance gives a lower bound".into(),
        };
    }
    let Some(&g) = variance.values.get(key) else {
        return KeyCheck {
            key: key.to_string(),
            variance: Num::Na,
            reference: r,
            ok: r.is_missing(),
            ratio: if r.is_missing() { 0.0 } else { f64::INFINITY },
            rel_error: f64::INFINITY,
            how: "absent from Variance's results".into(),
        };
    };
    let unit = floor_unit(case, key, variance.units.get(key).map(String::as_str));
    let fl = if unit == Some("x0") {
        // x0 = −a/b inherits the rounding noise of the slope b of its data set.
        let slope = key
            .strip_prefix("x_intercept")
            .and_then(|rest| variance.values.get(&format!("slope{rest}")));
        match slope {
            Some(Num::Value(b)) if *b != 0.0 => {
                g.f64().abs() * floor(Some("s"), scales) / b.abs() + floor(Some("x"), scales)
            }
            _ => floor(Some("x"), scales),
        }
    } else {
        floor(unit, scales)
    };
    // Certified values are exact for the decimal data, which double precision represents
    // to ε·|y| only: the rounding of the inputs themselves (κ = |y|/spread) is unavoidable
    // against such a reference, unlike against R which reads the same doubles.
    let fl = if oracle == "NIST" { fl.max(input_rounding(unit, scales)) } else { fl };
    let fl = fl.max(rel * interval_scale(case, key, &reference.values));
    let fl = match reference.values.get(&format!("__abs_tol.{key}")) {
        Some(Num::Value(v)) if v.is_finite() => fl.max(v.abs()),
        _ => fl,
    };
    let fl = if case.analysis == "contingency"
        && key == "p"
        && let Some(Num::Value(b)) = variance.values.get("__mc_sims")
        && *b > 0.0
    {
        let p_ref = match r {
            Num::Value(v) if v.is_finite() => v.clamp(0.0, 1.0),
            _ => 0.5,
        };
        let mc_tol = 6.0 * (p_ref * (1.0 - p_ref) / *b).sqrt() + 6.0 / (*b + 1.0);
        fl + mc_tol
    } else {
        fl
    };
    check_value(key, g, r, rel, fl, variance.shown.get(key).copied())
}

/// Compares Variance's outcome with a reference outcome.
pub fn check_case(case: &Case, variance: &Outcome, reference: &Outcome, oracle: &str) -> CaseCheck {
    let mut cc = CaseCheck {
        id: case.id.clone(),
        analysis: case.analysis.clone(),
        variant: case.variant.clone(),
        shape: case.shape.clone(),
        oracle: oracle.to_string(),
        verdict: Verdict::Agree,
        keys: Vec::new(),
        compared: 0,
        only_variance: Vec::new(),
        worst: None,
        message: String::new(),
    };
    if let Some((verdict, message)) = status_verdict(variance, reference, oracle) {
        cc.verdict = verdict;
        cc.message = message;
        return cc;
    }
    let scales = case.table.scales();
    // Precision the reference itself says is attainable for this fit (REML at a flat
    // optimum, residuals small next to the data); keys starting with "__" are metadata.
    let attainable =
        reference.values.get("__rel_tol").map(|v| v.f64()).filter(|v| v.is_finite()).unwrap_or(0.0);
    let checks: Vec<KeyCheck> = reference
        .values
        .iter()
        .filter(|(key, _)| !key.starts_with("__"))
        .map(|(key, &r)| check_key(case, variance, reference, oracle, &scales, attainable, key, r))
        .collect();
    cc.only_variance = variance
        .values
        .keys()
        .chain(variance.above.keys())
        .filter(|k| !k.starts_with("__") && !reference.values.contains_key(*k))
        .cloned()
        .collect();
    cc.compared = checks.len();
    cc.worst = checks
        .iter()
        .filter(|k| k.ratio.is_finite() || !k.ok)
        .max_by(|a, b| a.ratio.total_cmp(&b.ratio))
        .map(|k| (k.key.clone(), k.ratio));
    if checks.iter().any(|k| !k.ok) {
        cc.verdict = Verdict::Differ;
        cc.keys = checks;
    }
    cc
}

/// Compares every case, with the R outcomes and with the certified values of the case.
pub fn check_all(cases: &[Case], variance: &[Outcome], r: &[Outcome]) -> Vec<CaseCheck> {
    let var_by: BTreeMap<&str, &Outcome> = variance.iter().map(|o| (o.id.as_str(), o)).collect();
    let r_by: BTreeMap<&str, &Outcome> = r.iter().map(|o| (o.id.as_str(), o)).collect();
    let mut out = Vec::new();
    for case in cases {
        let Some(g) = var_by.get(case.id.as_str()) else { continue };
        if let Some(ro) = r_by.get(case.id.as_str()) {
            out.push(check_case(case, g, ro, "R"));
        }
        if !case.certified.is_empty() {
            let mut nist = Outcome::ok(&case.id);
            nist.values = case.certified.clone();
            out.push(check_case(case, g, &nist, "NIST"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p_keys() {
        for k in
            ["p", "p_f", "mc_p.A-B", "mc_p_raw.A-B", "tost_p_low", "lr_p", "pw_padj.A-B", "sw_p.A"]
        {
            assert!(is_p(k), "{k}");
        }
        for k in ["pct.row", "pair_r", "pooled_slope", "p10.A"] {
            assert!(!is_p(k), "{k}");
        }
    }

    #[test]
    fn numerical_interval_bounds_use_the_interval_scale() {
        let case = |mc: &str| Case {
            id: "c".into(),
            analysis: "anova1".into(),
            variant: "v".into(),
            shape: "normal".into(),
            seed: 0,
            source: "generated".into(),
            table: crate::case::TableSpec::Column { columns: Vec::new(), titles: Vec::new() },
            params: [("mc_test".to_string(), serde_json::Value::from(mc))].into_iter().collect(),
            certified: BTreeMap::new(),
        };
        let r: BTreeMap<String, Num> = [
            ("mc_ci_lo.A-B".to_string(), Num::Value(2e-4)),
            ("mc_ci_hi.A-B".to_string(), Num::Value(1.9)),
        ]
        .into_iter()
        .collect();
        // Critical value from an integration: the bound near zero is compared at the scale
        // of the interval; a closed-form critical value (Bonferroni) keeps its own scale.
        assert_eq!(interval_scale(&case("dunnett_t3"), "mc_ci_lo.A-B", &r), 1.9);
        assert_eq!(interval_scale(&case("bonferroni"), "mc_ci_lo.A-B", &r), 0.0);
        assert_eq!(interval_scale(&case("dunnett_t3"), "mc_diff.A-B", &r), 0.0);
    }

    #[test]
    fn values() {
        let c = check_value("t", Num::Value(2.345), Num::Value(2.34537), 1e-9, 0.0, Some(4));
        assert!(c.ok);
        let c = check_value("t", Num::Value(2.346), Num::Value(2.34537), 1e-9, 0.0, Some(4));
        assert!(!c.ok);
        let c =
            check_value("p", Num::Value(1e-200), Num::Value(1.0000000001e-200), 1e-9, 0.0, None);
        assert!(c.ok);
        let c = check_value("x", Num::NaN, Num::PosInf, 1e-9, 0.0, None);
        assert!(c.ok);
        let c = check_value("x", Num::Value(1.0), Num::Na, 1e-9, 0.0, None);
        assert!(!c.ok);
        let c = check_value("d", Num::Value(1e-17), Num::Value(0.0), 1e-9, 1e-13, None);
        assert!(c.ok);
    }
}
