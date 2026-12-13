//! Comparison of two or more ROC curves with DeLong's test (paired markers on the same
//! subjects or independent groups).

use super::{CH_DIAGNOSTIC, Ctx};
use crate::book::{cell, find, interval};
use crate::data::{Csv, Field, read_block_as, unique_names};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::Script;
use crate::{Export, RExportError};
use variance_analysis::input::{dataset_param, is_categorical, mv_category};
use variance_core::table::{DataTable, VariableType};

/// Base-R DeLong helpers: placement values, covariance, omnibus Wald test and P-value
/// adjustment. Runs with base R alone and matches `pROC::roc.test(..., method = "delong")`.
const DELONG_HELPERS_R: &str = r#"delong_placements <- function(ctrl, pat, dir) {
  n <- length(ctrl); m <- length(pat)
  cs <- sort(ctrl); ps <- sort(pat)
  v10 <- vapply(pat, function(x) {
    lt <- sum(cs < x); eq <- sum(cs == x)
    (lt + 0.5 * eq) / n
  }, numeric(1))
  v01 <- vapply(ctrl, function(y) {
    gt <- sum(ps > y); eq <- sum(ps == y)
    (gt + 0.5 * eq) / m
  }, numeric(1))
  auc_hi <- mean(v10)
  flip <- (dir == "lower") || (dir == "auto" && auc_hi < 0.5 - 1e-12)
  if (flip) {
    list(auc = 1 - auc_hi, v10 = 1 - v10, v01 = 1 - v01, nc = n, np = m)
  } else {
    list(auc = auc_hi, v10 = v10, v01 = v01, nc = n, np = m)
  }
}

delong_global <- function(diffs, C) {
  q <- length(diffs)
  if (q == 0L || any(!is.finite(diffs)) || any(!is.finite(C))) {
    return(list(chi2 = NaN, df = q, p = NaN))
  }
  eig <- eigen(0.5 * (C + t(C)), symmetric = TRUE)
  tol <- 1e-12 * max(max(eig$values), 1e-30)
  proj <- as.vector(crossprod(eig$vectors, diffs))
  keep <- eig$values > tol
  if (any(!keep & abs(proj) > 1e-12)) {
    return(list(chi2 = Inf, df = q, p = 0))
  }
  rank <- sum(keep)
  if (rank == 0L) return(list(chi2 = 0, df = 0L, p = 1))
  chi2 <- sum(proj[keep]^2 / eig$values[keep])
  list(chi2 = chi2, df = rank, p = pchisq(chi2, rank, lower.tail = FALSE))
}

adjust_p <- function(pv, method) {
  ok <- is.finite(pv)
  out <- rep(NaN, length(pv))
  if (!any(ok)) return(out)
  p <- pv[ok]; m <- length(p)
  if (method == "none") { out[ok] <- p; return(out) }
  if (method == "holm_sidak") {
    ord <- order(p); ps <- p[ord]
    adj <- cummax(1 - (1 - ps)^(m - seq_len(m) + 1))
    tmp <- numeric(m); tmp[ord] <- pmin(1, adj); out[ok] <- tmp
    return(out)
  }
  rmethod <- switch(method, bonferroni = "bonferroni", fdr_bh = "BH", "holm")
  out[ok] <- p.adjust(p, method = rmethod)
  out
}"#;

