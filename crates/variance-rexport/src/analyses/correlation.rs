//! Correlation (Pearson, Spearman or Kendall's tau-b): one coefficient per data set of an XY
//! table, or a matrix of coefficients between the columns of a column or multiple-variables
//! table.

use super::{CH_REGRESSION, Ctx, need_raw_values, row_values, trim_rows};
use crate::book::{cell, find, interval};
use crate::data::{read_block, unique_names, wide, xy_wide};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::Script;
use crate::{Export, RExportError};
use variance_core::TableKind;

/// Correlation method requested in `method`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Method {
    Pearson,
    Spearman,
    Kendall,
}

impl Method {
    fn read(ctx: &Ctx<'_>) -> Self {
        match ctx.s("method", "pearson").as_str() {
            "spearman" => Self::Spearman,
            "kendall" => Self::Kendall,
            _ => Self::Pearson,
        }
    }

    fn tab_name(self) -> &'static str {
        match self {
            Self::Pearson => "Pearson r",
            Self::Spearman => "Spearman r",
            Self::Kendall => "Kendall's tau-b",
        }
    }

    fn symbol(self) -> &'static str {
        match self {
            Self::Kendall => "tau-b",
            Self::Pearson | Self::Spearman => "r",
        }
    }

    fn title(self, ctx: &Ctx<'_>) -> &'static str {
        match self {
            Self::Pearson => ctx.tr("Corrélation de Pearson", "Pearson correlation"),
            Self::Spearman => ctx.tr("Corrélation de Spearman", "Spearman correlation"),
            Self::Kendall => ctx.tr("Corrélation tau-b de Kendall", "Kendall's tau-b correlation"),
        }
    }
}

/// Exports XY correlation (X against each Y data set).
fn export_xy(ctx: &Ctx<'_>, method: Method) -> Export {
    let mut s = ctx.script();
    let (data, sets) = xy_wide(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma);
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Colonne X, puis les Y de chaque série (une colonne par réplicat) ; une case vide \
             est une valeur manquante (NA).",
            "Column X, then the Ys of each data set (one column per replicate); an empty \
             cell is a missing value (NA).",
        ),
    );
    correlate_function(ctx, &mut s, method);
    s.section("Corrélation de X avec chaque série", "Correlation of X with each data set");
    s.note(
        "Comme dans Variance, Y est la moyenne des réplicats de chaque ligne.",
        "As in Variance, Y is the mean of the replicates of each row.",
    );
    s.code("results <- list()");
    let tab_name = method.tab_name();
    let rows = ctx.book.rows(tab_name);
    let var_cols = ctx.book.columns(tab_name);
    let cl = ctx.ci_label();
    let sym = method.symbol();
    for set in &sets {
        let extra_r = if method == Method::Kendall {
            format!(
                r#"
results$se[{key}] <- res[["se"]]
results$concordant[{key}] <- res[["concordant"]]
results$discordant[{key}] <- res[["discordant"]]"#,
                key = rstr(&set.title)
            )
        } else {
            format!("\nresults$r2[{key}] <- res[[\"r\"]]^2", key = rstr(&set.title))
        };
        s.code(&format!(
            r#"y <- rowMeans(data[{cols}], na.rm = TRUE)
res <- correlate(data$X, y)
cat({title}, "\n"); print(res)
results$r[{key}] <- res[["r"]]
results$ci_lo[{key}] <- res[["ci_lo"]]
results$ci_hi[{key}] <- res[["ci_hi"]]
results$p[{key}] <- res[["p"]]
results$n[{key}] <- res[["n"]]{extra_r}"#,
            cols = rstr_vec(&set.columns),
            key = rstr(&set.title),
            title = rstr(&set.title)
        ));
        let Some(j) = var_cols.iter().position(|c| *c == set.title) else { continue };
        let at = |q: &str| format!("results${q}[{}]", rstr(&set.title));
        let lab = |q: &str| format!("{q} ({})", set.title);
        s.check(lab(sym), at("r"), cell(find(rows, sym), j));
        let (lo, hi) = interval(find(rows, &cl), j);
        s.check(lab(&format!("{cl} of {sym}, lower limit")), at("ci_lo"), lo);
        s.check(lab(&format!("{cl} of {sym}, upper limit")), at("ci_hi"), hi);
        if method == Method::Kendall {
            s.check(lab("Std. Error"), at("se"), cell(find(rows, "Std. Error"), j));
            s.check(
                lab("Concordant pairs"),
                at("concordant"),
                cell(find(rows, "Concordant pairs"), j),
            );
            s.check(
                lab("Discordant pairs"),
                at("discordant"),
                cell(find(rows, "Discordant pairs"), j),
            );
        } else {
            s.check(lab("R squared"), at("r2"), cell(find(rows, "R squared"), j));
        }
        s.check(lab("P value"), at("p"), cell(find(rows, "P value"), j));
        s.check(lab("Number of XY pairs"), at("n"), cell(find(rows, "Number of XY pairs"), j));
    }
    ctx.finish(s, method.title(ctx).to_string(), CH_REGRESSION, data)
}

