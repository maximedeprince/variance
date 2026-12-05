//! Survival curves: Kaplan-Meier estimates and their bands, median survival, log-rank, trend
//! and Gehan-Breslow-Wilcoxon tests, hazard ratios, pairwise comparisons.

use super::mc::{adjust_expr, adjust_functions, adjust_note};
use super::{CH_SURVIVAL, Ctx};
use crate::book::{cell, find, find_prefix, interval, text};
use crate::data::{Csv, Field, read_block, unique_names};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::{Expected, Script};
use crate::{Export, RExportError};

/// R vector of numbers, wrapped on several lines.
fn vector(values: &[f64]) -> String {
    let items: Vec<String> = values.iter().map(|&v| rnum(v)).collect();
    let mut lines = Vec::new();
    let mut cur = String::new();
    for it in items {
        if !cur.is_empty() && cur.len() + it.len() > 70 {
            lines.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push_str(", ");
        }
        cur.push_str(&it);
    }
    lines.push(cur);
    format!("c({})", lines.join(",\n      "))
}

/// Emits Kaplan-Meier `survfit()` estimation and `curve_of()` scaling/band logic.
fn emit_kaplan_meier_fit(s: &mut Script, conf: &str, percent: bool, death: bool, errors: &str) {
    s.section("Courbes de Kaplan-Meier", "Kaplan-Meier curves");
    s.note(
        "survfit() estime la survie de chaque groupe, avec les intervalles de confiance de type \
         log(−log) (conf.type = \"log-log\"), ceux de Variance. Le tableau garde un palier \
         par temps distinct (événements et censures).",
        "survfit() estimates the survival of each group, with confidence intervals of the \
         log(−log) type (conf.type = \"log-log\"), Variance's. The table keeps one step per \
         distinct time (events and censorings).",
    );
    s.code(&format!(
        r#"fits <- lapply(setNames(groups, groups), function(g) {{
  survfit(Surv(Time, Event) ~ 1, data = data[data$Group == g, ], conf.type = "log-log",
          conf.int = {conf})
}})
for (g in groups) {{
  cat("\n", g, "\n")
  print(summary(fits[[g]], censored = TRUE))
}}"#
    ));
    let scale = if percent { 100.0 } else { 1.0 };
    s.note(
        &format!(
            "curve_of() donne les paliers comme Variance les affiche : {} {}{}.",
            if death { "probabilité de décès (1 − survie)" } else { "probabilité de survie" },
            if percent { "en pourcentage" } else { "en fraction" },
            match errors {
                "se" => {
                    ", avec des bandes de ± une erreur standard de Greenwood, \
                     S·√(Σ d/(n(n − d))), ramenées dans [0 ; 1]"
                }
                "ci" => {
                    ", avec les bandes de confiance log(−log) (égales à la survie là où elle \
                     vaut 0 ou 1)"
                }
                _ => "",
            }
        ),
        &format!(
            "curve_of() gives the steps as Variance shows them: {} {}{}.",
            if death { "probability of death (1 − survival)" } else { "probability of survival" },
            if percent { "as a percentage" } else { "as a fraction" },
            match errors {
                "se" => {
                    ", with bands of ± one Greenwood standard error, S·√(Σ d/(n(n − d))), \
                     brought back into [0; 1]"
                }
                "ci" => ", with the log(−log) confidence bands (equal to the survival where it is 0 or 1)",
                _ => "",
            }
        ),
    );
    let band_code = match errors {
        "se" => {
            r"  greenwood <- cumsum(ifelse(fit$n.risk > fit$n.event,
                              fit$n.event / (fit$n.risk * (fit$n.risk - fit$n.event)), 0))
  se <- s * sqrt(greenwood)
  lower <- pmin(1, pmax(0, s - se)); upper <- pmin(1, pmax(0, s + se))"
        }
        "ci" => {
            r"  lower <- ifelse(s > 0 & s < 1, fit$lower, s)
  upper <- ifelse(s > 0 & s < 1, fit$upper, s)
  lower <- pmin(1, pmax(0, lower)); upper <- pmin(1, pmax(0, upper))"
        }
        _ => "  lower <- rep(NA, length(s)); upper <- rep(NA, length(s))",
    };
    let shown = if death {
        "  list(time = fit$time, surv = scale * (1 - s), lower = scale * (1 - upper),\n       upper = scale * (1 - lower))"
    } else {
        "  list(time = fit$time, surv = scale * s, lower = scale * lower, upper = scale * upper)"
    };
    s.code(&format!(
        "scale <- {}\ncurve_of <- function(fit) {{\n  s <- fit$surv\n{band_code}\n{shown}\n}}\ncurves \
         <- lapply(fits, curve_of)",
        rnum(scale)
    ));
}

