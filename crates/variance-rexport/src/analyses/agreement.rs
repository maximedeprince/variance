//! Agreement between raters and between measurement methods: Cohen's and Fleiss' kappas,
//! intraclass correlation, Lin's concordance correlation and Passing-Bablok regression.

use super::{CH_AGREEMENT, CH_DIAGNOSTIC, Ctx, need_raw_values, row_values, trim_rows};
use crate::book::{cell, find, find_prefix, interval};
use crate::data::{Csv, Field, read_block, read_block_text, unique_names, wide, xy_wide};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::Script;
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
distance <- abs(outer(as.numeric(1:k), as.numeric(1:k), "-"))
d <- distance / (k - 1)
W <- switch(weights, linear = 1 - d, quadratic = 1 - d^2, diag(k))
n <- sum(m); p <- m / n; pr <- rowSums(p); pc <- colSums(p)
po <- sum(W * p); pe <- sum(W * outer(pr, pc))
loss <- switch(weights, linear = distance, quadratic = distance^2, 1 - diag(k))
scores <- loss[pr > 0, pc > 0, drop = FALSE]
diffs <- sweep(scores, 1, scores[, 1], "-")
fixed <- all(sweep(diffs, 2, diffs[1, ], "-") == 0)
expected_loss <- sum(loss * outer(rowSums(m), colSums(m)))
excess_loss <- expected_loss - n * sum(loss * m)
kappa <- if (fixed) 0 else if (is.finite(excess_loss) && expected_loss > 0) excess_loss / expected_loss else (po - pe) / (1 - pe)
wr <- as.vector(W %*% pc); wc <- as.vector(t(W) %*% pr); wrc <- outer(wr, wc, "+")
center <- kappa - pe * (1 - kappa)
s1 <- sum(p * (W - wrc * (1 - kappa) - center)^2)
s0 <- sum(outer(pr, pc) * (W - wrc + pe)^2)
se <- if (fixed) 0 else sqrt(s1 / (n * (1 - pe)^2))
se0 <- if (fixed) 0 else sqrt(s0 / (n * (1 - pe)^2))
zc <- qnorm(0.5 + conf / 2); z <- kappa / se0
results <- list(po = po, pe = pe, kappa = kappa, se = se,
  ci_lo = kappa - zc * se, ci_hi = kappa + zc * se,
  se0 = se0, z = z, p = 2 * pnorm(-abs(z)), n = n, k = k)
if (weights == "none") results$kmax <- if (fixed) 0 else (sum(pmin(pr, pc)) - pe) / (1 - pe)"#,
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

/// R function `icc()`: the intraclass correlation of a model, type and unit, its interval
/// and its F test, from the mean squares `msr`, `msw`, `msc` and `mse`.
const ICC_R: &str = r#"icc <- function(model, type, unit, r0) {
  avg <- unit == "average"; up <- 0.5 + conf / 2
  # Without residual variation, F and its bounds are infinite: the limit is 1.
  bound <- function(f) if (is.infinite(f)) 1 else if (avg) 1 - 1 / f else (f - 1) / (f + k - 1)
  exact <- function(ms, df2, value) {
    ratio <- msr / ms
    f <- if (avg) ratio * (1 - r0) else ratio * (1 - r0) / (1 + (k - 1) * r0)
    fl <- ratio / qf(up, n - 1, df2); fu <- ratio * qf(up, df2, n - 1)
    list(icc = value, ci_lo = bound(fl), ci_hi = bound(fu), f = f, df1 = n - 1, df2 = df2,
      p = pf(f, n - 1, df2, lower.tail = FALSE))
  }
  if (model == "oneway") {
    value <- if (avg) (msr - msw) / msr else (msr - msw) / (msr + (k - 1) * msw)
    return(exact(msw, n * (k - 1), value))
  }
  if (type == "consistency") {
    value <- if (avg) (msr - mse) / msr else (msr - mse) / (msr + (k - 1) * mse)
    return(exact(mse, (n - 1) * (k - 1), value))
  }
  # Absolute agreement: Satterthwaite degrees of freedom of a * MSC + b * MSE.
  dof <- function(a, b) {
    ta <- a * msc; tb <- b * mse
    if (ta == 0) (n - 1) * (k - 1) else if (tb == 0) k - 1 else
      (ta + tb)^2 / (ta^2 / (k - 1) + tb^2 / ((n - 1) * (k - 1)))
  }
  single <- (msr - mse) / (msr + (k - 1) * mse + k * (msc - mse) / n)
  r1 <- if (avg) r0 / (k - r0 * (k - 1)) else r0
  a <- k * r1 / (n * (1 - r1)); b <- 1 + k * r1 * (n - 1) / (n * (1 - r1))
  f <- msr / (a * msc + b * mse); df2 <- dof(a, b)
  if (msc == 0 && mse == 0) {
    lo <- 1; hi <- 1
  } else {
    a <- k * single / (n * (1 - single)); b <- 1 + k * single * (n - 1) / (n * (1 - single))
    v <- dof(a, b); fl <- qf(up, n - 1, v); fu <- qf(up, v, n - 1)
    cc <- k * msc + (k * n - k - n) * mse
    lo <- n * (msr - fl * mse) / (fl * cc + n * msr)
    hi <- n * (fu * msr - mse) / (cc + n * fu * msr)
  }
  value <- single
  if (avg) {
    sb <- function(r) k * r / (1 + (k - 1) * r)
    value <- (msr - mse) / (msr + (msc - mse) / n); lo <- sb(lo); hi <- sb(hi)
  }
  list(icc = value, ci_lo = lo, ci_hi = hi, f = f, df1 = n - 1, df2 = df2,
    p = pf(f, n - 1, df2, lower.tail = FALSE))
}"#;

