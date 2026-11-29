//! Row-by-row multiple t tests (or Mann-Whitney tests) with multiple-testing correction
//! (FDR BKY/BH/BY, Holm-Šídák, Bonferroni, Šídák, Hochberg).

use super::mc::{adjust_expr, adjust_functions, adjust_note};
use super::{CH_GROUPS, Ctx, need_raw_values};
use crate::book::cell;
use crate::data::{Csv, Field, read_block};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::{Expected, Script};
use crate::{Export, RExportError};
use variance_core::results::{ResultValue, RowStyle};

/// Builds the long-format CSV `(Row, Group, Replicate, Value)` for the two compared data sets.
fn build_csv(ctx: &Ctx<'_>, ia: usize, ib: usize) -> Result<(String, Vec<String>), RExportError> {
    let t = ctx.table();
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Row".into(), "Group".into(), "Replicate".into(), "Value".into()]);
    let mut row_names = Vec::new();
    for r in 0..t.n_rows {
        let mut any = false;
        let rtitle = {
            let s = t.row_titles.get(r).map_or("", String::as_str).trim();
            if s.is_empty() { format!("Row {}", r + 1) } else { s.to_string() }
        };
        for (grp, d) in [("A", ia), ("B", ib)] {
            for (k, sc) in t.datasets[d].subcolumns.iter().enumerate() {
                if let Some(v) = sc.get(r).and_then(variance_core::Cell::num) {
                    csv.line(&[
                        Field::Text(&rtitle),
                        Field::Text(grp),
                        Field::Num(Some((k + 1) as f64)),
                        Field::Num(Some(v)),
                    ]);
                    any = true;
                }
            }
        }
        if any {
            row_names.push(rtitle);
        }
    }
    if row_names.is_empty() {
        return Err(RExportError::Data(
            "Multiple t tests need at least one row with values in both data sets.".into(),
        ));
    }
    Ok((csv.finish(), row_names))
}

/// Emits the R code for row-by-row tests and P-value / FDR adjustment.
fn emit_tests_code(ctx: &Ctx<'_>, s: &mut Script, row_names: &[String]) {
    let paired = ctx.s("design", "unpaired") == "paired";
    let test = ctx.s("test", "welch");
    let method = ctx.s("correction", "fdr_bky");
    let q = ctx.params.f64("q", 1.0) / 100.0;
    s.section("Tests ligne par ligne", "Row-by-row tests");
    s.note(
        "Chaque ligne comportant au moins deux valeurs dans chacun des deux groupes est testée \
         (différence B − A), puis les valeurs P sont ajustées sur l'ensemble des lignes testées.",
        "Each row with at least two values in both groups is tested (difference B − A), then \
         the P values are adjusted across all tested rows.",
    );
    adjust_functions(s, &method);
    adjust_note(s, &method);
    s.code(&format!(
        r#"row_names <- {row_names}
paired <- {paired}; test_kind <- {test}; q_thresh <- {q}
pooled_var <- NULL
if (!paired && test_kind == "pooled") {{
  ss_p <- 0; df_p <- 0
  for (rn in row_names) for (g in c("A", "B")) {{
    x <- data$Value[data$Row == rn & data$Group == g]
    if (length(x) > 1L) {{ xs <- x - x[1]; ss_p <- ss_p + sum((xs - mean(xs))^2); df_p <- df_p + length(x) - 1L }}
  }}
  pooled_var <- c(ss_p / df_p, df_p)
}}
out <- list()
for (rn in row_names) {{
  da <- data[data$Row == rn & data$Group == "A", ]
  db <- data[data$Row == rn & data$Group == "B", ]
  a <- da$Value; b <- db$Value
  if (length(a) < 2L || length(b) < 2L) next
  ma <- a[1] + mean(a - a[1]); mb <- b[1] + mean(b - b[1])
  r <- NULL
  if (paired) {{
    m_rep <- intersect(da$Replicate, db$Replicate)
    dd <- db$Value[match(m_rep, db$Replicate)] - da$Value[match(m_rep, da$Replicate)]
    if (length(dd) >= 2L && sd(dd) > 0) {{
      se <- sd(dd) / sqrt(length(dd)); tv <- mean(dd) / se; dfv <- length(dd) - 1
      r <- c(mean(dd), se, tv, dfv, 2 * pt(-abs(tv), dfv))
    }}
  }} else if (test_kind == "mann_whitney") {{
    nA <- length(a); nB <- length(b); allv <- c(a, b); rk <- rank(allv)
    ua <- sum(rk[seq_len(nA)]) - nA * (nA + 1) / 2
    exact <- !anyDuplicated(allv) && nA <= 50L && nB <= 50L
    ties <- table(allv); N <- nA + nB
    if (exact || nA * nB / 12 * ((N + 1) - sum(ties^3 - ties) / (N * (N - 1))) > 0) {{
      pv <- wilcox.test(b, a, exact = exact, correct = FALSE)$p.value
      r <- c(median(b) - median(a), NaN, min(ua, nA * nB - ua), NaN, pv)
    }}
  }} else if (!is.null(pooled_var)) {{
    sh <- a[1]; diff <- mean(b - sh) - mean(a - sh)
    se <- sqrt(pooled_var[1] * (1 / length(a) + 1 / length(b))); tv <- diff / se
    r <- c(diff, se, tv, pooled_var[2], 2 * pt(-abs(tv), pooled_var[2]))
  }} else {{
    sh <- a[1]
    tt <- tryCatch(t.test(b - sh, a - sh, var.equal = (test_kind == "student")), error = function(e) NULL)
    if (!is.null(tt) && isTRUE(tt$stderr > 0))
      r <- c(mean(b - sh) - mean(a - sh), tt$stderr, unname(tt$statistic), unname(tt$parameter), tt$p.value)
  }}
  if (!is.null(r)) out[[length(out) + 1L]] <- list(name = rn, ma = ma, mb = mb, r = r)
}}
pv <- vapply(out, function(x) x$r[5], 0)
adj <- {adj}
results <- list()
for (k in seq_along(out)) {{
  x <- out[[k]]; nm <- x$name
  results[[paste0("discovery.", nm)]] <- as.numeric(isTRUE(adj[k] <= q_thresh))
  results[[paste0("p.", nm)]] <- x$r[5]; results[[paste0("p_adj.", nm)]] <- adj[k]
  results[[paste0("mean_a.", nm)]] <- x$ma; results[[paste0("mean_b.", nm)]] <- x$mb
  results[[paste0("diff.", nm)]] <- x$r[1]; results[[paste0("se.", nm)]] <- x$r[2]
  results[[paste0("stat.", nm)]] <- x$r[3]; results[[paste0("df.", nm)]] <- x$r[4]
}}"#,
        row_names = rstr_vec(row_names),
        paired = if paired { "TRUE" } else { "FALSE" },
        test = rstr(&test),
        q = rnum(q),
        adj = adjust_expr(&method, "pv"),
    ));
}