/// Paired DeLong computation in base R.
const PAIRED_R: &str = r#"complete <- !is.na(data[[outcome_col]])
for (mk in marker_cols) complete <- complete & is.finite(data[[mk]])
df <- data[complete, , drop = FALSE]
is_case <- df[[outcome_col]] == 1
k <- length(marker_cols)
pls <- lapply(marker_cols, function(mk) {
  x <- df[[mk]]
  delong_placements(x[!is_case], x[is_case], direction)
})
nc <- pls[[1]]$nc; np <- pls[[1]]$np
z_crit <- qnorm(0.5 + conf / 2)
results <- list(n_subjects = nc + np)
for (i in seq_len(k)) {
  pl <- pls[[i]]
  var_i <- if (nc >= 2L && np >= 2L) max(0, var(pl$v10) / np + var(pl$v01) / nc) else NaN
  se_i <- sqrt(var_i)
  results[[paste0("auc_", i)]] <- pl$auc
  results[[paste0("se_", i)]] <- se_i
  results[[paste0("ci_lo_", i)]] <- if (is.finite(se_i)) max(0, min(1, pl$auc - z_crit * se_i)) else NaN
  results[[paste0("ci_hi_", i)]] <- if (is.finite(se_i)) max(0, min(1, pl$auc + z_crit * se_i)) else NaN
}
pair_p <- numeric(0); pair_idx <- 0L
for (i in seq_len(k - 1L)) {
  for (j in (i + 1L):k) {
    pair_idx <- pair_idx + 1L
    diff <- pls[[i]]$auc - pls[[j]]$auc
    if (nc < 2L || np < 2L) {
      se <- NaN; z <- NaN; pv <- NaN; lo <- NaN; hi <- NaN
    } else {
      d10 <- pls[[i]]$v10 - pls[[j]]$v10
      d01 <- pls[[i]]$v01 - pls[[j]]$v01
      se <- sqrt(max(0, var(d10) / np + var(d01) / nc))
      if (se == 0) {
        if (diff == 0) { z <- 0; pv <- 1; lo <- 0; hi <- 0 }
        else { z <- sign(diff) * Inf; pv <- 0; lo <- diff; hi <- diff }
      } else {
        z <- diff / se; pv <- min(1, 2 * pnorm(-abs(z)))
        lo <- diff - z_crit * se; hi <- diff + z_crit * se
      }
    }
    pair_p <- c(pair_p, pv)
    results[[paste0("diff_", pair_idx)]] <- diff
    results[[paste0("pse_", pair_idx)]] <- se
    results[[paste0("stat_", pair_idx)]] <- z
    results[[paste0("p_", pair_idx)]] <- pv
    results[[paste0("pci_lo_", pair_idx)]] <- lo
    results[[paste0("pci_hi_", pair_idx)]] <- hi
  }
}
adj_p <- adjust_p(pair_p, correction)
for (idx in seq_along(adj_p)) results[[paste0("padj_", idx)]] <- adj_p[idx]
if (k >= 3L) {
  if (nc >= 2L && np >= 2L) {
    q <- k - 1L
    diffs <- vapply(2:k, function(r) pls[[1]]$auc - pls[[r]]$auc, numeric(1))
    D10 <- sapply(2:k, function(r) pls[[1]]$v10 - pls[[r]]$v10)
    D01 <- sapply(2:k, function(r) pls[[1]]$v01 - pls[[r]]$v01)
    C <- cov(D10) / np + cov(D01) / nc
    g <- delong_global(diffs, C)
  } else {
    g <- list(chi2 = NaN, df = k - 1L, p = NaN)
  }
  results$global_chi2 <- g$chi2; results$global_df <- g$df; results$global_p <- g$p
}"#;

/// Unpaired DeLong computation in base R (Student t with Welch-Satterthwaite df, matching pROC).
const UNPAIRED_R: &str = r#"complete <- !is.na(data[[outcome_col]]) & is.finite(data[[marker_col]]) &
  !is.na(data[[group_col]])
