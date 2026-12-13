# Variance Validation: Comparison Against R and NIST Certified Values

## Targeted campaigns for the 0.4.0 analyses

Each suite ran twice with 5,000 generated cases per seed. The rows for existing analyses include their other methods. Each suite contributes 400 frozen cases to the regression tests.

| Analysis | Generator suite | Seeds | Cases | Numerical results compared | Mutual refusals | Discrepancies |
|---|---|---|---:|---:|---:|---:|
| DeLong comparison | `roc_compare` | 401, 402 | 10,000 | 451,211 | 0 | 0 |
| Correlation, including Kendall | `correlation` | 411, 413 | 10,000 | 132,660 | 0 | 0 |
| Partial correlation | `partial_corr` | 412, 414 | 10,000 | 121,814 | 1,299 | 0 |
| Cronbach’s alpha and McDonald’s omega | `cronbach` | 421, 422 | 10,000 | 232,745 | 911 | 0 |
| Contingency tables, including Fisher R×C | `contingency` | 401, 402 | 10,000 | 92,826 | 1,845 | 0 |
| Cochran’s Q | `cochran_q` | 411, 412 | 10,000 | 216,352 | 1,117 | 0 |
| One-way ANOVA, including Jonckheere–Terpstra | `anova1` | 421, 422 | 10,000 | 243,400 | 855 | 0 |
| Stratified 2×2 tables | `cmh` | 431, 432 | 10,000 | 202,183 | 1,997 | 0 |

Reproduce one run with `variance-validate campaign --suite roc_compare --seed 401 --count 5000 --out-dir target/validation/roc_compare1`. The table gives the suite and seed for each other run.

## November 2026 full-suite campaign

Final campaign of November 25, 2026: suite `all` (`core` and `more` suites, NIST StRD, classic R datasets), seed 2029, 60,002 generated cases across the 43 covered analyses, plus the 14 NIST StRD datasets (11 ANOVA, 3 linear regression) compared against both R and their certified values, and 32 cases drawn from classic R datasets. R 4.6.2; jsonlite 2.0.0, car 3.1-5, lme4 2.1-0, mvtnorm 1.4-2, e1071 1.7-17, DescTools 0.99.60, survival 3.8-12, MASS 7.3-66, nortest 1.0-4, minpack.lm 1.2-4. Command: `variance-validate campaign --suite all --seed 2029 --count 60000`.

Extending coverage to the remaining analyses in the registry (multiple linear regression, three-way ANOVA, row-by-row t-tests, transforms, normalization, baseline subtraction, smoothing, standard curve interpolation, reshaping, clustering) uncovered twelve Variance defects (#51–#62 in `DISCREPANCIES.md`), all fixed with regression tests. Two earlier final campaigns also revealed discrepancies resolved prior to this run. Seed 2028: #61 (equal means ordered by floating-point rounding) and a local `lme4` optimum in a nested t-test (R reference aligned with documented REML boundary search). Seed 2029: #62 (comparison of exact horizontal lines), a nonlinear fit where the documented algorithm and MINPACK converge from the same start to different valleys (now marked "not covered"), a Wald F near 0 (scaled by its precision `2·√(F/q)`), and the decision rule for an undefined t-test (documented rule in R). This campaign re-runs seed 2029 once with the final code.

- Suite `all`, seed 2029
- 60,048 cases, 60,062 comparisons

## Summary

60,062 comparisons, 2,702,604 numerical quantities compared. Agreement rate: 100.000% (agreements and mutual refusals over judged cases).

| Analysis (reference) | Cases | Agree | Both refuse | Differ | Variance refuses only | Reference refuses only | Unreadable | Not covered | Agreement rate | Worst deviation (× tolerance) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| anova1 (NIST) | 11 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (f) |
| anova1 (R) | 4222 | 3836 | 386 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.983 (mc_p.A-C) |
| anova2 (R) | 2338 | 2313 | 25 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.601 (mc_p.Main effect:Row 2-Row 3) |
| anova3 (R) | 1868 | 1814 | 54 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.985 (mc_p.Row 1:B2C2-Row 3:B1C2) |
| auc (R) | 934 | 934 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (peak_area.0) |
| baseline (R) | 700 | 700 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| bland_altman (R) | 1401 | 1401 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.002 (loa_hi) |
| compare_expected (R) | 700 | 700 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.001 (p_binom) |
| contingency (R) | 2338 | 1892 | 446 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.094 (p) |
| correlation (R) | 1871 | 1871 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.931 (p.A-B) |
| cox (R) | 1401 | 1387 | 14 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.002 (ci_lo.3) |
| deming (R) | 1401 | 1401 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (se_intercept.B) |
| descriptive (R) | 1870 | 1870 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (kurt.C) |
| extract (R) | 467 | 467 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.6) |
| fraction_total (R) | 700 | 700 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo.0.2) |
| frequency (R) | 934 | 934 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (val.3.0) |
| hclust (R) | 934 | 934 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| interpolate (R) | 1167 | 1165 | 0 | 0 | 0 | 0 | 0 | 2 | 100.000% | 0.133 (ci_lo_Bottom.B) |
| kmeans (R) | 700 | 700 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 2) |
| linear (NIST) | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (intercept.A) |
| linear (R) | 2342 | 2342 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.002 (slopes_p) |
| logistic_simple (R) | 1401 | 1301 | 100 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.001 (lr_chi2.A) |
| mcnemar (R) | 934 | 934 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.021 (p_exact) |
| multiple_linear (R) | 1868 | 1803 | 65 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.025 (b.4) |
| multiple_logistic (R) | 1401 | 1353 | 48 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.104 (ci_lo.4) |
| multiple_t (R) | 1401 | 1398 | 3 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.478 (p_adj.Gene 15) |
| nested_anova (R) | 1167 | 1167 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.269 (lrt_p) |
| nested_t (R) | 1167 | 1166 | 1 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.493 (var_within) |
| nonlin (R) | 1868 | 1866 | 0 | 0 | 0 | 0 | 0 | 2 | 100.000% | 0.086 (se_Plateau.A) |
| normality (R) | 1868 | 1868 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.007 (dagostino_p.B) |
| normalize (R) | 700 | 700 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| one_sample (R) | 1869 | 1869 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.333 (p.B) |
| outliers (R) | 934 | 934 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (pmin.0) |
| pca (R) | 1401 | 1360 | 41 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.059 (vec.2.2) |
| prune (R) | 467 | 467 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| pstack (R) | 700 | 700 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (adj.1) |
| roc (R) | 1401 | 1401 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.999 (youden_cutoff) |
| row_stats (R) | 700 | 700 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.2) |
| select_transform (R) | 467 | 467 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.6) |
| smooth (R) | 1167 | 1167 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.006 (y.0.0.16) |
| survival (R) | 2338 | 2338 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.233 (pw_padj.A-C) |
| transform (R) | 1401 | 1360 | 41 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.081 (y.2.1.2) |
| transform_conc (R) | 467 | 467 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| transpose (R) | 467 | 467 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| ttest (R) | 4206 | 3673 | 533 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.409 (p) |

## Tolerances

- Allowed relative deviation: `1e-9` for closed-form formulas, `1e-6` for numerical integration or iterative optimization (studentized range, multivariate t, REML).
- Absolute floor: `1000 × ε × n` (double-precision rounding noise) times the quantity's scale: largest absolute data value for location quantities (mean, quantile, mean CI bound); data range for translation-invariant quantities (difference, SD, SE); `n × range²` for sums of squares; `1` for dimensionless quantities. A common data offset therefore never widens tolerances for quantities that do not depend on it.
- NIST certified values: additionally accounts for unavoidable double-precision rounding of decimal inputs.
- P values: relative agreement on the logarithmic scale is also accepted; any two P values below `1e-300` agree.
- Display-rounded text values: half a unit in the last displayed digit (none in the covered analyses: t, df, F, and χ² are stored in numeric cells and compared at full precision).
- NaN, NA, and infinities agree with each other (Variance leaves non-finite results blank), except `+∞` against `−∞`.
- "Worst deviation" is the ratio `deviation / tolerance`: values above `1` exceed tolerance.

## Details by Analysis

### anova1 (NIST)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| ordinary (NIST StRD) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (f) |

By data shape: certified 11 (100.000%)

