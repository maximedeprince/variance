//! Agreement between raters: Cohen's kappa.

use super::{CH_AGREEMENT, Ctx};
use crate::book::{cell, find, interval};
use crate::data::{Csv, Field, read_block, unique_names};
use crate::rcode::{rnum, rstr};
use crate::{Export, RExportError};

/// The counts of the selected data sets, row by row, as the analysis reads them (rows with a
/// missing count left out), and the CSV with the row titles in its first column.
fn contingency_csv(ctx: &Ctx<'_>) -> (Vec<Vec<f64>>, String) {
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
    (counts, csv.finish())
}

/// Exports Cohen's kappa (unweighted or weighted) to CSV and R.
pub fn export_kappa(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let (counts, data) = contingency_csv(ctx);
    if counts.len() < 2 || counts.len() != counts[0].len() {
        return Err(RExportError::Data(
            "Cohen's kappa needs a square table (the same categories in rows and columns).".into(),
        ));
    }
    let weights = ctx.s("weights", "none");
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        true,
        (
            "Table carrée : lignes = catégories du premier évaluateur, colonnes = les mêmes \
             catégories, dans le même ordre, pour le second.",
            "Square table: rows = categories given by the first rater, columns = the same \
             categories, in the same order, given by the second.",
        ),
    );
    s.section("Kappa de Cohen", "Cohen's kappa");
    s.note(
        "Accord observé et attendu par hasard (pondérés pour un kappa pondéré), kappa, erreurs \
         types de Fleiss, Cohen et Everitt (1969) : la première pour l'intervalle de \
         confiance, la seconde (sous kappa = 0) pour le test z. Poids linéaires 1 − |i − j| / \
         (k − 1), quadratiques 1 − (i − j)² / (k − 1)².",
        "Observed and chance-expected agreement (weighted for a weighted kappa), kappa, and the \
         standard errors of Fleiss, Cohen and Everitt (1969): the first for the confidence \
         interval, the second (under kappa = 0) for the z test. Linear weights 1 − |i − j| / \
         (k − 1), quadratic weights 1 − (i − j)² / (k − 1)².",
    );
    s.code(&format!(
        r#"m <- as.matrix(data); k <- nrow(m); weights <- {weights}; conf <- {conf}
d <- abs(outer(1:k, 1:k, "-")) / (k - 1)
W <- switch(weights, linear = 1 - d, quadratic = 1 - d^2, diag(k))
n <- sum(m); p <- m / n; pr <- rowSums(p); pc <- colSums(p)
po <- sum(W * p); pe <- sum(W * outer(pr, pc))
kappa <- (po - pe) / (1 - pe)
wr <- as.vector(W %*% pc); wc <- as.vector(t(W) %*% pr); wrc <- outer(wr, wc, "+")
s1 <- sum(p * (W - wrc * (1 - kappa))^2) - (kappa - pe * (1 - kappa))^2
s0 <- sum(outer(pr, pc) * (W - wrc)^2) - pe^2
se <- sqrt(max(0, s1 / (n * (1 - pe)^2))); se0 <- sqrt(max(0, s0 / (n * (1 - pe)^2)))
zc <- qnorm(0.5 + conf / 2); z <- kappa / se0
results <- list(po = po, pe = pe, kappa = kappa, se = se,
  ci_lo = kappa - zc * se, ci_hi = kappa + zc * se,
  se0 = se0, z = z, p = 2 * pnorm(-abs(z)), n = n, k = k)
if (weights == "none") results$kmax <- (sum(pmin(pr, pc)) - pe) / (1 - pe)"#,
        weights = rstr(&weights),
        conf = rnum(ctx.conf()),
    ));
    let tab = ctx.book.rows("Kappa");
    s.check("Observed agreement", "results$po", cell(find(tab, "Observed agreement"), 0));
    s.check(
        "Agreement expected by chance",
        "results$pe",
        cell(find(tab, "Agreement expected by chance"), 0),
    );
    s.check("Kappa", "results$kappa", cell(find(tab, "Kappa"), 0));
    s.check("Standard error", "results$se", cell(find(tab, "Standard error"), 0));
    let label = format!("{} of kappa", variance_analysis::build::ci_label(ctx.conf()));
    let (lo, hi) = interval(find(tab, &label), 0);
    s.check("CI of kappa, lower limit", "results$ci_lo", lo);
    s.check("CI of kappa, upper limit", "results$ci_hi", hi);
    s.check(
        "Maximum kappa",
        "results$kmax",
        cell(find(tab, "Maximum kappa allowed by the margins"), 0),
    );
    s.check("SE if kappa = 0", "results$se0", cell(find(tab, "Standard error if kappa = 0"), 0));
    s.check("z", "results$z", cell(find(tab, "z"), 0));
    s.check("P value", "results$p", cell(find(tab, "P value (two-tailed)"), 0));
    s.check("Number of subjects", "results$n", cell(find(tab, "Number of subjects"), 0));
    s.check("Number of categories", "results$k", cell(find(tab, "Number of categories"), 0));
    Ok(ctx.finish(s, ctx.tr("Kappa de Cohen", "Cohen's kappa").to_string(), CH_AGREEMENT, data))
}
