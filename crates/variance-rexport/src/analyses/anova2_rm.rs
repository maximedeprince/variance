//! Two-way ANOVA with repeated measures on one or both factors: balanced GLM (`aov` with
//! `Error()` strata and Geisser-Greenhouse epsilon) or unbalanced REML mixed-effects model
//! (`lme4::lmer`).

use super::{CH_GROUPS, Ctx};
use crate::book::{cell, find};
use crate::data::{Csv, Field, read_block, unique_names};
use crate::rcode::{rstr, rstr_vec};
use crate::script::Script;
use crate::{Export, RExportError};
use variance_analysis::input::Grouped;

/// Builds the CSV for repeated-measures two-way ANOVA (one row per observation with its
/// subject/replicate identifier).
fn build_rm_csv(ctx: &Ctx<'_>, rows: &[String], cols: &[String], both: bool) -> (String, Vec<f64>) {
    let t = ctx.table();
    let active_rows: Vec<usize> = (0..t.n_rows)
        .filter(|&r| {
            ctx.input.datasets.iter().any(|&d| {
                t.datasets[d]
                    .subcolumns
                    .iter()
                    .any(|sc| sc.get(r).and_then(variance_core::Cell::num).is_some())
            })
        })
        .collect();
    let max_sub =
        ctx.input.datasets.iter().map(|&d| t.datasets[d].subcolumns.len()).max().unwrap_or(1);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Row".into(), "Column".into(), "Subject".into(), "Value".into()]);
    let mut vals = Vec::new();
    for (ci, &d) in ctx.input.datasets.iter().enumerate() {
        for (bi, &r) in active_rows.iter().enumerate() {
            for (k, sc) in t.datasets[d].subcolumns.iter().enumerate() {
                let Some(v) = sc.get(r).and_then(variance_core::Cell::num) else { continue };
                let subj =
                    if both { format!("S{}", k + 1) } else { format!("S{}", ci * max_sub + k + 1) };
                csv.line(&[
                    Field::Text(&rows[bi]),
                    Field::Text(&cols[ci]),
                    Field::Text(&subj),
                    Field::Num(Some(v)),
                ]);
                vals.push(v);
            }
        }
    }
    (csv.finish(), vals)
}

/// R code template for two-way RM ANOVA when both factors are repeated.
const R_BALANCED_BOTH: &str = r#"fit <- aov(y ~ Column * Row + Error(Subject / (Column * Row)), data = bal)
sm <- summary(fit)
print(sm)
get_ss <- function(stratum, term) {
  tb <- sm[[stratum]][[1]]; rownames(tb) <- trimws(rownames(tb)); clean(tb[term, "Sum Sq"])
}
na_ <- nlevels(bal$Column); nb_ <- nlevels(bal$Row); ns_ <- nlevels(bal$Subject)
ss_tot <- sum((bal$y - mean(bal$y))^2)
ss_s <- get_ss("Error: Subject", "Residuals")
ss_c <- get_ss("Error: Subject:Column", "Column"); ss_cs <- get_ss("Error: Subject:Column", "Residuals")
ss_r <- get_ss("Error: Subject:Row", "Row"); ss_rs <- get_ss("Error: Subject:Row", "Residuals")
ss_i <- get_ss("Error: Subject:Column:Row", "Column:Row")
ss_res <- get_ss("Error: Subject:Column:Row", "Residuals")
df_cs <- (na_ - 1) * (ns_ - 1); df_rs <- (nb_ - 1) * (ns_ - 1)
df_res <- (na_ - 1) * (nb_ - 1) * (ns_ - 1); ms_res <- ss_res / df_res
put_term <- function(tag, ss, df, err_ms, err_df) {
  results[[paste0("ss.", tag)]] <<- ss; results[[paste0("df.", tag)]] <<- df
  results[[paste0("ms.", tag)]] <<- ss / df; fv <- (ss / df) / err_ms
  results[[paste0("f.", tag)]] <<- fv; results[[paste0("dfd.", tag)]] <<- err_df
  results[[paste0("p.", tag)]] <<- pf(fv, df, err_df, lower.tail = FALSE)
  results[[paste0("pct.", tag)]] <<- 100 * ss / ss_tot
}
put_term("col", ss_c, na_ - 1, ss_cs / df_cs, df_cs)
put_term("row", ss_r, nb_ - 1, ss_rs / df_rs, df_rs)
put_term("int", ss_i, (na_ - 1) * (nb_ - 1), ms_res, df_res)
results$ss.subj <- ss_s; results$df.subj <- ns_ - 1; results$ms.subj <- ss_s / (ns_ - 1)
results$f.subj <- results$ms.subj / ms_res; results$dfd.subj <- df_res
results$p.subj <- pf(results$f.subj, ns_ - 1, df_res, lower.tail = FALSE)
results$ss.col_subj <- ss_cs; results$df.col_subj <- df_cs; results$ms.col_subj <- ss_cs / df_cs
results$ss.row_subj <- ss_rs; results$df.row_subj <- df_rs; results$ms.row_subj <- ss_rs / df_rs
M <- t(sapply(levels(bal$Subject), function(sb) tapply(bal$y[bal$Subject == sb], bal$Row[bal$Subject == sb], mean)))"#;