/// Embeds Variance's survival curves in the script and records step/gap checks against R.
fn emit_curve_checks(
    ctx: &Ctx<'_>,
    s: &mut Script,
    max_times: &[(String, f64)],
    names: &[String],
    titles: &[String],
    errors: &str,
    scale: f64,
) {
    s.note(
        "Courbes affichées par Variance (copiées lors de l'export), un point par palier ; le \
         point de départ (temps 0) est omis.",
        "Curves shown by Variance (copied at export), one point per step; the starting point \
         (time 0) is left out.",
    );
    let mut var_lines = Vec::new();
    let mut curve_checks: Vec<(String, String, usize, bool)> = Vec::new();
    for (name, title) in names.iter().zip(titles) {
        let Some(curve) = ctx.book.book.curves.iter().find(|c| c.name == *title) else {
            continue;
        };
        let pts: Vec<(f64, f64)> = curve.points.iter().skip(1).copied().collect();
        let time: Vec<f64> = pts.iter().map(|p| p.0).collect();
        let surv: Vec<f64> = pts.iter().map(|p| p.1).collect();
        let mut item = format!(
            "  {} = list(\n    time = {},\n    surv = {}",
            rstr(name),
            vector(&time),
            vector(&surv)
        );
        let bands = errors != "none" && curve.lower.len() == curve.points.len();
        if bands {
            let lo: Vec<f64> = curve.lower.iter().skip(1).map(|p| p.1).collect();
            let hi: Vec<f64> = curve.upper.iter().skip(1).map(|p| p.1).collect();
            item.push_str(&format!(",\n    lower = {},\n    upper = {}", vector(&lo), vector(&hi)));
        }
        item.push(')');
        var_lines.push(item);
        curve_checks.push((name.clone(), title.clone(), time.len(), bands));
    }
    s.code(&format!("variance_curves <- list(\n{}\n)", var_lines.join(",\n")));
    s.note(
        "Pour chaque groupe : nombre de paliers, puis plus grand écart entre R et Variance sur \
         les temps, la survie et les bandes (NA si les nombres de paliers diffèrent).",
        "For each group: number of steps, then largest gap between R and Variance on the \
         times, the survival and the bands (NA when the numbers of steps differ).",
    );
    s.code(
        r"largest_gap <- function(r, variance) {
  if (length(r) != length(variance)) return(NA)
  if (length(r) == 0) return(0)
  max(abs(r - variance))
}
for (g in groups) {
  results$km_t[[g]] <- setNames(curves[[g]]$time, seq_along(curves[[g]]$time))
  results$km_s[[g]] <- setNames(curves[[g]]$surv / scale, seq_along(curves[[g]]$time))
}",
    );
    for (name, title, n, bands) in &curve_checks {
        let max_time = max_times.iter().find(|g| g.0 == *title).map_or(1.0, |g| g.1);
        let r = rstr(name);
        s.check(
            format!("Kaplan-Meier ({title}): number of steps"),
            format!("length(curves[[{r}]]$time)"),
            Expected::Value(*n as f64),
        );
        s.check_tol(
            format!("Kaplan-Meier ({title}): times, largest gap with Variance"),
            format!("largest_gap(curves[[{r}]]$time, variance_curves[[{r}]]$time)"),
            Expected::Value(0.0),
            0.0,
            1e-9 * max_time.max(1e-300),
        );
        s.check_tol(
            format!("Kaplan-Meier ({title}): survival, largest gap with Variance"),
            format!("largest_gap(curves[[{r}]]$surv, variance_curves[[{r}]]$surv)"),
            Expected::Value(0.0),
            0.0,
            1e-9 * scale,
        );
        if *bands {
            for b in ["lower", "upper"] {
                s.check_tol(
                    format!("Kaplan-Meier ({title}): {b} band, largest gap with Variance"),
                    format!("largest_gap(curves[[{r}]]${b}, variance_curves[[{r}]]${b})"),
                    Expected::Value(0.0),
                    0.0,
                    1e-9 * scale,
                );
            }
        }
    }
}

