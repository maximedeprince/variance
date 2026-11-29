//! Data reshaping & cleaning exports: Thin Out Rows (`prune`), Transpose (`transpose`),
//! Identify Outliers (`outliers`: ROUT & Grubbs), Extract and Rearrange (`extract`), and
//! Filter and Compute (`select_transform`).

use super::processing::{check_output_table, emit_proc_unpack, proc_csv};
use super::{CH_DESCRIBE, CH_PROCESS, Ctx, column_values, need_raw_values, trim_rows};
use crate::book::{cell, find};
use crate::data::{mv_wide, read_block, unique_names, wide};
use crate::rcode::{rint_vec, rnum, rstr, rstr_vec};
use crate::script::{Expected, Script};
use crate::{Export, RExportError};
use variance_core::table::TableKind;

/// Exports `prune` (thin out rows by averaging chunks of K or filtering X range) to CSV and R.
pub fn export_prune(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let (data, has_x, _nsub, set_cols) = proc_csv(ctx);
    let mode = ctx.s("mode", "average");
    let k = (ctx.params.f64("k", 2.0).round() as usize).max(2);
    let lo = ctx.s("x_min", "").trim().parse::<f64>().unwrap_or(f64::NEG_INFINITY);
    let hi = ctx.s("x_max", "").trim().parse::<f64>().unwrap_or(f64::INFINITY);
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        ("Données XY avant réduction des lignes.", "XY data before thinning out rows."),
    );
    s.section("Réduction des lignes", "Thin out rows");
    emit_proc_unpack(&mut s, has_x, t.y_format, false, &set_cols);
    s.code(&format!(
        r#"rows_i <- which(!is.na(x_in)); rows_i <- rows_i[order(x_in[rows_i], method = "radix")]
mean_of <- function(z) z[1L] + mean(z - z[1L])
if ({is_avg}) {{
  k <- {k}L
  chunks <- if (length(rows_i)) split(rows_i, ceiling(seq_along(rows_i) / k)) else list()
  xo <- unname(vapply(chunks, function(cc) mean_of(x_in[cc]), 0))
  out_mats <- lapply(mats, function(m) matrix(vapply(chunks, function(cc) {{
    z <- vapply(cc, function(r) proc_row_val(m, r), 0); z <- z[!is.na(z)]
    if (length(z)) mean_of(z) else NaN
  }}, 0), ncol = 1L))
}} else {{
  kept <- rows_i[x_in[rows_i] >= {lo} & x_in[rows_i] <= {hi}]
  xo <- x_in[kept]
  out_mats <- lapply(mats, function(m) matrix(vapply(kept, function(r) proc_row_val(m, r), 0), ncol = 1L))
}}
results <- pack_output(list(rows = length(xo)), out_mats, xo, nsub_o = 1L)"#,
        is_avg = if mode == "average" { "TRUE" } else { "FALSE" },
        lo = rnum(lo),
        hi = rnum(hi),
    ));
    let tab = ctx.book.rows("Thin out rows");
    s.check("Rows in result", "results$rows", cell(find(tab, "Rows in result"), 0));
    if let Some(out) = ctx.book.book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    ctx.finish(s, ctx.tr("Réduction des lignes", "Thin out rows").to_string(), CH_PROCESS, data)
}

/// Exports `transpose` (swap rows and data sets) to CSV and R.
pub fn export_transpose(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let (data, has_x, _nsub, set_cols) = proc_csv(ctx);
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        ("Table avant transposition.", "Table before transposing."),
    );
    s.section("Transposition", "Transpose");
    emit_proc_unpack(&mut s, has_x, t.y_format, t.kind == TableKind::Grouped, &set_cols);
    s.code(
        r"used <- proc_used_rows(); nds <- length(mats)
out_mats <- lapply(seq_len(used), function(r) matrix(vapply(seq_len(nds), function(d) proc_row_val(mats[[d]], r), 0), ncol = 1L))
results <- pack_output(list(rows_out = nds, sets_out = used), out_mats, NULL, nsub_o = 1L)",
    );
    let tab = ctx.book.rows("Transpose");
    s.check("Output rows", "results$rows_out", cell(find(tab, "Rows"), 0));
    s.check("Output data sets", "results$sets_out", cell(find(tab, "Data sets"), 0));
    if let Some(out) = ctx.book.book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    ctx.finish(s, ctx.tr("Transposition", "Transpose").to_string(), CH_PROCESS, data)
}