/// R code template for two-way RM ANOVA when only the row factor is repeated.
const R_BALANCED_ROWS: &str = r#"fit <- aov(y ~ Column * Row + Error(Subject / Row), data = bal)
sm <- summary(fit)
print(sm)
get_ss <- function(stratum, term) {
  tb <- sm[[stratum]][[1]]; rownames(tb) <- trimws(rownames(tb)); clean(tb[term, "Sum Sq"])
}
na_ <- nlevels(bal$Column); nb_ <- nlevels(bal$Row); ns_ <- nlevels(bal$Subject) / na_
ss_tot <- sum((bal$y - mean(bal$y))^2)
ss_c <- get_ss("Error: Subject", "Column"); ss_s <- get_ss("Error: Subject", "Residuals")
ss_r <- get_ss("Error: Subject:Row", "Row"); ss_i <- get_ss("Error: Subject:Row", "Column:Row")
ss_res <- get_ss("Error: Subject:Row", "Residuals")
df_s <- na_ * (ns_ - 1); df_res <- na_ * (ns_ - 1) * (nb_ - 1)
ms_s <- ss_s / df_s; ms_res <- ss_res / df_res
put_term <- function(tag, ss, df, err_ms, err_df) {
  results[[paste0("ss.", tag)]] <<- ss; results[[paste0("df.", tag)]] <<- df
  results[[paste0("ms.", tag)]] <<- ss / df; fv <- (ss / df) / err_ms
  results[[paste0("f.", tag)]] <<- fv; results[[paste0("dfd.", tag)]] <<- err_df
  results[[paste0("p.", tag)]] <<- pf(fv, df, err_df, lower.tail = FALSE)
  results[[paste0("pct.", tag)]] <<- 100 * ss / ss_tot
}
put_term("col", ss_c, na_ - 1, ms_s, df_s)
put_term("row", ss_r, nb_ - 1, ms_res, df_res)
put_term("int", ss_i, (na_ - 1) * (nb_ - 1), ms_res, df_res)
results$ss.subj <- ss_s; results$df.subj <- df_s; results$ms.subj <- ss_s / df_s
results$f.subj <- ms_s / ms_res; results$dfd.subj <- df_res
results$p.subj <- pf(results$f.subj, df_s, df_res, lower.tail = FALSE)
M <- do.call(rbind, lapply(split(bal, bal$Subject), function(g) {
  g <- g[order(g$Row), ]
  g$y - tapply(bal$y[bal$Column == g$Column[1]], bal$Row[bal$Column == g$Column[1]], mean)[g$Row] +
    tapply(bal$y, bal$Row, mean)[g$Row]
}))"#;