### anova1 (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| Friedman | 165 | 165 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Friedman + bonferroni (all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-D) |
| Friedman + bonferroni (control) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-F) |
| Friedman + dunnett (all) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-E) |
| Friedman + dunnett (control) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Friedman + dunnett_t3 (all) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-C) |
| Friedman + dunnett_t3 (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-E) |
| Friedman + fdr_bh (all) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-D) |
| Friedman + fdr_bh (control) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-E) |
| Friedman + fdr_bky (all) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.086 (dunn_p.A-C) |
| Friedman + fdr_bky (control) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Friedman + fdr_by (all) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Friedman + fdr_by (control) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Friedman + fisher (all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.B-F) |
| Friedman + fisher (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-D) |
| Friedman + games_howell (all) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Friedman + games_howell (control) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Friedman + hochberg (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.E-F) |
| Friedman + hochberg (control) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Friedman + holm_sidak (all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-B) |
| Friedman + holm_sidak (control) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.B-E) |
| Friedman + newman_keuls (all) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-C) |
| Friedman + newman_keuls (control) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-E) |
| Friedman + sidak (all) | 12 | 11 | 1 | 0 | 0 | 100.000% | 0.001 (dunn_p.D-F) |
| Friedman + sidak (control) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.002 (dunn_p.B-C) |
| Friedman + trend | 190 | 190 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Friedman + tukey (all) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-B) |
| Friedman + tukey (control) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Kruskal-Wallis | 209 | 208 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| Kruskal-Wallis + bonferroni (all) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Kruskal-Wallis + bonferroni (control) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Kruskal-Wallis + dunn | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.D-F) |
| Kruskal-Wallis + dunnett (all) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-D) |
| Kruskal-Wallis + dunnett (control) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Kruskal-Wallis + dunnett_t3 (all) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-C) |
| Kruskal-Wallis + dunnett_t3 (control) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.B-A) |
| Kruskal-Wallis + fdr_bh (all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-F) |
| Kruskal-Wallis + fdr_bh (control) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.B-A) |
| Kruskal-Wallis + fdr_bky (all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.028 (dunn_p.C-E) |
| Kruskal-Wallis + fdr_bky (control) | 11 | 10 | 1 | 0 | 0 | 100.000% | 0.001 (dunn_p.B-A) |
| Kruskal-Wallis + fdr_by (all) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Kruskal-Wallis + fdr_by (control) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Kruskal-Wallis + fisher (all) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.D-E) |
| Kruskal-Wallis + fisher (control) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Kruskal-Wallis + games_howell (all) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-E) |
| Kruskal-Wallis + games_howell (control) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Kruskal-Wallis + hochberg (all) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-F) |
| Kruskal-Wallis + hochberg (control) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Kruskal-Wallis + holm_sidak (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-B) |
| Kruskal-Wallis + holm_sidak (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Kruskal-Wallis + newman_keuls (all) | 14 | 13 | 1 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-F) |
| Kruskal-Wallis + newman_keuls (control) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Kruskal-Wallis + sidak (all) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Kruskal-Wallis + sidak (control) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-D) |
| Kruskal-Wallis + trend | 187 | 187 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Kruskal-Wallis + tukey (all) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-E) |
| Kruskal-Wallis + tukey (control) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-C) |
| RM ANOVA (GG) | 53 | 53 | 0 | 0 | 0 | 100.000% | 0.028 (p) |
| RM ANOVA (GG) + bonferroni (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.E-F) |
| RM ANOVA (GG) + bonferroni (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (GG) + dunnett (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.018 (mc_p.B-E) |
| RM ANOVA (GG) + dunnett (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.011 (mc_p.A-C) |
| RM ANOVA (GG) + dunnett_t3 (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG) + dunnett_t3 (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.004 (mc_p.B-A) |
| RM ANOVA (GG) + fdr_bh (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG) + fdr_bh (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.017 (p) |
| RM ANOVA (GG) + fdr_bky (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.813 (mc_p.B-C) |
| RM ANOVA (GG) + fdr_bky (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-A) |
| RM ANOVA (GG) + fdr_by (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG) + fdr_by (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.B-E) |
| RM ANOVA (GG) + fisher (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (GG) + games_howell (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.A-B) |
| RM ANOVA (GG) + games_howell (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.044 (mc_p.A-D) |
| RM ANOVA (GG) + hochberg (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (GG) + holm_sidak (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (p) |
| RM ANOVA (GG) + holm_sidak (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG) + newman_keuls (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.011 (p) |
| RM ANOVA (GG) + newman_keuls (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.029 (mc_p.A-B) |
| RM ANOVA (GG) + sidak (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG) + trend | 41 | 41 | 0 | 0 | 0 | 100.000% | 0.015 (p) |
| RM ANOVA (GG) + tukey (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.543 (mc_p.B-F) |
| RM ANOVA (GG) + tukey (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.006 (mc_p.B-E) |
| RM ANOVA (GG), log | 50 | 41 | 9 | 0 | 0 | 100.000% | 0.002 (p) |
| RM ANOVA (GG), log + bonferroni (all) | 7 | 6 | 1 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (GG), log + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-B) |
| RM ANOVA (GG), log + dunnett (all) | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.022 (mc_p.B-C) |
| RM ANOVA (GG), log + dunnett (control) | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.033 (mc_p.B-A) |
| RM ANOVA (GG), log + dunnett_t3 (all) | 8 | 7 | 1 | 0 | 0 | 100.000% | 0.008 (mc_p.A-B) |
| RM ANOVA (GG), log + dunnett_t3 (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.A-D) |
| RM ANOVA (GG), log + fdr_bh (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-E) |
| RM ANOVA (GG), log + fdr_bh (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG), log + fdr_bky (all) | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.828 (mc_p.A-C) |
| RM ANOVA (GG), log + fdr_bky (control) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG), log + fdr_by (all) | 4 | 2 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-E) |
| RM ANOVA (GG), log + fdr_by (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.001 (p) |
| RM ANOVA (GG), log + fisher (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| RM ANOVA (GG), log + fisher (control) | 4 | 2 | 2 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG), log + games_howell (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.325 (mc_p.C-E) |
| RM ANOVA (GG), log + games_howell (control) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-A) |
| RM ANOVA (GG), log + hochberg (all) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-C) |
| RM ANOVA (GG), log + hochberg (control) | 3 | 1 | 2 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG), log + holm_sidak (all) | 4 | 2 | 2 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG), log + holm_sidak (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.002 (p) |
| RM ANOVA (GG), log + newman_keuls (all) | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p.A-B) |
| RM ANOVA (GG), log + newman_keuls (control) | 4 | 2 | 2 | 0 | 0 | 100.000% | 0.407 (mc_p.B-C) |
| RM ANOVA (GG), log + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG), log + sidak (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-A) |
| RM ANOVA (GG), log + trend | 48 | 33 | 15 | 0 | 0 | 100.000% | 0.007 (p) |
| RM ANOVA (GG), log + tukey (all) | 8 | 7 | 1 | 0 | 0 | 100.000% | 0.983 (mc_p.A-C) |
| RM ANOVA (GG), log + tukey (control) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.020 (mc_p.B-C) |
| RM ANOVA (uncorrected) | 63 | 63 | 0 | 0 | 0 | 100.000% | 0.001 (p) |
| RM ANOVA (uncorrected) + bonferroni (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.A-C) |
| RM ANOVA (uncorrected) + bonferroni (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected) + dunnett (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.971 (mc_p.A-B) |
| RM ANOVA (uncorrected) + dunnett (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.A-B) |
| RM ANOVA (uncorrected) + dunnett_t3 (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.C-D) |
| RM ANOVA (uncorrected) + dunnett_t3 (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.A-C) |
| RM ANOVA (uncorrected) + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected) + fdr_bh (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected) + fdr_bky (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.A-C) |
| RM ANOVA (uncorrected) + fdr_bky (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.B-A) |
| RM ANOVA (uncorrected) + fdr_by (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p_raw.A-C) |
| RM ANOVA (uncorrected) + fdr_by (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected) + fisher (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (gg_eps) |
| RM ANOVA (uncorrected) + fisher (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected) + games_howell (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.293 (mc_p.C-F) |
| RM ANOVA (uncorrected) + games_howell (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.B-D) |
| RM ANOVA (uncorrected) + hochberg (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.007 (mc_p_raw.A-E) |
| RM ANOVA (uncorrected) + hochberg (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-E) |
| RM ANOVA (uncorrected) + holm_sidak (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-C) |
| RM ANOVA (uncorrected) + holm_sidak (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected) + newman_keuls (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.A-B) |
| RM ANOVA (uncorrected) + newman_keuls (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (gg_eps) |
| RM ANOVA (uncorrected) + sidak (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected) + sidak (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-C) |
| RM ANOVA (uncorrected) + trend | 55 | 54 | 1 | 0 | 0 | 100.000% | 0.001 (p) |
| RM ANOVA (uncorrected) + tukey (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.A-C) |
| RM ANOVA (uncorrected) + tukey (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.018 (mc_p.A-D) |
| RM ANOVA (uncorrected), log | 48 | 37 | 11 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected), log + bonferroni (all) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.D-E) |
| RM ANOVA (uncorrected), log + bonferroni (control) | 4 | 2 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-C) |
| RM ANOVA (uncorrected), log + dunnett (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.062 (mc_p.C-E) |
| RM ANOVA (uncorrected), log + dunnett (control) | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.009 (mc_p.B-C) |
| RM ANOVA (uncorrected), log + dunnett_t3 (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.D-E) |
| RM ANOVA (uncorrected), log + dunnett_t3 (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.B-A) |
| RM ANOVA (uncorrected), log + fdr_bh (all) | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-C) |
| RM ANOVA (uncorrected), log + fdr_bh (control) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected), log + fdr_bky (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.051 (mc_p.A-E) |
| RM ANOVA (uncorrected), log + fdr_bky (control) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.000 (gg_eps) |
| RM ANOVA (uncorrected), log + fdr_by (all) | 4 | 1 | 3 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected), log + fdr_by (control) | 5 | 3 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-E) |
| RM ANOVA (uncorrected), log + fisher (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected), log + fisher (control) | 8 | 7 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected), log + games_howell (all) | 6 | 2 | 4 | 0 | 0 | 100.000% | 0.004 (mc_p.A-B) |
| RM ANOVA (uncorrected), log + games_howell (control) | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.000 (mc_stat.B-C) |
| RM ANOVA (uncorrected), log + hochberg (all) | 5 | 3 | 2 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected), log + hochberg (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected), log + holm_sidak (all) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| RM ANOVA (uncorrected), log + holm_sidak (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.A-C) |
| RM ANOVA (uncorrected), log + newman_keuls (all) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| RM ANOVA (uncorrected), log + newman_keuls (control) | 7 | 4 | 3 | 0 | 0 | 100.000% | 0.011 (mc_p.A-E) |
| RM ANOVA (uncorrected), log + sidak (all) | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p.C-E) |
| RM ANOVA (uncorrected), log + sidak (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (gg_eps) |
| RM ANOVA (uncorrected), log + trend | 53 | 41 | 12 | 0 | 0 | 100.000% | 0.001 (gg_eps) |
| RM ANOVA (uncorrected), log + tukey (all) | 5 | 3 | 2 | 0 | 0 | 100.000% | 0.145 (mc_p.A-E) |
| RM ANOVA (uncorrected), log + tukey (control) | 8 | 7 | 1 | 0 | 0 | 100.000% | 0.777 (mc_p.A-B) |
| Welch/Brown-Forsythe | 86 | 86 | 0 | 0 | 0 | 100.000% | 0.000 (bart_p) |
| Welch/Brown-Forsythe + bonferroni (all) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| Welch/Brown-Forsythe + bonferroni (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-C) |
| Welch/Brown-Forsythe + dunnett (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.D-F) |
| Welch/Brown-Forsythe + dunnett (control) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| Welch/Brown-Forsythe + dunnett_t3 (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.B-C) |
| Welch/Brown-Forsythe + dunnett_t3 (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.A-D) |
| Welch/Brown-Forsythe + fdr_bh (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.D-F) |
| Welch/Brown-Forsythe + fdr_bh (control) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Welch/Brown-Forsythe + fdr_bky (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-B) |
| Welch/Brown-Forsythe + fdr_bky (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.A-C) |
| Welch/Brown-Forsythe + fdr_by (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (bf_p) |
| Welch/Brown-Forsythe + fdr_by (control) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Welch/Brown-Forsythe + fisher (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p_raw.A-B) |
| Welch/Brown-Forsythe + fisher (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.A-B) |
| Welch/Brown-Forsythe + games_howell (all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.338 (mc_p.horsebean-sunflower) |
| Welch/Brown-Forsythe + games_howell (control) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.022 (mc_p.A-D) |
| Welch/Brown-Forsythe + hochberg (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-E) |
| Welch/Brown-Forsythe + hochberg (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Welch/Brown-Forsythe + holm_sidak (all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-D) |
| Welch/Brown-Forsythe + holm_sidak (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.A-B) |
| Welch/Brown-Forsythe + newman_keuls (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.C-D) |
| Welch/Brown-Forsythe + newman_keuls (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-F) |
| Welch/Brown-Forsythe + sidak (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.A-B) |
| Welch/Brown-Forsythe + sidak (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| Welch/Brown-Forsythe + trend | 92 | 92 | 0 | 0 | 0 | 100.000% | 0.001 (p) |
| Welch/Brown-Forsythe + tukey (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.080 (mc_p.B-E) |
| Welch/Brown-Forsythe + tukey (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.075 (mc_p.A-B) |
| Welch/Brown-Forsythe, log | 121 | 77 | 44 | 0 | 0 | 100.000% | 0.002 (p) |
| Welch/Brown-Forsythe, log + bonferroni (all) | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| Welch/Brown-Forsythe, log + bonferroni (control) | 5 | 2 | 3 | 0 | 0 | 100.000% | 0.000 (p) |
| Welch/Brown-Forsythe, log + dunnett (all) | 8 | 5 | 3 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.B-D) |
| Welch/Brown-Forsythe, log + dunnett (control) | 8 | 5 | 3 | 0 | 0 | 100.000% | 0.023 (mc_p.B-A) |
| Welch/Brown-Forsythe, log + dunnett_t3 (all) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.012 (mc_p.A-D) |
| Welch/Brown-Forsythe, log + dunnett_t3 (control) | 7 | 3 | 4 | 0 | 0 | 100.000% | 0.003 (mc_p.A-B) |
| Welch/Brown-Forsythe, log + fdr_bh (all) | 6 | 3 | 3 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| Welch/Brown-Forsythe, log + fdr_bh (control) | 7 | 5 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| Welch/Brown-Forsythe, log + fdr_bky (all) | 6 | 4 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p.B-C) |
| Welch/Brown-Forsythe, log + fdr_bky (control) | 8 | 4 | 4 | 0 | 0 | 100.000% | 0.000 (lev_p) |
| Welch/Brown-Forsythe, log + fdr_by (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-B) |
| Welch/Brown-Forsythe, log + fdr_by (control) | 9 | 5 | 4 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| Welch/Brown-Forsythe, log + fisher (all) | 7 | 3 | 4 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-D) |
| Welch/Brown-Forsythe, log + fisher (control) | 7 | 3 | 4 | 0 | 0 | 100.000% | 0.000 (lev_p) |
| Welch/Brown-Forsythe, log + games_howell (all) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.014 (mc_p.C-D) |
| Welch/Brown-Forsythe, log + games_howell (control) | 6 | 3 | 3 | 0 | 0 | 100.000% | 0.235 (mc_p.A-D) |
| Welch/Brown-Forsythe, log + hochberg (all) | 8 | 5 | 3 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-E) |
| Welch/Brown-Forsythe, log + hochberg (control) | 6 | 4 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| Welch/Brown-Forsythe, log + holm_sidak (all) | 14 | 8 | 6 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.D-E) |
| Welch/Brown-Forsythe, log + holm_sidak (control) | 9 | 8 | 1 | 0 | 0 | 100.000% | 0.001 (p) |
| Welch/Brown-Forsythe, log + newman_keuls (all) | 6 | 3 | 3 | 0 | 0 | 100.000% | 0.000 (bart_p) |
| Welch/Brown-Forsythe, log + newman_keuls (control) | 9 | 4 | 5 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-E) |
| Welch/Brown-Forsythe, log + sidak (all) | 8 | 4 | 4 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-C) |
| Welch/Brown-Forsythe, log + sidak (control) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| Welch/Brown-Forsythe, log + trend | 92 | 54 | 38 | 0 | 0 | 100.000% | 0.000 (p) |
| Welch/Brown-Forsythe, log + tukey (all) | 9 | 6 | 3 | 0 | 0 | 100.000% | 0.000 (mc_p.C-F) |
| Welch/Brown-Forsythe, log + tukey (control) | 5 | 3 | 2 | 0 | 0 | 100.000% | 0.013 (mc_p.A-C) |
| mixed model | 65 | 65 | 0 | 0 | 0 | 100.000% | 0.546 (p) |
| mixed model + bonferroni (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.084 (p) |
| mixed model + bonferroni (control) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.129 (p) |
| mixed model + dunnett (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.341 (p) |
| mixed model + dunnett (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.175 (mc_p.B-E) |
| mixed model + dunnett_t3 (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (var_subject) |
| mixed model + dunnett_t3 (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.082 (p) |
| mixed model + fdr_bh (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.075 (p) |
| mixed model + fdr_bh (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.265 (p) |
| mixed model + fdr_bky (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.404 (mc_p.A-E) |
| mixed model + fdr_bky (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.017 (p) |
| mixed model + fdr_by (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.073 (p) |
| mixed model + fdr_by (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.074 (mc_p.A-B) |
| mixed model + fisher (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.343 (p) |
| mixed model + fisher (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.034 (p) |
| mixed model + games_howell (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.018 (var_subject) |
| mixed model + games_howell (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.109 (p) |
| mixed model + hochberg (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.041 (p) |
| mixed model + hochberg (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.022 (p) |
| mixed model + holm_sidak (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.041 (p) |
| mixed model + holm_sidak (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.356 (p) |
| mixed model + newman_keuls (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (mc_p.A-B) |
| mixed model + newman_keuls (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.049 (p) |
| mixed model + sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.048 (lrt_p) |
| mixed model + sidak (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.170 (mc_p.A-B) |
| mixed model + trend | 60 | 60 | 0 | 0 | 0 | 100.000% | 0.618 (p) |
| mixed model + tukey (all) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.011 (mc_p.A-B) |
| mixed model + tukey (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.057 (mc_p_raw.B-A) |
| mixed model, log | 75 | 58 | 17 | 0 | 0 | 100.000% | 0.206 (p) |
| mixed model, log + bonferroni (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.053 (p) |
| mixed model, log + bonferroni (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.083 (mc_p_raw.B-A) |
| mixed model, log + dunnett (all) | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.105 (p) |
| mixed model, log + dunnett (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.311 (mc_p.B-C) |
| mixed model, log + dunnett_t3 (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.025 (p) |
| mixed model, log + dunnett_t3 (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.018 (p) |
| mixed model, log + fdr_bh (all) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.042 (p) |
| mixed model, log + fdr_bh (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.118 (p) |
| mixed model, log + fdr_bky (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.010 (p) |
| mixed model, log + fdr_bky (control) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.006 (var_subject) |
| mixed model, log + fdr_by (all) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.060 (p) |
| mixed model, log + fdr_by (control) | 9 | 7 | 2 | 0 | 0 | 100.000% | 0.043 (p) |
| mixed model, log + fisher (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.023 (p) |
| mixed model, log + fisher (control) | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.005 (p) |
| mixed model, log + games_howell (all) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.024 (p) |
| mixed model, log + games_howell (control) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.120 (p) |
| mixed model, log + hochberg (all) | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.073 (p) |
| mixed model, log + hochberg (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.074 (p) |
| mixed model, log + holm_sidak (all) | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.131 (mc_p.A-C) |
| mixed model, log + holm_sidak (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.399 (p) |
| mixed model, log + newman_keuls (all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.276 (mc_p.B-C) |
| mixed model, log + newman_keuls (control) | 7 | 6 | 1 | 0 | 0 | 100.000% | 0.041 (p) |
| mixed model, log + sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.015 (mc_p_raw.B-C) |
| mixed model, log + sidak (control) | 7 | 5 | 2 | 0 | 0 | 100.000% | 0.048 (p) |
| mixed model, log + trend | 60 | 46 | 14 | 0 | 0 | 100.000% | 0.333 (p) |
| mixed model, log + tukey (all) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.013 (var_subject) |
| mixed model, log + tukey (control) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.094 (mc_p.A-D) |
| ordinary | 78 | 78 | 0 | 0 | 0 | 100.000% | 0.001 (p) |
| ordinary (NIST StRD) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.005 (bart_chi2) |
| ordinary + bonferroni (all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| ordinary + bonferroni (control) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p_raw.B-E) |
| ordinary + dunnett (all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.284 (mc_p.B-D) |
| ordinary + dunnett (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.017 (mc_p.A-B) |
| ordinary + dunnett_t3 (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| ordinary + dunnett_t3 (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.040 (mc_p.A-B) |
| ordinary + fdr_bh (all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.C-E) |
| ordinary + fdr_bh (control) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-A) |
| ordinary + fdr_bky (all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.050 (mc_p.A-E) |
| ordinary + fdr_bky (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (lev_p) |
| ordinary + fdr_by (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-B) |
| ordinary + fdr_by (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.001 (bart_chi2) |
| ordinary + fisher (all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.001 (mc_ci_lo.A-D) |
| ordinary + fisher (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.001 (mc_ci_lo.A-E) |
| ordinary + games_howell (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.024 (mc_p.A-D) |
| ordinary + games_howell (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (lev_p) |
| ordinary + hochberg (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-E) |
| ordinary + hochberg (control) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| ordinary + holm_sidak (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-F) |
| ordinary + holm_sidak (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.A-E) |
| ordinary + newman_keuls (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| ordinary + newman_keuls (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.B-A) |
| ordinary + sidak (all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.001 (p) |
| ordinary + sidak (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| ordinary + trend | 77 | 77 | 0 | 0 | 0 | 100.000% | 0.005 (bart_chi2) |
| ordinary + tukey (all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.966 (mc_p.A-C) |
| ordinary + tukey (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.020 (mc_p.B-A) |
| ordinary, log | 93 | 74 | 19 | 0 | 0 | 100.000% | 0.000 (bart_chi2) |
| ordinary, log + bonferroni (all) | 5 | 3 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-F) |
| ordinary, log + bonferroni (control) | 8 | 5 | 3 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-E) |
| ordinary, log + dunnett (all) | 7 | 5 | 2 | 0 | 0 | 100.000% | 0.744 (mc_p.A-D) |
| ordinary, log + dunnett (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.069 (mc_p.B-A) |
| ordinary, log + dunnett_t3 (all) | 8 | 6 | 2 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.B-D) |
| ordinary, log + dunnett_t3 (control) | 8 | 7 | 1 | 0 | 0 | 100.000% | 0.034 (mc_p.A-E) |
| ordinary, log + fdr_bh (all) | 3 | 1 | 2 | 0 | 0 | 100.000% | 0.000 (bart_p) |
| ordinary, log + fdr_bh (control) | 9 | 5 | 4 | 0 | 0 | 100.000% | 0.000 (p) |
| ordinary, log + fdr_bky (all) | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p.A-F) |
| ordinary, log + fdr_bky (control) | 11 | 8 | 3 | 0 | 0 | 100.000% | 0.313 (mc_p.B-A) |
| ordinary, log + fdr_by (all) | 9 | 8 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| ordinary, log + fdr_by (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| ordinary, log + fisher (all) | 7 | 4 | 3 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-D) |
| ordinary, log + fisher (control) | 5 | 3 | 2 | 0 | 0 | 100.000% | 0.000 (bart_chi2) |
| ordinary, log + games_howell (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.A-C) |
| ordinary, log + games_howell (control) | 7 | 5 | 2 | 0 | 0 | 100.000% | 0.730 (mc_p.A-D) |
| ordinary, log + hochberg (all) | 6 | 4 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| ordinary, log + hochberg (control) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.000 (bart_chi2) |
| ordinary, log + holm_sidak (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-E) |
| ordinary, log + holm_sidak (control) | 10 | 6 | 4 | 0 | 0 | 100.000% | 0.000 (lev_p) |
| ordinary, log + newman_keuls (all) | 7 | 4 | 3 | 0 | 0 | 100.000% | 0.099 (mc_p.A-C) |
| ordinary, log + newman_keuls (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.085 (mc_p.A-C) |
| ordinary, log + sidak (all) | 5 | 3 | 2 | 0 | 0 | 100.000% | 0.000 (bart_chi2) |
| ordinary, log + sidak (control) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| ordinary, log + trend | 83 | 64 | 19 | 0 | 0 | 100.000% | 0.000 (p) |
| ordinary, log + tukey (all) | 7 | 6 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-C) |
| ordinary, log + tukey (control) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.080 (mc_p.A-B) |

By data shape: certified 11 (100.000%); constant 448 (100.000%); dataset 9 (100.000%); extreme 421 (100.000%); heavy 418 (100.000%); missing 375 (100.000%); normal 446 (100.000%); signs 435 (100.000%); skewed 418 (100.000%); ties 401 (100.000%); tiny 425 (100.000%); unbalanced 415 (100.000%)

### anova2 (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| RM both, GLM, additive model | 181 | 175 | 6 | 0 | 0 | 100.000% | 0.000 (gg_eps) |
| RM both, GLM, full model | 187 | 180 | 7 | 0 | 0 | 100.000% | 0.001 (f.int) |
| RM both, mixed model, additive model | 112 | 112 | 0 | 0 | 0 | 100.000% | 0.040 (p.row) |
| RM both, mixed model, full model | 111 | 111 | 0 | 0 | 0 | 100.000% | 0.143 (p.row) |
| RM rows, GLM, additive model | 172 | 167 | 5 | 0 | 0 | 100.000% | 0.001 (p.row) |
| RM rows, GLM, full model | 166 | 159 | 7 | 0 | 0 | 100.000% | 0.001 (gg_eps) |
| RM rows, mixed model, additive model | 131 | 131 | 0 | 0 | 0 | 100.000% | 0.073 (p.row) |
| RM rows, mixed model, full model | 106 | 106 | 0 | 0 | 0 | 100.000% | 0.245 (p.row) |
| additive model | 126 | 126 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + bonferroni (main_cols, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Main effect:B-D) |
| additive model + bonferroni (main_cols, per_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Main effect:C-D) |
| additive model + bonferroni (main_rows, all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| additive model + bonferroni (main_rows, per_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| additive model + bonferroni (within_cols, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| additive model + bonferroni (within_cols, per_row) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.D:Row 1-Row 2) |
| additive model + bonferroni (within_rows, all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 3:A-B) |
| additive model + bonferroni (within_rows, per_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2:C-D) |
| additive model + fdr_bh (main_cols, all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + fdr_bh (main_cols, per_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + fdr_bh (main_rows, all) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + fdr_bh (main_rows, per_row) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:Row 1-Row 2) |
| additive model + fdr_bh (within_cols, all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.A:Row 1-Row 2) |
| additive model + fdr_bh (within_cols, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.B:Row 1-Row 3) |
| additive model + fdr_bh (within_rows, all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:A-B) |
| additive model + fdr_bh (within_rows, per_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:A-C) |
| additive model + fdr_bky (main_cols, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:A-B) |
| additive model + fdr_bky (main_cols, per_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| additive model + fdr_bky (main_rows, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| additive model + fdr_bky (main_rows, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| additive model + fdr_bky (within_cols, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| additive model + fdr_bky (within_cols, per_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.B:Row 2-Row 3) |
| additive model + fdr_bky (within_rows, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 4:B-C) |
| additive model + fdr_bky (within_rows, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + fisher (main_cols, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Main effect:A-C) |
| additive model + fisher (main_cols, per_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (f.col) |
| additive model + fisher (main_rows, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Main effect:Row 1-Row 3) |
| additive model + fisher (main_rows, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Main effect:Row 1-Row 3) |
| additive model + fisher (within_cols, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.001 (mc_ci_hi.C:Row 3-Row 4) |
| additive model + fisher (within_cols, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.001 (mc_ci_hi.D:Row 1-Row 3) |
| additive model + fisher (within_rows, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 3:B-C) |
| additive model + fisher (within_rows, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2:A-B) |
| additive model + hochberg (main_cols, all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:A-C) |
| additive model + hochberg (main_cols, per_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + hochberg (main_rows, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:Row 1-Row 4) |
| additive model + hochberg (main_rows, per_row) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + hochberg (within_cols, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| additive model + hochberg (within_cols, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.C:Row 1-Row 4) |
| additive model + hochberg (within_rows, all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| additive model + hochberg (within_rows, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| additive model + holm_sidak (main_cols, all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:B-C) |
| additive model + holm_sidak (main_cols, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| additive model + holm_sidak (main_rows, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + holm_sidak (main_rows, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + holm_sidak (within_cols, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.404 (mc_p.A:Row 1-Row 2) |
| additive model + holm_sidak (within_cols, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| additive model + holm_sidak (within_rows, all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| additive model + holm_sidak (within_rows, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:A-D) |
| additive model + sidak (main_cols, all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Main effect:A-C) |
| additive model + sidak (main_cols, per_row) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + sidak (main_rows, all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| additive model + sidak (main_rows, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.016 (mc_p.Main effect:1-2) |
| additive model + sidak (within_cols, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.B:Row 2-Row 3) |
| additive model + sidak (within_cols, per_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.B:Row 1-Row 4) |
| additive model + sidak (within_rows, all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| additive model + sidak (within_rows, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + tukey (main_cols, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.033 (mc_p.Main effect:B-C) |
| additive model + tukey (main_cols, per_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Main effect:B-C) |
| additive model + tukey (main_rows, all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.Main effect:Row 1-Row 2) |
| additive model + tukey (main_rows, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Main effect:Row 1-Row 2) |
| additive model + tukey (within_cols, all) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + tukey (within_cols, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + tukey (within_rows, all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + tukey (within_rows, per_row) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 4:B-C) |
| full model | 113 | 113 | 0 | 0 | 0 | 100.000% | 0.000 (pct.int) |
| full model + bonferroni (main_cols, all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + bonferroni (main_cols, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + bonferroni (main_rows, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + bonferroni (main_rows, per_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:Row 1-Row 4) |
| full model + bonferroni (within_cols, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.A:Row 2-Row 3) |
| full model + bonferroni (within_cols, per_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| full model + bonferroni (within_rows, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.001 (pct.int) |
| full model + bonferroni (within_rows, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2:B-D) |
| full model + fdr_bh (main_cols, all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| full model + fdr_bh (main_cols, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| full model + fdr_bh (main_rows, all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| full model + fdr_bh (main_rows, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| full model + fdr_bh (within_cols, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.D:Row 2-Row 3) |
| full model + fdr_bh (within_cols, per_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + fdr_bh (within_rows, all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + fdr_bh (within_rows, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:C-D) |
| full model + fdr_bky (main_cols, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| full model + fdr_bky (main_cols, per_row) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.025 (mc_p.Main effect:A-B) |
| full model + fdr_bky (main_rows, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| full model + fdr_bky (main_rows, per_row) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:Row 1-Row 4) |
| full model + fdr_bky (within_cols, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.D:Row 2-Row 3) |
| full model + fdr_bky (within_cols, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.B:Row 1-Row 3) |
| full model + fdr_bky (within_rows, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + fdr_bky (within_rows, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| full model + fisher (main_cols, all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:A-C) |
| full model + fisher (main_cols, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Main effect:B-C) |
| full model + fisher (main_rows, all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (f.col) |
| full model + fisher (main_rows, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:Row 1-Row 3) |
| full model + fisher (within_cols, all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + fisher (within_cols, per_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.C:Row 1-Row 2) |
| full model + fisher (within_rows, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2:A-B) |
| full model + fisher (within_rows, per_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 3:C-D) |
| full model + hochberg (main_cols, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + hochberg (main_cols, per_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.int) |
| full model + hochberg (main_rows, all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| full model + hochberg (main_rows, per_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.int) |
| full model + hochberg (within_cols, all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + hochberg (within_cols, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (p.int) |
| full model + hochberg (within_rows, all) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| full model + hochberg (within_rows, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:A-C) |
| full model + holm_sidak (main_cols, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:B-D) |
| full model + holm_sidak (main_cols, per_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| full model + holm_sidak (main_rows, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| full model + holm_sidak (main_rows, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.001 (p.row) |
| full model + holm_sidak (within_cols, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (p.int) |
| full model + holm_sidak (within_cols, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| full model + holm_sidak (within_rows, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:A-B) |
| full model + holm_sidak (within_rows, per_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:A-B) |
| full model + sidak (main_cols, all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pct.int) |
| full model + sidak (main_cols, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| full model + sidak (main_rows, all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:Row 2-Row 3) |
| full model + sidak (main_rows, per_row) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (p.int) |
| full model + sidak (within_cols, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.A:Row 1-Row 2) |
| full model + sidak (within_cols, per_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.A:Row 1-Row 3) |
| full model + sidak (within_rows, all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2:A-C) |
| full model + sidak (within_rows, per_row) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 3:B-C) |
| full model + tukey (main_cols, all) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:B-C) |
| full model + tukey (main_cols, per_row) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| full model + tukey (main_rows, all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Main effect:Row 1-Row 3) |
| full model + tukey (main_rows, per_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.601 (mc_p.Main effect:Row 2-Row 3) |
| full model + tukey (within_cols, all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| full model + tukey (within_cols, per_row) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.B:Row 1-Row 2) |
| full model + tukey (within_rows, all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + tukey (within_rows, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.079 (mc_p.Row 4:A-C) |

By data shape: constant 238 (100.000%); dataset 3 (100.000%); extreme 220 (100.000%); heavy 218 (100.000%); missing 234 (100.000%); normal 249 (100.000%); signs 244 (100.000%); skewed 237 (100.000%); ties 230 (100.000%); tiny 217 (100.000%); unbalanced 248 (100.000%)

### anova3 (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 2×2×2, full model | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, full model + bonferroni (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.ab) |
| 2×2×2, full model + bonferroni (below), consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + bonferroni (one_factor) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×2, full model + bonferroni (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×2, full model + bonferroni (rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + bonferroni (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×2, full model + bonferroni (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, full model + bonferroni (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + dunnett (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, full model + dunnett (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, full model + dunnett (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (pct.abc) |
| 2×2×2, full model + dunnett (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B2C2) |
| 2×2×2, full model + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model + dunnett (one_factor), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×2×2, full model + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, full model + dunnett (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, full model + fdr_bh (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (f.ab) |
| 2×2×2, full model + fdr_bh (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, full model + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.a) |
| 2×2×2, full model + fdr_bh (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×2×2, full model + fdr_bh (rows_control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×2, full model + fdr_bh (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + fdr_bky (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + fdr_bky (all), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 2:B1C1-Row 2:B1C2) |
| 2×2×2, full model + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (pct.ac) |
| 2×2×2, full model + fdr_bky (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + fdr_bky (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×2, full model + fdr_bky (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, full model + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×2, full model + fdr_bky (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×2×2, full model + fdr_bky (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + fdr_bky (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.ac) |
| 2×2×2, full model + fisher (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B2C2-Row 2:B2C1) |
| 2×2×2, full model + fisher (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + fisher (below) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + fisher (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, full model + fisher (one_factor) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2:B2C1-Row 2:B2C2) |
| 2×2×2, full model + fisher (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×2, full model + fisher (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×2, full model + fisher (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×2, full model + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.a) |
| 2×2×2, full model + hochberg (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×2, full model + hochberg (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 2×2×2, full model + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×2, full model + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + hochberg (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (pct.c) |
| 2×2×2, full model + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + hochberg (rows), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×2, full model + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×2, full model + hochberg (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + hochberg (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.ab) |
| 2×2×2, full model + holm_sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, full model + holm_sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + holm_sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×2, full model + holm_sidak (one_factor), consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×2, full model + holm_sidak (rows), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + holm_sidak (rows_control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, full model + sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.b) |
| 2×2×2, full model + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.ac) |
| 2×2×2, full model + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + sidak (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, full model + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×2, full model + sidak (one_factor), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.ab) |
| 2×2×2, full model + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.028 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 2×2×2, full model + tukey (below), consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + tukey (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + tukey (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, full model + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B1C2) |
| 2×2×2, full model + tukey (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×2×2, full model + tukey (rows), consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.543 (mc_p.Row 1-Row 2) |
| 2×2×2, full model + tukey (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×2×2, full model + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×2×2, full model, consolidate b | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×2, full model, consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×2, full model, matched A | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.013 (p.ab) |
| 2×2×2, full model, matched A + bonferroni (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.009 (p.a) |
| 2×2×2, full model, matched A + bonferroni (all), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched A + bonferroni (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.ab) |
| 2×2×2, full model, matched A + bonferroni (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×2×2, full model, matched A + dunnett (rows), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched A + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×2, full model, matched A + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×2, full model, matched A + fdr_bh (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.bc) |
| 2×2×2, full model, matched A + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 2×2×2, full model, matched A + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×2, full model, matched A + fdr_bh (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.abc) |
| 2×2×2, full model, matched A + fdr_bh (one_factor), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.016 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 2×2×2, full model, matched A + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.020 (p.c) |
| 2×2×2, full model, matched A + fdr_bh (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×2×2, full model, matched A + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (sd_subject) |
| 2×2×2, full model, matched A + fdr_bky (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.016 (p.ab) |
| 2×2×2, full model, matched A + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (mc_p.Row 2-Row 1) |
| 2×2×2, full model, matched A + fisher (all), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched A + fisher (one_factor) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched A + fisher (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.abc) |
| 2×2×2, full model, matched A + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model, matched A + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.a) |
| 2×2×2, full model, matched A + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 2×2×2, full model, matched A + hochberg (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×2×2, full model, matched A + hochberg (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 2×2×2, full model, matched A + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 2×2×2, full model, matched A + holm_sidak (below), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched A + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 1:B2C2) |
| 2×2×2, full model, matched A + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×2×2, full model, matched A + holm_sidak (rows_control), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched A + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 2×2×2, full model, matched A + sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (mc_ci_lo.Row 1:B1C1-Row 2:B1C1) |
| 2×2×2, full model, matched A + sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×2, full model, matched A + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.015 (p.c) |
| 2×2×2, full model, matched A + tukey (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.019 (mc_p.Row 1:B1C1-Row 2:B1C2) |
| 2×2×2, full model, matched A + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 2×2×2, full model, matched A + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B2C1-Row 2:B2C1) |
| 2×2×2, full model, matched A + tukey (rows) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.002 (p.ac) |
| 2×2×2, full model, matched A + tukey (rows_control) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.001 (p.ac) |
| 2×2×2, full model, matched A, consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 2×2×2, full model, matched A, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.ab) |
| 2×2×2, full model, matched B | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.016 (p.b) |
| 2×2×2, full model, matched B + bonferroni (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C1-Row 2:B2C1) |
| 2×2×2, full model, matched B + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.ab) |
| 2×2×2, full model, matched B + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (p.b) |
| 2×2×2, full model, matched B + dunnett (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.bc) |
| 2×2×2, full model, matched B + dunnett (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.002 (p.ab) |
| 2×2×2, full model, matched B + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.015 (p.b) |
| 2×2×2, full model, matched B + fdr_bh (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.bc) |
| 2×2×2, full model, matched B + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×2×2, full model, matched B + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×2×2, full model, matched B + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (sd_subject) |
| 2×2×2, full model, matched B + fdr_bky (control), consolidate c | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.005 (p.abc) |
| 2×2×2, full model, matched B + fdr_bky (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×2×2, full model, matched B + fdr_bky (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×2×2, full model, matched B + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×2, full model, matched B + fisher (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.026 (mc_p.Row 2:B1C2-Row 2:B2C2) |
| 2×2×2, full model, matched B + fisher (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model, matched B + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 2×2×2, full model, matched B + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.a) |
| 2×2×2, full model, matched B + hochberg (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×2, full model, matched B + hochberg (rows), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched B + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model, matched B + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.b) |
| 2×2×2, full model, matched B + holm_sidak (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.bc) |
| 2×2×2, full model, matched B + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×2×2, full model, matched B + sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.126 (lrt_p) |
| 2×2×2, full model, matched B + sidak (one_factor) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched B + sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.019 (p.c) |
| 2×2×2, full model, matched B + sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.031 (p.b) |
| 2×2×2, full model, matched B + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.a) |
| 2×2×2, full model, matched B + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C2-Row 1:B2C2) |
| 2×2×2, full model, matched B, consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 2×2×2, full model, matched B, consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched C | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.135 (lrt_p) |
| 2×2×2, full model, matched C + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.021 (mc_ci_hi.Row 1:B1C1-Row 1:B1C2) |
| 2×2×2, full model, matched C + bonferroni (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.bc) |
| 2×2×2, full model, matched C + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×2, full model, matched C + bonferroni (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, full model, matched C + bonferroni (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.020 (p.bc) |
| 2×2×2, full model, matched C + bonferroni (rows_control), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched C + dunnett (below), consolidate c | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×2, full model, matched C + dunnett (control), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched C + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.c) |
| 2×2×2, full model, matched C + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.b) |
| 2×2×2, full model, matched C + dunnett (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 2×2×2, full model, matched C + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Row 1:B1C1-Row 2:B1C2) |
| 2×2×2, full model, matched C + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (sd_subject) |
| 2×2×2, full model, matched C + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.b) |
| 2×2×2, full model, matched C + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (mc_p.Row 1:B1C1-Row 1:B1C2) |
| 2×2×2, full model, matched C + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model, matched C + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 2×2×2, full model, matched C + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.ac) |
| 2×2×2, full model, matched C + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×2×2, full model, matched C + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 2×2×2, full model, matched C + fisher (one_factor), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched C + fisher (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×2, full model, matched C + hochberg (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.011 (p.c) |
| 2×2×2, full model, matched C + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 2×2×2, full model, matched C + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.ab) |
| 2×2×2, full model, matched C + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.048 (p.c) |
| 2×2×2, full model, matched C + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.abc) |
| 2×2×2, full model, matched C + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.015 (p.a) |
| 2×2×2, full model, matched C + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.ac) |
| 2×2×2, full model, matched C + sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.bc) |
| 2×2×2, full model, matched C + sidak (one_factor), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched C + sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×2×2, full model, matched C + tukey (all) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×2×2, full model, matched C + tukey (all), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched C + tukey (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.006 (p.bc) |
| 2×2×2, full model, matched C + tukey (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.015 (p.bc) |
| 2×2×2, full model, matched C + tukey (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.abc) |
| 2×2×2, full model, matched C + tukey (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.015 (mc_p.Row 1:B1C1-Row 1:B1C2) |
| 2×2×2, full model, matched C + tukey (one_factor) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 2×2×2, full model, matched C, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.abc) |
| 2×2×2, full model, matched C, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects + bonferroni (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2:B1C1-Row 2:B1C2) |
| 2×2×2, main effects + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×2×2, main effects + bonferroni (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, main effects + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.a) |
| 2×2×2, main effects + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects + fdr_bh (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 2:B2C2) |
| 2×2×2, main effects + fdr_bh (all), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + fdr_bh (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + fdr_bh (one_factor), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, main effects + fdr_bh (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C1-Row 2:B2C1) |
| 2×2×2, main effects + fdr_bh (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (f.a) |
| 2×2×2, main effects + fdr_bky (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, main effects + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 2×2×2, main effects + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B2C2) |
| 2×2×2, main effects + fdr_bky (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + fdr_bky (rows_control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_ci_lo.Row 1:B2C1-Row 2:B1C2) |
| 2×2×2, main effects + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 1:B1C2) |
| 2×2×2, main effects + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, main effects + fisher (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (pct.b) |
| 2×2×2, main effects + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, main effects + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + hochberg (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + hochberg (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C1-Row 2:B2C1) |
| 2×2×2, main effects + hochberg (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects + hochberg (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, main effects + holm_sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects + holm_sidak (one_factor), consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 2×2×2, main effects + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.b) |
| 2×2×2, main effects + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + sidak (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2:B2C1-Row 2:B2C2) |
| 2×2×2, main effects + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects + sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 1:B2C2) |
| 2×2×2, main effects + sidak (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects + sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×2×2, main effects + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×2×2, main effects + sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.c) |
| 2×2×2, main effects + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, main effects + tukey (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.b) |
| 2×2×2, main effects + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.173 (mc_p.Row 2-Row 1) |
| 2×2×2, main effects, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, main effects, consolidate c | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects, matched A | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (p.b) |
| 2×2×2, main effects, matched A + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 2×2×2, main effects, matched A + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.b) |
| 2×2×2, main effects, matched A + dunnett (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (mc_p.Row 1-Row 2) |
| 2×2×2, main effects, matched A + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×2×2, main effects, matched A + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C1-Row 2:B2C2) |
| 2×2×2, main effects, matched A + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×2×2, main effects, matched A + fisher (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.006 (sd_subject) |
| 2×2×2, main effects, matched A + hochberg (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 2×2×2, main effects, matched A + hochberg (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects, matched A + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×2×2, main effects, matched A + holm_sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C1-Row 2:B2C2) |
| 2×2×2, main effects, matched A + holm_sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (sd_subject) |
| 2×2×2, main effects, matched A + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (mc_p.Row 2-Row 1) |
| 2×2×2, main effects, matched A + sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 2×2×2, main effects, matched A + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects, matched A + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×2×2, main effects, matched A + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 1) |
| 2×2×2, main effects, matched A, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 2×2×2, main effects, matched A, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.a) |
| 2×2×2, main effects, matched B | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.067 (lrt_p) |
| 2×2×2, main effects, matched B + bonferroni (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.a) |
| 2×2×2, main effects, matched B + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×2×2, main effects, matched B + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.a) |
| 2×2×2, main effects, matched B + dunnett (rows_control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.017 (mc_p.Row 2-Row 1) |
| 2×2×2, main effects, matched B + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×2, main effects, matched B + fdr_bky (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.b) |
| 2×2×2, main effects, matched B + fisher (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 2×2×2, main effects, matched B + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.b) |
| 2×2×2, main effects, matched B + hochberg (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects, matched B + hochberg (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (sd_subject) |
| 2×2×2, main effects, matched B + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×2×2, main effects, matched B + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (sd_subject) |
| 2×2×2, main effects, matched B + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (f.c) |
| 2×2×2, main effects, matched B + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×2, main effects, matched B + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.048 (lrt_p) |
| 2×2×2, main effects, matched B + sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×2×2, main effects, matched B + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (sd_subject) |
| 2×2×2, main effects, matched B + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×2×2, main effects, matched B + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1-Row 2) |
| 2×2×2, main effects, matched B + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (p.c) |
| 2×2×2, main effects, matched B + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×2, main effects, matched B, consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.009 (p.c) |
| 2×2×2, main effects, matched B, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.b) |
| 2×2×2, main effects, matched C | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.014 (p.c) |
| 2×2×2, main effects, matched C + bonferroni (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 2×2×2, main effects, matched C + dunnett (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects, matched C + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 2×2×2, main effects, matched C + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects, matched C + fdr_bh (all) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, main effects, matched C + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects, matched C + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 2×2×2, main effects, matched C + fdr_bh (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 2×2×2, main effects, matched C + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects, matched C + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (p.c) |
| 2×2×2, main effects, matched C + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects, matched C + fisher (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.027 (p.b) |
| 2×2×2, main effects, matched C + fisher (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 2×2×2, main effects, matched C + fisher (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×2×2, main effects, matched C + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×2, main effects, matched C + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×2×2, main effects, matched C + holm_sidak (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 2×2×2, main effects, matched C + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects, matched C + tukey (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.009 (p.b) |
| 2×2×2, main effects, matched C + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.c) |
| 2×2×2, main effects, matched C, consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.017 (p.a) |
| 2×2×2, main effects, matched C, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×2×3, full model | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, full model + bonferroni (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×3, full model + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 2:B2C1) |
| 2×2×3, full model + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×3, full model + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×3, full model + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + bonferroni (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×3, full model + dunnett (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.025 (mc_p.Row 1:B1C1-Row 2:B2C3) |
| 2×2×3, full model + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×2×3, full model + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 2×2×3, full model + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×3, full model + fdr_bh (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×3, full model + fdr_bh (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + fdr_bky (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×3, full model + fdr_bky (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C1-Row 2:B1C2) |
| 2×2×3, full model + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, full model + fdr_bky (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1:B2C2-Row 1:B2C3) |
| 2×2×3, full model + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×3, full model + fisher (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + fisher (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 2:B1C2) |
| 2×2×3, full model + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×2×3, full model + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2:B1C1-Row 2:B2C1) |
| 2×2×3, full model + fisher (one_factor), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×3, full model + fisher (rows), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + fisher (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model + fisher (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×3, full model + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×3, full model + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×3, full model + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.ac) |
| 2×2×3, full model + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B2C2) |
| 2×2×3, full model + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×3, full model + holm_sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, full model + sidak (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C3) |
| 2×2×3, full model + sidak (control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×3, full model + sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 2×2×3, full model + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×3, full model + sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, full model + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (pct.b) |
| 2×2×3, full model + tukey (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×3, full model + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, full model + tukey (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×3, full model + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×3, full model + tukey (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.007 (mc_p.Row 1-Row 2) |
| 2×2×3, full model + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.ab) |
| 2×2×3, full model, consolidate b | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model, consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model, matched A + bonferroni (one_factor) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×3, full model, matched A + dunnett (all) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×3, full model, matched A + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.ac) |
| 2×2×3, full model, matched A + dunnett (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.014 (p.c) |
| 2×2×3, full model, matched A + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×3, full model, matched A + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.abc) |
| 2×2×3, full model, matched A + fdr_bky (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.a) |
| 2×2×3, full model, matched A + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×3, full model, matched A + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.a) |
| 2×2×3, full model, matched A + fisher (rows_control), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×3, full model, matched A + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model, matched A + holm_sidak (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.025 (p.ac) |
| 2×2×3, full model, matched A + holm_sidak (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.010 (p.c) |
| 2×2×3, full model, matched A + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.ab) |
| 2×2×3, full model, matched A + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 2×2×3, full model, matched A + sidak (control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.004 (p.b) |
| 2×2×3, full model, matched A + tukey (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.015 (p.a) |
| 2×2×3, full model, matched A + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.063 (mc_p.Row 1:B1C1-Row 2:B2C2) |
| 2×2×3, full model, matched A + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 2×2×3, full model, matched A + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.ac) |
| 2×2×3, full model, matched A + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×2×3, full model, matched A, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model, matched A, consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×3, full model, matched B | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.006 (p.ab) |
| 2×2×3, full model, matched B + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.ac) |
| 2×2×3, full model, matched B + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×3, full model, matched B + dunnett (rows), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×3, full model, matched B + dunnett (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.c) |
| 2×2×3, full model, matched B + fdr_bh (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 2×2×3, full model, matched B + fdr_bh (rows), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×3, full model, matched B + fdr_bky (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.269 (lrt_p) |
| 2×2×3, full model, matched B + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.b) |
| 2×2×3, full model, matched B + fdr_bky (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Row 2-Row 1) |
| 2×2×3, full model, matched B + fisher (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×3, full model, matched B + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×2×3, full model, matched B + hochberg (one_factor), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×3, full model, matched B + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×2×3, full model, matched B + holm_sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.ab) |
| 2×2×3, full model, matched B + sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.b) |
| 2×2×3, full model, matched B + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×3, full model, matched B + sidak (rows), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×3, full model, matched B + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.012 (mc_p.Row 1:B1C1-Row 2:B2C1) |
| 2×2×3, full model, matched B + tukey (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.abc) |
| 2×2×3, full model, matched B + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (f.ab) |
| 2×2×3, full model, matched C | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 2×2×3, full model, matched C + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.012 (p.ac) |
| 2×2×3, full model, matched C + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 2×2×3, full model, matched C + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×3, full model, matched C + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (sd_subject) |
| 2×2×3, full model, matched C + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×2×3, full model, matched C + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.a) |
| 2×2×3, full model, matched C + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.a) |
| 2×2×3, full model, matched C + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 2×2×3, full model, matched C + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 2×2×3, full model, matched C + fdr_bky (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.922 (mc_p.Row 1:B2C3-Row 2:B2C3) |
| 2×2×3, full model, matched C + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.ac) |
| 2×2×3, full model, matched C + hochberg (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.a) |
| 2×2×3, full model, matched C + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.ac) |
| 2×2×3, full model, matched C + hochberg (one_factor), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.013 (p.c) |
| 2×2×3, full model, matched C + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×2×3, full model, matched C + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.028 (p.c) |
| 2×2×3, full model, matched C + tukey (all) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×3, full model, matched C + tukey (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 2×2×3, full model, matched C + tukey (control) | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×2×3, full model, matched C + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.c) |
| 2×2×3, full model, matched C + tukey (rows) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×3, full model, matched C + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.c) |
| 2×2×3, full model, matched C, consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.026 (p.c) |
| 2×2×3, full model, matched C, consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.027 (p.c) |
| 2×2×3, main effects | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (f.b) |
| 2×2×3, main effects + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, main effects + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B1C1) |
| 2×2×3, main effects + bonferroni (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B2C3-Row 2:B2C3) |
| 2×2×3, main effects + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (pct.a) |
| 2×2×3, main effects + dunnett (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×3, main effects + dunnett (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 1) |
| 2×2×3, main effects + fdr_bh (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×3, main effects + fdr_bh (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects + fdr_bh (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, main effects + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects + fdr_bky (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, main effects + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×2×3, main effects + fisher (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×3, main effects + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×3, main effects + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects + hochberg (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + hochberg (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C3-Row 2:B1C3) |
| 2×2×3, main effects + holm_sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + holm_sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, main effects + tukey (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.578 (mc_p.Row 2:B2C1-Row 2:B2C2) |
| 2×2×3, main effects + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, main effects + tukey (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×3, main effects, matched A | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×2×3, main effects, matched A + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×2×3, main effects, matched A + fdr_bh (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 2×2×3, main effects, matched A + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (mc_p.Row 1:B1C1-Row 2:B1C3) |
| 2×2×3, main effects, matched A + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, main effects, matched A + hochberg (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.010 (p.c) |
| 2×2×3, main effects, matched A + holm_sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, main effects, matched A + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 2×2×3, main effects, matched A + tukey (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×2×3, main effects, matched B | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.c) |
| 2×2×3, main effects, matched B + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.c) |
| 2×2×3, main effects, matched B + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 2:B1C3-Row 2:B2C3) |
| 2×2×3, main effects, matched B + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (mc_p.Row 1:B1C1-Row 1:B2C2) |
| 2×2×3, main effects, matched B + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects, matched B + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.b) |
| 2×2×3, main effects, matched B + hochberg (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×2×3, main effects, matched B + hochberg (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.a) |
| 2×2×3, main effects, matched B + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 2×2×3, main effects, matched B + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.b) |
| 2×2×3, main effects, matched B + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.b) |
| 2×2×3, main effects, matched B + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.b) |
| 2×2×3, main effects, matched B + tukey (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×2×3, main effects, matched B, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 2×2×3, main effects, matched C + bonferroni (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C2-Row 2:B1C3) |
| 2×2×3, main effects, matched C + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×2×3, main effects, matched C + dunnett (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.025 (p.c) |
| 2×2×3, main effects, matched C + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.014 (mc_p.Row 2:B1C3-Row 2:B2C3) |
| 2×2×3, main effects, matched C + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.a) |
| 2×2×3, main effects, matched C + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.029 (p.c) |
| 2×3×2, full model | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + bonferroni (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + bonferroni (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.b) |
| 2×3×2, full model + bonferroni (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×3×2, full model + bonferroni (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + bonferroni (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, full model + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C2-Row 1:B2C2) |
| 2×3×2, full model + bonferroni (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×3×2, full model + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model + bonferroni (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, full model + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×3×2, full model + dunnett (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, full model + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×3×2, full model + dunnett (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×3×2, full model + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B2C2) |
| 2×3×2, full model + dunnett (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, full model + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×3×2, full model + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×3×2, full model + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×3×2, full model + dunnett (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B3C1-Row 2:B3C2) |
| 2×3×2, full model + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B3C2) |
| 2×3×2, full model + fdr_bh (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, full model + fdr_bh (one_factor), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (f.ac) |
| 2×3×2, full model + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, full model + fdr_bh (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×3×2, full model + fdr_bky (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×3×2, full model + fdr_bky (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×3×2, full model + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + fdr_bky (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, full model + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model + fdr_bky (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×3×2, full model + fisher (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, full model + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, full model + fisher (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 2:B2C1) |
| 2×3×2, full model + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×3×2, full model + fisher (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.c) |
| 2×3×2, full model + fisher (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, full model + fisher (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model + fisher (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + hochberg (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×3×2, full model + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, full model + hochberg (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×3×2, full model + hochberg (rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (f.ac) |
| 2×3×2, full model + hochberg (rows), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, full model + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×3×2, full model + hochberg (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×3×2, full model + holm_sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, full model + holm_sidak (below), consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, full model + holm_sidak (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B2C1) |
| 2×3×2, full model + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + holm_sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×3×2, full model + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model + holm_sidak (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×3×2, full model + holm_sidak (rows_control), consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, full model + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×3×2, full model + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model + sidak (below), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model + sidak (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + sidak (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×3×2, full model + sidak (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×3×2, full model + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.c) |
| 2×3×2, full model + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model + tukey (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.023 (mc_p.Row 1:B3C1-Row 1:B3C2) |
| 2×3×2, full model + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×3×2, full model + tukey (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.423 (mc_p.Row 2-Row 1) |
| 2×3×2, full model, consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×3×2, full model, consolidate c | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model, matched A | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 2×3×2, full model, matched A + bonferroni (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.a) |
| 2×3×2, full model, matched A + bonferroni (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.b) |
| 2×3×2, full model, matched A + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 2×3×2, full model, matched A + bonferroni (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model, matched A + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (sd_subject) |
| 2×3×2, full model, matched A + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 2×3×2, full model, matched A + dunnett (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.Row 1-Row 2) |
| 2×3×2, full model, matched A + dunnett (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, full model, matched A + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C1-Row 2:B2C2) |
| 2×3×2, full model, matched A + fdr_bh (control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.006 (p.a) |
| 2×3×2, full model, matched A + fdr_bh (rows) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched A + fdr_bh (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (p.c) |
| 2×3×2, full model, matched A + fdr_bh (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (p.a) |
| 2×3×2, full model, matched A + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model, matched A + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B3C2-Row 2:B3C2) |
| 2×3×2, full model, matched A + fdr_bky (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 2×3×2, full model, matched A + fdr_bky (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×3×2, full model, matched A + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 2×3×2, full model, matched A + fisher (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.bc) |
| 2×3×2, full model, matched A + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model, matched A + hochberg (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.a) |
| 2×3×2, full model, matched A + hochberg (below), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched A + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.a) |
| 2×3×2, full model, matched A + hochberg (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.abc) |
| 2×3×2, full model, matched A + hochberg (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.027 (p.a) |
| 2×3×2, full model, matched A + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×3×2, full model, matched A + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.abc) |
| 2×3×2, full model, matched A + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.b) |
| 2×3×2, full model, matched A + hochberg (rows_control), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched A + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.019 (p.a) |
| 2×3×2, full model, matched A + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B3C1) |
| 2×3×2, full model, matched A + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.ac) |
| 2×3×2, full model, matched A + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.bc) |
| 2×3×2, full model, matched A + sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.019 (p.a) |
| 2×3×2, full model, matched A + sidak (one_factor), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model, matched A + sidak (rows_control), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched A + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model, matched A + tukey (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.015 (p.ab) |
| 2×3×2, full model, matched A + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model, matched A, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×3×2, full model, matched B | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 2×3×2, full model, matched B + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 2×3×2, full model, matched B + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.ac) |
| 2×3×2, full model, matched B + bonferroni (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, full model, matched B + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (sd_subject) |
| 2×3×2, full model, matched B + bonferroni (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.ac) |
| 2×3×2, full model, matched B + dunnett (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 2×3×2, full model, matched B + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.b) |
| 2×3×2, full model, matched B + fdr_bky (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.016 (p.a) |
| 2×3×2, full model, matched B + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.ac) |
| 2×3×2, full model, matched B + fdr_bky (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.ac) |
| 2×3×2, full model, matched B + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.ab) |
| 2×3×2, full model, matched B + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, full model, matched B + hochberg (all), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched B + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (sd_subject) |
| 2×3×2, full model, matched B + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 2×3×2, full model, matched B + hochberg (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.a) |
| 2×3×2, full model, matched B + hochberg (rows_control) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×3×2, full model, matched B + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (sd_subject) |
| 2×3×2, full model, matched B + holm_sidak (one_factor) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched B + holm_sidak (one_factor), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 2×3×2, full model, matched B + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 2×3×2, full model, matched B + holm_sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (f.bc) |
| 2×3×2, full model, matched B + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.abc) |
| 2×3×2, full model, matched B + sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (sd_subject) |
| 2×3×2, full model, matched B + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B3C1-Row 2:B3C1) |
| 2×3×2, full model, matched B + tukey (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 2×3×2, full model, matched B + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.049 (p.b) |
| 2×3×2, full model, matched B + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.190 (lrt_p) |
| 2×3×2, full model, matched B + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.016 (p.b) |
| 2×3×2, full model, matched B, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.018 (p.b) |
| 2×3×2, full model, matched C | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.a) |
| 2×3×2, full model, matched C + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×3×2, full model, matched C + bonferroni (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×3×2, full model, matched C + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model, matched C + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 2×3×2, full model, matched C + dunnett (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model, matched C + dunnett (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model, matched C + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 2×3×2, full model, matched C + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 2×3×2, full model, matched C + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model, matched C + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×3×2, full model, matched C + fdr_bky (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 2×3×2, full model, matched C + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.067 (lrt_p) |
| 2×3×2, full model, matched C + fdr_bky (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, full model, matched C + fisher (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×3×2, full model, matched C + fisher (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.b) |
| 2×3×2, full model, matched C + fisher (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×3×2, full model, matched C + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.c) |
| 2×3×2, full model, matched C + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.b) |
| 2×3×2, full model, matched C + hochberg (one_factor), consolidate c | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×3×2, full model, matched C + hochberg (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.009 (p.bc) |
| 2×3×2, full model, matched C + holm_sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 2×3×2, full model, matched C + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.018 (p.c) |
| 2×3×2, full model, matched C + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (sd_subject) |
| 2×3×2, full model, matched C + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.bc) |
| 2×3×2, full model, matched C + sidak (all), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched C + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model, matched C + sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.b) |
| 2×3×2, full model, matched C + sidak (control), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched C + sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×3×2, full model, matched C + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.012 (p.bc) |
| 2×3×2, full model, matched C + tukey (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B1C2) |
| 2×3×2, full model, matched C + tukey (one_factor), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched C + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×3×2, full model, matched C, consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.017 (p.c) |
| 2×3×2, main effects | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects + bonferroni (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2:B1C1-Row 2:B2C2) |
| 2×3×2, main effects + bonferroni (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 1:B3C2) |
| 2×3×2, main effects + bonferroni (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 2×3×2, main effects + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×3×2, main effects + bonferroni (rows), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1-Row 2) |
| 2×3×2, main effects + bonferroni (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 1) |
| 2×3×2, main effects + dunnett (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×3×2, main effects + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects + dunnett (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, main effects + dunnett (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 1:B3C1) |
| 2×3×2, main effects + dunnett (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B1C1) |
| 2×3×2, main effects + dunnett (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.007 (mc_p.Row 2-Row 1) |
| 2×3×2, main effects + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, main effects + fdr_bh (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B3C2-Row 2:B1C1) |
| 2×3×2, main effects + fdr_bh (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C2) |
| 2×3×2, main effects + fdr_bh (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 1:B2C2) |
| 2×3×2, main effects + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×3×2, main effects + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 2×3×2, main effects + fdr_bky (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects + fdr_bky (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B2C2) |
| 2×3×2, main effects + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C2-Row 2:B3C2) |
| 2×3×2, main effects + fdr_bky (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, main effects + fdr_bky (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×3×2, main effects + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 1:B3C1) |
| 2×3×2, main effects + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B2C2-Row 2:B2C2) |
| 2×3×2, main effects + fisher (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1-Row 2) |
| 2×3×2, main effects + hochberg (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, main effects + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects + hochberg (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, main effects + hochberg (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects + hochberg (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, main effects + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×3×2, main effects + holm_sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, main effects + sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ss.c) |
| 2×3×2, main effects + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B3C1-Row 2:B3C1) |
| 2×3×2, main effects + sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, main effects + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.b) |
| 2×3×2, main effects + tukey (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 2:B1C2) |
| 2×3×2, main effects + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.b) |
| 2×3×2, main effects + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, main effects, consolidate b | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, main effects, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects, matched A + bonferroni (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×3×2, main effects, matched A + bonferroni (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×3×2, main effects, matched A + bonferroni (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 2×3×2, main effects, matched A + fdr_bh (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.b) |
| 2×3×2, main effects, matched A + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.a) |
| 2×3×2, main effects, matched A + fdr_bh (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 2×3×2, main effects, matched A + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.012 (mc_p.Row 1:B3C2-Row 2:B3C2) |
| 2×3×2, main effects, matched A + fdr_bky (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (mc_p.Row 1:B3C2-Row 2:B3C2) |
| 2×3×2, main effects, matched A + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 2×3×2, main effects, matched A + fisher (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 2×3×2, main effects, matched A + hochberg (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (mc_p.Row 2:B2C1-Row 2:B3C2) |
| 2×3×2, main effects, matched A + hochberg (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.016 (p.a) |
| 2×3×2, main effects, matched A + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.027 (p.a) |
| 2×3×2, main effects, matched A + sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 2×3×2, main effects, matched A, consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.172 (p.b) |
| 2×3×2, main effects, matched B | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×3×2, main effects, matched B + bonferroni (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.012 (mc_p.Row 1:B1C1-Row 2:B3C2) |
| 2×3×2, main effects, matched B + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects, matched B + dunnett (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects, matched B + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects, matched B + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (sd_subject) |
| 2×3×2, main effects, matched B + fdr_bky (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 2×3×2, main effects, matched B + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 2:B2C1-Row 2:B1C2) |
| 2×3×2, main effects, matched B + fisher (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.095 (lrt_p) |
| 2×3×2, main effects, matched B + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects, matched B + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects, matched B + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (sd_subject) |
| 2×3×2, main effects, matched B + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 2×3×2, main effects, matched B + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects, matched B + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects, matched B + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (sd_subject) |
| 2×3×2, main effects, matched B + sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 2×3×2, main effects, matched B + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B3C1-Row 2:B3C2) |
| 2×3×2, main effects, matched B + tukey (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×3×2, main effects, matched B, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.b) |
| 2×3×2, main effects, matched C | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 2×3×2, main effects, matched C + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (mc_p.Row 1:B3C2-Row 2:B2C2) |
| 2×3×2, main effects, matched C + fdr_bh (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 2×3×2, main effects, matched C + fdr_bh (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.045 (p.a) |
| 2×3×2, main effects, matched C + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects, matched C + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×3×2, main effects, matched C + fdr_bky (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×3×2, main effects, matched C + fisher (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B3C1-Row 2:B3C2) |
| 2×3×2, main effects, matched C + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 2×3×2, main effects, matched C + holm_sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×3×2, main effects, matched C + holm_sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.019 (p.a) |
| 2×3×2, main effects, matched C + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects, matched C + sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects, matched C, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 3×2×2, full model | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×2, full model + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2:B2C1-Row 3:B2C2) |
| 3×2×2, full model + bonferroni (below) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 3×2×2, full model + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, full model + bonferroni (control), consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, full model + bonferroni (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, full model + bonferroni (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×2, full model + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 3) |
| 3×2×2, full model + bonferroni (rows_control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, full model + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×2, full model + dunnett (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×2, full model + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (pct.bc) |
| 3×2×2, full model + dunnett (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.146 (mc_p.Row 1:B1C1-Row 3:B2C1) |
| 3×2×2, full model + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model + dunnett (one_factor), consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, full model + dunnett (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 3×2×2, full model + dunnett (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 3) |
| 3×2×2, full model + dunnett (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 3) |
| 3×2×2, full model + fdr_bh (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, full model + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, full model + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model + fdr_bky (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 3×2×2, full model + fdr_bky (rows_control), consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.126 (mc_p.Row 2-Row 1) |
| 3×2×2, full model + fisher (all), consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, full model + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, full model + fisher (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 3×2×2, full model + fisher (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 3:B1C2) |
| 3×2×2, full model + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B1C1) |
| 3×2×2, full model + fisher (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2:B1C1-Row 2:B2C1) |
| 3×2×2, full model + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, full model + fisher (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 3) |
| 3×2×2, full model + hochberg (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, full model + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×2, full model + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×2, full model + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.c) |
| 3×2×2, full model + hochberg (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×2, full model + hochberg (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, full model + hochberg (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×2, full model + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 2:B2C1) |
| 3×2×2, full model + holm_sidak (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 3×2×2, full model + holm_sidak (control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×2×2, full model + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×2, full model + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B1C2) |
| 3×2×2, full model + sidak (control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×2, full model + sidak (one_factor) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model + sidak (one_factor), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model + sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.ac) |
| 3×2×2, full model + sidak (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.193 (mc_p.Row 1-Row 3) |
| 3×2×2, full model + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.ac) |
| 3×2×2, full model + tukey (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.146 (mc_p.Row 2:B1C1-Row 3:B2C2) |
| 3×2×2, full model + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model + tukey (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×2, full model + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.258 (mc_p.Row 2:B2C2-Row 3:B2C2) |
| 3×2×2, full model + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 3×2×2, full model + tukey (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×2, full model + tukey (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.588 (mc_p.Row 2-Row 3) |
| 3×2×2, full model + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×2, full model, consolidate b | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model, consolidate c | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (f.c) |
| 3×2×2, full model, matched A | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.020 (p.a) |
| 3×2×2, full model, matched A + bonferroni (control) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×2×2, full model, matched A + dunnett (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.a) |
| 3×2×2, full model, matched A + dunnett (one_factor), consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 2:B1C1-Row 3:B1C1) |
| 3×2×2, full model, matched A + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×2×2, full model, matched A + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (sd_subject) |
| 3×2×2, full model, matched A + fdr_bh (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 3×2×2, full model, matched A + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.b) |
| 3×2×2, full model, matched A + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 3×2×2, full model, matched A + fdr_bky (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.018 (p.a) |
| 3×2×2, full model, matched A + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.023 (p.a) |
| 3×2×2, full model, matched A + fisher (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model, matched A + fisher (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.047 (p.a) |
| 3×2×2, full model, matched A + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model, matched A + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.029 (p.a) |
| 3×2×2, full model, matched A + hochberg (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 3×2×2, full model, matched A + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.018 (p.a) |
| 3×2×2, full model, matched A + hochberg (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.c) |
| 3×2×2, full model, matched A + hochberg (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (mc_p.Row 2-Row 1) |
| 3×2×2, full model, matched A + holm_sidak (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model, matched A + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model, matched A + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×2, full model, matched A + sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.015 (p.a) |
| 3×2×2, full model, matched A + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_diff.Row 1:B2C2-Row 2:B2C2) |
| 3×2×2, full model, matched A + sidak (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.007 (p.bc) |
| 3×2×2, full model, matched A + sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×2, full model, matched A + sidak (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.006 (p.bc) |
| 3×2×2, full model, matched A + sidak (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 3×2×2, full model, matched A + sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 3×2×2, full model, matched A + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (mc_p.Row 2-Row 1) |
| 3×2×2, full model, matched A + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×2, full model, matched A + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 3×2×2, full model, matched A + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×2×2, full model, matched A + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 3×2×2, full model, matched A, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.ab) |
| 3×2×2, full model, matched A, consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 3×2×2, full model, matched B | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model, matched B + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×2×2, full model, matched B + bonferroni (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.b) |
| 3×2×2, full model, matched B + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.abc) |
| 3×2×2, full model, matched B + dunnett (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.285 (lrt_p) |
| 3×2×2, full model, matched B + dunnett (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.ab) |
| 3×2×2, full model, matched B + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.706 (mc_p.Row 2:B2C2-Row 3:B2C1) |
| 3×2×2, full model, matched B + fdr_bky (below), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×2×2, full model, matched B + fdr_bky (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.009 (p.bc) |
| 3×2×2, full model, matched B + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×2×2, full model, matched B + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 3×2×2, full model, matched B + fisher (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.ab) |
| 3×2×2, full model, matched B + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.019 (mc_p.Row 2-Row 1) |
| 3×2×2, full model, matched B + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 3×2×2, full model, matched B + hochberg (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.ab) |
| 3×2×2, full model, matched B + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 3×2×2, full model, matched B + holm_sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.006 (p.a) |
| 3×2×2, full model, matched B + holm_sidak (all), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 3×2×2, full model, matched B + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.ab) |
| 3×2×2, full model, matched B + holm_sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.b) |
| 3×2×2, full model, matched B + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.ab) |
| 3×2×2, full model, matched B + holm_sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.015 (mc_p.Row 1:B1C1-Row 1:B2C1) |
| 3×2×2, full model, matched B + sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.c) |
| 3×2×2, full model, matched B + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.b) |
| 3×2×2, full model, matched B + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.014 (p.ab) |
| 3×2×2, full model, matched B + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.a) |
| 3×2×2, full model, matched B + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.036 (p.b) |
| 3×2×2, full model, matched B + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.abc) |
| 3×2×2, full model, matched B + tukey (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.ac) |
| 3×2×2, full model, matched B + tukey (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (sd_subject) |
| 3×2×2, full model, matched B, consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.095 (lrt_p) |
| 3×2×2, full model, matched B, consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.095 (lrt_p) |
| 3×2×2, full model, matched C | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.005 (p.ac) |
| 3×2×2, full model, matched C + bonferroni (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 3×2×2, full model, matched C + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model, matched C + bonferroni (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model, matched C + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 3×2×2, full model, matched C + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.015 (p.a) |
| 3×2×2, full model, matched C + dunnett (all), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.020 (p.ac) |
| 3×2×2, full model, matched C + dunnett (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.ac) |
| 3×2×2, full model, matched C + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 3×2×2, full model, matched C + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Row 2-Row 1) |
| 3×2×2, full model, matched C + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B2C1-Row 3:B1C2) |
| 3×2×2, full model, matched C + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.016 (p.a) |
| 3×2×2, full model, matched C + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model, matched C + fdr_bh (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 3×2×2, full model, matched C + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.985 (mc_p.Row 1:B2C2-Row 3:B1C2) |
| 3×2×2, full model, matched C + fdr_bky (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 3×2×2, full model, matched C + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.b) |
| 3×2×2, full model, matched C + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.016 (p.a) |
| 3×2×2, full model, matched C + fdr_bky (rows), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×2×2, full model, matched C + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.ac) |
| 3×2×2, full model, matched C + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.ac) |
| 3×2×2, full model, matched C + fisher (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.c) |
| 3×2×2, full model, matched C + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×2, full model, matched C + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.014 (p.a) |
| 3×2×2, full model, matched C + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.016 (p.c) |
| 3×2×2, full model, matched C + hochberg (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 3×2×2, full model, matched C + hochberg (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (mc_p.Row 1:B2C1-Row 1:B2C2) |
| 3×2×2, full model, matched C + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.c) |
| 3×2×2, full model, matched C + hochberg (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.b) |
| 3×2×2, full model, matched C + holm_sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.012 (p.a) |
| 3×2×2, full model, matched C + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×2×2, full model, matched C + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.abc) |
| 3×2×2, full model, matched C + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.017 (p.a) |
| 3×2×2, full model, matched C + sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.c) |
| 3×2×2, full model, matched C + tukey (all), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×2×2, full model, matched C + tukey (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.012 (mc_p.Row 2:B2C1-Row 2:B1C2) |
| 3×2×2, full model, matched C + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.012 (mc_p.Row 1:B1C1-Row 3:B2C1) |
| 3×2×2, full model, matched C + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.abc) |
| 3×2×2, full model, matched C + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.ac) |
| 3×2×2, full model, matched C + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (mc_p.Row 2-Row 3) |
| 3×2×2, full model, matched C, consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.076 (p.c) |
| 3×2×2, full model, matched C, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 3×2×2, main effects | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects + bonferroni (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 3:B2C2) |
| 3×2×2, main effects + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects + bonferroni (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.b) |
| 3×2×2, main effects + dunnett (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, main effects + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 3:B2C1) |
| 3×2×2, main effects + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + dunnett (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C1-Row 2:B2C2) |
| 3×2×2, main effects + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 3:B2C1) |
| 3×2×2, main effects + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, main effects + fdr_bh (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 3) |
| 3×2×2, main effects + fdr_bh (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, main effects + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.023 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 3×2×2, main effects + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B2C1-Row 3:B2C2) |
| 3×2×2, main effects + fdr_bky (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, main effects + fdr_bky (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 3:B1C2) |
| 3×2×2, main effects + fisher (rows_control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (f.c) |
| 3×2×2, main effects + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2-Row 1) |
| 3×2×2, main effects + hochberg (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, main effects + hochberg (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B1C1-Row 3:B1C2) |
| 3×2×2, main effects + holm_sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 3) |
| 3×2×2, main effects + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + holm_sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, main effects + sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B2C2) |
| 3×2×2, main effects + sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 3:B1C2-Row 3:B2C2) |
| 3×2×2, main effects + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + sidak (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects + tukey (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1-Row 2) |
| 3×2×2, main effects + tukey (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects, consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, main effects, matched A | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.037 (p.a) |
| 3×2×2, main effects, matched A + bonferroni (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.c) |
| 3×2×2, main effects, matched A + bonferroni (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.007 (mc_p.Row 1:B2C2-Row 3:B2C2) |
| 3×2×2, main effects, matched A + dunnett (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 3×2×2, main effects, matched A + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.Row 1:B1C1-Row 3:B1C1) |
| 3×2×2, main effects, matched A + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects, matched A + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 3×2×2, main effects, matched A + fdr_bh (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.015 (p.a) |
| 3×2×2, main effects, matched A + fdr_bky (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 3×2×2, main effects, matched A + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.Row 2-Row 1) |
| 3×2×2, main effects, matched A + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B1C1) |
| 3×2×2, main effects, matched A + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×2, main effects, matched A + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.a) |
| 3×2×2, main effects, matched A + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.014 (p.a) |
| 3×2×2, main effects, matched B | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 3×2×2, main effects, matched B + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects, matched B + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 3×2×2, main effects, matched B + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects, matched B + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects, matched B + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects, matched B + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects, matched B + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×2×2, main effects, matched B + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 3×2×2, main effects, matched B + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 3×2×2, main effects, matched B + fdr_bky (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.b) |
| 3×2×2, main effects, matched B + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1:B1C1-Row 3:B2C2) |
| 3×2×2, main effects, matched B + fisher (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (mc_p.Row 3:B1C2-Row 3:B2C2) |
| 3×2×2, main effects, matched B + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.095 (lrt_p) |
| 3×2×2, main effects, matched B + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×2×2, main effects, matched B + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 3×2×2, main effects, matched B + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (sd_subject) |
| 3×2×2, main effects, matched B + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.a) |
| 3×2×2, main effects, matched B + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 3×2×2, main effects, matched B + sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.a) |
| 3×2×2, main effects, matched B + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 3×2×2, main effects, matched B, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 3×2×2, main effects, matched B, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.b) |
| 3×2×2, main effects, matched C | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.024 (p.c) |
| 3×2×2, main effects, matched C + dunnett (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects, matched C + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 3×2×2, main effects, matched C + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 3×2×2, main effects, matched C + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects, matched C + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 3×2×2, main effects, matched C + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1:B1C1-Row 1:B1C2) |
| 3×2×2, main effects, matched C + fisher (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 3:B2C1-Row 3:B2C2) |
| 3×2×2, main effects, matched C + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.135 (lrt_p) |
| 3×2×2, main effects, matched C + holm_sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 3:B2C1) |
| 3×2×2, main effects, matched C + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 3×2×2, main effects, matched C + sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.014 (p.a) |
| 3×2×2, main effects, matched C + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.a) |
| 3×2×2, main effects, matched C, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×3, full model + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2:B2C3-Row 3:B2C2) |
| 3×2×3, full model + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 3×2×3, full model + bonferroni (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×3, full model + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×3, full model + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 3) |
| 3×2×3, full model + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×3, full model + dunnett (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B1C2) |
| 3×2×3, full model + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model + dunnett (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×3, full model + fdr_bh (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 3×2×3, full model + fdr_bh (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×3, full model + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Row 1:B2C2-Row 3:B1C3) |
| 3×2×3, full model + fdr_bky (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C2-Row 3:B1C2) |
| 3×2×3, full model + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 3×2×3, full model + fdr_bky (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×3, full model + fdr_bky (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 3×2×3, full model + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model + fdr_bky (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 3×2×3, full model + fdr_bky (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×2×3, full model + fdr_bky (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.b) |
| 3×2×3, full model + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B1C3) |
| 3×2×3, full model + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×3, full model + fisher (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B2C1-Row 1:B2C2) |
| 3×2×3, full model + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 3×2×3, full model + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×3, full model + hochberg (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model + hochberg (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 3×2×3, full model + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 3:B1C3) |
| 3×2×3, full model + holm_sidak (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model + holm_sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 3) |
| 3×2×3, full model + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model + sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 3:B2C1-Row 3:B1C2) |
| 3×2×3, full model + sidak (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C3-Row 2:B1C3) |
| 3×2×3, full model + sidak (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model + sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model + tukey (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (mc_p.Row 2-Row 3) |
| 3×2×3, full model, consolidate b | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model, consolidate c | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model, matched A | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×2×3, full model, matched A + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.027 (p.a) |
| 3×2×3, full model, matched A + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.a) |
| 3×2×3, full model, matched A + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.016 (p.c) |
| 3×2×3, full model, matched A + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.027 (p.a) |
| 3×2×3, full model, matched A + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (sd_subject) |
| 3×2×3, full model, matched A + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.b) |
| 3×2×3, full model, matched A + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.a) |
| 3×2×3, full model, matched A + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 3×2×3, full model, matched A + fisher (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.022 (p.a) |
| 3×2×3, full model, matched A + holm_sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 3×2×3, full model, matched A + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.015 (p.a) |
| 3×2×3, full model, matched A + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 3×2×3, full model, matched A, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model, matched B | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×2×3, full model, matched B + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 3×2×3, full model, matched B + bonferroni (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.269 (lrt_p) |
| 3×2×3, full model, matched B + dunnett (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (sd_subject) |
| 3×2×3, full model, matched B + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.ab) |
| 3×2×3, full model, matched B + dunnett (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.019 (p.abc) |
| 3×2×3, full model, matched B + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model, matched B + dunnett (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.a) |
| 3×2×3, full model, matched B + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model, matched B + fdr_bky (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model, matched B + fisher (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (mc_p.Row 1:B1C3-Row 2:B2C2) |
| 3×2×3, full model, matched B + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.a) |
| 3×2×3, full model, matched B + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×3, full model, matched B + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×2×3, full model, matched B + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.014 (p.b) |
| 3×2×3, full model, matched B + hochberg (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.c) |
| 3×2×3, full model, matched B + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.024 (p.b) |
| 3×2×3, full model, matched B + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×2×3, full model, matched B + holm_sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.ac) |
| 3×2×3, full model, matched B + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_resid) |
| 3×2×3, full model, matched B + sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×3, full model, matched B + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.027 (p.a) |
| 3×2×3, full model, matched B, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 3×2×3, full model, matched B, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 3×2×3, full model, matched C | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.095 (lrt_p) |
| 3×2×3, full model, matched C + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 3×2×3, full model, matched C + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 3×2×3, full model, matched C + bonferroni (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.016 (p.c) |
| 3×2×3, full model, matched C + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.Row 2-Row 1) |
| 3×2×3, full model, matched C + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model, matched C + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.c) |
| 3×2×3, full model, matched C + dunnett (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.Row 2-Row 1) |
| 3×2×3, full model, matched C + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 3×2×3, full model, matched C + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (sd_subject) |
| 3×2×3, full model, matched C + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.036 (p.c) |
| 3×2×3, full model, matched C + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.ac) |
| 3×2×3, full model, matched C + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 3×2×3, full model, matched C + fisher (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 3×2×3, full model, matched C + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.012 (p.a) |
| 3×2×3, full model, matched C + hochberg (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (sd_subject) |
| 3×2×3, full model, matched C + hochberg (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.ab) |
| 3×2×3, full model, matched C + holm_sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.032 (p.c) |
| 3×2×3, full model, matched C + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.018 (mc_p.Row 2-Row 1) |
| 3×2×3, full model, matched C + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 3×2×3, full model, matched C + sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1-Row 3) |
| 3×2×3, full model, matched C + sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.014 (p.a) |
| 3×2×3, full model, matched C, consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.190 (lrt_p) |
| 3×2×3, main effects | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects + bonferroni (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×3, main effects + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, main effects + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects + bonferroni (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B2C3) |
| 3×2×3, main effects + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects + dunnett (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (mc_p.Row 2-Row 3) |
| 3×2×3, main effects + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B1C2) |
| 3×2×3, main effects + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B2C1) |
| 3×2×3, main effects + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects + fdr_bh (rows_control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.017 (mc_p.Row 2-Row 3) |
| 3×2×3, main effects + fisher (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_ci_lo.Row 1:B1C1-Row 2:B1C1) |
| 3×2×3, main effects + hochberg (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×3, main effects + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, main effects + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C1-Row 3:B1C1) |
| 3×2×3, main effects + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, main effects + sidak (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 3×2×3, main effects + tukey (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1:B1C3-Row 2:B1C3) |
| 3×2×3, main effects + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 2-Row 3) |
| 3×2×3, main effects, matched A | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects, matched A + fdr_bky (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1-Row 3) |
| 3×2×3, main effects, matched A + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.b) |
| 3×2×3, main effects, matched A + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (sd_subject) |
| 3×2×3, main effects, matched A + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.041 (p.a) |
| 3×2×3, main effects, matched B | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 3×2×3, main effects, matched B + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.b) |
| 3×2×3, main effects, matched B + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.018 (p.b) |
| 3×2×3, main effects, matched B + bonferroni (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 3×2×3, main effects, matched B + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B2C2) |
| 3×2×3, main effects, matched B + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.018 (p.a) |
| 3×2×3, main effects, matched B + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (p.a) |
| 3×2×3, main effects, matched B + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×2×3, main effects, matched B + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.135 (lrt_p) |
| 3×2×3, main effects, matched B + tukey (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.a) |
| 3×2×3, main effects, matched B, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 3×2×3, main effects, matched C | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, main effects, matched C + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 3×2×3, main effects, matched C + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.135 (lrt_p) |
| 3×2×3, main effects, matched C + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.b) |
| 3×2×3, main effects, matched C + dunnett (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.025 (p.b) |
| 3×2×3, main effects, matched C + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (sd_subject) |
| 3×2×3, main effects, matched C + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.a) |
| 3×2×3, main effects, matched C + fdr_bky (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (sd_subject) |
| 3×2×3, main effects, matched C + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, main effects, matched C + hochberg (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.190 (lrt_p) |
| 3×2×3, main effects, matched C + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.029 (p.a) |
| 3×2×3, main effects, matched C + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.a) |
| 3×2×3, main effects, matched C + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C3-Row 3:B1C3) |
| 3×2×3, main effects, matched C + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×2×3, main effects, matched C + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.037 (p.c) |
| 3×2×3, main effects, matched C, consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 3×3×2, full model | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×3×2, full model + bonferroni (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + bonferroni (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1-Row 3) |
| 3×3×2, full model + bonferroni (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 3) |
| 3×3×2, full model + bonferroni (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + dunnett (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model + dunnett (below) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, full model + dunnett (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.017 (mc_p.Row 1:B1C1-Row 3:B3C2) |
| 3×3×2, full model + dunnett (control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 3:B3C2) |
| 3×3×2, full model + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, full model + dunnett (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×3×2, full model + dunnett (rows), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 3) |
| 3×3×2, full model + dunnett (rows_control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.013 (mc_p.Row 2-Row 3) |
| 3×3×2, full model + dunnett (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 2-Row 3) |
| 3×3×2, full model + fdr_bh (below) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + fdr_bh (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×3×2, full model + fdr_bh (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (f.c) |
| 3×3×2, full model + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 3:B2C2) |
| 3×3×2, full model + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + fdr_bky (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1:B3C1-Row 2:B2C2) |
| 3×3×2, full model + fdr_bky (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×3×2, full model + fdr_bky (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C2-Row 3:B1C2) |
| 3×3×2, full model + fisher (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B3C1-Row 2:B2C2) |
| 3×3×2, full model + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, full model + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_ci_lo.Row 1:B1C1-Row 3:B2C1) |
| 3×3×2, full model + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_ci_lo.Row 1:B1C1-Row 3:B1C2) |
| 3×3×2, full model + fisher (one_factor), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×3×2, full model + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×3×2, full model + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + fisher (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 3) |
| 3×3×2, full model + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, full model + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + hochberg (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + hochberg (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model + hochberg (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×3×2, full model + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + hochberg (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 3×3×2, full model + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×3×2, full model + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model + holm_sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + holm_sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×3×2, full model + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×3×2, full model + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×3×2, full model + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model + sidak (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, full model + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B3C1-Row 3:B3C1) |
| 3×3×2, full model + sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B3C1-Row 2:B3C1) |
| 3×3×2, full model + sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + sidak (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (f.c) |
| 3×3×2, full model + sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.624 (mc_p.Row 1:B3C2-Row 3:B3C1) |
| 3×3×2, full model + tukey (control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.363 (mc_p.Row 1:B1C1-Row 3:B3C2) |
| 3×3×2, full model + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B3C2) |
| 3×3×2, full model + tukey (one_factor), consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.104 (mc_p.Row 2:B2C1-Row 3:B2C1) |
| 3×3×2, full model + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (mc_p.Row 1:B1C1-Row 3:B1C1) |
| 3×3×2, full model + tukey (rows_control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×3×2, full model, consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, full model, consolidate c | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×3×2, full model, matched A + bonferroni (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 3×3×2, full model, matched A + dunnett (below), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 3×3×2, full model, matched A + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.017 (p.a) |
| 3×3×2, full model, matched A + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (sd_subject) |
| 3×3×2, full model, matched A + fdr_bh (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 3×3×2, full model, matched A + fdr_bky (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.016 (p.a) |
| 3×3×2, full model, matched A + fdr_bky (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.a) |
| 3×3×2, full model, matched A + fdr_bky (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.014 (p.a) |
| 3×3×2, full model, matched A + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B1C1) |
| 3×3×2, full model, matched A + fisher (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.027 (p.c) |
| 3×3×2, full model, matched A + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×3×2, full model, matched A + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.028 (p.a) |
| 3×3×2, full model, matched A + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.bc) |
| 3×3×2, full model, matched A + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 3×3×2, full model, matched A + sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.190 (lrt_p) |
| 3×3×2, full model, matched A + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.015 (p.a) |
| 3×3×2, full model, matched A + sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 3×3×2, full model, matched A + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.abc) |
| 3×3×2, full model, matched A + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.a) |
| 3×3×2, full model, matched A + tukey (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 3×3×2, full model, matched A + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 3×3×2, full model, matched A, consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.026 (p.a) |
| 3×3×2, full model, matched B | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.012 (p.a) |
| 3×3×2, full model, matched B + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 3×3×2, full model, matched B + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.019 (p.c) |
| 3×3×2, full model, matched B + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×3×2, full model, matched B + dunnett (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.012 (p.c) |
| 3×3×2, full model, matched B + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model, matched B + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.012 (p.c) |
| 3×3×2, full model, matched B + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.abc) |
| 3×3×2, full model, matched B + fdr_bh (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 3×3×2, full model, matched B + fdr_bh (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×3×2, full model, matched B + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.190 (lrt_p) |
| 3×3×2, full model, matched B + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.ab) |
| 3×3×2, full model, matched B + fdr_bky (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.b) |
| 3×3×2, full model, matched B + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 3×3×2, full model, matched B + fdr_bky (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.020 (p.a) |
| 3×3×2, full model, matched B + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.016 (p.a) |
| 3×3×2, full model, matched B + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.233 (lrt_p) |
| 3×3×2, full model, matched B + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 2:B1C2-Row 2:B2C2) |
| 3×3×2, full model, matched B + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 3×3×2, full model, matched B + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.015 (p.a) |
| 3×3×2, full model, matched B + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×3×2, full model, matched B + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.abc) |
| 3×3×2, full model, matched B + holm_sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_diff.Row 1:B1C1-Row 1:B3C1) |
| 3×3×2, full model, matched B + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.356 (lrt_p) |
| 3×3×2, full model, matched B + sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_diff.Row 1:B1C1-Row 2:B1C1) |
| 3×3×2, full model, matched B + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model, matched B + tukey (all), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×3×2, full model, matched B + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.018 (p.a) |
| 3×3×2, full model, matched B + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.012 (p.c) |
| 3×3×2, full model, matched B + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (p.a) |
| 3×3×2, full model, matched B, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.abc) |
| 3×3×2, full model, matched C | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (sd_subject) |
| 3×3×2, full model, matched C + bonferroni (all) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×3×2, full model, matched C + bonferroni (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.abc) |
| 3×3×2, full model, matched C + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.029 (p.abc) |
| 3×3×2, full model, matched C + bonferroni (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×3×2, full model, matched C + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.190 (lrt_p) |
| 3×3×2, full model, matched C + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.ac) |
| 3×3×2, full model, matched C + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×3×2, full model, matched C + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model, matched C + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.022 (mc_p.Row 1:B1C1-Row 1:B1C2) |
| 3×3×2, full model, matched C + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 3×3×2, full model, matched C + fisher (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.555 (lrt_p) |
| 3×3×2, full model, matched C + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 3×3×2, full model, matched C + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 3×3×2, full model, matched C + hochberg (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (mc_p.Row 3:B1C1-Row 3:B1C2) |
| 3×3×2, full model, matched C + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.ab) |
| 3×3×2, full model, matched C + hochberg (rows_control), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×3×2, full model, matched C + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model, matched C + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.abc) |
| 3×3×2, full model, matched C + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.028 (mc_p.Row 2-Row 3) |
| 3×3×2, full model, matched C + sidak (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.008 (p.ab) |
| 3×3×2, full model, matched C + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.abc) |
| 3×3×2, full model, matched C + tukey (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.a) |
| 3×3×2, full model, matched C + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B2C2) |
| 3×3×2, full model, matched C + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.abc) |
| 3×3×2, full model, matched C, consolidate b | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.021 (p.a) |
| 3×3×2, full model, matched C, consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.009 (p.a) |
| 3×3×2, main effects | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects + bonferroni (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 2:B2C2) |
| 3×3×2, main effects + bonferroni (one_factor), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + bonferroni (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, main effects + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects + dunnett (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + dunnett (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.013 (mc_p.Row 1:B1C1-Row 3:B1C2) |
| 3×3×2, main effects + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.a) |
| 3×3×2, main effects + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B2C1-Row 3:B3C2) |
| 3×3×2, main effects + fdr_bh (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + fdr_bh (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B3C2-Row 2:B3C2) |
| 3×3×2, main effects + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B2C1-Row 3:B2C2) |
| 3×3×2, main effects + fdr_bh (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, main effects + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 3×3×2, main effects + fdr_bky (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 3×3×2, main effects + fisher (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B3C2-Row 2:B3C2) |
| 3×3×2, main effects + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 3) |
| 3×3×2, main effects + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects + hochberg (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects + hochberg (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, main effects + holm_sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + holm_sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C1-Row 2:B1C2) |
| 3×3×2, main effects + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, main effects + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (mc_p.Row 2:B2C1-Row 2:B3C2) |
| 3×3×2, main effects + tukey (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, main effects + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.203 (mc_p.Row 1:B1C1-Row 2:B1C2) |
| 3×3×2, main effects + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects, consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects, matched A | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.014 (p.a) |
| 3×3×2, main effects, matched A + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.020 (mc_p.Row 1:B3C2-Row 3:B3C2) |
| 3×3×2, main effects, matched A + fdr_bh (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.a) |
| 3×3×2, main effects, matched A + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.047 (p.a) |
| 3×3×2, main effects, matched A + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (mc_p.Row 1:B1C1-Row 1:B1C2) |
| 3×3×2, main effects, matched A + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×3×2, main effects, matched A + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B3C2) |
| 3×3×2, main effects, matched A, consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 3×3×2, main effects, matched B | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.017 (p.c) |
| 3×3×2, main effects, matched B + bonferroni (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×3×2, main effects, matched B + dunnett (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.014 (p.a) |
| 3×3×2, main effects, matched B + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.012 (p.b) |
| 3×3×2, main effects, matched B + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.019 (p.a) |
| 3×3×2, main effects, matched B + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (mc_p.Row 3:B1C2-Row 3:B3C2) |
| 3×3×2, main effects, matched B + fdr_bky (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.023 (p.a) |
| 3×3×2, main effects, matched B + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.019 (mc_p.Row 1:B3C2-Row 2:B2C2) |
| 3×3×2, main effects, matched B + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 3×3×2, main effects, matched B + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects, matched B + holm_sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (mc_p.Row 1:B1C1-Row 1:B2C1) |
| 3×3×2, main effects, matched B + holm_sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 3×3×2, main effects, matched B + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.021 (p.a) |
| 3×3×2, main effects, matched B + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (p.a) |
| 3×3×2, main effects, matched B, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×3×2, main effects, matched B, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×3×2, main effects, matched C + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.051 (p.c) |
| 3×3×2, main effects, matched C + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.c) |
| 3×3×2, main effects, matched C + fdr_bh (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 3×3×2, main effects, matched C + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.b) |
| 3×3×2, main effects, matched C + fdr_bky (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.015 (p.b) |
| 3×3×2, main effects, matched C + fisher (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1:B3C2-Row 3:B3C2) |
| 3×3×2, main effects, matched C + fisher (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (p.a) |
| 3×3×2, main effects, matched C + fisher (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 3×3×2, main effects, matched C + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.b) |
| 3×3×2, main effects, matched C + hochberg (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.007 (sd_subject) |
| 3×3×2, main effects, matched C + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 3×3×2, main effects, matched C + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.a) |
| 3×3×2, main effects, matched C + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (mc_p.Row 3:B3C1-Row 3:B3C2) |

By data shape: constant 211 (100.000%); extreme 216 (100.000%); heavy 189 (100.000%); missing 193 (100.000%); normal 226 (100.000%); signs 220 (100.000%); ties 197 (100.000%); tiny 196 (100.000%); unbalanced 220 (100.000%)

### auc (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| baseline first | 304 | 304 | 0 | 0 | 0 | 100.000% | 0.000 (peak_area.0) |
| baseline last | 322 | 322 | 0 | 0 | 0 | 100.000% | 0.000 (peak_area.1) |
| baseline value | 308 | 308 | 0 | 0 | 0 | 100.000% | 0.000 (peak_area.0) |

By data shape: flat 147 (100.000%); missing 152 (100.000%); normal 171 (100.000%); replicates 154 (100.000%); tiny 156 (100.000%); unsorted 154 (100.000%)

### baseline (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| column, difference (column) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| column, difference (first_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| column, difference (first_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (base.0) |
| column, difference (last_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| column, difference (last_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, mean_cv, percent (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| column, mean_cv, sum (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| column, mean_cv_n, percent_diff (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| column, mean_cv_n, percent_diff (last_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| column, mean_pm, percent_diff (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| column, mean_pm, percent_diff (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.7) |
| column, mean_sd_n, difference (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| column, mean_sd_n, percent (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| column, mean_sem, difference (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| column, mean_sem, percent_diff (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| column, mean_sem, product (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| column, mean_sem, product (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| column, mean_sem, ratio (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| column, mean_sem_n, percent_diff (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| column, mean_sem_n, ratio (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| column, percent (column) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| column, percent (first_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| column, percent (first_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| column, percent (last_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| column, percent (last_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, percent_diff (column) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| column, percent_diff (first_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| column, percent_diff (first_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| column, percent_diff (last_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, percent_diff (last_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| column, product (column) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| column, product (first_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, product (first_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, product (last_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| column, product (last_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| column, ratio (column) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| column, ratio (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, ratio (first_rows) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| column, ratio (last_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| column, ratio (last_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| column, sum (column) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| column, sum (first_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, sum (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| column, sum (last_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, sum (last_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| grouped, difference (column) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| grouped, difference (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| grouped, difference (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| grouped, difference (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, difference (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, mean_cv, percent (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| grouped, mean_cv, percent_diff (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| grouped, mean_cv, sum (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| grouped, mean_cv_n, percent (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| grouped, mean_cv_n, sum (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| grouped, mean_pm, product (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.8) |
| grouped, mean_pm, sum (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.4) |
| grouped, mean_sd, percent_diff (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.8) |
| grouped, mean_sd_n, percent_diff (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.8) |
| grouped, mean_sd_n, product (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| grouped, mean_sd_n, product (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| grouped, mean_sd_n, sum (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.6) |
| grouped, mean_sem, difference (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| grouped, mean_sem, percent (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| grouped, mean_sem, percent_diff (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| grouped, mean_sem, product (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| grouped, mean_sem, sum (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.5) |
| grouped, mean_sem_n, difference (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| grouped, mean_sem_n, percent_diff (first_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| grouped, mean_sem_n, percent_diff (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| grouped, mean_ul, ratio (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| grouped, percent (column) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| grouped, percent (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| grouped, percent (first_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, percent (last_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| grouped, percent (last_rows) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| grouped, percent_diff (column) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| grouped, percent_diff (first_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| grouped, percent_diff (last_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| grouped, percent_diff (last_rows) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, product (column) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, product (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| grouped, product (last_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, product (last_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, ratio (column) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| grouped, ratio (first_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, ratio (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| grouped, ratio (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| grouped, replicates, difference (column) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| grouped, replicates, difference (first_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.8) |
| grouped, replicates, difference (first_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| grouped, replicates, difference (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.2) |
| grouped, replicates, difference (last_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.5) |
| grouped, replicates, percent (column) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| grouped, replicates, percent (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.6) |
| grouped, replicates, percent (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| grouped, replicates, percent (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| grouped, replicates, percent (last_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.7) |
| grouped, replicates, percent_diff (column) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.1) |
| grouped, replicates, percent_diff (first_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| grouped, replicates, percent_diff (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.6) |
| grouped, replicates, percent_diff (last_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, product (column) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| grouped, replicates, product (first_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| grouped, replicates, product (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.3) |
| grouped, replicates, product (last_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| grouped, replicates, product (last_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, replicates, ratio (column) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, replicates, ratio (first_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| grouped, replicates, ratio (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| grouped, replicates, ratio (last_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.5) |
| grouped, replicates, ratio (last_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.2) |
| grouped, replicates, sum (column) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| grouped, replicates, sum (first_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| grouped, replicates, sum (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| grouped, replicates, sum (last_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| grouped, replicates, sum (last_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| grouped, sum (column) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, sum (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, sum (first_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| grouped, sum (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, sum (last_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| xy, difference (column) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, difference (first_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| xy, difference (first_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| xy, difference (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, difference (last_rows) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, mean_cv, percent (column) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| xy, mean_cv, percent_diff (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (x.9) |
| xy, mean_cv, sum (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, mean_cv_n, difference (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.4) |
| xy, mean_cv_n, percent_diff (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.4) |
| xy, mean_pm, difference (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, mean_pm, sum (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, mean_sd, percent (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.5) |
| xy, mean_sd, percent_diff (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.6) |
| xy, mean_sd, percent_diff (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, mean_sd, product (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.3) |
| xy, mean_sd, sum (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (x.4) |
| xy, mean_sd, sum (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| xy, mean_sd_n, difference (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| xy, mean_sd_n, percent_diff (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (x.5) |
| xy, mean_sd_n, percent_diff (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.7) |
| xy, mean_sd_n, sum (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_sem, difference (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, mean_sem, difference (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| xy, mean_sem, percent_diff (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, mean_sem, sum (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, mean_sem_n, difference (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.6) |
| xy, mean_sem_n, percent (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (x.3) |
| xy, mean_sem_n, percent_diff (first_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, mean_sem_n, percent_diff (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| xy, mean_ul, difference (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.3) |
| xy, mean_ul, difference (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.8) |
| xy, mean_ul, percent (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.8) |
| xy, mean_ul, percent (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| xy, mean_ul, product (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| xy, mean_ul, ratio (column) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (x.9) |
| xy, mean_ul, ratio (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_ul, sum (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, percent (column) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, percent (first_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, percent (first_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| xy, percent (last_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, percent (last_rows) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, percent_diff (column) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (x.8) |
| xy, percent_diff (first_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, percent_diff (first_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, percent_diff (last_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, percent_diff (last_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| xy, product (column) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (x.6) |
| xy, product (first_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, product (first_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, product (last_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| xy, ratio (column) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (x.9) |
| xy, ratio (first_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| xy, ratio (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| xy, ratio (last_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, ratio (last_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, replicates, difference (column) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| xy, replicates, difference (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| xy, replicates, difference (first_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| xy, replicates, difference (last_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, difference (last_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| xy, replicates, percent (column) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (x.1) |
| xy, replicates, percent (first_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, percent (first_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| xy, replicates, percent (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.1) |
| xy, replicates, percent (last_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, percent_diff (column) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| xy, replicates, percent_diff (first_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| xy, replicates, percent_diff (first_rows) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| xy, replicates, percent_diff (last_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.6) |
| xy, replicates, percent_diff (last_rows) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, product (column) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (x.8) |
| xy, replicates, product (first_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| xy, replicates, product (first_rows) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.6) |
| xy, replicates, product (last_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, product (last_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.8) |
| xy, replicates, ratio (column) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, ratio (first_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| xy, replicates, ratio (first_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, replicates, ratio (last_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, ratio (last_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.8) |
| xy, replicates, sum (column) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, sum (first_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.7) |
| xy, replicates, sum (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| xy, replicates, sum (last_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| xy, replicates, sum (last_rows) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| xy, sum (column) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (x.6) |
| xy, sum (first_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| xy, sum (first_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| xy, sum (last_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, sum (last_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |

By data shape: extreme 82 (100.000%); missing 82 (100.000%); normal 79 (100.000%); replicates 77 (100.000%); signs 70 (100.000%); summary 74 (100.000%); ties 75 (100.000%); tiny 87 (100.000%); unit 74 (100.000%)

### bland_altman (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| diff | 357 | 357 | 0 | 0 | 0 | 100.000% | 0.001 (loa_hi) |
| diff_ba | 363 | 363 | 0 | 0 | 0 | 100.000% | 0.000 (loa_lo_ci_lo) |
| percent | 356 | 356 | 0 | 0 | 0 | 100.000% | 0.002 (loa_hi) |
| ratio | 325 | 325 | 0 | 0 | 0 | 100.000% | 0.000 (loa_hi_ci_hi) |

By data shape: constant 132 (100.000%); extreme 133 (100.000%); heavy 157 (100.000%); missing 134 (100.000%); normal 152 (100.000%); signs 143 (100.000%); skewed 154 (100.000%); ties 139 (100.000%); tiny 109 (100.000%); unbalanced 148 (100.000%)

### compare_expected (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 2 categories, auto | 90 | 90 | 0 | 0 | 0 | 100.000% | 0.001 (p_binom) |
| 2 categories, binomial | 91 | 91 | 0 | 0 | 0 | 100.000% | 0.001 (p_binom) |
| 2 categories, chi | 82 | 82 | 0 | 0 | 0 | 100.000% | 0.000 (chi2) |
| 3 categories, auto | 50 | 50 | 0 | 0 | 0 | 100.000% | 0.000 (chi2) |
| 3 categories, chi | 104 | 104 | 0 | 0 | 0 | 100.000% | 0.000 (diff.0) |
| 4 categories, auto | 43 | 43 | 0 | 0 | 0 | 100.000% | 0.000 (diff.1) |
| 4 categories, chi | 110 | 110 | 0 | 0 | 0 | 100.000% | 0.000 (diff.0) |
| 6 categories, auto | 41 | 41 | 0 | 0 | 0 | 100.000% | 0.000 (diff.2) |
| 6 categories, chi | 89 | 89 | 0 | 0 | 0 | 100.000% | 0.000 (diff.0) |

By data shape: fit 241 (100.000%); misfit 216 (100.000%); small 243 (100.000%)

### contingency (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 2x2 auto | 201 | 201 | 0 | 0 | 0 | 100.000% | 0.094 (p) |
| 2x2 chi | 265 | 234 | 31 | 0 | 0 | 100.000% | 0.000 (rd_ci_hi) |
| 2x2 chi_yates | 221 | 191 | 30 | 0 | 0 | 100.000% | 0.000 (npv_ci_lo) |
| 2x2 fisher | 248 | 248 | 0 | 0 | 0 | 100.000% | 0.071 (p) |
| 2x2 trend | 242 | 0 | 242 | 0 | 0 | 100.000% | - |
| rx2 auto | 121 | 119 | 2 | 0 | 0 | 100.000% | 0.000 (p) |
| rx2 chi | 125 | 124 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| rx2 chi_yates | 107 | 104 | 3 | 0 | 0 | 100.000% | 0.000 (p) |
| rx2 fisher | 108 | 102 | 6 | 0 | 0 | 100.000% | 0.000 (p) |
| rx2 trend | 140 | 135 | 5 | 0 | 0 | 100.000% | 0.001 (p) |
| rxc auto | 117 | 117 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| rxc chi | 85 | 84 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| rxc chi_yates | 117 | 117 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| rxc fisher | 118 | 116 | 2 | 0 | 0 | 100.000% | 0.000 (p) |
| rxc trend | 123 | 0 | 123 | 0 | 0 | 100.000% | - |

By data shape: dataset 3 (100.000%); large 468 (100.000%); moderate 425 (100.000%); small 476 (100.000%); tiny 477 (100.000%); zeros 489 (100.000%)

### correlation (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| Pearson (XY) | 451 | 451 | 0 | 0 | 0 | 100.000% | 0.720 (p.B) |
| Pearson (matrix) | 468 | 468 | 0 | 0 | 0 | 100.000% | 0.931 (p.A-B) |
| Spearman (XY) | 449 | 449 | 0 | 0 | 0 | 100.000% | 0.012 (p.A) |
| Spearman (matrix) | 503 | 503 | 0 | 0 | 0 | 100.000% | 0.001 (p.B-C) |

By data shape: constant 179 (100.000%); dataset 3 (100.000%); extreme 205 (100.000%); heavy 177 (100.000%); missing 179 (100.000%); normal 215 (100.000%); signs 175 (100.000%); skewed 194 (100.000%); ties 183 (100.000%); tiny 183 (100.000%); unbalanced 178 (100.000%)

### cox (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| breslow ties, 1 covariates | 127 | 127 | 0 | 0 | 0 | 100.000% | 0.000 (wald_p) |
| breslow ties, 1 covariates + group | 113 | 113 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| breslow ties, 2 covariates | 106 | 106 | 0 | 0 | 0 | 100.000% | 0.000 (ph_chi2.1) |
| breslow ties, 2 covariates + group | 134 | 134 | 0 | 0 | 0 | 100.000% | 0.002 (ci_lo.3) |
| breslow ties, 3 covariates | 94 | 94 | 0 | 0 | 0 | 100.000% | 0.000 (ph_chi2.2) |
| breslow ties, 3 covariates + group | 132 | 127 | 5 | 0 | 0 | 100.000% | 0.000 (ci_lo.4) |
| efron ties, 1 covariates | 117 | 117 | 0 | 0 | 0 | 100.000% | 0.000 (wald_p) |
| efron ties, 1 covariates + group | 110 | 110 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.2) |
| efron ties, 2 covariates | 107 | 107 | 0 | 0 | 0 | 100.000% | 0.000 (ph_chi2.1) |
| efron ties, 2 covariates + group | 136 | 130 | 6 | 0 | 0 | 100.000% | 0.000 (b.4) |
| efron ties, 3 covariates | 124 | 124 | 0 | 0 | 0 | 100.000% | 0.000 (z.2) |
| efron ties, 3 covariates + group | 101 | 98 | 3 | 0 | 0 | 100.000% | 0.000 (ci_lo.4) |

By data shape: exp 188 (100.000%); extreme 216 (100.000%); heavy_censor 203 (100.000%); monotone 174 (100.000%); no_censor 214 (100.000%); ties 203 (100.000%); tiny 203 (100.000%)

### deming (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| equal errors | 691 | 691 | 0 | 0 | 0 | 100.000% | 0.000 (ci_slope_hi.A) |
| known errors (SD ratio 0.25) | 237 | 237 | 0 | 0 | 0 | 100.000% | 0.000 (se_intercept.B) |
| known errors (SD ratio 1) | 245 | 245 | 0 | 0 | 0 | 100.000% | 0.000 (ci_intercept_hi.A) |
| known errors (SD ratio 4) | 228 | 228 | 0 | 0 | 0 | 100.000% | 0.000 (ci_intercept_hi.B) |

By data shape: constant 138 (100.000%); extreme 149 (100.000%); heavy 143 (100.000%); missing 146 (100.000%); normal 144 (100.000%); signs 143 (100.000%); skewed 134 (100.000%); ties 144 (100.000%); tiny 136 (100.000%); unbalanced 124 (100.000%)

### descriptive (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| standard | 962 | 962 | 0 | 0 | 0 | 100.000% | 0.000 (kurt.C) |
| with 10th/90th percentiles | 908 | 908 | 0 | 0 | 0 | 100.000% | 0.000 (kurt.A) |

By data shape: constant 185 (100.000%); dataset 2 (100.000%); extreme 198 (100.000%); heavy 198 (100.000%); missing 196 (100.000%); normal 207 (100.000%); signs 169 (100.000%); skewed 183 (100.000%); ties 197 (100.000%); tiny 174 (100.000%); unbalanced 161 (100.000%)

### extract (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| column table | 308 | 308 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.6) |
| xy table | 159 | 159 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |

By data shape: normal 164 (100.000%); ties 156 (100.000%); tiny 147 (100.000%)

### fraction_total (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| column total | 238 | 238 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo.0.2) |
| grand total | 237 | 237 | 0 | 0 | 0 | 100.000% | 0.000 (frac.0.3) |
| row total | 225 | 225 | 0 | 0 | 0 | 100.000% | 0.000 (frac.0.0) |

By data shape: counts 169 (100.000%); extreme 179 (100.000%); measures 178 (100.000%); zeros 174 (100.000%)

### frequency (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| auto bins | 472 | 472 | 0 | 0 | 0 | 100.000% | 0.000 (val.6.0) |
| none bins | 231 | 231 | 0 | 0 | 0 | 100.000% | 0.000 (val.3.0) |
| width bins | 231 | 231 | 0 | 0 | 0 | 100.000% | 0.000 (val.999.0) |

By data shape: extreme 174 (100.000%); normal 149 (100.000%); signs 142 (100.000%); skewed 155 (100.000%); ties 164 (100.000%); tiny 150 (100.000%)

### hclust (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| centroid of columns, cosine, center | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, cosine, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| centroid of columns, cosine, standardize | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| centroid of columns, euclidean, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, euclidean, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, euclidean, standardize | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, manhattan, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, manhattan, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, minkowski, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, minkowski, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, minkowski, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| centroid of columns, pearson, center | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, pearson, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| centroid of rows, cosine, center | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (h.4) |
| centroid of rows, cosine, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (h.7) |
| centroid of rows, cosine, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| centroid of rows, euclidean, center | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, euclidean, none | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, euclidean, standardize | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, manhattan, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, manhattan, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, manhattan, standardize | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, minkowski, center | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, minkowski, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, minkowski, standardize | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, pearson, center | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| centroid of rows, pearson, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.4) |
| centroid of rows, pearson, standardize | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| complete of columns, cosine, center | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, cosine, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| complete of columns, cosine, standardize | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| complete of columns, euclidean, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, euclidean, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, euclidean, standardize | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, manhattan, center | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (size.1) |
| complete of columns, manhattan, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, manhattan, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, minkowski, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, minkowski, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, minkowski, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, pearson, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| complete of columns, pearson, none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, pearson, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, cosine, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| complete of rows, cosine, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.4) |
| complete of rows, cosine, standardize | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| complete of rows, euclidean, center | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, euclidean, none | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, euclidean, standardize | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, manhattan, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, manhattan, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, manhattan, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, minkowski, center | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, minkowski, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, minkowski, standardize | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, pearson, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| complete of rows, pearson, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| complete of rows, pearson, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| group_average of columns, cosine, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, cosine, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| group_average of columns, cosine, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, euclidean, center | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (size.2) |
| group_average of columns, euclidean, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, euclidean, standardize | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, manhattan, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, manhattan, none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, manhattan, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| group_average of columns, minkowski, center | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| group_average of columns, minkowski, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, pearson, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| group_average of columns, pearson, none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, pearson, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, cosine, center | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| group_average of rows, cosine, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.12) |
| group_average of rows, cosine, standardize | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (size.2) |
| group_average of rows, euclidean, center | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, euclidean, none | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, euclidean, standardize | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, manhattan, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, manhattan, none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, manhattan, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| group_average of rows, minkowski, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, minkowski, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, minkowski, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, pearson, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| group_average of rows, pearson, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| group_average of rows, pearson, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.4) |
| median of columns, cosine, center | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| median of columns, cosine, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| median of columns, cosine, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| median of columns, euclidean, center | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, euclidean, none | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, euclidean, standardize | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, manhattan, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, manhattan, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, manhattan, standardize | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, minkowski, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, minkowski, standardize | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| median of columns, pearson, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| median of columns, pearson, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| median of rows, cosine, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| median of rows, cosine, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.4) |
| median of rows, cosine, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| median of rows, euclidean, center | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, euclidean, none | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, euclidean, standardize | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, manhattan, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, manhattan, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, manhattan, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, minkowski, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, minkowski, none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, minkowski, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, pearson, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| median of rows, pearson, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| median of rows, pearson, standardize | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (h.6) |
| simple_average of columns, cosine, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| simple_average of columns, cosine, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| simple_average of columns, euclidean, center | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, euclidean, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, euclidean, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| simple_average of columns, manhattan, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, manhattan, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, minkowski, center | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, minkowski, none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, pearson, none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| simple_average of columns, pearson, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| simple_average of rows, cosine, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| simple_average of rows, cosine, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| simple_average of rows, cosine, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| simple_average of rows, euclidean, center | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, euclidean, none | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, euclidean, standardize | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, manhattan, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, manhattan, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, manhattan, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, minkowski, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, minkowski, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, minkowski, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, pearson, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| simple_average of rows, pearson, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| simple_average of rows, pearson, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| single of columns, cosine, center | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (size.2) |
| single of columns, cosine, none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| single of columns, cosine, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of columns, euclidean, center | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of columns, euclidean, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of columns, euclidean, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| single of columns, manhattan, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| single of columns, manhattan, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of columns, minkowski, center | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| single of columns, minkowski, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| single of columns, minkowski, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of columns, pearson, center | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of columns, pearson, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| single of columns, pearson, standardize | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| single of rows, cosine, center | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| single of rows, cosine, none | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| single of rows, cosine, standardize | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (h.5) |
| single of rows, euclidean, center | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, euclidean, none | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, euclidean, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.3) |
| single of rows, manhattan, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, manhattan, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, manhattan, standardize | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, minkowski, center | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, minkowski, none | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, minkowski, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, pearson, center | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (h.6) |
| single of rows, pearson, none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.4) |
| single of rows, pearson, standardize | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| ward of columns, cosine, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| ward of columns, cosine, none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| ward of columns, cosine, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, euclidean, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, euclidean, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, euclidean, standardize | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, manhattan, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (size.0) |
| ward of columns, manhattan, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, minkowski, center | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, minkowski, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, minkowski, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, pearson, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| ward of columns, pearson, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| ward of rows, cosine, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| ward of rows, cosine, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| ward of rows, euclidean, center | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, euclidean, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, euclidean, standardize | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, manhattan, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, manhattan, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, manhattan, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, minkowski, center | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, minkowski, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, minkowski, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| ward of rows, pearson, center | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| ward of rows, pearson, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| ward of rows, pearson, standardize | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |

By data shape: clusters 162 (100.000%); duplicate 170 (100.000%); extreme 147 (100.000%); missing 165 (100.000%); normal 142 (100.000%); tiny 148 (100.000%)

### interpolate (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 4pl, 1 unknowns | 84 | 84 | 0 | 0 | 0 | 100.000% | 0.027 (ci_lo_Bottom.A) |
| 4pl, 1 unknowns, 1/Y² | 31 | 29 | 0 | 0 | 2 | 100.000% | 0.015 (ci_lo_Top.A) |
| 4pl, 2 unknowns | 88 | 88 | 0 | 0 | 0 | 100.000% | 0.025 (ix.B.Row 10) |
| 4pl, 2 unknowns, 1/Y² | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.133 (ci_lo_Bottom.B) |
| 4pl, 3 unknowns | 98 | 98 | 0 | 0 | 0 | 100.000% | 0.020 (ci_lo_HillSlope.A) |
| 4pl, 3 unknowns, 1/Y² | 31 | 31 | 0 | 0 | 0 | 100.000% | 0.087 (ci_lo_Bottom.A) |
| 4pl, 4 unknowns | 90 | 90 | 0 | 0 | 0 | 100.000% | 0.008 (ci_lo_Bottom.A) |
| 4pl, 4 unknowns, 1/Y² | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.052 (ci_lo_Bottom.A) |
| hyperbola, 1 unknowns | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.001 (ix.B.Row 11) |
| hyperbola, 1 unknowns, 1/Y² | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (ix_hi.A.Row 11) |
| hyperbola, 2 unknowns | 43 | 43 | 0 | 0 | 0 | 100.000% | 0.001 (se_Kd.B) |
| hyperbola, 2 unknowns, 1/Y² | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.001 (ix.B.Row 8) |
| hyperbola, 3 unknowns | 60 | 60 | 0 | 0 | 0 | 100.000% | 0.001 (ix_hi.B.Row 10) |
| hyperbola, 3 unknowns, 1/Y² | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (ix.A.Row 9) |
| hyperbola, 4 unknowns | 34 | 34 | 0 | 0 | 0 | 100.000% | 0.001 (ix.A.Row 8) |
| hyperbola, 4 unknowns, 1/Y² | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (ix.A.Row 10) |
| line, 1 unknowns | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo_YIntercept.A) |
| line, 1 unknowns, 1/Y² | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.009 (se_YIntercept.B) |
| line, 2 unknowns | 33 | 33 | 0 | 0 | 0 | 100.000% | 0.000 (b_YIntercept.B) |
| line, 2 unknowns, 1/Y² | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.006 (ix_lo.A.Row 12) |
| line, 3 unknowns | 38 | 38 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo_YIntercept.B) |
| line, 3 unknowns, 1/Y² | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.008 (se_YIntercept.A) |
| line, 4 unknowns | 44 | 44 | 0 | 0 | 0 | 100.000% | 0.006 (b_YIntercept.A) |
| line, 4 unknowns, 1/Y² | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.013 (se_YIntercept.A) |
| quadratic, 1 unknowns | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo_B2.B) |
| quadratic, 1 unknowns, 1/Y² | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo_B1.A) |
| quadratic, 2 unknowns | 40 | 40 | 0 | 0 | 0 | 100.000% | 0.004 (b_B1.A) |
| quadratic, 2 unknowns, 1/Y² | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.002 (ci_lo_B2.A) |
| quadratic, 3 unknowns | 42 | 42 | 0 | 0 | 0 | 100.000% | 0.002 (ci_lo_B0.A) |
| quadratic, 3 unknowns, 1/Y² | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.002 (ci_lo_B2.A) |
| quadratic, 4 unknowns | 41 | 41 | 0 | 0 | 0 | 100.000% | 0.003 (ci_lo_B1.A) |
| quadratic, 4 unknowns, 1/Y² | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.003 (b_B0.A) |

By data shape: heavy 182 (100.000%); missing 211 (100.000%); normal 194 (100.000%); outside 193 (100.000%); replicates 212 (100.000%); tiny 175 (100.000%)

### kmeans (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 2 groups, k = 1, hartigan, center | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.1) |
| 2 groups, k = 1, hartigan, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 6) |
| 2 groups, k = 1, hartigan, standardize | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.2) |
| 2 groups, k = 1, lloyd, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 2 groups, k = 1, lloyd, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 9) |
| 2 groups, k = 1, lloyd, standardize | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 2 groups, k = 1, macqueen, center | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 2 groups, k = 1, macqueen, none | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 1) |
| 2 groups, k = 1, macqueen, standardize | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.2) |
| 2 groups, k = 2, hartigan, center | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.3) |
| 2 groups, k = 2, hartigan, none | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 2) |
| 2 groups, k = 2, hartigan, standardize | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 7) |
| 2 groups, k = 2, lloyd, center | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 3) |
| 2 groups, k = 2, lloyd, none | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 10) |
| 2 groups, k = 2, lloyd, standardize | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 11) |
| 2 groups, k = 2, macqueen, center | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 10) |
| 2 groups, k = 2, macqueen, none | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 11) |
| 2 groups, k = 2, macqueen, standardize | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 18) |
| 3 groups, k = 1, hartigan, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 3 groups, k = 1, hartigan, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 5) |
| 3 groups, k = 1, hartigan, standardize | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 3 groups, k = 1, lloyd, center | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 3 groups, k = 1, lloyd, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 8) |
| 3 groups, k = 1, lloyd, standardize | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.1) |
| 3 groups, k = 1, macqueen, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 3 groups, k = 1, macqueen, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 7) |
| 3 groups, k = 1, macqueen, standardize | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 3 groups, k = 3, hartigan, center | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 3) |
| 3 groups, k = 3, hartigan, none | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 12) |
| 3 groups, k = 3, hartigan, standardize | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 9) |
| 3 groups, k = 3, lloyd, center | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 10) |
| 3 groups, k = 3, lloyd, none | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 3) |
| 3 groups, k = 3, lloyd, standardize | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 12) |
| 3 groups, k = 3, macqueen, center | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 3) |
| 3 groups, k = 3, macqueen, none | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 9) |
| 3 groups, k = 3, macqueen, standardize | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 7) |
| 4 groups, k = 1, hartigan, none | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 2) |
| 4 groups, k = 1, hartigan, standardize | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.1) |
| 4 groups, k = 1, lloyd, center | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.1) |
| 4 groups, k = 1, lloyd, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 14) |
| 4 groups, k = 1, lloyd, standardize | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.1) |
| 4 groups, k = 1, macqueen, center | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.1) |
| 4 groups, k = 1, macqueen, none | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 32) |
| 4 groups, k = 1, macqueen, standardize | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 4 groups, k = 4, hartigan, center | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 18) |
| 4 groups, k = 4, hartigan, none | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 13) |
| 4 groups, k = 4, hartigan, standardize | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 3) |
| 4 groups, k = 4, lloyd, center | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 6) |
| 4 groups, k = 4, lloyd, none | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 29) |
| 4 groups, k = 4, lloyd, standardize | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 26) |
| 4 groups, k = 4, macqueen, center | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 33) |
| 4 groups, k = 4, macqueen, none | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 17) |
| 4 groups, k = 4, macqueen, standardize | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 3) |

By data shape: duplicates 163 (100.000%); extreme 176 (100.000%); normal 169 (100.000%); unequal 192 (100.000%)

### linear (NIST)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| free (NIST StRD) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (intercept.A) |
| through the origin (NIST StRD) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (slope.A) |

By data shape: certified 3 (100.000%)

### linear (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| free | 264 | 264 | 0 | 0 | 0 | 100.000% | 0.001 (p.C) |
| free (NIST StRD) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.A) |
| free + comparison of lines | 130 | 130 | 0 | 0 | 0 | 100.000% | 0.001 (slopes_p) |
| free + comparison of lines, means of replicates | 129 | 129 | 0 | 0 | 0 | 100.000% | 0.002 (slopes_p) |
| free + comparison of lines, replicates | 128 | 128 | 0 | 0 | 0 | 100.000% | 0.002 (slopes_f) |
| free, means of replicates | 262 | 262 | 0 | 0 | 0 | 100.000% | 0.000 (p.A) |
| free, replicates | 268 | 268 | 0 | 0 | 0 | 100.000% | 0.002 (p.A) |
| through a point | 377 | 377 | 0 | 0 | 0 | 100.000% | 0.001 (p.C) |
| through a point, means of replicates | 386 | 386 | 0 | 0 | 0 | 100.000% | 0.000 (p.A) |
| through a point, replicates | 395 | 395 | 0 | 0 | 0 | 100.000% | 0.001 (p.A) |
| through the origin (NIST StRD) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (r2.A) |

By data shape: certified 3 (100.000%); constant 235 (100.000%); dataset 4 (100.000%); extreme 229 (100.000%); heavy 249 (100.000%); missing 236 (100.000%); normal 238 (100.000%); signs 206 (100.000%); skewed 218 (100.000%); ties 244 (100.000%); tiny 241 (100.000%); unbalanced 239 (100.000%)

### logistic_simple (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| slope 0 | 278 | 255 | 23 | 0 | 0 | 100.000% | 0.001 (lr_chi2.A) |
| slope 0.5 | 295 | 270 | 25 | 0 | 0 | 100.000% | 0.000 (x50.A) |
| slope 1 | 291 | 274 | 17 | 0 | 0 | 100.000% | 0.000 (lr_chi2.B) |
| slope 2 | 278 | 261 | 17 | 0 | 0 | 100.000% | 0.000 (lr_chi2.A) |
| slope 4 | 259 | 241 | 18 | 0 | 0 | 100.000% | 0.000 (ci_b0_hi.B) |

By data shape: constant 143 (100.000%); extreme 141 (100.000%); heavy 124 (100.000%); missing 153 (100.000%); normal 139 (100.000%); signs 126 (100.000%); skewed 140 (100.000%); ties 148 (100.000%); tiny 144 (100.000%); unbalanced 143 (100.000%)

### mcnemar (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| chi-square | 242 | 242 | 0 | 0 | 0 | 100.000% | 0.021 (p_exact) |
| chi-square (corrected) | 253 | 253 | 0 | 0 | 0 | 100.000% | 0.021 (p_exact) |
| exact | 439 | 439 | 0 | 0 | 0 | 100.000% | 0.021 (p_exact) |

By data shape: balanced 166 (100.000%); large 159 (100.000%); moderate 158 (100.000%); small 155 (100.000%); tiny 156 (100.000%); zeros 140 (100.000%)

### multiple_linear (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| Poisson | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.001 (p.2) |
| Poisson + group | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (t.2) |
| Poisson + group, Age near 1e9 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| Poisson + group, comparison | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (b.2) |
| Poisson + group, comparison, Age near 1e9 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| Poisson + group, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| Poisson + group, comparison, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson + group, comparison, constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| Poisson + group, constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| Poisson + group, interactions | 23 | 20 | 3 | 0 | 0 | 100.000% | 0.001 (t.7) |
| Poisson + group, interactions, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (b.1) |
| Poisson + group, interactions, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson + group, interactions, comparison | 20 | 18 | 2 | 0 | 0 | 100.000% | 0.000 (ci_hi.5) |
| Poisson + group, interactions, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (b.6) |
| Poisson + group, interactions, comparison, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson + group, interactions, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson + group, terms (power) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.002 (b.4) |
| Poisson + group, terms (power), Age × 1e-8 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| Poisson + group, terms (power), comparison | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo.3) |
| Poisson + group, terms (power), comparison, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (t.4) |
| Poisson + group, terms (power), comparison, constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| Poisson + group, terms (power), constant predictor | 3 | 0 | 3 | 0 | 0 | 100.000% | - |
| Poisson + group, terms (triple) | 13 | 12 | 1 | 0 | 0 | 100.000% | 0.000 (t.1) |
| Poisson + group, terms (triple), Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (ci_hi.9) |
| Poisson + group, terms (triple), comparison | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (rr.4) |
| Poisson + group, terms (triple), comparison, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson + group, terms (triple), comparison, constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| Poisson + group, terms (triple), constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| Poisson, Age near 1e9 | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (lr_chi2) |
| Poisson, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| Poisson, comparison | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (lr_chi2) |
| Poisson, comparison, Age near 1e9 | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| Poisson, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| Poisson, comparison, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, constant predictor | 4 | 0 | 4 | 0 | 0 | 100.000% | - |
| Poisson, interactions | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (b.9) |
| Poisson, interactions, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| Poisson, interactions, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, interactions, comparison | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (t.4) |
| Poisson, interactions, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| Poisson, interactions, comparison, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, interactions, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, no intercept | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (t.1) |
| Poisson, no intercept + group | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| Poisson, no intercept + group, Age near 1e9 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (t.3) |
| Poisson, no intercept + group, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, no intercept + group, comparison | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (t.3) |
| Poisson, no intercept + group, comparison, Age near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| Poisson, no intercept + group, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_prob) |
| Poisson, no intercept + group, comparison, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, no intercept + group, comparison, constant predictor | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| Poisson, no intercept + group, constant predictor | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.1) |
| Poisson, no intercept + group, interactions | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (b.17) |
| Poisson, no intercept + group, interactions, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.13) |
| Poisson, no intercept + group, interactions, comparison | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.021 (t.8) |
| Poisson, no intercept + group, interactions, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| Poisson, no intercept + group, interactions, comparison, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, no intercept + group, interactions, constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| Poisson, no intercept + group, terms (power) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| Poisson, no intercept + group, terms (power), Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, no intercept + group, terms (power), comparison | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.4) |
| Poisson, no intercept + group, terms (power), comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (t.2) |
| Poisson, no intercept + group, terms (power), constant predictor | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| Poisson, no intercept + group, terms (triple) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.002 (p.1) |
| Poisson, no intercept + group, terms (triple), Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.5) |
| Poisson, no intercept + group, terms (triple), comparison | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.002 (b.3) |
| Poisson, no intercept + group, terms (triple), constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, no intercept, Age near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| Poisson, no intercept, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| Poisson, no intercept, comparison | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.1) |
| Poisson, no intercept, comparison, Age near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (t.1) |
| Poisson, no intercept, comparison, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, no intercept, comparison, constant predictor | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.4) |
| Poisson, no intercept, constant predictor | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| Poisson, no intercept, interactions | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.002 (p.1) |
| Poisson, no intercept, interactions, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.1) |
| Poisson, no intercept, interactions, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, no intercept, interactions, comparison | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| Poisson, no intercept, interactions, comparison, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, no intercept, terms (power) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| Poisson, no intercept, terms (power), Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.4) |
| Poisson, no intercept, terms (power), comparison | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| Poisson, no intercept, terms (power), comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| Poisson, no intercept, terms (power), comparison, constant predictor | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| Poisson, no intercept, terms (power), constant predictor | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (t.2) |
| Poisson, no intercept, terms (triple) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (t.5) |
| Poisson, no intercept, terms (triple), comparison | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (t.7) |
| Poisson, no intercept, terms (triple), constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, terms (power) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.009 (t.2) |
| Poisson, terms (power), Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.2) |
| Poisson, terms (power), comparison | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.001 (t.2) |
| Poisson, terms (power), comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| Poisson, terms (power), comparison, constant predictor | 4 | 0 | 4 | 0 | 0 | 100.000% | - |
| Poisson, terms (power), constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| Poisson, terms (triple) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.8) |
| Poisson, terms (triple), Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, terms (triple), comparison | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.5) |
| Poisson, terms (triple), comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (b.5) |
| Poisson, terms (triple), comparison, constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| Poisson, terms (triple), constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| least squares | 60 | 60 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.5) |
| least squares + group | 45 | 45 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| least squares + group, Age near 1e9 | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.4) |
| least squares + group, Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares + group, Y near 1e9 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares + group, comparison | 42 | 42 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo.5) |
| least squares + group, comparison, Age near 1e9 | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.1) |
| least squares + group, comparison, Dose = Age + Weight | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares + group, comparison, constant predictor | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.4) |
| least squares + group, constant predictor | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.6) |
| least squares + group, interactions | 39 | 33 | 6 | 0 | 0 | 100.000% | 0.005 (b.5) |
| least squares + group, interactions, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo.6) |
| least squares + group, interactions, Y near 1e9 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.7) |
| least squares + group, interactions, comparison | 46 | 44 | 2 | 0 | 0 | 100.000% | 0.000 (b.15) |
| least squares + group, interactions, comparison, Age × 1e-8 | 7 | 6 | 1 | 0 | 0 | 100.000% | 0.001 (ci_lo.9) |
| least squares + group, interactions, comparison, Dose = Age + Weight | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.000 (vif.12) |
| least squares + group, interactions, comparison, Y near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (b.19) |
| least squares + group, interactions, comparison, constant predictor | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.1) |
| least squares + group, interactions, constant predictor | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (t.7) |
| least squares + group, terms (power) | 48 | 48 | 0 | 0 | 0 | 100.000% | 0.001 (ci_hi.1) |
| least squares + group, terms (power), Age × 1e-8 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares + group, terms (power), Y near 1e9 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares + group, terms (power), comparison | 44 | 44 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.7) |
| least squares + group, terms (power), comparison, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares + group, terms (power), comparison, Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.4) |
| least squares + group, terms (power), comparison, constant predictor | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo.5) |
| least squares + group, terms (power), constant predictor | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| least squares + group, terms (triple) | 45 | 45 | 0 | 0 | 0 | 100.000% | 0.009 (t.6) |
| least squares + group, terms (triple), Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.10) |
| least squares + group, terms (triple), Dose = Age + Weight | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (b.4) |
| least squares + group, terms (triple), comparison | 46 | 46 | 0 | 0 | 0 | 100.000% | 0.003 (b.4) |
| least squares + group, terms (triple), comparison, Age × 1e-8 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.5) |
| least squares + group, terms (triple), comparison, Y near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares + group, terms (triple), comparison, constant predictor | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (b.4) |
| least squares + group, terms (triple), constant predictor | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.1) |
| least squares, Age near 1e9 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.4) |
| least squares, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, Y near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, comparison | 33 | 33 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.1) |
| least squares, comparison, Age near 1e9 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.001 (ci_hi.1) |
| least squares, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, comparison, Dose = Age + Weight | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, comparison, Y near 1e9 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares, comparison, constant predictor | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, constant predictor | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, interactions | 70 | 70 | 0 | 0 | 0 | 100.000% | 0.001 (ci_hi.7) |
| least squares, interactions, Age × 1e-8 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.002 (b.6) |
| least squares, interactions, Dose = Age + Weight | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.3) |
| least squares, interactions, Y near 1e9 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (b.4) |
| least squares, interactions, comparison | 41 | 41 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo.5) |
| least squares, interactions, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (b.2) |
| least squares, interactions, comparison, Dose = Age + Weight | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| least squares, interactions, comparison, Y near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares, interactions, comparison, constant predictor | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares, interactions, constant predictor | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.4) |
| least squares, no intercept + group | 32 | 32 | 0 | 0 | 0 | 100.000% | 0.000 (b.6) |
| least squares, no intercept + group, Age near 1e9 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| least squares, no intercept + group, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares, no intercept + group, comparison | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.4) |
| least squares, no intercept + group, comparison, Age near 1e9 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.3) |
| least squares, no intercept + group, comparison, Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, no intercept + group, comparison, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_prob) |
| least squares, no intercept + group, comparison, constant predictor | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept + group, constant predictor | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept + group, interactions | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.002 (b.4) |
| least squares, no intercept + group, interactions, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.8) |
| least squares, no intercept + group, interactions, Dose = Age + Weight | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| least squares, no intercept + group, interactions, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (b.12) |
| least squares, no intercept + group, interactions, comparison | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.001 (b.5) |
| least squares, no intercept + group, interactions, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (ci_lo.5) |
| least squares, no intercept + group, interactions, comparison, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (b.9) |
| least squares, no intercept + group, interactions, comparison, constant predictor | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (b.6) |
| least squares, no intercept + group, interactions, constant predictor | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.001 (b.3) |
| least squares, no intercept + group, terms (power) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.001 (ci_hi.4) |
| least squares, no intercept + group, terms (power), Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| least squares, no intercept + group, terms (power), comparison | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| least squares, no intercept + group, terms (power), comparison, Y near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept + group, terms (power), comparison, constant predictor | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.001 (b.3) |
| least squares, no intercept + group, terms (power), constant predictor | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, no intercept + group, terms (triple) | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.002 (b.9) |
| least squares, no intercept + group, terms (triple), Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, no intercept + group, terms (triple), Y near 1e9 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (p.8) |
| least squares, no intercept + group, terms (triple), comparison | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.001 (cmp_f) |
| least squares, no intercept + group, terms (triple), comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.3) |
| least squares, no intercept + group, terms (triple), comparison, Y near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.7) |
| least squares, no intercept + group, terms (triple), comparison, constant predictor | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (t.7) |
| least squares, no intercept + group, terms (triple), constant predictor | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.001 (t.10) |
| least squares, no intercept, Age near 1e9 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept, Y near 1e9 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares, no intercept, comparison | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| least squares, no intercept, comparison, Age near 1e9 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, no intercept, comparison, Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept, comparison, constant predictor | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| least squares, no intercept, constant predictor | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept, interactions | 34 | 34 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| least squares, no intercept, interactions, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept, interactions, Y near 1e9 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, no intercept, interactions, comparison | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| least squares, no intercept, interactions, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (b.5) |
| least squares, no intercept, interactions, constant predictor | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept, terms (power) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept, terms (power), Age × 1e-8 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, no intercept, terms (power), comparison | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept, terms (power), comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept, terms (power), comparison, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept, terms (power), comparison, constant predictor | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, no intercept, terms (power), constant predictor | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept, terms (triple) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.002 (ci_hi.3) |
| least squares, no intercept, terms (triple), Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo.5) |
| least squares, no intercept, terms (triple), Dose = Age + Weight | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares, no intercept, terms (triple), comparison | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.003 (b.7) |
| least squares, no intercept, terms (triple), comparison, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.8) |
| least squares, no intercept, terms (triple), comparison, constant predictor | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.1) |
| least squares, no intercept, terms (triple), constant predictor | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| least squares, terms (power) | 48 | 48 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.4) |
| least squares, terms (power), Age × 1e-8 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.001 (b.3) |
| least squares, terms (power), Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares, terms (power), Y near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, terms (power), comparison | 50 | 50 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares, terms (power), comparison, Age × 1e-8 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (b.4) |
| least squares, terms (power), comparison, Dose = Age + Weight | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, terms (power), comparison, Y near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.2) |
| least squares, terms (power), comparison, constant predictor | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, terms (power), constant predictor | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, terms (triple) | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.025 (b.4) |
| least squares, terms (triple), Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.2) |
| least squares, terms (triple), comparison | 33 | 33 | 0 | 0 | 0 | 100.000% | 0.001 (b.2) |
| least squares, terms (triple), comparison, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.9) |
| least squares, terms (triple), comparison, Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, terms (triple), comparison, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, terms (triple), comparison, constant predictor | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares, terms (triple), constant predictor | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |

By data shape: collinear 235 (100.000%); extreme 229 (100.000%); heavy 222 (100.000%); missing 220 (100.000%); normal 241 (100.000%); skewed 233 (100.000%); ties 228 (100.000%); tiny 260 (100.000%)

### multiple_logistic (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| effect 0 | 107 | 107 | 0 | 0 | 0 | 100.000% | 0.002 (ci_hi.1) |
| effect 0 + group | 102 | 102 | 0 | 0 | 0 | 100.000% | 0.005 (ci_hi.1) |
| effect 0 + group, interactions | 84 | 73 | 11 | 0 | 0 | 100.000% | 0.104 (ci_lo.4) |
| effect 0, interactions | 87 | 86 | 1 | 0 | 0 | 100.000% | 0.009 (ci_lo.2) |
| effect 0.5 | 82 | 82 | 0 | 0 | 0 | 100.000% | 0.001 (p.2) |
| effect 0.5 + group | 92 | 92 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi.1) |
| effect 0.5 + group, interactions | 85 | 76 | 9 | 0 | 0 | 100.000% | 0.019 (ci_lo.10) |
| effect 0.5, interactions | 85 | 84 | 1 | 0 | 0 | 100.000% | 0.015 (z.3) |
| effect 1 | 91 | 91 | 0 | 0 | 0 | 100.000% | 0.014 (ci_lo.3) |
| effect 1 + group | 98 | 98 | 0 | 0 | 0 | 100.000% | 0.002 (p.2) |
| effect 1 + group, interactions | 72 | 59 | 13 | 0 | 0 | 100.000% | 0.013 (b.10) |
| effect 1, interactions | 88 | 88 | 0 | 0 | 0 | 100.000% | 0.021 (z.4) |
| effect 2 | 93 | 93 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo.2) |
| effect 2 + group | 85 | 85 | 0 | 0 | 0 | 100.000% | 0.006 (ci_lo.3) |
| effect 2 + group, interactions | 66 | 53 | 13 | 0 | 0 | 100.000% | 0.063 (ci_lo.2) |
| effect 2, interactions | 84 | 84 | 0 | 0 | 0 | 100.000% | 0.030 (b.3) |

By data shape: extreme 229 (100.000%); normal 250 (100.000%); rare 244 (100.000%); separation 246 (100.000%); ties 215 (100.000%); tiny 217 (100.000%)

### multiple_t (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| mann_whitney, bonferroni | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 10) |
| mann_whitney, fdr_bh | 42 | 42 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 4) |
| mann_whitney, fdr_bky | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 9) |
| mann_whitney, fdr_by | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 4) |
| mann_whitney, hochberg | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 17) |
| mann_whitney, holm_sidak | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 9) |
| mann_whitney, none | 43 | 42 | 1 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 18) |
| mann_whitney, sidak | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 9) |
| paired, bonferroni | 62 | 62 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 14) |
| paired, fdr_bh | 61 | 61 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 9) |
| paired, fdr_bky | 62 | 62 | 0 | 0 | 0 | 100.000% | 0.016 (p_adj.Gene 19) |
| paired, fdr_by | 53 | 53 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 9) |
| paired, hochberg | 65 | 65 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 6) |
| paired, holm_sidak | 54 | 54 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 3) |
| paired, none | 47 | 47 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 2) |
| paired, sidak | 69 | 68 | 1 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 21) |
| pooled, bonferroni | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.001 (p.Gene 27) |
| pooled, fdr_bh | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.Gene 20) |
| pooled, fdr_bky | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.478 (p_adj.Gene 15) |
| pooled, fdr_by | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 9) |
| pooled, hochberg | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.001 (p.Gene 25) |
| pooled, holm_sidak | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.001 (p.Gene 22) |
| pooled, none | 34 | 34 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.Gene 2) |
| pooled, sidak | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 7) |
| student, bonferroni | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 4) |
| student, fdr_bh | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 13) |
| student, fdr_bky | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.004 (p_adj.Gene 13) |
| student, fdr_by | 36 | 35 | 1 | 0 | 0 | 100.000% | 0.000 (p.Gene 21) |
| student, hochberg | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 4) |
| student, holm_sidak | 39 | 39 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 2) |
| student, none | 35 | 35 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 19) |
| student, sidak | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 4) |
| welch, bonferroni | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 10) |
| welch, fdr_bh | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 2) |
| welch, fdr_bky | 34 | 34 | 0 | 0 | 0 | 100.000% | 0.002 (p_adj.Gene 4) |
| welch, fdr_by | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 9) |
| welch, hochberg | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 1) |
| welch, holm_sidak | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 2) |
| welch, none | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 18) |
| welch, sidak | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 4) |

By data shape: constant 167 (100.000%); extreme 185 (100.000%); heavy 135 (100.000%); missing 154 (100.000%); normal 147 (100.000%); skewed 146 (100.000%); ties 167 (100.000%); tiny 162 (100.000%); unbalanced 138 (100.000%)

### nested_anova (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 3 groups, keep | 193 | 193 | 0 | 0 | 0 | 100.000% | 0.190 (lrt_p) |
| 3 groups, nobound | 209 | 209 | 0 | 0 | 0 | 100.000% | 0.108 (p) |
| 3 groups, remove | 197 | 197 | 0 | 0 | 0 | 100.000% | 0.059 (p) |
| 4 groups, keep | 203 | 203 | 0 | 0 | 0 | 100.000% | 0.269 (lrt_p) |
| 4 groups, nobound | 181 | 181 | 0 | 0 | 0 | 100.000% | 0.086 (var_units) |
| 4 groups, remove | 184 | 184 | 0 | 0 | 0 | 100.000% | 0.052 (p) |

By data shape: extreme 134 (100.000%); heavy 157 (100.000%); missing 157 (100.000%); no_within 156 (100.000%); normal 127 (100.000%); ties 140 (100.000%); tiny 135 (100.000%); zero_units 161 (100.000%)

### nested_t (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 2 groups, keep | 366 | 366 | 0 | 0 | 0 | 100.000% | 0.191 (var_within) |
| 2 groups, nobound | 393 | 392 | 1 | 0 | 0 | 100.000% | 0.311 (var_units) |
| 2 groups, remove | 408 | 408 | 0 | 0 | 0 | 100.000% | 0.493 (var_within) |

By data shape: extreme 166 (100.000%); heavy 134 (100.000%); missing 141 (100.000%); no_within 158 (100.000%); normal 144 (100.000%); ties 153 (100.000%); tiny 117 (100.000%); zero_units 154 (100.000%)

### nonlin (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 4pl, profile CI | 82 | 82 | 0 | 0 | 0 | 100.000% | 0.065 (se_HillSlope.A) |
| 4pl, profile CI, HillSlope = 1 | 51 | 50 | 0 | 0 | 1 | 100.000% | 0.011 (b_Bottom.A) |
| 4pl, profile CI, HillSlope shared | 49 | 49 | 0 | 0 | 0 | 100.000% | 0.012 (se_HillSlope.B) |
| 4pl, profile CI, means | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_HillSlope.B) |
| 4pl, profile CI, means, HillSlope = 1 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_Bottom.B) |
| 4pl, profile CI, means, HillSlope shared | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.003 (se_HillSlope.B) |
| 4pl, symmetric CI | 61 | 61 | 0 | 0 | 0 | 100.000% | 0.071 (se_Bottom.A) |
| 4pl, symmetric CI, HillSlope = 1 | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.012 (ci_lo_Bottom.B) |
| 4pl, symmetric CI, HillSlope shared | 44 | 44 | 0 | 0 | 0 | 100.000% | 0.014 (ci_lo_Bottom.A) |
| 4pl, symmetric CI, means | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.003 (ci_lo_Bottom.A) |
| 4pl, symmetric CI, means, HillSlope = 1 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.002 (ci_lo_Bottom.A) |
| 4pl, symmetric CI, means, HillSlope shared | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo_Bottom.B) |
| decay, profile CI | 66 | 66 | 0 | 0 | 0 | 100.000% | 0.007 (se_Plateau.A) |
| decay, profile CI, 1/Y² | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.086 (se_Plateau.A) |
| decay, profile CI, 1/Y², K shared | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.002 (b_Plateau.B) |
| decay, profile CI, 1/Y², Plateau = 10 | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.003 (se_Y0.B) |
| decay, profile CI, K shared | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_Y0.B) |
| decay, profile CI, Plateau = 10 | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.005 (se_K.A) |
| decay, profile CI, means | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_Y0.A) |
| decay, profile CI, means, 1/Y², K shared | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (se_Y0.B) |
| decay, profile CI, means, 1/Y², Plateau = 10 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (se_Y0.B) |
| decay, profile CI, means, K shared | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (ci_lo_Plateau.A) |
| decay, profile CI, means, Plateau = 10 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_Y0.A) |
| decay, symmetric CI | 63 | 63 | 0 | 0 | 0 | 100.000% | 0.013 (ci_lo_Plateau.A) |
| decay, symmetric CI, 1/Y² | 31 | 30 | 0 | 0 | 1 | 100.000% | 0.022 (ci_lo_Plateau.B) |
| decay, symmetric CI, 1/Y², K shared | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.026 (ci_lo_Plateau.A) |
| decay, symmetric CI, 1/Y², Plateau = 10 | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.005 (se_K.A) |
| decay, symmetric CI, K shared | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.042 (se_K.A) |
| decay, symmetric CI, Plateau = 10 | 31 | 31 | 0 | 0 | 0 | 100.000% | 0.008 (se_K.A) |
| decay, symmetric CI, means | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo_Plateau.B) |
| decay, symmetric CI, means, 1/Y² | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.001 (se_K.A) |
| decay, symmetric CI, means, 1/Y², K shared | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo_Plateau.A) |
| decay, symmetric CI, means, K shared | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo_Plateau.A) |
| decay, symmetric CI, means, Plateau = 10 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo_K.A) |
| growth, profile CI | 48 | 48 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_K.A) |
| growth, profile CI, 1/Y² | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (se_Y0.B) |
| growth, profile CI, 1/Y², K shared | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.001 (r2.A) |
| growth, profile CI, 1/Y², Y0 = 10 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (se_K.B) |
| growth, profile CI, K shared | 40 | 40 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_Y0.A) |
| growth, profile CI, Y0 = 10 | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_K.B) |
| growth, profile CI, means | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_K.A) |
| growth, profile CI, means, 1/Y² | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (se_Y0.A) |
| growth, profile CI, means, K shared | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_K.B) |
| growth, profile CI, means, Y0 = 10 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (ci_lo_K.A) |
| growth, symmetric CI | 54 | 54 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo_Y0.A) |
| growth, symmetric CI, 1/Y² | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.001 (se_Y0.A) |
| growth, symmetric CI, 1/Y², K shared | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.005 (r2.B) |
| growth, symmetric CI, 1/Y², Y0 = 10 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.001 (r2.A) |
| growth, symmetric CI, K shared | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.002 (r2.A) |
| growth, symmetric CI, Y0 = 10 | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (se_K.B) |
| growth, symmetric CI, means | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo_Y0.A) |
| growth, symmetric CI, means, 1/Y² | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (se_Y0.A) |
| growth, symmetric CI, means, 1/Y², K shared | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (se_Y0.A) |
| growth, symmetric CI, means, K shared | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo_Y0.B) |
| growth, symmetric CI, means, Y0 = 10 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (se_K.B) |
| mm, profile CI | 77 | 77 | 0 | 0 | 0 | 100.000% | 0.005 (ci_lo_Vmax.B) |
| mm, profile CI, 1/Y² | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (se_Vmax.B) |
| mm, profile CI, 1/Y², Km = 5 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (r2.A) |
| mm, profile CI, 1/Y², Km shared | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (se_Vmax.A) |
| mm, profile CI, Km = 5 | 32 | 32 | 0 | 0 | 0 | 100.000% | 0.005 (ci_hi_Vmax.A) |
| mm, profile CI, Km shared | 50 | 50 | 0 | 0 | 0 | 100.000% | 0.005 (ci_hi_Vmax.A) |
| mm, profile CI, means | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_Vmax.B) |
| mm, profile CI, means, 1/Y² | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (se_Vmax.A) |
| mm, profile CI, means, 1/Y², Km shared | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (se_Vmax.B) |
| mm, profile CI, means, Km = 5 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (ci_hi_Vmax.B) |
| mm, profile CI, means, Km shared | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.003 (ci_hi_Km.B) |
| mm, symmetric CI | 75 | 75 | 0 | 0 | 0 | 100.000% | 0.002 (se_Km.A) |
| mm, symmetric CI, 1/Y² | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo_Km.B) |
| mm, symmetric CI, 1/Y², Km = 5 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (se_Vmax.B) |
| mm, symmetric CI, 1/Y², Km shared | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (se_Vmax.A) |
| mm, symmetric CI, Km = 5 | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo_Vmax.A) |
| mm, symmetric CI, Km shared | 49 | 49 | 0 | 0 | 0 | 100.000% | 0.001 (se_Km.B) |
| mm, symmetric CI, means | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (se_Km.B) |
| mm, symmetric CI, means, 1/Y² | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (se_Km.A) |
| mm, symmetric CI, means, Km = 5 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (se_Vmax.B) |
| mm, symmetric CI, means, Km shared | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (se_Km.A) |
| poly2, profile CI | 92 | 92 | 0 | 0 | 0 | 100.000% | 0.005 (ci_hi_B1.B) |
| poly2, profile CI, B1 = 2 | 44 | 44 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_B0.B) |
| poly2, profile CI, B2 shared | 34 | 34 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_B1.A) |
| poly2, profile CI, means | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_B2.A) |
| poly2, profile CI, means, B1 = 2 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.003 (ci_lo_B0.B) |
| poly2, profile CI, means, B2 shared | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_B1.A) |
| poly2, symmetric CI | 88 | 88 | 0 | 0 | 0 | 100.000% | 0.000 (se_B1.A) |
| poly2, symmetric CI, B1 = 2 | 39 | 39 | 0 | 0 | 0 | 100.000% | 0.000 (b_B0.B) |
| poly2, symmetric CI, B2 shared | 50 | 50 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo_B1.B) |
| poly2, symmetric CI, means | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (se_B2.A) |
| poly2, symmetric CI, means, B1 = 2 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (se_B2.B) |
| poly2, symmetric CI, means, B2 shared | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (se_B2.A) |

By data shape: heavy 298 (100.000%); missing 275 (100.000%); normal 303 (100.000%); replicates 335 (100.000%); ties 333 (100.000%); tiny 324 (100.000%)

### normality (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| lognormal | 89 | 89 | 0 | 0 | 0 | 100.000% | 0.003 (log_ad_p.B) |
| lognormal + likelihood | 115 | 115 | 0 | 0 | 0 | 100.000% | 0.003 (log_ad_p.C) |
| lognormal + likelihood, some tests | 34 | 34 | 0 | 0 | 0 | 100.000% | 0.003 (log_sw_p.A) |
| lognormal, some tests | 36 | 36 | 0 | 0 | 0 | 100.000% | 0.002 (log_ad_p.C) |
| normal | 313 | 313 | 0 | 0 | 0 | 100.000% | 0.007 (dagostino_p.B) |
| normal + likelihood | 278 | 278 | 0 | 0 | 0 | 100.000% | 0.005 (prob_normal.B) |
| normal + likelihood, some tests | 166 | 166 | 0 | 0 | 0 | 100.000% | 0.003 (sw_p.B) |
| normal + lognormal | 248 | 248 | 0 | 0 | 0 | 100.000% | 0.004 (sw_p.A) |
| normal + lognormal + likelihood | 207 | 207 | 0 | 0 | 0 | 100.000% | 0.003 (log_ad_p.A) |
| normal + lognormal + likelihood, some tests | 124 | 124 | 0 | 0 | 0 | 100.000% | 0.002 (log_ad_p.C) |
| normal + lognormal, some tests | 94 | 94 | 0 | 0 | 0 | 100.000% | 0.005 (ad_p.A) |
| normal, some tests | 164 | 164 | 0 | 0 | 0 | 100.000% | 0.003 (ad_p.A) |

By data shape: constant 178 (100.000%); extreme 195 (100.000%); heavy 181 (100.000%); missing 194 (100.000%); normal 176 (100.000%); signs 198 (100.000%); skewed 212 (100.000%); ties 200 (100.000%); tiny 160 (100.000%); unbalanced 174 (100.000%)

### normalize (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| column, 0% first, 100% largest | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, 0% first, 100% last | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, 0% first, 100% mean | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| column, 0% first, 100% sum | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| column, 0% first, 100% value | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, 0% smallest, 100% largest | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, 0% smallest, 100% last | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, 0% smallest, 100% mean | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.0) |
| column, 0% smallest, 100% sum | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| column, 0% smallest, 100% value | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, 0% value, 100% largest | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, 0% value, 100% last | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, 0% value, 100% mean | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, 0% value, 100% sum | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| column, 0% value, 100% value | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, mean_cv, 0% smallest, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_cv_n, 0% smallest, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, mean_cv_n, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, mean_pm, 0% first, 100% mean | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, mean_pm, 0% first, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, mean_pm, 0% smallest, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| column, mean_pm, 0% value, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, mean_sd, 0% first, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_sd, 0% first, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_sd, 0% smallest, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, mean_sd, 0% value, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, mean_sd, 0% value, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_sd_n, 0% first, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_sd_n, 0% first, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_sd_n, 0% value, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, mean_sem, 0% first, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, mean_sem, 0% first, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, mean_sem, 0% first, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| column, mean_sem, 0% smallest, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, mean_sem, 0% value, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_sem, 0% value, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_sem_n, 0% smallest, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_ul, 0% first, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, mean_ul, 0% value, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, 0% first, 100% largest | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, 0% first, 100% last | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, 0% first, 100% sum | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| grouped, 0% first, 100% value | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, 0% smallest, 100% largest | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, 0% smallest, 100% last | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, 0% smallest, 100% mean | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| grouped, 0% smallest, 100% sum | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| grouped, 0% smallest, 100% value | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, 0% value, 100% largest | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, 0% value, 100% last | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, 0% value, 100% mean | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| grouped, 0% value, 100% sum | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| grouped, 0% value, 100% value | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, mean_cv, 0% value, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, mean_cv_n, 0% smallest, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, mean_cv_n, 0% smallest, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, mean_cv_n, 0% smallest, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, mean_cv_n, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, mean_cv_n, 0% value, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, mean_pm, 0% value, 100% last | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, mean_pm, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, mean_sd, 0% first, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, mean_sd, 0% smallest, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, mean_sd, 0% smallest, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.1) |
| grouped, mean_sd, 0% value, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, mean_sem, 0% first, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, mean_sem, 0% smallest, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, mean_sem, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, mean_sem_n, 0% first, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, mean_sem_n, 0% smallest, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, mean_sem_n, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, replicates, 0% first, 100% largest | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, replicates, 0% first, 100% last | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| grouped, replicates, 0% first, 100% mean | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| grouped, replicates, 0% first, 100% sum | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| grouped, replicates, 0% first, 100% value | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, replicates, 0% smallest, 100% largest | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, replicates, 0% smallest, 100% last | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, replicates, 0% smallest, 100% mean | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.0) |
| grouped, replicates, 0% smallest, 100% sum | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.1) |
| grouped, replicates, 0% smallest, 100% value | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, replicates, 0% value, 100% largest | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, replicates, 0% value, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, replicates, 0% value, 100% mean | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| grouped, replicates, 0% value, 100% sum | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| grouped, replicates, 0% value, 100% value | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, 0% first, 100% largest | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, 0% first, 100% last | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, 0% first, 100% mean | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, 0% first, 100% sum | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, 0% first, 100% value | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, 0% smallest, 100% largest | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, 0% smallest, 100% last | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, 0% smallest, 100% mean | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.10) |
| xy, 0% smallest, 100% sum | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, 0% smallest, 100% value | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, 0% value, 100% largest | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, 0% value, 100% last | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, 0% value, 100% mean | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, 0% value, 100% sum | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| xy, 0% value, 100% value | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_cv, 0% first, 100% largest | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_cv, 0% first, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_cv, 0% smallest, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.5) |
| xy, mean_cv, 0% value, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_cv, 0% value, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_cv, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_cv, 0% value, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_cv, 0% value, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_cv_n, 0% first, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_cv_n, 0% first, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_cv_n, 0% smallest, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_cv_n, 0% smallest, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_cv_n, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_cv_n, 0% value, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, mean_pm, 0% first, 100% sum | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| xy, mean_pm, 0% first, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_sd, 0% smallest, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_sd, 0% smallest, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| xy, mean_sd, 0% value, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_sd_n, 0% smallest, 100% mean | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_sd_n, 0% value, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_sd_n, 0% value, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_sem, 0% first, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_sem, 0% smallest, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_sem, 0% value, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_sem, 0% value, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_sem_n, 0% first, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_sem_n, 0% smallest, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_sem_n, 0% smallest, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_sem_n, 0% smallest, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| xy, mean_sem_n, 0% value, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_sem_n, 0% value, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_ul, 0% first, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_ul, 0% smallest, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| xy, mean_ul, 0% value, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_ul, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_ul, 0% value, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, replicates, 0% first, 100% largest | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, replicates, 0% first, 100% last | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, replicates, 0% first, 100% mean | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.10) |
| xy, replicates, 0% first, 100% sum | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, replicates, 0% first, 100% value | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, replicates, 0% smallest, 100% largest | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, replicates, 0% smallest, 100% last | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, replicates, 0% smallest, 100% mean | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.10) |
| xy, replicates, 0% smallest, 100% sum | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.0) |
| xy, replicates, 0% smallest, 100% value | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, replicates, 0% value, 100% largest | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, replicates, 0% value, 100% last | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, replicates, 0% value, 100% mean | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| xy, replicates, 0% value, 100% sum | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| xy, replicates, 0% value, 100% value | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |

By data shape: extreme 78 (100.000%); missing 72 (100.000%); normal 78 (100.000%); replicates 76 (100.000%); signs 91 (100.000%); summary 85 (100.000%); ties 64 (100.000%); tiny 80 (100.000%); unit 76 (100.000%)

### one_sample (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| Wilcoxon | 297 | 297 | 0 | 0 | 0 | 100.000% | 0.333 (p.B) |
| Wilcoxon (Pratt) | 313 | 313 | 0 | 0 | 0 | 100.000% | 0.001 (p.A) |
| t | 661 | 661 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.A) |
| t on logarithms | 598 | 598 | 0 | 0 | 0 | 100.000% | 0.000 (p.A) |

By data shape: constant 181 (100.000%); dataset 1 (100.000%); extreme 200 (100.000%); heavy 183 (100.000%); missing 192 (100.000%); normal 190 (100.000%); signs 201 (100.000%); skewed 170 (100.000%); ties 183 (100.000%); tiny 180 (100.000%); unbalanced 188 (100.000%)

### outliers (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| grubbs | 301 | 301 | 0 | 0 | 0 | 100.000% | 0.000 (gcrit.0) |
| iterative | 293 | 293 | 0 | 0 | 0 | 100.000% | 0.000 (outsum.1) |
| rout | 340 | 340 | 0 | 0 | 0 | 100.000% | 0.000 (pmin.0) |

By data shape: extreme 162 (100.000%); normal 167 (100.000%); one 147 (100.000%); ties 159 (100.000%); tiny 149 (100.000%); two 150 (100.000%)

### pca (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| center, fixed | 146 | 141 | 5 | 0 | 0 | 100.000% | 0.003 (vec.1.5) |
| center, kaiser | 151 | 147 | 4 | 0 | 0 | 100.000% | 0.007 (vec.2.4) |
| center, parallel | 131 | 126 | 5 | 0 | 0 | 100.000% | 0.017 (vec.3.4) |
| center, threshold | 134 | 128 | 6 | 0 | 0 | 100.000% | 0.004 (vec.4.5) |
| center, variance | 141 | 138 | 3 | 0 | 0 | 100.000% | 0.059 (vec.2.2) |
| standardize, fixed | 153 | 150 | 3 | 0 | 0 | 100.000% | 0.008 (load.1.4) |
| standardize, kaiser | 118 | 116 | 2 | 0 | 0 | 100.000% | 0.000 (score2.18) |
| standardize, parallel | 134 | 131 | 3 | 0 | 0 | 100.000% | 0.000 (score2.7) |
| standardize, threshold | 146 | 141 | 5 | 0 | 0 | 100.000% | 0.001 (score2.35) |
| standardize, variance | 147 | 142 | 5 | 0 | 0 | 100.000% | 0.001 (prop.4) |

By data shape: constant 182 (100.000%); extreme 199 (100.000%); heavy 168 (100.000%); missing 161 (100.000%); normal 187 (100.000%); skewed 169 (100.000%); ties 162 (100.000%); tiny 173 (100.000%)

### prune (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| average every 2 | 93 | 93 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| average every 3 | 84 | 84 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| average every 4 | 72 | 72 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| range (both) | 67 | 67 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| range (max) | 51 | 51 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| range (min) | 49 | 49 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| range (none) | 51 | 51 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.13) |

By data shape: duplicates 83 (100.000%); extreme 75 (100.000%); missing 72 (100.000%); normal 65 (100.000%); replicates 82 (100.000%); unsorted 90 (100.000%)

### pstack (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| bonferroni | 74 | 74 | 0 | 0 | 0 | 100.000% | 0.000 (discoveries) |
| fdr_bh | 96 | 96 | 0 | 0 | 0 | 100.000% | 0.000 (adj.15) |
| fdr_bky | 88 | 88 | 0 | 0 | 0 | 100.000% | 0.000 (adj.8) |
| fdr_by | 89 | 89 | 0 | 0 | 0 | 100.000% | 0.000 (adj.1) |
| hochberg | 90 | 90 | 0 | 0 | 0 | 100.000% | 0.000 (discoveries) |
| holm | 79 | 79 | 0 | 0 | 0 | 100.000% | 0.000 (discoveries) |
| holm_sidak | 90 | 90 | 0 | 0 | 0 | 100.000% | 0.000 (adj.1) |
| sidak | 94 | 94 | 0 | 0 | 0 | 100.000% | 0.000 (adj.5) |

By data shape: mixed 156 (100.000%); null 196 (100.000%); strong 181 (100.000%); ties 167 (100.000%)

### roc (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| score CI, exact intervals | 357 | 357 | 0 | 0 | 0 | 100.000% | 0.997 (youden_cutoff) |
| score CI, wilson intervals | 370 | 370 | 0 | 0 | 0 | 100.000% | 0.998 (youden_cutoff) |
| wald CI, exact intervals | 312 | 312 | 0 | 0 | 0 | 100.000% | 0.997 (youden_cutoff) |
| wald CI, wilson intervals | 362 | 362 | 0 | 0 | 0 | 100.000% | 0.999 (youden_cutoff) |

By data shape: constant 148 (100.000%); extreme 163 (100.000%); heavy 147 (100.000%); missing 126 (100.000%); normal 157 (100.000%); signs 117 (100.000%); skewed 133 (100.000%); ties 141 (100.000%); tiny 138 (100.000%); unbalanced 131 (100.000%)

### row_stats (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| entire row | 700 | 700 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.2) |

By data shape: extreme 149 (100.000%); missing 131 (100.000%); normal 143 (100.000%); single 147 (100.000%); ties 130 (100.000%)

### select_transform (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| filter Age > 200, 0 new, all variables | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (variables) |
| filter Age > 200, 0 new, some variables | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (variables) |
| filter Age > 200, 1 new, all variables | 33 | 33 | 0 | 0 | 0 | 100.000% | 0.000 (variables) |
| filter Age > 200, 1 new, some variables | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (variables) |
| filter Age > 200, 2 new, all variables | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (variables) |
| filter Age > 200, 2 new, some variables | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (variables) |
| filter Age > 40 AND Weight < 80, 0 new, all variables | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.6.0.9) |
| filter Age > 40 AND Weight < 80, 0 new, some variables | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| filter Age > 40 AND Weight < 80, 1 new, all variables | 36 | 36 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.1) |
| filter Age > 40 AND Weight < 80, 1 new, some variables | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| filter Age > 40 AND Weight < 80, 2 new, all variables | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.5) |
| filter Age > 40 AND Weight < 80, 2 new, some variables | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.9) |
| filter Age > 45, 0 new, all variables | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.6.0.9) |
| filter Age > 45, 0 new, some variables | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (variables) |
| filter Age > 45, 1 new, all variables | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.9) |
| filter Age > 45, 1 new, some variables | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.7) |
| filter Age > 45, 2 new, all variables | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.9) |
| filter Age > 45, 2 new, some variables | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.1) |
| filter Body_mass < 25, 0 new, all variables | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.6.0.9) |
| filter Body_mass < 25, 0 new, some variables | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| filter Body_mass < 25, 1 new, all variables | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.0) |
| filter Body_mass < 25, 1 new, some variables | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| filter Body_mass < 25, 2 new, all variables | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.9) |
| filter Body_mass < 25, 2 new, some variables | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.4) |
| filter Dose >= 2 OR Treated == 1, 0 new, all variables | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.6.0.7) |
| filter Dose >= 2 OR Treated == 1, 0 new, some variables | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| filter Dose >= 2 OR Treated == 1, 1 new, all variables | 36 | 36 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.9) |
| filter Dose >= 2 OR Treated == 1, 1 new, some variables | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.6) |
| filter Dose >= 2 OR Treated == 1, 2 new, all variables | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.0) |
| filter Dose >= 2 OR Treated == 1, 2 new, some variables | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.1) |
| filter none, 0 new, all variables | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.6.0.9) |
| filter none, 0 new, some variables | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| filter none, 1 new, all variables | 43 | 43 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.1) |
| filter none, 1 new, some variables | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.7) |
| filter none, 2 new, all variables | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.9) |
| filter none, 2 new, some variables | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.9) |

By data shape: normal 162 (100.000%); ties 153 (100.000%); tiny 152 (100.000%)

### smooth (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| d1, 0 neighbors, degree 0 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| d1, 0 neighbors, degree 0, smoothed first | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.10) |
| d1, 0 neighbors, degree 2 | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| d1, 0 neighbors, degree 2, smoothed first | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.23) |
| d1, 0 neighbors, degree 4 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| d1, 0 neighbors, degree 4, smoothed first | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| d1, 0 neighbors, degree 6 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| d1, 0 neighbors, degree 6, smoothed first | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| d1, 1 neighbors, degree 0 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| d1, 1 neighbors, degree 0, smoothed first | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| d1, 1 neighbors, degree 2 | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| d1, 1 neighbors, degree 2, smoothed first | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.10) |
| d1, 1 neighbors, degree 4 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| d1, 1 neighbors, degree 4, smoothed first | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| d1, 1 neighbors, degree 6 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| d1, 1 neighbors, degree 6, smoothed first | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| d1, 2 neighbors, degree 0 | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.10) |
| d1, 2 neighbors, degree 0, smoothed first | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.15) |
| d1, 2 neighbors, degree 2 | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| d1, 2 neighbors, degree 2, smoothed first | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.13) |
| d1, 2 neighbors, degree 4 | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.13) |
| d1, 2 neighbors, degree 4, smoothed first | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| d1, 2 neighbors, degree 6 | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.12) |
| d1, 2 neighbors, degree 6, smoothed first | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.001 (y.0.0.2) |
| d1, 3 neighbors, degree 0 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| d1, 3 neighbors, degree 0, smoothed first | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.17) |
| d1, 3 neighbors, degree 2 | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.18) |
| d1, 3 neighbors, degree 2, smoothed first | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.13) |
| d1, 3 neighbors, degree 4 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| d1, 3 neighbors, degree 4, smoothed first | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.20) |
| d1, 3 neighbors, degree 6 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| d1, 3 neighbors, degree 6, smoothed first | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| d1, 5 neighbors, degree 0 | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| d1, 5 neighbors, degree 0, smoothed first | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| d1, 5 neighbors, degree 2 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| d1, 5 neighbors, degree 2, smoothed first | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.17) |
| d1, 5 neighbors, degree 4 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.14) |
| d1, 5 neighbors, degree 4, smoothed first | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.001 (y.0.0.14) |
| d1, 5 neighbors, degree 6 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| d1, 5 neighbors, degree 6, smoothed first | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.006 (y.0.0.16) |
| d2, 0 neighbors, degree 0 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.16) |
| d2, 0 neighbors, degree 0, smoothed first | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| d2, 0 neighbors, degree 2 | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.15) |
| d2, 0 neighbors, degree 2, smoothed first | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.15) |
| d2, 0 neighbors, degree 4 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.11) |
| d2, 0 neighbors, degree 4, smoothed first | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| d2, 0 neighbors, degree 6 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.21) |
| d2, 0 neighbors, degree 6, smoothed first | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| d2, 1 neighbors, degree 0 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| d2, 1 neighbors, degree 0, smoothed first | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.11) |
| d2, 1 neighbors, degree 2 | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.11) |
| d2, 1 neighbors, degree 2, smoothed first | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.20) |
| d2, 1 neighbors, degree 4 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.10) |
| d2, 1 neighbors, degree 4, smoothed first | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| d2, 1 neighbors, degree 6 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| d2, 1 neighbors, degree 6, smoothed first | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| d2, 2 neighbors, degree 0 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| d2, 2 neighbors, degree 0, smoothed first | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.21) |
| d2, 2 neighbors, degree 2 | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| d2, 2 neighbors, degree 2, smoothed first | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.19) |
| d2, 2 neighbors, degree 4 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| d2, 2 neighbors, degree 4, smoothed first | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| d2, 2 neighbors, degree 6 | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| d2, 2 neighbors, degree 6, smoothed first | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.18) |
| d2, 3 neighbors, degree 0 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.15) |
| d2, 3 neighbors, degree 0, smoothed first | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.15) |
| d2, 3 neighbors, degree 2 | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.16) |
| d2, 3 neighbors, degree 2, smoothed first | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.19) |
| d2, 3 neighbors, degree 4 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| d2, 3 neighbors, degree 4, smoothed first | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| d2, 3 neighbors, degree 6 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.17) |
| d2, 3 neighbors, degree 6, smoothed first | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.10) |
| d2, 5 neighbors, degree 0 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.10) |
| d2, 5 neighbors, degree 0, smoothed first | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| d2, 5 neighbors, degree 2 | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.12) |
| d2, 5 neighbors, degree 2, smoothed first | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| d2, 5 neighbors, degree 4 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| d2, 5 neighbors, degree 4, smoothed first | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.20) |
| d2, 5 neighbors, degree 6 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| d2, 5 neighbors, degree 6, smoothed first | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.002 (y.0.0.5) |
| integral, 0 neighbors, degree 0 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| integral, 0 neighbors, degree 0, smoothed first | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| integral, 0 neighbors, degree 2 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| integral, 0 neighbors, degree 2, smoothed first | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| integral, 0 neighbors, degree 4 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| integral, 0 neighbors, degree 4, smoothed first | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| integral, 0 neighbors, degree 6 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| integral, 0 neighbors, degree 6, smoothed first | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.11) |
| integral, 1 neighbors, degree 0 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| integral, 1 neighbors, degree 0, smoothed first | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.15) |
| integral, 1 neighbors, degree 2 | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| integral, 1 neighbors, degree 2, smoothed first | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.16) |
| integral, 1 neighbors, degree 4 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| integral, 1 neighbors, degree 4, smoothed first | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| integral, 1 neighbors, degree 6 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| integral, 1 neighbors, degree 6, smoothed first | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.21) |
| integral, 2 neighbors, degree 0 | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| integral, 2 neighbors, degree 0, smoothed first | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| integral, 2 neighbors, degree 2 | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| integral, 2 neighbors, degree 2, smoothed first | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.001 (y.0.0.3) |
| integral, 2 neighbors, degree 4 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| integral, 2 neighbors, degree 4, smoothed first | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| integral, 2 neighbors, degree 6 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| integral, 2 neighbors, degree 6, smoothed first | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| integral, 3 neighbors, degree 0 | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| integral, 3 neighbors, degree 0, smoothed first | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.10) |
| integral, 3 neighbors, degree 2 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.13) |
| integral, 3 neighbors, degree 2, smoothed first | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| integral, 3 neighbors, degree 4 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| integral, 3 neighbors, degree 4, smoothed first | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| integral, 3 neighbors, degree 6 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| integral, 3 neighbors, degree 6, smoothed first | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| integral, 5 neighbors, degree 0 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| integral, 5 neighbors, degree 0, smoothed first | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.10) |
| integral, 5 neighbors, degree 2 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| integral, 5 neighbors, degree 2, smoothed first | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| integral, 5 neighbors, degree 4 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| integral, 5 neighbors, degree 4, smoothed first | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| integral, 5 neighbors, degree 6 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| integral, 5 neighbors, degree 6, smoothed first | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.002 (y.1.0.4) |
| smooth, 0 neighbors, degree 0 | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| smooth, 0 neighbors, degree 2 | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.17) |
| smooth, 0 neighbors, degree 4 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| smooth, 0 neighbors, degree 6 | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| smooth, 1 neighbors, degree 0 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| smooth, 1 neighbors, degree 2 | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.20) |
| smooth, 1 neighbors, degree 4 | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| smooth, 1 neighbors, degree 6 | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| smooth, 2 neighbors, degree 0 | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.16) |
| smooth, 2 neighbors, degree 2 | 45 | 45 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| smooth, 2 neighbors, degree 4 | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| smooth, 2 neighbors, degree 6 | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.19) |
| smooth, 3 neighbors, degree 0 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| smooth, 3 neighbors, degree 2 | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.12) |
| smooth, 3 neighbors, degree 4 | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.11) |
| smooth, 3 neighbors, degree 6 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.001 (y.0.0.21) |
| smooth, 5 neighbors, degree 0 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.18) |
| smooth, 5 neighbors, degree 2 | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| smooth, 5 neighbors, degree 4 | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.001 (y.0.0.0) |
| smooth, 5 neighbors, degree 6 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.002 (y.1.0.11) |

By data shape: constant 127 (100.000%); duplicates 123 (100.000%); extreme 122 (100.000%); missing 128 (100.000%); normal 150 (100.000%); replicates 113 (100.000%); tiny 136 (100.000%); unequal 140 (100.000%); unsorted 128 (100.000%)

### survival (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 3 curves | 311 | 311 | 0 | 0 | 0 | 100.000% | 0.000 (trend_chi2) |
| 3 curves + pairwise | 281 | 281 | 0 | 0 | 0 | 100.000% | 0.233 (pw_padj.A-C) |
| 4 curves | 301 | 301 | 0 | 0 | 0 | 100.000% | 0.001 (lr_p) |
| 4 curves + pairwise | 294 | 294 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.A-D) |
| one curve | 556 | 556 | 0 | 0 | 0 | 100.000% | 0.000 (km_lo.A.1) |
| two curves | 595 | 595 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |

By data shape: dataset 3 (100.000%); exp 403 (100.000%); heavy_censor 398 (100.000%); no_censor 369 (100.000%); ties 393 (100.000%); tiny 399 (100.000%); unbalanced 373 (100.000%)

### transform (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| column, Y abs, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| column, Y abs, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| column, Y abs, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, Y abs, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y asin, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| column, Y asin, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| column, Y asin, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| column, Y asin, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| column, Y cos, X inv | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| column, Y cos, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y exp, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| column, Y exp, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y exp10, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| column, Y exp10, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| column, Y exp10, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| column, Y exp2, X inv | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| column, Y exp2, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y exp2, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y exp2, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y exp2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y exp2, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| column, Y exp2, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, Y inv, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| column, Y inv, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| column, Y k_div_y, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y k_div_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| column, Y k_div_y, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, Y k_div_y, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| column, Y k_div_y, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| column, Y k_minus_y, X inv | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| column, Y k_minus_y, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| column, Y k_minus_y, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| column, Y k_minus_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| column, Y k_minus_y, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| column, Y k_minus_y, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y ln, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, Y ln, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| column, Y log, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y log, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| column, Y log2, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| column, Y log2, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, Y logit, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| column, Y logit, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y logit, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y logit, X x_plus_k | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| column, Y neglog, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| column, Y neglog, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| column, Y neglog, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, Y neglog, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y neglog, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y none, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| column, Y probit, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y probit, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| column, Y probit, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| column, Y probit, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y probit, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y probit, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y probit, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y rank, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| column, Y rank, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| column, Y rank, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y round_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y round_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y round_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| column, Y round_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| column, Y sin, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| column, Y sin, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (y.1.0.0) |
| column, Y sin, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| column, Y sqrt, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| column, Y sqrt, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| column, Y tan, X inv | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y tan, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| column, Y tan, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| column, Y tan, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y tan, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y user, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| column, Y user, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y user, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y x_minus_y, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| column, Y y2, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, Y y2, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| column, Y y_div_k, X inv | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, Y y_div_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| column, Y y_div_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| column, Y y_div_x, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| column, Y y_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| column, Y y_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, Y y_minus_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| column, Y y_minus_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, Y y_minus_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y y_minus_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y y_minus_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| column, Y y_minus_x, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| column, Y y_minus_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| column, Y y_plus_k, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| column, Y y_plus_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| column, Y y_plus_k, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, Y y_plus_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| column, Y y_plus_x, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y y_plus_x, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| column, Y y_pow_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| column, Y y_pow_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, Y y_pow_k, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| column, Y y_times_x, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| column, Y y_times_x, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| column, Y zscore, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, eadie_hofstee | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, hanes_woolf | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| column, hill | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, lineweaver_burk | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| column, log_log | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, mean_cv, Y user, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| column, mean_cv, Y y_div_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| column, mean_cv, Y y_times_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.5) |
| column, mean_cv, hill | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.4) |
| column, mean_cv, lineweaver_burk | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| column, mean_cv, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| column, mean_cv_n, Y sqrt, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| column, mean_cv_n, Y y2, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| column, mean_cv_n, Y y_pow_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| column, mean_cv_n, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| column, mean_cv_n, scatchard | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| column, mean_pm, Y log, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| column, mean_pm, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| column, mean_pm, hill | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.7) |
| column, mean_pm, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.8) |
| column, mean_sd, Y round_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.5) |
| column, mean_sd, Y tan, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| column, mean_sd, Y y_minus_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| column, mean_sd, Y zscore, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| column, mean_sd, eadie_hofstee | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| column, mean_sd, scatchard | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| column, mean_sd_n, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| column, mean_sd_n, hill | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.4) |
| column, mean_sd_n, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.4) |
| column, mean_sem, Y logit, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| column, mean_sem, Y x_minus_y, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.5) |
| column, mean_sem, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| column, mean_sem, hill | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.8) |
| column, mean_sem_n, Y exp10, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| column, mean_sem_n, Y probit, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.8) |
| column, mean_sem_n, Y rank, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| column, mean_sem_n, Y round_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.6) |
| column, mean_sem_n, Y y_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| column, mean_sem_n, Y y_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.7) |
| column, mean_sem_n, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| column, mean_ul, Y round_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.8) |
| column, mean_ul, Y y_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.4) |
| column, mean_ul, Y y_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.3) |
| column, mean_ul, eadie_hofstee | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| column, mean_ul, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.3) |
| column, scatchard | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, Y abs, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, Y asin, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| grouped, Y asin, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| grouped, Y asin, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| grouped, Y cos, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| grouped, Y cos, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.10) |
| grouped, Y exp, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| grouped, Y exp10, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, Y exp10, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| grouped, Y exp10, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| grouped, Y exp2, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, Y inv, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, Y k_div_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, Y k_div_y, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| grouped, Y k_div_y, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| grouped, Y log, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| grouped, Y log2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| grouped, Y log2, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| grouped, Y logit, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| grouped, Y logit, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| grouped, Y neglog, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| grouped, Y neglog, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| grouped, Y none, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| grouped, Y probit, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| grouped, Y probit, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, Y rank, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| grouped, Y round_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| grouped, Y sqrt, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| grouped, Y user, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| grouped, Y user, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| grouped, Y user, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| grouped, Y x_minus_y, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| grouped, Y x_minus_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| grouped, Y x_minus_y, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| grouped, Y y2, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| grouped, Y y_div_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, Y y_div_x, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| grouped, Y y_div_x, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| grouped, Y y_div_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| grouped, Y y_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| grouped, Y y_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| grouped, Y y_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| grouped, Y y_minus_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| grouped, Y y_minus_x, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| grouped, Y y_plus_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, Y y_plus_k, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| grouped, Y y_plus_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| grouped, Y y_plus_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| grouped, Y y_plus_x, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| grouped, Y y_pow_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| grouped, Y y_pow_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, Y zscore, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| grouped, Y zscore, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| grouped, Y zscore, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| grouped, Y zscore, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| grouped, eadie_hofstee | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| grouped, hanes_woolf | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| grouped, hill | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, lineweaver_burk | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| grouped, log_log | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, mean_cv, Y sin, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| grouped, mean_cv, Y y_minus_x, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| grouped, mean_cv, Y y_minus_x, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| grouped, mean_cv, hanes_woolf | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.4) |
| grouped, mean_cv, lineweaver_burk | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| grouped, mean_cv, log_log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.3) |
| grouped, mean_cv_n, Y y_plus_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| grouped, mean_cv_n, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| grouped, mean_cv_n, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| grouped, mean_cv_n, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| grouped, mean_pm, Y rank, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.5) |
| grouped, mean_pm, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| grouped, mean_pm, lineweaver_burk | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| grouped, mean_sd, Y asin, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| grouped, mean_sd, Y logit, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| grouped, mean_sd, Y sqrt, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| grouped, mean_sd, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| grouped, mean_sd, hanes_woolf | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| grouped, mean_sd, lineweaver_burk | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| grouped, mean_sd, scatchard | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| grouped, mean_sd_n, Y log, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.8) |
| grouped, mean_sd_n, Y probit, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| grouped, mean_sd_n, Y rank, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.8) |
| grouped, mean_sd_n, Y round_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.4) |
| grouped, mean_sd_n, Y x_minus_y, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| grouped, mean_sd_n, eadie_hofstee | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| grouped, mean_sd_n, lineweaver_burk | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| grouped, mean_sd_n, scatchard | 3 | 0 | 3 | 0 | 0 | 100.000% | - |
| grouped, mean_sem, Y cos, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| grouped, mean_sem, hanes_woolf | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.7) |
| grouped, mean_sem, hill | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| grouped, mean_sem_n, Y tan, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| grouped, mean_sem_n, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| grouped, mean_sem_n, hill | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| grouped, mean_ul, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| grouped, replicates, Y abs, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.2) |
| grouped, replicates, Y abs, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.1) |
| grouped, replicates, Y asin, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| grouped, replicates, Y cos, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| grouped, replicates, Y exp10, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| grouped, replicates, Y exp2, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| grouped, replicates, Y exp2, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.4) |
| grouped, replicates, Y exp2, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| grouped, replicates, Y inv, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, replicates, Y inv, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| grouped, replicates, Y k_div_y, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| grouped, replicates, Y k_div_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, Y k_div_y, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, Y k_minus_y, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| grouped, replicates, Y ln, X inv | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.6) |
| grouped, replicates, Y ln, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, Y ln, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.8) |
| grouped, replicates, Y log, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| grouped, replicates, Y log, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| grouped, replicates, Y log2, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.2) |
| grouped, replicates, Y log2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| grouped, replicates, Y log2, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, replicates, Y logit, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.8) |
| grouped, replicates, Y logit, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| grouped, replicates, Y neglog, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, Y neglog, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.7) |
| grouped, replicates, Y none, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| grouped, replicates, Y none, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| grouped, replicates, Y probit, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| grouped, replicates, Y probit, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, replicates, Y rank, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.5) |
| grouped, replicates, Y rank, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, replicates, Y rank, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| grouped, replicates, Y round_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.3) |
| grouped, replicates, Y sin, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.5) |
| grouped, replicates, Y sqrt, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.7) |
| grouped, replicates, Y sqrt, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.6) |
| grouped, replicates, Y sqrt, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.6) |
| grouped, replicates, Y tan, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| grouped, replicates, Y user, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| grouped, replicates, Y user, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| grouped, replicates, Y x_minus_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| grouped, replicates, Y x_minus_y, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| grouped, replicates, Y y2, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| grouped, replicates, Y y2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.7) |
| grouped, replicates, Y y2, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, Y y_div_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.7) |
| grouped, replicates, Y y_div_x, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.7) |
| grouped, replicates, Y y_div_x, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, replicates, Y y_div_x, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, Y y_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| grouped, replicates, Y y_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| grouped, replicates, Y y_minus_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| grouped, replicates, Y y_minus_k, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.7) |
| grouped, replicates, Y y_minus_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, replicates, Y y_minus_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| grouped, replicates, Y y_minus_x, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| grouped, replicates, Y y_minus_x, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.2) |
| grouped, replicates, Y y_plus_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| grouped, replicates, Y y_plus_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| grouped, replicates, Y y_plus_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| grouped, replicates, Y y_plus_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| grouped, replicates, Y y_pow_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| grouped, replicates, Y y_pow_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.3) |
| grouped, replicates, Y y_pow_k, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| grouped, replicates, Y y_times_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.7) |
| grouped, replicates, Y zscore, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.2) |
| grouped, replicates, Y zscore, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| grouped, replicates, eadie_hofstee | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| grouped, replicates, hanes_woolf | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| grouped, replicates, hill | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| grouped, replicates, lineweaver_burk | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, replicates, log_log | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| grouped, replicates, scatchard | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| grouped, scatchard | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y abs, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| xy, Y abs, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y abs, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, Y asin, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, Y asin, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| xy, Y asin, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, Y cos, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, Y cos, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, Y cos, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y exp, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, Y exp, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| xy, Y exp, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y exp10, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| xy, Y exp10, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, Y exp10, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| xy, Y exp10, X x_k | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| xy, Y exp2, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| xy, Y inv, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y inv, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y inv, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y k_div_y, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| xy, Y k_div_y, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y k_div_y, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, Y k_minus_y, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| xy, Y k_minus_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| xy, Y k_minus_y, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, Y k_minus_y, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, Y k_minus_y, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| xy, Y ln, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y ln, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y ln, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| xy, Y log, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, Y log, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, Y log2, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y log2, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| xy, Y log2, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| xy, Y log2, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y logit, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y logit, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| xy, Y neglog, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y neglog, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| xy, Y neglog, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| xy, Y neglog, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| xy, Y none, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, Y none, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y none, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y probit, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| xy, Y probit, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y probit, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, Y probit, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y probit, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| xy, Y rank, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y rank, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| xy, Y rank, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y rank, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| xy, Y round_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| xy, Y round_k, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| xy, Y round_k, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, Y sin, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| xy, Y sin, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| xy, Y sin, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| xy, Y sqrt, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| xy, Y sqrt, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| xy, Y sqrt, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| xy, Y tan, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, Y tan, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, Y user, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y user, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| xy, Y user, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, Y user, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| xy, Y user, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, Y x_minus_y, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y y2, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, Y y2, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, Y y_div_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, Y y_div_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| xy, Y y_div_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y y_div_k, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| xy, Y y_div_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| xy, Y y_div_x, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y y_div_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, Y y_div_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, Y y_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| xy, Y y_minus_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| xy, Y y_minus_k, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, Y y_minus_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, Y y_minus_x, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, Y y_minus_x, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| xy, Y y_minus_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, Y y_plus_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y y_plus_k, X none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| xy, Y y_plus_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y y_plus_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, Y y_plus_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| xy, Y y_plus_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| xy, Y y_pow_k, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, Y y_pow_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| xy, Y y_times_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y y_times_x, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, Y y_times_x, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, Y y_times_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, Y zscore, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| xy, eadie_hofstee | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, hanes_woolf | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, hill | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, lineweaver_burk | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, log_log | 31 | 31 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, mean_cv, Y neglog, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| xy, mean_cv, Y y_div_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, mean_cv, Y y_minus_x, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.5) |
| xy, mean_cv, hill | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.4) |
| xy, mean_cv, lineweaver_burk | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| xy, mean_cv, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| xy, mean_cv_n, Y exp2, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_cv_n, Y ln, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.8) |
| xy, mean_cv_n, Y neglog, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.7) |
| xy, mean_cv_n, Y rank, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_cv_n, Y y_div_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| xy, mean_cv_n, Y y_minus_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| xy, mean_cv_n, Y y_plus_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| xy, mean_cv_n, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| xy, mean_cv_n, hanes_woolf | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_cv_n, hill | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_cv_n, lineweaver_burk | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_pm, Y cos, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| xy, mean_pm, Y sqrt, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, mean_pm, Y y2, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.8) |
| xy, mean_pm, Y y2, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.3) |
| xy, mean_pm, eadie_hofstee | 3 | 0 | 3 | 0 | 0 | 100.000% | - |
| xy, mean_pm, scatchard | 3 | 0 | 3 | 0 | 0 | 100.000% | - |
| xy, mean_sd, Y cos, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| xy, mean_sd, Y k_minus_y, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| xy, mean_sd, Y log2, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.7) |
| xy, mean_sd, Y sin, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.4) |
| xy, mean_sd, Y sqrt, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.8) |
| xy, mean_sd, Y y_minus_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, mean_sd, Y y_minus_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, mean_sd, Y y_plus_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.6) |
| xy, mean_sd, Y y_pow_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_sd, eadie_hofstee | 3 | 0 | 3 | 0 | 0 | 100.000% | - |
| xy, mean_sd, scatchard | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| xy, mean_sd_n, Y cos, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.2) |
| xy, mean_sd_n, Y exp10, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.10) |
| xy, mean_sd_n, Y k_div_y, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.8) |
| xy, mean_sd_n, Y k_minus_y, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_sd_n, Y y2, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.7) |
| xy, mean_sd_n, Y y2, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.6) |
| xy, mean_sd_n, Y y_pow_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.5) |
| xy, mean_sd_n, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| xy, mean_sd_n, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.4) |
| xy, mean_sd_n, hill | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.6) |
| xy, mean_sd_n, scatchard | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| xy, mean_sem, Y logit, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.4) |
| xy, mean_sem, Y user, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.8) |
| xy, mean_sem, Y x_minus_y, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, mean_sem, Y y_pow_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.8) |
| xy, mean_sem, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| xy, mean_sem, lineweaver_burk | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.4) |
| xy, mean_sem, scatchard | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| xy, mean_sem_n, Y exp10, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| xy, mean_sem_n, Y k_minus_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_sem_n, Y y_div_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_sem_n, eadie_hofstee | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| xy, mean_sem_n, hanes_woolf | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| xy, mean_sem_n, lineweaver_burk | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| xy, mean_sem_n, scatchard | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| xy, mean_ul, Y cos, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.1) |
| xy, mean_ul, Y exp, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.7) |
| xy, mean_ul, Y ln, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| xy, mean_ul, Y rank, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.5) |
| xy, mean_ul, Y user, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.6) |
| xy, mean_ul, Y x_minus_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| xy, mean_ul, Y y_div_k, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.3) |
| xy, mean_ul, Y y_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.8) |
| xy, mean_ul, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| xy, mean_ul, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| xy, mean_ul, hill | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| xy, mean_ul, lineweaver_burk | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, replicates, Y abs, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, replicates, Y abs, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y asin, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y asin, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, Y asin, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, replicates, Y cos, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| xy, replicates, Y cos, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| xy, replicates, Y cos, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (y.2.0.1) |
| xy, replicates, Y cos, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| xy, replicates, Y cos, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.081 (y.2.1.2) |
| xy, replicates, Y exp, X inv | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, replicates, Y exp, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| xy, replicates, Y exp, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.1) |
| xy, replicates, Y exp10, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| xy, replicates, Y exp10, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, Y exp10, X none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.4) |
| xy, replicates, Y exp10, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, replicates, Y exp10, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, replicates, Y exp2, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.5) |
| xy, replicates, Y exp2, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, replicates, Y exp2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.6) |
| xy, replicates, Y exp2, X x_k | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.2) |
| xy, replicates, Y inv, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| xy, replicates, Y inv, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.6) |
| xy, replicates, Y inv, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, Y inv, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, replicates, Y k_div_y, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| xy, replicates, Y k_minus_y, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.7) |
| xy, replicates, Y k_minus_y, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.7) |
| xy, replicates, Y k_minus_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, replicates, Y k_minus_y, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, replicates, Y k_minus_y, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| xy, replicates, Y ln, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| xy, replicates, Y ln, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, replicates, Y log2, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| xy, replicates, Y log2, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.8) |
| xy, replicates, Y logit, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y logit, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.5) |
| xy, replicates, Y logit, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.4) |
| xy, replicates, Y logit, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, Y logit, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| xy, replicates, Y neglog, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| xy, replicates, Y neglog, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, Y neglog, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y neglog, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.2) |
| xy, replicates, Y none, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.8) |
| xy, replicates, Y none, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.2) |
| xy, replicates, Y none, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y probit, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| xy, replicates, Y probit, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.4) |
| xy, replicates, Y probit, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.5) |
| xy, replicates, Y probit, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| xy, replicates, Y probit, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, replicates, Y probit, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, replicates, Y rank, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, replicates, Y rank, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y rank, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.6) |
| xy, replicates, Y rank, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, Y round_k, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, replicates, Y round_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y round_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.6) |
| xy, replicates, Y sin, X inv | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.1) |
| xy, replicates, Y sin, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| xy, replicates, Y sin, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| xy, replicates, Y sin, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.1) |
| xy, replicates, Y sqrt, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, replicates, Y sqrt, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, Y sqrt, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.3) |
| xy, replicates, Y tan, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| xy, replicates, Y tan, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.8) |
| xy, replicates, Y tan, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| xy, replicates, Y tan, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| xy, replicates, Y tan, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.7) |
| xy, replicates, Y user, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| xy, replicates, Y user, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| xy, replicates, Y user, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| xy, replicates, Y user, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.1) |
| xy, replicates, Y user, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, replicates, Y x_minus_y, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, replicates, Y x_minus_y, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.6) |
| xy, replicates, Y x_minus_y, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| xy, replicates, Y x_minus_y, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, replicates, Y y2, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.7) |
| xy, replicates, Y y2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.7) |
| xy, replicates, Y y2, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| xy, replicates, Y y_div_k, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, replicates, Y y_div_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, Y y_div_x, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| xy, replicates, Y y_div_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.1) |
| xy, replicates, Y y_div_x, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, replicates, Y y_div_x, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| xy, replicates, Y y_div_x, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, Y y_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| xy, replicates, Y y_k, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, replicates, Y y_k, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.8) |
| xy, replicates, Y y_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.2) |
| xy, replicates, Y y_minus_k, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.7) |
| xy, replicates, Y y_minus_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, Y y_minus_x, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, replicates, Y y_minus_x, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.4) |
| xy, replicates, Y y_minus_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, replicates, Y y_plus_k, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, replicates, Y y_plus_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, replicates, Y y_plus_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y y_plus_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, Y y_plus_x, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, replicates, Y y_plus_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.1) |
| xy, replicates, Y y_pow_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.2) |
| xy, replicates, Y y_pow_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| xy, replicates, Y y_pow_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, Y y_pow_k, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| xy, replicates, Y y_pow_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.2) |
| xy, replicates, Y y_times_x, X none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| xy, replicates, Y y_times_x, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| xy, replicates, Y y_times_x, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| xy, replicates, Y zscore, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.0) |
| xy, replicates, Y zscore, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.8) |
| xy, replicates, eadie_hofstee | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (x.30) |
| xy, replicates, hanes_woolf | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| xy, replicates, hill | 43 | 43 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, replicates, lineweaver_burk | 35 | 35 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| xy, replicates, log_log | 31 | 31 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, replicates, scatchard | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| xy, scatchard | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |

By data shape: extreme 163 (100.000%); missing 149 (100.000%); normal 134 (100.000%); replicates 173 (100.000%); signs 145 (100.000%); summary 175 (100.000%); ties 137 (100.000%); tiny 162 (100.000%); unit 163 (100.000%)

### transform_conc (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| divide then ln | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| divide then log10 | 69 | 69 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| divide then log2 | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| divide then none | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| multiply then ln | 34 | 34 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| multiply then log10 | 68 | 68 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| multiply then log2 | 33 | 33 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| multiply then none | 32 | 32 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| none then ln | 34 | 34 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| none then log10 | 62 | 62 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| none then log2 | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| none then none | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |

By data shape: extreme 84 (100.000%); missing 87 (100.000%); negative 81 (100.000%); normal 68 (100.000%); replicates 75 (100.000%); zeros 72 (100.000%)

### transpose (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| column | 122 | 122 | 0 | 0 | 0 | 100.000% | 0.000 (y.9.0.2) |
| column, mean_cv | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.5.0.1) |
| column, mean_cv_n | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.6.0.1) |
| column, mean_pm | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.2) |
| column, mean_sd | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.1) |
| column, mean_sd_n | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.2) |
| column, mean_sem | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.2) |
| column, mean_sem_n | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.2) |
| column, mean_ul | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.2) |
| grouped | 56 | 56 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| grouped, mean_cv | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.5.0.2) |
| grouped, mean_cv_n | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.1) |
| grouped, mean_pm | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.0) |
| grouped, mean_sd | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.1) |
| grouped, mean_sd_n | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.0) |
| grouped, mean_sem | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.5.0.1) |
| grouped, mean_sem_n | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.0) |
| grouped, mean_ul | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.9.0.1) |
| grouped, replicates | 83 | 83 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| xy | 57 | 57 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.1) |
| xy, mean_cv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.0) |
| xy, mean_cv_n | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.9.0.2) |
| xy, mean_pm | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.9.0.2) |
| xy, mean_sd | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.5.0.0) |
| xy, mean_sd_n | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.0) |
| xy, mean_sem | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.2) |
| xy, mean_sem_n | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.6.0.0) |
| xy, mean_ul | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.6.0.0) |
| xy, replicates | 64 | 64 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |

