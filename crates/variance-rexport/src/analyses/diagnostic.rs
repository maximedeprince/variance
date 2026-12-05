//! Diagnostic & method-comparison analyses: McNemar's test, Bland-Altman agreement, and
//! receiver operating characteristic (ROC) curves.

use super::{
    CH_CONTINGENCY, CH_DIAGNOSTIC, Ctx, col, column_values, need_raw_values, row_values, trim_rows,
};
use crate::book::{cell, find, find_prefix, find_suffix, interval, text_number};
use crate::data::{Csv, Field, read_block, unique_names, wide};
use crate::rcode::{rnum, rstr};
use crate::script::Script;
use crate::{Export, RExportError};
use variance_core::results::RowStyle;

/// Exports McNemar's test for paired 2×2 contingency tables to CSV and R.
pub fn export_mcnemar(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    let mut counts: Vec<Vec<f64>> = Vec::new();
    let mut row_titles = Vec::new();
    for r in 0..t.n_rows {
        let row: Vec<f64> =
            ctx.input.datasets.iter().map(|&d| t.value(d, 0, r).unwrap_or(f64::NAN)).collect();
        if row.iter().all(|v| v.is_finite()) {
            counts.push(row);
            row_titles.push(t.row_label(r));
        }
    }
    if counts.len() != 2 || counts[0].len() != 2 {
        return Err(RExportError::Data(
            "McNemar's test requires a 2 × 2 contingency table.".into(),
        ));
    }
    let col_titles: Vec<String> =
        ctx.input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let rows = unique_names(&row_titles);
    let cols = unique_names(&col_titles);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    let mut hdr = vec![String::new()];
    hdr.extend(cols);
    csv.header(&hdr);
    for (r, row) in counts.iter().enumerate() {
        let mut f = vec![Field::Text(&rows[r])];
        f.extend(row.iter().map(|&v| Field::Num(Some(v))));
        csv.line(&f);
    }
    let data = csv.finish();
    let corr = if ctx.params.bool("continuity", true) { 1.0 } else { 0.0 };
    let conf = rnum(ctx.conf());
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        true,
        ("Tableau de contingence 2 × 2 apparié.", "Paired 2 × 2 contingency table."),
    );
    s.section("Test de McNemar", "McNemar's test");
    s.note(
        "Test binomial exact sur les paires discordantes (b et c), test du χ² de McNemar \
         (avec ou sans correction de continuité), rapport de cotes b/c (IC exact de \
         Clopper-Pearson) et différence des proportions marginales (IC de Wald).",
        "Exact binomial test on discordant pairs (b and c), McNemar's chi-square test (with \
         or without continuity correction), odds ratio b/c (exact Clopper-Pearson CI) and \
         difference of marginal proportions (Wald CI).",
    );
    s.code(&format!(
        r"m <- as.matrix(data)
a <- m[1, 1]; b <- m[1, 2]; cc <- m[2, 1]; d <- m[2, 2]
n <- a + b + cc + d; disc <- b + cc; corr <- {corr}; conf <- {conf}
results <- list(b = b, c = cc, n = n)
results$p_exact <- if (disc > 0) binom.test(b, disc)$p.value else 1
results$chi2 <- if (disc > 0) max(0, abs(b - cc) - corr)^2 / disc else NaN
results$p_chi <- if (disc > 0) pchisq(results$chi2, 1, lower.tail = FALSE) else NaN
if (disc > 0) {{
  results$or <- if (cc > 0) b / cc else Inf
  ci_p <- binom.test(b, disc, conf.level = conf)$conf.int
  odds <- function(q) if (q < 1) q / (1 - q) else Inf
  results$or_ci_lo <- odds(ci_p[1]); results$or_ci_hi <- odds(ci_p[2])
}} else {{
  results$or <- NaN; results$or_ci_lo <- NaN; results$or_ci_hi <- NaN
}}
results$p1 <- (a + b) / n; results$p2 <- (a + cc) / n; results$diff <- (b - cc) / n
se_d <- sqrt(max(0, disc - (b - cc)^2 / n)) / n; z <- qnorm(0.5 + conf / 2)
results$diff_ci_lo <- results$diff - z * se_d; results$diff_ci_hi <- results$diff + z * se_d",
        corr = rnum(corr),
    ));
    check_mcnemar(ctx, &mut s);
    Ok(ctx.finish(s, ctx.tr("Test de McNemar", "McNemar's test").to_string(), CH_CONTINGENCY, data))
}