/// Emits balanced two-way RM ANOVA (`aov` with `Error()` strata) and Geisser-Greenhouse epsilon.
fn emit_balanced_rm(
    ctx: &Ctx<'_>,
    s: &mut Script,
    both: bool,
    min_count: usize,
    row_name: &str,
    col_name: &str,
) {
    s.section("ANOVA à deux facteurs à mesures répétées", "Two-way repeated-measures ANOVA");
    s.note(
        if both {
            "Plan équilibré avec mesures répétées sur les deux facteurs : les s premières \
             valeurs de chaque case (s = effectif minimal) sont analysées par aov() selon les \
             strates Sujet, Colonne:Sujet, Ligne:Sujet et Résiduelle."
        } else {
            "Plan équilibré avec mesures répétées sur le facteur des lignes (sujets nichés dans \
             les colonnes) : les s premières valeurs de chaque case sont analysées par aov()."
        },
        if both {
            "Balanced design with repeated measures on both factors: the first s values of each \
             cell (s = smallest count) are analysed with aov() across Subject, Column:Subject, \
             Row:Subject and Residual strata."
        } else {
            "Balanced design with repeated measures on the row factor (subjects nested within \
             columns): the first s values of each cell are analysed with aov()."
        },
    );
    let both_flag = if both { "TRUE" } else { "FALSE" };
    s.code(&format!(
        r"s_min <- {min_count}L
bal_list <- list()
for (cl in col_levels) for (rw in row_levels) {{
  ys <- data$y[data$Column == cl & data$Row == rw][seq_len(s_min)]
  sb <- if ({both_flag}) paste0('B', seq_len(s_min)) else paste0(cl, '_B', seq_len(s_min))
  bal_list[[length(bal_list) + 1]] <- data.frame(Row = rw, Column = cl, Subject = sb, y = ys)
}}
bal <- do.call(rbind, bal_list)
bal$Row <- factor(bal$Row, levels = row_levels)
bal$Column <- factor(bal$Column, levels = col_levels)
bal$Subject <- factor(bal$Subject)"
    ));
    s.code(if both { R_BALANCED_BOTH } else { R_BALANCED_ROWS });
    s.code(
        r"results$ss.resid <- ss_res; results$df.resid <- df_res; results$ms.resid <- ms_res
S_cov <- cov(as.matrix(M)); k_rm <- ncol(S_cov)
C_mat <- S_cov - outer(rowMeans(S_cov), rep(1, k_rm)) - outer(rep(1, k_rm), colMeans(S_cov)) + mean(S_cov)
results$gg_eps <- if (k_rm <= 2 || sum(C_mat^2) <= (64 * .Machine$double.eps)^2 * sum(S_cov^2)) 1 else
  min(1, max(1 / (k_rm - 1), sum(diag(C_mat))^2 / ((k_rm - 1) * sum(C_mat^2))))
mse <- ms_res; df_err <- df_res",
    );
    check_balanced_rm(ctx, s, both, row_name, col_name);
}

/// Checks every row of the balanced RM ANOVA table against Variance's results.
fn check_balanced_rm(ctx: &Ctx<'_>, s: &mut Script, both: bool, row_name: &str, col_name: &str) {
    let at = ctx.book.rows("ANOVA table");
    let cols = ctx.book.columns("ANOVA table");
    let col = |name: &str| cols.iter().position(|c| c == name).unwrap_or(usize::MAX);
    let (f_col, dfd_col) = (col("F"), col("DFd"));
    let (p_col, pct_col) = (col("P value"), col("Share of the total variation (%)"));
    for (tag, label) in [("int", "Interaction"), ("row", row_name), ("col", col_name)] {
        let Some(r) = find(at, label) else { continue };
        let r = Some(r);
        s.check(format!("{label}: SS"), format!("results$ss.{tag}"), cell(r, 0));
        s.check(format!("{label}: DF"), format!("results$df.{tag}"), cell(r, 1));
        s.check(format!("{label}: MS"), format!("results$ms.{tag}"), cell(r, 2));
        s.check(format!("{label}: F"), format!("results$f.{tag}"), cell(r, f_col));
        s.check(format!("{label}: DFd"), format!("results$dfd.{tag}"), cell(r, dfd_col));
        s.check(format!("{label}: P value"), format!("results$p.{tag}"), cell(r, p_col));
        s.check(format!("{label}: share (%)"), format!("results$pct.{tag}"), cell(r, pct_col));
    }
    if let Some(r) = find(at, "Subject") {
        let r = Some(r);
        s.check("Subject: SS", "results$ss.subj", cell(r, 0));
        s.check("Subject: DF", "results$df.subj", cell(r, 1));
        s.check("Subject: MS", "results$ms.subj", cell(r, 2));
        s.check("Subject: F", "results$f.subj", cell(r, f_col));
        s.check("Subject: DFd", "results$dfd.subj", cell(r, dfd_col));
        s.check("Subject: P value", "results$p.subj", cell(r, p_col));
    }
    if both {
        for (tag, label) in [
            ("col_subj", format!("{col_name} × Subject")),
            ("row_subj", format!("{row_name} × Subject")),
        ] {
            if let Some(r) = find(at, &label) {
                s.check(format!("{label}: SS"), format!("results$ss.{tag}"), cell(Some(r), 0));
                s.check(format!("{label}: DF"), format!("results$df.{tag}"), cell(Some(r), 1));
                s.check(format!("{label}: MS"), format!("results$ms.{tag}"), cell(Some(r), 2));
            }
        }
    }
    let res = find(at, "Residual");
    s.check("Residual: SS", "results$ss.resid", cell(res, 0));
    s.check("Residual: DF", "results$df.resid", cell(res, 1));
    s.check("Residual: MS", "results$ms.resid", cell(res, 2));
    s.check(
        "Geisser-Greenhouse's epsilon",
        "results$gg_eps",
        cell(find(at, "Geisser-Greenhouse's epsilon (RM factor)"), 0),
    );
}

