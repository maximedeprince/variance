//! Cochran–Mantel–Haenszel test on stratified 2×2 tables, Mantel–Haenszel common odds ratio
//! (Robins–Breslow–Greenland CI), and Breslow–Day test of homogeneity (with optional Tarone
//! adjustment).

use super::{CH_CONTINGENCY, Ctx};
use crate::book::{cell, find, interval};
use crate::data::{Csv, Field, read_block_as, unique_names};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::{Export, RExportError};
use variance_analysis::input::{dataset_param, ordered_levels};

/// Base-R computation of CMH (`mantelhaen.test`), per-stratum Woolf CIs, crude OR, and
/// Breslow–Day homogeneity test (with optional Tarone adjustment).
const CMH_R: &str = r#"s_val <- as.character(data[[stratum_col]])
e_val <- as.character(data[[exposure_col]])
o_val <- as.character(data[[outcome_col]])
if (counts_mode) {
  w_val <- as.numeric(data[[count_col]])
  keep <- !is.na(s_val) & nzchar(s_val) & !is.na(e_val) & nzchar(e_val) &
          !is.na(o_val) & nzchar(o_val) & is.finite(w_val)
} else {
  w_val <- rep(1, nrow(data))
  keep <- !is.na(s_val) & nzchar(s_val) & !is.na(e_val) & nzchar(e_val) &
          !is.na(o_val) & nzchar(o_val)
}
s_val <- s_val[keep]; e_val <- e_val[keep]; o_val <- o_val[keep]; w_val <- w_val[keep]
K <- length(strata_levels)
arr <- array(0, dim = c(2L, 2L, K), dimnames = list(exposure_levels, outcome_levels, strata_levels))
for (idx in seq_along(w_val)) {
  ei <- match(e_val[idx], exposure_levels)
  oi <- match(o_val[idx], outcome_levels)
  si <- match(s_val[idx], strata_levels)
  if (!is.na(ei) && !is.na(oi) && !is.na(si)) arr[ei, oi, si] <- arr[ei, oi, si] + w_val[idx]
}

mh <- mantelhaen.test(arr, correct = use_cc, conf.level = conf)
delta_mh <- sum(vapply(seq_len(K), function(k) {
  m <- arr[, , k]; n <- sum(m)
  if (n <= 0) 0 else m[1, 1] - (m[1, 1] + m[1, 2]) * (m[1, 1] + m[2, 1]) / n
}, numeric(1)))
cmh_chi2 <- if (use_cc && abs(delta_mh) < 0.5) 0 else unname(mh$statistic)
cmh_p <- if (use_cc && abs(delta_mh) < 0.5) 1 else mh$p.value
z_crit <- qnorm(0.5 + conf / 2)
woolf <- function(m) {
  a <- m[1, 1]; b <- m[1, 2]; c <- m[2, 1]; d <- m[2, 2]
  if (a + b <= 0 || c + d <= 0 || a + c <= 0 || b + d <= 0) {
    return(list(or = NaN, lo = NaN, hi = NaN, inf = FALSE))
  }
  raw <- (a * d) / (b * c)
  if (a * b * c * d == 0) { a <- a + 0.5; b <- b + 0.5; c <- c + 0.5; d <- d + 0.5 }
  adj <- (a * d) / (b * c)
  se <- sqrt(1 / a + 1 / b + 1 / c + 1 / d)
  list(or = raw, lo = exp(log(adj) - z_crit * se), hi = exp(log(adj) + z_crit * se), inf = TRUE)
}

pooled <- apply(arr, c(1, 2), sum)
cr <- woolf(pooled)
common_or <- unname(mh$estimate)

inf_idx <- which(vapply(seq_len(K), function(k) {
  m <- arr[, , k]
  (m[1, 1] + m[1, 2] > 0) && (m[2, 1] + m[2, 2] > 0) &&
    (m[1, 1] + m[2, 1] > 0) && (m[1, 2] + m[2, 2] > 0)
}, logical(1)))

