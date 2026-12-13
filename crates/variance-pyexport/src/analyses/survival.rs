//! Survival curves: Kaplan-Meier estimates and their bands, median survival, log-rank, trend
//! and Gehan-Breslow-Wilcoxon tests, hazard ratios, pairwise comparisons.

use super::{Ctx, p_adjust_function};
use crate::script::{
    Csv, CsvField, PyScript, find, find_prefix, interval, num, pynum, pynum_list, pystr,
    pystr_list, text, unique_names,
};
use crate::{Export, PyExportError};

/// Kaplan-Meier estimate of one group, one step per distinct time (events and censorings),
/// with the Greenwood sum and the log(−log) confidence band.
const KAPLAN_MEIER_PY: &str = r"def kaplan_meier(t, e):
    times = np.unique(t)
    n_risk = np.array([np.sum(t >= x) for x in times], dtype=float)
    n_event = np.array([np.sum((t == x) & (e == 1)) for x in times], dtype=float)
    s = np.cumprod(1 - n_event / n_risk)
    with np.errstate(divide='ignore', invalid='ignore'):
        greenwood = np.cumsum(np.where(n_risk > n_event,
                                       n_event / (n_risk * (n_risk - n_event)), 0.0))
        inside = (s > 0) & (s < 1)
        eta = np.log(-np.log(s))
        se_eta = np.sqrt(greenwood) / np.abs(np.log(s))
        lower = np.where(inside, np.exp(-np.exp(eta + Z * se_eta)), s)
        upper = np.where(inside, np.exp(-np.exp(eta - Z * se_eta)), s)
    return dict(time=times, n_risk=n_risk, n_event=n_event, surv=s, greenwood=greenwood,
                lower=lower, upper=upper)";

/// Exports a Kaplan-Meier survival analysis to CSV + Python.
pub(crate) fn export_survival(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    let groups = variance_analysis::input::survival_groups(t, &ctx.input.datasets)
        .map_err(|e| PyExportError::Data(e.to_string()))?;
    let titles: Vec<String> = groups.iter().map(|g| g.0.clone()).collect();
    let names = unique_names(&titles);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Time".to_string(), "Event".to_string(), "Group".to_string()]);
    for ((_, obs), name) in groups.iter().zip(&names) {
        for o in obs {
            csv.row(&[
                CsvField::Num(Some(o.time)),
                CsvField::Num(Some(if o.event { 1.0 } else { 0.0 })),
                CsvField::Text(name),
            ]);
        }
    }
    let percent = ctx.b("percent", true);
    let death = ctx.s("plot", "survival") == "death";
    let errors = ctx.s("errors", "none");
    let scale = if percent { 100.0 } else { 1.0 };
    let mut s = ctx.script("Analyse de survie (Kaplan-Meier)", "Survival analysis (Kaplan-Meier)");
    s.section("Les sujets", "The subjects");
    s.note(
        "Une ligne par sujet : Time = durée de suivi, Event = 1 pour un événement (décès…), 0 \
         pour un sujet censuré, Group = groupe.",
        "One line per subject: Time = follow-up time, Event = 1 for an event (death…), 0 for a \
         censored subject, Group = group.",
    );
    s.code(&format!(
        "groups = {}\ngroup_of = np.array(raw_cols['Group'])\ntime = col_nums('Time')\n\
         event = col_nums('Event')\nCONF = {}\nZ = stats.norm.ppf(0.5 + CONF / 2)",
        pystr_list(&names),
        pynum(ctx.conf())
    ));
    let max_times: Vec<f64> = groups
        .iter()
        .map(|(_, obs)| obs.iter().fold(0.0_f64, |m, o| m.max(o.time.abs())))
        .collect();
    kaplan_meier(ctx, &mut s, &names, &titles, &max_times, errors, death, scale);
    medians(ctx, &mut s, &names, &titles);
    if names.len() >= 2 {
        comparison(ctx, &mut s, &titles);
    }
    Ok(Export { script: s.finish(), data: csv.finish() })
}