/// Emits median survival, confidence intervals, subject/event counts and their checks.
fn emit_medians(ctx: &Ctx<'_>, s: &mut Script, names: &[String], titles: &[String]) {
    s.section("Médiane de survie", "Median survival");
    s.note(
        "Médiane : premier temps d'événement où la survie descend à 50 % ou en dessous ; si la \
         courbe reste sur un plateau à exactement 50 %, Variance prend le début du plateau \
         (survfit en prendrait le milieu). Une survie à 1e-9 près de 50 % compte pour 50 %. \
         L'intervalle de confiance est lu de la même façon sur les bandes log(−log) ; sa borne \
         haute est infinie si la bande haute ne descend jamais à 50 %.",
        "Median: first event time where the survival falls to 50% or below; when the curve \
         stays on a plateau at exactly 50%, Variance takes the start of the plateau (survfit \
         would take its middle). A survival within 1e-9 of 50% counts as 50%. The confidence \
         interval is read the same way on the log(−log) bands; its upper limit is infinite when \
         the upper band never falls to 50%.",
    );
    s.code(
        r#"median_of <- function(fit) {
  s <- fit$surv
  first_half <- function(curve) {
    i <- which(curve <= 0.5 + 1e-9 & fit$n.event > 0)
    if (length(i)) fit$time[i[1]] else NA
  }
  m <- first_half(s)
  lo <- first_half(ifelse(s > 0 & s < 1, fit$lower, s))
  hi <- first_half(ifelse(s > 0 & s < 1, fit$upper, s))
  if (is.na(lo)) return(c(median = m, lo = NaN, hi = NaN))
  c(median = m, lo = lo, hi = if (is.na(hi)) Inf else hi)
}
medians <- t(sapply(fits, median_of))
print(medians)
counts <- t(sapply(groups, function(g) {
  ev <- data$Event[data$Group == g]
  c(n = length(ev), events = sum(ev == 1), censored = sum(ev == 0))
}))
rownames(counts) <- groups
print(counts)
results$median <- medians[, "median"]
results$median_ci_lo <- medians[, "lo"]
results$median_ci_hi <- medians[, "hi"]
results$n <- counts[, "n"]
results$events <- counts[, "events"]
results$censored <- counts[, "censored"]"#,
    );
    let med = ctx.book.rows("Median survival");
    let summary = ctx.book.rows("Data summary");
    let summary_cols = ctx.book.columns("Data summary");
    for (name, title) in names.iter().zip(titles) {
        let r = rstr(name);
        let row = find(med, title);
        let m = match text(row, 0) {
            Some("Undefined") => Expected::Value(f64::NAN),
            _ => cell(row, 0),
        };
        s.check(format!("Median survival ({title})"), format!("medians[{r}, \"median\"]"), m);
        let (lo, hi) = interval(row, 1);
        s.check(format!("Median CI, lower limit ({title})"), format!("medians[{r}, \"lo\"]"), lo);
        s.check(format!("Median CI, upper limit ({title})"), format!("medians[{r}, \"hi\"]"), hi);
        if let Some(j) = summary_cols.iter().position(|c| c == title) {
            for (label, key) in [
                ("Number of subjects", "n"),
                ("Deaths or events", "events"),
                ("Number censored", "censored"),
            ] {
                s.check(
                    format!("{label} ({title})"),
                    format!("counts[{r}, \"{key}\"]"),
                    cell(find(summary, label), j),
                );
            }
        }
    }
}