bd_stat <- NaN; bd_df <- NaN; bd_p <- NaN
if (length(inf_idx) >= 2L && is.finite(common_or) && common_or > 0) {
  x2_raw <- 0; sum_d <- 0; sum_v <- 0; ok_bd <- TRUE
  for (k in inf_idx) {
    m <- arr[, , k]
    a <- m[1, 1]; b <- m[1, 2]; c <- m[2, 1]; d <- m[2, 2]
    n1 <- a + b; n2 <- c + d; m1 <- a + c
    qa <- 1 - common_or
    qb <- n2 - m1 + common_or * (n1 + m1)
    qc <- -common_or * m1 * n1
    disc <- sqrt(max(0, qb^2 - 4 * qa * qc))
    ta <- if (qb >= 0) (-2 * qc) / (qb + disc) else (-qb + disc) / (2 * qa)
    tb <- n1 - ta; tc <- m1 - ta; td <- n2 - m1 + ta
    if (ta <= 0 || tb <= 0 || tc <= 0 || td <= 0) { ok_bd <- FALSE; break }
    va <- 1 / (1 / ta + 1 / tb + 1 / tc + 1 / td)
    x2_raw <- x2_raw + (a - ta)^2 / va
    sum_d <- sum_d + (a - ta)
    sum_v <- sum_v + va
  }
  if (ok_bd && sum_v > 0) {
    bd_stat <- if (use_tarone) max(0, x2_raw - sum_d^2 / sum_v) else x2_raw
    bd_df <- length(inf_idx) - 1
    bd_p <- pchisq(bd_stat, bd_df, lower.tail = FALSE)
  }
}

results <- list(
  cmh_chi2 = cmh_chi2,
  cmh_p = cmh_p,
  common_or = common_or,
  common_or_ci_lo = mh$conf.int[1],
  common_or_ci_hi = mh$conf.int[2],
  crude_or = cr$or,
  crude_or_ci_lo = cr$lo,
  crude_or_ci_hi = cr$hi,
  bd_chi2 = bd_stat,
  bd_df = bd_df,
  bd_p = bd_p,
  n_total = sum(arr),
  n_strata = K,
  n_inf = length(inf_idx),
  n_excluded = sum(!keep)
)
for (k in seq_len(K)) {
  w <- woolf(arr[, , k])
  nm <- strata_levels[k]
  results[[paste0("or.", nm)]] <- w$or
  results[[paste0("or_lo.", nm)]] <- w$lo
  results[[paste0("or_hi.", nm)]] <- w$hi
}
print(mh)
cat(sprintf("Common OR = %.6g [%.6g, %.6g], Crude OR = %.6g, Breslow-Day X2 = %.6g (P = %.6g)\n",
            common_or, mh$conf.int[1], mh$conf.int[2], cr$or, bd_stat, bd_p))"#;

/// Prepared companion CSV and ordered category levels for a CMH export.
struct PreparedCmh {
    csv: String,
    col_names: Vec<String>,
    strata_levels: Vec<String>,
    exp_levels: Vec<String>,
    out_levels: Vec<String>,
    counts_mode: bool,
}