/// Emits the Kaplan-Meier curves as Variance shows them and compares them step by step.
#[allow(clippy::too_many_arguments)]
fn kaplan_meier(
    ctx: &Ctx<'_>,
    s: &mut PyScript,
    names: &[String],
    titles: &[String],
    max_times: &[f64],
    errors: &str,
    death: bool,
    scale: f64,
) {
    s.section("Courbes de Kaplan-Meier", "Kaplan-Meier curves");
    s.note(
        "Survie de Kaplan-Meier S(t) = Π (1 − d/n) sur les temps distincts (d événements parmi n \
         sujets encore à risque), un palier par temps distinct (événements et censures). Bande \
         de confiance log(−log), celle de Variance : log(−log S) ± z·√(Σ d/(n(n − d))) / \
         |log S| (égale à la survie là où elle vaut 0 ou 1).",
        "Kaplan-Meier survival S(t) = Π (1 − d/n) over the distinct times (d events among n \
         subjects still at risk), one step per distinct time (events and censorings). \
         Confidence band of the log(−log) type, Variance's: log(−log S) ± z·√(Σ d/(n(n − d))) \
         / |log S| (equal to the survival where it is 0 or 1).",
    );
    s.code(KAPLAN_MEIER_PY);
    s.code(
        "fits = {g: kaplan_meier(time[group_of == g], event[group_of == g]) for g in groups}\n\
         for g, fit in fits.items():\n\
         \x20   print(g)\n\
         \x20   print(np.column_stack([fit['time'], fit['n_risk'], fit['n_event'], fit['surv'],\n\
         \x20                          fit['lower'], fit['upper']]))",
    );
    let (fr_shown, en_shown) = if death {
        ("probabilité de décès (1 − survie)", "probability of death (1 − survival)")
    } else {
        ("probabilité de survie", "probability of survival")
    };
    let (fr_unit, en_unit) = if scale > 1.0 {
        ("en pourcentage", "as a percentage")
    } else {
        ("en fraction", "as a fraction")
    };
    let (fr_band, en_band, band) = match errors {
        "se" => (
            ", avec des bandes de ± une erreur standard de Greenwood, S·√(Σ d/(n(n − d))), \
             ramenées dans [0 ; 1]",
            ", with bands of ± one Greenwood standard error, S·√(Σ d/(n(n − d))), brought back \
             into [0; 1]",
            "    se = fit['surv'] * np.sqrt(fit['greenwood'])\n\
             \x20   lower = np.clip(fit['surv'] - se, 0, 1)\n\
             \x20   upper = np.clip(fit['surv'] + se, 0, 1)",
        ),
        "ci" => (
            ", avec les bandes de confiance log(−log)",
            ", with the log(−log) confidence bands",
            "    lower, upper = fit['lower'], fit['upper']",
        ),
        _ => ("", "", "    lower = upper = np.full(len(fit['surv']), np.nan)"),
    };
    s.note(
        &format!("curve_of() donne les paliers comme Variance les affiche : {fr_shown} {fr_unit}{fr_band}."),
        &format!("curve_of() gives the steps as Variance shows them: {en_shown} {en_unit}{en_band}."),
    );
    let shown = if death {
        "    return dict(time=fit['time'], surv=SCALE * (1 - fit['surv']), lower=SCALE * (1 - upper),\n\
         \x20               upper=SCALE * (1 - lower))"
    } else {
        "    return dict(time=fit['time'], surv=SCALE * fit['surv'], lower=SCALE * lower,\n\
         \x20               upper=SCALE * upper)"
    };
    s.code(&format!(
        "SCALE = {}\ndef curve_of(fit):\n{band}\n{shown}\n\ncurves = {{g: curve_of(fits[g]) for g in groups}}",
        pynum(scale)
    ));
    check_km_curves(ctx, s, names, titles, max_times, errors, scale);
}