/// The six forms of Shrout and Fleiss (1979): row label prefix in the tab "All forms", key
/// of the form and arguments of `icc()`.
const ICC_FORMS: [(&str, &str, &str); 6] = [
    ("ICC(1,1)", "1_1", r#""oneway", "agreement", "single""#),
    ("ICC(2,1)", "2_1", r#""twoway_random", "agreement", "single""#),
    ("ICC(3,1)", "3_1", r#""twoway_mixed", "consistency", "single""#),
    ("ICC(1,k)", "1_k", r#""oneway", "agreement", "average""#),
    ("ICC(2,k)", "2_k", r#""twoway_random", "agreement", "average""#),
    ("ICC(3,k)", "3_k", r#""twoway_mixed", "consistency", "average""#),
];

/// Exports the intraclass correlation (the form chosen and the six forms of Shrout and
/// Fleiss) to CSV and R.
pub fn export_icc(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let raters = &ctx.input.datasets;
    if raters.len() < 2 {
        return Err(RExportError::Data(
            "The intraclass correlation needs at least two data sets (one per rater).".into(),
        ));
    }
    let titles: Vec<String> = raters.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let mut cols: Vec<Vec<Option<f64>>> = raters.iter().map(|&d| row_values(t, d)).collect();
    trim_rows(&mut cols);
    let data = wide(&unique_names(&titles), &cols, ctx.opts.decimal_comma);
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Une colonne par évaluateur, une ligne par sujet (la valeur de la ligne, ou la \
             moyenne de ses réplicats).",
            "One column per rater, one row per subject (the value of the row, or the mean of \
             its replicates).",
        ),
    );
    s.section("Corrélation intraclasse", "Intraclass correlation");
    s.note(
        "Analyse de variance des sujets notés par tous les évaluateurs (une valeur manquante \
         écarte le sujet), puis l'ICC de McGraw et Wong (1996) : coefficient, intervalle de \
         confiance et test F de ICC = r0 (unilatéral). L'intervalle de la moyenne des \
         évaluateurs en accord absolu est la transformée de Spearman-Brown de celui d'un seul \
         évaluateur. Une somme des carrés au niveau du bruit d'arrondi, (64ε)² · Σ x², vaut 0.",
        "Analysis of variance of the subjects rated by every rater (a missing value leaves the \
         subject out), then the ICC of McGraw and Wong (1996): coefficient, confidence \
         interval and F test of ICC = r0 (one-tailed). The interval of the mean of the raters \
         in absolute agreement is the Spearman-Brown transform of the interval of a single \
         rater. A sum of squares at the level of the rounding noise, (64ε)² · Σ x², is 0.",
    );
    s.code(&format!(
        r"x <- as.matrix(data); k <- ncol(x)
model <- {model}; type <- {kind}; unit <- {unit}; r0 <- {r0}; conf <- {conf}
given <- rowSums(!is.na(x))
left_out <- sum(given > 0 & given < k)
x <- x[given == k, , drop = FALSE]; n <- nrow(x)
noise <- (64 * .Machine$double.eps)^2 * sum(x^2)
x <- x - x[1, 1]
gm <- mean(x); rm <- rowMeans(x); cm <- colMeans(x)
clean <- function(ss) if (ss <= noise) 0 else ss
msr <- k * sum((rm - gm)^2) / (n - 1)
msw <- clean(sum((x - rm)^2)) / (n * (k - 1))
msc <- clean(n * sum((cm - gm)^2)) / (k - 1)
mse <- clean(sum((sweep(x - rm, 2, cm) + gm)^2)) / ((n - 1) * (k - 1))",
        model = rstr(&ctx.s("model", "twoway_random")),
        kind = rstr(&ctx.s("type", "agreement")),
        unit = rstr(&ctx.s("unit", "single")),
        r0 = rnum(ctx.params.f64("r0", 0.0).clamp(0.0, 0.99)),
        conf = rnum(ctx.conf()),
    ));
    s.code(ICC_R);
    let forms: Vec<String> =
        ICC_FORMS.iter().map(|(_, key, args)| format!("  \"{key}\" = icc({args}, 0)")).collect();
    s.code(&format!(
        r#"forms <- list(
{}
)
form <- function(q) sapply(forms, `[[`, q)
results <- c(icc(model, type, unit, r0), list(
  msr = msr, msw = msw, msc = msc, mse = mse, n = n, left_out = left_out, raters = k,
  form = form("icc"), form_lo = form("ci_lo"), form_hi = form("ci_hi"),
  form_f = form("f"), form_df1 = form("df1"), form_df2 = form("df2"), form_p = form("p")))"#,
        forms.join(",\n")
    ));
    icc_checks(&mut s, ctx);
    Ok(ctx.finish(
        s,
        ctx.tr("Corrélation intraclasse (ICC)", "Intraclass correlation (ICC)").to_string(),
        CH_AGREEMENT,
        data,
    ))
}

/// Appends the comparison rows for the chosen ICC, mean squares, counts and all six forms.
fn icc_checks(s: &mut Script, ctx: &Ctx<'_>) {
    let tab = ctx.book.rows("ICC");
    s.check("ICC", "results$icc", cell(find(tab, "ICC"), 0));
    let label = format!("{} of ICC", variance_analysis::build::ci_label(ctx.conf()));
    let (lo, hi) = interval(find(tab, &label), 0);
    s.check("CI of ICC, lower limit", "results$ci_lo", lo);
    s.check("CI of ICC, upper limit", "results$ci_hi", hi);
    s.check("F", "results$f", cell(find(tab, "F"), 0));
    s.check("DFn", "results$df1", cell(find(tab, "DFn"), 0));
    s.check("DFd", "results$df2", cell(find(tab, "DFd"), 0));
    s.check("P value", "results$p", cell(find(tab, "P value (one-tailed, ICC > r0)"), 0));
    for (label, key) in [
        ("Mean square between subjects", "msr"),
        ("Mean square within subjects", "msw"),
        ("Mean square between raters", "msc"),
        ("Residual mean square", "mse"),
        ("Number of subjects", "n"),
        ("Subjects left out (a value is missing)", "left_out"),
        ("Number of raters", "raters"),
    ] {
        s.check(label, format!("results${key}"), cell(find(tab, label), 0));
    }
    let all = ctx.book.rows("All forms");
    for (prefix, key, _) in ICC_FORMS {
        let row = find_prefix(all, prefix);
        let q = |name: &str| format!("results${name}[[\"{key}\"]]");
        s.check(prefix, q("form"), cell(row, 0));
        let (lo, hi) = interval(row, 1);
        s.check(format!("{prefix}: CI, lower limit"), q("form_lo"), lo);
        s.check(format!("{prefix}: CI, upper limit"), q("form_hi"), hi);
        s.check(format!("{prefix}: F"), q("form_f"), cell(row, 2));
        s.check(format!("{prefix}: DFn"), q("form_df1"), cell(row, 3));
        s.check(format!("{prefix}: DFd"), q("form_df2"), cell(row, 4));
        s.check(format!("{prefix}: P value"), q("form_p"), cell(row, 5));
    }
}

/// Exports Lin's concordance correlation coefficient to CSV and base R.
pub fn export_ccc(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    if ctx.input.datasets.len() < 2 {
        return Err(RExportError::Data(
            "Lin's concordance correlation needs at least two data sets (methods A and B).".into(),
        ));
    }
    let (ia, ib) = variance_analysis::input::pick_pair(ctx.input, "a", "b", &ctx.input.datasets);
    let names = unique_names(&[t.datasets[ia].title.clone(), t.datasets[ib].title.clone()]);
    let mut cols = vec![row_values(t, ia), row_values(t, ib)];
    trim_rows(&mut cols);
    let data = wide(&names, &cols, ctx.opts.decimal_comma);
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Une ligne par sujet mesuré par les deux méthodes (colonnes A et B).",
            "One row per subject measured by both methods (columns A and B).",
        ),
    );
    s.section("Corrélation de concordance de Lin", "Lin's concordance correlation");
    s.note(
        "Coefficient de concordance de Lin ρc = r · Cb (Lin, 1989 ; erratum Lin, 2000), \
         décomposé en précision (r de Pearson) et exactitude (Cb, décalages d'échelle et de \
         position), avec intervalle de confiance par transformation z de Fisher.",
        "Lin's concordance correlation ρc = r · Cb (Lin, 1989; erratum Lin, 2000), separated \
         into precision (Pearson r) and accuracy (Cb, scale and location shifts), with a \
         confidence interval via the Fisher z-transformation.",
    );
    s.code(&format!(
        r"a0 <- data[[1]]; b0 <- data[[2]]; conf <- {conf}
keep <- is.finite(a0) & is.finite(b0)
left_out <- sum(xor(is.finite(a0), is.finite(b0)))
a <- a0[keep]; b <- b0[keep]; n <- length(a)
sh <- a[1]; a <- a - sh; b <- b - sh
ma <- mean(a); mb <- mean(b)
sa2 <- mean((a - ma)^2); sb2 <- mean((b - mb)^2); sab <- mean((a - ma) * (b - mb))
sa <- sqrt(sa2); sb <- sqrt(sb2)
r <- max(-1, min(1, sab / (sa * sb)))
v <- sb / sa; u <- (mb - ma) / sqrt(sa * sb)
cb <- 2 / (v + 1 / v + u^2)
rho_c <- max(-1, min(1, 2 * sab / (sa2 + sb2 + (mb - ma)^2)))
p2 <- rho_c^2
se <- sqrt(max(0, ((1 - r^2) * cb^2 * (1 - p2) + 2 * cb * p2 * (1 - rho_c) * u^2 -
                   0.5 * cb^2 * p2 * u^4) / (n - 2)))
if (1 - p2 <= 0) {{
  ci_lo <- sign(rho_c); ci_hi <- sign(rho_c)
}} else {{
  z_est <- atanh(rho_c); se_z <- se / (1 - p2); zc <- qnorm(0.5 + conf / 2)
  ci_lo <- tanh(z_est - zc * se_z); ci_hi <- tanh(z_est + zc * se_z)
}}
results <- list(rho_c = rho_c, ci_lo = ci_lo, ci_hi = ci_hi, se = se, r = r, cb = cb,
                scale_shift = v, location_shift = u, n = n, left_out = left_out)",
        conf = rnum(ctx.conf()),
    ));
    let tab = ctx.book.rows("Concordance");
    s.check(
        "Concordance correlation (ρc)",
        "results$rho_c",
        cell(find(tab, "Concordance correlation (ρc)"), 0),
    );
    let label = format!("{} of ρc", variance_analysis::build::ci_label(ctx.conf()));
    let (lo, hi) = interval(find(tab, &label), 0);
    s.check("CI of ρc, lower limit", "results$ci_lo", lo);
    s.check("CI of ρc, upper limit", "results$ci_hi", hi);
    for (label, key) in [
        ("Standard error (asymptotic)", "se"),
        ("Pearson r (precision)", "r"),
        ("Bias correction factor Cb (accuracy)", "cb"),
        ("Scale shift (SD B / SD A)", "scale_shift"),
        ("Location shift", "location_shift"),
        ("Number of pairs", "n"),
        ("Pairs left out (a value is missing)", "left_out"),
    ] {
        s.check(label, format!("results${key}"), cell(find(tab, label), 0));
    }
    Ok(ctx.finish(
        s,
        ctx.tr("Concordance de Lin", "Lin's concordance correlation").to_string(),
        CH_DIAGNOSTIC,
        data,
    ))
}

/// Appends Passing-Bablok comparison checks for one dataset column `j`.
fn check_paba_set(ctx: &Ctx<'_>, s: &mut Script, j: usize, nm: &str) {
    let best = ctx.book.section("Main results", "Fitted parameters");
    let ci_rows = ctx.book.section("Main results", &ctx.ci_label());
    let lin_rows = ctx.book.section("Main results", "Linearity (cusum test)");
    let data_rows = ctx.book.section("Main results", "Data");
    let key = |q: &str| format!("results[[{}]]", rstr(&format!("{q}.{nm}")));
    s.check(format!("{nm}: Slope"), key("slope"), cell(find(best, "Slope"), j));
    // An intercept can be exactly zero.
    let scale = key("scale");
    s.check_or_zero(
        format!("{nm}: Y-intercept"),
        key("intercept"),
        cell(find(best, "Y-intercept"), j),
        Some(&scale),
    );
    s.check_or_zero(
        format!("{nm}: X-intercept"),
        key("x_intercept"),
        cell(find(best, "X-intercept"), j),
        Some(&format!("{scale} / abs({})", key("slope"))),
    );
    let (slo, shi) = interval(find(ci_rows, "Slope"), j);
    s.check(format!("{nm}: CI slope lower"), key("ci_slope_lo"), slo);
    s.check(format!("{nm}: CI slope upper"), key("ci_slope_hi"), shi);
    let (ilo, ihi) = interval(find(ci_rows, "Y-intercept"), j);
    for (side, name, limit) in [("lower", "lo", ilo), ("upper", "hi", ihi)] {
        s.check_or_zero(
            format!("{nm}: CI Y-intercept {side}"),
            key(&format!("ci_intercept_{name}")),
            limit,
            Some(&scale),
        );
    }
    s.check(
        format!("{nm}: Cusum statistic H"),
        key("cusum_h"),
        cell(find(lin_rows, "Cusum statistic H"), j),
    );
    s.check(format!("{nm}: Cusum P value"), key("cusum_p"), cell(find(lin_rows, "P value"), j));
    s.check(
        format!("{nm}: Number of XY pairs"),
        key("n"),
        cell(find(data_rows, "Number of XY pairs"), j),
    );
    s.check(
        format!("{nm}: Valid pairwise slopes"),
        key("n_slopes"),
        cell(find(data_rows, "Valid pairwise slopes"), j),
    );
}

/// Base R implementation of Passing-Bablok (1983) regression and the cusum linearity test.
const PABA_R: &str = r"paba_fit <- function(x, y, conf) {
  n <- length(x)
  i <- rep(seq_len(n - 1L), (n - 1L):1L)
  j <- sequence((n - 1L):1L, from = 2L:n)
  gap <- function(u, v) ifelse(abs(u - v) < 1e-12 * (abs(u) + abs(v)) / 2, 0, u - v)
  dx <- gap(x[j], x[i]); dy <- gap(y[j], y[i])
  pos_cor <- sum(dx * dy > 0) >= sum(dx * dy < 0)
  yw <- if (pos_cor) y else -y
  if (!pos_cor) dy <- -dy
  size <- pmax(abs(x[i]), abs(x[j]), abs(y[i]), abs(y[j]))
  minus_one <- dx != 0 & dy != 0 & abs(dx + dy) <= 1e-12 * size
  keep <- !(dx == 0 & dy == 0) & !minus_one
  dx <- dx[keep]; dy <- dy[keep]
  sl <- sort(ifelse(dx == 0, Inf, dy / dx))
  N <- length(sl)
  if (N == 0L) return(NULL)
  K <- sum(sl < -1)
  at_pos <- function(p) 0.5 * (sl[floor(p)] + sl[ceiling(p)])
  b_pos <- (N + 1) / 2 + K
  if (ceiling(b_pos) > N) return(NULL)
  b <- at_pos(b_pos)
  if (!is.finite(b)) return(NULL)
  a <- median(yw - b * x)
  c_int <- floor(qnorm(0.5 + conf / 2) * sqrt(n * (n - 1) * (2 * n + 5) / 18) + 0.5)
  lo_p <- (N - c_int + 1) / 2 + K; hi_p <- (N + c_int + 1) / 2 + K
  if (floor(lo_p) < 1 || ceiling(hi_p) > N) {
    b_lo <- -Inf; b_hi <- Inf; a_lo <- -Inf; a_hi <- Inf
  } else {
    b_lo <- at_pos(lo_p); b_hi <- at_pos(hi_p)
    a_lo <- if (is.finite(b_hi)) median(yw - b_hi * x) else -Inf
    a_hi <- if (is.finite(b_lo)) median(yw - b_lo * x) else Inf
  }
  if (!pos_cor) {
    b <- -b; tmp <- b_lo; b_lo <- -b_hi; b_hi <- -tmp
    a <- -a; tmp <- a_lo; a_lo <- -a_hi; a_hi <- -tmp
  }
  res <- (y - b * x) - a
  scale <- max(abs(y) + abs(b * x), abs(a))
  tol <- 1e-12 * scale
  n_pos <- sum(res > tol); n_neg <- sum(res < -tol)
  if (n_pos == 0L || n_neg == 0L) {
    H <- 0; p_cusum <- 1
  } else {
    D <- (x - x[1]) + b * (y - y[1])
    o <- order(D)
    D[o] <- cumsum(c(TRUE, diff(D[o]) > 1e-12 * max(abs(x) + abs(b * y))))
    ks <- suppressWarnings(ks.test(D[res > tol], D[res < -tol], exact = FALSE))
    H <- sqrt(n_pos * n_neg / (n_pos + n_neg)) * unname(ks$statistic)
    p_cusum <- if (H <= 0) 1 else if (H < 1) {
      kk <- 1:20
      1 - sqrt(2 * pi) / H * sum(exp(-(2 * kk - 1)^2 * pi^2 / (8 * H^2)))
    } else {
      kk <- 1:50
      2 * sum((-1)^(kk - 1) * exp(-2 * kk^2 * H^2))
    }
    p_cusum <- min(1, max(0, p_cusum))
  }
  list(slope = b, intercept = a, x_intercept = if (b == 0) NA_real_ else -a / b,
       ci_slope_lo = b_lo, ci_slope_hi = b_hi,
       ci_intercept_lo = a_lo, ci_intercept_hi = a_hi,
       cusum_h = H, cusum_p = p_cusum, n = n, n_slopes = N, scale = scale)
}";

