//! Partial correlation (Pearson or Spearman) via linear regression residuals in base R.

use super::{CH_REGRESSION, Ctx, trim_rows};
use crate::book::{cell, find, interval};
use crate::data::{read_block, unique_names, wide};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::{Export, RExportError};
use variance_analysis::input::{dataset_param, is_categorical};
use variance_core::table::VariableType;

/// Resolves `(x, y, controls)` column indices matching `variance-analysis`.
fn resolve_cols(ctx: &Ctx<'_>) -> Result<(usize, usize, Vec<usize>), RExportError> {
    let t = ctx.table();
    let x = dataset_param(ctx.input, "x", 0);
    let y = dataset_param(ctx.input, "y", 1);
    let is_num = |d: usize| {
        d < t.datasets.len() && !is_categorical(t, d) && t.variable_type(d) != VariableType::Label
    };
    if x == y || !is_num(x) || !is_num(y) {
        return Err(RExportError::Data(
            "Partial correlation needs two distinct numeric variables (X and Y).".into(),
        ));
    }
    let explicit = ctx.params.numbers("controls");
    let controls: Vec<usize> = if explicit.is_empty() {
        ctx.input.datasets.iter().copied().filter(|&d| d != x && d != y && is_num(d)).collect()
    } else {
        let mut seen = Vec::new();
        for v in explicit {
            let d = v as usize;
            if d < t.datasets.len() && d != x && d != y && is_num(d) && !seen.contains(&d) {
                seen.push(d);
            }
        }
        seen
    };
    if controls.is_empty() {
        return Err(RExportError::Data(
            "Partial correlation needs at least one control variable.".into(),
        ));
    }
    Ok((x, y, controls))
}

/// Base-R body computing simple and partial correlations from `x_col`, `y_col`, `z_cols`,
/// `use_spearman`, `alt`, and `conf`.
const PARTIAL_R: &str = r#"sub <- data[complete.cases(data[c(x_col, y_col, z_cols)]), , drop = FALSE]
n <- nrow(sub)
x <- sub[[x_col]]
y <- sub[[y_col]]
Z <- as.matrix(sub[z_cols])

# Zero-order (simple) correlation on the same complete rows.
if (use_spearman) {
  ct_s <- suppressWarnings(cor.test(x, y, method = "spearman", exact = FALSE, alternative = alt))
} else {
  ct_s <- cor.test(x, y, alternative = alt)
}
r_simple <- max(-1, min(1, unname(ct_s$estimate)))
if (abs(abs(r_simple) - 1) < 1e-13) r_simple <- sign(r_simple)
ci_simple <- c(NaN, NaN)
if (n > 3 && abs(r_simple) < 1) {
  half_s <- qnorm(0.5 + conf / 2) / sqrt(n - 3)
  ci_simple <- tanh(atanh(r_simple) + c(-1, 1) * half_s)
}

# Partial correlation via QR-orthogonalized residuals on centered (or ranked) variables.
if (use_spearman) {
  x <- rank(x, ties.method = "average")
  y <- rank(y, ties.method = "average")
  Z <- apply(Z, 2, rank, ties.method = "average")
}
xc <- x - mean(x)
yc <- y - mean(y)
Zc <- sweep(Z, 2, colMeans(Z), "-")
norms <- sqrt(colSums(Zc^2))
keep_nz <- norms > 0
Zc <- sweep(Zc[, keep_nz, drop = FALSE], 2, norms[keep_nz], "/")
q_fit <- qr(Zc, tol = 1e-9)
q <- q_fit$rank
dropped <- length(z_cols) - q
Z_ind <- Zc[, q_fit$pivot[seq_len(q)], drop = FALSE]
rx <- lm.fit(Z_ind, xc)$residuals
rx <- lm.fit(Z_ind, rx)$residuals
ry <- lm.fit(Z_ind, yc)$residuals
ry <- lm.fit(Z_ind, ry)$residuals