/// Emits Variance's exported Kaplan-Meier curves and registers step-by-step comparison checks.
fn check_km_curves(
    ctx: &Ctx<'_>,
    s: &mut PyScript,
    names: &[String],
    titles: &[String],
    max_times: &[f64],
    errors: &str,
    scale: f64,
) {
    s.note(
        "Courbes affichées par Variance (copiées lors de l'export), un point par palier, sans \
         le point de départ (temps 0).",
        "Curves shown by Variance (copied at export), one point per step, without the starting \
         point (time 0).",
    );
    let mut items = Vec::new();
    let mut checked: Vec<(&String, &String, usize, bool, f64)> = Vec::new();
    for ((name, title), &max_time) in names.iter().zip(titles).zip(max_times) {
        let Some(curve) = ctx.req.book.curves.iter().find(|c| c.name == *title) else {
            continue;
        };
        let pts: Vec<(f64, f64)> = curve.points.iter().skip(1).copied().collect();
        let times: Vec<f64> = pts.iter().map(|p| p.0).collect();
        let surv: Vec<f64> = pts.iter().map(|p| p.1).collect();
        let mut item = format!(
            "    {}: dict(\n        time={},\n        surv={}",
            pystr(name),
            pynum_list(&times, 13),
            pynum_list(&surv, 13)
        );
        let bands = errors != "none" && curve.lower.len() == curve.points.len();
        if bands {
            let lo: Vec<f64> = curve.lower.iter().skip(1).map(|p| p.1).collect();
            let hi: Vec<f64> = curve.upper.iter().skip(1).map(|p| p.1).collect();
            item.push_str(&format!(
                ",\n        lower={},\n        upper={}",
                pynum_list(&lo, 14),
                pynum_list(&hi, 14)
            ));
        }
        item.push(')');
        items.push(item);
        checked.push((name, title, times.len(), bands, max_time));
    }
    s.code(&format!("variance_curves = {{\n{}\n}}", items.join(",\n")));
    s.note(
        "Pour chaque groupe : nombre de paliers, puis plus grand écart entre Python et Variance \
         sur les temps, la survie et les bandes (NaN si les nombres de paliers diffèrent).",
        "For each group: number of steps, then largest gap between Python and Variance on the \
         times, the survival and the bands (NaN when the numbers of steps differ).",
    );
    s.code(
        "def largest_gap(python, variance):\n\
         \x20   python, variance = np.asarray(python, float), np.asarray(variance, float)\n\
         \x20   if len(python) != len(variance):\n\
         \x20       return float('nan')\n\
         \x20   return float(np.max(np.abs(python - variance))) if len(python) else 0.0",
    );
    for (name, title, n, bands, max_time) in checked {
        let g = pystr(name);
        s.check_tol(
            format!("Kaplan-Meier ({title}): number of steps"),
            format!("len(curves[{g}]['time'])"),
            Some(n as f64),
            0.0,
            0.0,
        );
        s.check_tol(
            format!("Kaplan-Meier ({title}): times, largest gap with Variance"),
            format!("largest_gap(curves[{g}]['time'], variance_curves[{g}]['time'])"),
            Some(0.0),
            0.0,
            1e-9 * max_time.max(1e-300),
        );
        let parts: &[&str] = if bands { &["surv", "lower", "upper"] } else { &["surv"] };
        for part in parts {
            let what = match *part {
                "surv" => "survival",
                "lower" => "lower band",
                _ => "upper band",
            };
            s.check_tol(
                format!("Kaplan-Meier ({title}): {what}, largest gap with Variance"),
                format!("largest_gap(curves[{g}]['{part}'], variance_curves[{g}]['{part}'])"),
                Some(0.0),
                0.0,
                1e-9 * scale,
            );
        }
    }
}