/// Exports a pairwise correlation matrix for column or multiple-variables tables.
fn export_matrix(ctx: &Ctx<'_>, method: Method) -> Result<Export, RExportError> {
    let t = ctx.table();
    let (titles, mut cols): (Vec<String>, Vec<Vec<Option<f64>>>) = if t.kind
        == TableKind::MultipleVariables
    {
        ctx.input
            .datasets
            .iter()
            .filter(|&&d| !variance_analysis::input::is_categorical(t, d))
            .map(|&d| {
                (t.datasets[d].title.clone(), (0..t.n_rows).map(|r| t.value(d, 0, r)).collect())
            })
            .unzip()
    } else {
        need_raw_values(t)?;
        ctx.input.datasets.iter().map(|&d| (t.datasets[d].title.clone(), row_values(t, d))).unzip()
    };
    if titles.len() < 2 {
        return Err(RExportError::Data("Correlation needs at least two variables.".into()));
    }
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
            "Une colonne par variable, une ligne par individu ; une case vide est une valeur \
             manquante (NA).",
            "One column per variable, one row per individual; an empty cell is a missing value \
             (NA).",
        ),
    );
    correlate_function(ctx, &mut s, method);
    s.section("Matrice des corrélations", "Correlation matrix");
    s.code(&format!("columns <- {}\nresults <- list()", rstr_vec(&names)));
    if ctx.s("missing", "pairwise") == "listwise" {
        s.note(
            "Valeurs manquantes : une ligne incomplète est retirée de toutes les corrélations.",
            "Missing values: an incomplete row is removed from every correlation.",
        );
        s.code("data <- data[complete.cases(data[columns]), , drop = FALSE]");
    } else {
        s.note(
            "Valeurs manquantes : chaque corrélation utilise toutes les paires complètes de ses \
             deux variables.",
            "Missing values: each correlation uses every complete pair of its two variables.",
        );
    }
    s.code(
        r#"pairs <- t(combn(length(columns), 2))
cors <- t(apply(pairs, 1, function(ij) correlate(data[[columns[ij[1]]]], data[[columns[ij[2]]]])))
rownames(cors) <- paste0(columns[pairs[, 1]], "-", columns[pairs[, 2]])
print(cors)
results$r <- cors[, "r"]
results$p <- cors[, "p"]
results$ci_lo <- cors[, "ci_lo"]
results$ci_hi <- cors[, "ci_hi"]"#,
    );
    let tab_name = method.tab_name();
    let sym = method.symbol();
    let rr = ctx.book.rows(tab_name);
    let pr = ctx.book.rows("P values");
    let cr = ctx.book.rows(&format!("{} of {sym}", ctx.ci_label()));
    let var_names = ctx.book.columns(tab_name);
    for i in 0..names.len() {
        for j in i + 1..names.len() {
            let (Some(gi), Some(gj)) = (
                var_names.iter().position(|c| *c == titles[i]),
                var_names.iter().position(|c| *c == titles[j]),
            ) else {
                continue;
            };
            let key = format!("{}-{}", names[i], names[j]);
            let at = |q: &str| format!("cors[{}, {}]", rstr(&key), rstr(q));
            let lab = |q: &str| format!("{q} ({} / {})", titles[i], titles[j]);
            s.check(lab(sym), at("r"), cell(rr.get(gi), gj));
            s.check(lab("P value"), at("p"), cell(pr.get(gi), gj));
            let (lo, hi) = interval(cr.get(gi), gj);
            s.check(lab(&format!("CI of {sym}, lower limit")), at("ci_lo"), lo);
            s.check(lab(&format!("CI of {sym}, upper limit")), at("ci_hi"), hi);
        }
    }
    Ok(ctx.finish(s, method.title(ctx).to_string(), CH_REGRESSION, data))
}

/// Exports a Pearson, Spearman or Kendall correlation results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let method = Method::read(ctx);
    if ctx.table().kind == TableKind::XY {
        Ok(export_xy(ctx, method))
    } else {
        export_matrix(ctx, method)
    }
}