/// Emits REML mixed-effects two-way RM ANOVA (`lme4::lmer` or `nlme::gls`) and checks fixed effects.
fn emit_mixed_rm(
    ctx: &Ctx<'_>,
    s: &mut Script,
    both: bool,
    interaction: bool,
    row_name: &str,
    col_name: &str,
) {
    let cov = if both { "cs" } else { ctx.params.str("covariance", "cs") };
    let use_nlme = matches!(cov, "ar1" | "diag" | "unstructured");
    s.package(if use_nlme { "nlme" } else { "lme4" });
    s.section("Modèle mixte à deux facteurs (REML)", "Two-way mixed-effects model (REML)");
    s.note(
        "Modèle mixte ajusté par REML avec des contrastes de somme nulle (contr.sum) et la \
         structure de covariance intra-sujet choisie. Chaque effet fixe est testé par un F de Wald.",
        "Mixed-effects model fitted by REML with sum-to-zero contrasts (contr.sum) and the chosen \
         within-subject covariance structure. Each fixed effect is tested by a Wald F test.",
    );
    let fml_fixed = if interaction { "~ Column * Row" } else { "~ Column + Row" };
    let fml_ols = if interaction { "y ~ Column * Row" } else { "y ~ Column + Row" };
    let fit_code = mixed_rm_fit_block(ctx, cov, fml_ols);
    let both_flag = if both { "TRUE" } else { "FALSE" };
    let int_flag = if interaction { "TRUE" } else { "FALSE" };
    s.code(&format!(
        r#"old_contr <- options(contrasts = c("contr.sum", "contr.poly"))
{fit_code}
print(summary(fit))
results$reml_loglik <- as.numeric(logLik(fit))
X <- model.matrix({fml_fixed}, data)
options(old_contr)
asg <- attr(X, "assign")
na_ <- nlevels(data$Column); nb_ <- nlevels(data$Row); nsub <- nlevels(data$Subject)
n_ab <- if ({int_flag}) (na_ - 1) * (nb_ - 1) else 0
within_df <- if ({both_flag}) nrow(data) - (nsub + ncol(X) - 1) else nrow(data) - (nsub + (nb_ - 1) + n_ab)
a_df2 <- if ({both_flag}) within_df else nsub - na_
wald <- function(term, df2, tag) {{
  idx <- which(asg == term); bb <- b[idx]; VV <- V[idx, idx, drop = FALSE]
  fv <- as.numeric(t(bb) %*% solve(VV, bb)) / length(idx)
  results[[paste0("f.", tag)]] <<- fv; results[[paste0("df.", tag)]] <<- length(idx)
  results[[paste0("dfd.", tag)]] <<- df2
  results[[paste0("p.", tag)]] <<- pf(fv, length(idx), df2, lower.tail = FALSE)
}}
if ({int_flag}) wald(3, within_df, "int")
wald(2, within_df, "row")
wald(1, a_df2, "col")
df_err <- within_df"#
    ));
    check_mixed_rm(ctx, s, cov, interaction, row_name, col_name);
}