/// Builds the companion CSV and collects ordered levels matching `variance-analysis`.
fn prepare_data(ctx: &Ctx<'_>) -> Result<PreparedCmh, RExportError> {
    let t = ctx.table();
    let counts_mode = ctx.s("layout", "counts") != "raw";
    let need = if counts_mode { 4 } else { 3 };
    if t.datasets.len() < need {
        return Err(RExportError::Data(
            "Stratified 2×2 tables need stratum, exposure, outcome.".into(),
        ));
    }
    let s_col = dataset_param(ctx.input, "stratum", 0);
    let e_col = dataset_param(ctx.input, "exposure", 1);
    let o_col = dataset_param(ctx.input, "outcome", 2);
    let c_col = counts_mode.then(|| dataset_param(ctx.input, "count", 3));
    let mut cols = vec![s_col, e_col, o_col];
    if let Some(c) = c_col {
        cols.push(c);
    }
    let raw_titles: Vec<String> = cols.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let col_names = unique_names(&raw_titles);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&col_names);

    let mut s_obs = Vec::new();
    let mut e_obs = Vec::new();
    let mut o_obs = Vec::new();
    for r in 0..t.used_rows() {
        let sv = t.category(s_col, r);
        let ev = t.category(e_col, r);
        let ov = t.category(o_col, r);
        let cv = c_col.map(|c| t.value(c, 0, r));
        if sv.is_none() && ev.is_none() && ov.is_none() && cv.flatten().is_none() {
            continue;
        }
        let mut fields: Vec<Field<'_>> = vec![
            Field::Text(sv.as_deref().unwrap_or("")),
            Field::Text(ev.as_deref().unwrap_or("")),
            Field::Text(ov.as_deref().unwrap_or("")),
        ];
        if let Some(w) = cv {
            fields.push(Field::Num(w));
        }
        csv.line(&fields);
        if let (Some(s), Some(e), Some(o)) = (sv, ev, ov)
            && cv.is_none_or(|w| w.is_some())
        {
            s_obs.push(s);
            e_obs.push(e);
            o_obs.push(o);
        }
    }
    let strata_levels = ordered_levels(t, s_col, &s_obs);
    let exp_levels = ordered_levels(t, e_col, &e_obs);
    let out_levels = ordered_levels(t, o_col, &o_obs);
    Ok(PreparedCmh {
        csv: csv.finish(),
        col_names,
        strata_levels,
        exp_levels,
        out_levels,
        counts_mode,
    })
}

/// Appends CMH, common/crude OR, Breslow–Day, and per-stratum checks to `s`.
fn add_checks(ctx: &Ctx<'_>, s: &mut crate::script::Script, strata_levels: &[String]) {
    let main_tab = ctx.book.tab("Mantel-Haenszel test");
    let main = main_tab.map_or(&[][..], |t| &t.rows[..]);
    let cmh_sec = main_tab
        .and_then(|t| variance_core::results::section(t, "Cochran-Mantel-Haenszel test"))
        .unwrap_or(main);
    let or_sec =
        main_tab.and_then(|t| variance_core::results::section(t, "Odds ratio")).unwrap_or(main);
    let bd_sec = main_tab
        .and_then(|t| variance_core::results::section(t, "Breslow-Day test of homogeneity"))
        .unwrap_or(&[]);
    s.check("CMH chi-square", "results$cmh_chi2", cell(find(cmh_sec, "CMH chi-square"), 0));
    s.check("CMH P value", "results$cmh_p", cell(find(cmh_sec, "P value"), 0));
    s.check(
        "Common odds ratio",
        "results$common_or",
        cell(find(or_sec, "Common odds ratio (Mantel-Haenszel)"), 0),
    );
    let ci_row = find(
        or_sec,
        &format!("{} of common odds ratio (Robins-Breslow-Greenland)", ctx.ci_label()),
    );
    let (cor_lo, cor_hi) = interval(ci_row, 0);
    s.check("Common OR CI (low)", "results$common_or_ci_lo", cor_lo);
    s.check("Common OR CI (high)", "results$common_or_ci_hi", cor_hi);
    s.check(
        "Crude odds ratio",
        "results$crude_or",
        cell(find(or_sec, "Crude (pooled) odds ratio"), 0),
    );
    let cr_row = find(or_sec, &format!("{} of crude odds ratio (Woolf)", ctx.ci_label()));
    let (cr_lo, cr_hi) = interval(cr_row, 0);
    s.check("Crude OR CI (low)", "results$crude_or_ci_lo", cr_lo);
    s.check("Crude OR CI (high)", "results$crude_or_ci_hi", cr_hi);
    if let Some(bd_row) = find(bd_sec, "Breslow-Day chi-square")
        && matches!(bd_row.cells.first(), Some(variance_core::results::ResultValue::Number(_)))
    {
        s.check("Breslow-Day chi-square", "results$bd_chi2", cell(Some(bd_row), 0));
        s.check("Breslow-Day df", "results$bd_df", cell(find(bd_sec, "df"), 0));
        s.check("Breslow-Day P value", "results$bd_p", cell(find(bd_sec, "P value"), 0));
    }
    let st_rows = ctx.book.rows("Strata");
    for (label, key) in [
        ("Total observations", "n_total"),
        ("Strata", "n_strata"),
        ("Informative strata", "n_inf"),
        ("Incomplete rows excluded", "n_excluded"),
    ] {
        s.check(label, format!("results${key}"), cell(find(main, label), 0));
    }
    for nm in strata_levels {
        if let Some(r) = find(st_rows, nm) {
            s.check(
                format!("OR ({nm})"),
                format!("results[[{}]]", rstr(&format!("or.{nm}"))),
                cell(Some(r), 5),
            );
            let (lo, hi) = interval(Some(r), 6);
            for (bound, value) in [("lo", lo), ("hi", hi)] {
                s.check(
                    format!("OR CI {bound} ({nm})"),
                    format!("results[[{}]]", rstr(&format!("or_{bound}.{nm}"))),
                    value,
                );
            }
        }
    }
}