/// Appends comparison checks for outlier identification (ROUT / Grubbs).
fn emit_outliers_checks(ctx: &Ctx<'_>, s: &mut Script) {
    let tab = ctx.book.rows("Outliers");
    let n_sets = ctx.book.columns("Outliers").len();
    for j in 0..n_sets {
        s.check(
            format!("Col {}: N", j + 1),
            format!("results[['n.{j}']]"),
            cell(find(tab, "Number of values"), j),
        );
        s.check(
            format!("Col {}: outliers found", j + 1),
            format!("results[['found.{j}']]"),
            cell(find(tab, "Outliers found"), j),
        );
        for (key, label) in [
            ("center", "Robust center"),
            ("rsdr", "RSDR (robust SD of residuals)"),
            ("pmin", "P (most extreme value)"),
            ("g", "G (most extreme value)"),
        ] {
            if let Some(r) = find(tab, label) {
                s.check(
                    format!("Col {}: {label}", j + 1),
                    format!("results[['{key}.{j}']]"),
                    cell(Some(r), j),
                );
            }
        }
        if let Some(r) = tab.iter().find(|r| r.label.starts_with("Critical G")) {
            s.check(
                format!("Col {}: Critical G", j + 1),
                format!("results[['gcrit.{j}']]"),
                cell(Some(r), j),
            );
        }
    }
    if let Some(out) = ctx.book.output("Outliers") {
        for j in 0..n_sets {
            let sum: f64 = out.table.datasets.get(j).map_or(0.0, |d| {
                d.subcolumns.iter().flatten().filter_map(variance_core::Cell::num).sum()
            });
            s.check(
                format!("Col {}: sum of outliers", j + 1),
                format!("results[['outsum.{j}']]"),
                Expected::Value(sum),
            );
        }
    }
}

/// Exports `outliers` (ROUT, Grubbs, or iterative Grubbs outlier identification) to CSV and R.
pub fn export_outliers(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let ds = &ctx.input.datasets;
    let raw_titles: Vec<String> = ds.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let names = unique_names(&raw_titles);
    let mut cols: Vec<Vec<Option<f64>>> = ds.iter().map(|&d| column_values(t, d)).collect();
    trim_rows(&mut cols);
    let data = wide(&names, &cols, ctx.opts.decimal_comma);
    let method = ctx.s("method", "rout");
    let alpha = ctx.params.f64("alpha", 0.05);
    let q = ctx.params.f64("q", 1.0) / 100.0;
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Colonnes analysées pour la détection des valeurs aberrantes.",
            "Columns analysed for outlier detection.",
        ),
    );
    s.section("Détection des valeurs aberrantes", "Identify outliers");
    s.note(
        "Méthode ROUT (estimation robuste de Cauchy + contrôle du FDR par Benjamini-Hochberg) \
         ou test de Grubbs (unique ou itératif).",
        "ROUT method (robust Cauchy M-estimate + Benjamini-Hochberg FDR control) or Grubbs' \
         test (single or iterative).",
    );
    s.code(&format!(
        r#"cols_in <- {cols_in}; method <- {method}; alpha <- {alpha}; q_rate <- {q}
grubbs_one <- function(x) {{
  n <- length(x); if (n < 3L) return(NULL)
  sh <- x[1L]; xs <- x - sh; m <- mean(xs); sdv <- sd(xs); if (!(sdv > 0)) return(NULL)
  dev <- abs(xs - m); k <- which.max(dev); g <- dev[k] / sdv
  tq <- qt(1 - alpha / (2 * n), n - 2)
  crit <- (n - 1) / sqrt(n) * sqrt(tq^2 / (n - 2 + tq^2))
  list(index = k, g = g, crit = crit, out = g > crit)
}}
results <- list()
for (j in seq_along(cols_in)) {{
  x <- data[[cols_in[j]]]; x <- x[!is.na(x)]; n <- length(x); k0 <- j - 1L
  results[[sprintf("n.%d", k0)]] <- n; out <- integer(0)
  if (method == "grubbs") {{
    gr <- grubbs_one(x)
    if (!is.null(gr)) {{
      results[[sprintf("g.%d", k0)]] <- gr$g; results[[sprintf("gcrit.%d", k0)]] <- gr$crit
      if (gr$out) out <- gr$index
    }}
  }} else if (method == "iterative") {{
    left <- seq_len(n)
    repeat {{
      gr <- grubbs_one(x[left]); if (is.null(gr) || !gr$out) break
      out <- c(out, left[gr$index]); left <- left[-gr$index]
    }}
  }} else if (n >= 3L) {{
    sh <- x[1L]; xs <- x - sh; loc <- median(xs); kk <- ceiling(0.6827 * n)
    for (it in 1:100) {{
      cc <- max(2.385 * sort(abs(xs - loc))[kk], 1e-12)
      w <- 1 / (1 + ((xs - loc) / cc)^2); nxt <- sum(w * xs) / sum(w)
      done <- abs(nxt - loc) < 1e-12 * (abs(loc) + cc); loc <- nxt; if (done) break
    }}
    res <- abs(xs - loc); rsdr <- sort(res)[kk] * n / (n - 1)
    results[[sprintf("center.%d", k0)]] <- loc + sh
    if (rsdr > 64 * .Machine$double.eps * max(abs(x))) {{
      results[[sprintf("rsdr.%d", k0)]] <- rsdr
      pv <- 2 * pt(res / rsdr, n - 1, lower.tail = FALSE)
      results[[sprintf("pmin.%d", k0)]] <- min(pv)
      ord <- order(-res); last <- 0L
      for (r in seq_len(n)) if (pv[ord[r]] < q_rate * r / n) last <- r
      if (last > 0L) out <- ord[seq_len(last)]
    }}
  }}
  results[[sprintf("found.%d", k0)]] <- length(out)
  results[[sprintf("outsum.%d", k0)]] <- sum(x[out])
}}"#,
        cols_in = rstr_vec(&names),
        method = rstr(&method),
        alpha = rnum(alpha),
        q = rnum(q),
    ));
    emit_outliers_checks(ctx, &mut s);
    Ok(ctx.finish(
        s,
        ctx.tr("Détection des valeurs aberrantes", "Identify outliers").to_string(),
        CH_DESCRIBE,
        data,
    ))
}

