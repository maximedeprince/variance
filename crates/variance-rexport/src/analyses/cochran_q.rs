//! Cochran's Q test for repeated binary responses across matched conditions, with per-condition
//! Wilson score confidence intervals and pairwise McNemar post-hoc comparisons.

use super::{CH_CONTINGENCY, Ctx, need_raw_values, row_values, trim_rows};
use crate::book::{cell, find, interval};
use crate::data::{read_block, unique_names, wide};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::{Export, RExportError};
use variance_analysis::input::is_categorical;
use variance_core::table::{TableKind, VariableType};

/// Base-R computation of Cochran's Q, per-condition Wilson intervals, and pairwise McNemar tests.
const COCHRAN_R: &str = r#"sub <- data[complete.cases(data[cond_cols]), cond_cols, drop = FALSE]
X <- as.matrix(sub)
n <- nrow(X); k <- ncol(X)
C <- colSums(X)
R <- rowSums(X)
Ttot <- sum(C)
den <- sum(R * (k - R))
Q <- k * (k - 1) * sum((C - Ttot / k)^2) / den
df <- k - 1
p_val <- pchisq(Q, df, lower.tail = FALSE)
n_disc <- sum(R > 0 & R < k)

wilson <- function(x, m) {
  suppressWarnings(prop.test(x, m, conf.level = conf, correct = FALSE))$conf.int
}
props <- C / n
ci_lo <- numeric(k); ci_hi <- numeric(k)
for (j in seq_len(k)) {
  ci <- wilson(C[j], n)
  ci_lo[j] <- ci[1]; ci_hi[j] <- ci[2]
}
names(props) <- cond_cols; names(ci_lo) <- cond_cols; names(ci_hi) <- cond_cols

results <- list(q = Q, df = df, p = p_val, n = n, n_disc = n_disc)
for (j in seq_len(k)) {
  nm <- cond_cols[j]
  results[[paste0("prop.", nm)]] <- props[j]
  results[[paste0("prop_lo.", nm)]] <- ci_lo[j]
  results[[paste0("prop_hi.", nm)]] <- ci_hi[j]
}

if (do_pairwise) {
  pairs <- combn(seq_len(k), 2, simplify = FALSE)
  raw_p <- numeric(length(pairs))
  pair_keys <- character(length(pairs))
  for (idx in seq_along(pairs)) {
    i <- pairs[[idx]][1]; j <- pairs[[idx]][2]
    b <- sum(X[, i] == 1 & X[, j] == 0)
    c_cnt <- sum(X[, i] == 0 & X[, j] == 1)
    disc <- b + c_cnt
    raw_p[idx] <- if (disc == 0) {
      1.0
    } else if (pw_test == "exact") {
      binom.test(b, disc, p = 0.5)$p.value
    } else if (pw_test == "chi_cc") {
      pchisq(max(0, abs(b - c_cnt) - 1)^2 / disc, 1, lower.tail = FALSE)
    } else {
      pchisq((b - c_cnt)^2 / disc, 1, lower.tail = FALSE)
    }
    pair_keys[idx] <- paste0(cond_cols[i], " vs. ", cond_cols[j])
  }
  adj_p <- if (correction == "holm_sidak") {
    ord <- order(raw_p)
    m <- length(raw_p)
    out <- numeric(m)
    prev <- 0
    for (r in seq_len(m)) {
      v <- 1 - (1 - raw_p[ord[r]])^(m - r + 1)
      prev <- max(prev, min(1, v))
      out[ord[r]] <- prev
    }
    out
  } else {
    r_method <- switch(correction,
      bonferroni = "bonferroni", fdr_bh = "BH", none = "none", "holm")
    p.adjust(raw_p, method = r_method)
  }
  for (idx in seq_along(pairs)) {
    results[[paste0("pw_p.", pair_keys[idx])]] <- raw_p[idx]
    results[[paste0("pw_padj.", pair_keys[idx])]] <- adj_p[idx]
  }
}
print(results)"#;

/// Resolves the selected binary condition column indices matching `variance-analysis`.
fn cond_cols(ctx: &Ctx<'_>) -> Result<Vec<usize>, RExportError> {
    let t = ctx.table();
    let is_num = |d: usize| {
        d < t.datasets.len()
            && (t.kind != TableKind::MultipleVariables
                || (!is_categorical(t, d) && t.variable_type(d) != VariableType::Label))
    };
    let explicit = ctx.params.numbers("conditions");
    let cols: Vec<usize> = if explicit.is_empty() {
        ctx.input.datasets.iter().copied().filter(|&d| is_num(d)).collect()
    } else {
        let mut seen = Vec::new();
        for v in explicit {
            let d = v as usize;
            if is_num(d) && !seen.contains(&d) {
                seen.push(d);
            }
        }
        seen
    };
    if cols.len() < 2 {
        return Err(RExportError::Data(
            "Cochran's Q test needs at least two binary (0/1) columns.".into(),
        ));
    }
    Ok(cols)
}