df <- data[complete, , drop = FALSE]
grp_vals <- df[[group_col]]
k <- length(group_names)
pls <- vector("list", k); vars <- numeric(k); ns <- numeric(k)
z_crit <- qnorm(0.5 + conf / 2)
results <- list(n_subjects = nrow(df))
for (i in seq_len(k)) {
  sub <- df[grp_vals == group_names[i], , drop = FALSE]
  is_case <- sub[[outcome_col]] == 1
  x <- sub[[marker_col]]
  pl <- delong_placements(x[!is_case], x[is_case], direction)
  pls[[i]] <- pl
  ns[i] <- pl$nc + pl$np
  var_i <- if (pl$nc >= 2L && pl$np >= 2L) max(0, var(pl$v10) / pl$np + var(pl$v01) / pl$nc) else NaN
  vars[i] <- var_i; se_i <- sqrt(var_i)
  results[[paste0("auc_", i)]] <- pl$auc
  results[[paste0("se_", i)]] <- se_i
  results[[paste0("ci_lo_", i)]] <- if (is.finite(se_i)) max(0, min(1, pl$auc - z_crit * se_i)) else NaN
  results[[paste0("ci_hi_", i)]] <- if (is.finite(se_i)) max(0, min(1, pl$auc + z_crit * se_i)) else NaN
}
pair_p <- numeric(0); pair_idx <- 0L
for (i in seq_len(k - 1L)) {
  for (j in (i + 1L):k) {
    pair_idx <- pair_idx + 1L
    diff <- pls[[i]]$auc - pls[[j]]$auc
    vi <- vars[i]; vj <- vars[j]
    if (!is.finite(vi) || !is.finite(vj)) {
      se <- NaN; stat <- NaN; df_w <- NaN; pv <- NaN; lo <- NaN; hi <- NaN
    } else if (vi + vj == 0) {
      se <- 0; stat <- if (diff == 0) NaN else sign(diff) * Inf
      df_w <- NaN; pv <- NaN; lo <- NaN; hi <- NaN
    } else {
      v <- vi + vj; se <- sqrt(v)
      df_w <- v^2 / (vi^2 / (ns[i] - 1) + vj^2 / (ns[j] - 1))
      stat <- diff / se
      pv <- min(1, 2 * pt(-abs(stat), df_w))
      tc <- qt(0.5 + conf / 2, df_w)
      lo <- diff - tc * se; hi <- diff + tc * se
    }
    pair_p <- c(pair_p, pv)
    results[[paste0("diff_", pair_idx)]] <- diff
    results[[paste0("pse_", pair_idx)]] <- se
    results[[paste0("stat_", pair_idx)]] <- stat
    results[[paste0("df_", pair_idx)]] <- df_w
    results[[paste0("p_", pair_idx)]] <- pv
    results[[paste0("pci_lo_", pair_idx)]] <- lo
    results[[paste0("pci_hi_", pair_idx)]] <- hi
  }
}
adj_p <- adjust_p(pair_p, correction)
for (idx in seq_along(adj_p)) results[[paste0("padj_", idx)]] <- adj_p[idx]
if (k >= 3L) {
  q <- k - 1L
  diffs <- vapply(2:k, function(r) pls[[1]]$auc - pls[[r]]$auc, numeric(1))
  C <- matrix(vars[1], q, q) + diag(vars[2:k], q, q)
  g <- delong_global(diffs, C)
  results$global_chi2 <- g$chi2; results$global_df <- g$df; results$global_p <- g$p
}"#;

/// Reads the binary outcome as 0/1 numeric options (handling categorical 2-level columns).
fn outcome_values(t: &DataTable, col: usize) -> Result<Vec<Option<f64>>, RExportError> {
    if col >= t.datasets.len() {
        return Err(RExportError::Data("Missing diagnosis variable.".into()));
    }
    let n = t.used_rows();
    if is_categorical(t, col) {
        let (levels, codes) = mv_category(t, col);
        if levels.len() != 2 {
            return Err(RExportError::Data("Diagnosis variable must have two categories.".into()));
        }
        Ok((0..n)
            .map(|r| codes.get(r).copied().flatten().map(|c| if c == 1 { 1.0 } else { 0.0 }))
            .collect())
    } else {
        Ok((0..n).map(|r| t.value(col, 0, r)).collect())
    }
}