/// Builds the R fitting block for the chosen two-way RM covariance structure.
fn mixed_rm_fit_block(ctx: &Ctx<'_>, cov: &str, fml_ols: &str) -> String {
    let pkg = if matches!(cov, "ar1" | "diag" | "unstructured") { "nlme" } else { "lme4" };
    let msg = rstr(if pkg == "nlme" {
        ctx.tr(
            "ce script a besoin du paquet nlme : install.packages(\"nlme\")",
            "this script needs the nlme package: install.packages(\"nlme\")",
        )
    } else {
        ctx.tr(
            "ce script a besoin du paquet lme4 : install.packages(\"lme4\")",
            "this script needs the lme4 package: install.packages(\"lme4\")",
        )
    });
    let guard = format!(r#"if (!requireNamespace("{pkg}", quietly = TRUE)) stop({msg})"#);
    let body = match cov {
        "cs" => format!(
            r#"ctl <- lme4::lmerControl(optimizer = "bobyqa",
                         optCtrl = list(rhoend = 1e-12, maxfun = 1e5),
                         check.nobs.vs.nlev = "ignore",
                         check.nobs.vs.nRE = "ignore",
                         calc.derivs = FALSE)
fit <- suppressMessages(lme4::lmer({fml_ols} + (1 | Subject), data = data, REML = TRUE, control = ctl))
dev <- lme4::lmer({fml_ols} + (1 | Subject), data = data, REML = TRUE, devFunOnly = TRUE,
                  control = lme4::lmerControl(check.nobs.vs.nlev = "ignore",
                                              check.nobs.vs.nRE = "ignore"))
th <- unname(lme4::getME(fit, "theta"))
if (th > 0 && dev(0) <= dev(th) + 1e-12 * abs(dev(th))) {{
  ols <- lm({fml_ols}, data = data)
  b <- coef(ols); V <- as.matrix(vcov(ols)); mse <- summary(ols)$sigma^2
}} else {{
  b <- lme4::fixef(fit); V <- as.matrix(vcov(fit)); mse <- sigma(fit)^2
}}"#
        ),
        "random_slope" | "random_slope_diag" => {
            let re = if cov == "random_slope" {
                "(1 + time | Subject)"
            } else {
                "(1 | Subject) + (0 + time | Subject)"
            };
            format!(
                r#"data$time <- as.integer(data$Row) - 1
ctl <- lme4::lmerControl(optimizer = "bobyqa",
                         optCtrl = list(rhoend = 1e-12, maxfun = 1e5),
                         check.nobs.vs.nlev = "ignore",
                         check.nobs.vs.nRE = "ignore",
                         calc.derivs = FALSE)
fit <- suppressMessages(lme4::lmer({fml_ols} + {re}, data = data, REML = TRUE, control = ctl))
b <- lme4::fixef(fit); V <- as.matrix(vcov(fit)); mse <- sigma(fit)^2"#
            )
        }
        "ar1" => format!(
            r#"data$occ <- as.integer(data$Row)
fit <- nlme::gls({fml_ols}, data = data,
                 correlation = nlme::corAR1(form = ~ occ | Subject),
                 method = "REML",
                 control = nlme::glsControl(msTol = 1e-12, tolerance = 1e-12, msMaxIter = 500))
b <- coef(fit); V <- as.matrix(vcov(fit)); mse <- fit$sigma^2"#
        ),
        "diag" => format!(
            r#"data$occ <- as.integer(data$Row)
fit <- nlme::gls({fml_ols}, data = data,
                 weights = nlme::varIdent(form = ~ 1 | occ),
                 method = "REML",
                 control = nlme::glsControl(msTol = 1e-12, tolerance = 1e-12, msMaxIter = 500))
b <- coef(fit); V <- as.matrix(vcov(fit))
w <- coef(fit$modelStruct$varStruct, unconstrained = FALSE)
scales <- rep(1, nlevels(data$Row)); names(scales) <- as.character(seq_len(nlevels(data$Row)))
scales[names(w)] <- unname(w)
mse <- (fit$sigma * unname(scales[1]))^2"#
        ),
        _ => format!(
            r#"data$occ <- as.integer(data$Row)
fit <- nlme::gls({fml_ols}, data = data,
                 correlation = nlme::corSymm(form = ~ occ | Subject),
                 weights = nlme::varIdent(form = ~ 1 | occ),
                 method = "REML",
                 control = nlme::glsControl(msTol = 1e-12, tolerance = 1e-12, msMaxIter = 500))
b <- coef(fit); V <- as.matrix(vcov(fit))
w <- coef(fit$modelStruct$varStruct, unconstrained = FALSE)
scales <- rep(1, nlevels(data$Row)); names(scales) <- as.character(seq_len(nlevels(data$Row)))
scales[names(w)] <- unname(w)
mse <- (fit$sigma * unname(scales[1]))^2"#
        ),
    };
    format!("{guard}\n{body}")
}