/// Appends McNemar test comparison checks against Variance's results tab.
fn check_mcnemar(ctx: &Ctx<'_>, s: &mut Script) {
    let tab = ctx.book.rows("McNemar's test");
    s.check("Discordant pairs (b)", "results$b", cell(find_suffix(tab, "(b)"), 0));
    s.check("Discordant pairs (c)", "results$c", cell(find_suffix(tab, "(c)"), 0));
    s.check(
        "Exact P value",
        "results$p_exact",
        cell(find(tab, "Exact P value (binomial, two-tailed)"), 0),
    );
    s.check("Chi-square", "results$chi2", cell(find_prefix(tab, "Chi-square, df = 1"), 0));
    s.check("P value (chi-square)", "results$p_chi", cell(find(tab, "P value (chi-square)"), 0));
    s.check("Odds ratio (b / c)", "results$or", cell(find(tab, "Odds ratio (b / c)"), 0));
    let (olo, ohi) = interval(find_suffix(tab, "of the odds ratio (exact)"), 0);
    s.check("OR CI, lower limit", "results$or_ci_lo", olo);
    s.check("OR CI, upper limit", "results$or_ci_hi", ohi);
    s.check(
        "Proportion 1",
        "results$p1",
        cell(find_suffix(tab, "in the first condition (row 1)"), 0),
    );
    s.check(
        "Proportion 2",
        "results$p2",
        cell(find_suffix(tab, "in the second condition (column 1)"), 0),
    );
    s.check(
        "Difference (first - second)",
        "results$diff",
        cell(find(tab, "Difference (first − second)"), 0),
    );
    let (dlo, dhi) = interval(find_suffix(tab, "of the difference (Wald)"), 0);
    s.check("Difference CI, lower limit", "results$diff_ci_lo", dlo);
    s.check("Difference CI, upper limit", "results$diff_ci_hi", dhi);
    s.check("Number of pairs", "results$n", cell(find(tab, "Number of pairs"), 0));
}