/// Exports *Compare ROC Curves (DeLong)* to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    let paired = ctx.s("design", "paired") != "unpaired";
    let outcome_col = dataset_param(ctx.input, "outcome", 0);
    let outcome = outcome_values(t, outcome_col)?;
    let direction = ctx.s("direction", "higher");
    let correction = ctx.s("correction", "holm");

    let (data, curve_names, setup_r) = if paired {
        build_paired_export(ctx, t, outcome_col, &outcome)?
    } else {
        build_unpaired_export(ctx, t, outcome_col, &outcome)?
    };

    let mut s = ctx.script();
    read_block_as(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Une ligne par sujet : diagnostic (0 = témoin, 1 = malade) et valeurs des marqueurs.",
            "One row per subject: diagnosis (0 = control, 1 = patient) and marker values.",
        ),
        if paired { "" } else { ", colClasses = c('numeric', 'numeric', 'character')" },
    );
    s.section("Comparaison de courbes ROC (DeLong)", "ROC curve comparison (DeLong)");
    s.note(
        "Estimateur non paramétrique de DeLong (1988) via les valeurs de placement ; donne les \
         mêmes résultats que pROC::roc.test(..., method = \"delong\"). Pour des groupes \
         indépendants, les tests par paires utilisent la loi de Student à degrés de liberté de \
         Welch-Satterthwaite (comme pROC).",
        "Nonparametric DeLong (1988) estimator via placement values; matches \
         pROC::roc.test(..., method = \"delong\"). For independent groups, pairwise tests use \
         Student's t with Welch-Satterthwaite degrees of freedom (matching pROC).",
    );
    s.code(DELONG_HELPERS_R);
    s.code(&format!(
        "{setup_r}\ndirection <- {}\ncorrection <- {}\nconf <- {}\n{}",
        rstr(&direction),
        rstr(&correction),
        rnum(ctx.conf()),
        if paired { PAIRED_R } else { UNPAIRED_R }
    ));
    append_checks(ctx, &mut s, &curve_names, paired);
    Ok(ctx.finish(
        s,
        ctx.tr("Comparaison de courbes ROC (DeLong)", "Compare ROC curves (DeLong)").to_string(),
        CH_DIAGNOSTIC,
        data,
    ))
}

/// Builds CSV and R setup variables for paired correlated ROC curves.
fn build_paired_export(
    ctx: &Ctx<'_>,
    t: &DataTable,
    outcome_col: usize,
    outcome: &[Option<f64>],
) -> Result<(String, Vec<String>, String), RExportError> {
    let raw = ctx.params.numbers("markers");
    let cols: Vec<usize> = if raw.is_empty() {
        ctx.input
            .datasets
            .iter()
            .copied()
            .filter(|&d| d != outcome_col && t.variable_type(d) == VariableType::Continuous)
            .collect()
    } else {
        raw.iter()
            .map(|&v| v as usize)
            .filter(|&d| d < t.datasets.len() && d != outcome_col)
            .collect()
    };
    if cols.len() < 2 {
        return Err(RExportError::Data("At least two markers are needed.".into()));
    }
    let titles: Vec<String> = cols.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let mut header_raw = vec![t.datasets[outcome_col].title.clone()];
    header_raw.extend(titles.iter().cloned());
    let header = unique_names(&header_raw);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&header);
    for (r, &y) in outcome.iter().enumerate() {
        let vals: Vec<Option<f64>> = cols.iter().map(|&d| t.value(d, 0, r)).collect();
        if y.is_none() && vals.iter().all(Option::is_none) {
            continue;
        }
        let mut row = Vec::with_capacity(1 + cols.len());
        row.push(Field::Num(y));
        row.extend(vals.into_iter().map(Field::Num));
        csv.line(&row);
    }
    let setup =
        format!("outcome_col <- {}\nmarker_cols <- {}", rstr(&header[0]), rstr_vec(&header[1..]));
    Ok((csv.finish(), titles, setup))
}