/// Exports `extract` (extract and rearrange from multiple-variables table to column or XY) to R.
pub fn export_extract(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let g_var = variance_analysis::input::dataset_param(ctx.input, "group", 0);
    let r_var = variance_analysis::input::dataset_param(ctx.input, "response", 1);
    let vars = if g_var == r_var { vec![g_var] } else { vec![g_var, r_var] };
    let (data, cols) = mv_wide(t, &vars, ctx.opts.decimal_comma);
    let target = ctx.s("target", "column");
    let r_idx = usize::from(g_var != r_var);
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Variables de regroupement et de réponse extraites.",
            "Grouping and response variables extracted.",
        ),
    );
    s.section("Extraction et réarrangement", "Extract and rearrange");
    if !cols[0].levels.is_empty() {
        s.code(&format!(
            "data[[{n}]] <- factor(data[[{n}]], levels = {lv})",
            n = rstr(&cols[0].name),
            lv = rstr_vec(&cols[0].levels)
        ));
    }
    s.code(&format!(
        r#"g <- data[[{gc}]]; y <- as.numeric(data[[{rc}]])
pack_out <- function(out_mats, xo = NULL) {{
  res <- list(nsub = 1, ndatasets = length(out_mats))
  if (!is.null(xo)) for (r in seq_along(xo)) res[[sprintf("x.%d", r - 1L)]] <- if (is.finite(xo[r])) xo[r] else NaN
  for (d in seq_along(out_mats)) for (r in seq_len(nrow(out_mats[[d]]))) {{
    z <- out_mats[[d]][r, 1L]; res[[sprintf("y.%d.0.%d", d - 1L, r - 1L)]] <- if (is.finite(z)) z else NaN
  }}
  res
}}
if ({is_xy}) {{
  x <- as.numeric(g); ok <- !is.na(x) & !is.na(y)
  results <- pack_out(list(matrix(y[ok], ncol = 1L)), x[ok])
}} else {{
  lv <- if (is.factor(g)) levels(g) else unique(as.character(g[!is.na(g)]))
  gs <- lapply(lv, function(l) y[!is.na(g) & as.character(g) == l & !is.na(y)])
  nr <- max(0L, lengths(gs))
  out_mats <- lapply(gs, function(cc) matrix(c(cc, rep(NA_real_, nr - length(cc))), ncol = 1L))
  results <- pack_out(out_mats, NULL)
}}"#,
        gc = rstr(&cols[0].name),
        rc = rstr(&cols[r_idx].name),
        is_xy = if target == "xy" { "TRUE" } else { "FALSE" },
    ));
    if let Some(out) = ctx.book.book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    ctx.finish(
        s,
        ctx.tr("Extraire et réarranger", "Extract and rearrange").to_string(),
        CH_PROCESS,
        data,
    )
}

/// Sanitizes a variable title to an expression identifier matching `variance-analysis`.
fn sanitize_var(s: &str) -> String {
    let mut out: String =
        s.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    if out.is_empty() || out.as_bytes()[0].is_ascii_digit() {
        out.insert(0, 'V');
    }
    out
}