/// Exports a Kaplan-Meier survival analysis results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    let groups = variance_analysis::input::survival_groups(t, &ctx.input.datasets)
        .map_err(|e| RExportError::Data(e.to_string()))?;
    let titles: Vec<String> = groups.iter().map(|g| g.0.clone()).collect();
    let names = unique_names(&titles);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Time".to_string(), "Event".to_string(), "Group".to_string()]);
    for ((_, obs), name) in groups.iter().zip(&names) {
        for o in obs {
            csv.line(&[
                Field::Num(Some(o.time)),
                Field::Num(Some(if o.event { 1.0 } else { 0.0 })),
                Field::Text(name),
            ]);
        }
    }
    let data = csv.finish();
    let percent = ctx.params.bool("percent", true);
    let death = ctx.s("plot", "survival") == "death";
    let errors = ctx.s("errors", "none");
    let conf = rnum(ctx.conf());
    let scale = if percent { 100.0 } else { 1.0 };

    let mut s = ctx.script();
    s.package("survival");
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Une ligne par sujet : Time = durée de suivi, Event = 1 pour un événement (décès…), \
             0 pour un sujet censuré, Group = groupe.",
            "One line per subject: Time = follow-up time, Event = 1 for an event (death…), 0 for \
             a censored subject, Group = group.",
        ),
    );
    s.note(
        "Le paquet survival est fourni avec R (paquet « recommandé »).",
        "The survival package comes with R (\"recommended\" package).",
    );
    s.code(&format!(
        "library(survival)\ngroups <- {}\ndata$Group <- factor(data$Group, levels = \
         groups)\nresults <- list()",
        rstr_vec(&names)
    ));
    let max_times: Vec<(String, f64)> = groups
        .iter()
        .map(|(title, obs)| (title.clone(), obs.iter().fold(0.0_f64, |m, o| m.max(o.time.abs()))))
        .collect();
    emit_kaplan_meier_fit(&mut s, &conf, percent, death, &errors);
    emit_curve_checks(ctx, &mut s, &max_times, &names, &titles, &errors, scale);
    emit_medians(ctx, &mut s, &names, &titles);
    if names.len() >= 2 {
        comparison(ctx, &mut s, &names, &titles, &conf);
    }
    Ok(ctx.finish(
        s,
        ctx.tr("Analyse de survie (Kaplan-Meier)", "Survival analysis (Kaplan-Meier)").to_string(),
        CH_SURVIVAL,
        data,
    ))
}

/// Emits Mantel-Haenszel and log-rank hazard ratios when present in the results book.
fn emit_hazard_ratios(ctx: &Ctx<'_>, s: &mut Script, conf: &str) {
    let hr = ctx.book.rows("Hazard ratio");
    if hr.is_empty() {
        return;
    }
    s.section("Rapport des risques", "Hazard ratio");
    s.note(
        "Rapport des risques du premier groupe sur le second, de deux façons : \
         Mantel-Haenszel, exp((O1 − E1)/V), intervalle exp(± z/√V) ; log-rank, \
         (O1/E1)/(O2/E2), intervalle sur son logarithme avec l'erreur standard \
         √(1/E1 + 1/E2).",
        "Hazard ratio of the first group to the second, in two ways: Mantel-Haenszel, \
         exp((O1 − E1)/V), interval exp(± z/√V); log-rank, (O1/E1)/(O2/E2), interval on its \
         logarithm with the standard error √(1/E1 + 1/E2).",
    );
    s.code(&format!(
        r"z <- qnorm(0.5 + {conf} / 2)
v1 <- logrank$var[1, 1]
l <- (logrank$obs[1] - logrank$exp[1]) / v1
results$hr_mh <- exp(l)
results$hr_mh_ci_lo <- exp(l - z / sqrt(v1))
results$hr_mh_ci_hi <- exp(l + z / sqrt(v1))
results$hr_lr <- (logrank$obs[1] / logrank$exp[1]) / (logrank$obs[2] / logrank$exp[2])
se_log_hr <- sqrt(1 / logrank$exp[1] + 1 / logrank$exp[2])
results$hr_lr_ci_lo <- exp(log(results$hr_lr) - z * se_log_hr)
results$hr_lr_ci_hi <- exp(log(results$hr_lr) + z * se_log_hr)"
    ));
    for (prefix, key, label) in
        [("Mantel-Haenszel:", "hr_mh", "Mantel-Haenszel"), ("Log-rank:", "hr_lr", "Log-rank")]
    {
        let row = find_prefix(hr, prefix);
        s.check(format!("Hazard ratio ({label})"), format!("results${key}"), cell(row, 0));
        let (lo, hi) = interval(row, 1);
        s.check(
            format!("Hazard ratio ({label}), CI lower limit"),
            format!("results${key}_ci_lo"),
            lo,
        );
        s.check(
            format!("Hazard ratio ({label}), CI upper limit"),
            format!("results${key}_ci_hi"),
            hi,
        );
    }
}