/// Emits the base-R Kendall's tau-b helper (exact P for `n < 50` untied, symmetric
/// Brown-Benedetti SE and CI).
fn kendall_function(ctx: &Ctx<'_>, s: &mut Script, alt: &str, conf: &str) {
    s.note(
        "Tau-b de Kendall (cor.test, method = \"kendall\") : P exacte si n < 50 sans \
         ex aequo, approximation normale avec correction des ex aequo sinon, et erreur \
         type / intervalle de confiance symétriques de Brown et Benedetti (1977).",
        "Kendall's tau-b (cor.test, method = \"kendall\"): exact P value when n < 50 \
         without ties, tie-corrected normal approximation otherwise, and symmetric \
         Brown-Benedetti (1977) asymptotic standard error and confidence interval.",
    );
    s.code(&format!(
        r#"correlate <- function(x, y) {{
  ok <- is.finite(x) & is.finite(y)
  x <- x[ok]; y <- y[ok]; n <- length(x)
  if (n < 3 || sd(x) == 0 || sd(y) == 0) {{
    # {empty}
    return(c(r = NaN, se = NaN, ci_lo = NaN, ci_hi = NaN, p = NaN, concordant = NaN, discordant = NaN, n = NaN))
  }}
  exact <- (n < 50) && !anyDuplicated(x) && !anyDuplicated(y)
  test <- suppressWarnings(cor.test(x, y, method = "kendall", exact = exact, alternative = "{alt}"))
  counts <- vapply(seq_len(n), function(i) {{
    sx <- sign(x[i] - x); sy <- sign(y[i] - y); pr <- sx * sy
    c(sum(pr > 0), sum(pr < 0), sum(sx == 0), sum(sy == 0))
  }}, numeric(4))
  c_i <- counts[1, ]; d_i <- counts[2, ]; rk <- counts[3, ]; ck <- counts[4, ]
  dr <- n * n - sum(rk); dc <- n * n - sum(ck)
  denom <- sqrt(dr * dc)
  tau <- max(-1, min(1, (sum(c_i) - sum(d_i)) / denom))
  g <- 2 * (c_i - d_i) / denom - tau * ((n - rk) / dr + (n - ck) / dc)
  se <- sqrt(max(0, sum(g^2)))
  zc <- qnorm(0.5 + {conf} / 2)
  ci <- pmax(-1, pmin(1, tau + c(-1, 1) * zc * se))
  c(r = tau, se = se, ci_lo = ci[1], ci_hi = ci[2], p = test$p.value,
    concordant = sum(c_i) / 2, discordant = sum(d_i) / 2, n = n)
}}"#,
        empty = ctx.tr(
            "Non calculable : Variance laisse alors toute la colonne vide.",
            "Not computable: Variance then leaves the whole column empty."
        )
    ));
}

/// R function `correlate(x, y)`: coefficient, interval, P value and number of pairs.
fn correlate_function(ctx: &Ctx<'_>, s: &mut Script, method: Method) {
    let alt = ctx.alternative();
    let conf = rnum(ctx.conf());
    s.section("Fonction de corrélation", "Correlation function");
    if method == Method::Kendall {
        kendall_function(ctx, s, alt, &conf);
        return;
    }
    if method == Method::Spearman {
        s.note(
            "Corrélation de Spearman (corrélation des rangs). Comme le précise le guide, la P \
             vient de l'approximation de Student (exact = FALSE ; cor.test donnerait sinon une \
             P exacte pour les petits échantillons sans ex aequo) et l'intervalle de la \
             transformation z de Fisher, tanh(atanh(r) ± z/√(n − 3)).",
            "Spearman correlation (correlation of the ranks). As the guide says, the P value \
             comes from Student's approximation (exact = FALSE; otherwise cor.test would give an \
             exact P value for small samples without ties) and the interval from Fisher's z \
             transformation, tanh(atanh(r) ± z/√(n − 3)).",
        );
    } else {
        s.note(
            "Corrélation de Pearson (cor.test), avec l'intervalle de confiance bilatéral de la \
             transformation z de Fisher, même pour un test unilatéral.",
            "Pearson correlation (cor.test), with the two-sided confidence interval of Fisher's \
             z transformation, even for a one-tailed test.",
        );
    }
    s.note(
        "Il faut au moins 3 paires et deux variables qui varient ; une corrélation parfaite \
         (|r| = 1) n'a pas d'intervalle.",
        "At least 3 pairs and two varying variables are needed; a perfect correlation \
         (|r| = 1) has no interval.",
    );
    let (test, ci) = if method == Method::Spearman {
        (
            format!(
                "suppressWarnings(cor.test(x, y, method = \"spearman\", exact = FALSE, \
                 alternative = \"{alt}\"))"
            ),
            format!("tanh(atanh(r) + c(-1, 1) * qnorm(0.5 + {conf} / 2) / sqrt(n - 3))"),
        )
    } else {
        (
            format!("cor.test(x, y, alternative = \"{alt}\")"),
            format!("cor.test(x, y, conf.level = {conf})$conf.int"),
        )
    };
    s.code(&format!(
        r"correlate <- function(x, y) {{
  ok <- is.finite(x) & is.finite(y)
  x <- x[ok]; y <- y[ok]; n <- length(x)
  if (n < 3 || sd(x) == 0 || sd(y) == 0) {{
    # {empty}
    return(c(r = NaN, ci_lo = NaN, ci_hi = NaN, p = NaN, n = NaN))
  }}
  test <- {test}
  r <- max(-1, min(1, unname(test$estimate)))
  if (abs(abs(r) - 1) < 1e-13) r <- sign(r)
  ci <- c(NaN, NaN)
  if (n > 3 && abs(r) < 1) ci <- {ci}
  c(r = r, ci_lo = ci[1], ci_hi = ci[2], p = test$p.value, n = n)
}}",
        empty = ctx.tr(
            "Non calculable : Variance laisse alors toute la colonne vide.",
            "Not computable: Variance then leaves the whole column empty."
        )
    ));
}
