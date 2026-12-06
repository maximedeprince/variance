//! Agreement between raters: Cohen's and Fleiss' kappas.

use super::{CH_AGREEMENT, Ctx};
use crate::book::{cell, find, interval};
use crate::data::{Csv, Field, read_block, read_block_text, unique_names};
use crate::rcode::{rnum, rstr};
use crate::{Export, RExportError};
use variance_analysis::input::rater_variables;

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

/// The ratings of the selected data sets (row labels excepted) as text, one line per subject
/// with at least one rating (a missing rating is an empty field).
fn ratings_csv(ctx: &Ctx<'_>) -> String {
    let t = ctx.table();
    let raters = rater_variables(t, &ctx.input.datasets);
    let titles: Vec<String> = raters.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&unique_names(&titles));
    for r in 0..t.used_rows() {
        let ratings: Vec<Option<String>> = raters.iter().map(|&d| t.category(d, r)).collect();
        if ratings.iter().all(Option::is_none) {
            continue;
        }
        let fields: Vec<Field<'_>> =
            ratings.iter().map(|c| c.as_deref().map_or(Field::Num(None), Field::Text)).collect();
        csv.line(&fields);
    }
    csv.finish()
}

/// Exports Fleiss' kappa, overall and for each category, to CSV and R.
pub fn export_fleiss_kappa(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    if rater_variables(ctx.table(), &ctx.input.datasets).len() < 2 {
        return Err(RExportError::Data(
            "Fleiss' kappa needs at least two variables (one column per rater).".into(),
        ));
    }
    let data = ratings_csv(ctx);
    let mut s = ctx.script();
    read_block_text(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        (
            "Une colonne par évaluateur, une ligne par sujet ; chaque note est lue comme du \
             texte : c'est une catégorie.",
            "One column per rater, one row per subject; each rating is read as text: it is a \
             category.",
        ),
    );
    s.section("Kappa de Fleiss", "Fleiss' kappa");
    s.note(
        "Kappa de Fleiss (1971) sur les sujets notés par tous les évaluateurs. Son erreur type \
         sous kappa = 0 (Fleiss, Nee et Landis, 1979) sert au test z et à l'intervalle de \
         confiance. Kappa de chaque catégorie : cette catégorie contre toutes les autres.",
        "Fleiss' kappa (1971) of the subjects rated by every rater. Its standard error under \
         kappa = 0 (Fleiss, Nee and Landis, 1979) gives the z test and the confidence \
         interval. Kappa of each category: this category against all the others.",
    );
    s.code(&format!(
        r"x <- as.matrix(data); m <- ncol(x); conf <- {conf}
rated <- rowSums(!is.na(x))
complete <- x[rated == m, , drop = FALSE]
left_out <- sum(rated > 0 & rated < m)
lev <- sort(unique(as.vector(complete)))
counts <- matrix(sapply(lev, function(l) rowSums(complete == l)), ncol = length(lev),
  dimnames = list(NULL, lev))
N <- nrow(counts); pairs <- N * m * (m - 1)
pj <- colSums(counts) / (N * m)
po <- mean((rowSums(counts^2) - m) / (m * (m - 1))); pe <- sum(pj^2)
kappa <- (po - pe) / (1 - pe)
pq <- sum(pj * (1 - pj))
se0 <- sqrt(2 * (pq^2 - sum(pj * (1 - pj) * (1 - 2 * pj))) / (pq^2 * pairs))
zc <- qnorm(0.5 + conf / 2); z <- kappa / se0
kj <- 1 - colSums(counts * (m - counts)) / (pairs * pj * (1 - pj))
sej <- sqrt(2 / pairs); zj <- kj / sej
results <- list(po = po, pe = pe, kappa = kappa,
  ci_lo = kappa - zc * se0, ci_hi = kappa + zc * se0,
  se0 = se0, z = z, p = 2 * pnorm(-abs(z)), n = N, left_out = left_out, raters = m,
  k = length(lev), pj = pj, kj = kj, sej = sej, zj = zj, pvj = 2 * pnorm(-abs(zj)))",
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
    let label = format!("{} of kappa", variance_analysis::build::ci_label(ctx.conf()));
    let (lo, hi) = interval(find(tab, &label), 0);
    s.check("CI of kappa, lower limit", "results$ci_lo", lo);
    s.check("CI of kappa, upper limit", "results$ci_hi", hi);
    s.check("SE if kappa = 0", "results$se0", cell(find(tab, "Standard error if kappa = 0"), 0));
    s.check("z", "results$z", cell(find(tab, "z"), 0));
    s.check("P value", "results$p", cell(find(tab, "P value (two-tailed)"), 0));
    s.check("Number of subjects", "results$n", cell(find(tab, "Number of subjects"), 0));
    s.check(
        "Subjects left out",
        "results$left_out",
        cell(find(tab, "Subjects left out (a rating is missing)"), 0),
    );
    s.check("Number of raters", "results$raters", cell(find(tab, "Number of raters"), 0));
    s.check("Number of categories", "results$k", cell(find(tab, "Number of categories"), 0));
    for row in ctx.book.rows("Each category") {
        let name = &row.label;
        let key = rstr(name);
        s.check(format!("{name}: proportion"), format!("results$pj[[{key}]]"), cell(Some(row), 0));
        s.check(format!("{name}: kappa"), format!("results$kj[[{key}]]"), cell(Some(row), 1));
        s.check(format!("{name}: SE if kappa = 0"), "results$sej", cell(Some(row), 2));
        s.check(format!("{name}: z"), format!("results$zj[[{key}]]"), cell(Some(row), 3));
        s.check(format!("{name}: P value"), format!("results$pvj[[{key}]]"), cell(Some(row), 4));
    }
    Ok(ctx.finish(s, ctx.tr("Kappa de Fleiss", "Fleiss' kappa").to_string(), CH_AGREEMENT, data))
}