/// Emits pairwise log-rank comparisons with multiplicity adjustment when present.
fn emit_pairwise(ctx: &Ctx<'_>, s: &mut Script) {
    let pw = ctx.book.rows("Pairwise comparisons");
    if pw.is_empty() {
        return;
    }
    let method = match ctx.params.str("correction", "bonferroni") {
        "holm_sidak" => "holm_sidak",
        "hochberg" => "hochberg",
        "fdr_bky" => "fdr_bky",
        "none" => "none",
        _ => "bonferroni",
    };
    s.section("Comparaisons deux à deux", "Pairwise comparisons");
    s.note(
        "Un test du log-rank pour chaque paire de groupes, puis correction des P.",
        "One log-rank test for each pair of groups, then correction of the P values.",
    );
    adjust_functions(s, method);
    adjust_note(s, method);
    s.code(&format!(
        r#"pairs <- t(combn(length(groups), 2))
p_raw <- apply(pairs, 1, function(ij) {{
  sub <- droplevels(data[data$Group %in% groups[ij], ])
  test <- survdiff(Surv(Time, Event) ~ Group, data = sub)
  df <- sum(test$exp > 0) - 1
  if (df > 0) pchisq(test$chisq, df, lower.tail = FALSE) else NaN
}})
# {only}
ok <- is.finite(p_raw)
p_adj <- rep(NaN, length(p_raw))
p_adj[ok] <- {adj}
pairwise <- data.frame(p_raw = p_raw, p_adj = p_adj)
rownames(pairwise) <- paste(groups[pairs[, 1]], "vs.", groups[pairs[, 2]])
print(pairwise)
pair_keys <- paste0(groups[pairs[, 1]], "-", groups[pairs[, 2]])
results$pw_p <- setNames(pairwise$p_raw, pair_keys)
results$pw_padj <- setNames(pairwise$p_adj, pair_keys)"#,
        adj = adjust_expr(method, "p_raw[ok]"),
        only = ctx.tr(
            "Seules les paires qui peuvent être testées comptent dans la correction (comme \
             dans Variance).",
            "Only the pairs that can be tested count in the correction (as in Variance)."
        )
    ));
    for r in pw {
        if !r.label.contains(" vs. ") || r.cells.is_empty() {
            continue;
        }
        let at = |c: &str| format!("pairwise[{}, \"{c}\"]", rstr(&r.label));
        s.check(format!("{} - P value", r.label), at("p_raw"), cell(Some(r), 0));
        s.check(format!("{} - adjusted P", r.label), at("p_adj"), cell(Some(r), 1));
    }
}

