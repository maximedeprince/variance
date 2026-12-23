//! Cronbach's alpha (with exact Feldt confidence interval) and McDonald's omega total
//! (via base R's `stats::factanal(factors = 1)`).

use super::{CH_AGREEMENT, Ctx, need_raw_values, row_values, trim_rows};
use crate::book::{cell, find, interval};
use crate::data::{read_block, unique_names, wide};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::{Export, RExportError};
use variance_analysis::input::is_categorical;
use variance_core::table::{TableKind, VariableType};

/// Base-R computation of Cronbach's alpha, exact Feldt CI, item-rest correlations,
/// alpha-if-dropped and McDonald's omega total via `stats::factanal`.
const CRONBACH_R: &str = r"sub <- data[complete.cases(data[item_cols]), item_cols, drop = FALSE]
X <- as.matrix(sub)
n <- nrow(X); k <- ncol(X)
X <- sweep(X, 2, X[1, ])  # same variances, fewer rounding errors

if (auto_reverse) {
  R0 <- cor(X)
  v1 <- eigen(R0, symmetric = TRUE)$vectors[, 1]
  s1 <- sum(v1)
  if (s1 < 0 || (s1 == 0 && v1[which(v1 != 0)[1]] < 0)) v1 <- -v1
  for (j in seq_len(k)) {
    if (v1[j] < 0) X[, j] <- (min(X[, j]) + max(X[, j])) - X[, j]
  }
}

S <- cov(X); R <- cor(X); sds <- sqrt(diag(S))
tot <- rowSums(X)
tot_var <- var(tot)
alpha_raw <- (k / (k - 1)) * (1 - sum(diag(S)) / tot_var)
r_bar <- (sum(R) - k) / (k * (k - 1))
alpha_std <- if (1 + (k - 1) * r_bar > 0) k * r_bar / (1 + (k - 1) * r_bar) else NaN

df1 <- n - 1; df2 <- (n - 1) * (k - 1)
tail_p <- (1 - conf) / 2
ci <- if (alpha_raw < 1) {
  c(1 - (1 - alpha_raw) * qf(1 - tail_p, df1, df2),
    1 - (1 - alpha_raw) * qf(tail_p, df1, df2))
} else c(1, 1)

item_rest <- numeric(k); drop_raw <- rep(NaN, k)
for (j in seq_len(k)) {
  rest <- tot - X[, j]
  item_rest[j] <- cor(X[, j], rest)
  if (k > 2) {
    S_j <- S[-j, -j, drop = FALSE]
    drop_raw[j] <- ((k - 1) / (k - 2)) * (1 - sum(diag(S_j)) / sum(S_j))
  }
}
names(item_rest) <- item_cols
names(drop_raw) <- item_cols

omega_raw <- NaN; omega_std <- NaN; fa_chi2 <- NaN; fa_p <- NaN
if (k >= 3) {
  ev <- eigen(R, symmetric = TRUE, only.values = TRUE)$values
  if (min(ev) > 1e-10 * max(ev)) {
    fa <- NULL
    try_fa <- function(st) {
      call_fa <- function(ctrl) {
        tryCatch(
          if (is.null(st)) stats::factanal(covmat = R, factors = 1, n.obs = n, lower = 0.005, control = ctrl)
          else stats::factanal(covmat = R, factors = 1, n.obs = n, lower = 0.005, start = matrix(st, k, 1), control = ctrl),
          error = function(e) NULL
        )
      }
      fit <- call_fa(list(opt = list(factr = 1e2)))
      if (is.null(fit)) fit <- call_fa(list())
      if (!is.null(fit) && (is.null(fa) || fit$criteria[1] < fa$criteria[1])) fa <<- fit
    }
    starts <- c(list(NULL, rep(0.5, k), rep(0.2, k)),
                lapply(seq_len(k), function(j) { st <- rep(0.8, k); st[j] <- 0.05; st }))
    for (st in starts) try_fa(st)
    if (!is.null(fa)) {
      L <- as.numeric(fa$loadings)
      U <- as.numeric(fa$uniquenesses)
      if (sum(L * sds) < 0) L <- -L
      omega_std <- sum(L)^2 / (sum(L)^2 + sum(U))
      omega_raw <- sum(L * sds)^2 / (sum(L * sds)^2 + sum(U * sds^2))
      if (k >= 4 && n > k && !is.null(fa$STATISTIC)) {
        fa_chi2 <- as.numeric(fa$STATISTIC)
        fa_p <- as.numeric(fa$PVAL)
      }
    }
  }
}

results <- list(
  alpha_raw = alpha_raw, alpha_std = alpha_std,
  ci_lo = ci[1], ci_hi = ci[2], mean_r = r_bar,
  omega_raw = omega_raw, omega_std = omega_std,
  chi2 = fa_chi2, p_fit = fa_p,
  n = n, k = k, item_rest = item_rest, drop_raw = drop_raw
)
print(results)";

