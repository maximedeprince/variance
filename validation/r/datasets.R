# Exports classic R datasets as validation cases (validation/datasets/r-datasets.jsonl).
#
#   Rscript --vanilla validation/r/datasets.R
#
# The data come from R's datasets and survival packages; each dataset gives a few cases with
# the analyses and options it is usually used for.

local({
  lib <- Sys.getenv("R_LIBS_USER")
  if (nzchar(lib) && dir.exists(lib)) .libPaths(c(lib, .libPaths()))
})
suppressPackageStartupMessages(library(survival))

here <- dirname(normalizePath(sub("^--file=", "", grep("^--file=", commandArgs(FALSE), value = TRUE)[1])))
out_dir <- normalizePath(file.path(here, "..", "datasets"), mustWork = FALSE)
dir.create(out_dir, showWarnings = FALSE, recursive = TRUE)

cases <- list()
add <- function(id, analysis, variant, source, table, params) {
  cases[[length(cases) + 1]] <<- list(id = paste0("R-", id), analysis = analysis, variant = variant,
                                      shape = "dataset", seed = 0, source = paste0("R:", source),
                                      table = table, params = params)
}

column <- function(values, groups) {
  g <- factor(groups)
  list(kind = "column", columns = lapply(levels(g), function(l) values[g == l]), titles = levels(g))
}

ttest_params <- function(design, distribution, variances = "equal", nonparam = "mann_whitney")
  list(design = design, distribution = distribution, variances = variances, nonparam = nonparam,
       pratt = FALSE, a = 0, b = 1, tail = "two", confidence = 95, alpha = 0.05, equivalence = 0)

anova1_params <- function(design = "unpaired", distribution = "normal", sd = "equal", comparisons = "all",
                          mc_test = "tukey", control = 0)
  list(design = design, distribution = distribution, sd = sd, rm_method = "auto", sphericity = "gg",
       comparisons = comparisons, control = control, mc_test = mc_test, letters = FALSE,
       confidence = 95, alpha = 0.05)

anova2_params <- function(interaction = TRUE, comparisons = "within_rows", mc_test = "tukey")
  list(rm = "none", rm_method = "auto", interaction = interaction, row_name = "Row Factor",
       col_name = "Column Factor", comparisons = comparisons, mc_test = mc_test, family = "per_row",
       confidence = 95, alpha = 0.05)

desc_params <- list(basic = TRUE, ci = TRUE, advanced = TRUE, percentiles = TRUE, confidence = 95)

# sleep: extra hours of sleep with two drugs on the same 10 patients.
s1 <- sleep$extra[sleep$group == 1][order(sleep$ID[sleep$group == 1])]
s2 <- sleep$extra[sleep$group == 2][order(sleep$ID[sleep$group == 2])]
sleep_tab <- list(kind = "column", columns = list(s1, s2), titles = c("Drug 1", "Drug 2"))
add("sleep-paired-t", "ttest", "paired t", "sleep", sleep_tab, ttest_params("paired", "normal"))
add("sleep-wilcoxon", "ttest", "Wilcoxon", "sleep", sleep_tab, ttest_params("paired", "nonparametric"))
add("sleep-welch", "ttest", "Welch", "sleep", sleep_tab, ttest_params("unpaired", "normal", "welch"))
add("sleep-mann-whitney", "ttest", "Mann-Whitney", "sleep", sleep_tab, ttest_params("unpaired", "nonparametric"))
add("sleep-one-sample", "one_sample", "t", "sleep", list(kind = "column", columns = list(s2 - s1), titles = I("Difference")),
    list(test = "t", mu = 0, pratt = FALSE, tail = "two", confidence = 95, alpha = 0.05))

# PlantGrowth: dried weight of plants, control and two treatments.
pg <- column(PlantGrowth$weight, PlantGrowth$group)
add("PlantGrowth-tukey", "anova1", "ordinary + tukey (all)", "PlantGrowth", pg, anova1_params())
add("PlantGrowth-dunnett", "anova1", "ordinary + dunnett (control)", "PlantGrowth", pg, anova1_params(comparisons = "control", mc_test = "dunnett"))
add("PlantGrowth-kruskal", "anova1", "Kruskal-Wallis + dunn", "PlantGrowth", pg, anova1_params(distribution = "nonparametric", mc_test = "bonferroni"))
add("PlantGrowth-welch", "anova1", "Welch/Brown-Forsythe", "PlantGrowth", pg, anova1_params(sd = "unequal", comparisons = "none"))
add("PlantGrowth-descriptive", "descriptive", "with 10th/90th percentiles", "PlantGrowth", pg, desc_params)

# InsectSprays: insect counts after six sprays.
is <- column(InsectSprays$count, InsectSprays$spray)
add("InsectSprays-kruskal", "anova1", "Kruskal-Wallis + dunn", "InsectSprays", is, anova1_params(distribution = "nonparametric", mc_test = "holm_sidak"))
add("InsectSprays-tukey", "anova1", "ordinary + tukey (all)", "InsectSprays", is, anova1_params())

# chickwts: chick weights with six feeds (unequal sizes).
cw <- column(chickwts$weight, chickwts$feed)
add("chickwts-tukey", "anova1", "ordinary + tukey (all)", "chickwts", cw, anova1_params())
add("chickwts-games-howell", "anova1", "Welch/Brown-Forsythe + games_howell (all)", "chickwts", cw, anova1_params(sd = "unequal", mc_test = "games_howell"))