/// Exports a Bland-Altman method comparison analysis to CSV and R.
pub fn export_bland_altman(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.len() < 2 {
        return Err(RExportError::Data("Bland-Altman needs two data sets.".into()));
    }
    let analysed: Vec<usize> = gs.iter().map(|g| g.dataset).collect();
    let (ia, ib) = variance_analysis::input::pick_pair(ctx.input, "a", "b", &analysed);
    let names = unique_names(&[t.datasets[ia].title.clone(), t.datasets[ib].title.clone()]);
    let mut cols = vec![row_values(t, ia), row_values(t, ib)];
    trim_rows(&mut cols);
    let data = wide(&names, &cols, ctx.opts.decimal_comma);
    let calc = ctx.s("calc", "diff");
    let level = (ctx.params.f64("limits", 95.0) / 100.0).clamp(0.5, 0.9999);
    let conf = rnum(ctx.conf());
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Une ligne par sujet mesuré par les deux méthodes (colonnes A et B).",
            "One row per subject measured by both methods (columns A and B).",
        ),
    );
    s.section("Analyse de Bland-Altman", "Bland-Altman analysis");
    s.note(
        "Biais moyen, écart-type des écarts, limites d'agrément (biais ± z·SD) et leurs \
         intervalles de confiance selon Bland et Altman (1999). Pour les rapports A/B, les \
         calculs sont faits sur l'échelle logarithmique puis ramenés par exponentiation.",
        "Mean bias, SD of differences, limits of agreement (bias ± z·SD) and their confidence \
         intervals per Bland and Altman (1999). For ratios A/B, calculations use the log scale \
         and are back-transformed with exp().",
    );
    s.code(&format!(
        r#"a0 <- {ca}; b0 <- {cb}
keep <- !is.na(a0) & !is.na(b0); a <- a0[keep]; b <- b0[keep]
calc <- {calc}; avg <- (a + b) / 2
d <- switch(calc, diff_ba = b - a, ratio = a / b, percent = 100 * (a - b) / avg, a - b)
ok <- is.finite(d) & (calc != "ratio" | d > 0)
w <- if (calc == "ratio") log1p((a[ok] - b[ok]) / b[ok]) else d[ok]
back <- if (calc == "ratio") exp else identity
n <- length(w); m <- mean(w); sd_w <- sd(w)
z <- qnorm(0.5 + {level} / 2); tq <- qt(0.5 + {conf} / 2, n - 1)
se_bias <- sd_w / sqrt(n); se_lim <- sd_w * sqrt(1 / n + z^2 / (2 * (n - 1)))
lo <- m - z * sd_w; hi <- m + z * sd_w
results <- list(
  bias = back(m), sd = sd_w, n = n,
  bias_ci_lo = back(m - tq * se_bias), bias_ci_hi = back(m + tq * se_bias),
  loa_lo = back(lo), loa_hi = back(hi),
  loa_lo_ci_lo = back(lo - tq * se_lim), loa_lo_ci_hi = back(lo + tq * se_lim),
  loa_hi_ci_lo = back(hi - tq * se_lim), loa_hi_ci_hi = back(hi + tq * se_lim)
)"#,
        ca = col(&names[0]),
        cb = col(&names[1]),
        calc = rstr(&calc),
        level = rnum(level),
    ));
    let tab = ctx.book.rows("Bias & Agreement");
    s.check("Bias", "results$bias", cell(find_prefix(tab, "Bias"), 0));
    s.check("SD of differences", "results$sd", cell(find_prefix(tab, "SD of"), 0));
    let (blo, bhi) = interval(find_suffix(tab, "CI of bias"), 0);
    s.check("CI of bias, lower", "results$bias_ci_lo", blo);
    s.check("CI of bias, upper", "results$bias_ci_hi", bhi);
    let (llo, lhi) = interval(find_suffix(tab, "Limits of Agreement"), 0);
    s.check("Lower limit of agreement", "results$loa_lo", llo);
    s.check("Upper limit of agreement", "results$loa_hi", lhi);
    let (lllo, llhi) = interval(find_suffix(tab, " of lower limit"), 0);
    s.check("CI of lower limit, lower", "results$loa_lo_ci_lo", lllo);
    s.check("CI of lower limit, upper", "results$loa_lo_ci_hi", llhi);
    let (hllo, hlhi) = interval(find_suffix(tab, " of upper limit"), 0);
    s.check("CI of upper limit, lower", "results$loa_hi_ci_lo", hllo);
    s.check("CI of upper limit, upper", "results$loa_hi_ci_hi", hlhi);
    s.check("Number of pairs", "results$n", cell(find(tab, "Number of pairs"), 0));
    Ok(ctx.finish(
        s,
        ctx.tr("Comparaison de méthodes - Bland-Altman", "Method comparison - Bland-Altman")
            .to_string(),
        CH_DIAGNOSTIC,
        data,
    ))
}