/// Exports a Passing-Bablok regression results sheet to CSV and base R.
pub fn export_passing_bablok(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let (data, sets) = xy_wide(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma);
    if sets.is_empty() {
        return Err(RExportError::Data(
            "Passing-Bablok regression needs at least one XY data set.".into(),
        ));
    }
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Première colonne : X ; colonnes suivantes : valeurs Y de chaque série.",
            "First column: X; following columns: Y values of each data set.",
        ),
    );
    s.section("Régression de Passing-Bablok", "Passing-Bablok regression");
    s.note(
        "Régression non paramétrique de Passing-Bablok (1983) : médiane décalée des pentes entre \
         paires (pentes égales à −1 exclues), ordonnée à l'origine médiane, intervalles analytiques \
         sans hypothèse de distribution et test cusum de linéarité (Kolmogorov-Smirnov \
         asymptotique). Un nombre décimal n'est pas exact en binaire : les écarts inférieurs à \
         1e-12 des valeurs sont donc tenus pour nuls.",
        "Nonparametric Passing-Bablok (1983) regression: shifted median of pairwise slopes (slopes \
         equal to −1 excluded), median intercept, distribution-free analytical confidence \
         intervals and cusum linearity test (asymptotic Kolmogorov-Smirnov). A decimal is not \
         exact in binary, so gaps below 1e-12 of the values are taken as zero.",
    );
    s.code(&format!("conf <- {}\n{PABA_R}\nresults <- list()", rnum(ctx.conf())));
    let tab_cols = ctx.book.columns("Main results");
    for (j, set) in sets.iter().enumerate() {
        let nm = tab_cols.get(j).map_or(set.title.as_str(), String::as_str);
        s.code(&format!(
            r"ycols <- {ycols}
xx <- numeric(0); yy <- numeric(0)
for (cn in ycols) {{
  ok <- !is.na(data$X) & !is.na(data[[cn]])
  xx <- c(xx, data$X[ok]); yy <- c(yy, data[[cn]][ok])
}}
if (length(xx) >= 3L && length(unique(xx)) >= 2L && length(unique(yy)) >= 2L) {{
  fit <- paba_fit(xx, yy, conf)
  if (!is.null(fit)) {{
    for (k in names(fit)) results[[paste0(k, '.', {nm})]] <- fit[[k]]
  }}
}}",
            ycols = rstr_vec(&set.columns),
            nm = rstr(nm),
        ));
        check_paba_set(ctx, &mut s, j, nm);
    }
    Ok(ctx.finish(
        s,
        ctx.tr("Régression de Passing-Bablok", "Passing-Bablok regression").to_string(),
        CH_DIAGNOSTIC,
        data,
    ))
}