/// Exports row-by-row multiple t tests to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    need_raw_values(ctx.table())?;
    let (ia, ib) = variance_analysis::input::pick_pair(ctx.input, "a", "b", &ctx.input.datasets);
    if ia == ib {
        return Err(RExportError::Data("Choose two different data sets.".into()));
    }
    let (data, row_names) = build_csv(ctx, ia, ib)?;
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Une ligne par valeur : Row = titre de la ligne, Group = A ou B, Replicate = indice \
             de réplicat, Value = valeur.",
            "One row per value: Row = row title, Group = A or B, Replicate = replicate index, \
             Value = value.",
        ),
    );
    emit_tests_code(ctx, &mut s, &row_names);
    let tab = ctx.book.rows("Multiple t tests");
    for r in tab.iter().filter(|r| r.style == RowStyle::Normal && r.cells.len() >= 9) {
        let nm = &r.label;
        let yes = matches!(r.cells.first(), Some(ResultValue::Text(t)) if t == "Yes");
        s.check(
            format!("{nm}: discovery"),
            format!("results[[{}]]", rstr(&format!("discovery.{nm}"))),
            Expected::Value(f64::from(u8::from(yes))),
        );
        for (col, key, label) in [
            (1, "p", "P value"),
            (2, "p_adj", "adjusted P / q value"),
            (3, "mean_a", "mean A"),
            (4, "mean_b", "mean B"),
            (5, "diff", "difference"),
            (6, "se", "SE"),
            (7, "stat", "statistic"),
            (8, "df", "df"),
        ] {
            s.check(
                format!("{nm}: {label}"),
                format!("results[[{}]]", rstr(&format!("{key}.{nm}"))),
                cell(Some(r), col),
            );
        }
    }
    let title = ctx.tr("Tests t multiples (ligne par ligne)", "Multiple t tests (row by row)");
    Ok(ctx.finish(s, title.to_string(), CH_GROUPS, data))
}