r_part <- max(-1, min(1, cor(rx, ry)))
if (abs(abs(r_part) - 1) < 1e-13) r_part <- sign(r_part)
df <- n - 2 - q
t_part <- if (abs(r_part) >= 1) sign(r_part) * Inf else r_part * sqrt(df / (1 - r_part^2))
p_part <- switch(alt,
  greater = pt(t_part, df, lower.tail = FALSE),
  less = pt(t_part, df, lower.tail = TRUE),
  2 * pt(-abs(t_part), df)
)
ci_part <- c(NaN, NaN)
if (n > q + 3 && abs(r_part) < 1) {
  half_p <- qnorm(0.5 + conf / 2) / sqrt(n - 3 - q)
  ci_part <- tanh(atanh(r_part) + c(-1, 1) * half_p)
}
results <- list(
  r = r_part, r2 = r_part^2, ci_lo = ci_part[1], ci_hi = ci_part[2],
  t = t_part, df = df, p = p_part,
  r_simple = r_simple, ci_simple_lo = ci_simple[1], ci_simple_hi = ci_simple[2],
  p_simple = ct_s$p.value, n = n, rank_z = q, dropped_z = dropped
)
print(results)"#;

/// Exports a partial correlation results sheet to CSV and base R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    let (x_col, y_col, control_cols) = resolve_cols(ctx)?;
    let use_spearman = ctx.s("method", "pearson") == "spearman";
    let alt = ctx.alternative();
    let conf = rnum(ctx.conf());

    let mut chosen = vec![x_col, y_col];
    chosen.extend_from_slice(&control_cols);
    let titles: Vec<String> = chosen.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let mut cols: Vec<Vec<Option<f64>>> =
        chosen.iter().map(|&d| (0..t.n_rows).map(|r| t.value(d, 0, r)).collect()).collect();
    trim_rows(&mut cols);
    let names = unique_names(&titles);
    let data = wide(&names, &cols, ctx.opts.decimal_comma);

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Variables X, Y et variables de contrôle (une ligne par individu ; les lignes \
             incomplètes sont écartées).",
            "Variables X, Y and control variables (one row per subject; incomplete rows are \
             excluded).",
        ),
    );
    s.section("Corrélation partielle", "Partial correlation");
    s.note(
        "Régression linéaire de X et de Y sur les variables de contrôle (sur les rangs moyens \
         pour Spearman), après centrage et détection de rang QR ; la corrélation de Pearson des \
         résidus donne la corrélation partielle, testée par une loi de Student à n − 2 − q ddl.",
        "Linear regression of X and Y on the control variables (on midranks for Spearman), after \
         centering and QR rank detection; the Pearson correlation of the residuals gives the \
         partial correlation, tested with Student's t on n − 2 − q df.",
    );
    s.code(&format!(
        "x_col <- {}\ny_col <- {}\nz_cols <- {}\nuse_spearman <- {}\nalt <- \"{alt}\"\nconf <- {conf}",
        rstr(&names[0]),
        rstr(&names[1]),
        rstr_vec(&names[2..]),
        if use_spearman { "TRUE" } else { "FALSE" },
    ));
    s.code(PARTIAL_R);

    let rows = ctx.book.rows("Partial correlation");
    let sym = if use_spearman { "rs" } else { "r" };
    let cl = ctx.ci_label();
    s.check(format!("Partial {sym}"), "results$r", cell(find(rows, sym), 0));
    let (lo, hi) = interval(find(rows, &cl), 0);
    s.check(format!("{cl} of partial {sym}, lower limit"), "results$ci_lo", lo);
    s.check(format!("{cl} of partial {sym}, upper limit"), "results$ci_hi", hi);
    s.check("Partial R squared", "results$r2", cell(find(rows, "R squared"), 0));
    s.check("Partial t", "results$t", cell(find(rows, "t"), 0));
    s.check("Partial df", "results$df", cell(find(rows, "df"), 0));
    s.check("Partial P value", "results$p", cell(find(rows, "P value"), 0));
    s.check(format!("Simple {sym}"), "results$r_simple", cell(find(rows, sym), 1));
    let (slo, shi) = interval(find(rows, &cl), 1);
    s.check(format!("{cl} of simple {sym}, lower limit"), "results$ci_simple_lo", slo);
    s.check(format!("{cl} of simple {sym}, upper limit"), "results$ci_simple_hi", shi);
    s.check("Simple P value", "results$p_simple", cell(find(rows, "P value"), 1));
    s.check("Complete rows", "results$n", cell(find(rows, "Complete rows"), 0));
    s.check(
        "Independent control variables",
        "results$rank_z",
        cell(find(rows, "Independent control variables"), 0),
    );
    s.check(
        "Collinear or constant controls dropped",
        "results$dropped_z",
        cell(find(rows, "Collinear or constant controls dropped"), 0),
    );

    let title = ctx.tr("Corrélation partielle", "Partial correlation").to_string();
    Ok(ctx.finish(s, title, CH_REGRESSION, data))
}