/// Emits log-rank, trend, Gehan-Breslow-Wilcoxon, hazard ratio and pairwise curve comparisons.
fn comparison(ctx: &Ctx<'_>, s: &mut Script, names: &[String], titles: &[String], conf: &str) {
    let k = names.len();
    s.section("Comparaison des courbes", "Comparison of the curves");
    s.note(
        "Test du log-rank (survdiff). Ses degrés de liberté sont le nombre de groupes ayant des \
         événements attendus, moins 1 (sans aucun événement : pas de test, comme le précise le \
         guide).",
        "Log-rank test (survdiff). Its degrees of freedom are the number of groups with \
         expected events, minus 1 (without any event: no test, as the guide says).",
    );
    s.code(
        r"logrank <- survdiff(Surv(Time, Event) ~ Group, data = data)
print(logrank)
df_lr <- max(0, sum(logrank$exp > 0) - 1)
results$lr_chi2 <- logrank$chisq
results$lr_df <- df_lr
results$lr_p <- if (df_lr > 0) pchisq(logrank$chisq, df_lr, lower.tail = FALSE) else NaN
results$obs <- setNames(logrank$obs, groups)
results$exp <- setNames(logrank$exp, groups)",
    );
    let cmp = |h: &str| ctx.book.section("Curve comparison", h);
    let lr = cmp("Log-rank (Mantel-Cox) test");
    s.check("Log-rank: chi square", "results$lr_chi2", cell(find(lr, "Chi square"), 0));
    s.check("Log-rank: df", "results$lr_df", cell(find(lr, "df"), 0));
    s.check("Log-rank: P value", "results$lr_p", cell(find(lr, "P value"), 0));
    let oe = ctx.book.rows("Observed vs expected events");
    for (name, title) in names.iter().zip(titles) {
        let row = find(oe, title);
        s.check(
            format!("Observed events ({title})"),
            format!("results$obs[{}]", rstr(name)),
            cell(row, 0),
        );
        s.check(
            format!("Expected events ({title})"),
            format!("results$exp[{}]", rstr(name)),
            cell(row, 1),
        );
    }
    let trend = cmp("Log-rank test for trend");
    if !trend.is_empty() {
        s.note(
            "Test de tendance : les groupes reçoivent les scores 1, 2, 3… dans l'ordre des \
             colonnes ; χ² = (Σ score·(O − E))² / (scoreᵀ V score), V étant la matrice de \
             variance du log-rank, à 1 ddl.",
            "Trend test: the groups get the scores 1, 2, 3… in the order of the columns; \
             chi-square = (Σ score·(O − E))² / (scoreᵀ V score), V being the variance matrix of \
             the log-rank test, with 1 df.",
        );
        s.code(
            r"score <- seq_along(groups)
results$trend_chi2 <- sum(score * (logrank$obs - logrank$exp))^2 /
  as.numeric(t(score) %*% logrank$var %*% score)
results$trend_p <- pchisq(results$trend_chi2, 1, lower.tail = FALSE)",
        );
        s.check("Trend: chi square", "results$trend_chi2", cell(find(trend, "Chi square"), 0));
        s.check("Trend: P value", "results$trend_p", cell(find(trend, "P value"), 0));
    }
    let gbw = cmp("Gehan-Breslow-Wilcoxon test");
    if !gbw.is_empty() {
        s.note(
            "Test de Gehan-Breslow-Wilcoxon : comme le log-rank, mais chaque temps d'événement \
             est pondéré par le nombre de sujets encore à risque, ce qui donne plus de poids aux \
             premiers événements. survdiff(rho = 1) calculerait une autre pondération (Peto) : \
             la somme est écrite ici, avec la variance hypergéométrique et une inverse \
             généralisée (MASS::ginv).",
            "Gehan-Breslow-Wilcoxon test: like the log-rank test, but each event time is \
             weighted by the number of subjects still at risk, which gives more weight to the \
             early events. survdiff(rho = 1) would compute another weighting (Peto): the sum is \
             written here, with the hypergeometric variance and a generalized inverse \
             (MASS::ginv).",
        );
        s.code(&format!(
            r"k <- {k}
O <- rep(0, k); E <- rep(0, k); V <- matrix(0, k, k)
for (t0 in sort(unique(data$Time[data$Event == 1]))) {{
  at_risk <- sapply(groups, function(g) sum(data$Time[data$Group == g] >= t0))
  events <- sapply(groups, function(g) sum(data$Time[data$Group == g] == t0 &
                                             data$Event[data$Group == g] == 1))
  n <- sum(at_risk); d <- sum(events); w <- n
  O <- O + w * events
  E <- E + w * d * at_risk / n
  if (n > 1) V <- V + w^2 * d * (n - d) / (n - 1) * (diag(at_risk / n) - outer(at_risk / n, at_risk / n))
}}
used <- seq_len(k - 1)
results$gbw_chi2 <- as.numeric(t((O - E)[used]) %*% MASS::ginv(V[used, used, drop = FALSE]) %*%
                                 (O - E)[used])
results$gbw_df <- df_lr
results$gbw_p <- if (df_lr > 0) pchisq(results$gbw_chi2, df_lr, lower.tail = FALSE) else NaN"
        ));
        s.check(
            "Gehan-Breslow-Wilcoxon: chi square",
            "results$gbw_chi2",
            cell(find(gbw, "Chi square"), 0),
        );
        s.check("Gehan-Breslow-Wilcoxon: df", "results$gbw_df", cell(find(gbw, "df"), 0));
        s.check("Gehan-Breslow-Wilcoxon: P value", "results$gbw_p", cell(find(gbw, "P value"), 0));
    }
    emit_hazard_ratios(ctx, s, conf);
    emit_pairwise(ctx, s);
}