/// Exports a Cochran–Mantel–Haenszel results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let prep = prepare_data(ctx)?;
    let conf = ctx.conf();
    let use_cc = ctx.params.bool("continuity", true);
    let use_tarone = ctx.params.bool("tarone", true);

    let mut s = ctx.script();
    read_block_as(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        if prep.counts_mode {
            (
                "Effectifs agrégés par strate, exposition et résultat (une colonne d'effectifs).",
                "Aggregated counts by stratum, exposure, and outcome (with a count column).",
            )
        } else {
            (
                "Une ligne par sujet : strate, exposition et résultat.",
                "One row per subject: stratum, exposure, and outcome.",
            )
        },
        if prep.counts_mode {
            ", colClasses = c('character', 'character', 'character', 'numeric')"
        } else {
            ", colClasses = 'character'"
        },
    );
    s.section(
        "Test de Cochran-Mantel-Haenszel et homogénéité de Breslow-Day",
        "Cochran-Mantel-Haenszel and Breslow-Day tests",
    );
    s.note(
        "mantelhaen.test() calcule le χ² de Cochran-Mantel-Haenszel, le rapport des cotes commun \
         et son IC (Robins-Breslow-Greenland) ; le test de Breslow-Day (avec correction de Tarone \
         si demandée) teste l'homogénéité des rapports des cotes entre strates.",
        "mantelhaen.test() computes the Cochran-Mantel-Haenszel chi-square, common odds ratio and \
         Robins-Breslow-Greenland CI; the Breslow-Day test (with Tarone's adjustment when selected) \
         tests homogeneity of odds ratios across strata.",
    );
    let count_expr = if prep.counts_mode { rstr(&prep.col_names[3]) } else { "NULL".into() };
    s.code(&format!(
        "counts_mode <- {}\nstratum_col <- {}\nexposure_col <- {}\noutcome_col <- {}\n\
         count_col <- {}\nstrata_levels <- {}\nexposure_levels <- {}\noutcome_levels <- {}\n\
         use_cc <- {}\nuse_tarone <- {}\nconf <- {}\n{CMH_R}",
        if prep.counts_mode { "TRUE" } else { "FALSE" },
        rstr(&prep.col_names[0]),
        rstr(&prep.col_names[1]),
        rstr(&prep.col_names[2]),
        count_expr,
        rstr_vec(&prep.strata_levels),
        rstr_vec(&prep.exp_levels),
        rstr_vec(&prep.out_levels),
        if use_cc { "TRUE" } else { "FALSE" },
        if use_tarone { "TRUE" } else { "FALSE" },
        rnum(conf),
    ));

    add_checks(ctx, &mut s, &prep.strata_levels);

    let title = ctx
        .tr(
            "Tables 2×2 stratifiées — Cochran-Mantel-Haenszel",
            "Stratified 2×2 tables — Cochran-Mantel-Haenszel",
        )
        .to_string();
    Ok(ctx.finish(s, title, CH_CONTINGENCY, prep.csv))
}