/// Emits the R code for ROC area, Hanley-McNeil SE, score/Wald CI, P value and cutoffs.
fn emit_roc_code(ctx: &Ctx<'_>, s: &mut Script, names: &[String]) {
    let sgn = if ctx.s("direction", "higher") == "lower" { -1.0 } else { 1.0 };
    let conf = rnum(ctx.conf());
    let wald = ctx.s("auc_ci", "score") == "wald";
    let pct = if ctx.params.bool("percent", true) { 100.0 } else { 1.0 };
    let exact_ci = ctx.s("ci_method", "wilson") == "exact";
    s.section("Courbe ROC et aire sous la courbe", "ROC curve and area under the curve");
    s.note(
        "L'aire sous la courbe ROC (AUC) est la statistique de Mann-Whitney ; son erreur-type \
         suit Hanley et McNeil (1982). Les seuils sont les milieux entre valeurs distinctes \
         consécutives, classés du plus élevé au plus bas.",
        "The area under the ROC curve (AUC) is the Mann-Whitney statistic; its standard error \
         follows Hanley and McNeil (1982). Cutoffs are midpoints of consecutive distinct values, \
         ordered highest first.",
    );
    s.code(&format!(
        r#"sgn <- {sgn}; conf <- {conf}; pct <- {pct}
cc <- {cc}; pp <- {pp}
cc <- sgn * cc[!is.na(cc)]; pp <- sgn * pp[!is.na(pp)]
nC <- length(cc); nP <- length(pp)
A <- mean(outer(pp, cc, function(a, b) (a > b) + 0.5 * (a == b)))
se_at <- function(th) sqrt((th * (1 - th) + (nP - 1) * (th / (2 - th) - th^2) +
                            (nC - 1) * (2 * th^2 / (1 + th) - th^2)) / (nP * nC))
z <- qnorm(0.5 + conf / 2); se <- se_at(A)
results <- list(auc = A, se = se, n_controls = nC, n_patients = nP)
if ({wald}) {{
  results$auc_ci_lo <- max(0, A - z * se); results$auc_ci_hi <- min(1, A + z * se)
}} else {{
  gap <- function(th) abs(A - th) - z * se_at(th)
  solve_bound <- function(inside, outside) {{
    if (gap(outside) <= 0) return(outside)
    for (it in 1:200) {{ mid <- (inside + outside) / 2; if (gap(mid) > 0) outside <- mid else inside <- mid }}
    (inside + outside) / 2
  }}
  results$auc_ci_lo <- solve_bound(A, 0); results$auc_ci_hi <- solve_bound(A, 1)
}}
N <- nP + nC; tt <- table(c(cc, pp))
se0 <- sqrt(((N + 1) - sum(tt^3 - tt) / (N * (N - 1))) / (12 * nP * nC))
results$p <- 2 * pnorm(-abs((A - 0.5) / se0))
prop_ci <- function(k, n) {{
  if ({exact_ci}) {{
    ci <- binom.test(k, n, conf.level = conf)$conf.int; c(ci[1], ci[2])
  }} else {{
    ph <- k / n; den <- 1 + z^2 / n; ctr <- (ph + z^2 / (2 * n)) / den
    hw <- z * sqrt((ph * (1 - ph) + z^2 / (4 * n)) / n) / den
    c(max(0, ctr - hw), min(1, ctr + hw))
  }}
}}
u <- sort(unique(c(cc, pp)))
cuts <- if (length(u) > 1L) rev(0.5 * (u[-length(u)] + u[-1L])) else numeric(0)
best <- NA_integer_; best_sum <- -Inf
for (i in seq_along(cuts)) {{
  cu <- cuts[i]; tp <- sum(pp > cu); tn <- sum(cc <= cu)
  se_i <- tp / nP; sp_i <- tn / nC
  a <- prop_ci(tp, nP); b <- prop_ci(tn, nC)
  results[[paste0("se.", i)]] <- pct * se_i
  results[[paste0("se_ci_lo.", i)]] <- pct * a[1]; results[[paste0("se_ci_hi.", i)]] <- pct * a[2]
  results[[paste0("sp.", i)]] <- pct * sp_i
  results[[paste0("sp_ci_lo.", i)]] <- pct * b[1]; results[[paste0("sp_ci_hi.", i)]] <- pct * b[2]
  results[[paste0("lr.", i)]] <- se_i / (1 - sp_i); results[[paste0("lrn.", i)]] <- (1 - se_i) / sp_i
  results[[paste0("j.", i)]] <- se_i + sp_i - 1
  if (se_i + sp_i >= best_sum) {{ best_sum <- se_i + sp_i; best <- i }}
}}
if (!is.na(best)) {{ results$youden <- best_sum - 1; results$youden_cutoff <- sgn * cuts[best] }}"#,
        sgn = rnum(sgn),
        pct = rnum(pct),
        cc = col(&names[0]),
        pp = col(&names[1]),
        wald = if wald { "TRUE" } else { "FALSE" },
        exact_ci = if exact_ci { "TRUE" } else { "FALSE" },
    ));
}

