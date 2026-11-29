//! Principal component analysis (PCA): standardized or centered eigendecomposition,
//! variance shares, component selection, eigenvectors, loadings, and PC1/PC2 scores.

use super::{CH_MULTIVARIATE, Ctx};
use crate::book::{cell, find};
use crate::data::{mv_wide, read_block};
use crate::rcode::{rnum, rstr};
use crate::script::{Expected, Script};
use crate::{Export, RExportError};
use variance_core::results::{ResultValue, RowStyle};

/// Appends comparison checks for PCA components, loadings, eigenvectors, and PC1/PC2 scores.
fn emit_pca_checks(ctx: &Ctx<'_>, s: &mut Script, sel: &str) {
    let sum = ctx.book.rows("Components");
    let ncols = ctx.book.columns("Components").len();
    for (label, key) in [
        ("Eigenvalue", "eigen"),
        ("Proportion of variance (%)", "prop"),
        ("Cumulative proportion (%)", "cum"),
    ] {
        let r = find(sum, label);
        for k in 0..ncols {
            s.check(
                format!("PC{}: {label}", k + 1),
                format!("results[['{key}.{}']]", k + 1),
                cell(r, k),
            );
        }
    }
    if sel != "parallel"
        && let Some(r) = find(sum, "Selected")
    {
        let yes =
            r.cells.iter().filter(|c| matches!(c, ResultValue::Text(t) if t == "Yes")).count();
        s.check("Selected components", "results$selected", Expected::Value(yes as f64));
    }
    for (tab_name, key) in [("Loadings", "load"), ("Eigenvectors", "vec")] {
        let rows = ctx.book.rows(tab_name);
        let nc = ctx.book.columns(tab_name).len();
        for (j, r) in rows.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
            for k in 0..nc.min(3) {
                let expr = format!("results[['{key}.{}.{}']]", j + 1, k + 1);
                s.check(format!("{tab_name} ({}, PC{})", r.label, k + 1), expr, cell(Some(r), k));
            }
        }
    }
    if let Some(o) = ctx.book.output("Score plot") {
        let nr = o.table.n_rows;
        let step = (nr / 10).max(1);
        for r in (0..nr).step_by(step) {
            if let Some(v1) = o.table.x_value(r) {
                s.check(
                    format!("Score PC1 (row {})", r + 1),
                    format!("results[['score1.{}']]", r + 1),
                    Expected::Value(v1),
                );
            }
            if let Some(v2) = o.table.value(0, 0, r) {
                s.check(
                    format!("Score PC2 (row {})", r + 1),
                    format!("results[['score2.{}']]", r + 1),
                    Expected::Value(v2),
                );
            }
        }
    }
}

/// Exports a principal component analysis (PCA) results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    let dep_name = ctx.s("dependent", "").trim().to_string();
    let dependent: Option<usize> = (!dep_name.is_empty())
        .then(|| t.datasets.iter().position(|d| d.title.eq_ignore_ascii_case(&dep_name)))
        .flatten();
    let vars: Vec<usize> = variance_analysis::input::datasets_param(ctx.input, "variables")
        .into_iter()
        .filter(|&d| {
            !variance_analysis::input::is_categorical(t, d)
                && t.variable_type(d) != variance_core::table::VariableType::Label
                && Some(d) != dependent
        })
        .collect();
    if vars.len() < 2 {
        return Err(RExportError::Data("PCA needs at least two continuous variables.".into()));
    }
    let mut csv_vars = vars.clone();
    if let Some(dep) = dependent {
        csv_vars.push(dep);
    }
    let (data, _cols) = mv_wide(t, &csv_vars, ctx.opts.decimal_comma);
    let std = ctx.s("method", "standardize") != "center";
    let sel = ctx.s("selection", "parallel");
    let threshold = ctx.params.f64("threshold", 1.0);
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Variables continues analysées (une ligne par individu).",
            "Continuous variables analysed (one row per observation).",
        ),
    );
    s.section("Analyse en composantes principales (ACP)", "Principal component analysis (PCA)");
    s.note(
        "Décomposition spectrale de la matrice de corrélation (variables standardisées) ou de \
         covariance (variables centrées uniquement) sur les lignes complètes. Le signe de chaque \
         vecteur propre rend positive sa plus grande coordonnée en valeur absolue.",
        "Eigendecomposition of the correlation matrix (standardized variables) or covariance \
         matrix (centered only) on complete rows. Each eigenvector is oriented so its largest \
         coordinate in magnitude is positive.",
    );
    s.code(&format!(
        r#"X_all <- as.matrix(data)
X0 <- X_all[, seq_len({n_vars}), drop = FALSE]
varying <- apply(X0, 2, function(u) {{ u <- u[!is.na(u)]; length(u) > 0L && any(u != u[1]) }})
keep_cols <- c(which(varying), if (ncol(X_all) > {n_vars}L) ncol(X_all) else integer(0))
X_cc <- X_all[complete.cases(X_all[, keep_cols, drop = FALSE]), , drop = FALSE]
X <- X_cc[, which(varying), drop = FALSE]
n <- nrow(X); k <- ncol(X)
Z <- sweep(X, 2, X[1, ]); Z <- sweep(Z, 2, colMeans(Z))
if ({std}) {{ sd_z <- apply(Z, 2, function(u) sqrt(sum(u^2) / (n - 1))); Z <- sweep(Z, 2, sd_z, "/") }}
C <- crossprod(Z) / (n - 1)
e <- eigen(C, symmetric = TRUE)
lam <- e$values; lam[lam <= 1e-12 * max(lam)] <- 0; V <- e$vectors
for (j in seq_len(k)) {{
  i <- which(abs(V[, j]) >= max(abs(V[, j])) * (1 - 1e-9))[1]
  if (V[i, j] < 0) V[, j] <- -V[, j]
}}
tot <- sum(lam); prop <- lam / tot; cum <- cumsum(prop)
results <- list()
for (j in seq_len(k)) {{
  results[[paste0("eigen.", j)]] <- lam[j]
  results[[paste0("prop.", j)]] <- 100 * prop[j]
  results[[paste0("cum.", j)]] <- 100 * cum[j]
}}
sel <- {sel}; th <- {th}
m_sel <- switch(sel, kaiser = sum(lam > 1), threshold = sum(lam > th),
                fixed = min(floor(th), k), variance = which(cum >= th / 100 - 1e-12)[1], NA)
if (!is.na(m_sel)) results$selected <- max(1, m_sel)
gap <- function(j) min(abs(lam[j] - lam[-j])) / max(lam[1], 1e-300)
scores <- Z %*% V
for (j in seq_len(k)) {{
  if (k > 1L && gap(j) < 1e-6) next
  for (i in seq_len(k)) {{
    results[[paste0("vec.", i, ".", j)]] <- V[i, j]
    results[[paste0("load.", i, ".", j)]] <- V[i, j] * sqrt(lam[j])
  }}
  if (j <= 2L) for (r in seq_len(n)) results[[paste0("score", j, ".", r)]] <- scores[r, j]
}}"#,
        std = if std { "TRUE" } else { "FALSE" },
        sel = rstr(&sel),
        th = rnum(threshold),
        n_vars = vars.len(),
    ));
    emit_pca_checks(ctx, &mut s, &sel);
    Ok(ctx.finish(
        s,
        ctx.tr("Analyse en composantes principales", "Principal component analysis").to_string(),
        CH_MULTIVARIATE,
        data,
    ))
}