/// Resolves the numeric item column indices matching `variance-analysis`.
fn item_cols(ctx: &Ctx<'_>) -> Result<Vec<usize>, RExportError> {
    let t = ctx.table();
    let is_num = |d: usize| {
        d < t.datasets.len()
            && (t.kind != TableKind::MultipleVariables
                || (!is_categorical(t, d) && t.variable_type(d) != VariableType::Label))
    };
    let explicit = ctx.params.numbers("items");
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
            "Reliability analysis needs at least two numeric item columns.".into(),
        ));
    }
    Ok(cols)
}

/// Exports Cronbach's alpha and McDonald's omega to CSV and base R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    if t.kind != TableKind::MultipleVariables {
        need_raw_values(t)?;
    }
    let cols_idx = item_cols(ctx)?;
    let titles: Vec<String> = cols_idx.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let mut cols: Vec<Vec<Option<f64>>> = if t.kind == TableKind::MultipleVariables {
        cols_idx.iter().map(|&d| (0..t.n_rows).map(|r| t.value(d, 0, r)).collect()).collect()
    } else {
        cols_idx.iter().map(|&d| row_values(t, d)).collect()
    };
    trim_rows(&mut cols);
    let names = unique_names(&titles);
    let data = wide(&names, &cols, ctx.opts.decimal_comma);

    let auto_reverse = ctx.s("reverse", "none") == "auto";
    let conf = rnum(ctx.conf());
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Une colonne par question (item), une ligne par répondant ; les lignes incomplètes \
             sont écartées.",
            "One column per item, one row per respondent; incomplete rows are excluded.",
        ),
    );
    s.section("Alpha de Cronbach et oméga de McDonald", "Cronbach's alpha and McDonald's omega");
    s.note(
        "Alpha brut et standardisé, intervalle exact de Feldt (1965), corrélation item-reste, \
         alpha si l'item est retiré, et oméga total de McDonald à partir d'un modèle factoriel à \
         un facteur par maximum de vraisemblance (stats::factanal).",
        "Raw and standardized alpha, exact Feldt (1965) confidence interval, item-rest \
         correlation, alpha if dropped, and McDonald's omega total from a one-factor \
         maximum-likelihood factor model (stats::factanal).",
    );
    s.code(&format!(
        "item_cols <- {}\nauto_reverse <- {}\nconf <- {conf}",
        rstr_vec(&names),
        if auto_reverse { "TRUE" } else { "FALSE" },
    ));
    s.code(CRONBACH_R);

    let sum = ctx.book.rows("Reliability");
    let cl = ctx.ci_label();
    s.check(
        "Cronbach's alpha (raw)",
        "results$alpha_raw",
        cell(find(sum, "Cronbach's alpha (raw)"), 0),
    );
    s.check("Standardized alpha", "results$alpha_std", cell(find(sum, "Standardized alpha"), 0));
    let (lo, hi) = interval(find(sum, &format!("{cl} of alpha (Feldt)")), 0);
    s.check(format!("{cl} of alpha (Feldt), lower limit"), "results$ci_lo", lo);
    s.check(format!("{cl} of alpha (Feldt), upper limit"), "results$ci_hi", hi);
    s.check(
        "Mean inter-item correlation",
        "results$mean_r",
        cell(find(sum, "Mean inter-item correlation"), 0),
    );
    // factanal stops when the likelihood no longer changes, which leaves six correct digits, and
    // fewer when omega is close to 0.
    for (label, expr) in [
        ("McDonald's omega total (raw)", "results$omega_raw"),
        ("McDonald's omega total (standardized)", "results$omega_std"),
    ] {
        s.check_tol(label, expr, cell(find(sum, label), 0), 1e-5, 1e-8);
    }
    s.check(
        "Goodness-of-fit chi-square",
        "results$chi2",
        cell(find(sum, "Goodness-of-fit chi-square"), 0),
    );
    s.check(
        "Goodness-of-fit P value",
        "results$p_fit",
        cell(find(sum, "Goodness-of-fit P value"), 0),
    );
    let items = ctx.book.rows("Item diagnostics");
    for (title, nm) in titles.iter().zip(&names) {
        if let Some(row) = find(items, title) {
            s.check(
                format!("Item-rest r ({title})"),
                format!("results$item_rest[{}]", rstr(nm)),
                cell(Some(row), 3),
            );
            s.check(
                format!("Alpha if dropped ({title})"),
                format!("results$drop_raw[{}]", rstr(nm)),
                cell(Some(row), 4),
            );
        }
    }
    let title = ctx
        .tr("Alpha de Cronbach et oméga de McDonald", "Cronbach's alpha and McDonald's omega")
        .to_string();
    Ok(ctx.finish(s, title, CH_AGREEMENT, data))
}