/// Exports an ROC curve analysis to CSV and R.
pub fn export_roc(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.len() < 2 {
        return Err(RExportError::Data(
            "ROC curve needs two columns (controls and patients).".into(),
        ));
    }
    let analysed: Vec<usize> = gs.iter().map(|g| g.dataset).collect();
    let (ic, ip) =
        variance_analysis::input::pick_pair(ctx.input, "controls", "patients", &analysed);
    let names = unique_names(&[t.datasets[ic].title.clone(), t.datasets[ip].title.clone()]);
    let mut cols = vec![column_values(t, ic), column_values(t, ip)];
    trim_rows(&mut cols);
    let data = wide(&names, &cols, ctx.opts.decimal_comma);
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Deux colonnes : témoins (négatifs) et patients (positifs).",
            "Two columns: controls (negative) and patients (positive).",
        ),
    );
    emit_roc_code(ctx, &mut s, &names);
    let area = ctx.book.rows("Area under the ROC curve");
    s.check("Area under ROC curve", "results$auc", cell(find(area, "Area"), 0));
    s.check("Std. Error", "results$se", cell(find(area, "Std. Error"), 0));
    let (alo, ahi) = interval(find(area, &ctx.ci_label()), 0);
    s.check("AUC CI, lower", "results$auc_ci_lo", alo);
    s.check("AUC CI, upper", "results$auc_ci_hi", ahi);
    s.check("P value", "results$p", cell(find(area, "P value"), 0));
    s.check(
        "Controls (Negative)",
        "results$n_controls",
        cell(find(area, "Controls (Negative)"), 0),
    );
    s.check(
        "Patients (Positive)",
        "results$n_patients",
        cell(find(area, "Patients (Positive)"), 0),
    );
    if let Some(r) = find(area, "Maximum Youden index") {
        s.check("Maximum Youden index", "results$youden", cell(Some(r), 0));
    }
    if let Some(r) = find(area, "Cutoff") {
        s.check("Youden cutoff", "results$youden_cutoff", text_number(Some(r), 0, 0, Some(5)));
    }
    let cut = ctx.book.rows("Sensitivity and specificity");
    let lines: Vec<_> = cut.iter().filter(|r| r.style == RowStyle::Normal).collect();
    // Check up to 20 evenly spaced cutoffs (all when <= 20) to keep the comparison table readable.
    let step = (lines.len() / 20).max(1);
    for (idx, r) in lines.iter().enumerate() {
        if idx % step != 0 && idx + 1 != lines.len() {
            continue;
        }
        let k = idx + 1;
        s.check(
            format!("Cutoff {k}: sensitivity"),
            format!("results[['se.{k}']]"),
            cell(Some(r), 0),
        );
        s.check(
            format!("Cutoff {k}: specificity"),
            format!("results[['sp.{k}']]"),
            cell(Some(r), 2),
        );
        s.check(format!("Cutoff {k}: LR+"), format!("results[['lr.{k}']]"), cell(Some(r), 4));
        s.check(format!("Cutoff {k}: Youden J"), format!("results[['j.{k}']]"), cell(Some(r), 6));
    }
    Ok(ctx.finish(s, ctx.tr("Courbe ROC", "ROC curve").to_string(), CH_DIAGNOSTIC, data))
}