# airquality: ozone by month, with missing values.
aq <- column(airquality$Ozone, airquality$Month)
aq$columns <- lapply(aq$columns, function(x) ifelse(is.na(x), NA, x))
add("airquality-kruskal", "anova1", "Kruskal-Wallis", "airquality", aq, anova1_params(distribution = "nonparametric", comparisons = "none"))
add("airquality-descriptive", "descriptive", "with 10th/90th percentiles", "airquality", aq, desc_params)

# ToothGrowth and warpbreaks: two-way designs.
grouped <- function(y, rowf, colf) {
  rowf <- factor(rowf); colf <- factor(colf)
  list(kind = "grouped", rows = levels(rowf),
       cells = lapply(levels(rowf), function(r) lapply(levels(colf), function(c) y[rowf == r & colf == c])),
       titles = levels(colf))
}
tg <- grouped(ToothGrowth$len, ToothGrowth$dose, ToothGrowth$supp)
add("ToothGrowth-full", "anova2", "full model + tukey (within_rows, per_row)", "ToothGrowth", tg, anova2_params())
add("ToothGrowth-additive", "anova2", "additive model + sidak (main_rows, per_row)", "ToothGrowth", tg, anova2_params(FALSE, "main_rows", "sidak"))
wb <- grouped(warpbreaks$breaks, warpbreaks$tension, warpbreaks$wool)
add("warpbreaks-full", "anova2", "full model + tukey (within_cols, per_row)", "warpbreaks", wb, anova2_params(TRUE, "within_cols"))

# Correlation and simple linear regression.
xy <- function(x, y) list(kind = "xy", x = x, y = list(lapply(y, function(v) list(v))))
lin_params <- list(interpolate = FALSE, compare = FALSE, force = "none", x0 = 0, y0 = 0, replicates = "each",
                   runs_test = TRUE, bands = "none", residuals_table = FALSE, confidence = 95, alpha = 0.05)
corr_params <- function(method) list(method = method, missing = "pairwise", tail = "two", confidence = 95, alpha = 0.05)
add("mtcars-linear", "linear", "free", "mtcars", xy(mtcars$wt, mtcars$mpg), lin_params)
add("mtcars-pearson", "correlation", "Pearson (XY)", "mtcars", xy(mtcars$wt, mtcars$mpg), corr_params("pearson"))
add("mtcars-spearman", "correlation", "Spearman (XY)", "mtcars", xy(mtcars$wt, mtcars$mpg), corr_params("spearman"))
add("faithful-linear", "linear", "free", "faithful", xy(faithful$waiting, faithful$eruptions), lin_params)
add("cars-linear", "linear", "free", "cars", xy(cars$speed, cars$dist), lin_params)
add("women-linear", "linear", "free", "women", xy(women$height, women$weight), lin_params)
add("mtcars-matrix", "correlation", "Pearson (matrix)", "mtcars",
    list(kind = "column", columns = list(mtcars$mpg, mtcars$wt, mtcars$hp, mtcars$disp), titles = c("mpg", "wt", "hp", "disp")),
    corr_params("pearson"))

# Contingency tables.
ucb <- apply(UCBAdmissions, c(2, 1), sum)  # Gender x Admit
cont_params <- function(test, effect = "rr") list(test = test, tail = "two", effect = effect, ci_method = "wilson", confidence = 95, alpha = 0.05)
ucb_tab <- list(kind = "contingency", counts = lapply(seq_len(nrow(ucb)), function(i) as.numeric(ucb[i, ])),
                rows = rownames(ucb), titles = colnames(ucb))
add("UCBAdmissions-fisher", "contingency", "2x2 fisher", "UCBAdmissions", ucb_tab, cont_params("fisher"))
add("UCBAdmissions-chi", "contingency", "2x2 chi", "UCBAdmissions", ucb_tab, cont_params("chi", "or"))
hec <- apply(HairEyeColor, c(1, 2), sum)
add("HairEyeColor-chi", "contingency", "rxc chi", "HairEyeColor",
    list(kind = "contingency", counts = lapply(seq_len(nrow(hec)), function(i) as.numeric(hec[i, ])),
         rows = rownames(hec), titles = colnames(hec)), cont_params("chi"))

# Survival.
surv_tab <- function(time, event, group) {
  g <- factor(group)
  list(kind = "survival", groups = lapply(levels(g), function(l) list(time = time[g == l], event = as.integer(event[g == l]))),
       titles = levels(g))
}
surv_params <- list(plot = "survival", percent = FALSE, errors = "ci", pairwise = FALSE, correction = "bonferroni",
                    risk_times = "", confidence = 95, alpha = 0.05)
add("lung-sex", "survival", "two curves", "survival::lung",
    surv_tab(lung$time, lung$status == 2, ifelse(lung$sex == 1, "Male", "Female")), surv_params)
add("aml", "survival", "two curves", "survival::aml", surv_tab(aml$time, aml$status == 1, aml$x), surv_params)
add("veteran-celltype", "survival", "4 curves", "survival::veteran",
    surv_tab(veteran$time, veteran$status == 1, veteran$celltype), modifyList(surv_params, list(pairwise = TRUE, correction = "holm_sidak")))

con <- file(file.path(out_dir, "r-datasets.jsonl"), open = "w", encoding = "UTF-8")
for (cs in cases) writeLines(as.character(jsonlite::toJSON(cs, auto_unbox = TRUE, digits = NA, na = "null")), con)
close(con)
message(length(cases), " cases written to ", file.path(out_dir, "r-datasets.jsonl"))