By data shape: extreme 82 (100.000%); missing 77 (100.000%); normal 77 (100.000%); replicates 72 (100.000%); summary 85 (100.000%); tiny 74 (100.000%)

### ttest (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| Kolmogorov-Smirnov | 393 | 393 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Mann-Whitney | 362 | 359 | 3 | 0 | 0 | 100.000% | 0.232 (p) |
| Welch | 322 | 304 | 18 | 0 | 0 | 100.000% | 0.002 (g_ci_hi) |
| Wilcoxon | 336 | 336 | 0 | 0 | 0 | 100.000% | 0.409 (p) |
| Wilcoxon (Pratt) | 384 | 378 | 6 | 0 | 0 | 100.000% | 0.001 (p) |
| lognormal Welch | 366 | 249 | 117 | 0 | 0 | 100.000% | 0.000 (p) |
| lognormal t | 334 | 229 | 105 | 0 | 0 | 100.000% | 0.000 (p) |
| paired t | 691 | 651 | 40 | 0 | 0 | 100.000% | 0.040 (pair_p) |
| ratio paired t | 683 | 457 | 226 | 0 | 0 | 100.000% | 0.012 (pair_p) |
| unpaired t | 335 | 317 | 18 | 0 | 0 | 100.000% | 0.000 (tost_ci_lo) |