/// Checks fixed-effect tests and REML log-likelihood of a two-way mixed-effects model.
fn check_mixed_rm(
    ctx: &Ctx<'_>,
    s: &mut Script,
    cov: &str,
    interaction: bool,
    row_name: &str,
    col_name: &str,
) {
    let at = ctx.book.rows("ANOVA table");
    let cols = ctx.book.columns("ANOVA table");
    let col = |name: &str| cols.iter().position(|c| c == name).unwrap_or(usize::MAX);
    let (f_col, dfd_col, p_col) = (col("F"), col("DFd"), col("P value"));
    let tol = 1e-4;
    for (tag, label) in [("int", "Interaction"), ("row", row_name), ("col", col_name)] {
        if !interaction && tag == "int" {
            continue;
        }
        let Some(r) = find(at, label) else { continue };
        let r = Some(r);
        s.check(format!("{label}: DF"), format!("results$df.{tag}"), cell(r, 1));
        s.check_tol(format!("{label}: F"), format!("results$f.{tag}"), cell(r, f_col), tol, 0.0);
        s.check(format!("{label}: DFd"), format!("results$dfd.{tag}"), cell(r, dfd_col));
        s.check_tol(
            format!("{label}: P value"),
            format!("results$p.{tag}"),
            cell(r, p_col),
            tol,
            0.0,
        );
    }
    if cov != "cs" {
        s.check_tol(
            "Restricted log-likelihood",
            "results$reml_loglik",
            cell(find(at, "Restricted log-likelihood"), 0),
            1e-6,
            0.0,
        );
    }
}

/// Exports a repeated-measures two-way ANOVA (GLM or REML mixed model) to CSV and R.
pub fn export(ctx: &Ctx<'_>, g: &Grouped) -> Result<Export, RExportError> {
    let both = ctx.s("rm", "rows") == "both";
    let interaction = ctx.params.bool("interaction", true);
    let counts: Vec<usize> = g.cells.iter().flatten().map(Vec::len).collect();
    let unbalanced = counts.iter().any(|&c| c != counts[0]);
    let method = ctx.s("rm_method", "auto");
    let cov = if both { "cs" } else { ctx.params.str("covariance", "cs") };
    let mixed = method == "mixed" || cov != "cs" || (method == "auto" && unbalanced);
    let min_count = counts.iter().copied().min().unwrap_or(0);
    if !mixed && min_count < 2 {
        return Err(RExportError::Data(
            "Repeated measures need at least two subjects (replicates) in every cell.".into(),
        ));
    }
    let rows = unique_names(&g.rows);
    let cols = unique_names(&g.cols);
    let (data, vals) = build_rm_csv(ctx, &rows, &cols, both);
    let row_name = ctx.s("row_name", "Row Factor");
    let col_name = ctx.s("col_name", "Column Factor");

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Une ligne par mesure : Row = facteur des lignes, Column = facteur des colonnes, \
             Subject = identifiant du sujet, Value = la valeur mesurée.",
            "One row per measurement: Row = row factor, Column = column factor, Subject = \
             subject identifier, Value = measured value.",
        ),
    );
    s.section("Les facteurs et les sujets", "Factors and subjects");
    s.code(&format!(
        "row_levels <- {}\ncol_levels <- {}\ndata$Row <- factor(data$Row, levels = \
         row_levels)\ndata$Column <- factor(data$Column, levels = col_levels)\ndata$Subject <- \
         factor(data$Subject)\nresults <- list()",
        rstr_vec(&rows),
        rstr_vec(&cols)
    ));
    super::noise_rule(&mut s, "data$Value");
    if super::offset_values(&vals) {
        super::center_note(&mut s);
        s.code("data$y <- data$Value - data$Value[1]\ndata$Value <- data$y");
    } else {
        s.code("data$y <- data$Value");
    }
    if mixed {
        emit_mixed_rm(ctx, &mut s, both, interaction, &row_name, &col_name);
    } else {
        emit_balanced_rm(ctx, &mut s, both, min_count, &row_name, &col_name);
    }
    let mt = ctx.book.rows("Multiple comparisons");
    if !mt.is_empty() {
        super::anova2::comparisons_from_err(ctx, &mut s, mt, mixed);
    }
    let title = if mixed {
        ctx.tr(
            "ANOVA à deux facteurs — modèle mixte (mesures répétées)",
            "Two-way ANOVA — mixed-effects model (repeated measures)",
        )
    } else {
        ctx.tr("ANOVA à deux facteurs — mesures répétées", "Two-way ANOVA — repeated measures")
    };
    Ok(ctx.finish(s, title.to_string(), CH_GROUPS, data))
}