/// Exports a Cochran's Q analysis results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let cols = cond_cols(ctx)?;
    let raw_titles: Vec<String> = cols.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let names = unique_names(&raw_titles);
    let mut series: Vec<Vec<Option<f64>>> = cols.iter().map(|&d| row_values(t, d)).collect();
    trim_rows(&mut series);
    let data = wide(&names, &series, ctx.opts.decimal_comma);

    let conf = ctx.conf();
    let do_pairwise = ctx.params.bool("pairwise", true);
    let pw_test = ctx.s("pairwise_test", "exact");
    let correction = ctx.s("correction", "holm");

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Une ligne par sujet, une colonne par condition (0 ou 1) ; les lignes incomplètes sont écartées.",
            "One row per subject, one column per condition (0 or 1); incomplete rows are excluded.",
        ),
    );
    s.section(
        "Test Q de Cochran et comparaisons de McNemar",
        "Cochran's Q test and McNemar comparisons",
    );
    s.note(
        "Q = k(k − 1) Σ (C_j − T/k)² / Σ R_i(k − R_i), suivi d'une loi du χ² à k − 1 ddl (identique à DescTools::CochranQTest). Intervalles de Wilson par condition et tests de McNemar par paires.",
        "Q = k(k − 1) Σ (C_j − T/k)² / Σ R_i(k − R_i), asymptotic chi-square with k − 1 df (identical to DescTools::CochranQTest). Wilson intervals per condition and pairwise McNemar tests.",
    );
    s.code(&format!(
        "cond_cols <- {}\nconf <- {}\ndo_pairwise <- {}\npw_test <- {}\ncorrection <- {}\n{COCHRAN_R}",
        rstr_vec(&names),
        rnum(conf),
        if do_pairwise { "TRUE" } else { "FALSE" },
        rstr(&pw_test),
        rstr(&correction),
    ));

    let main = ctx.book.rows("Cochran's Q test");
    s.check("Cochran's Q", "results$q", cell(find(main, "Cochran's Q"), 0));
    s.check("df", "results$df", cell(find(main, "df"), 0));
    s.check("P value", "results$p", cell(find(main, "P value"), 0));
    s.check("Complete subjects", "results$n", cell(find(main, "Complete subjects"), 0));
    s.check("Discordant subjects", "results$n_disc", cell(find(main, "Discordant subjects"), 0));

    let conds = ctx.book.rows("Conditions");
    for (orig, nm) in raw_titles.iter().zip(&names) {
        if let Some(row) = find(conds, orig) {
            s.check(
                format!("{orig}: proportion"),
                format!("results[[{}]]", rstr(&format!("prop.{nm}"))),
                cell(Some(row), 2),
            );
            let (lo, hi) = interval(Some(row), 3);
            s.check(
                format!("{orig}: CI lower"),
                format!("results[[{}]]", rstr(&format!("prop_lo.{nm}"))),
                lo,
            );
            s.check(
                format!("{orig}: CI upper"),
                format!("results[[{}]]", rstr(&format!("prop_hi.{nm}"))),
                hi,
            );
        }
    }

    if do_pairwise {
        let pw = ctx.book.rows("Pairwise McNemar");
        for i in 0..names.len() {
            for j in (i + 1)..names.len() {
                let row_label = format!("{} vs. {}", raw_titles[i], raw_titles[j]);
                let key_suffix = format!("{} vs. {}", names[i], names[j]);
                if let Some(row) = find(pw, &row_label) {
                    s.check(
                        format!("{row_label}: raw P"),
                        format!("results[[{}]]", rstr(&format!("pw_p.{key_suffix}"))),
                        cell(Some(row), 3),
                    );
                    s.check(
                        format!("{row_label}: adjusted P"),
                        format!("results[[{}]]", rstr(&format!("pw_padj.{key_suffix}"))),
                        cell(Some(row), 4),
                    );
                }
            }
        }
    }

    let title = ctx.tr("Test Q de Cochran", "Cochran's Q test").to_string();
    Ok(ctx.finish(s, title, CH_CONTINGENCY, data))
}