/// Emits the median survival with its interval, and the counts of subjects.
fn medians(ctx: &Ctx<'_>, s: &mut PyScript, names: &[String], titles: &[String]) {
    s.section("Médiane de survie", "Median survival");
    s.note(
        "Médiane : premier temps d'événement où la survie descend à 50 % ou en dessous ; si la \
         courbe reste sur un plateau à exactement 50 %, Variance prend le début du plateau. Une \
         survie à 1e-9 près de 50 % compte pour 50 %. L'intervalle de confiance est lu de la \
         même façon sur les bandes log(−log) ; sa borne haute est infinie si la bande haute ne \
         descend jamais à 50 %.",
        "Median: first event time where the survival falls to 50% or below; when the curve \
         stays on a plateau at exactly 50%, Variance takes the start of the plateau. A survival \
         within 1e-9 of 50% counts as 50%. The confidence interval is read the same way on the \
         log(−log) bands; its upper limit is infinite when the upper band never falls to 50%.",
    );
    s.code(
        r"def median_of(fit):
    def first_half(curve):
        hit = np.nonzero((curve <= 0.5 + 1e-9) & (fit['n_event'] > 0))[0]
        return float(fit['time'][hit[0]]) if len(hit) else float('nan')
    m = first_half(fit['surv'])
    lo, hi = first_half(fit['lower']), first_half(fit['upper'])
    if math.isnan(lo):
        return dict(median=m, lo=float('nan'), hi=float('nan'))
    return dict(median=m, lo=lo, hi=float('inf') if math.isnan(hi) else hi)

medians = {g: median_of(fits[g]) for g in groups}
counts = {g: dict(n=int(np.sum(group_of == g)),
                  events=int(np.sum((group_of == g) & (event == 1))),
                  censored=int(np.sum((group_of == g) & (event == 0)))) for g in groups}
print(medians)
print(counts)",
    );
    let med = ctx.book().rows("Median survival");
    let summary = ctx.book().rows("Data summary");
    let summary_cols =
        ctx.book().tab("Data summary").map(|t| t.columns.clone()).unwrap_or_default();
    for (name, title) in names.iter().zip(titles) {
        let g = pystr(name);
        let row = find(med, title);
        if text(row, 0) != Some("Undefined") {
            s.check(
                format!("Median survival ({title})"),
                format!("medians[{g}]['median']"),
                num(row, 0),
            );
        }
        let (lo, hi) = interval(row, 1);
        s.check(format!("Median, CI lower limit ({title})"), format!("medians[{g}]['lo']"), lo);
        s.check(format!("Median, CI upper limit ({title})"), format!("medians[{g}]['hi']"), hi);
        if let Some(j) = summary_cols.iter().position(|c| c == title) {
            for (label, key) in [
                ("Number of subjects", "n"),
                ("Deaths or events", "events"),
                ("Number censored", "censored"),
            ] {
                s.check(
                    format!("{label} ({title})"),
                    format!("counts[{g}]['{key}']"),
                    num(find(summary, label), j),
                );
            }
        }
    }
}

/// Observed and expected events of each group and the variance matrix of the log-rank test.
const LOGRANK_PY: &str = r"def logrank(sub_groups, weight=lambda n: 1.0):
    # One term per distinct event time; weight(n) = 1 for the log-rank test.
    k = len(sub_groups)
    O, E, V = np.zeros(k), np.zeros(k), np.zeros((k, k))
    m = np.isin(group_of, sub_groups)
    for t0 in np.unique(time[m & (event == 1)]):
        at_risk = np.array([np.sum((group_of == g) & (time >= t0)) for g in sub_groups], float)
        d_j = np.array([np.sum((group_of == g) & (time == t0) & (event == 1))
                        for g in sub_groups], float)
        n, d = at_risk.sum(), d_j.sum()
        w = weight(n)
        O += w * d_j
        E += w * d * at_risk / n
        if n > 1:
            q = at_risk / n
            V += w * w * d * (n - d) / (n - 1) * (np.diag(q) - np.outer(q, q))
    return O, E, V

def logrank_chi2(O, E, V):
    # As R's survdiff: the groups with expected events, the first one left out.
    used = E > 0
    if used.sum() < 2:
        return 0.0, 0
    d = (O - E)[used][1:]
    return float(d @ np.linalg.solve(V[np.ix_(used, used)][1:, 1:], d)), int(used.sum()) - 1";