/// Builds CSV and R setup variables for unpaired independent-group ROC curves.
fn build_unpaired_export(
    ctx: &Ctx<'_>,
    t: &DataTable,
    outcome_col: usize,
    outcome: &[Option<f64>],
) -> Result<(String, Vec<String>, String), RExportError> {
    let marker_col = dataset_param(ctx.input, "marker", 1);
    let group_col = dataset_param(ctx.input, "group", 2);
    if marker_col >= t.datasets.len() || group_col >= t.datasets.len() {
        return Err(RExportError::Data("Missing marker or grouping variable.".into()));
    }
    let mut levels = t.levels(group_col);
    let numbers: Option<Vec<f64>> = levels.iter().map(|c| c.trim().parse().ok()).collect();
    if let Some(numbers) = numbers {
        let mut pairs: Vec<(f64, String)> = numbers.into_iter().zip(levels).collect();
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        levels = pairs.into_iter().map(|(_, c)| c).collect();
    }
    let header = unique_names(&[
        t.datasets[outcome_col].title.clone(),
        t.datasets[marker_col].title.clone(),
        t.datasets[group_col].title.clone(),
    ]);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&header);
    let mut present_groups = Vec::new();
    for (r, &y) in outcome.iter().enumerate() {
        let x = t.value(marker_col, 0, r);
        let g = t.category(group_col, r);
        if y.is_none() && x.is_none() && g.is_none() {
            continue;
        }
        if y.is_some()
            && x.is_some()
            && let Some(ref gv) = g
            && !present_groups.contains(gv)
        {
            present_groups.push(gv.clone());
        }
        csv.line(&[Field::Num(y), Field::Num(x), Field::Text(g.as_deref().unwrap_or(""))]);
    }
    let group_names: Vec<String> =
        levels.into_iter().filter(|l| present_groups.contains(l)).collect();
    let setup = format!(
        "outcome_col <- {}\nmarker_col <- {}\ngroup_col <- {}\ngroup_names <- {}",
        rstr(&header[0]),
        rstr(&header[1]),
        rstr(&header[2]),
        rstr_vec(&group_names),
    );
    Ok((csv.finish(), group_names, setup))
}

/// Appends comparison checks against Variance's result tabs.
fn append_checks(ctx: &Ctx<'_>, s: &mut Script, names: &[String], paired: bool) {
    let areas = ctx.book.rows("Areas under the ROC curves");
    for (i, name) in names.iter().enumerate() {
        let k = i + 1;
        let row = find(areas, name);
        s.check(format!("{name}: AUC"), format!("results$auc_{k}"), cell(row, 0));
        s.check(format!("{name}: SE"), format!("results$se_{k}"), cell(row, 1));
        let (lo, hi) = interval(row, 2);
        s.check(format!("{name}: CI lower"), format!("results$ci_lo_{k}"), lo);
        s.check(format!("{name}: CI upper"), format!("results$ci_hi_{k}"), hi);
    }
    let pairs_tab = ctx.book.rows("Pairwise comparisons");
    let mut idx = 0usize;
    for i in 0..names.len() {
        for j in (i + 1)..names.len() {
            idx += 1;
            let label = format!("{} vs. {}", names[i], names[j]);
            let row = find(pairs_tab, &label);
            s.check(format!("{label}: diff"), format!("results$diff_{idx}"), cell(row, 0));
            s.check(format!("{label}: SE"), format!("results$pse_{idx}"), cell(row, 1));
            let (lo, hi) = interval(row, 2);
            s.check(format!("{label}: CI lower"), format!("results$pci_lo_{idx}"), lo);
            s.check(format!("{label}: CI upper"), format!("results$pci_hi_{idx}"), hi);
            s.check(format!("{label}: stat"), format!("results$stat_{idx}"), cell(row, 3));
            if paired {
                s.check(format!("{label}: P"), format!("results$p_{idx}"), cell(row, 4));
                s.check(format!("{label}: Adj P"), format!("results$padj_{idx}"), cell(row, 5));
            } else {
                s.check(format!("{label}: df"), format!("results$df_{idx}"), cell(row, 4));
                s.check(format!("{label}: P"), format!("results$p_{idx}"), cell(row, 5));
                s.check(format!("{label}: Adj P"), format!("results$padj_{idx}"), cell(row, 6));
            }
        }
    }
    if names.len() >= 3 {
        let gtab = ctx.book.rows("Global test");
        s.check("Global chi-square", "results$global_chi2", cell(find(gtab, "Chi-square"), 0));
        s.check("Global df", "results$global_df", cell(find(gtab, "df"), 0));
        s.check("Global P value", "results$global_p", cell(find(gtab, "P value"), 0));
    }
}