/// Exports `select_transform` (filter rows and compute new variables) to CSV and R.
pub fn export_select_transform(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let all_vars: Vec<usize> = (0..t.datasets.len()).collect();
    let (data, cols) = mv_wide(t, &all_vars, ctx.opts.decimal_comma);
    let san_names: Vec<String> =
        cols.iter().map(|c| sanitize_var(&t.datasets[c.dataset].title)).collect();
    let san_refs: Vec<&str> = san_names.iter().map(String::as_str).collect();
    let r_inputs: Vec<String> = (0..cols.len()).map(|i| format!("v_in[{i}L + 1L]")).collect();
    let r_in_refs: Vec<&str> = r_inputs.iter().map(String::as_str).collect();
    let keep: Vec<usize> = {
        let mut ks: Vec<usize> = ctx
            .params
            .numbers("variables")
            .iter()
            .map(|&v| v as usize + 1)
            .filter(|&v| v >= 1 && v <= cols.len())
            .collect();
        if ks.is_empty() {
            ks = (1..=cols.len()).collect();
        }
        ks
    };
    let filt_src = ctx.s("filter", "").trim().to_string();
    let filt_body = if filt_src.is_empty() {
        "  1".to_string()
    } else {
        variance_expr::Program::compile_expression(&filt_src, &san_refs)
            .map_or_else(|_| "  1".into(), |p| p.to_r_body(&r_in_refs, "numeric(0)"))
    };
    let mut new_bodies = Vec::new();
    for line in ctx.s("new_vars", "").lines().map(str::trim).filter(|l| !l.is_empty()) {
        let rhs = line.split_once('=').map_or(line, |(_, r)| r).trim();
        let body = variance_expr::Program::compile_expression(rhs, &san_refs)
            .map_or_else(|_| "  NaN".into(), |p| p.to_r_body(&r_in_refs, "numeric(0)"));
        new_bodies.push(format!("function(v_in) {{\n{body}\n}}"));
    }
    let col_names: Vec<String> = cols.iter().map(|c| c.name.clone()).collect();
    let is_num: Vec<&str> =
        cols.iter().map(|c| if c.levels.is_empty() { "TRUE" } else { "FALSE" }).collect();
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Variables d'entrée avant filtrage et calcul.",
            "Input variables before filtering and computing.",
        ),
    );
    s.section("Filtrer et calculer", "Filter and compute");
    s.code(&format!(
        r#"cnames <- {cnames}; is_num <- c({is_num}); nr <- nrow(data)
num_mat <- sapply(seq_along(cnames), function(j) if (is_num[j]) as.numeric(data[[cnames[j]]]) else rep(NaN, nr))
if (!is.matrix(num_mat)) num_mat <- matrix(num_mat, nrow = nr)
filt_fn <- function(v_in) {{
{filt_body}
}}
keep_rows <- which(vapply(seq_len(nr), function(r) {{ z <- filt_fn(num_mat[r, ]); isTRUE(is.finite(z) && z != 0) }}, TRUE))
keep_vars <- {keep_vars}
out_mats <- lapply(keep_vars, function(d) matrix(num_mat[keep_rows, d], ncol = 1L))
new_fns <- list({new_fns})
for (fn in new_fns) {{
  z <- vapply(keep_rows, function(r) {{ v <- fn(num_mat[r, ]); if (is.finite(v)) v else NA_real_ }}, 0)
  out_mats[[length(out_mats) + 1L]] <- matrix(z, ncol = 1L)
}}
results <- list(rows_kept = length(keep_rows), variables = length(out_mats), nsub = 1, ndatasets = length(out_mats))
for (d in seq_along(out_mats)) for (r in seq_len(nrow(out_mats[[d]]))) {{
  z <- out_mats[[d]][r, 1L]; results[[sprintf("y.%d.0.%d", d - 1L, r - 1L)]] <- if (is.finite(z)) z else NaN
}}"#,
        cnames = rstr_vec(&col_names),
        is_num = is_num.join(", "),
        keep_vars = rint_vec(&keep),
        new_fns = new_bodies.join(", "),
    ));
    let tab = ctx.book.rows("Filter and compute");
    s.check("Rows kept", "results$rows_kept", cell(find(tab, "Rows kept"), 0));
    s.check("Variables", "results$variables", cell(find(tab, "Variables"), 0));
    if let Some(out) = ctx.book.book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    ctx.finish(s, ctx.tr("Filtrer et calculer", "Filter and compute").to_string(), CH_PROCESS, data)
}