/// Emits the log-rank test, the test for trend, the Gehan-Breslow-Wilcoxon test, the hazard
/// ratios and the pairwise comparisons.
fn comparison(ctx: &Ctx<'_>, s: &mut PyScript, titles: &[String]) {
    s.section("Comparaison des courbes", "Comparison of the curves");
    s.note(
        "Test du log-rank : à chaque temps d'événement, événements observés et attendus (d·n_g/n) \
         de chaque groupe et leur matrice de variance hypergéométrique ; χ² = (O − E)ᵀ V⁻¹ (O − E) \
         sans un des groupes. Ses degrés de liberté sont le nombre de groupes ayant des \
         événements attendus, moins 1 (sans aucun événement : pas de test, comme le précise le \
         guide).",
        "Log-rank test: at each event time, observed and expected (d·n_g/n) events of each group \
         and their hypergeometric variance matrix; chi-square = (O − E)ᵀ V⁻¹ (O − E) without one \
         of the groups. Its degrees of freedom are the number of groups with expected events, \
         minus 1 (without any event: no test, as the guide says).",
    );
    s.code(LOGRANK_PY);
    s.code(
        r"O, E, V = logrank(groups)
results['lr_chi2'], results['lr_df'] = logrank_chi2(O, E, V)
results['lr_p'] = (float(stats.chi2.sf(results['lr_chi2'], results['lr_df']))
                   if results['lr_df'] > 0 else float('nan'))
print(results['lr_chi2'], results['lr_df'], results['lr_p'])
print(dict(observed=dict(zip(groups, O)), expected=dict(zip(groups, E))))",
    );
    let cmp = |h: &str| ctx.book().section("Curve comparison", h);
    let lr = cmp("Log-rank (Mantel-Cox) test");
    s.check("Log-rank: chi square", "results['lr_chi2']", num(find(lr, "Chi square"), 0));
    s.check("Log-rank: df", "results['lr_df']", num(find(lr, "df"), 0));
    s.check("Log-rank: P value", "results['lr_p']", num(find(lr, "P value"), 0));
    let oe = ctx.book().rows("Observed vs expected events");
    for (i, title) in titles.iter().enumerate() {
        let row = find(oe, title);
        s.check(format!("Observed events ({title})"), format!("O[{i}]"), num(row, 0));
        s.check(format!("Expected events ({title})"), format!("E[{i}]"), num(row, 1));
    }
    let trend = cmp("Log-rank test for trend");
    if !trend.is_empty() {
        s.note(
            "Test de tendance : les groupes reçoivent les scores 1, 2, 3… dans l'ordre des \
             colonnes ; χ² = (Σ score·(O − E))² / (scoreᵀ V score), à 1 ddl.",
            "Trend test: the groups get the scores 1, 2, 3… in the order of the columns; \
             chi-square = (Σ score·(O − E))² / (scoreᵀ V score), with 1 df.",
        );
        s.code(
            r"score = np.arange(1, len(groups) + 1, dtype=float)
results['trend_chi2'] = float(np.sum(score * (O - E)) ** 2 / (score @ V @ score))
results['trend_p'] = float(stats.chi2.sf(results['trend_chi2'], 1))",
        );
        s.check("Trend: chi square", "results['trend_chi2']", num(find(trend, "Chi square"), 0));
        s.check("Trend: P value", "results['trend_p']", num(find(trend, "P value"), 0));
    }
    let gbw = cmp("Gehan-Breslow-Wilcoxon test");
    if !gbw.is_empty() {
        s.note(
            "Test de Gehan-Breslow-Wilcoxon : comme le log-rank, mais chaque temps d'événement \
             est pondéré par le nombre de sujets encore à risque, ce qui donne plus de poids aux \
             premiers événements ; χ² avec une inverse généralisée (valeurs singulières sous \
             √ε fois la plus grande écartées, comme MASS::ginv dans R) sur les k − 1 premiers \
             groupes.",
            "Gehan-Breslow-Wilcoxon test: like the log-rank test, but each event time is \
             weighted by the number of subjects still at risk, which gives more weight to the \
             early events; chi-square with a generalized inverse (singular values below √ε \
             times the largest dropped, as MASS::ginv in R) on the first k − 1 groups.",
        );
        s.code(
            r"def ginv(m):
    u, sv, vt = np.linalg.svd(m)
    keep = sv > max(math.sqrt(np.finfo(float).eps) * sv[0], 0)
    return (vt[keep].T / sv[keep]) @ u[:, keep].T

Ow, Ew, Vw = logrank(groups, weight=lambda n: n)
dw = (Ow - Ew)[:-1]
results['gbw_chi2'] = float(dw @ ginv(Vw[:-1, :-1]) @ dw)
results['gbw_df'] = results['lr_df']
results['gbw_p'] = (float(stats.chi2.sf(results['gbw_chi2'], results['gbw_df']))
                    if results['gbw_df'] > 0 else float('nan'))",
        );
        s.check(
            "Gehan-Breslow-Wilcoxon: chi square",
            "results['gbw_chi2']",
            num(find(gbw, "Chi square"), 0),
        );
        s.check("Gehan-Breslow-Wilcoxon: df", "results['gbw_df']", num(find(gbw, "df"), 0));
        s.check(
            "Gehan-Breslow-Wilcoxon: P value",
            "results['gbw_p']",
            num(find(gbw, "P value"), 0),
        );
    }
    hazard_ratios(ctx, s);
    pairwise(ctx, s);
}