By data shape: constant 432 (100.000%); dataset 4 (100.000%); extreme 415 (100.000%); heavy 422 (100.000%); missing 396 (100.000%); normal 428 (100.000%); signs 434 (100.000%); skewed 396 (100.000%); ties 431 (100.000%); tiny 422 (100.000%); unbalanced 426 (100.000%)


## Discrepancies Found and Resolution

Successive campaigns (300, 1,000, 2,000, 5,000, and finally 100,000 cases) together with the fixed benchmark suites (NIST StRD with certified values and classic R datasets) uncovered the discrepancies documented below. Every single one was investigated, typically by replaying the failing case and computing exact reference values where feasible (exact rational arithmetic, the exact `k = 2` equivalence between Tukey's range and Student's *t*, closed-form REML for balanced designs). None was resolved by loosening a tolerance.

### Variance Defects Fixed (with Regression Tests)

| # | Analysis | Symptom | Root Cause | Fix | Regression Test |
|---|---|---|---|---|---|
| 1 | Multiple comparisons, *t*, Dunn, Cox, logistic, *F*-test, ROC, runs | Uncomputable *P* (zero residual df or zero SE) displayed as `1.0` ("ns") | `f64::min(NaN, 1)` returns `1` | NaN-preserving clamping (`p_min1`, `nan_min`) | `multcomp::tests::undefined_comparisons_have_no_p_value` |
| 2 | Tukey, Dunnett, T3 | With 0 residual df (saturated model, one value per cell), calculation took 111 s before returning `NaN` | Numerical root search on a degenerate distribution | Return `NaN` immediately when df ≤ 0 | `range::tests::no_degrees_of_freedom_is_immediate` |
| 3 | Contingency (χ²) | Empty rows or columns counted toward df; a 2×2 with an empty row gave χ² = 0, *P* = 1 | `df = (r − 1)(c − 1)` over the full table | Compute df over non-empty rows and columns only; refuse if fewer than 2 remain | `contingency::tests::empty_rows_and_columns` |
| 4 | Contingency (RR) | Half-defined CI ("0 to ???") when `a = 0` or `c = 0` | Infinite standard error | Report CI as uncomputable, matching the Guide | `contingency::tests::relative_risk_without_event` |
| 5 | Survival | Median skipped the time where `S` equaled exactly 50% | Cumulative product evaluated to `0.5000000000000001` | Treat `S` within `1e-9` of `0.5` as exactly 50% | `survival::tests::median_when_the_curve_reaches_exactly_half` |
| 6 | One-way ANOVA, mixed model | Restricted log-likelihood differed from `lme4` | Omitted constant `−(n − p)/2 · ln(2π)` | Include full constant, matching `lme4` and SAS | `mixed::tests::complete_data_match_repeated_measures_anova` |
| 7 | Mixed model | Inaccurate estimates when residual variance was very small (σ² up to `1e9`× too large) | `ln λ` search grid stopped at `8` | Extend grid as long as log-likelihood increases | `mixed::tests::small_residual_variance` |
| 8 | Mixed model | Strictly additive data (subject + condition): arbitrary values or "singular matrix" | REML likelihood has no finite maximum (`σ² → 0`) | Explicit refusal ("no residual variance") | `mixed::tests::exactly_additive_data_have_no_fit` |
| 9 | Exact Mann-Whitney | `P(U_A ≥ 0) = 1 − 1/C(n, k)` instead of `1`; tiny *P* lost when `A > B` | Index `−1` clamped to `0`; upper tail computed via `1 − P(U < u)` | Sum both tails directly | `nonparam::tests::mann_whitney_exact_tails` |
| 10 | Kruskal-Wallis | All values identical: `H = 0`, `P = 1` | Zero tie-correction denominator | Explicit refusal ("all values are identical") | `nonparam::tests::kruskal_wallis_all_tied` |
| 11 | All means | Constant groups exhibited tiny spurious variance (`F ≈ 1e29`) | Single-pass mean: `3 × 0.1 / 3 = 0.10000000000000002` | Compensated correction pass, like R: mean of identical values is exact | `descriptive::tests::mean_of_identical_values_is_exact` |
| 12 | Two-way ANOVA | Constant cells: `F ≈ 1e29`, or `F = 0, P = 1` for an undefined effect | Residual SS equaled rounding noise | Treat sums of squares ≤ `(64ε)²·Σy²` as zero | `glm::tests::constant_cells_have_no_residual_variance` |
| 13 | Two-way ANOVA | Strictly zero effect: `P = 0.99999993` | `SS = RSS(reduced) − RSS(full)`, losing `O(ε·RSS)` | Compute SS as squared distance between fitted vectors of the two models | `glm::tests::effect_exactly_zero` |
| 14 | Repeated measures | Constant data: `F ≈ 1e16` | Residual SS obtained by subtraction | Compute residuals directly with rounding-noise floor | `anova::tests::rm_without_residual_variance` |
| 15 | Repeated measures (Geisser-Greenhouse ε) | ε off by `9e-10`; additive data gave `1/(k − 1)` instead of convention `1` | Expanded denominator caused catastrophic cancellation | Doubly centered covariance matrix with rounding floor | `anova::tests::epsilon_of_a_rank_one_centered_covariance`, `epsilon_of_additive_data` |
| 16 | Brown-Forsythe (variances) | Groups of two values: `F ≈ 1e27` | Deviations from median identical up to rounding | Refuse when deviation SS is at rounding-noise floor (`ε·|x|`) | `anova::tests::brown_forsythe_with_pairs` |
| 17 | All *t*-tests | `P ≈ 0.5` off by `~1e-9` for tiny `|t|` | `v/(v + t²)` absorbed `t²` | Complementary incomplete beta form when `t² < v`, like R | `dist::tests::student_upper_tail_for_small_t` |
| 18 | Tukey, Dunnett, T3 | Infinite statistic (zero SE): `P = 1` instead of `0` | `NaN` in integrand replaced by `0` | Return `P = 0` for infinite statistics | `range::tests::infinite_statistics` |
| 19 | Comparing lines | Slope-equality *F* off by `2e-8` | `syy − sxy²/sxx` lost digits | Compute residuals directly | `linreg::tests::comparison_of_closely_fitting_lines` |
| 20 | Dunnett T3 | Only `5e-9` accuracy at small df | Uniform integration panels in `s`, though mass concentrates near `0` | Integrate in `ln s` for `df < 5` | `range::tests::studentized_maximum_modulus_small_df` |
| 21 | Tukey, Newman-Keuls, Games-Howell | Tiny *P* values lost relative accuracy (`2.5e-16` read as `0`) | `P = 1 − P(Q ≤ q)` | Integrate upper tail directly | `range::tests::tukey_two_groups_is_t_exactly` |
| 22 | Survival (log-rank, Gehan) | Group with no subjects at risk at event times: `χ² = 4` instead of `2`, on 2 df instead of 1 | Singular `V` matrix accepted by Cholesky (pivot `5e-9`); `df = k − 1` | Robust pseudo-inverse; `df` = groups with expected events minus 1 (like `survdiff`) | `survival::tests::group_without_subject_at_risk` |
| 23 | ANOVA (one/two-way, RM, mixed), *t*-tests, multiple comparisons, skewness & kurtosis | Data sharing many leading digits (NIST SmLs07–09: `1e12 +` tenths): *F* off by `6e-4` (SmLs09: `1999.91` vs exact rational `2001.13`); mean differences, skewness, kurtosis off by `1e-7` at `1e9` offset | Each mean rounded to nearest `f64` (error up to `ε·|y|/2`), contaminating differences and deviations | Compute translation-invariant statistics on values shifted by a common reference (exact subtraction for nearby floats); corrected two-pass variance | `anova::tests::values_sharing_twelve_leading_digits`, `descriptive::tests::offset_values_keep_their_moments`, `tests::offset_data_keep_their_differences` (`variance-analysis`) |
| 24 | Replicate means (XY & Grouped tables: regression on means, graphs) | Mean of identical replicates inexact (`0.10000000000000002`); near `1e9`, mean off by 1 ULP causing regression *F* and SE to drift by `1e-8` | Single-pass mean in table row summary (fix #11 only covered analyses) | Compensated correction pass and corrected two-pass variance | `table::tests::mean_of_identical_replicates_is_exact` (`variance-core`) |
| 25 | Linear regression | Data near `1e9`, line forced through a point: *F*, SE, and slope CI off by `1e-8` | Residuals evaluated via rounded intercept; residuals of a forced line do not sum to zero so error did not cancel | Compute residuals centered around the fit origin (means or forced point) | `linreg::tests::offset_values_keep_their_residuals` |
| 26 | Log-scale analyses (log *t*-test, ratio paired *t*-test, geometric mean ratio, lognormal ANOVA) | Values near `1e9` differing by units: *t* off by `5e-6` | `log10` kept only ~6 significant digits of differences (`9.000000000x`) | Relative logs `log10(v/s) = ln_1p((v − s)/s) / ln(10)` from exact differences; displayed mean logs remain actual log means | `ttest::tests::logarithms_of_values_sharing_leading_digits` |
| 27 | Kruskal-Wallis | Equal mean ranks: `P = 1 − 9.5e-8` instead of `1` | Expanded form `12/(N(N+1)) Σ R²/n − 3(N+1)` gave rounding noise `H = 1.4e-14`, amplified at 1 df | Centered form `Σ (R_j − n_j(N+1)/2)²/n_j`, exact for integer/half-integer rank sums; Guide updated | `nonparam::tests::kruskal_wallis_with_equal_mean_ranks` |
| 28 | Trend test (contingency) | All-zero table: blank χ² and *P*, no error message | `p̄ = 0/0`: `NaN` variance passed the `variance ≤ 0` check | Explicit refusal ("table is empty") and NaN-rejecting check; Guide updated | `contingency::tests::trend_test_without_variability` |
| 29 | Normality tests (D'Agostino-Pearson, Anderson-Darling, Kolmogorov-Smirnov), lognormality, likelihood comparison | Values near `1e9` differing by units: statistics off by `1e-8`, lognormality tests and model probabilities off by `1e-5` | Standardized values used rounded mean; direct logs of values sharing leading digits | Compute normality tests on sorted values shifted by center (translation-invariant); relative logs `ln(x/s)` for lognormality and log variance | `normality::tests::offset_values_give_the_same_tests` |
| 30 | Deming regression | Constant *Y*, or jackknife drop where `sxy = 0`: missing slope (`0/0`), blank SEs and CIs | Literal formula `[d + √(d² + 4λsxy²)] / (2sxy)` also lost digits when `d < 0` | Use equivalent form `2λ·sxy / (√(…) − d)` when `d < 0`: slope `0` for horizontal lines | `linreg::tests::deming_with_constant_y` |
| 31 | Logistic (and Poisson) regression | *X* near `1e9` or scaled by `1e-8`: wild SEs (`1e-9` instead of `5e10`), zero Wald *P*, or "singular matrix" | IRLS on raw *X*: `X'WX` singular in `f64` | Fit on standardized predictors and transform coefficients and covariance back exactly | `logistic::tests::offset_and_tiny_predictors_give_the_same_fit` |
| 32 | Logistic regression | Quasi-separation (single extreme *X* point of same outcome) went unreported with finite estimates | Stopped once deviance stabilized while slope still diverged | Stop only once both deviance and coefficients stabilize; separation is then flagged by the documented criterion | `logistic::tests::quasi_separation_is_reported` |
| 33 | Logistic regression | Zero MLE slope (`Σ(y − ȳ)(x − x̄) = 0`): "X at 50%" and predicted ROC AUC determined by rounding noise (slope `~1e-17`) | Rounding noise in coefficient estimate | Snap noise-level coefficient (`< 1e-10` on standardized predictor) to `0`; documented in Guide | `logistic::tests::slope_of_zero_is_exact` |
| 34 | Cox regression | Covariate near `1e9` or `1e-8`: zero SEs, wrong coefficients, baseline hazard and Schoenfeld residuals overflowing (`exp(β·x)`) or off by `1e-5` | Newton-Raphson and weighted means on raw covariates | Fit on standardized covariates; compute baseline hazard and residuals around means | `cox::tests::offset_and_tiny_covariates_give_the_same_fit` |
| 35 | Cox regression | Monotone likelihood went unreported; diverging coefficient displayed with SE `1e-16` | Stopped on log-likelihood gain alone; pseudo-inverse dropped zero-information direction | Require coefficient stability to stop; assign infinite variance along zero-information directions | `cox::tests::coefficient_going_to_infinity_is_not_precise` |
| 36 | Cox regression | Constant or exact linear-combination covariate: arbitrary coefficients with only a warning | No design-matrix rank check | Explicit refusal with diagnostic message | `cox::tests::constant_and_collinear_covariates_are_refused` |
| 37 | Multiple regressions (logistic, Cox, Poisson…) | Factor level absent from analyzed rows produced zero indicator (or sum-1 indicators if reference), making model non-estimable | Dummy variables created for all declared levels | Encode only levels present in analyzed rows; first present level becomes reference; documented in Guide | Cox campaign |
| 38 | Multiple logistic (and Poisson) regression | Interaction involving a large-valued predictor: "design matrix is singular" on an estimable model | IRLS step solved via normal equations `X'WX`, squaring the condition number | Solve IRLS step via Householder QR (falling back to normal equations only when separation crushes weights into collinearity) | `logistic::tests::nearly_collinear_but_estimable_columns` |
| 39 | Principal component analysis | Component signs flipped by rounding noise on tied loadings (`±0.7071`); scores off by `5e-9` near `1e9`; `1e-8` loadings from a zero eigenvalue; 0 components retained despite Guide guaranteeing ≥ 1 | Largest loading picked through noise; raw rounded mean; `√(1e-17)` eigenvalue; minimum not enforced | Make first loading within `1e-9` of max positive; shift before centering; zero eigenvalues `< 1e-12 × λ_max`; always retain ≥ 1 component; Guide updated | `pca::tests::sign_of_tied_coordinates_and_offset_values` |
| 40 | Nonlinear regression | Default ("Medium") convergence left parameters `~1e-4` SE from minimum (visible in 5th digit of poorly determined parameters, e.g., Bottom `2.16312` vs `2.16360`) | `1e-8` relative SS tolerance scales quadratically with parameter error | "Medium" `1e-12`, "Strict" `1e-15`; Guide updated | `tests::nonlinear_regression_agrees_with_r` |
| 41 | Nonlinear regression (Levenberg-Marquardt) | Parameter with tiny Jacobian column (e.g., `Y0 ~ 1e15` multiplying `exp(−35)`) froze far from minimum, producing a false profile bound (`K ≤ 27.2` instead of unbounded) | Damping `λ·max(diag(JᵀJ), 1e-12)`: floor crushed steps | Scale directly by `diag(JᵀJ)` as documented in Guide | `nonlin::tests::a_parameter_with_a_tiny_column_of_the_jacobian_still_moves` |
| 42 | Nonlinear regression | Diverging slope (single point on steep transition): status "Converged" and HillSlope SE `6e-5` | Pseudo-inverse of `JᵀJ` gave zero variance along undetermined direction (`dependency = 0` instead of `1`) | Normalize `JᵀJ` to unit diagonal; eigenvalues `< 1e-10 × λ_max` yield infinite variance, dependency `1`, status "Ambiguous"; Guide updated | `tests::nonlinear_regression_flags_an_undetermined_slope` |
| 43 | Nonlinear regression (growth curves) | First point driven negative by noise produced degenerate curve (`K = −1948`, `R² < 0`, "Ambiguous") in 4 of 60 growth cases | Initial `Y0 = Y(min X)` was negative, starting growth on the negative branch | Initialize `Y0 = |Y(min X)|` with sign of `Y(max X)` (or `max Y` for logistic/Gompertz growth); Guide updated | `tests::nonlinear_regression_agrees_with_r` |
| 44 | Nonlinear regression, profile CI | Bound too tight (`Y0 ≥ 2.274` instead of `0.302`) | Bisection restarted from a refit beyond the bound that had jumped to another valley | Start each refit from the last accepted point inside the interval | `tests::nonlinear_regression_agrees_with_r` |
| 45 | Nonlinear regression, profile CI | Spurious bounds: distant refit could not move a parameter whose curve effect had fallen below rounding (`K ≤ 97.1` instead of unbounded); refits stuck in degenerate valley or stopped at 200 iterations | Crossing accepted on a single refit | Confirm crossing with a refit from inside; retry target-crossing refits from the best-fit parameters; allow 1,000 iterations; Guide updated | `tests::nonlinear_regression_agrees_with_r` |
| 46 | Nonlinear regression, profile CI | Arbitrary bounds along flat profiles (`LogEC50` from `−71,006` to `44,369`; R gave `−6,326` and `694,872`) | Search walked out to `1.6⁴⁰` SEs | Report bound as unknown ("???") beyond `100·t*·SE`; Guide updated | `tests::nonlinear_regression_agrees_with_r` |
| 47 | Two-way RM ANOVA (GLM) | Values near `1e9`: *F* off by `1e-6`; constant data: *F* was ratio of rounding errors | Raw means, residual SS by subtraction, documented rounding-noise rule not applied | Shift by first value, compute residuals directly, zero sums of squares at rounding-noise floor | `anova::tests::two_way_rm_with_a_large_offset_and_constant_cells` |
| 48 | Nested *t*-test, nested ANOVA | Random-term test printed as 4-digit string `"χ²=…, P=…"` | Row missed during migration of statistics to numeric cells | Emit two numeric cells ("Likelihood ratio χ² (variance between subcolumns)" and "P value (variance between subcolumns)"); Guide updated | Nested analysis campaign |
| 49 | Outliers (Grubbs) | Values near `1e9`: *G* off by `2e-8` | Mean and SD computed on raw values | Shift values by the first observation | `outliers::tests::offset_values_and_tied_columns` |
| 50 | Outliers (ROUT) | ≥ 68% identical values: decision driven by `1e-25` iterative noise when offset; convergence stopped at `1e-3` near `1e9` | No zero-scale rule; stopping criterion relative to location magnitude | Treat rounding-noise RSDR as zero (no outliers, documented); shift values; base stopping criterion on data scale | `outliers::tests::offset_values_and_tied_columns` |
| 51 | Multiple linear regression | *Y* or predictor near `1e9`: coefficients, SEs, and *F* off by `1e-8` | OLS on raw columns formed residuals near `1e9` | Shift predictors and *Y* by a common reference (same model) and transform estimates and covariance back exactly; Guide updated | `multireg::tests::offset_values_keep_their_digits` |
| 52 | Multiple linear regression (VIF) | VIF of `1e300` when a collinear column was dropped; `0` for constant column; `~1e30` when collinear with intercept | Auxiliary regression ran over all columns including dropped ones; `NaN` lost in `max`; ratio of two noise terms | Compute VIF over retained columns only, blank for zero-variance columns, infinite at collinearity threshold (residual `< 1e-9` of column norm); Guide updated | `multireg::tests::dropped_and_constant_columns` |
| 53 | Multiple linear regression | Intercept-only model: `F`-test *P* = 1; Multiple *R* = `3e-8` instead of `0`; nested comparison *F* from SS subtraction | `F = 0/0` passed to *F* distribution; `R² = 1 − SSres/SStot`; direct subtraction | Leave *F* and *P* blank with no predictors; compute `SSreg` from fitted values; compute `SS_simple − SS_full` from residual difference vector; Guide updated | `multireg::tests::dropped_and_constant_columns` |
| 54 | Three-way ANOVA (Tukey) | Comparing each row-1 cell to the cell below: intervals too wide and *P* too large from 3 rows upward | `k` counted all cells in the table instead of only compared means | Set `k` to the number of means participating in the comparison family (including mixed model); Guide updated | `tests::three_way_comparisons_below_count_only_the_compared_means` |
| 55 | Multiple *t*-tests (row-by-row), paired | A missing value shifted subsequent pairs (`A3` paired with `B2`) | Pairs formed from compacted non-missing vectors | Pair replicate *i* of A with replicate *i* of B, dropping incomplete pairs; Guide corrected | `tests::row_by_row_t_tests_pair_replicates_and_keep_offset_digits` |
| 56 | Library unpaired *t*-test (row-by-row *t*-tests, nested *t*-test) | Values near `1e9`: *t* off by `1.5e-7` | Fix #23 had only been applied inside the Two-Group Comparisons analysis | Shift values inside the library *t*-test itself and in pooled variance of row-by-row *t*-tests | `tests::row_by_row_t_tests_pair_replicates_and_keep_offset_digits` |
| 57 | All Student *t* P values | Tiny *P* lost when `t² < df`: `0` instead of `1.9e-21` (`t = 10.7` at `df = 192` in pooled-variance row *t*-tests) | Complementary `1 − I(1/2, df/2)` branch from #17 ran for all `t² < df` | Evaluate incomplete beta from directly computed `x` and `1 − x` so both regimes keep full relative precision | `dist::tests::student_small_tails_with_t_squared_below_df` |
| 58 | Smoothing, derivative, and integral | Values near `1e9`: derivative after smoothing or on replicate means off by `1e-7` | Smoothed values and replicate means rounded near `1e9` prior to differencing | Shift by the first point of the curve before smoothing/differencing; Guide updated | `tests::smoothed_derivative_of_values_near_1e9_keeps_its_digits` |
| 59 | Hierarchical clustering, *k*-means | Standardized/centered variable near `1e9`: merge heights off by `1e-8` | Mean rounded near `1e9` | Compute mean and SD on values shifted by the first observation; Guide updated | `tests::clustering_of_a_variable_near_1e9_keeps_its_digits` |
| 60 | Hierarchical clustering | Correlation (or cosine) distance of a constant item: `0` instead of undefined | `NaN` absorbed by `f64::max` | Preserve undefined distance and refuse analysis with a clear message; Guide updated | `tests::undefined_correlation_distance_is_refused` |
| 61 | All means (analyses and row summaries) | Two groups with identical exact mean (`14 / 22`): `0.6363636363636362` vs `0.6363636363636361` instead of `0.6363636363636364`; Newman-Keuls ordered equal means by rounding noise (`P = 6.5e-6` vs `2.2e-6`) | Fix #11's correction pass in `f64` introduced its own rounding error | Compensated Neumaier summation plus exact FMA division remainder correction: returned mean is the nearest `f64` to the exact rational mean | `descriptive::tests::mean_is_the_nearest_double` |
| 62 | Linear regression, comparing lines | Two exact horizontal lines passing through all points: undefined slope test (`0/0`) treated as significant, skipping intercept comparison ("The slopes are significantly different") | `NaN` *P* failed `P ≥ α`; rounding-noise SS used unfloored | Compare intercepts unless slopes differ significantly (`P < α`); apply ANOVA rounding-noise floor (infinite or undefined *F*); Guide updated | `linreg::tests::exactly_horizontal_lines_compare_their_intercepts` |

### Methodological Differences: R Aligned to Variance's Documented Method

| Analysis | Variance (Documented) | R Default | Alignment in Harness |
|---|---|---|---|
| Hodges-Lehmann (Mann-Whitney, Wilcoxon) | Order-statistic CI using normal-approximation `k`; estimate over all differences (including zeros) | `wilcox.test`: exact quantiles or `uniroot`; zeros dropped | Documented formula evaluated in R |
| Exact Wilcoxon with zero differences | Wilcoxon method: discard zeros prior to ranking | R 4.6 ranks zeros (Pratt-style) with conditional law | Drop zeros before calling `wilcox.test` |
| One-sample Wilcoxon | CI for the median in data units | - | Documented in Guide |
| Kolmogorov-Smirnov | Asymptotic *P* with Stephens correction | `ks.test` exact or uncorrected asymptotic | Documented formula evaluated in R |
| *F*-test for variances | `P = min(1, 2·P(F ≥ F_obs))`, `F = larger / smaller` variance | `var.test` doubles the smaller tail | Documented formula in R; difference noted in Guide |
| Spearman | *P* via *t*-approximation | `cor.test`: exact *P* for `n < 1290` without ties | `exact = FALSE`; difference noted in Guide |
| Median survival | Start of plateau when `S` stays at 50% | Midpoint of plateau | Documented rule in R |
| Mixed-effects model | `df = N − subjects − (k − 1)` | `lmerTest`: Satterthwaite | Wald *F* from `lme4`, *P* with documented df; noted in Guide |
| Post-hoc comparisons after two-way ANOVA | Raw cell means, model MSE | `emmeans`: model-adjusted means (differ in additive model) | Documented calculation in R; clarified in Guide |
| Welch, Brown-Forsythe (means), Bartlett | Requires ≥ 2 values per group | - | Same rule in R; added to Guide |
| Geisser-Greenhouse ε | Clamped to `[1/(k − 1), 1]`, `1` with zero variability | - | Same convention in R |
| Trend test (contingency) | Requires ≥ 3 rows and exactly 2 columns (documented) | `prop.trend.test` accepts 2 rows | Same rule in R |
| Rounding-noise sums of squares | `≤ (64ε)²·Σy²` treated as zero (infinite or undefined *F*) | `lm` QR rounding noise | Same rule in R; added to Guide |
| Log-rank & Gehan with zero events | `df = 0`, test not computed | `survdiff` formula `k' − 1 = −1` | Same rule in R; clarified in Guide |
| *t*-test with zero SE (two constant groups) | Refused | `t.test` only refuses data constant relative to their means | Explicit refusal in R |
| Zero-variance trend test (no events, all events, or single occupied row) | Refused | `prop.trend.test`: `NA`, or `lm` error on empty table | Documented refusal in R; clarified in Guide |
| Kruskal-Wallis | Centered form of *H* | `kruskal.test`: expanded form | Documented form computed in R with `rank` |
| Kolmogorov-Smirnov (Lilliefors) | Dallal & Wilkinson *P*; bound `">0.1000"` above `0.10` | `nortest::lillie.test` switches to Stephens above `0.10`, which can return `< 0.10` | Documented formula computed in R from `lillie.test` statistic |
| McNemar continuity-corrected χ² when `b = c` | `0` (correction cannot exceed discrepancy) | `mcnemar.test`: `1/(b + c)` | Documented formula in R; clarified in Guide |
| D'Agostino-Pearson | Documented *K*² formulas | Not present in pinned R packages | Documented formulas computed in R |
| Nonlinear regression status | "Converged" unless perfect fit, dependency `> 0.9999`, undetermined direction (normalized `JᵀJ` eigenvalue `< 1e-10 × λ_max`), or parameter invisible to documented numerical derivative ("Ambiguous") | `nls.lm`: MINPACK codes; exact derivatives see `1e-19` effects | Same rules in R; only "Converged" fits are compared |
| Nonlinear regression profile CI | Step `SE × 1.6^k` up to `100·t*·SE`, chained interior refits, fallback from best fit, confirmed crossing | `nls` `confint`: fixed-step profile without these rules | Documented search replayed in R with exact derivatives and converged refits |
| Nonlinear regression optimization path | Documented Levenberg-Marquardt (`λ·diag(JᵀJ)`, `λ` starting at `1e-3`, ×/÷ 10, central differences) | MINPACK (`nls.lm`): trust region with Moré scaling can reach a different local valley from the same start | Documented algorithm replayed in R from documented initial values; if it misses the global minimum, case is marked "not covered" (inherent limitation of local optimization, noted in Guide) |
| 4PL | `Bottom < Top` convention (initial values: min and max *Y*) | MINPACK can converge to mirror form (`Bottom`/`Top` swapped, negated `HillSlope`) | Normalize mirror form to Variance's convention |
| Unpaired *t*-test | ≥ 2 values per group, including Student's *t* | `t.test` accepts a 1-value group with pooled variance | Same rule in R; documented in Guide |
| Nested *t*-test, nested ANOVA | Non-estimable mixed model (no within-unit replicate variation): analyze unit means | `lmer` still fits at boundary `σ² → 0` | Same rule in R; documented in Guide |
| Two-way RM ANOVA (GLM) | Full model always fitted (additive option applies only to ordinary and mixed-effects designs) | `aov` follows given formula | Full model in R; clarified in Guide |
| Frequency distribution | Round-half-up (first bin center, boundary placement) | R `round` uses round-half-to-even | Variance rounding rule in R |
| Multiple linear regression (collinearity, VIF) | Drop column when residual norm `< 1e-9` of column norm; VIF via documented auxiliary regression | `lm`: `dqrdc2` tolerance `1e-7`; `car::vif` rejects aliased models | Documented rule in R |
| Poisson regression | Documented convergence (`1e-10` on deviance), noise-level coefficients snapped to `0` | `glm`: slightly different stopping without snapping | `glm.fit` with documented tolerance; extra iterations detect non-convergence |
| Mixed model in matched three-way ANOVA & nested analyses | REML maximum checked up to the boundary (`λ = 0` inspected) | `lme4` stops near `θ ≈ 1e-8` or at an interior point worse than boundary | Select boundary (OLS, zero random variance) in R when deviance at `θ = 0` is no larger within `1e-12`; contrasts scaled by SE |
| Row-by-row *t*-tests, decision for undefined row (two constant groups) | "No" (`q` is not `≤ Q`) | `NA` | Documented rule in R |
| Row-by-row *t*-tests, BKY *q*-values | Documented 60-step bisection (`2⁻⁶⁰` resolution) | - | Exact calculation in R; differences only `< 1e-18` (below floor) |
| Standard curve interpolation | Documented search (400 steps, first sign change, then Brent); confidence band with documented numerical derivatives | - | Same search in R (`uniroot`), exact derivatives; interpolated *X* and bounds scaled by CI half-width |
| Hierarchical clustering, *k*-cluster cut | First `n − k` merges in order; Centroid and Median on `d²`, height `√D` | `cutree` refuses non-monotone trees (Centroid/Median inversions) | `hclust` (`ward.D2`; `centroid` and `median` on `d²`), documented cut in R, clusters numbered by first element |
| *k*-means | Starts drawn by Variance's RNG | `kmeans`: different random starts | Well-separated clusters and 100 starts; compared only when two R start sets reach the same minimum; cluster stats recomputed from partition |
| Data processing (transforms, normalization, baseline, concentrations, pruning, transpose, extract, select), smoothing | Documented formulas | No single equivalent R function | Documented formulas evaluated in R; "Y + Gaussian noise" excluded (Variance RNG) |

### R Limitations Observed (No Impact on Variance)

- `ptukey` and `qtukey` are only accurate to ~4 decimal places, as documented in R: errors of `5.8e-4` at `df = 4` and up to 100% near `P ≈ 1e-16` were observed. The harness replaces them with adaptive numerical integration accurate to `1e-15` on the exact `k = 2` identity; Variance was already accurate (`1e-11`).
- `mvtnorm`: Miwa's deterministic algorithm does not support the *t* distribution, and Genz-Bretz is Monte Carlo with insufficient precision. Dunnett integrals are evaluated directly.
- `lm` on heavily offset data (`Y ≈ 1e9`): up to `4e-7` error on *F*. Exact rational arithmetic confirmed Variance (`1.6e-15`). The reference script centers *Y* and *X*.
- `car::Anova` rejects residual SS judged zero relative to uncentered data; the script uses nested model comparison instead.
- `DescTools::BinomDiffCI` overshoots `[−1, 1]` by `5e-9`; bounds are clamped to `[−1, 1]`.
- `lme4` on very flat REML optima: deviance is identical to 15 digits across `θ` differing by `6e-6`. Attainable precision is therefore computed and passed to the comparator.
- `lme4` can stop at an interior point whose REML deviance is no lower than at the boundary (e.g., between-unit variance of `32` with zero likelihood ratio in a nested *t*-test). The script compares deviance at `θ = 0` and takes the boundary, matching Variance.
- `mean()`, `var()`, and consequently `t.test`, `bartlett.test`, and total SS on heavily offset data: the returned mean is rounded to `f64`, propagating error into deviations. On SmLs07, R's Bartlett χ² was off by `6e-4` and total SS by `4e-8`, whereas Variance (after fix #23) matched exact values. The script now shifts by a common reference first.
- `log10` on values sharing many leading digits suffers the same cancellation as Variance before fix #26; the script uses `log10(x/s) = log1p((x − s)/s) / log(10)`.
- `summary.glm` (and `vcov`) evaluates covariance using weights from the penultimate iteration (`1e-7` relative SE error at convergence); the script evaluates covariance at final estimates, matching Variance.
- `uniroot` stops at the trivial root `θ = A` when ROC AUC is `0` or `1`; the script bisects for the bound on the opposite side of `A`.
- `survival::coxph` occasionally misses exact covariate collinearity (returning finite coefficients instead of `NA`) and sometimes fails on infinite coefficients ("infinite argument in coxph.wtest"); the script checks design rank beforehand and maps divergence to the documented warning. `cox.zph` uses a newer variant of the Grambsch-Therneau test; the script computes the documented classical form from R's Schoenfeld residuals and computes Harrell's *C* per the documented definition (tied times excluded).
- `glm.fit` with `1e-14` tolerance fails to converge on nearly collinear columns due to deviance rounding noise; the script uses Variance's documented `1e-10` tolerance, runs extra iterations to detect quasi-separation, and computes covariance via QR.
- Interactions involving a predictor near `1e9`: in the documented raw-product parameterization, conditioning reaches `1e8`–`1e12` and no `f64` solver achieves `1e-6` accuracy on coefficients. That combination is excluded from generation; centering the predictor before forming the interaction resolves it.
- `nls` and `minpack.lm::nlsLM` use forward finite differences (`1.5e-8` step), limiting SE accuracy to `~1e-7`. The script supplies exact symbolic derivatives via `deriv` to `minpack.lm::nls.lm`.
- MINPACK accepts steps that yield non-finite curve values (`NaN` parameters when HillSlope blows up); the script returns `1e100` residuals so the step is rejected, matching Variance.
- Starting from the first dataset's true parameters can land in a worse local minimum on another dataset under `1/Y²` weighting; the script also starts from each dataset's true parameters and retains the lowest sum of squares.
- `Rscript` reads its script file incrementally during execution; editing `reference.R` mid-campaign broke running jobs. The harness now runs an isolated copy (`reference-used.R`) alongside the outputs.
- `pt` switches to a normal approximation above `4e5` df (`pt(3, 1e6)` is off by `2e-10` relative); Variance's *t*-distribution unit test caps df at `1e4`.
- `t.test` rejects "essentially constant" data; the script skips that row in row-by-row *t*-tests, matching Variance.
- `car::vif` rejects aliased models and `cutree` rejects non-monotone trees; the script evaluates VIF and cluster cuts directly from their documented definitions.

### Comparator Refinements

The first version of the comparator scaled its absolute floor by the offset-to-range ratio for every quantity, inadvertently masking loss of precision on heavily offset data, including Variance defect #23 on NIST SmLs07–09 (where *F* was off by `6e-4`). The floor now depends strictly on each quantity's own scale: location quantities retain the largest absolute data value, whereas translation-invariant quantities (differences, SD, SS, statistics, *P*) use only the data range (or `1` for dimensionless quantities). Only against NIST certified values is the unavoidable `f64` input-rounding effect added.

For multiple-comparison CI bounds whose critical value comes from numerical integration (Tukey, Dunnett, Dunnett T3, Games-Howell), `bound = diff ± crit·SE`, so the `1e-6` numerical precision applies to the half-width: those bounds are scaled by the interval magnitude rather than the bound itself (which may lie near `0`, e.g., `2e-4` on a half-width of `1`). Multiplicative intervals (OR, RR, ratios) and closed-form critical values keep the bound's own scale.

A nonlinear fit is compared only when Variance's documented automatic initial values lead R's optimizer to the lowest minimum R finds across both those starts and the true parameters (and multiples thereof); otherwise the objective is multi-modal and the converged minimum depends on the starting point (an inherent property of local optimization noted in the Guide), so the case is marked "not covered". Profile-likelihood CI bounds are excluded in four regimes where no solver can determine them: `1/Y²` weighting (weighted SS has valleys where the curve crosses zero between points); target SS exceeding `11×` minimum SS (`F*/df > 10` at 1–2 df, entering degenerate regions); path-dependent bounds (chained search vs. best-fit restarts disagree); and bounds reached inside a degenerate valley (another parameter beyond `100·t*·SE`). Parameters and their bounds are scaled by their SE (`1e-5 SE`), since optimization stops near, not exactly at, the minimum.

Four additional scales were added with the expanded analysis suite: mixed-model Wald *F* (`z'z/q`, known to `2·√(F/q)` times fit precision, preventing false failures when `F ≈ 0`); matched three-way ANOVA mixed-model contrasts and CI bounds (scaled by SE, reported by R as `__mc_se`); standard-curve interpolated *X* and bounds (scaled by CI half-width, `__ix_scale`); and Poisson rate ratios (treated as exponentiated ratios). Mean-and-error tables (SD, SEM, %CV, with/without *N*, ± error, limits) were added as a new input table format.

The absolute floor (`1000·ε·n` for dimensionless quantities) could hide inaccurate ultra-small *P* values (such as `0` vs `1e-21`). A dedicated sweep over `P < 1e-10` uncovered defect #57. Remaining sub-`1e-17` differences occur only in extreme tails of the studentized range, correlation *P* when `r` rounds to `±1`, and the `2⁻⁶⁰` resolution of documented BKY *q*-value bisection, all of which display as `< 0.0001`.

Excluded generator combinations (uncomputable in IEEE 754 `f64` by any software): interactions or powers of a predictor near `1e9` in multiple linear regression (as in logistic regression); unstandardized correlation/cosine distances between rows when one variable is near `1e9` (all collapse to `0` within rounding); and clustering variables across only 2–4 rows (identical standardized columns yielding tied distances whose tie-breaking dictates the tree). In *k*-means, variables of magnitude `1e-8` are always standardized so the optimal partition remains unique.