/// Emits the hazard ratios of two groups (Mantel-Haenszel and log-rank).
fn hazard_ratios(ctx: &Ctx<'_>, s: &mut PyScript) {
    let hr = ctx.book().rows("Hazard ratio");
    if hr.is_empty() {
        return;
    }
    s.section("Rapport des risques", "Hazard ratio");
    s.note(
        "Rapport des risques du premier groupe sur le second, de deux façons : Mantel-Haenszel, \
         exp((O1 − E1)/V), intervalle exp(± z/√V) ; log-rank, (O1/E1)/(O2/E2), intervalle sur \
         son logarithme avec l'erreur standard √(1/E1 + 1/E2).",
        "Hazard ratio of the first group to the second, in two ways: Mantel-Haenszel, \
         exp((O1 − E1)/V), interval exp(± z/√V); log-rank, (O1/E1)/(O2/E2), interval on its \
         logarithm with the standard error √(1/E1 + 1/E2).",
    );
    s.code(
        r"l = (O[0] - E[0]) / V[0, 0]
results['hr_mh'] = math.exp(l)
results['hr_mh_ci_lo'] = math.exp(l - Z / math.sqrt(V[0, 0]))
results['hr_mh_ci_hi'] = math.exp(l + Z / math.sqrt(V[0, 0]))
se_log_hr = math.sqrt(1 / E[0] + 1 / E[1])
with np.errstate(divide='ignore'):  # a group without events: ratio of 0 or infinite
    results['hr_lr'] = float((O[0] / E[0]) / (O[1] / E[1]))
    log_hr = float(np.log(results['hr_lr']))
results['hr_lr_ci_lo'] = math.exp(log_hr - Z * se_log_hr)
results['hr_lr_ci_hi'] = math.exp(log_hr + Z * se_log_hr)",
    );
    for (prefix, key, label) in
        [("Mantel-Haenszel:", "hr_mh", "Mantel-Haenszel"), ("Log-rank:", "hr_lr", "Log-rank")]
    {
        let row = find_prefix(hr, prefix);
        s.check(format!("Hazard ratio ({label})"), format!("results['{key}']"), num(row, 0));
        let (lo, hi) = interval(row, 1);
        s.check(
            format!("Hazard ratio ({label}), CI lower limit"),
            format!("results['{key}_ci_lo']"),
            lo,
        );
        s.check(
            format!("Hazard ratio ({label}), CI upper limit"),
            format!("results['{key}_ci_hi']"),
            hi,
        );
    }
}

/// Emits the log-rank tests of each pair of groups, with the correction of their P values.
fn pairwise(ctx: &Ctx<'_>, s: &mut PyScript) {
    let pw = ctx.book().rows("Pairwise comparisons");
    if pw.is_empty() {
        return;
    }
    let method = match ctx.s("correction", "bonferroni") {
        "holm_sidak" => "holm_sidak",
        "hochberg" => "hochberg",
        "fdr_bky" => "fdr_bky",
        "none" => "none",
        _ => "bonferroni",
    };
    s.section("Comparaisons deux à deux", "Pairwise comparisons");
    s.note(
        "Un test du log-rank pour chaque paire de groupes, puis correction des P ; seules les \
         paires qui peuvent être testées comptent dans la correction (comme dans Variance).",
        "One log-rank test for each pair of groups, then correction of the P values; only the \
         pairs that can be tested count in the correction (as in Variance).",
    );
    p_adjust_function(s);
    s.code(&format!(
        r"pairs = [(a, b) for a in range(len(groups)) for b in range(a + 1, len(groups))]
p_raw = []
for a, b in pairs:
    chi2, df = logrank_chi2(*logrank([groups[a], groups[b]]))
    p_raw.append(float(stats.chi2.sf(chi2, df)) if df > 0 else float('nan'))
p_raw = np.array(p_raw)
ok = np.isfinite(p_raw)
p_adj = np.full(len(p_raw), np.nan)
p_adj[ok] = p_adjust(p_raw[ok], {})
pairwise = {{f'{{groups[a]}} vs. {{groups[b]}}': dict(p_raw=p_raw[r], p_adj=p_adj[r])
            for r, (a, b) in enumerate(pairs)}}
print(pairwise)",
        pystr(method)
    ));
    for r in pw {
        if !r.label.contains(" vs. ") || r.cells.is_empty() {
            continue;
        }
        let at = |c: &str| format!("pairwise[{}]['{c}']", pystr(&r.label));
        s.check(format!("{} - P value", r.label), at("p_raw"), num(Some(r), 0));
        s.check(format!("{} - adjusted P", r.label), at("p_adj"), num(Some(r), 1));
    }
}
