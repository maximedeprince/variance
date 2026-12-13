# Variance Validation: Comparison Against R and NIST Certified Values

On 13 December 2026 the full-suite campaign covered all 61 registered analyses with the code of version 0.4.0. Its 100,043 cases comprised 99,997 generated cases, 32 cases from classic R datasets and 14 NIST datasets. The NIST cases were compared both with R and with the certified values.

The campaign first ran earlier the same day. It identified three sparse Cohen’s kappa tables, where Variance was corrected, and one Wald interval bound in multiple logistic regression, where the R reference fit was refined. Other seeds then led to the corrections of nonlinear regression, mixed models and Cox regression (defects 69 to 71 below). The results below come from a single new run of every case in both engines after all these corrections.

Reference environment: R 4.6.2, jsonlite 2.0.0, car 3.1-5, lme4 2.1-0, mvtnorm 1.4-2, e1071 1.7-17, DescTools 0.99.60, survival 3.8-12, MASS 7.3-66, nortest 1.0-4, minpack.lm 1.2-4, irr 0.85, mcr 1.3.3.1, emmeans 2.0.4, pROC 1.19.1 and psych 2.6.9.

Reproduction command: `variance-validate campaign --suite all --seed 731204 --count 100000 --out-dir target/validation/full-731204`.

- Suite `all`, seed 731204
- 100043 cases, 100057 comparisons

## Summary

100057 comparisons, 4170582 numerical quantities compared. Agreement rate: 100.000% (agreements and mutual refusals over judged cases).

| Analysis (reference) | Cases | Agree | Both refuse | Differ | Variance refuses only | Reference refuses only | Unreadable | Not covered | Agreement rate | Worst deviation (× tolerance) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| ancova (R) | 1767 | 1636 | 131 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.768 (mc_p.A-B) |
| anova1 (NIST) | 11 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (f) |
| anova1 (R) | 5322 | 4848 | 474 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.993 (mc_p.D-F) |
| anova2 (R) | 2949 | 2929 | 20 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.801 (mc_p.Main effect:Row 2-Row 3) |
| anova3 (R) | 2356 | 2295 | 61 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.833 (mc_p.Row 2-Row 1) |
| auc (R) | 1178 | 1178 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (peak_area.0) |
| baseline (R) | 884 | 884 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| bland_altman (R) | 1767 | 1765 | 2 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.001 (loa_hi_ci_lo) |
| ccc (R) | 1473 | 1346 | 127 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.003 (ci_lo) |
| cmh (R) | 1767 | 1390 | 377 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.070 (bd_p) |
| cochran_q (R) | 1767 | 1569 | 198 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.001 (pw_padj.C1 vs. C3) |
| compare_expected (R) | 884 | 884 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.001 (p_binom) |
| contingency (R) | 2949 | 2440 | 509 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.339 (p) |
| correlation (R) | 2359 | 2359 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.970 (p.A-C) |
| cox (R) | 1767 | 1751 | 16 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.003 (ci_lo.2) |
| cronbach (R) | 1767 | 1628 | 139 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.364 (omega_std) |
| deming (R) | 1767 | 1767 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.001 (ci_slope_hi.A) |
| descriptive (R) | 2358 | 2358 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.001 (kurt.A) |
| equivalence (R) | 1767 | 1537 | 230 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.B) |
| extract (R) | 589 | 589 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| fleiss_kappa (R) | 1473 | 1344 | 129 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.046 (p) |
| fraction_total (R) | 884 | 884 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.003 (ci_lo.2.0) |
| frequency (R) | 1178 | 1178 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (center.6) |
| hclust (R) | 1178 | 1178 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| icc (R) | 1473 | 1473 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.003 (p) |
| interpolate (R) | 1473 | 1469 | 0 | 0 | 0 | 0 | 0 | 4 | 100.000% | 0.213 (ci_lo_HillSlope.A) |
| kappa (R) | 1473 | 1284 | 189 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.001 (p) |
| kmeans (R) | 884 | 884 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| linear (NIST) | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (intercept.A) |
| linear (R) | 2953 | 2953 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.005 (slopes_f) |
| logistic_simple (R) | 1767 | 1625 | 142 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.048 (lr_p.A) |
| mcnemar (R) | 1178 | 1178 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.023 (p_exact) |
| monte_carlo (R) | 442 | 442 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.429 (hit_prop) |
| multiple_linear (R) | 2356 | 2225 | 131 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.139 (lr_pois_chi2) |
| multiple_logistic (R) | 1767 | 1710 | 57 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| multiple_t (R) | 1767 | 1766 | 1 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.671 (p_adj.Gene 14) |
| nested_anova (R) | 1473 | 1473 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.380 (lrt_p) |
| nested_t (R) | 1473 | 1470 | 3 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.269 (lrt_p) |
| nonlin (R) | 2356 | 2355 | 0 | 0 | 0 | 0 | 0 | 1 | 100.000% | 0.476 (se_HillSlope.B) |
| normality (R) | 2356 | 2356 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.013 (dagostino_p.A) |
| normalize (R) | 884 | 884 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.2) |
| one_sample (R) | 2357 | 2357 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.333 (p.A) |
| outliers (R) | 1178 | 1178 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (pmin.0) |
| partial_corr (R) | 1767 | 1521 | 246 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.002 (ci_simple_lo) |
| passing_bablok (R) | 1473 | 1348 | 125 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (intercept.A) |
| pca (R) | 1767 | 1721 | 46 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.167 (vec.2.4) |
| plot_function (R) | 1178 | 1178 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.14) |
| prune (R) | 589 | 589 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| pstack (R) | 884 | 884 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (adj.3) |
| roc (R) | 1767 | 1767 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.997 (youden_cutoff) |
| roc_compare (R) | 1767 | 1767 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.016 (global_p) |
| row_stats (R) | 884 | 884 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.0) |
| select_transform (R) | 589 | 589 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.1) |
| sim_column (R) | 589 | 589 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.582 (med.0) |
| sim_contingency (R) | 589 | 589 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.568 (p1_hat) |
| sim_xy (R) | 589 | 589 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.693 (row_sd.2) |
| smooth (R) | 1473 | 1473 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.031 (y.0.0.8) |
| spline (R) | 1178 | 1145 | 33 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.073 (y.0.0.17) |
| survival (R) | 2949 | 2949 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.050 (pw_padj.A-B) |
| transform (R) | 1767 | 1733 | 34 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.010 (y.0.0.0) |
| transform_conc (R) | 589 | 589 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| transpose (R) | 589 | 589 | 0 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| ttest (R) | 5306 | 4629 | 677 | 0 | 0 | 0 | 0 | 0 | 100.000% | 0.429 (p) |

## Tolerances

- Allowed relative deviation: 1e-9 for closed-form formulas, 1e-6 for numerical integration or iterative optimization (studentized range, multivariate t, REML).
- Absolute floor: 1000 × ε × n (double-precision rounding noise) times the quantity's scale: largest absolute data value for location quantities (mean, quantile, mean CI bound); data range for translation-invariant quantities (difference, SD, SE); n × range² for sums of squares; 1 for dimensionless quantities. A common data offset therefore never widens tolerances for quantities that do not depend on it.
- NIST certified values: additionally accounts for unavoidable double-precision rounding of decimal inputs.
- P values: relative agreement on the logarithmic scale is also accepted; any two P values below 1e-300 agree.
- Display-rounded text values: half a unit in the last displayed digit (none in the covered analyses: t, df, F, and χ² are stored in numeric cells and compared at full precision).
- NaN, NA, and infinities agree with each other (Variance leaves non-finite results blank), except +∞ against −∞.
- "Worst deviation" is the ratio deviation / tolerance: values above 1 exceed tolerance.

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

## Tolerances

- Allowed relative deviation: 1e-9 for closed-form formulas, 1e-6 for numerical integration or iterative optimization (studentized range, multivariate t, REML).
- Absolute floor: 1000 × ε × n (double-precision rounding noise) times the quantity's scale: largest absolute data value for location quantities (mean, quantile, mean CI bound); data range for translation-invariant quantities (difference, SD, SE); n × range² for sums of squares; 1 for dimensionless quantities. A common data offset therefore never widens tolerances for quantities that do not depend on it.
- NIST certified values: additionally accounts for unavoidable double-precision rounding of decimal inputs.
- P values: relative agreement on the logarithmic scale is also accepted; any two P values below 1e-300 agree.
- Display-rounded text values: half a unit in the last displayed digit (none in the covered analyses: t, df, F, and χ² are stored in numeric cells and compared at full precision).
- NaN, NA, and infinities agree with each other (Variance leaves non-finite results blank), except +∞ against −∞.
- "Worst deviation" is the ratio deviation / tolerance: values above 1 exceed tolerance.

## Details by Analysis

### ancova (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| all, bonferroni | 68 | 64 | 4 | 0 | 0 | 100.000% | 0.031 (mc_p_raw.A-E) |
| all, fdr_bh | 68 | 65 | 3 | 0 | 0 | 100.000% | 0.048 (slopes_f) |
| all, fdr_bky | 69 | 65 | 4 | 0 | 0 | 100.000% | 0.768 (mc_p.A-B) |
| all, fdr_by | 66 | 61 | 5 | 0 | 0 | 100.000% | 0.052 (mc_p_raw.B-D) |
| all, fisher | 59 | 55 | 4 | 0 | 0 | 100.000% | 0.022 (slopes_p) |
| all, hochberg | 64 | 55 | 9 | 0 | 0 | 100.000% | 0.061 (slopes_f) |
| all, holm_sidak | 66 | 64 | 2 | 0 | 0 | 100.000% | 0.070 (mc_p_raw.B-D) |
| all, sidak | 74 | 69 | 5 | 0 | 0 | 100.000% | 0.027 (mc_p_raw.C-D) |
| all, tukey | 63 | 58 | 5 | 0 | 0 | 100.000% | 0.431 (mc_p.C-D) |
| control, bonferroni | 56 | 52 | 4 | 0 | 0 | 100.000% | 0.071 (mc_p_raw.C-B) |
| control, fdr_bh | 73 | 64 | 9 | 0 | 0 | 100.000% | 0.039 (mc_p_raw.A-C) |
| control, fdr_bky | 65 | 64 | 1 | 0 | 0 | 100.000% | 0.023 (mc_p.A-B) |
| control, fdr_by | 72 | 67 | 5 | 0 | 0 | 100.000% | 0.053 (mc_p_raw.B-C) |
| control, fisher | 63 | 57 | 6 | 0 | 0 | 100.000% | 0.055 (mc_p_raw.B-A) |
| control, hochberg | 70 | 63 | 7 | 0 | 0 | 100.000% | 0.015 (mc_p_raw.B-A) |
| control, holm_sidak | 66 | 64 | 2 | 0 | 0 | 100.000% | 0.078 (mc_p.A-C) |
| control, sidak | 139 | 128 | 11 | 0 | 0 | 100.000% | 0.278 (mc_p.E-C) |
| no comparisons | 566 | 521 | 45 | 0 | 0 | 100.000% | 0.048 (cov_p) |

By data shape: balanced 120 (100.000%); close 134 (100.000%); exact 125 (100.000%); flat 131 (100.000%); flat_group 102 (100.000%); interaction 129 (100.000%); large 135 (100.000%); missing 126 (100.000%); offset 132 (100.000%); separated 139 (100.000%); shared 111 (100.000%); ties 116 (100.000%); tiny 139 (100.000%); unbalanced 128 (100.000%)

### anova1 (NIST)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| ordinary (NIST StRD) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (f) |

By data shape: certified 11 (100.000%)

### anova1 (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| Friedman | 201 | 201 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Friedman + bonferroni (all) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-C) |
| Friedman + bonferroni (control) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Friedman + dunnett (all) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.E-F) |
| Friedman + dunnett (control) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-B) |
| Friedman + dunnett_t3 (all) | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-C) |
| Friedman + dunnett_t3 (control) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.B-D) |
| Friedman + fdr_bh (all) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-E) |
| Friedman + fdr_bh (control) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Friedman + fdr_bky (all) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.019 (dunn_p.C-D) |
| Friedman + fdr_bky (control) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.004 (dunn_p.A-C) |
| Friedman + fdr_by (all) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-F) |
| Friedman + fdr_by (control) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-E) |
| Friedman + fisher (all) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-C) |
| Friedman + fisher (control) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-C) |
| Friedman + games_howell (all) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.D-E) |
| Friedman + games_howell (control) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Friedman + hochberg (all) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.B-C) |
| Friedman + hochberg (control) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-E) |
| Friedman + holm_sidak (all) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.038 (dunn_p.A-C) |
| Friedman + holm_sidak (control) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.055 (dunn_p.B-F) |
| Friedman + newman_keuls (all) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.C-D) |
| Friedman + newman_keuls (control) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Friedman + sidak (all) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.C-F) |
| Friedman + sidak (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-D) |
| Friedman + trend | 227 | 227 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Friedman + tukey (all) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-C) |
| Friedman + tukey (control) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-C) |
| Jonckheere-Terpstra (decreasing) | 34 | 34 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Jonckheere-Terpstra (decreasing) + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-C) |
| Jonckheere-Terpstra (decreasing) + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Jonckheere-Terpstra (decreasing) + dunnett (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.D-E) |
| Jonckheere-Terpstra (decreasing) + dunnett (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Jonckheere-Terpstra (decreasing) + dunnett_t3 (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-D) |
| Jonckheere-Terpstra (decreasing) + dunnett_t3 (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Jonckheere-Terpstra (decreasing) + fdr_bh (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Jonckheere-Terpstra (decreasing) + fdr_bh (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Jonckheere-Terpstra (decreasing) + fdr_bky (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.C-D) |
| Jonckheere-Terpstra (decreasing) + fdr_bky (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-D) |
| Jonckheere-Terpstra (decreasing) + fdr_by (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Jonckheere-Terpstra (decreasing) + fdr_by (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Jonckheere-Terpstra (decreasing) + fisher (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-D) |
| Jonckheere-Terpstra (decreasing) + fisher (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Jonckheere-Terpstra (decreasing) + games_howell (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Jonckheere-Terpstra (decreasing) + games_howell (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Jonckheere-Terpstra (decreasing) + hochberg (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-E) |
| Jonckheere-Terpstra (decreasing) + hochberg (control) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Jonckheere-Terpstra (decreasing) + holm_sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Jonckheere-Terpstra (decreasing) + holm_sidak (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-F) |
| Jonckheere-Terpstra (decreasing) + newman_keuls (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Jonckheere-Terpstra (decreasing) + newman_keuls (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-F) |
| Jonckheere-Terpstra (decreasing) + sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-D) |
| Jonckheere-Terpstra (decreasing) + sidak (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-C) |
| Jonckheere-Terpstra (decreasing) + trend | 31 | 31 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Jonckheere-Terpstra (decreasing) + tukey (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-E) |
| Jonckheere-Terpstra (decreasing) + tukey (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-D) |
| Jonckheere-Terpstra (increasing) | 33 | 33 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Jonckheere-Terpstra (increasing) + bonferroni (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.C-D) |
| Jonckheere-Terpstra (increasing) + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-C) |
| Jonckheere-Terpstra (increasing) + dunnett (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Jonckheere-Terpstra (increasing) + dunnett (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Jonckheere-Terpstra (increasing) + dunnett_t3 (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-D) |
| Jonckheere-Terpstra (increasing) + dunnett_t3 (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Jonckheere-Terpstra (increasing) + fdr_bh (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.D-F) |
| Jonckheere-Terpstra (increasing) + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-F) |
| Jonckheere-Terpstra (increasing) + fdr_bky (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Jonckheere-Terpstra (increasing) + fdr_bky (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Jonckheere-Terpstra (increasing) + fdr_by (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.C-E) |
| Jonckheere-Terpstra (increasing) + fdr_by (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Jonckheere-Terpstra (increasing) + fisher (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Jonckheere-Terpstra (increasing) + fisher (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Jonckheere-Terpstra (increasing) + games_howell (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.C-F) |
| Jonckheere-Terpstra (increasing) + games_howell (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-E) |
| Jonckheere-Terpstra (increasing) + hochberg (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Jonckheere-Terpstra (increasing) + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Jonckheere-Terpstra (increasing) + holm_sidak (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Jonckheere-Terpstra (increasing) + holm_sidak (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-D) |
| Jonckheere-Terpstra (increasing) + newman_keuls (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.D-F) |
| Jonckheere-Terpstra (increasing) + newman_keuls (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-D) |
| Jonckheere-Terpstra (increasing) + sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-D) |
| Jonckheere-Terpstra (increasing) + sidak (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-E) |
| Jonckheere-Terpstra (increasing) + trend | 43 | 43 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Jonckheere-Terpstra (increasing) + tukey (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-C) |
| Jonckheere-Terpstra (increasing) + tukey (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Jonckheere-Terpstra (two) | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Jonckheere-Terpstra (two) + bonferroni (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-C) |
| Jonckheere-Terpstra (two) + dunnett (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.C-D) |
| Jonckheere-Terpstra (two) + dunnett (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Jonckheere-Terpstra (two) + dunnett_t3 (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Jonckheere-Terpstra (two) + dunnett_t3 (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Jonckheere-Terpstra (two) + fdr_bh (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.C-D) |
| Jonckheere-Terpstra (two) + fdr_bh (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Jonckheere-Terpstra (two) + fdr_bky (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Jonckheere-Terpstra (two) + fdr_bky (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Jonckheere-Terpstra (two) + fdr_by (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-C) |
| Jonckheere-Terpstra (two) + fisher (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Jonckheere-Terpstra (two) + fisher (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-D) |
| Jonckheere-Terpstra (two) + games_howell (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-E) |
| Jonckheere-Terpstra (two) + games_howell (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.B-A) |
| Jonckheere-Terpstra (two) + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Jonckheere-Terpstra (two) + hochberg (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-C) |
| Jonckheere-Terpstra (two) + holm_sidak (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Jonckheere-Terpstra (two) + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-D) |
| Jonckheere-Terpstra (two) + newman_keuls (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-D) |
| Jonckheere-Terpstra (two) + newman_keuls (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-C) |
| Jonckheere-Terpstra (two) + sidak (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.D-E) |
| Jonckheere-Terpstra (two) + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.020 (dunn_p.B-A) |
| Jonckheere-Terpstra (two) + trend | 34 | 34 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Jonckheere-Terpstra (two) + tukey (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Jonckheere-Terpstra (two) + tukey (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-D) |
| Kruskal-Wallis | 94 | 94 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Kruskal-Wallis + bonferroni (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-E) |
| Kruskal-Wallis + bonferroni (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Kruskal-Wallis + dunn | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.D-F) |
| Kruskal-Wallis + dunnett (all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Kruskal-Wallis + dunnett (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Kruskal-Wallis + dunnett_t3 (all) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-C) |
| Kruskal-Wallis + dunnett_t3 (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-D) |
| Kruskal-Wallis + fdr_bh (all) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Kruskal-Wallis + fdr_bh (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-D) |
| Kruskal-Wallis + fdr_bky (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.099 (dunn_p.A-B) |
| Kruskal-Wallis + fdr_bky (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-E) |
| Kruskal-Wallis + fdr_by (all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.C-D) |
| Kruskal-Wallis + fdr_by (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Kruskal-Wallis + fisher (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-B) |
| Kruskal-Wallis + fisher (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-C) |
| Kruskal-Wallis + games_howell (all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.A-D) |
| Kruskal-Wallis + games_howell (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Kruskal-Wallis + hochberg (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Kruskal-Wallis + hochberg (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.B-A) |
| Kruskal-Wallis + holm_sidak (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.D-F) |
| Kruskal-Wallis + holm_sidak (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Kruskal-Wallis + newman_keuls (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.A-E) |
| Kruskal-Wallis + newman_keuls (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Kruskal-Wallis + sidak (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.D-F) |
| Kruskal-Wallis + sidak (control) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-A) |
| Kruskal-Wallis + trend | 106 | 106 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Kruskal-Wallis + tukey (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (dunn_p.B-C) |
| Kruskal-Wallis + tukey (control) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.001 (dunn_p.B-C) |
| RM ANOVA (GG) | 71 | 71 | 0 | 0 | 0 | 100.000% | 0.018 (p) |
| RM ANOVA (GG) + bonferroni (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-D) |
| RM ANOVA (GG) + bonferroni (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.002 (p) |
| RM ANOVA (GG) + dunnett (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.013 (mc_p.A-B) |
| RM ANOVA (GG) + dunnett (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.360 (mc_p.A-C) |
| RM ANOVA (GG) + dunnett_t3 (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.181 (mc_p.C-D) |
| RM ANOVA (GG) + dunnett_t3 (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.212 (p) |
| RM ANOVA (GG) + fdr_bh (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (GG) + fdr_bh (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p) |
| RM ANOVA (GG) + fdr_bky (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.012 (mc_p.A-B) |
| RM ANOVA (GG) + fdr_bky (control) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.A-D) |
| RM ANOVA (GG) + fdr_by (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (GG) + fdr_by (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (GG) + fisher (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG) + fisher (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.042 (p) |
| RM ANOVA (GG) + games_howell (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.039 (p) |
| RM ANOVA (GG) + games_howell (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.B-D) |
| RM ANOVA (GG) + hochberg (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (GG) + hochberg (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.126 (p) |
| RM ANOVA (GG) + holm_sidak (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.008 (p) |
| RM ANOVA (GG) + holm_sidak (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| RM ANOVA (GG) + newman_keuls (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.076 (p) |
| RM ANOVA (GG) + sidak (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.B-C) |
| RM ANOVA (GG) + sidak (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.001 (p) |
| RM ANOVA (GG) + trend | 88 | 88 | 0 | 0 | 0 | 100.000% | 0.097 (p) |
| RM ANOVA (GG) + tukey (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.781 (mc_p.C-E) |
| RM ANOVA (GG) + tukey (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.035 (p) |
| RM ANOVA (GG), log | 66 | 42 | 24 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG), log + bonferroni (all) | 8 | 6 | 2 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (GG), log + bonferroni (control) | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| RM ANOVA (GG), log + dunnett (all) | 3 | 1 | 2 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.A-C) |
| RM ANOVA (GG), log + dunnett (control) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.023 (mc_p.B-D) |
| RM ANOVA (GG), log + dunnett_t3 (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.B-C) |
| RM ANOVA (GG), log + dunnett_t3 (control) | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.B-C) |
| RM ANOVA (GG), log + fdr_bh (all) | 7 | 4 | 3 | 0 | 0 | 100.000% | 0.000 (mc_p.C-D) |
| RM ANOVA (GG), log + fdr_bh (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p) |
| RM ANOVA (GG), log + fdr_bky (all) | 10 | 6 | 4 | 0 | 0 | 100.000% | 0.655 (mc_p.D-E) |
| RM ANOVA (GG), log + fdr_bky (control) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.078 (mc_p.A-D) |
| RM ANOVA (GG), log + fdr_by (all) | 9 | 6 | 3 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG), log + fdr_by (control) | 4 | 2 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p.A-C) |
| RM ANOVA (GG), log + fisher (all) | 8 | 7 | 1 | 0 | 0 | 100.000% | 0.003 (p) |
| RM ANOVA (GG), log + fisher (control) | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-A) |
| RM ANOVA (GG), log + games_howell (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.B-D) |
| RM ANOVA (GG), log + games_howell (control) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p.B-A) |
| RM ANOVA (GG), log + hochberg (all) | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (GG), log + hochberg (control) | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.001 (p) |
| RM ANOVA (GG), log + holm_sidak (all) | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (GG), log + holm_sidak (control) | 7 | 6 | 1 | 0 | 0 | 100.000% | 0.001 (p) |
| RM ANOVA (GG), log + newman_keuls (all) | 5 | 3 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| RM ANOVA (GG), log + newman_keuls (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.A-B) |
| RM ANOVA (GG), log + sidak (all) | 10 | 6 | 4 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (GG), log + sidak (control) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| RM ANOVA (GG), log + trend | 77 | 53 | 24 | 0 | 0 | 100.000% | 0.002 (p) |
| RM ANOVA (GG), log + tukey (all) | 5 | 3 | 2 | 0 | 0 | 100.000% | 0.583 (mc_p.A-C) |
| RM ANOVA (GG), log + tukey (control) | 7 | 3 | 4 | 0 | 0 | 100.000% | 0.808 (mc_p.A-D) |
| RM ANOVA (uncorrected) | 67 | 67 | 0 | 0 | 0 | 100.000% | 0.000 (gg_eps) |
| RM ANOVA (uncorrected) + bonferroni (all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.D-E) |
| RM ANOVA (uncorrected) + bonferroni (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.001 (p) |
| RM ANOVA (uncorrected) + dunnett (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.907 (mc_p.A-B) |
| RM ANOVA (uncorrected) + dunnett (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.026 (mc_p.A-C) |
| RM ANOVA (uncorrected) + dunnett_t3 (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.004 (mc_p.D-E) |
| RM ANOVA (uncorrected) + dunnett_t3 (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.A-C) |
| RM ANOVA (uncorrected) + fdr_bh (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (gg_eps) |
| RM ANOVA (uncorrected) + fdr_bh (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-D) |
| RM ANOVA (uncorrected) + fdr_bky (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.117 (mc_p.B-E) |
| RM ANOVA (uncorrected) + fdr_bky (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.466 (mc_p.A-B) |
| RM ANOVA (uncorrected) + fdr_by (all) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-E) |
| RM ANOVA (uncorrected) + fdr_by (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| RM ANOVA (uncorrected) + fisher (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.B-E) |
| RM ANOVA (uncorrected) + fisher (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.001 (gg_eps) |
| RM ANOVA (uncorrected) + games_howell (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.A-B) |
| RM ANOVA (uncorrected) + games_howell (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.A-C) |
| RM ANOVA (uncorrected) + hochberg (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.003 (gg_eps) |
| RM ANOVA (uncorrected) + hochberg (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-A) |
| RM ANOVA (uncorrected) + holm_sidak (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-D) |
| RM ANOVA (uncorrected) + holm_sidak (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected) + newman_keuls (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.025 (mc_p.B-E) |
| RM ANOVA (uncorrected) + newman_keuls (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.006 (mc_p.B-D) |
| RM ANOVA (uncorrected) + sidak (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.001 (mc_ci_hi.C-F) |
| RM ANOVA (uncorrected) + sidak (control) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected) + trend | 65 | 65 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected) + tukey (all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.235 (mc_p.B-D) |
| RM ANOVA (uncorrected) + tukey (control) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.023 (mc_p.A-C) |
| RM ANOVA (uncorrected), log | 72 | 56 | 16 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected), log + bonferroni (all) | 6 | 3 | 3 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| RM ANOVA (uncorrected), log + bonferroni (control) | 5 | 3 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| RM ANOVA (uncorrected), log + dunnett (all) | 5 | 3 | 2 | 0 | 0 | 100.000% | 0.079 (mc_p.B-D) |
| RM ANOVA (uncorrected), log + dunnett (control) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.487 (mc_p.A-C) |
| RM ANOVA (uncorrected), log + dunnett_t3 (all) | 7 | 6 | 1 | 0 | 0 | 100.000% | 0.052 (mc_p.B-C) |
| RM ANOVA (uncorrected), log + dunnett_t3 (control) | 7 | 3 | 4 | 0 | 0 | 100.000% | 0.012 (mc_p.A-B) |
| RM ANOVA (uncorrected), log + fdr_bh (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected), log + fdr_bh (control) | 11 | 9 | 2 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected), log + fdr_bky (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.C-D) |
| RM ANOVA (uncorrected), log + fdr_bky (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected), log + fdr_by (all) | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected), log + fdr_by (control) | 7 | 5 | 2 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected), log + fisher (all) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected), log + fisher (control) | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected), log + games_howell (all) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.003 (mc_p.B-D) |
| RM ANOVA (uncorrected), log + games_howell (control) | 15 | 9 | 6 | 0 | 0 | 100.000% | 0.028 (mc_p.A-B) |
| RM ANOVA (uncorrected), log + hochberg (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected), log + hochberg (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected), log + holm_sidak (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected), log + holm_sidak (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected), log + newman_keuls (all) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.271 (mc_p.A-B) |
| RM ANOVA (uncorrected), log + newman_keuls (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| RM ANOVA (uncorrected), log + sidak (all) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.C-E) |
| RM ANOVA (uncorrected), log + sidak (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.008 (mc_p.B-E) |
| RM ANOVA (uncorrected), log + trend | 76 | 62 | 14 | 0 | 0 | 100.000% | 0.000 (subj_p) |
| RM ANOVA (uncorrected), log + tukey (all) | 7 | 4 | 3 | 0 | 0 | 100.000% | 0.571 (mc_p.C-D) |
| RM ANOVA (uncorrected), log + tukey (control) | 5 | 3 | 2 | 0 | 0 | 100.000% | 0.008 (mc_p.A-D) |
| Welch/Brown-Forsythe | 114 | 114 | 0 | 0 | 0 | 100.000% | 0.002 (p) |
| Welch/Brown-Forsythe + bonferroni (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Welch/Brown-Forsythe + bonferroni (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| Welch/Brown-Forsythe + dunnett (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.011 (mc_p.C-D) |
| Welch/Brown-Forsythe + dunnett (control) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.013 (mc_p.A-E) |
| Welch/Brown-Forsythe + dunnett_t3 (all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.015 (mc_p.A-D) |
| Welch/Brown-Forsythe + dunnett_t3 (control) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.A-B) |
| Welch/Brown-Forsythe + fdr_bh (all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Welch/Brown-Forsythe + fdr_bh (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| Welch/Brown-Forsythe + fdr_bky (all) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.047 (mc_p.B-C) |
| Welch/Brown-Forsythe + fdr_bky (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (bart_p) |
| Welch/Brown-Forsythe + fdr_by (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| Welch/Brown-Forsythe + fdr_by (control) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (lev_p) |
| Welch/Brown-Forsythe + fisher (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.D-F) |
| Welch/Brown-Forsythe + fisher (control) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-A) |
| Welch/Brown-Forsythe + games_howell (all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.921 (mc_p.B-C) |
| Welch/Brown-Forsythe + games_howell (control) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.B-D) |
| Welch/Brown-Forsythe + hochberg (all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Welch/Brown-Forsythe + hochberg (control) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Welch/Brown-Forsythe + holm_sidak (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| Welch/Brown-Forsythe + holm_sidak (control) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-C) |
| Welch/Brown-Forsythe + newman_keuls (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.A-B) |
| Welch/Brown-Forsythe + newman_keuls (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Welch/Brown-Forsythe + sidak (all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.037 (mc_p.A-B) |
| Welch/Brown-Forsythe + sidak (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (bart_p) |
| Welch/Brown-Forsythe + trend | 112 | 112 | 0 | 0 | 0 | 100.000% | 0.001 (trend_p) |
| Welch/Brown-Forsythe + tukey (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.C-D) |
| Welch/Brown-Forsythe + tukey (control) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.096 (mc_p.A-B) |
| Welch/Brown-Forsythe, log | 113 | 68 | 45 | 0 | 0 | 100.000% | 0.001 (p) |
| Welch/Brown-Forsythe, log + bonferroni (all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| Welch/Brown-Forsythe, log + bonferroni (control) | 12 | 6 | 6 | 0 | 0 | 100.000% | 0.000 (mc_p.A-D) |
| Welch/Brown-Forsythe, log + dunnett (all) | 11 | 9 | 2 | 0 | 0 | 100.000% | 0.008 (mc_p.D-E) |
| Welch/Brown-Forsythe, log + dunnett (control) | 10 | 7 | 3 | 0 | 0 | 100.000% | 0.009 (mc_p.A-B) |
| Welch/Brown-Forsythe, log + dunnett_t3 (all) | 11 | 6 | 5 | 0 | 0 | 100.000% | 0.057 (mc_p.B-D) |
| Welch/Brown-Forsythe, log + dunnett_t3 (control) | 8 | 7 | 1 | 0 | 0 | 100.000% | 0.011 (mc_p.B-A) |
| Welch/Brown-Forsythe, log + fdr_bh (all) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| Welch/Brown-Forsythe, log + fdr_bh (control) | 14 | 11 | 3 | 0 | 0 | 100.000% | 0.000 (p) |
| Welch/Brown-Forsythe, log + fdr_bky (all) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.009 (p) |
| Welch/Brown-Forsythe, log + fdr_bky (control) | 6 | 3 | 3 | 0 | 0 | 100.000% | 0.000 (bart_p) |
| Welch/Brown-Forsythe, log + fdr_by (all) | 11 | 10 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-B) |
| Welch/Brown-Forsythe, log + fdr_by (control) | 10 | 6 | 4 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-F) |
| Welch/Brown-Forsythe, log + fisher (all) | 10 | 8 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-B) |
| Welch/Brown-Forsythe, log + fisher (control) | 7 | 4 | 3 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-D) |
| Welch/Brown-Forsythe, log + games_howell (all) | 6 | 4 | 2 | 0 | 0 | 100.000% | 0.002 (mc_p.D-E) |
| Welch/Brown-Forsythe, log + games_howell (control) | 12 | 7 | 5 | 0 | 0 | 100.000% | 0.002 (mc_p.B-D) |
| Welch/Brown-Forsythe, log + hochberg (all) | 4 | 2 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-D) |
| Welch/Brown-Forsythe, log + hochberg (control) | 8 | 5 | 3 | 0 | 0 | 100.000% | 0.000 (bart_chi2) |
| Welch/Brown-Forsythe, log + holm_sidak (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.C-E) |
| Welch/Brown-Forsythe, log + holm_sidak (control) | 7 | 4 | 3 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-A) |
| Welch/Brown-Forsythe, log + newman_keuls (all) | 9 | 5 | 4 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| Welch/Brown-Forsythe, log + newman_keuls (control) | 11 | 6 | 5 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| Welch/Brown-Forsythe, log + sidak (all) | 9 | 7 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| Welch/Brown-Forsythe, log + sidak (control) | 10 | 6 | 4 | 0 | 0 | 100.000% | 0.001 (bart_chi2) |
| Welch/Brown-Forsythe, log + trend | 113 | 81 | 32 | 0 | 0 | 100.000% | 0.001 (trend_p) |
| Welch/Brown-Forsythe, log + tukey (all) | 12 | 6 | 6 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-E) |
| Welch/Brown-Forsythe, log + tukey (control) | 9 | 7 | 2 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.B-A) |
| mixed model | 81 | 81 | 0 | 0 | 0 | 100.000% | 0.501 (p) |
| mixed model + bonferroni (all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.067 (lrt_p) |
| mixed model + bonferroni (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.162 (p) |
| mixed model + dunnett (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.899 (mc_p.B-C) |
| mixed model + dunnett (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.008 (p) |
| mixed model + dunnett_t3 (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.075 (p) |
| mixed model + dunnett_t3 (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.002 (p) |
| mixed model + fdr_bh (all) | 10 | 9 | 1 | 0 | 0 | 100.000% | 0.013 (mc_p_raw.A-B) |
| mixed model + fdr_bh (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.055 (p) |
| mixed model + fdr_bky (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.009 (p) |
| mixed model + fdr_bky (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.031 (p) |
| mixed model + fdr_by (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.007 (p) |
| mixed model + fdr_by (control) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.056 (p) |
| mixed model + fisher (all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.063 (p) |
| mixed model + fisher (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.040 (p) |
| mixed model + games_howell (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.013 (p) |
| mixed model + games_howell (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.074 (p) |
| mixed model + hochberg (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.006 (p) |
| mixed model + hochberg (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.042 (p) |
| mixed model + holm_sidak (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.031 (p) |
| mixed model + holm_sidak (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.208 (p) |
| mixed model + newman_keuls (all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.045 (mc_p_raw.A-B) |
| mixed model + newman_keuls (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.021 (p) |
| mixed model + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p) |
| mixed model + sidak (control) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.029 (p) |
| mixed model + trend | 78 | 78 | 0 | 0 | 0 | 100.000% | 0.397 (p) |
| mixed model + tukey (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.310 (mc_p.A-E) |
| mixed model + tukey (control) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.501 (mc_p.A-E) |
| mixed model, log | 87 | 76 | 11 | 0 | 0 | 100.000% | 0.141 (p) |
| mixed model, log + bonferroni (all) | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.006 (p) |
| mixed model, log + bonferroni (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.019 (p) |
| mixed model, log + dunnett (all) | 12 | 11 | 1 | 0 | 0 | 100.000% | 0.086 (mc_p.A-D) |
| mixed model, log + dunnett (control) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.010 (mc_p.A-C) |
| mixed model, log + dunnett_t3 (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.331 (mc_p.A-C) |
| mixed model, log + dunnett_t3 (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.009 (p) |
| mixed model, log + fdr_bh (all) | 9 | 5 | 4 | 0 | 0 | 100.000% | 0.006 (mc_p_raw.A-C) |
| mixed model, log + fdr_bh (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.062 (mc_p_raw.B-A) |
| mixed model, log + fdr_bky (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.993 (mc_p.D-F) |
| mixed model, log + fdr_bky (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.721 (mc_p.B-A) |
| mixed model, log + fdr_by (all) | 6 | 4 | 2 | 0 | 0 | 100.000% | 0.009 (p) |
| mixed model, log + fdr_by (control) | 6 | 4 | 2 | 0 | 0 | 100.000% | 0.005 (p) |
| mixed model, log + fisher (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.031 (p) |
| mixed model, log + fisher (control) | 11 | 5 | 6 | 0 | 0 | 100.000% | 0.009 (p) |
| mixed model, log + games_howell (all) | 7 | 6 | 1 | 0 | 0 | 100.000% | 0.034 (lrt_p) |
| mixed model, log + games_howell (control) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.269 (lrt_p) |
| mixed model, log + hochberg (all) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.012 (mc_p_raw.A-B) |
| mixed model, log + hochberg (control) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.013 (p) |
| mixed model, log + holm_sidak (all) | 10 | 9 | 1 | 0 | 0 | 100.000% | 0.042 (p) |
| mixed model, log + holm_sidak (control) | 7 | 5 | 2 | 0 | 0 | 100.000% | 0.011 (p) |
| mixed model, log + newman_keuls (all) | 9 | 4 | 5 | 0 | 0 | 100.000% | 0.060 (mc_p_raw.A-B) |
| mixed model, log + newman_keuls (control) | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.014 (p) |
| mixed model, log + sidak (all) | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.008 (mc_p_raw.A-B) |
| mixed model, log + sidak (control) | 6 | 4 | 2 | 0 | 0 | 100.000% | 0.002 (p) |
| mixed model, log + trend | 80 | 62 | 18 | 0 | 0 | 100.000% | 0.040 (p) |
| mixed model, log + tukey (all) | 7 | 4 | 3 | 0 | 0 | 100.000% | 0.028 (p) |
| mixed model, log + tukey (control) | 7 | 5 | 2 | 0 | 0 | 100.000% | 0.021 (mc_p.A-B) |
| ordinary | 107 | 107 | 0 | 0 | 0 | 100.000% | 0.002 (bart_chi2) |
| ordinary (NIST StRD) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.005 (bart_chi2) |
| ordinary + bonferroni (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.C-D) |
| ordinary + bonferroni (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-F) |
| ordinary + dunnett (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.014 (mc_p.D-E) |
| ordinary + dunnett (control) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.044 (mc_p.A-B) |
| ordinary + dunnett_t3 (all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.023 (mc_p.D-F) |
| ordinary + dunnett_t3 (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.033 (mc_p.A-C) |
| ordinary + fdr_bh (all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.C-D) |
| ordinary + fdr_bh (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-C) |
| ordinary + fdr_bky (all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.B-D) |
| ordinary + fdr_bky (control) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.B-E) |
| ordinary + fdr_by (all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.001 (p) |
| ordinary + fdr_by (control) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (lev_p) |
| ordinary + fisher (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.001 (mc_ci_hi.B-D) |
| ordinary + fisher (control) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.001 (bart_chi2) |
| ordinary + games_howell (all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (bart_chi2) |
| ordinary + games_howell (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.B-D) |
| ordinary + hochberg (all) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-B) |
| ordinary + hochberg (control) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (bart_p) |
| ordinary + holm_sidak (all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.D-E) |
| ordinary + holm_sidak (control) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.442 (mc_p.A-D) |
| ordinary + newman_keuls (all) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-D) |
| ordinary + newman_keuls (control) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.025 (mc_p.A-C) |
| ordinary + sidak (all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.D-E) |
| ordinary + sidak (control) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (bart_chi2) |
| ordinary + trend | 112 | 112 | 0 | 0 | 0 | 100.000% | 0.003 (trend_p) |
| ordinary + tukey (all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.966 (mc_p.A-C) |
| ordinary + tukey (control) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.347 (mc_p.A-B) |
| ordinary, log | 108 | 83 | 25 | 0 | 0 | 100.000% | 0.000 (bart_p) |
| ordinary, log + bonferroni (all) | 13 | 8 | 5 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.A-F) |
| ordinary, log + bonferroni (control) | 11 | 9 | 2 | 0 | 0 | 100.000% | 0.000 (bart_chi2) |
| ordinary, log + dunnett (all) | 10 | 9 | 1 | 0 | 0 | 100.000% | 0.112 (mc_p.C-E) |
| ordinary, log + dunnett (control) | 18 | 14 | 4 | 0 | 0 | 100.000% | 0.011 (mc_p.B-D) |
| ordinary, log + dunnett_t3 (all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.196 (mc_p.A-B) |
| ordinary, log + dunnett_t3 (control) | 7 | 5 | 2 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.B-C) |
| ordinary, log + fdr_bh (all) | 10 | 9 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.C-D) |
| ordinary, log + fdr_bh (control) | 6 | 4 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| ordinary, log + fdr_bky (all) | 9 | 7 | 2 | 0 | 0 | 100.000% | 0.001 (mc_p.C-D) |
| ordinary, log + fdr_bky (control) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.A-D) |
| ordinary, log + fdr_by (all) | 11 | 9 | 2 | 0 | 0 | 100.000% | 0.000 (mc_p.C-E) |
| ordinary, log + fdr_by (control) | 6 | 5 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p.A-C) |
| ordinary, log + fisher (all) | 11 | 8 | 3 | 0 | 0 | 100.000% | 0.042 (mc_ci_lo.A-E) |
| ordinary, log + fisher (control) | 9 | 6 | 3 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.A-C) |
| ordinary, log + games_howell (all) | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.010 (mc_p.C-F) |
| ordinary, log + games_howell (control) | 11 | 9 | 2 | 0 | 0 | 100.000% | 0.008 (mc_p.B-E) |
| ordinary, log + hochberg (all) | 5 | 3 | 2 | 0 | 0 | 100.000% | 0.000 (bart_chi2) |
| ordinary, log + hochberg (control) | 10 | 9 | 1 | 0 | 0 | 100.000% | 0.005 (p) |
| ordinary, log + holm_sidak (all) | 9 | 7 | 2 | 0 | 0 | 100.000% | 0.003 (mc_p.B-D) |
| ordinary, log + holm_sidak (control) | 6 | 4 | 2 | 0 | 0 | 100.000% | 0.000 (lev_p) |
| ordinary, log + newman_keuls (all) | 8 | 5 | 3 | 0 | 0 | 100.000% | 0.000 (mc_p_raw.B-E) |
| ordinary, log + newman_keuls (control) | 7 | 6 | 1 | 0 | 0 | 100.000% | 0.031 (mc_p.A-C) |
| ordinary, log + sidak (all) | 12 | 10 | 2 | 0 | 0 | 100.000% | 0.000 (bart_chi2) |
| ordinary, log + sidak (control) | 8 | 5 | 3 | 0 | 0 | 100.000% | 0.003 (bart_chi2) |
| ordinary, log + trend | 111 | 83 | 28 | 0 | 0 | 100.000% | 0.001 (bart_chi2) |
| ordinary, log + tukey (all) | 10 | 9 | 1 | 0 | 0 | 100.000% | 0.003 (mc_p.D-E) |
| ordinary, log + tukey (control) | 10 | 7 | 3 | 0 | 0 | 100.000% | 0.014 (mc_p.B-A) |

By data shape: certified 11 (100.000%); constant 561 (100.000%); dataset 9 (100.000%); extreme 520 (100.000%); heavy 534 (100.000%); missing 555 (100.000%); normal 509 (100.000%); signs 535 (100.000%); skewed 540 (100.000%); ties 521 (100.000%); tiny 505 (100.000%); unbalanced 522 (100.000%)

### anova2 (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| RM both, GLM, additive model | 218 | 214 | 4 | 0 | 0 | 100.000% | 0.002 (gg_eps) |
| RM both, GLM, full model | 217 | 214 | 3 | 0 | 0 | 100.000% | 0.002 (gg_eps) |
| RM both, mixed model, additive model | 159 | 159 | 0 | 0 | 0 | 100.000% | 0.016 (p.col) |
| RM both, mixed model, full model | 169 | 169 | 0 | 0 | 0 | 100.000% | 0.021 (p.col) |
| RM rows, GLM, additive model | 228 | 224 | 4 | 0 | 0 | 100.000% | 0.001 (gg_eps) |
| RM rows, GLM, full model | 190 | 182 | 8 | 0 | 0 | 100.000% | 0.001 (gg_eps) |
| RM rows, mixed model, additive model | 138 | 138 | 0 | 0 | 0 | 100.000% | 0.027 (p.row) |
| RM rows, mixed model, full model | 135 | 134 | 1 | 0 | 0 | 100.000% | 0.168 (p.row) |
| additive model | 147 | 147 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + bonferroni (main_cols, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Main effect:B-C) |
| additive model + bonferroni (main_cols, per_row) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| additive model + bonferroni (main_rows, all) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Main effect:Row 2-Row 3) |
| additive model + bonferroni (main_rows, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + bonferroni (within_cols, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.D:Row 1-Row 4) |
| additive model + bonferroni (within_cols, per_row) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + bonferroni (within_rows, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + bonferroni (within_rows, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:A-B) |
| additive model + fdr_bh (main_cols, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + fdr_bh (main_cols, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:A-B) |
| additive model + fdr_bh (main_rows, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:Row 2-Row 3) |
| additive model + fdr_bh (main_rows, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:Row 1-Row 2) |
| additive model + fdr_bh (within_cols, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + fdr_bh (within_cols, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.B:Row 3-Row 4) |
| additive model + fdr_bh (within_rows, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + fdr_bh (within_rows, per_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:A-B) |
| additive model + fdr_bky (main_cols, all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| additive model + fdr_bky (main_cols, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.177 (mc_p.Main effect:A-B) |
| additive model + fdr_bky (main_rows, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + fdr_bky (main_rows, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.Main effect:Row 1-Row 3) |
| additive model + fdr_bky (within_cols, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| additive model + fdr_bky (within_cols, per_row) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.B:Row 1-Row 3) |
| additive model + fdr_bky (within_rows, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:A-D) |
| additive model + fdr_bky (within_rows, per_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + fisher (main_cols, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:A-B) |
| additive model + fisher (main_cols, per_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:A-B) |
| additive model + fisher (main_rows, all) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Main effect:Row 3-Row 4) |
| additive model + fisher (main_rows, per_row) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + fisher (within_cols, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.B:Row 1-Row 2) |
| additive model + fisher (within_cols, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.A:Row 1-Row 3) |
| additive model + fisher (within_rows, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 3:B-C) |
| additive model + fisher (within_rows, per_row) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2:A-C) |
| additive model + hochberg (main_cols, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + hochberg (main_cols, per_row) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + hochberg (main_rows, all) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| additive model + hochberg (main_rows, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + hochberg (within_cols, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + hochberg (within_cols, per_row) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + hochberg (within_rows, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + hochberg (within_rows, per_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (f.col) |
| additive model + holm_sidak (main_cols, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + holm_sidak (main_cols, per_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:C-D) |
| additive model + holm_sidak (main_rows, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.801 (mc_p.Main effect:Row 2-Row 3) |
| additive model + holm_sidak (main_rows, per_row) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| additive model + holm_sidak (within_cols, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.001 (pct.row) |
| additive model + holm_sidak (within_cols, per_row) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.B:Row 3-Row 4) |
| additive model + holm_sidak (within_rows, all) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 3:A-B) |
| additive model + holm_sidak (within_rows, per_row) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:A-C) |
| additive model + sidak (main_cols, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + sidak (main_cols, per_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| additive model + sidak (main_rows, all) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + sidak (main_rows, per_row) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.016 (mc_p.Main effect:1-2) |
| additive model + sidak (within_cols, all) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.C:Row 3-Row 4) |
| additive model + sidak (within_cols, per_row) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.B:Row 2-Row 3) |
| additive model + sidak (within_rows, all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2:A-C) |
| additive model + sidak (within_rows, per_row) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| additive model + tukey (main_cols, all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.646 (mc_p.Main effect:A-B) |
| additive model + tukey (main_cols, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:A-B) |
| additive model + tukey (main_rows, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.004 (mc_p.Main effect:Row 2-Row 3) |
| additive model + tukey (main_rows, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.068 (mc_p.Main effect:Row 1-Row 2) |
| additive model + tukey (within_cols, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| additive model + tukey (within_cols, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.204 (mc_p.B:Row 3-Row 4) |
| additive model + tukey (within_rows, all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| additive model + tukey (within_rows, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.060 (mc_p.Row 1:A-B) |
| full model | 161 | 161 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| full model + bonferroni (main_cols, all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:A-C) |
| full model + bonferroni (main_cols, per_row) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + bonferroni (main_rows, all) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (p.int) |
| full model + bonferroni (main_rows, per_row) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:Row 3-Row 4) |
| full model + bonferroni (within_cols, all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.A:Row 1-Row 2) |
| full model + bonferroni (within_cols, per_row) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.C:Row 2-Row 3) |
| full model + bonferroni (within_rows, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.int) |
| full model + bonferroni (within_rows, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 3:A-C) |
| full model + fdr_bh (main_cols, all) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| full model + fdr_bh (main_cols, per_row) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (pct.int) |
| full model + fdr_bh (main_rows, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:Row 1-Row 3) |
| full model + fdr_bh (main_rows, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:Row 2-Row 4) |
| full model + fdr_bh (within_cols, all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + fdr_bh (within_cols, per_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + fdr_bh (within_rows, all) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + fdr_bh (within_rows, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pct.int) |
| full model + fdr_bky (main_cols, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.163 (mc_p.Main effect:A-B) |
| full model + fdr_bky (main_cols, per_row) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (pct.int) |
| full model + fdr_bky (main_rows, all) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:Row 3-Row 4) |
| full model + fdr_bky (main_rows, per_row) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (pct.int) |
| full model + fdr_bky (within_cols, all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (pct.int) |
| full model + fdr_bky (within_cols, per_row) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.002 (pct.row) |
| full model + fdr_bky (within_rows, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1:C-D) |
| full model + fdr_bky (within_rows, per_row) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:A-B) |
| full model + fisher (main_cols, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (pct.int) |
| full model + fisher (main_cols, per_row) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Main effect:B-C) |
| full model + fisher (main_rows, all) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.002 (pct.int) |
| full model + fisher (main_rows, per_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Main effect:Row 1-Row 2) |
| full model + fisher (within_cols, all) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.A:Row 1-Row 2) |
| full model + fisher (within_cols, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.A:Row 2-Row 3) |
| full model + fisher (within_rows, all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2:B-D) |
| full model + fisher (within_rows, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 3:B-C) |
| full model + hochberg (main_cols, all) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (pct.row) |
| full model + hochberg (main_cols, per_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:A-C) |
| full model + hochberg (main_rows, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + hochberg (main_rows, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:Row 1-Row 4) |
| full model + hochberg (within_cols, all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + hochberg (within_cols, per_row) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.D:Row 1-Row 3) |
| full model + hochberg (within_rows, all) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| full model + hochberg (within_rows, per_row) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + holm_sidak (main_cols, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Main effect:A-D) |
| full model + holm_sidak (main_cols, per_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.001 (pct.col) |
| full model + holm_sidak (main_rows, all) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + holm_sidak (main_rows, per_row) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + holm_sidak (within_cols, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.A:Row 1-Row 3) |
| full model + holm_sidak (within_cols, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pct.col) |
| full model + holm_sidak (within_rows, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B-C) |
| full model + holm_sidak (within_rows, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:A-B) |
| full model + sidak (main_cols, all) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| full model + sidak (main_cols, per_row) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Main effect:A-B) |
| full model + sidak (main_rows, all) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + sidak (main_rows, per_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Main effect:Row 2-Row 4) |
| full model + sidak (within_cols, all) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.A:Row 3-Row 4) |
| full model + sidak (within_cols, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.C:Row 1-Row 2) |
| full model + sidak (within_rows, all) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B-C) |
| full model + sidak (within_rows, per_row) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:A-D) |
| full model + tukey (main_cols, all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + tukey (main_cols, per_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p.row) |
| full model + tukey (main_rows, all) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.013 (mc_p.Main effect:Row 1-Row 3) |
| full model + tukey (main_rows, per_row) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.056 (mc_p.Main effect:Row 1-Row 2) |
| full model + tukey (within_cols, all) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (p.col) |
| full model + tukey (within_cols, per_row) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.022 (mc_p.A:Row 1-Row 4) |
| full model + tukey (within_rows, all) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (p.int) |
| full model + tukey (within_rows, per_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.728 (mc_p.Row 1:B-C) |

By data shape: constant 302 (100.000%); dataset 3 (100.000%); extreme 302 (100.000%); heavy 288 (100.000%); missing 291 (100.000%); normal 268 (100.000%); signs 290 (100.000%); skewed 315 (100.000%); ties 291 (100.000%); tiny 321 (100.000%); unbalanced 278 (100.000%)

### anova3 (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 2×2×2, full model | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×2, full model + bonferroni (all), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B2C1-Row 2:B2C2) |
| 2×2×2, full model + bonferroni (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×2, full model + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ss.a) |
| 2×2×2, full model + bonferroni (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C2-Row 2:B1C2) |
| 2×2×2, full model + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, full model + bonferroni (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model + bonferroni (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, full model + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×2, full model + dunnett (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (pct.ab) |
| 2×2×2, full model + dunnett (below), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×2, full model + dunnett (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 1:B1C2) |
| 2×2×2, full model + dunnett (one_factor) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + dunnett (rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + dunnett (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model + dunnett (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.012 (mc_p.Row 2-Row 1) |
| 2×2×2, full model + fdr_bh (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×2, full model + fdr_bh (below) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×2, full model + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, full model + fdr_bh (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, full model + fdr_bh (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×2, full model + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C2) |
| 2×2×2, full model + fdr_bh (one_factor) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B2C1) |
| 2×2×2, full model + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×2, full model + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×2, full model + fdr_bh (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, full model + fdr_bh (rows_control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×2, full model + fdr_bh (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×2, full model + fdr_bky (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, full model + fdr_bky (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + fdr_bky (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×2, full model + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.ac) |
| 2×2×2, full model + fdr_bky (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + fdr_bky (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + fdr_bky (control), consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (f.bc) |
| 2×2×2, full model + fdr_bky (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×2, full model + fdr_bky (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, full model + fdr_bky (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.abc) |
| 2×2×2, full model + fdr_bky (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.007 (mc_p.Row 1-Row 2) |
| 2×2×2, full model + fdr_bky (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×2×2, full model + fdr_bky (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (f.c) |
| 2×2×2, full model + fisher (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, full model + fisher (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + fisher (below) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model + fisher (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (pct.a) |
| 2×2×2, full model + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B2C1) |
| 2×2×2, full model + fisher (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + fisher (one_factor) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.bc) |
| 2×2×2, full model + fisher (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + fisher (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, full model + hochberg (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×2, full model + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.ac) |
| 2×2×2, full model + hochberg (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model + hochberg (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×2, full model + hochberg (one_factor) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×2, full model + hochberg (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×2, full model + hochberg (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, full model + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, full model + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + holm_sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 2×2×2, full model + holm_sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×2, full model + holm_sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + holm_sidak (rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×2, full model + holm_sidak (rows), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, full model + holm_sidak (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×2, full model + holm_sidak (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + holm_sidak (rows_control), consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×2, full model + holm_sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model + sidak (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×2, full model + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model + sidak (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×2×2, full model + sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + sidak (rows_control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + sidak (rows_control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, full model + sidak (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + tukey (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (f.abc) |
| 2×2×2, full model + tukey (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model + tukey (one_factor) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 2×2×2, full model + tukey (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, full model + tukey (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×2, full model, consolidate b | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model, consolidate c | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×2, full model, matched A | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 2×2×2, full model, matched A + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×2×2, full model, matched A + bonferroni (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, full model, matched A + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, full model, matched A + bonferroni (rows) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched A + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, full model, matched A + bonferroni (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (f.a) |
| 2×2×2, full model, matched A + bonferroni (rows_control), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched A + dunnett (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 2×2×2, full model, matched A + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×2×2, full model, matched A + dunnett (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model, matched A + dunnett (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×2, full model, matched A + fdr_bh (all) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched A + fdr_bh (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×2, full model, matched A + fdr_bh (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×2×2, full model, matched A + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×2, full model, matched A + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.095 (lrt_p) |
| 2×2×2, full model, matched A + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×2×2, full model, matched A + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.a) |
| 2×2×2, full model, matched A + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×2, full model, matched A + fdr_bky (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model, matched A + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C1-Row 2:B2C1) |
| 2×2×2, full model, matched A + fdr_bky (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×2×2, full model, matched A + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, full model, matched A + fisher (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 2×2×2, full model, matched A + fisher (one_factor), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 2×2×2, full model, matched A + fisher (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 2×2×2, full model, matched A + hochberg (one_factor), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched A + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.ab) |
| 2×2×2, full model, matched A + holm_sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×2×2, full model, matched A + holm_sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.095 (lrt_p) |
| 2×2×2, full model, matched A + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, full model, matched A + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 2×2×2, full model, matched A + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.ab) |
| 2×2×2, full model, matched A + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model, matched A + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×2, full model, matched A + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×2, full model, matched A + tukey (all) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched A + tukey (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 2×2×2, full model, matched A + tukey (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, full model, matched A + tukey (control) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched A + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×2, full model, matched A + tukey (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.Row 1-Row 2) |
| 2×2×2, full model, matched A + tukey (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×2×2, full model, matched A, consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.116 (lrt_p) |
| 2×2×2, full model, matched A, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×2×2, full model, matched B | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 2×2×2, full model, matched B + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 2×2×2, full model, matched B + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 2×2×2, full model, matched B + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, full model, matched B + bonferroni (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×2, full model, matched B + dunnett (below) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched B + dunnett (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×2, full model, matched B + dunnett (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 2×2×2, full model, matched B + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 2×2×2, full model, matched B + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model, matched B + fdr_bh (all) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched B + fdr_bh (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, full model, matched B + fdr_bh (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×2, full model, matched B + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, full model, matched B + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 2×2×2, full model, matched B + fdr_bh (rows) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched B + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, full model, matched B + fdr_bh (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.b) |
| 2×2×2, full model, matched B + fdr_bky (all), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched B + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model, matched B + fdr_bky (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×2, full model, matched B + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.067 (lrt_p) |
| 2×2×2, full model, matched B + fdr_bky (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×2, full model, matched B + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.ac) |
| 2×2×2, full model, matched B + fdr_bky (rows_control), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched B + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 2×2×2, full model, matched B + fisher (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.006 (p.b) |
| 2×2×2, full model, matched B + hochberg (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 2×2×2, full model, matched B + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model, matched B + hochberg (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, full model, matched B + hochberg (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, full model, matched B + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model, matched B + hochberg (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 2×2×2, full model, matched B + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 2×2×2, full model, matched B + holm_sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.b) |
| 2×2×2, full model, matched B + holm_sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, full model, matched B + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×2, full model, matched B + holm_sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×2, full model, matched B + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, full model, matched B + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×2, full model, matched B + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.ab) |
| 2×2×2, full model, matched B + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.067 (lrt_p) |
| 2×2×2, full model, matched B + sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model, matched B + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×2, full model, matched B + sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×2, full model, matched B + sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, full model, matched B + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×2, full model, matched B + tukey (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (p.bc) |
| 2×2×2, full model, matched B + tukey (rows_control), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched B, consolidate b | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×2, full model, matched B, consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×2, full model, matched C | 8 | 7 | 1 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×2, full model, matched C + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model, matched C + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 2×2×2, full model, matched C + dunnett (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, full model, matched C + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, full model, matched C + dunnett (rows_control), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched C + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×2, full model, matched C + fdr_bh (rows) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.009 (p.a) |
| 2×2×2, full model, matched C + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model, matched C + fisher (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.ac) |
| 2×2×2, full model, matched C + fisher (one_factor), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×2, full model, matched C + fisher (rows_control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model, matched C + hochberg (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, full model, matched C + holm_sidak (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.ab) |
| 2×2×2, full model, matched C + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.bc) |
| 2×2×2, full model, matched C + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 2×2×2, full model, matched C + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×2, full model, matched C + holm_sidak (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.006 (p.a) |
| 2×2×2, full model, matched C + sidak (all) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model, matched C + sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, full model, matched C + sidak (one_factor) | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.001 (p.abc) |
| 2×2×2, full model, matched C + sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×2, full model, matched C + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.067 (lrt_p) |
| 2×2×2, full model, matched C + sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×2×2, full model, matched C + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.020 (mc_ci_hi.Row 1:B1C1-Row 1:B1C2) |
| 2×2×2, full model, matched C + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, full model, matched C, consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×2, main effects | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (ss.a) |
| 2×2×2, main effects + bonferroni (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 2:B2C2) |
| 2×2×2, main effects + bonferroni (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2:B1C2-Row 2:B2C2) |
| 2×2×2, main effects + bonferroni (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects + bonferroni (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B2C2-Row 2:B2C2) |
| 2×2×2, main effects + bonferroni (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B1C1) |
| 2×2×2, main effects + bonferroni (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 1:B1C2) |
| 2×2×2, main effects + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects + dunnett (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, main effects + dunnett (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + dunnett (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects + fdr_bh (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 1:B1C2) |
| 2×2×2, main effects + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B1C2) |
| 2×2×2, main effects + fdr_bh (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 1:B2C2) |
| 2×2×2, main effects + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects + fdr_bh (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.b) |
| 2×2×2, main effects + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + fdr_bky (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + fdr_bky (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects + fdr_bky (one_factor), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, main effects + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×2×2, main effects + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×2×2, main effects + fisher (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + fisher (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, main effects + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 2×2×2, main effects + fisher (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects + fisher (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C1-Row 2:B1C2) |
| 2×2×2, main effects + fisher (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×2, main effects + fisher (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, main effects + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + hochberg (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B2C1) |
| 2×2×2, main effects + hochberg (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + hochberg (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + holm_sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 2×2×2, main effects + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C2) |
| 2×2×2, main effects + holm_sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C1-Row 2:B1C2) |
| 2×2×2, main effects + holm_sidak (one_factor), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + holm_sidak (rows), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×2×2, main effects + sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B2C1-Row 2:B2C2) |
| 2×2×2, main effects + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 2:B1C1) |
| 2×2×2, main effects + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, main effects + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×2, main effects + sidak (rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1-Row 2) |
| 2×2×2, main effects + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 2:B1C2) |
| 2×2×2, main effects + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (mc_p.Row 1:B2C1-Row 2:B2C2) |
| 2×2×2, main effects + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 2×2×2, main effects + tukey (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 2×2×2, main effects + tukey (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B2C2) |
| 2×2×2, main effects + tukey (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 2×2×2, main effects + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects, consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×2, main effects, consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects, matched A | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects, matched A + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×2, main effects, matched A + bonferroni (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×2×2, main effects, matched A + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, main effects, matched A + dunnett (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 2×2×2, main effects, matched A + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.b) |
| 2×2×2, main effects, matched A + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 2:B2C1-Row 2:B2C2) |
| 2×2×2, main effects, matched A + fdr_bh (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects, matched A + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects, matched A + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 2×2×2, main effects, matched A + fdr_bky (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C1-Row 2:B2C2) |
| 2×2×2, main effects, matched A + fisher (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×2×2, main effects, matched A + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Row 1:B1C1-Row 1:B2C2) |
| 2×2×2, main effects, matched A + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 1:B2C2) |
| 2×2×2, main effects, matched A + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects, matched A + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects, matched A + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects, matched A + holm_sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B2C1) |
| 2×2×2, main effects, matched A + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, main effects, matched A + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×2, main effects, matched A + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.c) |
| 2×2×2, main effects, matched A + tukey (rows_control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 2×2×2, main effects, matched A, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects, matched B | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.006 (p.a) |
| 2×2×2, main effects, matched B + bonferroni (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.b) |
| 2×2×2, main effects, matched B + bonferroni (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.a) |
| 2×2×2, main effects, matched B + dunnett (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects, matched B + dunnett (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.b) |
| 2×2×2, main effects, matched B + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.a) |
| 2×2×2, main effects, matched B + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×2, main effects, matched B + fdr_bh (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, main effects, matched B + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 2×2×2, main effects, matched B + fdr_bky (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects, matched B + fisher (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (mc_p.Row 1:B1C2-Row 2:B2C1) |
| 2×2×2, main effects, matched B + fisher (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 2×2×2, main effects, matched B + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, main effects, matched B + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects, matched B + hochberg (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×2×2, main effects, matched B + hochberg (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 2×2×2, main effects, matched B + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.c) |
| 2×2×2, main effects, matched B + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×2, main effects, matched B + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, main effects, matched B + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 2×2×2, main effects, matched B + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects, matched B + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 2×2×2, main effects, matched B + tukey (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 2×2×2, main effects, matched B + tukey (control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×2×2, main effects, matched B + tukey (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×2×2, main effects, matched B, consolidate b | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×2, main effects, matched C | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.035 (p.a) |
| 2×2×2, main effects, matched C + bonferroni (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C1-Row 2:B2C2) |
| 2×2×2, main effects, matched C + bonferroni (one_factor), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.005 (p.b) |
| 2×2×2, main effects, matched C + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 2×2×2, main effects, matched C + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×2×2, main effects, matched C + dunnett (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×2, main effects, matched C + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects, matched C + fdr_bh (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.165 (lrt_p) |
| 2×2×2, main effects, matched C + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×2×2, main effects, matched C + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×2, main effects, matched C + fdr_bh (control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects, matched C + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×2, main effects, matched C + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×2, main effects, matched C + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×2, main effects, matched C + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×2×2, main effects, matched C + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 2×2×2, main effects, matched C + fdr_bky (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×2, main effects, matched C + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects, matched C + hochberg (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B2C1) |
| 2×2×2, main effects, matched C + holm_sidak (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 2×2×2, main effects, matched C + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 2×2×2, main effects, matched C + sidak (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 2×2×2, main effects, matched C + sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B2C2-Row 2:B2C2) |
| 2×2×2, main effects, matched C + sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×2, main effects, matched C + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2:B2C1-Row 2:B2C2) |
| 2×2×2, main effects, matched C + tukey (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (p.b) |
| 2×2×2, main effects, matched C + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.c) |
| 2×2×2, main effects, matched C + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 2×2×2, main effects, matched C, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×3, full model + bonferroni (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, full model + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ss.b) |
| 2×2×3, full model + bonferroni (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B2C2-Row 2:B2C2) |
| 2×2×3, full model + bonferroni (control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model + dunnett (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×3, full model + dunnett (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B2C3) |
| 2×2×3, full model + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×3, full model + dunnett (rows_control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 1) |
| 2×2×3, full model + dunnett (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 1) |
| 2×2×3, full model + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 2×2×3, full model + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model + fdr_bh (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C3) |
| 2×2×3, full model + fdr_bh (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×3, full model + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.abc) |
| 2×2×3, full model + fdr_bh (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×3, full model + fdr_bh (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C1-Row 2:B1C3) |
| 2×2×3, full model + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 1:B2C3) |
| 2×2×3, full model + fdr_bky (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ss.abc) |
| 2×2×3, full model + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model + fdr_bky (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×3, full model + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×3, full model + fisher (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B1C1) |
| 2×2×3, full model + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C3-Row 2:B1C3) |
| 2×2×3, full model + fisher (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×2×3, full model + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 1:B2C3) |
| 2×2×3, full model + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2:B2C2-Row 2:B2C3) |
| 2×2×3, full model + fisher (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×3, full model + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×3, full model + hochberg (all), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 2×2×3, full model + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, full model + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.ab) |
| 2×2×3, full model + hochberg (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + hochberg (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×3, full model + holm_sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×3, full model + holm_sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×3, full model + holm_sidak (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×2×3, full model + holm_sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model + sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×3, full model + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C2-Row 1:B2C3) |
| 2×2×3, full model + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×3, full model + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 2:B2C3) |
| 2×2×3, full model + sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B2C1) |
| 2×2×3, full model + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, full model + sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×2×3, full model + sidak (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×3, full model + sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×2×3, full model + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B2C1) |
| 2×2×3, full model + tukey (below) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×2×3, full model + tukey (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×3, full model + tukey (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×2×3, full model + tukey (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×3, full model + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, full model + tukey (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×3, full model + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model, consolidate b | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×3, full model, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×3, full model, matched A | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 2×2×3, full model, matched A + bonferroni (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×2×3, full model, matched A + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model, matched A + bonferroni (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 2×2×3, full model, matched A + bonferroni (rows) | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1-Row 2) |
| 2×2×3, full model, matched A + bonferroni (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×3, full model, matched A + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model, matched A + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 2×2×3, full model, matched A + dunnett (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 2×2×3, full model, matched A + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model, matched A + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 2×2×3, full model, matched A + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.a) |
| 2×2×3, full model, matched A + fdr_bky (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.011 (mc_p.Row 1:B2C3-Row 2:B2C3) |
| 2×2×3, full model, matched A + fdr_bky (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×3, full model, matched A + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 2×2×3, full model, matched A + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×3, full model, matched A + fisher (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.ab) |
| 2×2×3, full model, matched A + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model, matched A + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.a) |
| 2×2×3, full model, matched A + hochberg (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.002 (p.ab) |
| 2×2×3, full model, matched A + hochberg (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model, matched A + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×2×3, full model, matched A + holm_sidak (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.007 (p.abc) |
| 2×2×3, full model, matched A + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 2×2×3, full model, matched A + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×3, full model, matched A + sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model, matched A + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.abc) |
| 2×2×3, full model, matched A + sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B2C1) |
| 2×2×3, full model, matched A + sidak (rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model, matched A + tukey (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.423 (lrt_p) |
| 2×2×3, full model, matched A + tukey (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.005 (p.ac) |
| 2×2×3, full model, matched A + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.ab) |
| 2×2×3, full model, matched A, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model, matched A, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×2×3, full model, matched B | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.006 (p.bc) |
| 2×2×3, full model, matched B + dunnett (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_diff.Row 1:B2C1-Row 2:B2C1) |
| 2×2×3, full model, matched B + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 2×2×3, full model, matched B + fdr_bh (control), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×3, full model, matched B + fdr_bh (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×3, full model, matched B + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (mc_p.Row 1:B1C1-Row 2:B2C2) |
| 2×2×3, full model, matched B + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.Row 2:B2C1-Row 2:B2C3) |
| 2×2×3, full model, matched B + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model, matched B + fisher (below) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.002 (p.bc) |
| 2×2×3, full model, matched B + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C2) |
| 2×2×3, full model, matched B + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (mc_p.Row 1:B1C1-Row 1:B2C1) |
| 2×2×3, full model, matched B + holm_sidak (one_factor), consolidate c | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model, matched B + holm_sidak (rows) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×3, full model, matched B + holm_sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×2×3, full model, matched B + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model, matched B + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×2×3, full model, matched B + sidak (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (p.b) |
| 2×2×3, full model, matched B + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, full model, matched B + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 1:B1C3) |
| 2×2×3, full model, matched B + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×3, full model, matched B + tukey (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 2×2×3, full model, matched B, consolidate b | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.002 (p.abc) |
| 2×2×3, full model, matched B, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model, matched C + bonferroni (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 2×2×3, full model, matched C + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 2×2×3, full model, matched C + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 2×2×3, full model, matched C + fdr_bh (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 2×2×3, full model, matched C + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model, matched C + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 2×2×3, full model, matched C + fdr_bky (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×3, full model, matched C + fdr_bky (below), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×3, full model, matched C + fdr_bky (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, full model, matched C + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×3, full model, matched C + fisher (one_factor), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×3, full model, matched C + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 2×2×3, full model, matched C + fisher (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 2×2×3, full model, matched C + holm_sidak (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.015 (p.a) |
| 2×2×3, full model, matched C + holm_sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×2×3, full model, matched C + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×2×3, full model, matched C + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (p.c) |
| 2×2×3, full model, matched C + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×2×3, full model, matched C + tukey (below), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×2×3, full model, matched C + tukey (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, full model, matched C, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 2×2×3, full model, matched C, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×2×3, main effects | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×3, main effects + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + bonferroni (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×2×3, main effects + bonferroni (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×2×3, main effects + bonferroni (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×2×3, main effects + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects + dunnett (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 1:B2C1) |
| 2×2×3, main effects + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C2-Row 2:B2C3) |
| 2×2×3, main effects + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B2C2) |
| 2×2×3, main effects + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 1:B1C3) |
| 2×2×3, main effects + fdr_bh (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (f.a) |
| 2×2×3, main effects + fdr_bky (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B2C2) |
| 2×2×3, main effects + fdr_bky (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×3, main effects + fdr_bky (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + fisher (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_ci_lo.Row 2:B1C2-Row 2:B2C2) |
| 2×2×3, main effects + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + hochberg (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×2×3, main effects + hochberg (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, main effects + hochberg (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + hochberg (one_factor), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + holm_sidak (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B2C3) |
| 2×2×3, main effects + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B2C1) |
| 2×2×3, main effects + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ss.c) |
| 2×2×3, main effects + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects + sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + sidak (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + sidak (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×2×3, main effects + sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (pct.a) |
| 2×2×3, main effects + tukey (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects, consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects, matched A | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects, matched A + bonferroni (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.Row 1:B1C1-Row 1:B1C2) |
| 2×2×3, main effects, matched A + bonferroni (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, main effects, matched A + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B1C2) |
| 2×2×3, main effects, matched A + fdr_bh (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.233 (lrt_p) |
| 2×2×3, main effects, matched A + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 2×2×3, main effects, matched A + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 2×2×3, main effects, matched A + holm_sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 2:B2C2-Row 2:B1C3) |
| 2×2×3, main effects, matched A + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 2×2×3, main effects, matched A + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 2×2×3, main effects, matched A + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 2×2×3, main effects, matched B | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 2×2×3, main effects, matched B + bonferroni (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects, matched B + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C2-Row 2:B2C3) |
| 2×2×3, main effects, matched B + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×2×3, main effects, matched B + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.b) |
| 2×2×3, main effects, matched B + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects, matched B + sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×2×3, main effects, matched B + sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×2×3, main effects, matched B + tukey (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 2×2×3, main effects, matched B + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.067 (lrt_p) |
| 2×2×3, main effects, matched B, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 2×2×3, main effects, matched C | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×2×3, main effects, matched C + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B1C3) |
| 2×2×3, main effects, matched C + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×2×3, main effects, matched C + dunnett (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 2×2×3, main effects, matched C + fdr_bh (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1:B1C1-Row 1:B1C3) |
| 2×2×3, main effects, matched C + hochberg (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×2×3, main effects, matched C + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×2×3, main effects, matched C + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects, matched C + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B2C3-Row 2:B2C3) |
| 2×2×3, main effects, matched C + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 2×2×3, main effects, matched C + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×2×3, main effects, matched C, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, full model | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B2C1-Row 2:B2C1) |
| 2×3×2, full model + bonferroni (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×3×2, full model + bonferroni (below) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B1C1) |
| 2×3×2, full model + bonferroni (control) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B2C2) |
| 2×3×2, full model + bonferroni (one_factor) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×3×2, full model + bonferroni (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×3×2, full model + bonferroni (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×3×2, full model + bonferroni (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1-Row 2) |
| 2×3×2, full model + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model + bonferroni (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, full model + dunnett (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×3×2, full model + dunnett (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B3C2) |
| 2×3×2, full model + dunnett (control), consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B3C2) |
| 2×3×2, full model + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×3×2, full model + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.031 (mc_p.Row 2-Row 1) |
| 2×3×2, full model + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, full model + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.ac) |
| 2×3×2, full model + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 2×3×2, full model + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×3×2, full model + fdr_bh (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B3C1) |
| 2×3×2, full model + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 1:B3C1) |
| 2×3×2, full model + fdr_bh (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×3×2, full model + fdr_bh (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×3×2, full model + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, full model + fdr_bh (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, full model + fdr_bky (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, full model + fdr_bky (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 2:B3C2) |
| 2×3×2, full model + fdr_bky (below) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 2×3×2, full model + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.340 (mc_p.Row 1:B3C2-Row 2:B3C2) |
| 2×3×2, full model + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model + fdr_bky (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + fdr_bky (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×3×2, full model + fdr_bky (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model + fdr_bky (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model + fdr_bky (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model + fisher (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×3×2, full model + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 2×3×2, full model + fisher (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C2-Row 2:B1C2) |
| 2×3×2, full model + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B2C2) |
| 2×3×2, full model + fisher (control), consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B3C1) |
| 2×3×2, full model + fisher (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×3×2, full model + fisher (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, full model + fisher (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.abc) |
| 2×3×2, full model + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model + hochberg (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B3C2-Row 2:B3C2) |
| 2×3×2, full model + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model + hochberg (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model + hochberg (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (pct.a) |
| 2×3×2, full model + hochberg (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×3×2, full model + hochberg (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×3×2, full model + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model + hochberg (rows_control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model + holm_sidak (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + holm_sidak (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×3×2, full model + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model + holm_sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, full model + holm_sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×3×2, full model + holm_sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model + sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model + sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B2C1-Row 1:B3C1) |
| 2×3×2, full model + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model + sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model + sidak (one_factor), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×3×2, full model + sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B2C1-Row 1:B2C2) |
| 2×3×2, full model + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 2×3×2, full model + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model + sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×3×2, full model + sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2-Row 1) |
| 2×3×2, full model + tukey (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, full model + tukey (all), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.444 (mc_p.Row 1:B3C1-Row 2:B2C1) |
| 2×3×2, full model + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×3×2, full model + tukey (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 2×3×2, full model + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.019 (mc_p.Row 1:B1C1-Row 1:B2C1) |
| 2×3×2, full model + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.019 (mc_p.Row 2:B1C2-Row 2:B3C2) |
| 2×3×2, full model + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B3C2-Row 2:B3C2) |
| 2×3×2, full model + tukey (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.Row 1-Row 2) |
| 2×3×2, full model + tukey (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Row 2-Row 1) |
| 2×3×2, full model + tukey (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model, consolidate b | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model, consolidate c | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model, matched A | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, full model, matched A + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model, matched A + bonferroni (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×3×2, full model, matched A + bonferroni (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model, matched A + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 2×3×2, full model, matched A + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×3×2, full model, matched A + dunnett (control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 2×3×2, full model, matched A + dunnett (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.ab) |
| 2×3×2, full model, matched A + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.ab) |
| 2×3×2, full model, matched A + fdr_bh (rows), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched A + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model, matched A + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.abc) |
| 2×3×2, full model, matched A + fdr_bky (one_factor) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched A + fdr_bky (one_factor), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched A + fdr_bky (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×3×2, full model, matched A + fdr_bky (rows), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched A + fdr_bky (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 2-Row 1) |
| 2×3×2, full model, matched A + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B3C2-Row 2:B2C1) |
| 2×3×2, full model, matched A + fisher (all), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched A + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B3C2-Row 2:B3C2) |
| 2×3×2, full model, matched A + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×3×2, full model, matched A + fisher (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 2×3×2, full model, matched A + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model, matched A + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, full model, matched A + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model, matched A + hochberg (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.190 (lrt_p) |
| 2×3×2, full model, matched A + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model, matched A + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, full model, matched A + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.ac) |
| 2×3×2, full model, matched A + holm_sidak (rows_control), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched A + sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model, matched A + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model, matched A + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.abc) |
| 2×3×2, full model, matched A + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 2×3×2, full model, matched A + tukey (control) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched A + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 2×3×2, full model, matched A + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 2×3×2, full model, matched A, consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.004 (p.bc) |
| 2×3×2, full model, matched B | 5 | 4 | 1 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 2×3×2, full model, matched B + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 2×3×2, full model, matched B + bonferroni (all), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, full model, matched B + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model, matched B + bonferroni (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×3×2, full model, matched B + dunnett (all), consolidate b | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model, matched B + dunnett (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, full model, matched B + dunnett (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×3×2, full model, matched B + dunnett (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, full model, matched B + fdr_bh (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 2×3×2, full model, matched B + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, full model, matched B + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, full model, matched B + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.044 (mc_p.Row 1:B3C1-Row 1:B3C2) |
| 2×3×2, full model, matched B + fdr_bky (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×3×2, full model, matched B + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 2×3×2, full model, matched B + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, full model, matched B + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.bc) |
| 2×3×2, full model, matched B + fisher (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×3×2, full model, matched B + hochberg (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, full model, matched B + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, full model, matched B + hochberg (control), consolidate c | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B2C1) |
| 2×3×2, full model, matched B + hochberg (one_factor), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched B + hochberg (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.ab) |
| 2×3×2, full model, matched B + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, full model, matched B + holm_sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model, matched B + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×3×2, full model, matched B + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, full model, matched B + sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×3×2, full model, matched B + sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.ab) |
| 2×3×2, full model, matched B + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model, matched B + sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×3×2, full model, matched B + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model, matched B + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model, matched B + tukey (one_factor), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched B + tukey (rows) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched B + tukey (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, full model, matched B, consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×3×2, full model, matched B, consolidate c | 3 | 2 | 1 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 2×3×2, full model, matched C | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.007 (p.bc) |
| 2×3×2, full model, matched C + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 2×3×2, full model, matched C + bonferroni (one_factor) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched C + bonferroni (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model, matched C + dunnett (below) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched C + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model, matched C + dunnett (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 2×3×2, full model, matched C + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.018 (p.c) |
| 2×3×2, full model, matched C + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, full model, matched C + fdr_bky (below) | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.004 (p.abc) |
| 2×3×2, full model, matched C + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B2C1) |
| 2×3×2, full model, matched C + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.b) |
| 2×3×2, full model, matched C + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model, matched C + hochberg (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, full model, matched C + hochberg (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×3×2, full model, matched C + hochberg (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, full model, matched C + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 2×3×2, full model, matched C + sidak (below) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 2×3×2, full model, matched C + sidak (control), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 2×3×2, full model, matched C + sidak (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.015 (p.c) |
| 2×3×2, full model, matched C + sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_diff.Row 1:B1C2-Row 2:B1C2) |
| 2×3×2, full model, matched C + sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.c) |
| 2×3×2, full model, matched C + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, full model, matched C + tukey (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.abc) |
| 2×3×2, full model, matched C + tukey (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, full model, matched C + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.252 (lrt_p) |
| 2×3×2, full model, matched C + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 2×3×2, full model, matched C + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.a) |
| 2×3×2, full model, matched C + tukey (one_factor), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, full model, matched C + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×3×2, full model, matched C + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×3×2, full model, matched C, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 2×3×2, main effects | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B3C2) |
| 2×3×2, main effects + bonferroni (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 1:B1C2) |
| 2×3×2, main effects + bonferroni (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B3C1-Row 1:B3C2) |
| 2×3×2, main effects + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects + dunnett (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1:B1C1-Row 2:B1C2) |
| 2×3×2, main effects + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×3×2, main effects + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B3C2-Row 2:B3C2) |
| 2×3×2, main effects + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects + fdr_bh (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B3C2-Row 2:B3C2) |
| 2×3×2, main effects + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, main effects + fdr_bky (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, main effects + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C2-Row 2:B3C2) |
| 2×3×2, main effects + fdr_bky (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.034 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 2×3×2, main effects + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects + fisher (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, main effects + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, main effects + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B2C2) |
| 2×3×2, main effects + hochberg (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects + holm_sidak (all), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 2:B2C1) |
| 2×3×2, main effects + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects + holm_sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, main effects + holm_sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 2×3×2, main effects + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B3C2-Row 2:B3C1) |
| 2×3×2, main effects + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 2×3×2, main effects + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 1:B3C2) |
| 2×3×2, main effects + sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, main effects + tukey (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B1C1) |
| 2×3×2, main effects + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects + tukey (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 2×3×2, main effects + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 2:B1C1-Row 2:B1C2) |
| 2×3×2, main effects + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.086 (mc_p.Row 1:B2C2-Row 1:B3C2) |
| 2×3×2, main effects + tukey (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, main effects + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 2×3×2, main effects + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects, consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects, consolidate c | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects, matched A | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×3×2, main effects, matched A + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, main effects, matched A + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects, matched A + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects, matched A + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects, matched A + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.491 (mc_p.Row 2:B3C1-Row 2:B3C2) |
| 2×3×2, main effects, matched A + fdr_bky (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 2×3×2, main effects, matched A + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 2×3×2, main effects, matched A + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C2-Row 2:B3C2) |
| 2×3×2, main effects, matched A + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, main effects, matched A + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, main effects, matched A + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.c) |
| 2×3×2, main effects, matched A + hochberg (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (mc_p.Row 1:B3C2-Row 2:B3C2) |
| 2×3×2, main effects, matched A + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×3×2, main effects, matched A + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, main effects, matched A + sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, main effects, matched A + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.022 (p.a) |
| 2×3×2, main effects, matched A + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects, matched A + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 2×3×2, main effects, matched A + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×3×2, main effects, matched A + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, main effects, matched A + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 2-Row 1) |
| 2×3×2, main effects, matched B | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.190 (lrt_p) |
| 2×3×2, main effects, matched B + bonferroni (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 2×3×2, main effects, matched B + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, main effects, matched B + dunnett (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, main effects, matched B + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, main effects, matched B + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects, matched B + fdr_bh (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 2×3×2, main effects, matched B + fdr_bh (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects, matched B + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects, matched B + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.b) |
| 2×3×2, main effects, matched B + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×3×2, main effects, matched B + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects, matched B + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 2×3×2, main effects, matched B + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects, matched B + fisher (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, main effects, matched B + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 2×3×2, main effects, matched B + holm_sidak (rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.095 (lrt_p) |
| 2×3×2, main effects, matched B + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, main effects, matched B + sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×3×2, main effects, matched B + sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects, matched B + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, main effects, matched B + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 2×3×2, main effects, matched B, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, main effects, matched B, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects, matched C + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, main effects, matched C + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects, matched C + bonferroni (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 2×3×2, main effects, matched C + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.135 (lrt_p) |
| 2×3×2, main effects, matched C + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 2×3×2, main effects, matched C + dunnett (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, main effects, matched C + fdr_bh (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.095 (lrt_p) |
| 2×3×2, main effects, matched C + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 2×3×2, main effects, matched C + fdr_bh (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects, matched C + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects, matched C + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (mc_p.Row 2:B3C1-Row 2:B3C2) |
| 2×3×2, main effects, matched C + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, main effects, matched C + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 2×3×2, main effects, matched C + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 2×3×2, main effects, matched C + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.012 (mc_p.Row 1:B1C1-Row 1:B2C1) |
| 2×3×2, main effects, matched C + fisher (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 2×3×2, main effects, matched C + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects, matched C + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 2×3×2, main effects, matched C + hochberg (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 2×3×2, main effects, matched C + hochberg (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.b) |
| 2×3×2, main effects, matched C + holm_sidak (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.007 (p.a) |
| 2×3×2, main effects, matched C + holm_sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 2×3×2, main effects, matched C + sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 2×3×2, main effects, matched C + tukey (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.135 (lrt_p) |
| 2×3×2, main effects, matched C, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 2×3×2, main effects, matched C, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 3×2×2, full model | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×2, full model + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B2C2-Row 3:B2C1) |
| 3×2×2, full model + bonferroni (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 2:B1C1) |
| 3×2×2, full model + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 3×2×2, full model + bonferroni (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×2×2, full model + bonferroni (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model + bonferroni (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 3×2×2, full model + bonferroni (rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×2, full model + bonferroni (rows), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1-Row 3) |
| 3×2×2, full model + bonferroni (rows_control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×2, full model + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model + dunnett (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 3×2×2, full model + dunnett (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model + dunnett (control) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Row 1:B1C1-Row 3:B1C2) |
| 3×2×2, full model + dunnett (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×2, full model + dunnett (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, full model + dunnett (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2-Row 1) |
| 3×2×2, full model + fdr_bh (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, full model + fdr_bh (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 3×2×2, full model + fdr_bh (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.bc) |
| 3×2×2, full model + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model + fdr_bh (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 3×2×2, full model + fdr_bh (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model + fdr_bh (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×2, full model + fdr_bh (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model + fdr_bh (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×2, full model + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×2, full model + fdr_bky (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 3:B2C2) |
| 3×2×2, full model + fdr_bky (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 3×2×2, full model + fdr_bky (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.010 (mc_p.Row 1:B1C1-Row 2:B2C2) |
| 3×2×2, full model + fdr_bky (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B2C1) |
| 3×2×2, full model + fdr_bky (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×2, full model + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (mc_p.Row 1:B2C2-Row 3:B2C2) |
| 3×2×2, full model + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model + fdr_bky (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.069 (mc_p.Row 1-Row 3) |
| 3×2×2, full model + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, full model + fdr_bky (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model + fisher (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B2C1-Row 2:B2C2) |
| 3×2×2, full model + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B2C1) |
| 3×2×2, full model + fisher (one_factor) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 1:B2C1) |
| 3×2×2, full model + fisher (one_factor), consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 3×2×2, full model + fisher (rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model + fisher (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, full model + fisher (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×2×2, full model + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model + hochberg (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model + hochberg (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model + hochberg (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, full model + hochberg (one_factor), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, full model + hochberg (rows), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×2, full model + hochberg (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model + holm_sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B2C2) |
| 3×2×2, full model + holm_sidak (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 3×2×2, full model + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.b) |
| 3×2×2, full model + holm_sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model + holm_sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model + holm_sidak (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 3×2×2, full model + holm_sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.abc) |
| 3×2×2, full model + holm_sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×2, full model + holm_sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model + holm_sidak (rows_control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×2, full model + sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model + sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, full model + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 3×2×2, full model + sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×2, full model + sidak (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×2, full model + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B2C1-Row 1:B2C2) |
| 3×2×2, full model + sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, full model + sidak (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 3) |
| 3×2×2, full model + sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×2×2, full model + sidak (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×2×2, full model + tukey (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 3×2×2, full model + tukey (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×2, full model + tukey (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, full model + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.532 (mc_p.Row 2:B2C1-Row 2:B2C2) |
| 3×2×2, full model + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model + tukey (rows_control), consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, full model, consolidate b | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, full model, consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model, matched A | 4 | 3 | 1 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×2×2, full model, matched A + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 3×2×2, full model, matched A + bonferroni (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.bc) |
| 3×2×2, full model, matched A + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model, matched A + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 3×2×2, full model, matched A + dunnett (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model, matched A + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1:B1C1-Row 3:B1C1) |
| 3×2×2, full model, matched A + dunnett (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.002 (p.ac) |
| 3×2×2, full model, matched A + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.bc) |
| 3×2×2, full model, matched A + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model, matched A + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 3×2×2, full model, matched A + fdr_bh (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 3×2×2, full model, matched A + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×2×2, full model, matched A + fdr_bh (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (mc_p.Row 1:B2C2-Row 3:B2C2) |
| 3×2×2, full model, matched A + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.Row 2-Row 1) |
| 3×2×2, full model, matched A + fdr_bky (rows), consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 3×2×2, full model, matched A + fdr_bky (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model, matched A + fisher (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1:B1C2-Row 3:B1C2) |
| 3×2×2, full model, matched A + fisher (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model, matched A + fisher (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 3×2×2, full model, matched A + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model, matched A + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 2:B1C1-Row 2:B2C1) |
| 3×2×2, full model, matched A + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 3×2×2, full model, matched A + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 3×2×2, full model, matched A + hochberg (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model, matched A + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.ab) |
| 3×2×2, full model, matched A + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×2, full model, matched A + hochberg (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.024 (p.a) |
| 3×2×2, full model, matched A + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model, matched A + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 3×2×2, full model, matched A + hochberg (rows_control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 2-Row 1) |
| 3×2×2, full model, matched A + holm_sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model, matched A + holm_sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 3×2×2, full model, matched A + holm_sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.abc) |
| 3×2×2, full model, matched A + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model, matched A + holm_sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.a) |
| 3×2×2, full model, matched A + holm_sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model, matched A + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 3×2×2, full model, matched A + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.a) |
| 3×2×2, full model, matched A + sidak (below), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 3×2×2, full model, matched A + sidak (control) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×2×2, full model, matched A + sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model, matched A + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.a) |
| 3×2×2, full model, matched A + sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×2, full model, matched A + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×2, full model, matched A + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.bc) |
| 3×2×2, full model, matched A + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×2×2, full model, matched A + tukey (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.008 (p.a) |
| 3×2×2, full model, matched A + tukey (below) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×2×2, full model, matched A + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 3×2×2, full model, matched A + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 3×2×2, full model, matched A + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 3) |
| 3×2×2, full model, matched A, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model, matched B | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model, matched B + bonferroni (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×2×2, full model, matched B + bonferroni (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.ab) |
| 3×2×2, full model, matched B + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 3×2×2, full model, matched B + bonferroni (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model, matched B + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 3:B1C2) |
| 3×2×2, full model, matched B + dunnett (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×2×2, full model, matched B + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.abc) |
| 3×2×2, full model, matched B + fdr_bh (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.014 (p.c) |
| 3×2×2, full model, matched B + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×2×2, full model, matched B + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 3×2×2, full model, matched B + fdr_bh (rows), consolidate b | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 3) |
| 3×2×2, full model, matched B + fdr_bh (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 3) |
| 3×2×2, full model, matched B + fdr_bky (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.709 (mc_p.Row 2:B2C2-Row 3:B2C1) |
| 3×2×2, full model, matched B + fdr_bky (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.020 (p.c) |
| 3×2×2, full model, matched B + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.a) |
| 3×2×2, full model, matched B + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model, matched B + fdr_bky (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×2×2, full model, matched B + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B2C1) |
| 3×2×2, full model, matched B + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model, matched B + fisher (rows) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×2×2, full model, matched B + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 3×2×2, full model, matched B + hochberg (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model, matched B + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.ab) |
| 3×2×2, full model, matched B + holm_sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B1C1) |
| 3×2×2, full model, matched B + holm_sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 3×2×2, full model, matched B + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.abc) |
| 3×2×2, full model, matched B + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, full model, matched B + holm_sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.abc) |
| 3×2×2, full model, matched B + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.017 (p.b) |
| 3×2×2, full model, matched B + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 3×2×2, full model, matched B + sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 3) |
| 3×2×2, full model, matched B + tukey (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.ac) |
| 3×2×2, full model, matched B + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model, matched B + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model, matched B, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 3×2×2, full model, matched B, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model, matched C | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.011 (p.ac) |
| 3×2×2, full model, matched C + bonferroni (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model, matched C + bonferroni (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model, matched C + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B2C2) |
| 3×2×2, full model, matched C + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×2×2, full model, matched C + bonferroni (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 3×2×2, full model, matched C + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 3×2×2, full model, matched C + dunnett (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×2×2, full model, matched C + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, full model, matched C + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×2×2, full model, matched C + dunnett (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×2, full model, matched C + fdr_bh (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.015 (p.c) |
| 3×2×2, full model, matched C + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 2:B1C1-Row 2:B1C2) |
| 3×2×2, full model, matched C + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.170 (f.ac) |
| 3×2×2, full model, matched C + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model, matched C + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.abc) |
| 3×2×2, full model, matched C + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×2, full model, matched C + fdr_bky (all) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 3×2×2, full model, matched C + fdr_bky (below) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (p.bc) |
| 3×2×2, full model, matched C + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×2, full model, matched C + fdr_bky (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B1C2) |
| 3×2×2, full model, matched C + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C2-Row 3:B1C2) |
| 3×2×2, full model, matched C + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (sd_subject) |
| 3×2×2, full model, matched C + fisher (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.abc) |
| 3×2×2, full model, matched C + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B1C2-Row 3:B2C2) |
| 3×2×2, full model, matched C + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (p.c) |
| 3×2×2, full model, matched C + hochberg (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 3×2×2, full model, matched C + hochberg (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 3:B1C2) |
| 3×2×2, full model, matched C + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 3) |
| 3×2×2, full model, matched C + hochberg (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.ab) |
| 3×2×2, full model, matched C + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×2, full model, matched C + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.b) |
| 3×2×2, full model, matched C + holm_sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 3×2×2, full model, matched C + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.213 (lrt_p) |
| 3×2×2, full model, matched C + holm_sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×2, full model, matched C + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×2, full model, matched C + sidak (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, full model, matched C + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 3×2×2, full model, matched C + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×2×2, full model, matched C + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.230 (mc_p.Row 1:B2C2-Row 2:B1C1) |
| 3×2×2, full model, matched C + tukey (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 3×2×2, full model, matched C + tukey (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.a) |
| 3×2×2, full model, matched C + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 3×2×2, full model, matched C + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2:B2C1-Row 3:B2C1) |
| 3×2×2, full model, matched C + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.014 (mc_p.Row 2-Row 3) |
| 3×2×2, full model, matched C + tukey (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×2×2, full model, matched C + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.bc) |
| 3×2×2, full model, matched C + tukey (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×2×2, full model, matched C + tukey (rows_control), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×2×2, full model, matched C, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.a) |
| 3×2×2, full model, matched C, consolidate c | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.004 (p.abc) |
| 3×2×2, main effects | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, main effects + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, main effects + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C1-Row 1:B1C2) |
| 3×2×2, main effects + bonferroni (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, main effects + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 3:B1C1-Row 3:B2C1) |
| 3×2×2, main effects + bonferroni (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2:B1C1-Row 2:B1C2) |
| 3×2×2, main effects + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + bonferroni (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects + bonferroni (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.a) |
| 3×2×2, main effects + bonferroni (rows_control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, main effects + bonferroni (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, main effects + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (pct.b) |
| 3×2×2, main effects + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 1) |
| 3×2×2, main effects + dunnett (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 3) |
| 3×2×2, main effects + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 3:B2C2) |
| 3×2×2, main effects + fdr_bh (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (f.b) |
| 3×2×2, main effects + fdr_bh (all), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C1-Row 3:B1C2) |
| 3×2×2, main effects + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B2C2) |
| 3×2×2, main effects + fdr_bh (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B2C1) |
| 3×2×2, main effects + fdr_bh (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects + fdr_bh (rows), consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, main effects + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 3×2×2, main effects + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C1-Row 2:B1C2) |
| 3×2×2, main effects + fdr_bky (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B2C1) |
| 3×2×2, main effects + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 3×2×2, main effects + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B2C1) |
| 3×2×2, main effects + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, main effects + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 3) |
| 3×2×2, main effects + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2:B2C2-Row 3:B1C2) |
| 3×2×2, main effects + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 3:B2C2) |
| 3×2×2, main effects + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2:B1C2-Row 2:B2C2) |
| 3×2×2, main effects + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects + fisher (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, main effects + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 3×2×2, main effects + hochberg (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B1C1) |
| 3×2×2, main effects + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, main effects + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 3×2×2, main effects + holm_sidak (all), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, main effects + holm_sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, main effects + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 3×2×2, main effects + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects + holm_sidak (one_factor), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×2×2, main effects + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects + sidak (one_factor) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, main effects + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.045 (mc_p.Row 2-Row 3) |
| 3×2×2, main effects + sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + tukey (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects + tukey (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.c) |
| 3×2×2, main effects + tukey (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 3:B2C1) |
| 3×2×2, main effects + tukey (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 2-Row 3) |
| 3×2×2, main effects + tukey (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.035 (mc_p.Row 1-Row 2) |
| 3×2×2, main effects + tukey (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 3×2×2, main effects + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 3) |
| 3×2×2, main effects, consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects, consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×2, main effects, matched A | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×2×2, main effects, matched A + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects, matched A + bonferroni (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 3×2×2, main effects, matched A + bonferroni (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects, matched A + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 3×2×2, main effects, matched A + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×2, main effects, matched A + dunnett (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×2, main effects, matched A + dunnett (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects, matched A + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Row 2:B2C2-Row 3:B2C2) |
| 3×2×2, main effects, matched A + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.135 (lrt_p) |
| 3×2×2, main effects, matched A + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 3×2×2, main effects, matched A + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.c) |
| 3×2×2, main effects, matched A + fdr_bky (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 3×2×2, main effects, matched A + fdr_bky (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.026 (mc_p.Row 2-Row 3) |
| 3×2×2, main effects, matched A + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.a) |
| 3×2×2, main effects, matched A + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 3×2×2, main effects, matched A + hochberg (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.b) |
| 3×2×2, main effects, matched A + holm_sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects, matched A + holm_sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects, matched A + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects, matched A + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 3×2×2, main effects, matched A + sidak (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.007 (p.b) |
| 3×2×2, main effects, matched A + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B2C2-Row 2:B2C2) |
| 3×2×2, main effects, matched A, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects, matched A, consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 3×2×2, main effects, matched B | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 3×2×2, main effects, matched B + bonferroni (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects, matched B + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.b) |
| 3×2×2, main effects, matched B + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 3:B2C2) |
| 3×2×2, main effects, matched B + fdr_bh (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×2×2, main effects, matched B + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×2×2, main effects, matched B + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 3×2×2, main effects, matched B + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects, matched B + fdr_bky (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 2-Row 3) |
| 3×2×2, main effects, matched B + fisher (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×2, main effects, matched B + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.c) |
| 3×2×2, main effects, matched B + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Row 2-Row 3) |
| 3×2×2, main effects, matched B + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×2, main effects, matched B + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.b) |
| 3×2×2, main effects, matched B + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects, matched B + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1:B1C1-Row 3:B1C2) |
| 3×2×2, main effects, matched B + sidak (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 3×2×2, main effects, matched B + tukey (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.269 (lrt_p) |
| 3×2×2, main effects, matched B + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 3×2×2, main effects, matched B + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1-Row 3) |
| 3×2×2, main effects, matched C | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×2×2, main effects, matched C + bonferroni (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 3:B2C1-Row 3:B2C2) |
| 3×2×2, main effects, matched C + bonferroni (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×2, main effects, matched C + bonferroni (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1-Row 3) |
| 3×2×2, main effects, matched C + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects, matched C + dunnett (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×2×2, main effects, matched C + fdr_bh (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects, matched C + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 3×2×2, main effects, matched C + fdr_bky (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.009 (mc_p.Row 1:B1C1-Row 1:B1C2) |
| 3×2×2, main effects, matched C + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×2, main effects, matched C + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects, matched C + fisher (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects, matched C + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×2×2, main effects, matched C + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects, matched C + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects, matched C + holm_sidak (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×2×2, main effects, matched C + tukey (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 3×2×2, main effects, matched C + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×2, main effects, matched C + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×2, main effects, matched C + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.190 (lrt_p) |
| 3×2×2, main effects, matched C + tukey (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×2, main effects, matched C, consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×2×3, full model | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×3, full model + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×3, full model + bonferroni (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_ci_hi.Row 1:B2C3-Row 2:B1C2) |
| 3×2×3, full model + bonferroni (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 3×2×3, full model + bonferroni (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 3:B1C1) |
| 3×2×3, full model + bonferroni (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×3, full model + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model + dunnett (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×3, full model + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (mc_p.Row 1:B1C1-Row 3:B2C3) |
| 3×2×3, full model + dunnett (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.065 (mc_p.Row 1:B1C1-Row 3:B2C2) |
| 3×2×3, full model + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×3, full model + dunnett (rows_control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.505 (mc_p.Row 2-Row 1) |
| 3×2×3, full model + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C1-Row 3:B1C2) |
| 3×2×3, full model + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B1C3-Row 3:B2C3) |
| 3×2×3, full model + fdr_bh (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 3×2×3, full model + fdr_bh (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×3, full model + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B1C3) |
| 3×2×3, full model + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×3, full model + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B2C1-Row 3:B2C3) |
| 3×2×3, full model + fdr_bh (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×3, full model + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 3×2×3, full model + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 2:B2C3-Row 3:B2C1) |
| 3×2×3, full model + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model + fdr_bky (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×3, full model + fdr_bky (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×3, full model + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (mc_p.Row 1:B2C3-Row 3:B2C3) |
| 3×2×3, full model + fdr_bky (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C2-Row 3:B2C2) |
| 3×2×3, full model + fdr_bky (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×3, full model + fisher (all) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 3:B1C1-Row 3:B1C3) |
| 3×2×3, full model + fisher (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B2C2-Row 3:B1C3) |
| 3×2×3, full model + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 3×2×3, full model + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C2-Row 1:B1C3) |
| 3×2×3, full model + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model + fisher (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 3×2×3, full model + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×3, full model + fisher (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×3, full model + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×3, full model + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C2-Row 2:B1C2) |
| 3×2×3, full model + hochberg (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×3, full model + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×3, full model + hochberg (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model + holm_sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×3, full model + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model + sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_ci_lo.Row 1:B2C3-Row 3:B1C1) |
| 3×2×3, full model + sidak (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model + sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B2C2-Row 1:B2C3) |
| 3×2×3, full model + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 3:B2C2) |
| 3×2×3, full model + tukey (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×2×3, full model + tukey (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 3×2×3, full model + tukey (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ab) |
| 3×2×3, full model + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B1C1) |
| 3×2×3, full model + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×3, full model + tukey (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (f.b) |
| 3×2×3, full model, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×2×3, full model, matched A | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model, matched A + bonferroni (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 3×2×3, full model, matched A + dunnett (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model, matched A + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×2×3, full model, matched A + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 3×2×3, full model, matched A + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.269 (lrt_p) |
| 3×2×3, full model, matched A + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model, matched A + fdr_bh (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (mc_p.Row 2-Row 3) |
| 3×2×3, full model, matched A + fdr_bky (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model, matched A + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, full model, matched A + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×3, full model, matched A + fdr_bky (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 3) |
| 3×2×3, full model, matched A + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 3×2×3, full model, matched A + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.ac) |
| 3×2×3, full model, matched A + fisher (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1:B1C1-Row 3:B1C1) |
| 3×2×3, full model, matched A + fisher (one_factor), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.135 (lrt_p) |
| 3×2×3, full model, matched A + fisher (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 3×2×3, full model, matched A + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×2×3, full model, matched A + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 3×2×3, full model, matched A + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model, matched A + holm_sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 3×2×3, full model, matched A + sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model, matched A + sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 1:B2C3) |
| 3×2×3, full model, matched A + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.100 (mc_p.Row 1-Row 3) |
| 3×2×3, full model, matched A, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model, matched B | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.005 (p.b) |
| 3×2×3, full model, matched B + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B1C2-Row 3:B1C3) |
| 3×2×3, full model, matched B + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×2×3, full model, matched B + dunnett (one_factor) | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 3:B2C1-Row 3:B2C3) |
| 3×2×3, full model, matched B + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.ac) |
| 3×2×3, full model, matched B + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×2×3, full model, matched B + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.b) |
| 3×2×3, full model, matched B + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model, matched B + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model, matched B + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.b) |
| 3×2×3, full model, matched B + hochberg (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×2×3, full model, matched B + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model, matched B + hochberg (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×3, full model, matched B + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.016 (p.b) |
| 3×2×3, full model, matched B + hochberg (rows) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×2×3, full model, matched B + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model, matched B + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C2-Row 2:B1C2) |
| 3×2×3, full model, matched B + sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×2×3, full model, matched B + sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×3, full model, matched B + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×2×3, full model, matched B + tukey (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.023 (mc_p.Row 1:B1C1-Row 3:B2C3) |
| 3×2×3, full model, matched B + tukey (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 3:B2C1) |
| 3×2×3, full model, matched B + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2:B1C3-Row 2:B2C3) |
| 3×2×3, full model, matched B + tukey (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 3×2×3, full model, matched B, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.014 (p.a) |
| 3×2×3, full model, matched B, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 3×2×3, full model, matched C | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.bc) |
| 3×2×3, full model, matched C + bonferroni (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model, matched C + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model, matched C + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.b) |
| 3×2×3, full model, matched C + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×2×3, full model, matched C + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.135 (lrt_p) |
| 3×2×3, full model, matched C + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.329 (lrt_p) |
| 3×2×3, full model, matched C + fdr_bh (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×2×3, full model, matched C + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model, matched C + fdr_bky (all), consolidate c | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×2×3, full model, matched C + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.c) |
| 3×2×3, full model, matched C + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 3×2×3, full model, matched C + hochberg (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 3×2×3, full model, matched C + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.033 (p.c) |
| 3×2×3, full model, matched C + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1-Row 2) |
| 3×2×3, full model, matched C + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 3×2×3, full model, matched C + holm_sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B2C1-Row 2:B2C2) |
| 3×2×3, full model, matched C + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 3×2×3, full model, matched C + holm_sidak (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×2×3, full model, matched C + sidak (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, full model, matched C + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_diff.Row 1:B2C1-Row 2:B2C1) |
| 3×2×3, full model, matched C + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×3, full model, matched C + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.ab) |
| 3×2×3, full model, matched C + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, full model, matched C + tukey (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×2×3, full model, matched C + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (mc_p.Row 2:B1C1-Row 2:B1C3) |
| 3×2×3, full model, matched C + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 1) |
| 3×2×3, full model, matched C, consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.006 (p.c) |
| 3×2×3, main effects | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, main effects + bonferroni (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B2C2-Row 3:B1C3) |
| 3×2×3, main effects + bonferroni (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, main effects + bonferroni (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2:B1C3-Row 3:B1C3) |
| 3×2×3, main effects + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, main effects + bonferroni (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, main effects + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects + dunnett (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, main effects + dunnett (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, main effects + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B2C1-Row 3:B1C2) |
| 3×2×3, main effects + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects + fdr_bky (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C3-Row 2:B2C3) |
| 3×2×3, main effects + fdr_bky (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects + fdr_bky (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects + fisher (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (mc_ci_lo.Row 1:B1C2-Row 2:B2C3) |
| 3×2×3, main effects + fisher (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C3-Row 2:B1C3) |
| 3×2×3, main effects + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2-Row 3) |
| 3×2×3, main effects + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 2-Row 1) |
| 3×2×3, main effects + hochberg (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects + hochberg (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 3×2×3, main effects + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, main effects + holm_sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, main effects + holm_sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, main effects + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, main effects + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C2-Row 2:B1C2) |
| 3×2×3, main effects + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 1:B1C3-Row 3:B1C3) |
| 3×2×3, main effects + sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, main effects + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1:B2C3-Row 2:B1C3) |
| 3×2×3, main effects + tukey (below), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, main effects + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, main effects + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.242 (mc_p.Row 2-Row 1) |
| 3×2×3, main effects, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, main effects, matched A + bonferroni (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×3, main effects, matched A + bonferroni (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (mc_p.Row 1-Row 3) |
| 3×2×3, main effects, matched A + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.190 (lrt_p) |
| 3×2×3, main effects, matched A + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects, matched A + dunnett (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.b) |
| 3×2×3, main effects, matched A + fdr_bh (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×2×3, main effects, matched A + fdr_bky (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1:B2C3-Row 3:B2C1) |
| 3×2×3, main effects, matched A + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1:B1C1-Row 2:B2C1) |
| 3×2×3, main effects, matched A + fdr_bky (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B1C1) |
| 3×2×3, main effects, matched A + hochberg (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.190 (lrt_p) |
| 3×2×3, main effects, matched A + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 3×2×3, main effects, matched A + sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects, matched A + tukey (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (sd_subject) |
| 3×2×3, main effects, matched A, consolidate c | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.015 (p.c) |
| 3×2×3, main effects, matched B | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, main effects, matched B + bonferroni (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 2:B1C1) |
| 3×2×3, main effects, matched B + bonferroni (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×3, main effects, matched B + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.b) |
| 3×2×3, main effects, matched B + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.329 (lrt_p) |
| 3×2×3, main effects, matched B + fisher (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 3:B2C2-Row 3:B2C3) |
| 3×2×3, main effects, matched B + fisher (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1-Row 3) |
| 3×2×3, main effects, matched B + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 3) |
| 3×2×3, main effects, matched B + sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects, matched B + sidak (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, main effects, matched B + tukey (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 3×2×3, main effects, matched C + bonferroni (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, main effects, matched C + bonferroni (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 3×2×3, main effects, matched C + bonferroni (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1-Row 2) |
| 3×2×3, main effects, matched C + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.b) |
| 3×2×3, main effects, matched C + fdr_bh (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×2×3, main effects, matched C + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×2×3, main effects, matched C + fdr_bky (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.033 (p.c) |
| 3×2×3, main effects, matched C + fisher (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (mc_p.Row 1:B2C3-Row 2:B2C3) |
| 3×2×3, main effects, matched C + fisher (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×2×3, main effects, matched C + hochberg (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.b) |
| 3×2×3, main effects, matched C + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 3×2×3, main effects, matched C + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×3, main effects, matched C + sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.b) |
| 3×2×3, main effects, matched C + sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×2×3, main effects, matched C + tukey (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 3:B2C1-Row 3:B2C2) |
| 3×2×3, main effects, matched C + tukey (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×2×3, main effects, matched C + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.016 (p.a) |
| 3×3×2, full model | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 3×3×2, full model + bonferroni (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model + bonferroni (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (f.bc) |
| 3×3×2, full model + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.a) |
| 3×3×2, full model + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + bonferroni (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×3×2, full model + bonferroni (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 2) |
| 3×3×2, full model + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model + bonferroni (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×3×2, full model + bonferroni (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, full model + dunnett (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×3×2, full model + dunnett (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.449 (mc_p.Row 1:B1C1-Row 3:B3C2) |
| 3×3×2, full model + dunnett (control), consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 3:B2C1) |
| 3×3×2, full model + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×3×2, full model + dunnett (rows), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + dunnett (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 3) |
| 3×3×2, full model + dunnett (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.018 (mc_p.Row 2-Row 1) |
| 3×3×2, full model + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B3C1-Row 3:B3C2) |
| 3×3×2, full model + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 1:B2C2) |
| 3×3×2, full model + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B2C2) |
| 3×3×2, full model + fdr_bh (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + fdr_bh (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, full model + fdr_bh (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, full model + fdr_bky (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B3C1-Row 2:B3C1) |
| 3×3×2, full model + fdr_bky (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + fdr_bky (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + fdr_bky (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1-Row 3) |
| 3×3×2, full model + fdr_bky (rows_control), consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.833 (mc_p.Row 2-Row 1) |
| 3×3×2, full model + fisher (below) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 3×3×2, full model + fisher (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B1C1-Row 3:B3C2) |
| 3×3×2, full model + fisher (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 3) |
| 3×3×2, full model + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×3×2, full model + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 3×3×2, full model + hochberg (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B3C1-Row 2:B3C1) |
| 3×3×2, full model + hochberg (control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + hochberg (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×3×2, full model + hochberg (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, full model + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.ac) |
| 3×3×2, full model + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, full model + holm_sidak (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B3C1-Row 3:B3C2) |
| 3×3×2, full model + holm_sidak (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model + holm_sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B2C1) |
| 3×3×2, full model + holm_sidak (control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×3×2, full model + holm_sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, full model + holm_sidak (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + holm_sidak (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 2-Row 3) |
| 3×3×2, full model + holm_sidak (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_ci_hi.Row 1:B1C1-Row 3:B3C1) |
| 3×3×2, full model + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×3×2, full model + sidak (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model + sidak (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (mc_ci_hi.Row 1:B2C1-Row 2:B2C1) |
| 3×3×2, full model + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×3×2, full model + sidak (rows_control) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model + tukey (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B3C2) |
| 3×3×2, full model + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, full model + tukey (control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 1:B1C1-Row 3:B3C2) |
| 3×3×2, full model + tukey (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×3×2, full model + tukey (rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.238 (mc_p.Row 1-Row 3) |
| 3×3×2, full model + tukey (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.bc) |
| 3×3×2, full model, consolidate b | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, full model, consolidate c | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model, matched A | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.150 (lrt_p) |
| 3×3×2, full model, matched A + bonferroni (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×3×2, full model, matched A + bonferroni (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.ab) |
| 3×3×2, full model, matched A + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×3×2, full model, matched A + dunnett (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.bc) |
| 3×3×2, full model, matched A + fdr_bh (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×3×2, full model, matched A + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.014 (p.c) |
| 3×3×2, full model, matched A + fdr_bh (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model, matched A + fdr_bh (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 3×3×2, full model, matched A + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×3×2, full model, matched A + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model, matched A + fdr_bky (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×3×2, full model, matched A + fdr_bky (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 3×3×2, full model, matched A + fdr_bky (rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.007 (p.a) |
| 3×3×2, full model, matched A + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×3×2, full model, matched A + fisher (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×3×2, full model, matched A + fisher (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model, matched A + fisher (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 3×3×2, full model, matched A + hochberg (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 3×3×2, full model, matched A + hochberg (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.abc) |
| 3×3×2, full model, matched A + hochberg (control), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (p.b) |
| 3×3×2, full model, matched A + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.bc) |
| 3×3×2, full model, matched A + sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×3×2, full model, matched A + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.b) |
| 3×3×2, full model, matched A + tukey (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 2-Row 3) |
| 3×3×2, full model, matched A + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 2-Row 3) |
| 3×3×2, full model, matched A + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.011 (p.a) |
| 3×3×2, full model, matched A, consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.004 (p.c) |
| 3×3×2, full model, matched A, consolidate c | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.190 (lrt_p) |
| 3×3×2, full model, matched B | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.a) |
| 3×3×2, full model, matched B + bonferroni (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, full model, matched B + bonferroni (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (mc_p.Row 3:B1C2-Row 3:B3C2) |
| 3×3×2, full model, matched B + dunnett (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.a) |
| 3×3×2, full model, matched B + dunnett (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ac) |
| 3×3×2, full model, matched B + fdr_bh (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model, matched B + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 3×3×2, full model, matched B + fdr_bh (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 3×3×2, full model, matched B + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1:B1C1-Row 3:B3C2) |
| 3×3×2, full model, matched B + fdr_bh (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.ab) |
| 3×3×2, full model, matched B + fdr_bh (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 3×3×2, full model, matched B + fdr_bky (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.025 (p.a) |
| 3×3×2, full model, matched B + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model, matched B + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (p.abc) |
| 3×3×2, full model, matched B + fisher (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.b) |
| 3×3×2, full model, matched B + hochberg (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×3×2, full model, matched B + hochberg (one_factor) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model, matched B + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model, matched B + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.b) |
| 3×3×2, full model, matched B + holm_sidak (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 3×3×2, full model, matched B + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model, matched B + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model, matched B + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 3×3×2, full model, matched B + sidak (all), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.006 (p.b) |
| 3×3×2, full model, matched B + sidak (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×3×2, full model, matched B + sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.095 (lrt_p) |
| 3×3×2, full model, matched B + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.ac) |
| 3×3×2, full model, matched B + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.ac) |
| 3×3×2, full model, matched B + tukey (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×3×2, full model, matched B + tukey (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.285 (lrt_p) |
| 3×3×2, full model, matched B, consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×3×2, full model, matched B, consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.006 (p.b) |
| 3×3×2, full model, matched C | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.009 (p.abc) |
| 3×3×2, full model, matched C + bonferroni (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 1:B2C2) |
| 3×3×2, full model, matched C + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, full model, matched C + bonferroni (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model, matched C + bonferroni (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 3×3×2, full model, matched C + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×3×2, full model, matched C + dunnett (control) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×3×2, full model, matched C + dunnett (rows_control) | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×3×2, full model, matched C + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.b) |
| 3×3×2, full model, matched C + fdr_bh (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.006 (p.a) |
| 3×3×2, full model, matched C + fdr_bh (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.a) |
| 3×3×2, full model, matched C + fdr_bky (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.abc) |
| 3×3×2, full model, matched C + fdr_bky (below), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 3×3×2, full model, matched C + fdr_bky (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model, matched C + fdr_bky (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 3×3×2, full model, matched C + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model, matched C + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×3×2, full model, matched C + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.abc) |
| 3×3×2, full model, matched C + hochberg (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.ab) |
| 3×3×2, full model, matched C + hochberg (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, full model, matched C + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×3×2, full model, matched C + hochberg (rows_control), consolidate b | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| 3×3×2, full model, matched C + holm_sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.009 (p.c) |
| 3×3×2, full model, matched C + sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.abc) |
| 3×3×2, full model, matched C + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.008 (p.c) |
| 3×3×2, full model, matched C + sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.c) |
| 3×3×2, full model, matched C + sidak (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.ac) |
| 3×3×2, full model, matched C + sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, full model, matched C + tukey (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (p.c) |
| 3×3×2, full model, matched C + tukey (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, full model, matched C, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×3×2, full model, matched C, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (p.a) |
| 3×3×2, main effects | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + bonferroni (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + bonferroni (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + bonferroni (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + dunnett (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + dunnett (one_factor), consolidate b | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + dunnett (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.017 (mc_p.Row 2-Row 1) |
| 3×3×2, main effects + fdr_bh (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×3×2, main effects + fdr_bh (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B3C1) |
| 3×3×2, main effects + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C2-Row 2:B2C2) |
| 3×3×2, main effects + fdr_bh (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + fdr_bh (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B3C2) |
| 3×3×2, main effects + fdr_bh (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects + fdr_bky (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B1C2-Row 3:B2C1) |
| 3×3×2, main effects + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 2:B3C2) |
| 3×3×2, main effects + fdr_bky (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + fdr_bky (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + fisher (all) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_lo.Row 3:B1C1-Row 3:B1C2) |
| 3×3×2, main effects + fisher (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2:B3C1-Row 3:B3C1) |
| 3×3×2, main effects + fisher (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + fisher (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, main effects + fisher (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, main effects + hochberg (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B2C1-Row 2:B2C1) |
| 3×3×2, main effects + hochberg (control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B1C1-Row 3:B2C2) |
| 3×3×2, main effects + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (pct.b) |
| 3×3×2, main effects + hochberg (one_factor) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + hochberg (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + hochberg (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + hochberg (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (f.c) |
| 3×3×2, main effects + hochberg (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 2-Row 3) |
| 3×3×2, main effects + holm_sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B1C1-Row 3:B1C2) |
| 3×3×2, main effects + holm_sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects + holm_sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B3C1-Row 2:B3C1) |
| 3×3×2, main effects + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + holm_sidak (rows_control) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pct.c) |
| 3×3×2, main effects + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects + sidak (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_ci_lo.Row 1:B1C1-Row 3:B2C2) |
| 3×3×2, main effects + sidak (below) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_ci_hi.Row 1:B2C1-Row 2:B2C1) |
| 3×3×2, main effects + sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects + tukey (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + tukey (rows), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects + tukey (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects, matched A | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 3×3×2, main effects, matched A + bonferroni (rows_control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects, matched A + dunnett (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.013 (mc_p.Row 3:B3C1-Row 3:B2C2) |
| 3×3×2, main effects, matched A + dunnett (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×3×2, main effects, matched A + dunnett (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects, matched A + dunnett (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (mc_p.Row 3:B2C2-Row 3:B3C2) |
| 3×3×2, main effects, matched A + fdr_bky (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.060 (mc_p.Row 1:B3C2-Row 3:B3C2) |
| 3×3×2, main effects, matched A + fdr_bky (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.135 (lrt_p) |
| 3×3×2, main effects, matched A + fdr_bky (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B3C1-Row 3:B3C2) |
| 3×3×2, main effects, matched A + fdr_bky (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B1C2-Row 3:B3C2) |
| 3×3×2, main effects, matched A + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.b) |
| 3×3×2, main effects, matched A + fisher (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.005 (p.c) |
| 3×3×2, main effects, matched A + fisher (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects, matched A + fisher (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 3×3×2, main effects, matched A + fisher (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects, matched A + fisher (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects, matched A + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 3×3×2, main effects, matched A + hochberg (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects, matched A + hochberg (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects, matched A + holm_sidak (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects, matched A + holm_sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (p.a) |
| 3×3×2, main effects, matched A + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects, matched A + holm_sidak (rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |
| 3×3×2, main effects, matched A + sidak (below), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.c) |
| 3×3×2, main effects, matched A + sidak (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (mc_p.Row 1:B1C1-Row 1:B2C2) |
| 3×3×2, main effects, matched A + tukey (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (mc_p.Row 1:B3C2-Row 2:B3C2) |
| 3×3×2, main effects, matched A + tukey (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.006 (mc_p.Row 1-Row 3) |
| 3×3×2, main effects, matched A, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects, matched A, consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 3×3×2, main effects, matched B | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects, matched B + dunnett (control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects, matched B + dunnett (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×3×2, main effects, matched B + fdr_bh (below) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects, matched B + fdr_bh (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 3×3×2, main effects, matched B + fdr_bh (rows), consolidate b | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×3×2, main effects, matched B + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 1:B3C2-Row 3:B3C1) |
| 3×3×2, main effects, matched B + hochberg (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects, matched B + holm_sidak (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.003 (p.a) |
| 3×3×2, main effects, matched B + holm_sidak (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects, matched B + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.c) |
| 3×3×2, main effects, matched B + sidak (rows_control), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.b) |
| 3×3×2, main effects, matched B + tukey (all), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.460 (mc_p.Row 1:B3C2-Row 2:B2C2) |
| 3×3×2, main effects, matched B + tukey (control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.b) |
| 3×3×2, main effects, matched B + tukey (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×3×2, main effects, matched B + tukey (one_factor), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (p.a) |
| 3×3×2, main effects, matched B, consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects, matched B, consolidate c | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×3×2, main effects, matched C | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (sd_subject) |
| 3×3×2, main effects, matched C + bonferroni (control), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.010 (p.c) |
| 3×3×2, main effects, matched C + dunnett (one_factor) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (mc_p.Row 3:B3C1-Row 3:B3C2) |
| 3×3×2, main effects, matched C + fdr_bh (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (mc_p.Row 1:B3C2-Row 2:B3C2) |
| 3×3×2, main effects, matched C + fdr_bky (rows), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×3×2, main effects, matched C + fisher (all) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×3×2, main effects, matched C + fisher (all), consolidate c | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (sd_subject) |
| 3×3×2, main effects, matched C + fisher (rows_control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.c) |
| 3×3×2, main effects, matched C + hochberg (control), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects, matched C + hochberg (rows_control) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×3×2, main effects, matched C + holm_sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (mc_p.Row 3:B3C1-Row 3:B3C2) |
| 3×3×2, main effects, matched C + sidak (below), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.a) |
| 3×3×2, main effects, matched C + sidak (one_factor), consolidate b | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.002 (p.a) |
| 3×3×2, main effects, matched C + tukey (all), consolidate c | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.007 (p.c) |
| 3×3×2, main effects, matched C, consolidate c | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.002 (sd_subject) |

By data shape: constant 260 (100.000%); extreme 236 (100.000%); heavy 259 (100.000%); missing 258 (100.000%); normal 288 (100.000%); signs 269 (100.000%); ties 257 (100.000%); tiny 254 (100.000%); unbalanced 275 (100.000%)

### auc (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| baseline first | 401 | 401 | 0 | 0 | 0 | 100.000% | 0.000 (peak_area.0) |
| baseline last | 397 | 397 | 0 | 0 | 0 | 100.000% | 0.000 (peak_area.0) |
| baseline value | 380 | 380 | 0 | 0 | 0 | 100.000% | 0.000 (peak_area.1) |

By data shape: flat 197 (100.000%); missing 203 (100.000%); normal 195 (100.000%); replicates 196 (100.000%); tiny 183 (100.000%); unsorted 204 (100.000%)

### baseline (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| column, difference (column) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| column, difference (first_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, difference (first_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| column, difference (last_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, difference (last_rows) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, mean_cv, difference (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| column, mean_cv, percent (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| column, mean_cv, percent_diff (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| column, mean_cv_n, ratio (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| column, mean_cv_n, sum (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| column, mean_pm, difference (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.3) |
| column, mean_pm, percent_diff (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.4) |
| column, mean_sd, sum (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| column, mean_sd, sum (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.5) |
| column, mean_sd_n, percent (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| column, mean_sd_n, percent_diff (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| column, mean_sd_n, percent_diff (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.4) |
| column, mean_sd_n, ratio (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| column, mean_sd_n, sum (last_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| column, mean_sem, product (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| column, mean_sem, product (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| column, mean_sem, ratio (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| column, mean_sem, sum (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| column, mean_sem_n, difference (column) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| column, mean_sem_n, difference (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.4) |
| column, mean_sem_n, percent_diff (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| column, mean_sem_n, product (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| column, mean_ul, percent (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| column, mean_ul, percent_diff (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| column, mean_ul, ratio (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| column, percent (column) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, percent (first_row) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, percent (first_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| column, percent (last_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, percent (last_rows) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, percent_diff (column) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| column, percent_diff (first_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, percent_diff (first_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| column, percent_diff (last_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| column, percent_diff (last_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| column, product (column) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| column, product (first_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| column, product (first_rows) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, product (last_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| column, product (last_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| column, ratio (column) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| column, ratio (first_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| column, ratio (first_rows) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| column, ratio (last_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| column, ratio (last_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, sum (column) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| column, sum (first_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, sum (first_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, sum (last_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, sum (last_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| grouped, difference (column) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| grouped, difference (first_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| grouped, difference (first_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| grouped, difference (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, mean_cv, sum (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| grouped, mean_cv_n, difference (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.7) |
| grouped, mean_cv_n, percent_diff (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| grouped, mean_cv_n, ratio (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| grouped, mean_pm, difference (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| grouped, mean_pm, percent (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| grouped, mean_pm, percent (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| grouped, mean_pm, product (first_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.6) |
| grouped, mean_pm, ratio (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| grouped, mean_sd, percent_diff (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| grouped, mean_sd, sum (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, mean_sd_n, difference (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| grouped, mean_sd_n, product (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| grouped, mean_sd_n, sum (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| grouped, mean_sd_n, sum (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| grouped, mean_sem, ratio (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| grouped, mean_sem, ratio (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| grouped, mean_sem, sum (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, mean_sem_n, ratio (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.3) |
| grouped, mean_ul, difference (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| grouped, mean_ul, percent_diff (column) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| grouped, mean_ul, product (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.7) |
| grouped, percent (column) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| grouped, percent (first_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| grouped, percent (last_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, percent_diff (column) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| grouped, percent_diff (first_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| grouped, percent_diff (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| grouped, percent_diff (last_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| grouped, percent_diff (last_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, product (column) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| grouped, product (first_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| grouped, product (first_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| grouped, product (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| grouped, ratio (column) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| grouped, ratio (first_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, ratio (first_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, ratio (last_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| grouped, ratio (last_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| grouped, replicates, difference (column) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (nsub) |
| grouped, replicates, difference (first_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.7) |
| grouped, replicates, difference (first_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, replicates, difference (last_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.7) |
| grouped, replicates, difference (last_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.3) |
| grouped, replicates, percent (column) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| grouped, replicates, percent (first_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.1) |
| grouped, replicates, percent (last_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, replicates, percent (last_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| grouped, replicates, percent_diff (column) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.8) |
| grouped, replicates, percent_diff (first_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, percent_diff (first_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| grouped, replicates, percent_diff (last_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.5) |
| grouped, replicates, percent_diff (last_rows) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| grouped, replicates, product (column) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.3) |
| grouped, replicates, product (first_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.1) |
| grouped, replicates, product (first_rows) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| grouped, replicates, product (last_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.3) |
| grouped, replicates, product (last_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.2) |
| grouped, replicates, ratio (column) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| grouped, replicates, ratio (first_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.8) |
| grouped, replicates, ratio (first_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| grouped, replicates, ratio (last_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| grouped, replicates, sum (column) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| grouped, replicates, sum (first_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| grouped, replicates, sum (first_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.1) |
| grouped, replicates, sum (last_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.4) |
| grouped, replicates, sum (last_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.8) |
| grouped, sum (column) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| grouped, sum (first_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, sum (first_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, sum (last_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, sum (last_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, difference (column) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (x.3) |
| xy, difference (first_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, difference (first_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, difference (last_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| xy, difference (last_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| xy, mean_cv, product (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| xy, mean_cv, ratio (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (x.5) |
| xy, mean_cv, ratio (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| xy, mean_cv, ratio (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, mean_cv, sum (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| xy, mean_cv_n, difference (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_cv_n, difference (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.7) |
| xy, mean_cv_n, product (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, mean_cv_n, product (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_pm, percent (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| xy, mean_pm, percent_diff (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.8) |
| xy, mean_pm, percent_diff (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.7) |
| xy, mean_pm, product (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.5) |
| xy, mean_pm, product (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_pm, product (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.8) |
| xy, mean_pm, sum (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| xy, mean_sd, difference (column) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (x.4) |
| xy, mean_sd, difference (last_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| xy, mean_sd, percent (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.7) |
| xy, mean_sd, product (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, mean_sd, ratio (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| xy, mean_sd, sum (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, mean_sd, sum (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| xy, mean_sd_n, percent (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (x.9) |
| xy, mean_sd_n, product (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| xy, mean_sd_n, ratio (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (x.9) |
| xy, mean_sd_n, ratio (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.8) |
| xy, mean_sem, percent (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (x.6) |
| xy, mean_sem, percent (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, mean_sem, percent_diff (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.3) |
| xy, mean_sem, percent_diff (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, mean_sem, product (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, mean_sem_n, percent (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.5) |
| xy, mean_sem_n, percent_diff (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| xy, mean_sem_n, percent_diff (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.3) |
| xy, mean_sem_n, ratio (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.5) |
| xy, mean_sem_n, sum (last_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.4) |
| xy, mean_ul, percent (column) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.4) |
| xy, mean_ul, percent (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.3) |
| xy, mean_ul, percent_diff (first_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.8) |
| xy, mean_ul, percent_diff (last_rows) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.4) |
| xy, mean_ul, product (column) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (x.9) |
| xy, mean_ul, ratio (first_row) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| xy, mean_ul, sum (last_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| xy, percent (column) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (x.9) |
| xy, percent (first_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, percent (first_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| xy, percent (last_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| xy, percent (last_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| xy, percent_diff (column) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, percent_diff (first_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, percent_diff (first_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, percent_diff (last_row) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, percent_diff (last_rows) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| xy, product (column) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (x.4) |
| xy, product (first_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| xy, product (first_rows) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| xy, product (last_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| xy, product (last_rows) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| xy, ratio (column) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (x.9) |
| xy, ratio (first_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| xy, ratio (first_rows) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| xy, ratio (last_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, ratio (last_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, replicates, difference (column) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| xy, replicates, difference (first_row) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, difference (first_rows) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| xy, replicates, difference (last_row) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| xy, replicates, difference (last_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.8) |
| xy, replicates, percent (column) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, percent (first_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, percent (first_rows) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.6) |
| xy, replicates, percent (last_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.8) |
| xy, replicates, percent (last_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| xy, replicates, percent_diff (column) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| xy, replicates, percent_diff (first_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, percent_diff (first_rows) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.4) |
| xy, replicates, percent_diff (last_row) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, percent_diff (last_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| xy, replicates, product (column) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, product (first_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, product (first_rows) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (base.0) |
| xy, replicates, product (last_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.6) |
| xy, replicates, product (last_rows) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, replicates, ratio (column) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| xy, replicates, ratio (first_row) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| xy, replicates, ratio (first_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| xy, replicates, ratio (last_row) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, ratio (last_rows) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| xy, replicates, sum (column) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (x.8) |
| xy, replicates, sum (first_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.7) |
| xy, replicates, sum (first_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| xy, replicates, sum (last_row) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.3) |
| xy, replicates, sum (last_rows) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.8) |
| xy, sum (column) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, sum (first_row) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| xy, sum (first_rows) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| xy, sum (last_row) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| xy, sum (last_rows) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |

By data shape: extreme 105 (100.000%); missing 80 (100.000%); normal 103 (100.000%); replicates 106 (100.000%); signs 107 (100.000%); summary 99 (100.000%); ties 97 (100.000%); tiny 102 (100.000%); unit 85 (100.000%)

### bland_altman (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| diff | 423 | 423 | 0 | 0 | 0 | 100.000% | 0.000 (loa_lo) |
| diff_ba | 418 | 418 | 0 | 0 | 0 | 100.000% | 0.000 (loa_lo) |
| percent | 463 | 463 | 0 | 0 | 0 | 100.000% | 0.001 (loa_hi_ci_lo) |
| ratio | 463 | 461 | 2 | 0 | 0 | 100.000% | 0.000 (loa_hi_ci_hi) |

By data shape: constant 170 (100.000%); extreme 188 (100.000%); heavy 177 (100.000%); missing 168 (100.000%); normal 150 (100.000%); signs 179 (100.000%); skewed 183 (100.000%); ties 172 (100.000%); tiny 192 (100.000%); unbalanced 188 (100.000%)

### ccc (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 90% CI | 497 | 460 | 37 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| 95% CI | 475 | 433 | 42 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| 99% CI | 501 | 453 | 48 | 0 | 0 | 100.000% | 0.003 (ci_lo) |

By data shape: bias 132 (100.000%); close 122 (100.000%); constant 127 (100.000%); identical 138 (100.000%); large 135 (100.000%); missing 140 (100.000%); negative 125 (100.000%); offset 143 (100.000%); scale 131 (100.000%); small 140 (100.000%); weak 140 (100.000%)

### cmh (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| all_zero_var (counts, cc, bd) | 27 | 0 | 27 | 0 | 0 | 100.000% | - |
| all_zero_var (counts, cc, tarone) | 17 | 0 | 17 | 0 | 0 | 100.000% | - |
| all_zero_var (counts, nocc, bd) | 33 | 0 | 33 | 0 | 0 | 100.000% | - |
| all_zero_var (counts, nocc, tarone) | 24 | 0 | 24 | 0 | 0 | 100.000% | - |
| all_zero_var (raw, cc, bd) | 20 | 0 | 20 | 0 | 0 | 100.000% | - |
| all_zero_var (raw, cc, tarone) | 29 | 0 | 29 | 0 | 0 | 100.000% | - |
| all_zero_var (raw, nocc, bd) | 24 | 0 | 24 | 0 | 0 | 100.000% | - |
| all_zero_var (raw, nocc, tarone) | 20 | 0 | 20 | 0 | 0 | 100.000% | - |
| heterogeneous (counts, cc, bd) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.001 (bd_p) |
| heterogeneous (counts, cc, tarone) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (bd_p) |
| heterogeneous (counts, nocc, bd) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.040 (bd_p) |
| heterogeneous (counts, nocc, tarone) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.008 (bd_p) |
| heterogeneous (raw, cc, bd) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (bd_p) |
| heterogeneous (raw, cc, tarone) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.005 (bd_p) |
| heterogeneous (raw, nocc, bd) | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.032 (bd_p) |
| heterogeneous (raw, nocc, tarone) | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.070 (bd_p) |
| homogeneous (counts, cc, bd) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (bd_p) |
| homogeneous (counts, cc, tarone) | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (bd_p) |
| homogeneous (counts, nocc, bd) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (bd_p) |
| homogeneous (counts, nocc, tarone) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (bd_p) |
| homogeneous (raw, cc, bd) | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (bd_p) |
| homogeneous (raw, cc, tarone) | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| homogeneous (raw, nocc, bd) | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| homogeneous (raw, nocc, tarone) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| missing (counts, cc, bd) | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| missing (counts, cc, tarone) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| missing (counts, nocc, bd) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| missing (counts, nocc, tarone) | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.001 (bd_chi2) |
| missing (raw, cc, bd) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (bd_p) |
| missing (raw, cc, tarone) | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| missing (raw, nocc, bd) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| missing (raw, nocc, tarone) | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.002 (bd_chi2) |
| null (counts, cc, bd) | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| null (counts, cc, tarone) | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| null (counts, nocc, bd) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (cmh_chi2) |
| null (counts, nocc, tarone) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| null (raw, cc, bd) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| null (raw, cc, tarone) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (bd_p) |
| null (raw, nocc, bd) | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.001 (bd_chi2) |
| null (raw, nocc, tarone) | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| one_stratum (counts, cc, bd) | 18 | 0 | 18 | 0 | 0 | 100.000% | - |
| one_stratum (counts, cc, tarone) | 25 | 0 | 25 | 0 | 0 | 100.000% | - |
| one_stratum (counts, nocc, bd) | 27 | 0 | 27 | 0 | 0 | 100.000% | - |
| one_stratum (counts, nocc, tarone) | 17 | 0 | 17 | 0 | 0 | 100.000% | - |
| one_stratum (raw, cc, bd) | 18 | 0 | 18 | 0 | 0 | 100.000% | - |
| one_stratum (raw, cc, tarone) | 18 | 0 | 18 | 0 | 0 | 100.000% | - |
| one_stratum (raw, nocc, bd) | 40 | 0 | 40 | 0 | 0 | 100.000% | - |
| one_stratum (raw, nocc, tarone) | 20 | 0 | 20 | 0 | 0 | 100.000% | - |
| simpson (counts, cc, bd) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| simpson (counts, cc, tarone) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.001 (bd_chi2) |
| simpson (counts, nocc, bd) | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| simpson (counts, nocc, tarone) | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| simpson (raw, cc, bd) | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| simpson (raw, cc, tarone) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| simpson (raw, nocc, bd) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| simpson (raw, nocc, tarone) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| small (counts, cc, bd) | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| small (counts, cc, tarone) | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| small (counts, nocc, bd) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (or_hi. 01) |
| small (counts, nocc, tarone) | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| small (raw, cc, bd) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| small (raw, cc, tarone) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| small (raw, nocc, bd) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| small (raw, nocc, tarone) | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| sparse (counts, cc, bd) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (or_hi.S1) |
| sparse (counts, cc, tarone) | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| sparse (counts, nocc, bd) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (or_hi.S4) |
| sparse (counts, nocc, tarone) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (or_hi.S2) |
| sparse (raw, cc, bd) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (or_hi.S3) |
| sparse (raw, cc, tarone) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (or_lo.S5) |
| sparse (raw, nocc, bd) | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (bd_p) |
| sparse (raw, nocc, tarone) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (or_lo.S2) |
| zero_margin (counts, cc, bd) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| zero_margin (counts, cc, tarone) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| zero_margin (counts, nocc, bd) | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| zero_margin (counts, nocc, tarone) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.001 (bd_chi2) |
| zero_margin (raw, cc, bd) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| zero_margin (raw, cc, tarone) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |
| zero_margin (raw, nocc, bd) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (bd_p) |
| zero_margin (raw, nocc, tarone) | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (bd_chi2) |

By data shape: all_zero_var 194 (100.000%); heterogeneous 180 (100.000%); homogeneous 170 (100.000%); missing 185 (100.000%); null 163 (100.000%); one_stratum 183 (100.000%); simpson 156 (100.000%); small 186 (100.000%); sparse 178 (100.000%); zero_margin 172 (100.000%)

### cochran_q (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| common (chi/bonferroni) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C5) |
| common (chi/fdr_bh) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C2 vs. C3) |
| common (chi/holm) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C5) |
| common (chi/holm_sidak) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C5) |
| common (chi/none) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C6) |
| common (chi_cc/bonferroni) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C3 vs. C4) |
| common (chi_cc/fdr_bh) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C6) |
| common (chi_cc/holm) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C2 vs. C3) |
| common (chi_cc/holm_sidak) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C3) |
| common (chi_cc/none) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C4) |
| common (exact/bonferroni) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C2) |
| common (exact/fdr_bh) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C3) |
| common (exact/holm) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C2 vs. C4) |
| common (exact/holm_sidak) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C6) |
| common (exact/none) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C2) |
| common (omnibus) | 100 | 100 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C1) |
| concordant (chi/bonferroni) | 7 | 0 | 7 | 0 | 0 | 100.000% | - |
| concordant (chi/fdr_bh) | 3 | 0 | 3 | 0 | 0 | 100.000% | - |
| concordant (chi/holm) | 8 | 0 | 8 | 0 | 0 | 100.000% | - |
| concordant (chi/holm_sidak) | 6 | 0 | 6 | 0 | 0 | 100.000% | - |
| concordant (chi/none) | 8 | 0 | 8 | 0 | 0 | 100.000% | - |
| concordant (chi_cc/bonferroni) | 6 | 0 | 6 | 0 | 0 | 100.000% | - |
| concordant (chi_cc/fdr_bh) | 10 | 0 | 10 | 0 | 0 | 100.000% | - |
| concordant (chi_cc/holm) | 6 | 0 | 6 | 0 | 0 | 100.000% | - |
| concordant (chi_cc/holm_sidak) | 5 | 0 | 5 | 0 | 0 | 100.000% | - |
| concordant (chi_cc/none) | 4 | 0 | 4 | 0 | 0 | 100.000% | - |
| concordant (exact/bonferroni) | 9 | 0 | 9 | 0 | 0 | 100.000% | - |
| concordant (exact/fdr_bh) | 7 | 0 | 7 | 0 | 0 | 100.000% | - |
| concordant (exact/holm) | 5 | 0 | 5 | 0 | 0 | 100.000% | - |
| concordant (exact/holm_sidak) | 12 | 0 | 12 | 0 | 0 | 100.000% | - |
| concordant (exact/none) | 6 | 0 | 6 | 0 | 0 | 100.000% | - |
| concordant (omnibus) | 96 | 0 | 96 | 0 | 0 | 100.000% | - |
| missing (chi/bonferroni) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C2) |
| missing (chi/fdr_bh) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C3) |
| missing (chi/holm) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C2) |
| missing (chi/holm_sidak) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C2) |
| missing (chi/none) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C1) |
| missing (chi_cc/bonferroni) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C2) |
| missing (chi_cc/fdr_bh) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C4) |
| missing (chi_cc/holm) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C3) |
| missing (chi_cc/holm_sidak) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C3) |
| missing (chi_cc/none) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C2 vs. C6) |
| missing (exact/bonferroni) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C2 vs. C3) |
| missing (exact/fdr_bh) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C3 vs. C4) |
| missing (exact/holm) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C3) |
| missing (exact/holm_sidak) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C2) |
| missing (exact/none) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C2 vs. C5) |
| missing (omnibus) | 99 | 99 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C2) |
| moderate (chi/bonferroni) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C6) |
| moderate (chi/fdr_bh) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C3 vs. C5) |
| moderate (chi/holm) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C1) |
| moderate (chi/holm_sidak) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C3) |
| moderate (chi/none) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C2) |
| moderate (chi_cc/bonferroni) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C1) |
| moderate (chi_cc/fdr_bh) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C3 vs. C5) |
| moderate (chi_cc/holm) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C3 vs. C4) |
| moderate (chi_cc/holm_sidak) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C3) |
| moderate (chi_cc/none) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C2 vs. C4) |
| moderate (exact/bonferroni) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C2) |
| moderate (exact/fdr_bh) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C3 vs. C4) |
| moderate (exact/holm) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C4 vs. C5) |
| moderate (exact/holm_sidak) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C6) |
| moderate (exact/none) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C2 vs. C3) |
| moderate (omnibus) | 111 | 111 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C1) |
| null (chi/bonferroni) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C2 vs. C3) |
| null (chi/fdr_bh) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C5 vs. C6) |
| null (chi/holm) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C2 vs. C5) |
| null (chi/holm_sidak) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C3 vs. C4) |
| null (chi/none) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C3 vs. C4) |
| null (chi_cc/bonferroni) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C3 vs. C4) |
| null (chi_cc/fdr_bh) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C3 vs. C4) |
| null (chi_cc/holm) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C2 vs. C4) |
| null (chi_cc/holm_sidak) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C4) |
| null (chi_cc/none) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C3) |
| null (exact/bonferroni) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C4 vs. C5) |
| null (exact/fdr_bh) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C3) |
| null (exact/holm) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C3 vs. C6) |
| null (exact/holm_sidak) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C3 vs. C6) |
| null (exact/none) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C4 vs. C6) |
| null (omnibus) | 95 | 95 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| rare (chi/bonferroni) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (prop_hi.C3) |
| rare (chi/fdr_bh) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (prop_hi.C1) |
| rare (chi/holm) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (prop_hi.C1) |
| rare (chi/holm_sidak) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C3) |
| rare (chi/none) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C5) |
| rare (chi_cc/bonferroni) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C4) |
| rare (chi_cc/fdr_bh) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C5) |
| rare (chi_cc/holm) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C2 vs. C5) |
| rare (chi_cc/holm_sidak) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C3) |
| rare (chi_cc/none) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C3 vs. C4) |
| rare (exact/bonferroni) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C5 vs. C6) |
| rare (exact/fdr_bh) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C4 vs. C5) |
| rare (exact/holm) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C2 vs. C3) |
| rare (exact/holm_sidak) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (prop_hi.C1) |
| rare (exact/none) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C6) |
| rare (omnibus) | 101 | 101 | 0 | 0 | 0 | 100.000% | 0.000 (prop_hi.C1) |
| small (chi/bonferroni) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C3) |
| small (chi/fdr_bh) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C2) |
| small (chi/holm) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C2) |
| small (chi/holm_sidak) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C2) |
| small (chi/none) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C3) |
| small (chi_cc/bonferroni) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C2) |
| small (chi_cc/fdr_bh) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C3) |
| small (chi_cc/holm) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C3) |
| small (chi_cc/holm_sidak) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C4) |
| small (chi_cc/none) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C1) |
| small (exact/bonferroni) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C2) |
| small (exact/fdr_bh) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C2) |
| small (exact/holm) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C1) |
| small (exact/holm_sidak) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C4) |
| small (exact/none) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C3) |
| small (omnibus) | 99 | 99 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C4) |
| strong (chi/bonferroni) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C3 vs. C5) |
| strong (chi/fdr_bh) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C2) |
| strong (chi/holm) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C1) |
| strong (chi/holm_sidak) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.001 (pw_padj.C1 vs. C3) |
| strong (chi/none) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C3 vs. C6) |
| strong (chi_cc/bonferroni) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C2) |
| strong (chi_cc/fdr_bh) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C3 vs. C4) |
| strong (chi_cc/holm) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C3) |
| strong (chi_cc/holm_sidak) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C3) |
| strong (chi_cc/none) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C3 vs. C4) |
| strong (exact/bonferroni) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C3) |
| strong (exact/fdr_bh) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C3 vs. C4) |
| strong (exact/holm) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C3) |
| strong (exact/holm_sidak) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C2 vs. C4) |
| strong (exact/none) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C2 vs. C3) |
| strong (omnibus) | 94 | 94 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C2) |
| two_cond (chi/bonferroni) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C1) |
| two_cond (chi/fdr_bh) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C2) |
| two_cond (chi/holm) | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C1) |
| two_cond (chi/holm_sidak) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C2) |
| two_cond (chi/none) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C2) |
| two_cond (chi_cc/bonferroni) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C1) |
| two_cond (chi_cc/fdr_bh) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C2) |
| two_cond (chi_cc/holm) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (prop_lo.C2) |
| two_cond (chi_cc/holm_sidak) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (pw_p.C1 vs. C2) |
| two_cond (chi_cc/none) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| two_cond (exact/bonferroni) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C2) |
| two_cond (exact/fdr_bh) | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C2) |
| two_cond (exact/holm) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C2) |
| two_cond (exact/holm_sidak) | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C2) |
| two_cond (exact/none) | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (pw_padj.C1 vs. C2) |
| two_cond (omnibus) | 105 | 105 | 0 | 0 | 0 | 100.000% | 0.000 (p) |

By data shape: common 181 (100.000%); concordant 198 (100.000%); missing 211 (100.000%); moderate 201 (100.000%); null 198 (100.000%); rare 204 (100.000%); small 204 (100.000%); strong 178 (100.000%); two_cond 192 (100.000%)

### compare_expected (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 2 categories, auto | 122 | 122 | 0 | 0 | 0 | 100.000% | 0.001 (p_binom) |
| 2 categories, binomial | 126 | 126 | 0 | 0 | 0 | 100.000% | 0.001 (p_binom) |
| 2 categories, chi | 127 | 127 | 0 | 0 | 0 | 100.000% | 0.000 (chi2) |
| 3 categories, auto | 62 | 62 | 0 | 0 | 0 | 100.000% | 0.000 (chi2) |
| 3 categories, chi | 104 | 104 | 0 | 0 | 0 | 100.000% | 0.000 (diff.0) |
| 4 categories, auto | 53 | 53 | 0 | 0 | 0 | 100.000% | 0.000 (diff.3) |
| 4 categories, chi | 116 | 116 | 0 | 0 | 0 | 100.000% | 0.000 (diff.0) |
| 6 categories, auto | 58 | 58 | 0 | 0 | 0 | 100.000% | 0.000 (diff.5) |
| 6 categories, chi | 116 | 116 | 0 | 0 | 0 | 100.000% | 0.000 (diff.3) |

By data shape: fit 283 (100.000%); misfit 301 (100.000%); small 300 (100.000%)

### contingency (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 2x2 auto | 284 | 284 | 0 | 0 | 0 | 100.000% | 0.049 (p) |
| 2x2 chi | 294 | 259 | 35 | 0 | 0 | 100.000% | 0.000 (sens_ci_lo) |
| 2x2 chi_yates | 289 | 261 | 28 | 0 | 0 | 100.000% | 0.000 (rd_ci_lo) |
| 2x2 fisher | 295 | 295 | 0 | 0 | 0 | 100.000% | 0.063 (p) |
| 2x2 trend | 295 | 0 | 295 | 0 | 0 | 100.000% | - |
| rx2 auto | 156 | 153 | 3 | 0 | 0 | 100.000% | 0.000 (p) |
| rx2 chi | 124 | 123 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| rx2 chi_yates | 159 | 157 | 2 | 0 | 0 | 100.000% | 0.000 (p) |
| rx2 fisher | 176 | 176 | 0 | 0 | 0 | 100.000% | 0.192 (p) |
| rx2 trend | 162 | 158 | 4 | 0 | 0 | 100.000% | 0.001 (p) |
| rxc auto | 131 | 130 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| rxc chi | 165 | 164 | 1 | 0 | 0 | 100.000% | 0.000 (p) |
| rxc chi_yates | 131 | 131 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| rxc fisher | 150 | 149 | 1 | 0 | 0 | 100.000% | 0.339 (p) |
| rxc trend | 138 | 0 | 138 | 0 | 0 | 100.000% | - |

By data shape: dataset 3 (100.000%); large 561 (100.000%); moderate 572 (100.000%); small 598 (100.000%); tiny 615 (100.000%); zeros 600 (100.000%)

### correlation (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| Kendall (XY) | 400 | 400 | 0 | 0 | 0 | 100.000% | 0.561 (p.A) |
| Kendall (matrix) | 389 | 389 | 0 | 0 | 0 | 100.000% | 0.970 (p.A-C) |
| Pearson (XY) | 417 | 417 | 0 | 0 | 0 | 100.000% | 0.405 (p.B) |
| Pearson (matrix) | 384 | 384 | 0 | 0 | 0 | 100.000% | 0.095 (p.A-B) |
| Spearman (XY) | 354 | 354 | 0 | 0 | 0 | 100.000% | 0.001 (p.B) |
| Spearman (matrix) | 415 | 415 | 0 | 0 | 0 | 100.000% | 0.003 (p.B-C) |

By data shape: constant 213 (100.000%); dataset 3 (100.000%); extreme 287 (100.000%); heavy 245 (100.000%); missing 218 (100.000%); normal 235 (100.000%); signs 228 (100.000%); skewed 233 (100.000%); ties 241 (100.000%); tiny 222 (100.000%); unbalanced 234 (100.000%)

### cox (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| breslow ties, 1 covariates | 144 | 144 | 0 | 0 | 0 | 100.000% | 0.000 (ph_chi2.1) |
| breslow ties, 1 covariates + group | 150 | 150 | 0 | 0 | 0 | 100.000% | 0.000 (z.2) |
| breslow ties, 2 covariates | 140 | 140 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.2) |
| breslow ties, 2 covariates + group | 146 | 142 | 4 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| breslow ties, 3 covariates | 138 | 138 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.1) |
| breslow ties, 3 covariates + group | 148 | 142 | 6 | 0 | 0 | 100.000% | 0.000 (ph_chi2.3) |
| efron ties, 1 covariates | 143 | 143 | 0 | 0 | 0 | 100.000% | 0.000 (wald_chi2) |
| efron ties, 1 covariates + group | 146 | 146 | 0 | 0 | 0 | 100.000% | 0.003 (ci_lo.2) |
| efron ties, 2 covariates | 146 | 146 | 0 | 0 | 0 | 100.000% | 0.000 (wald_p) |
| efron ties, 2 covariates + group | 170 | 167 | 3 | 0 | 0 | 100.000% | 0.001 (ci_lo.4) |
| efron ties, 3 covariates | 154 | 154 | 0 | 0 | 0 | 100.000% | 0.000 (z.1) |
| efron ties, 3 covariates + group | 142 | 139 | 3 | 0 | 0 | 100.000% | 0.001 (ci_lo.5) |

By data shape: exp 252 (100.000%); extreme 243 (100.000%); heavy_censor 267 (100.000%); monotone 266 (100.000%); no_censor 243 (100.000%); ties 243 (100.000%); tiny 253 (100.000%)

### cronbach (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| collinear (reverse=auto) | 88 | 88 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| collinear (reverse=none) | 86 | 86 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| constant_item (reverse=auto) | 63 | 0 | 63 | 0 | 0 | 100.000% | - |
| constant_item (reverse=none) | 76 | 0 | 76 | 0 | 0 | 100.000% | - |
| heywood (reverse=auto) | 83 | 83 | 0 | 0 | 0 | 100.000% | 0.026 (omega_raw) |
| heywood (reverse=none) | 68 | 68 | 0 | 0 | 0 | 100.000% | 0.009 (omega_raw) |
| likert (reverse=auto) | 99 | 99 | 0 | 0 | 0 | 100.000% | 0.004 (omega_raw) |
| likert (reverse=none) | 87 | 87 | 0 | 0 | 0 | 100.000% | 0.003 (omega_raw) |
| missing (reverse=auto) | 81 | 81 | 0 | 0 | 0 | 100.000% | 0.034 (omega_std) |
| missing (reverse=none) | 80 | 80 | 0 | 0 | 0 | 100.000% | 0.009 (omega_raw) |
| offset (reverse=auto) | 77 | 77 | 0 | 0 | 0 | 100.000% | 0.026 (omega_raw) |
| offset (reverse=none) | 75 | 75 | 0 | 0 | 0 | 100.000% | 0.023 (omega_std) |
| reversed (reverse=auto) | 65 | 65 | 0 | 0 | 0 | 100.000% | 0.034 (omega_raw) |
| reversed (reverse=none) | 88 | 88 | 0 | 0 | 0 | 100.000% | 0.121 (omega_raw) |
| skewed (reverse=auto) | 82 | 82 | 0 | 0 | 0 | 100.000% | 0.044 (omega_raw) |
| skewed (reverse=none) | 103 | 103 | 0 | 0 | 0 | 100.000% | 0.069 (omega_raw) |
| two_items (reverse=auto) | 95 | 95 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| two_items (reverse=none) | 74 | 74 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| unidimensional (reverse=auto) | 68 | 68 | 0 | 0 | 0 | 100.000% | 0.011 (omega_raw) |
| unidimensional (reverse=none) | 79 | 79 | 0 | 0 | 0 | 100.000% | 0.007 (omega_raw) |
| weak (reverse=auto) | 82 | 82 | 0 | 0 | 0 | 100.000% | 0.324 (omega_std) |
| weak (reverse=none) | 68 | 68 | 0 | 0 | 0 | 100.000% | 0.364 (omega_std) |

By data shape: collinear 174 (100.000%); constant_item 139 (100.000%); heywood 151 (100.000%); likert 186 (100.000%); missing 161 (100.000%); offset 152 (100.000%); reversed 153 (100.000%); skewed 185 (100.000%); two_items 169 (100.000%); unidimensional 147 (100.000%); weak 150 (100.000%)

### deming (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| equal errors | 889 | 889 | 0 | 0 | 0 | 100.000% | 0.001 (ci_slope_hi.A) |
| known errors (SD ratio 0.25) | 288 | 288 | 0 | 0 | 0 | 100.000% | 0.000 (ci_intercept_hi.A) |
| known errors (SD ratio 1) | 318 | 318 | 0 | 0 | 0 | 100.000% | 0.000 (ci_slope_lo.A) |
| known errors (SD ratio 4) | 272 | 272 | 0 | 0 | 0 | 100.000% | 0.000 (ci_slope_lo.A) |

By data shape: constant 185 (100.000%); extreme 161 (100.000%); heavy 176 (100.000%); missing 229 (100.000%); normal 173 (100.000%); signs 184 (100.000%); skewed 158 (100.000%); ties 180 (100.000%); tiny 172 (100.000%); unbalanced 149 (100.000%)

### descriptive (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| standard | 1185 | 1185 | 0 | 0 | 0 | 100.000% | 0.000 (kurt.A) |
| with 10th/90th percentiles | 1173 | 1173 | 0 | 0 | 0 | 100.000% | 0.001 (kurt.A) |

By data shape: constant 210 (100.000%); dataset 2 (100.000%); extreme 236 (100.000%); heavy 255 (100.000%); missing 247 (100.000%); normal 216 (100.000%); signs 247 (100.000%); skewed 226 (100.000%); ties 254 (100.000%); tiny 222 (100.000%); unbalanced 243 (100.000%)

### equivalence (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| equivalence, equal, difference | 47 | 44 | 3 | 0 | 0 | 100.000% | 0.000 (ci_lo.B) |
| equivalence, equal, ratio | 62 | 44 | 18 | 0 | 0 | 100.000% | 0.000 (p_upper.B) |
| equivalence, one_sample, difference | 88 | 86 | 2 | 0 | 0 | 100.000% | 0.000 (ci_lo.A) |
| equivalence, one_sample, ratio | 89 | 74 | 15 | 0 | 0 | 100.000% | 0.000 (p_upper.D) |
| equivalence, paired, difference | 100 | 94 | 6 | 0 | 0 | 100.000% | 0.000 (ci_hi.C) |
| equivalence, paired, ratio | 77 | 63 | 14 | 0 | 0 | 100.000% | 0.000 (p_upper.A) |
| equivalence, welch, difference | 51 | 46 | 5 | 0 | 0 | 100.000% | 0.000 (p_upper.C) |
| equivalence, welch, ratio | 46 | 36 | 10 | 0 | 0 | 100.000% | 0.000 (p_upper.B) |
| non-inferiority, equal, difference | 96 | 91 | 5 | 0 | 0 | 100.000% | 0.000 (ci_lo.C) |
| non-inferiority, equal, ratio | 95 | 68 | 27 | 0 | 0 | 100.000% | 0.000 (p.C) |
| non-inferiority, one_sample, difference | 193 | 189 | 4 | 0 | 0 | 100.000% | 0.000 (ci_lo.A) |
| non-inferiority, one_sample, ratio | 202 | 165 | 37 | 0 | 0 | 100.000% | 0.000 (p.B) |
| non-inferiority, paired, difference | 202 | 194 | 8 | 0 | 0 | 100.000% | 0.000 (p_test.C) |
| non-inferiority, paired, ratio | 209 | 165 | 44 | 0 | 0 | 100.000% | 0.000 (p_test.C) |
| non-inferiority, welch, difference | 109 | 103 | 6 | 0 | 0 | 100.000% | 0.000 (ci_lo.B) |
| non-inferiority, welch, ratio | 101 | 75 | 26 | 0 | 0 | 100.000% | 0.000 (p_test.C) |

By data shape: constant 190 (100.000%); extreme 191 (100.000%); heavy 175 (100.000%); missing 168 (100.000%); normal 181 (100.000%); signs 171 (100.000%); skewed 179 (100.000%); ties 182 (100.000%); tiny 159 (100.000%); unbalanced 171 (100.000%)

### extract (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| column table | 384 | 384 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.6) |
| xy table | 205 | 205 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |

By data shape: normal 181 (100.000%); ties 194 (100.000%); tiny 214 (100.000%)

### fleiss_kappa (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 2 raters × 2 categories | 81 | 73 | 8 | 0 | 0 | 100.000% | 0.004 (ci_lo) |
| 2 raters × 3 categories | 94 | 85 | 9 | 0 | 0 | 100.000% | 0.001 (p.Absent) |
| 2 raters × 4 categories | 93 | 86 | 7 | 0 | 0 | 100.000% | 0.001 (zj.Severe) |
| 2 raters × 5 categories | 73 | 66 | 7 | 0 | 0 | 100.000% | 0.001 (p) |
| 3 raters × 2 categories | 73 | 64 | 9 | 0 | 0 | 100.000% | 0.019 (p) |
| 3 raters × 3 categories | 84 | 76 | 8 | 0 | 0 | 100.000% | 0.012 (p) |
| 3 raters × 4 categories | 89 | 84 | 5 | 0 | 0 | 100.000% | 0.010 (p) |
| 3 raters × 5 categories | 91 | 81 | 10 | 0 | 0 | 100.000% | 0.020 (p) |
| 4 raters × 2 categories | 87 | 79 | 8 | 0 | 0 | 100.000% | 0.005 (z) |
| 4 raters × 3 categories | 83 | 75 | 8 | 0 | 0 | 100.000% | 0.001 (p) |
| 4 raters × 4 categories | 68 | 59 | 9 | 0 | 0 | 100.000% | 0.005 (p) |
| 4 raters × 5 categories | 74 | 66 | 8 | 0 | 0 | 100.000% | 0.006 (p) |
| 6 raters × 2 categories | 91 | 84 | 7 | 0 | 0 | 100.000% | 0.045 (p) |
| 6 raters × 3 categories | 85 | 76 | 9 | 0 | 0 | 100.000% | 0.046 (p) |
| 6 raters × 4 categories | 75 | 68 | 7 | 0 | 0 | 100.000% | 0.028 (p) |
| 6 raters × 5 categories | 83 | 73 | 10 | 0 | 0 | 100.000% | 0.038 (p) |
| 8 to 20 raters × 2 categories | 40 | 40 | 0 | 0 | 0 | 100.000% | 0.003 (p) |
| 8 to 20 raters × 3 categories | 32 | 32 | 0 | 0 | 0 | 100.000% | 0.002 (p) |
| 8 to 20 raters × 4 categories | 40 | 40 | 0 | 0 | 0 | 100.000% | 0.003 (p) |
| 8 to 20 raters × 5 categories | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.003 (p) |

By data shape: chance 152 (100.000%); fair 138 (100.000%); good 149 (100.000%); large 141 (100.000%); many 149 (100.000%); missing 173 (100.000%); numbers 144 (100.000%); single 128 (100.000%); skewed 141 (100.000%); small 158 (100.000%)

### fraction_total (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| column total | 286 | 286 | 0 | 0 | 0 | 100.000% | 0.003 (ci_lo.2.0) |
| grand total | 304 | 304 | 0 | 0 | 0 | 100.000% | 0.000 (frac.2.1) |
| row total | 294 | 294 | 0 | 0 | 0 | 100.000% | 0.000 (frac.1.2) |

By data shape: counts 197 (100.000%); extreme 237 (100.000%); measures 219 (100.000%); zeros 231 (100.000%)

### frequency (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| auto bins | 591 | 591 | 0 | 0 | 0 | 100.000% | 0.000 (val.9.2) |
| none bins | 285 | 285 | 0 | 0 | 0 | 100.000% | 0.000 (val.9.2) |
| width bins | 302 | 302 | 0 | 0 | 0 | 100.000% | 0.000 (center.6) |

By data shape: extreme 194 (100.000%); normal 212 (100.000%); signs 192 (100.000%); skewed 198 (100.000%); ties 208 (100.000%); tiny 174 (100.000%)

### hclust (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| centroid of columns, cosine, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, cosine, none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| centroid of columns, cosine, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| centroid of columns, euclidean, center | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, euclidean, none | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, euclidean, standardize | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, manhattan, center | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, manhattan, none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, manhattan, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, minkowski, center | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, minkowski, none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (size.1) |
| centroid of columns, minkowski, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of columns, pearson, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| centroid of columns, pearson, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| centroid of columns, pearson, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| centroid of rows, cosine, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| centroid of rows, cosine, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| centroid of rows, cosine, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| centroid of rows, euclidean, center | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, euclidean, none | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, euclidean, standardize | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, manhattan, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, manhattan, none | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, manhattan, standardize | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, minkowski, center | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, minkowski, none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, minkowski, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| centroid of rows, pearson, center | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| centroid of rows, pearson, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| centroid of rows, pearson, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.6) |
| complete of columns, cosine, center | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (size.2) |
| complete of columns, cosine, none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| complete of columns, cosine, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| complete of columns, euclidean, center | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, euclidean, none | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, euclidean, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| complete of columns, manhattan, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.3) |
| complete of columns, manhattan, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, manhattan, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, minkowski, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, minkowski, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, minkowski, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, pearson, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of columns, pearson, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, cosine, center | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| complete of rows, cosine, none | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (h.5) |
| complete of rows, cosine, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| complete of rows, euclidean, center | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, euclidean, none | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, euclidean, standardize | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, manhattan, center | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, manhattan, none | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, manhattan, standardize | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, minkowski, center | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, minkowski, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| complete of rows, minkowski, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.14) |
| complete of rows, pearson, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| complete of rows, pearson, none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.8) |
| complete of rows, pearson, standardize | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| group_average of columns, cosine, center | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, cosine, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| group_average of columns, cosine, standardize | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| group_average of columns, euclidean, center | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, euclidean, none | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, euclidean, standardize | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, manhattan, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, manhattan, standardize | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, minkowski, center | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, minkowski, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, minkowski, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of columns, pearson, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| group_average of columns, pearson, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| group_average of columns, pearson, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, cosine, center | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| group_average of rows, cosine, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| group_average of rows, cosine, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| group_average of rows, euclidean, center | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, euclidean, none | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, euclidean, standardize | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, manhattan, center | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, manhattan, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, manhattan, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, minkowski, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, minkowski, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, minkowski, standardize | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| group_average of rows, pearson, center | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (h.3) |
| group_average of rows, pearson, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (h.4) |
| group_average of rows, pearson, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.5) |
| median of columns, cosine, center | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, cosine, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| median of columns, cosine, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| median of columns, euclidean, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (size.0) |
| median of columns, euclidean, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, euclidean, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, manhattan, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (size.2) |
| median of columns, manhattan, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, manhattan, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, minkowski, center | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, minkowski, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, minkowski, standardize | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, pearson, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, pearson, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of columns, pearson, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, cosine, center | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| median of rows, cosine, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| median of rows, cosine, standardize | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| median of rows, euclidean, center | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, euclidean, none | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, euclidean, standardize | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, manhattan, center | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, manhattan, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, manhattan, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, minkowski, center | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, minkowski, none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, minkowski, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| median of rows, pearson, center | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| median of rows, pearson, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| median of rows, pearson, standardize | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (h.4) |
| simple_average of columns, cosine, center | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, cosine, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| simple_average of columns, cosine, standardize | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| simple_average of columns, euclidean, center | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, euclidean, none | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, euclidean, standardize | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, manhattan, center | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, manhattan, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, manhattan, standardize | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, minkowski, center | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, minkowski, none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, minkowski, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of columns, pearson, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| simple_average of columns, pearson, none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| simple_average of columns, pearson, standardize | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, cosine, center | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (h.10) |
| simple_average of rows, cosine, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.5) |
| simple_average of rows, cosine, standardize | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| simple_average of rows, euclidean, center | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, euclidean, none | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, euclidean, standardize | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, manhattan, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, manhattan, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, manhattan, standardize | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, minkowski, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, minkowski, none | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, minkowski, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| simple_average of rows, pearson, center | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| simple_average of rows, pearson, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| simple_average of rows, pearson, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| single of columns, cosine, center | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| single of columns, cosine, none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| single of columns, cosine, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of columns, euclidean, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of columns, euclidean, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of columns, euclidean, standardize | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of columns, manhattan, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| single of columns, manhattan, none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of columns, manhattan, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| single of columns, minkowski, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of columns, minkowski, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of columns, minkowski, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| single of columns, pearson, none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of columns, pearson, standardize | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, cosine, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| single of rows, cosine, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| single of rows, cosine, standardize | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| single of rows, euclidean, center | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (h.25) |
| single of rows, euclidean, none | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, euclidean, standardize | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, manhattan, center | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, manhattan, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, manhattan, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, minkowski, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.6) |
| single of rows, minkowski, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| single of rows, minkowski, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.9) |
| single of rows, pearson, center | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.7) |
| single of rows, pearson, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| single of rows, pearson, standardize | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| ward of columns, cosine, center | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (h.3) |
| ward of columns, cosine, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| ward of columns, cosine, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, euclidean, center | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, euclidean, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, euclidean, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, manhattan, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, manhattan, none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, manhattan, standardize | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| ward of columns, minkowski, center | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, minkowski, none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, minkowski, standardize | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, pearson, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of columns, pearson, none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| ward of columns, pearson, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.3) |
| ward of rows, cosine, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| ward of rows, cosine, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| ward of rows, cosine, standardize | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (h.1) |
| ward of rows, euclidean, center | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, euclidean, none | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, euclidean, standardize | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, manhattan, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, manhattan, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, manhattan, standardize | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, minkowski, center | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, minkowski, none | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (coph) |
| ward of rows, minkowski, standardize | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| ward of rows, pearson, center | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (h.2) |
| ward of rows, pearson, none | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |
| ward of rows, pearson, standardize | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (h.0) |

By data shape: clusters 189 (100.000%); duplicate 205 (100.000%); extreme 200 (100.000%); missing 206 (100.000%); normal 188 (100.000%); tiny 190 (100.000%)

### icc (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| oneway, average | 243 | 243 | 0 | 0 | 0 | 100.000% | 0.002 (form_p.3_k) |
| oneway, single | 258 | 258 | 0 | 0 | 0 | 100.000% | 0.003 (p) |
| twoway_mixed, agreement, average | 124 | 124 | 0 | 0 | 0 | 100.000% | 0.002 (form_p.1_k) |
| twoway_mixed, agreement, single | 119 | 119 | 0 | 0 | 0 | 100.000% | 0.001 (form_p.3_k) |
| twoway_mixed, consistency, average | 119 | 119 | 0 | 0 | 0 | 100.000% | 0.002 (p) |
| twoway_mixed, consistency, single | 129 | 129 | 0 | 0 | 0 | 100.000% | 0.003 (form_p.2_k) |
| twoway_random, agreement, average | 103 | 103 | 0 | 0 | 0 | 100.000% | 0.001 (p) |
| twoway_random, agreement, single | 134 | 134 | 0 | 0 | 0 | 100.000% | 0.003 (p) |
| twoway_random, consistency, average | 128 | 128 | 0 | 0 | 0 | 100.000% | 0.003 (p) |
| twoway_random, consistency, single | 116 | 116 | 0 | 0 | 0 | 100.000% | 0.003 (form_p.3_k) |

By data shape: bias 158 (100.000%); good 150 (100.000%); large 137 (100.000%); missing 160 (100.000%); moderate 162 (100.000%); null 138 (100.000%); offset 133 (100.000%); poor 149 (100.000%); small 140 (100.000%); ties 146 (100.000%)

### interpolate (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 4pl, 1 unknowns | 111 | 111 | 0 | 0 | 0 | 100.000% | 0.032 (se_HillSlope.A) |
| 4pl, 1 unknowns, 1/Y² | 36 | 36 | 0 | 0 | 0 | 100.000% | 0.100 (ci_lo_Bottom.B) |
| 4pl, 2 unknowns | 105 | 105 | 0 | 0 | 0 | 100.000% | 0.018 (ci_lo_HillSlope.A) |
| 4pl, 2 unknowns, 1/Y² | 39 | 39 | 0 | 0 | 0 | 100.000% | 0.038 (ci_lo_Bottom.B) |
| 4pl, 3 unknowns | 79 | 79 | 0 | 0 | 0 | 100.000% | 0.072 (ci_lo_HillSlope.A) |
| 4pl, 3 unknowns, 1/Y² | 41 | 41 | 0 | 0 | 0 | 100.000% | 0.213 (ci_lo_HillSlope.A) |
| 4pl, 4 unknowns | 119 | 118 | 0 | 0 | 1 | 100.000% | 0.095 (se_HillSlope.A) |
| 4pl, 4 unknowns, 1/Y² | 42 | 42 | 0 | 0 | 0 | 100.000% | 0.075 (se_HillSlope.A) |
| hyperbola, 1 unknowns | 63 | 63 | 0 | 0 | 0 | 100.000% | 0.000 (se_Kd.A) |
| hyperbola, 1 unknowns, 1/Y² | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (se_Bmax.A) |
| hyperbola, 2 unknowns | 58 | 58 | 0 | 0 | 0 | 100.000% | 0.000 (ix.A.Row 9) |
| hyperbola, 2 unknowns, 1/Y² | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.001 (ix.B.Row 12) |
| hyperbola, 3 unknowns | 41 | 41 | 0 | 0 | 0 | 100.000% | 0.001 (ix.A.Row 8) |
| hyperbola, 3 unknowns, 1/Y² | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (se_Bmax.A) |
| hyperbola, 4 unknowns | 67 | 67 | 0 | 0 | 0 | 100.000% | 0.001 (ix_hi.A.Row 15) |
| hyperbola, 4 unknowns, 1/Y² | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (ix.A.Row 10) |
| line, 1 unknowns | 55 | 55 | 0 | 0 | 0 | 100.000% | 0.000 (se_Slope.A) |
| line, 1 unknowns, 1/Y² | 19 | 18 | 0 | 0 | 1 | 100.000% | 0.040 (r2.A) |
| line, 2 unknowns | 51 | 51 | 0 | 0 | 0 | 100.000% | 0.001 (b_YIntercept.A) |
| line, 2 unknowns, 1/Y² | 26 | 25 | 0 | 0 | 1 | 100.000% | 0.026 (se_YIntercept.B) |
| line, 3 unknowns | 66 | 66 | 0 | 0 | 0 | 100.000% | 0.000 (se_Slope.B) |
| line, 3 unknowns, 1/Y² | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.003 (se_YIntercept.A) |
| line, 4 unknowns | 52 | 52 | 0 | 0 | 0 | 100.000% | 0.000 (b_YIntercept.B) |
| line, 4 unknowns, 1/Y² | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.002 (se_YIntercept.A) |
| quadratic, 1 unknowns | 52 | 52 | 0 | 0 | 0 | 100.000% | 0.002 (b_B1.A) |
| quadratic, 1 unknowns, 1/Y² | 26 | 25 | 0 | 0 | 1 | 100.000% | 0.005 (ci_lo_B1.A) |
| quadratic, 2 unknowns | 46 | 46 | 0 | 0 | 0 | 100.000% | 0.003 (ci_lo_B2.A) |
| quadratic, 2 unknowns, 1/Y² | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_B2.A) |
| quadratic, 3 unknowns | 44 | 44 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo_B2.A) |
| quadratic, 3 unknowns, 1/Y² | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.002 (ci_lo_B2.B) |
| quadratic, 4 unknowns | 43 | 43 | 0 | 0 | 0 | 100.000% | 0.003 (ci_lo_B0.A) |
| quadratic, 4 unknowns, 1/Y² | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.004 (b_B0.B) |

By data shape: heavy 219 (100.000%); missing 247 (100.000%); normal 247 (100.000%); outside 262 (100.000%); replicates 245 (100.000%); tiny 253 (100.000%)

### kappa (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 2×2, linear | 112 | 95 | 17 | 0 | 0 | 100.000% | 0.000 (p) |
| 2×2, none | 119 | 101 | 18 | 0 | 0 | 100.000% | 0.001 (p) |
| 2×2, quadratic | 122 | 103 | 19 | 0 | 0 | 100.000% | 0.001 (p) |
| 3×3, linear | 125 | 113 | 12 | 0 | 0 | 100.000% | 0.001 (p) |
| 3×3, none | 128 | 117 | 11 | 0 | 0 | 100.000% | 0.000 (p) |
| 3×3, quadratic | 102 | 90 | 12 | 0 | 0 | 100.000% | 0.001 (p) |
| 4×4, linear | 132 | 119 | 13 | 0 | 0 | 100.000% | 0.001 (p) |
| 4×4, none | 117 | 103 | 14 | 0 | 0 | 100.000% | 0.001 (p) |
| 4×4, quadratic | 128 | 110 | 18 | 0 | 0 | 100.000% | 0.001 (p) |
| 5×5, linear | 115 | 99 | 16 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| 5×5, none | 148 | 127 | 21 | 0 | 0 | 100.000% | 0.001 (p) |
| 5×5, quadratic | 125 | 107 | 18 | 0 | 0 | 100.000% | 0.001 (p) |

By data shape: chance 160 (100.000%); fair 177 (100.000%); good 194 (100.000%); large 200 (100.000%); single 188 (100.000%); skewed 170 (100.000%); small 184 (100.000%); zeros 200 (100.000%)

### kmeans (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 2 groups, k = 1, hartigan, center | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 2 groups, k = 1, hartigan, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 12) |
| 2 groups, k = 1, hartigan, standardize | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.3) |
| 2 groups, k = 1, lloyd, center | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 2 groups, k = 1, lloyd, none | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 10) |
| 2 groups, k = 1, lloyd, standardize | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.1) |
| 2 groups, k = 1, macqueen, center | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.1) |
| 2 groups, k = 1, macqueen, none | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 9) |
| 2 groups, k = 1, macqueen, standardize | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 2 groups, k = 2, hartigan, center | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 1) |
| 2 groups, k = 2, hartigan, none | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 14) |
| 2 groups, k = 2, hartigan, standardize | 34 | 34 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.1.2) |
| 2 groups, k = 2, lloyd, center | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 2) |
| 2 groups, k = 2, lloyd, none | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 12) |
| 2 groups, k = 2, lloyd, standardize | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 6) |
| 2 groups, k = 2, macqueen, center | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 20) |
| 2 groups, k = 2, macqueen, none | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 3) |
| 2 groups, k = 2, macqueen, standardize | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 1) |
| 3 groups, k = 1, hartigan, center | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 3 groups, k = 1, hartigan, none | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 12) |
| 3 groups, k = 1, hartigan, standardize | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.2) |
| 3 groups, k = 1, lloyd, center | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 3 groups, k = 1, lloyd, none | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 15) |
| 3 groups, k = 1, lloyd, standardize | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 3 groups, k = 1, macqueen, center | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 3 groups, k = 1, macqueen, none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 7) |
| 3 groups, k = 1, macqueen, standardize | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 3 groups, k = 3, hartigan, center | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 3 groups, k = 3, hartigan, none | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.2.0) |
| 3 groups, k = 3, hartigan, standardize | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 5) |
| 3 groups, k = 3, lloyd, center | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 16) |
| 3 groups, k = 3, lloyd, none | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 7) |
| 3 groups, k = 3, lloyd, standardize | 36 | 36 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 20) |
| 3 groups, k = 3, macqueen, center | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 14) |
| 3 groups, k = 3, macqueen, none | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 10) |
| 3 groups, k = 3, macqueen, standardize | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 2) |
| 4 groups, k = 1, hartigan, center | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.1) |
| 4 groups, k = 1, hartigan, none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 12) |
| 4 groups, k = 1, hartigan, standardize | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 4 groups, k = 1, lloyd, center | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.2) |
| 4 groups, k = 1, lloyd, none | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 32) |
| 4 groups, k = 1, lloyd, standardize | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 4 groups, k = 1, macqueen, center | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 4 groups, k = 1, macqueen, none | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 33) |
| 4 groups, k = 1, macqueen, standardize | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (centroid.0.0) |
| 4 groups, k = 4, hartigan, center | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 25) |
| 4 groups, k = 4, hartigan, none | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 18) |
| 4 groups, k = 4, hartigan, standardize | 32 | 32 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 13) |
| 4 groups, k = 4, lloyd, center | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 15) |
| 4 groups, k = 4, lloyd, none | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 27) |
| 4 groups, k = 4, lloyd, standardize | 32 | 32 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 4) |
| 4 groups, k = 4, macqueen, center | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 31) |
| 4 groups, k = 4, macqueen, none | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 12) |
| 4 groups, k = 4, macqueen, standardize | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (dist.Row 27) |

By data shape: duplicates 210 (100.000%); extreme 215 (100.000%); normal 201 (100.000%); unequal 258 (100.000%)

### linear (NIST)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| free (NIST StRD) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (intercept.A) |
| through the origin (NIST StRD) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (slope.A) |

By data shape: certified 3 (100.000%)

### linear (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| free | 327 | 327 | 0 | 0 | 0 | 100.000% | 0.001 (p.B) |
| free (NIST StRD) | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.A) |
| free + comparison of lines | 151 | 151 | 0 | 0 | 0 | 100.000% | 0.005 (slopes_f) |
| free + comparison of lines, means of replicates | 193 | 193 | 0 | 0 | 0 | 100.000% | 0.002 (slopes_p) |
| free + comparison of lines, replicates | 166 | 166 | 0 | 0 | 0 | 100.000% | 0.003 (slopes_p) |
| free, means of replicates | 338 | 338 | 0 | 0 | 0 | 100.000% | 0.001 (p.A) |
| free, replicates | 325 | 325 | 0 | 0 | 0 | 100.000% | 0.001 (p.B) |
| through a point | 507 | 507 | 0 | 0 | 0 | 100.000% | 0.001 (p.A) |
| through a point, means of replicates | 443 | 443 | 0 | 0 | 0 | 100.000% | 0.001 (p.A) |
| through a point, replicates | 500 | 500 | 0 | 0 | 0 | 100.000% | 0.002 (p.A) |
| through the origin (NIST StRD) | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (r2.A) |

By data shape: certified 3 (100.000%); constant 297 (100.000%); dataset 4 (100.000%); extreme 282 (100.000%); heavy 298 (100.000%); missing 285 (100.000%); normal 311 (100.000%); signs 289 (100.000%); skewed 275 (100.000%); ties 319 (100.000%); tiny 291 (100.000%); unbalanced 299 (100.000%)

### logistic_simple (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| slope 0 | 339 | 318 | 21 | 0 | 0 | 100.000% | 0.002 (x50.A) |
| slope 0.5 | 339 | 305 | 34 | 0 | 0 | 100.000% | 0.000 (lr_chi2.A) |
| slope 1 | 380 | 350 | 30 | 0 | 0 | 100.000% | 0.000 (lr_chi2.A) |
| slope 2 | 359 | 327 | 32 | 0 | 0 | 100.000% | 0.048 (lr_p.A) |
| slope 4 | 350 | 325 | 25 | 0 | 0 | 100.000% | 0.000 (wald_p.A) |

By data shape: constant 187 (100.000%); extreme 171 (100.000%); heavy 179 (100.000%); missing 196 (100.000%); normal 170 (100.000%); signs 170 (100.000%); skewed 197 (100.000%); ties 157 (100.000%); tiny 173 (100.000%); unbalanced 167 (100.000%)

### mcnemar (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| chi-square | 297 | 297 | 0 | 0 | 0 | 100.000% | 0.023 (p_exact) |
| chi-square (corrected) | 308 | 308 | 0 | 0 | 0 | 100.000% | 0.022 (p_exact) |
| exact | 573 | 573 | 0 | 0 | 0 | 100.000% | 0.017 (p_exact) |

By data shape: balanced 186 (100.000%); large 173 (100.000%); moderate 235 (100.000%); small 187 (100.000%); tiny 203 (100.000%); zeros 194 (100.000%)

### monte_carlo (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| contingency power (high) | 67 | 67 | 0 | 0 | 0 | 100.000% | 0.076 (hit_prop) |
| contingency power (moderate) | 66 | 66 | 0 | 0 | 0 | 100.000% | 0.304 (hit_prop) |
| contingency power (null) | 82 | 82 | 0 | 0 | 0 | 100.000% | 0.363 (hit_prop) |
| t-test power (high) | 80 | 80 | 0 | 0 | 0 | 100.000% | 0.429 (hit_prop) |
| t-test power (moderate) | 70 | 70 | 0 | 0 | 0 | 100.000% | 0.391 (diff_mean) |
| t-test power (null) | 77 | 77 | 0 | 0 | 0 | 100.000% | 0.375 (hit_prop) |

By data shape: high 147 (100.000%); moderate 136 (100.000%); null 159 (100.000%)

### multiple_linear (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| Poisson | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.002 (ci_lo.2) |
| Poisson + group | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| Poisson + group, Age near 1e9 | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (t.4) |
| Poisson + group, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (t.6) |
| Poisson + group, comparison | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| Poisson + group, comparison, Age near 1e9 | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (b.4) |
| Poisson + group, comparison, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.2) |
| Poisson + group, constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| Poisson + group, interactions | 17 | 16 | 1 | 0 | 0 | 100.000% | 0.002 (t.7) |
| Poisson + group, interactions, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.5) |
| Poisson + group, interactions, comparison | 27 | 26 | 1 | 0 | 0 | 100.000% | 0.000 (b.2) |
| Poisson + group, interactions, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (b.8) |
| Poisson + group, interactions, comparison, constant predictor | 3 | 0 | 3 | 0 | 0 | 100.000% | - |
| Poisson + group, interactions, constant predictor | 5 | 0 | 5 | 0 | 0 | 100.000% | - |
| Poisson + group, terms (power) | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (b.1) |
| Poisson + group, terms (power), comparison | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.002 (b.1) |
| Poisson + group, terms (power), comparison, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (t.5) |
| Poisson + group, terms (power), comparison, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson + group, terms (triple) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.4) |
| Poisson + group, terms (triple), Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.9) |
| Poisson + group, terms (triple), comparison | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (b.6) |
| Poisson + group, terms (triple), comparison, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (b.5) |
| Poisson + group, terms (triple), comparison, constant predictor | 6 | 0 | 6 | 0 | 0 | 100.000% | - |
| Poisson + group, terms (triple), constant predictor | 3 | 0 | 3 | 0 | 0 | 100.000% | - |
| Poisson, Age near 1e9 | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.1) |
| Poisson, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, comparison | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (t.1) |
| Poisson, comparison, Age near 1e9 | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| Poisson, comparison, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, comparison, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, constant predictor | 8 | 0 | 8 | 0 | 0 | 100.000% | - |
| Poisson, interactions | 29 | 28 | 1 | 0 | 0 | 100.000% | 0.001 (t.1) |
| Poisson, interactions, comparison | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (b.1) |
| Poisson, interactions, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_prob) |
| Poisson, interactions, constant predictor | 3 | 0 | 3 | 0 | 0 | 100.000% | - |
| Poisson, no intercept | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.004 (p.1) |
| Poisson, no intercept + group | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| Poisson, no intercept + group, Age near 1e9 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.002 (t.4) |
| Poisson, no intercept + group, comparison | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| Poisson, no intercept + group, comparison, Age near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.5) |
| Poisson, no intercept + group, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.4) |
| Poisson, no intercept + group, comparison, constant predictor | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (t.3) |
| Poisson, no intercept + group, interactions | 7 | 4 | 3 | 0 | 0 | 100.000% | 0.000 (t.1) |
| Poisson, no intercept + group, interactions, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.5) |
| Poisson, no intercept + group, interactions, comparison | 8 | 7 | 1 | 0 | 0 | 100.000% | 0.000 (b.9) |
| Poisson, no intercept + group, interactions, constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| Poisson, no intercept + group, terms (power) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (p.6) |
| Poisson, no intercept + group, terms (power), Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.5) |
| Poisson, no intercept + group, terms (power), comparison | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.1) |
| Poisson, no intercept + group, terms (power), comparison, constant predictor | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| Poisson, no intercept + group, terms (power), constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, no intercept + group, terms (triple) | 10 | 9 | 1 | 0 | 0 | 100.000% | 0.000 (t.2) |
| Poisson, no intercept + group, terms (triple), Age × 1e-8 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (p.1) |
| Poisson, no intercept + group, terms (triple), comparison | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.003 (p.1) |
| Poisson, no intercept + group, terms (triple), comparison, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, no intercept + group, terms (triple), constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, no intercept, Age near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| Poisson, no intercept, comparison | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.4) |
| Poisson, no intercept, comparison, Age near 1e9 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (ci_hi.2) |
| Poisson, no intercept, comparison, constant predictor | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| Poisson, no intercept, constant predictor | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| Poisson, no intercept, interactions | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.001 (t.10) |
| Poisson, no intercept, interactions, comparison | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.5) |
| Poisson, no intercept, interactions, constant predictor | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.1) |
| Poisson, no intercept, terms (power) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (b.1) |
| Poisson, no intercept, terms (power), comparison | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (t.2) |
| Poisson, no intercept, terms (power), comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| Poisson, no intercept, terms (triple) | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.1) |
| Poisson, no intercept, terms (triple), comparison | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| Poisson, no intercept, terms (triple), comparison, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, no intercept, terms (triple), constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, terms (power) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (t.4) |
| Poisson, terms (power), Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| Poisson, terms (power), comparison | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.4) |
| Poisson, terms (power), comparison, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (ci_lo.2) |
| Poisson, terms (power), comparison, constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| Poisson, terms (power), constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| Poisson, terms (triple) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (t.6) |
| Poisson, terms (triple), Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (t.2) |
| Poisson, terms (triple), comparison | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (t.3) |
| Poisson, terms (triple), comparison, constant predictor | 3 | 0 | 3 | 0 | 0 | 100.000% | - |
| least squares | 62 | 62 | 0 | 0 | 0 | 100.000% | 0.000 (t.1) |
| least squares + group | 43 | 43 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.4) |
| least squares + group, Age near 1e9 | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.6) |
| least squares + group, Age × 1e-8 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.4) |
| least squares + group, Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.6) |
| least squares + group, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares + group, comparison | 42 | 42 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| least squares + group, comparison, Age near 1e9 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (b.1) |
| least squares + group, comparison, Age × 1e-8 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.5) |
| least squares + group, comparison, Dose = Age + Weight | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares + group, comparison, Y near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.4) |
| least squares + group, comparison, constant predictor | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares + group, constant predictor | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares + group, interactions | 38 | 33 | 5 | 0 | 0 | 100.000% | 0.000 (ci_hi.2) |
| least squares + group, interactions, Age × 1e-8 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.002 (ci_lo.4) |
| least squares + group, interactions, Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (b.7) |
| least squares + group, interactions, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (b.4) |
| least squares + group, interactions, comparison | 36 | 32 | 4 | 0 | 0 | 100.000% | 0.002 (b.6) |
| least squares + group, interactions, comparison, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (b.7) |
| least squares + group, interactions, comparison, Y near 1e9 | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| least squares + group, interactions, comparison, constant predictor | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (b.5) |
| least squares + group, interactions, constant predictor | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (t.12) |
| least squares + group, terms (power) | 40 | 40 | 0 | 0 | 0 | 100.000% | 0.001 (ci_hi.6) |
| least squares + group, terms (power), Age × 1e-8 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.6) |
| least squares + group, terms (power), Dose = Age + Weight | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares + group, terms (power), Y near 1e9 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.7) |
| least squares + group, terms (power), comparison | 32 | 32 | 0 | 0 | 0 | 100.000% | 0.001 (ci_hi.2) |
| least squares + group, terms (power), comparison, Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.6) |
| least squares + group, terms (power), comparison, Y near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares + group, terms (power), comparison, constant predictor | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| least squares + group, terms (power), constant predictor | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares + group, terms (triple) | 32 | 32 | 0 | 0 | 0 | 100.000% | 0.001 (b.1) |
| least squares + group, terms (triple), Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| least squares + group, terms (triple), Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.6) |
| least squares + group, terms (triple), Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (t.2) |
| least squares + group, terms (triple), comparison | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo.6) |
| least squares + group, terms (triple), comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.1) |
| least squares + group, terms (triple), comparison, Y near 1e9 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.5) |
| least squares + group, terms (triple), comparison, constant predictor | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (t.11) |
| least squares + group, terms (triple), constant predictor | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.4) |
| least squares, Age near 1e9 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, Age × 1e-8 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, comparison | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.4) |
| least squares, comparison, Age near 1e9 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, comparison, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_p) |
| least squares, comparison, Dose = Age + Weight | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (t.4) |
| least squares, comparison, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.5) |
| least squares, comparison, constant predictor | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, constant predictor | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, interactions | 80 | 80 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.1) |
| least squares, interactions, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (b.8) |
| least squares, interactions, Y near 1e9 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, interactions, comparison | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (b.4) |
| least squares, interactions, comparison, Age × 1e-8 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (b.6) |
| least squares, interactions, comparison, Dose = Age + Weight | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, interactions, comparison, Y near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| least squares, interactions, comparison, constant predictor | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares, interactions, constant predictor | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept | 31 | 31 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.3) |
| least squares, no intercept + group | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| least squares, no intercept + group, Age near 1e9 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept + group, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.1) |
| least squares, no intercept + group, Y near 1e9 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.4) |
| least squares, no intercept + group, comparison | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.4) |
| least squares, no intercept + group, comparison, Age near 1e9 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept + group, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept + group, comparison, Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept + group, comparison, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo.3) |
| least squares, no intercept + group, comparison, constant predictor | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept + group, constant predictor | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| least squares, no intercept + group, interactions | 27 | 23 | 4 | 0 | 0 | 100.000% | 0.000 (b.3) |
| least squares, no intercept + group, interactions, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept + group, interactions, comparison | 21 | 18 | 3 | 0 | 0 | 100.000% | 0.013 (ci_hi.20) |
| least squares, no intercept + group, interactions, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept + group, interactions, comparison, constant predictor | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.4) |
| least squares, no intercept + group, terms (power) | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (p.5) |
| least squares, no intercept + group, terms (power), Age × 1e-8 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo.2) |
| least squares, no intercept + group, terms (power), Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| least squares, no intercept + group, terms (power), Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.6) |
| least squares, no intercept + group, terms (power), comparison | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| least squares, no intercept + group, terms (power), comparison, Age × 1e-8 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.002 (cmp_p) |
| least squares, no intercept + group, terms (power), comparison, Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept + group, terms (power), constant predictor | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept + group, terms (triple) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.002 (b.4) |
| least squares, no intercept + group, terms (triple), Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.4) |
| least squares, no intercept + group, terms (triple), Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept + group, terms (triple), Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (vif.4) |
| least squares, no intercept + group, terms (triple), comparison | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.001 (t.10) |
| least squares, no intercept + group, terms (triple), comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares, no intercept + group, terms (triple), comparison, Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.5) |
| least squares, no intercept + group, terms (triple), comparison, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept + group, terms (triple), comparison, constant predictor | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| least squares, no intercept + group, terms (triple), constant predictor | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept, Age near 1e9 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, no intercept, Y near 1e9 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept, comparison | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (p.4) |
| least squares, no intercept, comparison, Age near 1e9 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.4) |
| least squares, no intercept, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_p) |
| least squares, no intercept, comparison, Y near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept, comparison, constant predictor | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept, constant predictor | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept, interactions | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept, interactions, comparison | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.4) |
| least squares, no intercept, interactions, comparison, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_f) |
| least squares, no intercept, interactions, comparison, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, no intercept, interactions, constant predictor | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (p_f) |
| least squares, no intercept, terms (power) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, no intercept, terms (power), Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (b.1) |
| least squares, no intercept, terms (power), Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, no intercept, terms (power), comparison | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_p) |
| least squares, no intercept, terms (power), comparison, constant predictor | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, no intercept, terms (power), constant predictor | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (t.1) |
| least squares, no intercept, terms (triple) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.001 (t.8) |
| least squares, no intercept, terms (triple), Dose = Age + Weight | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.6) |
| least squares, no intercept, terms (triple), Y near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.5) |
| least squares, no intercept, terms (triple), comparison | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_f) |
| least squares, no intercept, terms (triple), comparison, Age × 1e-8 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, no intercept, terms (triple), comparison, Y near 1e9 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_p) |
| least squares, no intercept, terms (triple), constant predictor | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (t.2) |
| least squares, terms (power) | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (t.6) |
| least squares, terms (power), Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, terms (power), Dose = Age + Weight | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, terms (power), Y near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.2) |
| least squares, terms (power), comparison | 33 | 33 | 0 | 0 | 0 | 100.000% | 0.001 (ci_hi.1) |
| least squares, terms (power), comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, terms (power), comparison, Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| least squares, terms (power), comparison, constant predictor | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| least squares, terms (power), constant predictor | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.1) |
| least squares, terms (triple) | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo.4) |
| least squares, terms (triple), Age × 1e-8 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.001 (b.2) |
| least squares, terms (triple), comparison | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.005 (ci_lo.3) |
| least squares, terms (triple), comparison, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.1) |
| least squares, terms (triple), comparison, Dose = Age + Weight | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (b.4) |
| least squares, terms (triple), comparison, Y near 1e9 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.010 (b.7) |
| least squares, terms (triple), comparison, constant predictor | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| least squares, terms (triple), constant predictor | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.3) |
| negative binomial | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (lr_chi2) |
| negative binomial + group | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (lr_pois_chi2) |
| negative binomial + group, Age near 1e9 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| negative binomial + group, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.1) |
| negative binomial + group, comparison | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.4) |
| negative binomial + group, comparison, Age near 1e9 | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial + group, comparison, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial + group, constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| negative binomial + group, interactions | 14 | 13 | 1 | 0 | 0 | 100.000% | 0.000 (ci_hi.13) |
| negative binomial + group, interactions, comparison | 12 | 9 | 3 | 0 | 0 | 100.000% | 0.000 (ci_lo.1) |
| negative binomial + group, interactions, comparison, Age × 1e-8 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.5) |
| negative binomial + group, interactions, comparison, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial + group, interactions, constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| negative binomial + group, terms (power) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (t.2) |
| negative binomial + group, terms (power), Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| negative binomial + group, terms (power), Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial + group, terms (power), comparison | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial + group, terms (power), comparison, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial + group, terms (power), comparison, constant predictor | 5 | 0 | 5 | 0 | 0 | 100.000% | - |
| negative binomial + group, terms (power), constant predictor | 3 | 0 | 3 | 0 | 0 | 100.000% | - |
| negative binomial + group, terms (triple) | 17 | 16 | 1 | 0 | 0 | 100.000% | 0.000 (t.3) |
| negative binomial + group, terms (triple), Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (lr_pois_p) |
| negative binomial + group, terms (triple), comparison | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial + group, terms (triple), comparison, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial + group, terms (triple), comparison, constant predictor | 4 | 0 | 4 | 0 | 0 | 100.000% | - |
| negative binomial, Age near 1e9 | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.1) |
| negative binomial, comparison | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| negative binomial, comparison, Age near 1e9 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial, comparison, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial, constant predictor | 4 | 0 | 4 | 0 | 0 | 100.000% | - |
| negative binomial, interactions | 31 | 31 | 0 | 0 | 0 | 100.000% | 0.000 (lr_chi2) |
| negative binomial, interactions, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| negative binomial, interactions, comparison | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (lr_pois_chi2) |
| negative binomial, interactions, comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial, interactions, comparison, constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| negative binomial, interactions, constant predictor | 8 | 0 | 8 | 0 | 0 | 100.000% | - |
| negative binomial, no intercept | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| negative binomial, no intercept + group | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| negative binomial, no intercept + group, Age near 1e9 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (lr_pois_p) |
| negative binomial, no intercept + group, comparison | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial, no intercept + group, comparison, Age near 1e9 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| negative binomial, no intercept + group, comparison, constant predictor | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (lr_pois_p) |
| negative binomial, no intercept + group, constant predictor | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.1) |
| negative binomial, no intercept + group, interactions | 12 | 11 | 1 | 0 | 0 | 100.000% | 0.139 (lr_pois_chi2) |
| negative binomial, no intercept + group, interactions, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (t.3) |
| negative binomial, no intercept + group, interactions, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial, no intercept + group, interactions, comparison | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial, no intercept + group, interactions, comparison, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial, no intercept + group, interactions, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial, no intercept + group, terms (power) | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (p.5) |
| negative binomial, no intercept + group, terms (power), comparison | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial, no intercept + group, terms (power), comparison, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| negative binomial, no intercept + group, terms (power), comparison, constant predictor | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial, no intercept + group, terms (power), constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial, no intercept + group, terms (triple) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.8) |
| negative binomial, no intercept + group, terms (triple), Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| negative binomial, no intercept + group, terms (triple), comparison | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial, no intercept + group, terms (triple), comparison, constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| negative binomial, no intercept + group, terms (triple), constant predictor | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| negative binomial, no intercept, Age near 1e9 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (lr_pois_p) |
| negative binomial, no intercept, Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (lr_pois_p) |
| negative binomial, no intercept, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial, no intercept, comparison | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial, no intercept, comparison, Age near 1e9 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial, no intercept, comparison, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial, no intercept, constant predictor | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| negative binomial, no intercept, interactions | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| negative binomial, no intercept, interactions, Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (t.2) |
| negative binomial, no intercept, interactions, comparison | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial, no intercept, terms (power) | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (t.4) |
| negative binomial, no intercept, terms (power), Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial, no intercept, terms (power), comparison | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (p.5) |
| negative binomial, no intercept, terms (power), comparison, constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial, no intercept, terms (triple) | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (t.5) |
| negative binomial, no intercept, terms (triple), Age × 1e-8 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (lr_pois_p) |
| negative binomial, no intercept, terms (triple), Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial, no intercept, terms (triple), comparison | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial, no intercept, terms (triple), comparison, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial, no intercept, terms (triple), comparison, constant predictor | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.000 (lr_pois_p) |
| negative binomial, no intercept, terms (triple), constant predictor | 2 | 1 | 1 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| negative binomial, terms (power) | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| negative binomial, terms (power), Age × 1e-8 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (lr_pois_p) |
| negative binomial, terms (power), comparison | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial, terms (triple) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (lr_chi2) |
| negative binomial, terms (triple), Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial, terms (triple), comparison | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (cmp_chi2) |
| negative binomial, terms (triple), comparison, Dose = Age + Weight | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| negative binomial, terms (triple), constant predictor | 1 | 0 | 1 | 0 | 0 | 100.000% | - |

By data shape: collinear 266 (100.000%); extreme 310 (100.000%); heavy 324 (100.000%); missing 327 (100.000%); normal 269 (100.000%); skewed 300 (100.000%); ties 270 (100.000%); tiny 290 (100.000%)

### multiple_logistic (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| effect 0 | 103 | 103 | 0 | 0 | 0 | 100.000% | 0.000 (g2) |
| effect 0 + group | 111 | 111 | 0 | 0 | 0 | 100.000% | 0.000 (z.2) |
| effect 0 + group, interactions | 115 | 102 | 13 | 0 | 0 | 100.000% | 0.000 (b.5) |
| effect 0, interactions | 127 | 127 | 0 | 0 | 0 | 100.000% | 0.000 (b.3) |
| effect 0.5 | 133 | 133 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi.1) |
| effect 0.5 + group | 110 | 110 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| effect 0.5 + group, interactions | 101 | 92 | 9 | 0 | 0 | 100.000% | 0.000 (b.10) |
| effect 0.5, interactions | 90 | 90 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.2) |
| effect 1 | 101 | 101 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| effect 1 + group | 117 | 117 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.5) |
| effect 1 + group, interactions | 102 | 85 | 17 | 0 | 0 | 100.000% | 0.000 (z.7) |
| effect 1, interactions | 109 | 107 | 2 | 0 | 0 | 100.000% | 0.000 (ci_lo.2) |
| effect 2 | 134 | 134 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.3) |
| effect 2 + group | 118 | 117 | 1 | 0 | 0 | 100.000% | 0.000 (p.1) |
| effect 2 + group, interactions | 89 | 74 | 15 | 0 | 0 | 100.000% | 0.000 (b.1) |
| effect 2, interactions | 107 | 107 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.2) |

By data shape: extreme 293 (100.000%); normal 305 (100.000%); rare 307 (100.000%); separation 276 (100.000%); ties 279 (100.000%); tiny 307 (100.000%)

### multiple_t (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| mann_whitney, bonferroni | 31 | 31 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 9) |
| mann_whitney, fdr_bh | 48 | 48 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 7) |
| mann_whitney, fdr_bky | 40 | 40 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 7) |
| mann_whitney, fdr_by | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 12) |
| mann_whitney, hochberg | 32 | 32 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 11) |
| mann_whitney, holm_sidak | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 4) |
| mann_whitney, none | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 5) |
| mann_whitney, sidak | 48 | 48 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 1) |
| paired, bonferroni | 60 | 60 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 28) |
| paired, fdr_bh | 77 | 77 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 4) |
| paired, fdr_bky | 80 | 80 | 0 | 0 | 0 | 100.000% | 0.014 (p_adj.Gene 5) |
| paired, fdr_by | 76 | 76 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 16) |
| paired, hochberg | 92 | 92 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 19) |
| paired, holm_sidak | 78 | 78 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 25) |
| paired, none | 87 | 87 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 2) |
| paired, sidak | 66 | 66 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 15) |
| pooled, bonferroni | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 26) |
| pooled, fdr_bh | 45 | 45 | 0 | 0 | 0 | 100.000% | 0.001 (p.Gene 26) |
| pooled, fdr_bky | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.271 (p_adj.Gene 21) |
| pooled, fdr_by | 33 | 33 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 11) |
| pooled, hochberg | 38 | 38 | 0 | 0 | 0 | 100.000% | 0.001 (p.Gene 4) |
| pooled, holm_sidak | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.001 (p.Gene 16) |
| pooled, none | 44 | 44 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.Gene 5) |
| pooled, sidak | 41 | 41 | 0 | 0 | 0 | 100.000% | 0.026 (p_adj.Gene 3) |
| student, bonferroni | 38 | 38 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 19) |
| student, fdr_bh | 38 | 37 | 1 | 0 | 0 | 100.000% | 0.000 (p.Gene 11) |
| student, fdr_bky | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.671 (p_adj.Gene 14) |
| student, fdr_by | 39 | 39 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 11) |
| student, hochberg | 33 | 33 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 16) |
| student, holm_sidak | 45 | 45 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 19) |
| student, none | 32 | 32 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 23) |
| student, sidak | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 9) |
| welch, bonferroni | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 2) |
| welch, fdr_bh | 39 | 39 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 8) |
| welch, fdr_bky | 47 | 47 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 7) |
| welch, fdr_by | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 13) |
| welch, hochberg | 31 | 31 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 2) |
| welch, holm_sidak | 38 | 38 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 4) |
| welch, none | 44 | 44 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.Gene 8) |
| welch, sidak | 35 | 35 | 0 | 0 | 0 | 100.000% | 0.000 (p.Gene 17) |

By data shape: constant 192 (100.000%); extreme 215 (100.000%); heavy 189 (100.000%); missing 193 (100.000%); normal 197 (100.000%); skewed 190 (100.000%); ties 192 (100.000%); tiny 190 (100.000%); unbalanced 209 (100.000%)

### nested_anova (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 3 groups, keep | 228 | 228 | 0 | 0 | 0 | 100.000% | 0.190 (lrt_p) |
| 3 groups, nobound | 242 | 242 | 0 | 0 | 0 | 100.000% | 0.000 (var_units) |
| 3 groups, remove | 226 | 226 | 0 | 0 | 0 | 100.000% | 0.000 (var_units) |
| 4 groups, keep | 265 | 265 | 0 | 0 | 0 | 100.000% | 0.380 (lrt_p) |
| 4 groups, nobound | 253 | 253 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| 4 groups, remove | 259 | 259 | 0 | 0 | 0 | 100.000% | 0.000 (var_units) |

By data shape: extreme 182 (100.000%); heavy 172 (100.000%); missing 187 (100.000%); no_within 176 (100.000%); normal 192 (100.000%); ties 189 (100.000%); tiny 197 (100.000%); zero_units 178 (100.000%)

### nested_t (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 2 groups, keep | 477 | 477 | 0 | 0 | 0 | 100.000% | 0.269 (lrt_p) |
| 2 groups, nobound | 479 | 476 | 3 | 0 | 0 | 100.000% | 0.000 (var_units) |
| 2 groups, remove | 517 | 517 | 0 | 0 | 0 | 100.000% | 0.000 (var_within) |

By data shape: extreme 196 (100.000%); heavy 165 (100.000%); missing 166 (100.000%); no_within 182 (100.000%); normal 185 (100.000%); ties 182 (100.000%); tiny 190 (100.000%); zero_units 207 (100.000%)

### nonlin (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 4pl, profile CI | 104 | 104 | 0 | 0 | 0 | 100.000% | 0.085 (b_Bottom.B) |
| 4pl, profile CI, HillSlope = 1 | 53 | 53 | 0 | 0 | 0 | 100.000% | 0.016 (b_Bottom.B) |
| 4pl, profile CI, HillSlope shared | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.018 (b_Bottom.A) |
| 4pl, profile CI, means | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_LogEC50.A) |
| 4pl, profile CI, means, HillSlope = 1 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_LogEC50.A) |
| 4pl, profile CI, means, HillSlope shared | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.005 (ci_hi_Top.A) |
| 4pl, symmetric CI | 91 | 91 | 0 | 0 | 0 | 100.000% | 0.476 (se_HillSlope.B) |
| 4pl, symmetric CI, HillSlope = 1 | 42 | 42 | 0 | 0 | 0 | 100.000% | 0.009 (se_Bottom.A) |
| 4pl, symmetric CI, HillSlope shared | 51 | 51 | 0 | 0 | 0 | 100.000% | 0.008 (b_Bottom.A) |
| 4pl, symmetric CI, means | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo_Bottom.B) |
| 4pl, symmetric CI, means, HillSlope = 1 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.003 (ci_lo_Bottom.A) |
| 4pl, symmetric CI, means, HillSlope shared | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.004 (b_Bottom.B) |
| decay, profile CI | 76 | 76 | 0 | 0 | 0 | 100.000% | 0.005 (ci_hi_Y0.B) |
| decay, profile CI, 1/Y² | 35 | 34 | 0 | 0 | 1 | 100.000% | 0.036 (se_Y0.A) |
| decay, profile CI, 1/Y², K shared | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.052 (b_Plateau.A) |
| decay, profile CI, 1/Y², Plateau = 10 | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.004 (se_Y0.A) |
| decay, profile CI, K shared | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.006 (b_Plateau.A) |
| decay, profile CI, Plateau = 10 | 35 | 35 | 0 | 0 | 0 | 100.000% | 0.005 (ci_hi_Y0.A) |
| decay, profile CI, means | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_Y0.A) |
| decay, profile CI, means, 1/Y² | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.015 (se_K.A) |
| decay, profile CI, means, 1/Y², K shared | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (b_Plateau.A) |
| decay, profile CI, means, 1/Y², Plateau = 10 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (se_Y0.A) |
| decay, profile CI, means, K shared | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_K.B) |
| decay, profile CI, means, Plateau = 10 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_Y0.B) |
| decay, symmetric CI | 84 | 84 | 0 | 0 | 0 | 100.000% | 0.006 (ci_lo_Plateau.B) |
| decay, symmetric CI, 1/Y² | 31 | 31 | 0 | 0 | 0 | 100.000% | 0.019 (b_Plateau.B) |
| decay, symmetric CI, 1/Y², K shared | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.042 (ci_lo_Plateau.A) |
| decay, symmetric CI, 1/Y², Plateau = 10 | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.034 (se_K.A) |
| decay, symmetric CI, K shared | 39 | 39 | 0 | 0 | 0 | 100.000% | 0.010 (ci_lo_Plateau.A) |
| decay, symmetric CI, Plateau = 10 | 44 | 44 | 0 | 0 | 0 | 100.000% | 0.006 (se_K.A) |
| decay, symmetric CI, means | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo_Plateau.B) |
| decay, symmetric CI, means, 1/Y² | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.072 (ci_lo_Plateau.B) |
| decay, symmetric CI, means, 1/Y², Plateau = 10 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (se_Y0.A) |
| decay, symmetric CI, means, K shared | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo_Plateau.B) |
| decay, symmetric CI, means, Plateau = 10 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.001 (se_K.A) |
| growth, profile CI | 84 | 84 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_K.B) |
| growth, profile CI, 1/Y² | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.001 (se_Y0.A) |
| growth, profile CI, 1/Y², K shared | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (se_Y0.A) |
| growth, profile CI, 1/Y², Y0 = 10 | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.109 (r2.B) |
| growth, profile CI, K shared | 42 | 42 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_K.A) |
| growth, profile CI, Y0 = 10 | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_K.A) |
| growth, profile CI, means | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_Y0.A) |
| growth, profile CI, means, 1/Y² | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (se_Y0.A) |
| growth, profile CI, means, 1/Y², K shared | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.001 (se_Y0.A) |
| growth, profile CI, means, 1/Y², Y0 = 10 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (se_K.A) |
| growth, profile CI, means, K shared | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_Y0.A) |
| growth, profile CI, means, Y0 = 10 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_K.B) |
| growth, symmetric CI | 72 | 72 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo_Y0.A) |
| growth, symmetric CI, 1/Y² | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.001 (se_Y0.B) |
| growth, symmetric CI, 1/Y², K shared | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.006 (r2.A) |
| growth, symmetric CI, 1/Y², Y0 = 10 | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (r2.A) |
| growth, symmetric CI, K shared | 36 | 36 | 0 | 0 | 0 | 100.000% | 0.001 (r2.A) |
| growth, symmetric CI, Y0 = 10 | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.000 (se_K.A) |
| growth, symmetric CI, means | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo_Y0.A) |
| growth, symmetric CI, means, 1/Y² | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (se_Y0.A) |
| growth, symmetric CI, means, 1/Y², Y0 = 10 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (se_K.A) |
| growth, symmetric CI, means, K shared | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo_Y0.A) |
| growth, symmetric CI, means, Y0 = 10 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (se_K.A) |
| mm, profile CI | 93 | 93 | 0 | 0 | 0 | 100.000% | 0.005 (ci_hi_Vmax.A) |
| mm, profile CI, 1/Y² | 32 | 32 | 0 | 0 | 0 | 100.000% | 0.000 (se_Vmax.B) |
| mm, profile CI, 1/Y², Km = 5 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (se_Vmax.B) |
| mm, profile CI, 1/Y², Km shared | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.001 (se_Vmax.B) |
| mm, profile CI, Km = 5 | 40 | 40 | 0 | 0 | 0 | 100.000% | 0.005 (ci_lo_Vmax.A) |
| mm, profile CI, Km shared | 50 | 50 | 0 | 0 | 0 | 100.000% | 0.005 (ci_lo_Vmax.B) |
| mm, profile CI, means | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_Vmax.B) |
| mm, profile CI, means, 1/Y² | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (se_Vmax.A) |
| mm, profile CI, means, 1/Y², Km = 5 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (se_Vmax.B) |
| mm, profile CI, means, Km = 5 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_Vmax.B) |
| mm, profile CI, means, Km shared | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_Km.A) |
| mm, symmetric CI | 91 | 91 | 0 | 0 | 0 | 100.000% | 0.002 (se_Km.B) |
| mm, symmetric CI, 1/Y² | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.001 (ci_lo_Km.A) |
| mm, symmetric CI, 1/Y², Km = 5 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (se_Vmax.B) |
| mm, symmetric CI, 1/Y², Km shared | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.012 (r2.A) |
| mm, symmetric CI, Km = 5 | 53 | 53 | 0 | 0 | 0 | 100.000% | 0.000 (se_Vmax.B) |
| mm, symmetric CI, Km shared | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.006 (se_Km.A) |
| mm, symmetric CI, means | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (se_Km.A) |
| mm, symmetric CI, means, 1/Y² | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (se_Vmax.B) |
| mm, symmetric CI, means, Km shared | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (se_Km.B) |
| poly2, profile CI | 106 | 106 | 0 | 0 | 0 | 100.000% | 0.005 (ci_lo_B1.A) |
| poly2, profile CI, B1 = 2 | 63 | 63 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_B0.A) |
| poly2, profile CI, B2 shared | 56 | 56 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_B0.A) |
| poly2, profile CI, means | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.004 (ci_lo_B1.A) |
| poly2, profile CI, means, B1 = 2 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.003 (ci_lo_B0.A) |
| poly2, profile CI, means, B2 shared | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.004 (ci_hi_B0.A) |
| poly2, symmetric CI | 114 | 114 | 0 | 0 | 0 | 100.000% | 0.010 (se_B1.A) |
| poly2, symmetric CI, B1 = 2 | 55 | 55 | 0 | 0 | 0 | 100.000% | 0.000 (b_B2.A) |
| poly2, symmetric CI, B2 shared | 53 | 53 | 0 | 0 | 0 | 100.000% | 0.004 (b_B1.B) |
| poly2, symmetric CI, means | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi_B1.A) |
| poly2, symmetric CI, means, B1 = 2 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo_B2.B) |
| poly2, symmetric CI, means, B2 shared | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (se_B1.A) |

By data shape: heavy 374 (100.000%); missing 414 (100.000%); normal 422 (100.000%); replicates 387 (100.000%); ties 376 (100.000%); tiny 383 (100.000%)

### normality (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| lognormal | 121 | 121 | 0 | 0 | 0 | 100.000% | 0.003 (log_ad_p.B) |
| lognormal + likelihood | 117 | 117 | 0 | 0 | 0 | 100.000% | 0.004 (prob_normal.A) |
| lognormal + likelihood, some tests | 60 | 60 | 0 | 0 | 0 | 100.000% | 0.001 (log_ad_p.C) |
| lognormal, some tests | 66 | 66 | 0 | 0 | 0 | 100.000% | 0.001 (log_sw_p.B) |
| normal | 375 | 375 | 0 | 0 | 0 | 100.000% | 0.013 (dagostino_p.A) |
| normal + likelihood | 417 | 417 | 0 | 0 | 0 | 100.000% | 0.005 (prob_lognormal.B) |
| normal + likelihood, some tests | 168 | 168 | 0 | 0 | 0 | 100.000% | 0.005 (dagostino_p.B) |
| normal + lognormal | 293 | 293 | 0 | 0 | 0 | 100.000% | 0.003 (log_dagostino_p.A) |
| normal + lognormal + likelihood | 270 | 270 | 0 | 0 | 0 | 100.000% | 0.004 (sw_p.C) |
| normal + lognormal + likelihood, some tests | 126 | 126 | 0 | 0 | 0 | 100.000% | 0.002 (sw_p.B) |
| normal + lognormal, some tests | 167 | 167 | 0 | 0 | 0 | 100.000% | 0.003 (sw_p.B) |
| normal, some tests | 176 | 176 | 0 | 0 | 0 | 100.000% | 0.002 (ad_p.A) |

By data shape: constant 226 (100.000%); extreme 234 (100.000%); heavy 245 (100.000%); missing 222 (100.000%); normal 232 (100.000%); signs 251 (100.000%); skewed 238 (100.000%); ties 219 (100.000%); tiny 243 (100.000%); unbalanced 246 (100.000%)

### normalize (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| column, 0% first, 100% largest | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, 0% first, 100% last | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, 0% first, 100% mean | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| column, 0% first, 100% sum | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| column, 0% first, 100% value | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, 0% smallest, 100% largest | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, 0% smallest, 100% last | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, 0% smallest, 100% mean | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| column, 0% smallest, 100% sum | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| column, 0% smallest, 100% value | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, 0% value, 100% largest | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, 0% value, 100% last | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, 0% value, 100% mean | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, 0% value, 100% sum | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| column, 0% value, 100% value | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_cv, 0% value, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, mean_cv, 0% value, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.8) |
| column, mean_cv_n, 0% smallest, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_cv_n, 0% value, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_cv_n, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, mean_pm, 0% smallest, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, mean_pm, 0% smallest, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.6) |
| column, mean_pm, 0% smallest, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, mean_pm, 0% value, 100% value | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_sd, 0% first, 100% largest | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_sd, 0% smallest, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, mean_sd, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, mean_sd, 0% value, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, mean_sd_n, 0% smallest, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, mean_sd_n, 0% smallest, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_sd_n, 0% smallest, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| column, mean_sd_n, 0% value, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_sem, 0% smallest, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_sem, 0% smallest, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, mean_sem, 0% value, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_sem_n, 0% smallest, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| column, mean_ul, 0% first, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| column, mean_ul, 0% value, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (hundred.0) |
| grouped, 0% first, 100% largest | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, 0% first, 100% last | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, 0% first, 100% mean | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, 0% first, 100% sum | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| grouped, 0% first, 100% value | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, 0% smallest, 100% largest | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, 0% smallest, 100% last | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, 0% smallest, 100% mean | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, 0% smallest, 100% sum | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| grouped, 0% smallest, 100% value | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, 0% value, 100% largest | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, 0% value, 100% last | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, 0% value, 100% mean | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, 0% value, 100% sum | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, 0% value, 100% value | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, mean_cv, 0% first, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, mean_cv, 0% first, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, mean_cv, 0% first, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, mean_cv, 0% first, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, mean_cv, 0% first, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, mean_cv, 0% smallest, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, mean_cv_n, 0% first, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, mean_cv_n, 0% smallest, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, mean_cv_n, 0% value, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, mean_pm, 0% first, 100% sum | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| grouped, mean_pm, 0% smallest, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| grouped, mean_pm, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.1) |
| grouped, mean_sd, 0% first, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, mean_sd, 0% value, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, mean_sd_n, 0% first, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, mean_sd_n, 0% smallest, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, mean_sd_n, 0% smallest, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, mean_sd_n, 0% value, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, mean_sem, 0% first, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, mean_sem, 0% first, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, mean_sem, 0% smallest, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, mean_sem_n, 0% smallest, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, mean_sem_n, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, mean_ul, 0% smallest, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, replicates, 0% first, 100% largest | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, replicates, 0% first, 100% last | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, replicates, 0% first, 100% mean | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.5) |
| grouped, replicates, 0% first, 100% sum | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.10) |
| grouped, replicates, 0% first, 100% value | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, replicates, 0% smallest, 100% largest | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, replicates, 0% smallest, 100% last | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, replicates, 0% smallest, 100% mean | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.0) |
| grouped, replicates, 0% smallest, 100% sum | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| grouped, replicates, 0% smallest, 100% value | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, replicates, 0% value, 100% largest | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, replicates, 0% value, 100% last | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| grouped, replicates, 0% value, 100% mean | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| grouped, replicates, 0% value, 100% sum | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| grouped, replicates, 0% value, 100% value | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, 0% first, 100% largest | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, 0% first, 100% last | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, 0% first, 100% mean | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, 0% first, 100% sum | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, 0% first, 100% value | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, 0% smallest, 100% largest | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, 0% smallest, 100% last | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, 0% smallest, 100% mean | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| xy, 0% smallest, 100% sum | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| xy, 0% smallest, 100% value | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, 0% value, 100% largest | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, 0% value, 100% last | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, 0% value, 100% mean | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| xy, 0% value, 100% sum | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| xy, 0% value, 100% value | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_cv, 0% smallest, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_cv, 0% smallest, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, mean_cv, 0% smallest, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_cv, 0% value, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_cv, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_cv_n, 0% first, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_cv_n, 0% first, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_cv_n, 0% smallest, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, mean_cv_n, 0% smallest, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_cv_n, 0% value, 100% mean | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_pm, 0% smallest, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.3) |
| xy, mean_pm, 0% value, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_pm, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_pm, 0% value, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| xy, mean_pm, 0% value, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_sd, 0% first, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_sd, 0% smallest, 100% largest | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_sd, 0% smallest, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_sd, 0% value, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_sd, 0% value, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_sd_n, 0% first, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_sd_n, 0% first, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_sd_n, 0% first, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_sd_n, 0% smallest, 100% largest | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_sd_n, 0% smallest, 100% sum | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| xy, mean_sd_n, 0% value, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_sd_n, 0% value, 100% value | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_sem, 0% first, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_sem, 0% smallest, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_sem, 0% smallest, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_sem, 0% smallest, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| xy, mean_sem, 0% smallest, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_sem, 0% value, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_sem, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_sem_n, 0% smallest, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_sem_n, 0% smallest, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_sem_n, 0% value, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_sem_n, 0% value, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_sem_n, 0% value, 100% sum | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, mean_sem_n, 0% value, 100% value | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_ul, 0% first, 100% largest | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_ul, 0% first, 100% last | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_ul, 0% first, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, mean_ul, 0% smallest, 100% mean | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, mean_ul, 0% smallest, 100% sum | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_ul, 0% value, 100% largest | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, mean_ul, 0% value, 100% value | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, replicates, 0% first, 100% largest | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.2) |
| xy, replicates, 0% first, 100% last | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, replicates, 0% first, 100% mean | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.2) |
| xy, replicates, 0% first, 100% sum | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| xy, replicates, 0% first, 100% value | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, replicates, 0% smallest, 100% largest | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, replicates, 0% smallest, 100% last | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.2) |
| xy, replicates, 0% smallest, 100% mean | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| xy, replicates, 0% smallest, 100% sum | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| xy, replicates, 0% smallest, 100% value | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (zero.1) |
| xy, replicates, 0% value, 100% largest | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |
| xy, replicates, 0% value, 100% last | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (zero.0) |
| xy, replicates, 0% value, 100% mean | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.0) |
| xy, replicates, 0% value, 100% sum | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (hundred.1) |
| xy, replicates, 0% value, 100% value | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (zero.2) |

By data shape: extreme 105 (100.000%); missing 98 (100.000%); normal 101 (100.000%); replicates 98 (100.000%); signs 100 (100.000%); summary 106 (100.000%); ties 100 (100.000%); tiny 82 (100.000%); unit 94 (100.000%)

### one_sample (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| Wilcoxon | 411 | 411 | 0 | 0 | 0 | 100.000% | 0.333 (p.A) |
| Wilcoxon (Pratt) | 418 | 418 | 0 | 0 | 0 | 100.000% | 0.001 (p.A) |
| t | 763 | 763 | 0 | 0 | 0 | 100.000% | 0.000 (p.A) |
| t on logarithms | 765 | 765 | 0 | 0 | 0 | 100.000% | 0.000 (p.B) |

By data shape: constant 206 (100.000%); dataset 1 (100.000%); extreme 255 (100.000%); heavy 250 (100.000%); missing 244 (100.000%); normal 206 (100.000%); signs 246 (100.000%); skewed 246 (100.000%); ties 255 (100.000%); tiny 222 (100.000%); unbalanced 226 (100.000%)

### outliers (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| grubbs | 399 | 399 | 0 | 0 | 0 | 100.000% | 0.000 (gcrit.0) |
| iterative | 398 | 398 | 0 | 0 | 0 | 100.000% | 0.000 (outsum.1) |
| rout | 381 | 381 | 0 | 0 | 0 | 100.000% | 0.000 (pmin.0) |

By data shape: extreme 197 (100.000%); normal 219 (100.000%); one 182 (100.000%); ties 203 (100.000%); tiny 187 (100.000%); two 190 (100.000%)

### partial_corr (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| pearson (collinear, 1 ctrl) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| pearson (collinear, 2 ctrl) | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| pearson (collinear, 3 ctrl) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| pearson (collinear, auto ctrl) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| pearson (confounded, 1 ctrl) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| pearson (confounded, 2 ctrl) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| pearson (confounded, 3 ctrl) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| pearson (confounded, auto ctrl) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| pearson (constant_z, 1 ctrl) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| pearson (constant_z, 2 ctrl) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| pearson (constant_z, 3 ctrl) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (p_simple) |
| pearson (constant_z, auto ctrl) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| pearson (explained, 1 ctrl) | 20 | 0 | 20 | 0 | 0 | 100.000% | - |
| pearson (explained, 2 ctrl) | 25 | 0 | 25 | 0 | 0 | 100.000% | - |
| pearson (explained, 3 ctrl) | 27 | 0 | 27 | 0 | 0 | 100.000% | - |
| pearson (explained, auto ctrl) | 24 | 0 | 24 | 0 | 0 | 100.000% | - |
| pearson (missing, 1 ctrl) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| pearson (missing, 2 ctrl) | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| pearson (missing, 3 ctrl) | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_hi) |
| pearson (missing, auto ctrl) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| pearson (normal, 1 ctrl) | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| pearson (normal, 2 ctrl) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| pearson (normal, 3 ctrl) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| pearson (normal, auto ctrl) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| pearson (offset, 1 ctrl) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| pearson (offset, 2 ctrl) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| pearson (offset, 3 ctrl) | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| pearson (offset, auto ctrl) | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| pearson (skewed, 1 ctrl) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (p_simple) |
| pearson (skewed, 2 ctrl) | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| pearson (skewed, 3 ctrl) | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_hi) |
| pearson (skewed, auto ctrl) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| pearson (small, 1 ctrl) | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| pearson (small, 2 ctrl) | 27 | 18 | 9 | 0 | 0 | 100.000% | 0.000 (ci_simple_hi) |
| pearson (small, 3 ctrl) | 24 | 11 | 13 | 0 | 0 | 100.000% | 0.000 (p) |
| pearson (small, auto ctrl) | 21 | 17 | 4 | 0 | 0 | 100.000% | 0.002 (ci_simple_lo) |
| pearson (ties, 1 ctrl) | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| pearson (ties, 2 ctrl) | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| pearson (ties, 3 ctrl) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| pearson (ties, auto ctrl) | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| spearman (collinear, 1 ctrl) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| spearman (collinear, 2 ctrl) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| spearman (collinear, 3 ctrl) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| spearman (collinear, auto ctrl) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_hi) |
| spearman (confounded, 1 ctrl) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| spearman (confounded, 2 ctrl) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| spearman (confounded, 3 ctrl) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| spearman (confounded, auto ctrl) | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| spearman (constant_z, 1 ctrl) | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| spearman (constant_z, 2 ctrl) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| spearman (constant_z, 3 ctrl) | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| spearman (constant_z, auto ctrl) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| spearman (explained, 1 ctrl) | 29 | 0 | 29 | 0 | 0 | 100.000% | - |
| spearman (explained, 2 ctrl) | 18 | 0 | 18 | 0 | 0 | 100.000% | - |
| spearman (explained, 3 ctrl) | 25 | 0 | 25 | 0 | 0 | 100.000% | - |
| spearman (explained, auto ctrl) | 27 | 0 | 27 | 0 | 0 | 100.000% | - |
| spearman (missing, 1 ctrl) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_hi) |
| spearman (missing, 2 ctrl) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_hi) |
| spearman (missing, 3 ctrl) | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| spearman (missing, auto ctrl) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| spearman (normal, 1 ctrl) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| spearman (normal, 2 ctrl) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_hi) |
| spearman (normal, 3 ctrl) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| spearman (normal, auto ctrl) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (p_simple) |
| spearman (offset, 1 ctrl) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| spearman (offset, 2 ctrl) | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_hi) |
| spearman (offset, 3 ctrl) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| spearman (offset, auto ctrl) | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| spearman (skewed, 1 ctrl) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| spearman (skewed, 2 ctrl) | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| spearman (skewed, 3 ctrl) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| spearman (skewed, auto ctrl) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| spearman (small, 1 ctrl) | 23 | 21 | 2 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| spearman (small, 2 ctrl) | 21 | 17 | 4 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| spearman (small, 3 ctrl) | 23 | 12 | 11 | 0 | 0 | 100.000% | 0.000 (t) |
| spearman (small, auto ctrl) | 26 | 18 | 8 | 0 | 0 | 100.000% | 0.000 (ci_simple_lo) |
| spearman (ties, 1 ctrl) | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |
| spearman (ties, 2 ctrl) | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo) |
| spearman (ties, 3 ctrl) | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (ci_simple_hi) |
| spearman (ties, auto ctrl) | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (ci_hi) |

By data shape: collinear 166 (100.000%); confounded 165 (100.000%); constant_z 168 (100.000%); explained 195 (100.000%); missing 165 (100.000%); normal 174 (100.000%); offset 171 (100.000%); skewed 176 (100.000%); small 192 (100.000%); ties 195 (100.000%)

### passing_bablok (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 90% CI, 1 set(s) | 310 | 287 | 23 | 0 | 0 | 100.000% | 0.000 (intercept.A) |
| 90% CI, 2 set(s) | 169 | 155 | 14 | 0 | 0 | 100.000% | 0.000 (ci_intercept_hi.B) |
| 95% CI, 1 set(s) | 325 | 289 | 36 | 0 | 0 | 100.000% | 0.000 (intercept.A) |
| 95% CI, 2 set(s) | 184 | 174 | 10 | 0 | 0 | 100.000% | 0.000 (intercept.B) |
| 99% CI, 1 set(s) | 305 | 280 | 25 | 0 | 0 | 100.000% | 0.000 (intercept.A) |
| 99% CI, 2 set(s) | 180 | 163 | 17 | 0 | 0 | 100.000% | 0.000 (x_intercept.A) |

By data shape: bias 109 (100.000%); close 107 (100.000%); constant 125 (100.000%); curved 133 (100.000%); large 129 (100.000%); missing 117 (100.000%); negative 138 (100.000%); offset 138 (100.000%); outlier 111 (100.000%); replicates 116 (100.000%); ties 120 (100.000%); tiny 130 (100.000%)

### pca (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| center, fixed | 182 | 177 | 5 | 0 | 0 | 100.000% | 0.029 (prop.4) |
| center, kaiser | 165 | 161 | 4 | 0 | 0 | 100.000% | 0.167 (vec.2.4) |
| center, parallel | 181 | 180 | 1 | 0 | 0 | 100.000% | 0.008 (vec.5.6) |
| center, threshold | 180 | 174 | 6 | 0 | 0 | 100.000% | 0.008 (vec.3.4) |
| center, variance | 189 | 183 | 6 | 0 | 0 | 100.000% | 0.058 (score2.19) |
| standardize, fixed | 173 | 166 | 7 | 0 | 0 | 100.000% | 0.001 (vec.4.6) |
| standardize, kaiser | 183 | 179 | 4 | 0 | 0 | 100.000% | 0.000 (vec.1.5) |
| standardize, parallel | 187 | 182 | 5 | 0 | 0 | 100.000% | 0.000 (score1.63) |
| standardize, threshold | 165 | 161 | 4 | 0 | 0 | 100.000% | 0.001 (score1.67) |
| standardize, variance | 162 | 158 | 4 | 0 | 0 | 100.000% | 0.002 (vec.3.4) |

By data shape: constant 198 (100.000%); extreme 243 (100.000%); heavy 220 (100.000%); missing 214 (100.000%); normal 225 (100.000%); skewed 224 (100.000%); ties 214 (100.000%); tiny 229 (100.000%)

### plot_function (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| Exponential decay, one phase, d1 | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.20) |
| Exponential decay, one phase, d1 (family) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| Exponential decay, one phase, d2 | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| Exponential decay, one phase, d2 (family) | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| Exponential decay, one phase, integral | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| Exponential decay, one phase, integral (family) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| Exponential decay, one phase, none | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.11) |
| Exponential decay, one phase, none (family) | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| Gaussian peak, d1 | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.12) |
| Gaussian peak, d1 (family) | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| Gaussian peak, d2 | 31 | 31 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| Gaussian peak, d2 (family) | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.20) |
| Gaussian peak, integral | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.15) |
| Gaussian peak, integral (family) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| Gaussian peak, none | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.10) |
| Gaussian peak, none (family) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.10) |
| Lorentzian peak, d1 | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| Lorentzian peak, d1 (family) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| Lorentzian peak, d2 | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| Lorentzian peak, d2 (family) | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| Lorentzian peak, integral | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| Lorentzian peak, integral (family) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| Lorentzian peak, none | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.12) |
| Lorentzian peak, none (family) | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| Michaelis-Menten, d1 | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| Michaelis-Menten, d1 (family) | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| Michaelis-Menten, d2 | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| Michaelis-Menten, d2 (family) | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| Michaelis-Menten, integral | 33 | 33 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| Michaelis-Menten, integral (family) | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| Michaelis-Menten, none | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| Michaelis-Menten, none (family) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| Polynomial, degree 2, d1 | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| Polynomial, degree 2, d1 (family) | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| Polynomial, degree 2, d2 | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| Polynomial, degree 2, d2 (family) | 34 | 34 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| Polynomial, degree 2, integral | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| Polynomial, degree 2, integral (family) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| Polynomial, degree 2, none | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| Polynomial, degree 2, none (family) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| Sine wave, d1 | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.10) |
| Sine wave, d1 (family) | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.10) |
| Sine wave, d2 | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| Sine wave, d2 (family) | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.14) |
| Sine wave, integral | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.18) |
| Sine wave, integral (family) | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.11) |
| Sine wave, none | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| Sine wave, none (family) | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.11) |
| custom, d1 | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| custom, d1 (family) | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| custom, d2 | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| custom, d2 (family) | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.19) |
| custom, integral | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| custom, integral (family) | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| custom, none | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| custom, none (family) | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |

By data shape: negative 399 (100.000%); normal 392 (100.000%); wide 387 (100.000%)

### prune (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| average every 2 | 87 | 87 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| average every 3 | 112 | 112 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| average every 4 | 83 | 83 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| range (both) | 72 | 72 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| range (max) | 73 | 73 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| range (min) | 87 | 87 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| range (none) | 75 | 75 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.10) |

By data shape: duplicates 95 (100.000%); extreme 96 (100.000%); missing 95 (100.000%); normal 111 (100.000%); replicates 94 (100.000%); unsorted 98 (100.000%)

### pstack (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| bonferroni | 105 | 105 | 0 | 0 | 0 | 100.000% | 0.000 (discoveries) |
| fdr_bh | 138 | 138 | 0 | 0 | 0 | 100.000% | 0.000 (adj.38) |
| fdr_bky | 115 | 115 | 0 | 0 | 0 | 100.000% | 0.000 (adj.28) |
| fdr_by | 124 | 124 | 0 | 0 | 0 | 100.000% | 0.000 (adj.12) |
| hochberg | 95 | 95 | 0 | 0 | 0 | 100.000% | 0.000 (discoveries) |
| holm | 108 | 108 | 0 | 0 | 0 | 100.000% | 0.000 (discoveries) |
| holm_sidak | 101 | 101 | 0 | 0 | 0 | 100.000% | 0.000 (adj.3) |
| sidak | 98 | 98 | 0 | 0 | 0 | 100.000% | 0.000 (adj.3) |

By data shape: mixed 212 (100.000%); null 218 (100.000%); strong 229 (100.000%); ties 225 (100.000%)

### roc (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| score CI, exact intervals | 435 | 435 | 0 | 0 | 0 | 100.000% | 0.991 (youden_cutoff) |
| score CI, wilson intervals | 477 | 477 | 0 | 0 | 0 | 100.000% | 0.997 (youden_cutoff) |
| wald CI, exact intervals | 423 | 423 | 0 | 0 | 0 | 100.000% | 0.996 (youden_cutoff) |
| wald CI, wilson intervals | 432 | 432 | 0 | 0 | 0 | 100.000% | 0.994 (youden_cutoff) |

By data shape: constant 178 (100.000%); extreme 175 (100.000%); heavy 181 (100.000%); missing 188 (100.000%); normal 187 (100.000%); signs 177 (100.000%); skewed 161 (100.000%); ties 177 (100.000%); tiny 172 (100.000%); unbalanced 171 (100.000%)

### roc_compare (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| paired, 2 markers, auto, bonferroni | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.1) |
| paired, 2 markers, auto, fdr_bh | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.1) |
| paired, 2 markers, auto, holm | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (auc_ci_lo.1) |
| paired, 2 markers, auto, holm_sidak | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| paired, 2 markers, auto, none | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.1) |
| paired, 2 markers, higher, bonferroni | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.1) |
| paired, 2 markers, higher, fdr_bh | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.1) |
| paired, 2 markers, higher, holm | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_lo.1) |
| paired, 2 markers, higher, holm_sidak | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.1) |
| paired, 2 markers, higher, none | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_lo.1) |
| paired, 2 markers, lower, bonferroni | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.1) |
| paired, 2 markers, lower, fdr_bh | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| paired, 2 markers, lower, holm | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.1) |
| paired, 2 markers, lower, holm_sidak | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.1) |
| paired, 2 markers, lower, none | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| paired, 3 markers, auto, bonferroni | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.3) |
| paired, 3 markers, auto, fdr_bh | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.2) |
| paired, 3 markers, auto, holm | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.2) |
| paired, 3 markers, auto, holm_sidak | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.1) |
| paired, 3 markers, auto, none | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.2) |
| paired, 3 markers, higher, bonferroni | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| paired, 3 markers, higher, fdr_bh | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.2) |
| paired, 3 markers, higher, holm | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.2) |
| paired, 3 markers, higher, holm_sidak | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| paired, 3 markers, higher, none | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.2) |
| paired, 3 markers, lower, bonferroni | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.2) |
| paired, 3 markers, lower, fdr_bh | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| paired, 3 markers, lower, holm | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| paired, 3 markers, lower, holm_sidak | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.001 (p.2) |
| paired, 3 markers, lower, none | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.2) |
| paired, 4 markers, auto, bonferroni | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.001 (p.3) |
| paired, 4 markers, auto, fdr_bh | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.3) |
| paired, 4 markers, auto, holm | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.001 (global_p) |
| paired, 4 markers, auto, holm_sidak | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.5) |
| paired, 4 markers, auto, none | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.5) |
| paired, 4 markers, higher, bonferroni | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.3) |
| paired, 4 markers, higher, fdr_bh | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.016 (global_p) |
| paired, 4 markers, higher, holm | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.3) |
| paired, 4 markers, higher, holm_sidak | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.001 (p.3) |
| paired, 4 markers, higher, none | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.2) |
| paired, 4 markers, lower, bonferroni | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.3) |
| paired, 4 markers, lower, fdr_bh | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.001 (p.5) |
| paired, 4 markers, lower, holm | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.5) |
| paired, 4 markers, lower, holm_sidak | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.4) |
| paired, 4 markers, lower, none | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.001 (p_adj.5) |
| unpaired, 2 groups, auto, bonferroni | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 2 groups, auto, fdr_bh | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 2 groups, auto, holm | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 2 groups, auto, holm_sidak | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 2 groups, auto, none | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 2 groups, higher, bonferroni | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 2 groups, higher, fdr_bh | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.1) |
| unpaired, 2 groups, higher, holm | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 2 groups, higher, holm_sidak | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (auc_ci_lo.1) |
| unpaired, 2 groups, higher, none | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_lo.1) |
| unpaired, 2 groups, lower, bonferroni | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_lo.1) |
| unpaired, 2 groups, lower, fdr_bh | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 2 groups, lower, holm | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 2 groups, lower, holm_sidak | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 2 groups, lower, none | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 3 groups, auto, bonferroni | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.3) |
| unpaired, 3 groups, auto, fdr_bh | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.2) |
| unpaired, 3 groups, auto, holm | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| unpaired, 3 groups, auto, holm_sidak | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.3) |
| unpaired, 3 groups, auto, none | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.2) |
| unpaired, 3 groups, higher, bonferroni | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.2) |
| unpaired, 3 groups, higher, fdr_bh | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.3) |
| unpaired, 3 groups, higher, holm | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 3 groups, higher, holm_sidak | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.3) |
| unpaired, 3 groups, higher, none | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.2) |
| unpaired, 3 groups, lower, bonferroni | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 3 groups, lower, fdr_bh | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.2) |
| unpaired, 3 groups, lower, holm | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 3 groups, lower, holm_sidak | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| unpaired, 3 groups, lower, none | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.3) |
| unpaired, 4 groups, auto, bonferroni | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (p.2) |
| unpaired, 4 groups, auto, fdr_bh | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.001 (global_p) |
| unpaired, 4 groups, auto, holm | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.6) |
| unpaired, 4 groups, auto, holm_sidak | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (p.1) |
| unpaired, 4 groups, auto, none | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.5) |
| unpaired, 4 groups, higher, bonferroni | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.4) |
| unpaired, 4 groups, higher, fdr_bh | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (p_adj.5) |
| unpaired, 4 groups, higher, holm | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.1) |
| unpaired, 4 groups, higher, holm_sidak | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (p.5) |
| unpaired, 4 groups, higher, none | 26 | 26 | 0 | 0 | 0 | 100.000% | 0.000 (global_p) |
| unpaired, 4 groups, lower, bonferroni | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| unpaired, 4 groups, lower, fdr_bh | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (p.3) |
| unpaired, 4 groups, lower, holm | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.4) |
| unpaired, 4 groups, lower, holm_sidak | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (p.6) |
| unpaired, 4 groups, lower, none | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (diff_ci_hi.2) |

By data shape: identical 179 (100.000%); missing 201 (100.000%); normal 179 (100.000%); offset 178 (100.000%); one_case 185 (100.000%); perfect 188 (100.000%); skewed 168 (100.000%); small 152 (100.000%); ties 158 (100.000%); unbalanced 179 (100.000%)

### row_stats (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| entire row | 884 | 884 | 0 | 0 | 0 | 100.000% | 0.000 (ci_lo.0) |

By data shape: extreme 182 (100.000%); missing 164 (100.000%); normal 185 (100.000%); single 177 (100.000%); ties 176 (100.000%)

### select_transform (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| filter Age > 200, 0 new, all variables | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (variables) |
| filter Age > 200, 0 new, some variables | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (variables) |
| filter Age > 200, 1 new, all variables | 33 | 33 | 0 | 0 | 0 | 100.000% | 0.000 (variables) |
| filter Age > 200, 1 new, some variables | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (variables) |
| filter Age > 200, 2 new, all variables | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (variables) |
| filter Age > 200, 2 new, some variables | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (variables) |
| filter Age > 40 AND Weight < 80, 0 new, all variables | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.6.0.1) |
| filter Age > 40 AND Weight < 80, 0 new, some variables | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| filter Age > 40 AND Weight < 80, 1 new, all variables | 40 | 40 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.9) |
| filter Age > 40 AND Weight < 80, 1 new, some variables | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (variables) |
| filter Age > 40 AND Weight < 80, 2 new, all variables | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.0) |
| filter Age > 40 AND Weight < 80, 2 new, some variables | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.0) |
| filter Age > 45, 0 new, all variables | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.6.0.9) |
| filter Age > 45, 0 new, some variables | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.0) |
| filter Age > 45, 1 new, all variables | 41 | 41 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.9) |
| filter Age > 45, 1 new, some variables | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.2) |
| filter Age > 45, 2 new, all variables | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.9) |
| filter Age > 45, 2 new, some variables | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.9) |
| filter Body_mass < 25, 0 new, all variables | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.6.0.9) |
| filter Body_mass < 25, 0 new, some variables | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| filter Body_mass < 25, 1 new, all variables | 35 | 35 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.3) |
| filter Body_mass < 25, 1 new, some variables | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.2) |
| filter Body_mass < 25, 2 new, all variables | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.2) |
| filter Body_mass < 25, 2 new, some variables | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.1) |
| filter Dose >= 2 OR Treated == 1, 0 new, all variables | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.6.0.3) |
| filter Dose >= 2 OR Treated == 1, 0 new, some variables | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| filter Dose >= 2 OR Treated == 1, 1 new, all variables | 42 | 42 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.4) |
| filter Dose >= 2 OR Treated == 1, 1 new, some variables | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| filter Dose >= 2 OR Treated == 1, 2 new, all variables | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.8) |
| filter Dose >= 2 OR Treated == 1, 2 new, some variables | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.2) |
| filter none, 0 new, all variables | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.6.0.9) |
| filter none, 0 new, some variables | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| filter none, 1 new, all variables | 38 | 38 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.1) |
| filter none, 1 new, some variables | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.9) |
| filter none, 2 new, all variables | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.9) |
| filter none, 2 new, some variables | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.4.0.9) |

By data shape: normal 172 (100.000%); ties 193 (100.000%); tiny 224 (100.000%)

### sim_column (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| cauchy | 81 | 81 | 0 | 0 | 0 | 100.000% | 0.582 (med.0) |
| double | 75 | 75 | 0 | 0 | 0 | 100.000% | 0.510 (sd.0) |
| gaussian | 79 | 79 | 0 | 0 | 0 | 100.000% | 0.509 (sd.1) |
| none | 82 | 82 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| poisson | 87 | 87 | 0 | 0 | 0 | 100.000% | 0.459 (mean.1) |
| relative | 93 | 93 | 0 | 0 | 0 | 100.000% | 0.499 (mean.1) |
| t | 92 | 92 | 0 | 0 | 0 | 100.000% | 0.500 (mean.1) |

By data shape: large 291 (100.000%); normal 298 (100.000%)

### sim_contingency (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| case_control | 184 | 184 | 0 | 0 | 0 | 100.000% | 0.433 (p2_hat) |
| cross_sectional | 199 | 199 | 0 | 0 | 0 | 100.000% | 0.513 (p1_hat) |
| prospective | 206 | 206 | 0 | 0 | 0 | 100.000% | 0.568 (p1_hat) |

By data shape: balanced 300 (100.000%); skewed 289 (100.000%)

### sim_xy (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| Exponential decay, one phase, cauchy | 48 | 48 | 0 | 0 | 0 | 100.000% | 0.393 (row_med.2) |
| Exponential decay, one phase, double | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.397 (row_sd.0) |
| Exponential decay, one phase, gaussian | 42 | 42 | 0 | 0 | 0 | 100.000% | 0.454 (row_sd.2) |
| Exponential decay, one phase, none | 40 | 40 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| Exponential decay, one phase, poisson | 50 | 50 | 0 | 0 | 0 | 100.000% | 0.525 (row_mean.0) |
| Exponential decay, one phase, relative | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.559 (row_mean.0) |
| Exponential decay, one phase, t | 49 | 49 | 0 | 0 | 0 | 100.000% | 0.535 (row_mean.1) |
| Michaelis-Menten, cauchy | 43 | 43 | 0 | 0 | 0 | 100.000% | 0.466 (row_med.2) |
| Michaelis-Menten, double | 43 | 43 | 0 | 0 | 0 | 100.000% | 0.463 (row_mean.1) |
| Michaelis-Menten, gaussian | 35 | 35 | 0 | 0 | 0 | 100.000% | 0.439 (row_sd.2) |
| Michaelis-Menten, none | 32 | 32 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| Michaelis-Menten, poisson | 55 | 55 | 0 | 0 | 0 | 100.000% | 0.411 (row_mean.1) |
| Michaelis-Menten, relative | 47 | 47 | 0 | 0 | 0 | 100.000% | 0.693 (row_sd.2) |
| Michaelis-Menten, t | 39 | 39 | 0 | 0 | 0 | 100.000% | 0.414 (row_sd.0) |

By data shape: normal 298 (100.000%); shifted 291 (100.000%)

### smooth (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| d1, 0 neighbors, degree 0 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| d1, 0 neighbors, degree 0, smoothed first | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| d1, 0 neighbors, degree 2 | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.14) |
| d1, 0 neighbors, degree 2, smoothed first | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.14) |
| d1, 0 neighbors, degree 4 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| d1, 0 neighbors, degree 4, smoothed first | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| d1, 0 neighbors, degree 6 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| d1, 0 neighbors, degree 6, smoothed first | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| d1, 1 neighbors, degree 0 | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| d1, 1 neighbors, degree 0, smoothed first | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.17) |
| d1, 1 neighbors, degree 2 | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.10) |
| d1, 1 neighbors, degree 2, smoothed first | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| d1, 1 neighbors, degree 4 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.16) |
| d1, 1 neighbors, degree 4, smoothed first | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.15) |
| d1, 1 neighbors, degree 6 | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| d1, 1 neighbors, degree 6, smoothed first | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.17) |
| d1, 2 neighbors, degree 0 | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| d1, 2 neighbors, degree 0, smoothed first | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.11) |
| d1, 2 neighbors, degree 2 | 37 | 37 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| d1, 2 neighbors, degree 2, smoothed first | 22 | 22 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.22) |
| d1, 2 neighbors, degree 4 | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.11) |
| d1, 2 neighbors, degree 4, smoothed first | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.16) |
| d1, 2 neighbors, degree 6 | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| d1, 2 neighbors, degree 6, smoothed first | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| d1, 3 neighbors, degree 0 | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.15) |
| d1, 3 neighbors, degree 0, smoothed first | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.14) |
| d1, 3 neighbors, degree 2 | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.17) |
| d1, 3 neighbors, degree 2, smoothed first | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.10) |
| d1, 3 neighbors, degree 4 | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| d1, 3 neighbors, degree 4, smoothed first | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| d1, 3 neighbors, degree 6 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| d1, 3 neighbors, degree 6, smoothed first | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.001 (y.1.0.3) |
| d1, 5 neighbors, degree 0 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| d1, 5 neighbors, degree 0, smoothed first | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| d1, 5 neighbors, degree 2 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| d1, 5 neighbors, degree 2, smoothed first | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| d1, 5 neighbors, degree 4 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| d1, 5 neighbors, degree 4, smoothed first | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| d1, 5 neighbors, degree 6 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| d1, 5 neighbors, degree 6, smoothed first | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.005 (y.0.0.1) |
| d2, 0 neighbors, degree 0 | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| d2, 0 neighbors, degree 0, smoothed first | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| d2, 0 neighbors, degree 2 | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.11) |
| d2, 0 neighbors, degree 2, smoothed first | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.22) |
| d2, 0 neighbors, degree 4 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| d2, 0 neighbors, degree 4, smoothed first | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.18) |
| d2, 0 neighbors, degree 6 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| d2, 0 neighbors, degree 6, smoothed first | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| d2, 1 neighbors, degree 0 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| d2, 1 neighbors, degree 0, smoothed first | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| d2, 1 neighbors, degree 2 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| d2, 1 neighbors, degree 2, smoothed first | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.001 (y.1.0.18) |
| d2, 1 neighbors, degree 4 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.11) |
| d2, 1 neighbors, degree 4, smoothed first | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.10) |
| d2, 1 neighbors, degree 6 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| d2, 1 neighbors, degree 6, smoothed first | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.18) |
| d2, 2 neighbors, degree 0 | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| d2, 2 neighbors, degree 0, smoothed first | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| d2, 2 neighbors, degree 2 | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.14) |
| d2, 2 neighbors, degree 2, smoothed first | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.003 (y.0.0.1) |
| d2, 2 neighbors, degree 4 | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| d2, 2 neighbors, degree 4, smoothed first | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| d2, 2 neighbors, degree 6 | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| d2, 2 neighbors, degree 6, smoothed first | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| d2, 3 neighbors, degree 0 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| d2, 3 neighbors, degree 0, smoothed first | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| d2, 3 neighbors, degree 2 | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| d2, 3 neighbors, degree 2, smoothed first | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.001 (y.0.0.14) |
| d2, 3 neighbors, degree 4 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| d2, 3 neighbors, degree 4, smoothed first | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| d2, 3 neighbors, degree 6 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| d2, 3 neighbors, degree 6, smoothed first | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| d2, 5 neighbors, degree 0 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| d2, 5 neighbors, degree 0, smoothed first | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.18) |
| d2, 5 neighbors, degree 2 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.18) |
| d2, 5 neighbors, degree 2, smoothed first | 18 | 18 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| d2, 5 neighbors, degree 4 | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| d2, 5 neighbors, degree 4, smoothed first | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.002 (y.0.0.1) |
| d2, 5 neighbors, degree 6 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| d2, 5 neighbors, degree 6, smoothed first | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.017 (y.0.0.0) |
| integral, 0 neighbors, degree 0 | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| integral, 0 neighbors, degree 0, smoothed first | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| integral, 0 neighbors, degree 2 | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.10) |
| integral, 0 neighbors, degree 2, smoothed first | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| integral, 0 neighbors, degree 4 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| integral, 0 neighbors, degree 4, smoothed first | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| integral, 0 neighbors, degree 6 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| integral, 0 neighbors, degree 6, smoothed first | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| integral, 1 neighbors, degree 0 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| integral, 1 neighbors, degree 0, smoothed first | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| integral, 1 neighbors, degree 2 | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| integral, 1 neighbors, degree 2, smoothed first | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| integral, 1 neighbors, degree 4 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| integral, 1 neighbors, degree 4, smoothed first | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| integral, 1 neighbors, degree 6 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| integral, 1 neighbors, degree 6, smoothed first | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| integral, 2 neighbors, degree 0 | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| integral, 2 neighbors, degree 0, smoothed first | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| integral, 2 neighbors, degree 2 | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| integral, 2 neighbors, degree 2, smoothed first | 31 | 31 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| integral, 2 neighbors, degree 4 | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| integral, 2 neighbors, degree 4, smoothed first | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| integral, 2 neighbors, degree 6 | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| integral, 2 neighbors, degree 6, smoothed first | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| integral, 3 neighbors, degree 0 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| integral, 3 neighbors, degree 0, smoothed first | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.17) |
| integral, 3 neighbors, degree 2 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| integral, 3 neighbors, degree 2, smoothed first | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.19) |
| integral, 3 neighbors, degree 4 | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| integral, 3 neighbors, degree 4, smoothed first | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| integral, 3 neighbors, degree 6 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| integral, 3 neighbors, degree 6, smoothed first | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| integral, 5 neighbors, degree 0 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| integral, 5 neighbors, degree 0, smoothed first | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| integral, 5 neighbors, degree 2 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| integral, 5 neighbors, degree 2, smoothed first | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.14) |
| integral, 5 neighbors, degree 4 | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| integral, 5 neighbors, degree 4, smoothed first | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.20) |
| integral, 5 neighbors, degree 6 | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| integral, 5 neighbors, degree 6, smoothed first | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.031 (y.0.0.8) |
| smooth, 0 neighbors, degree 0 | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.19) |
| smooth, 0 neighbors, degree 2 | 25 | 25 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.18) |
| smooth, 0 neighbors, degree 4 | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| smooth, 0 neighbors, degree 6 | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.16) |
| smooth, 1 neighbors, degree 0 | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.17) |
| smooth, 1 neighbors, degree 2 | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.15) |
| smooth, 1 neighbors, degree 4 | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| smooth, 1 neighbors, degree 6 | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| smooth, 2 neighbors, degree 0 | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| smooth, 2 neighbors, degree 2 | 51 | 51 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.13) |
| smooth, 2 neighbors, degree 4 | 23 | 23 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| smooth, 2 neighbors, degree 6 | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| smooth, 3 neighbors, degree 0 | 9 | 9 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.19) |
| smooth, 3 neighbors, degree 2 | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.11) |
| smooth, 3 neighbors, degree 4 | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| smooth, 3 neighbors, degree 6 | 10 | 10 | 0 | 0 | 0 | 100.000% | 0.001 (y.1.0.11) |
| smooth, 5 neighbors, degree 0 | 11 | 11 | 0 | 0 | 0 | 100.000% | 0.002 (y.1.0.10) |
| smooth, 5 neighbors, degree 2 | 24 | 24 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.14) |
| smooth, 5 neighbors, degree 4 | 12 | 12 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.21) |
| smooth, 5 neighbors, degree 6 | 8 | 8 | 0 | 0 | 0 | 100.000% | 0.002 (y.1.0.21) |

By data shape: constant 169 (100.000%); duplicates 170 (100.000%); extreme 149 (100.000%); missing 171 (100.000%); normal 156 (100.000%); replicates 166 (100.000%); tiny 150 (100.000%); unequal 166 (100.000%); unsorted 176 (100.000%)

### spline (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| akima | 233 | 233 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.18) |
| cubic | 213 | 213 | 0 | 0 | 0 | 100.000% | 0.002 (y.0.0.23) |
| lowess | 265 | 265 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| segments | 243 | 243 | 0 | 0 | 0 | 100.000% | 0.001 (y.1.0.23) |
| smoothing | 224 | 191 | 33 | 0 | 0 | 100.000% | 0.073 (y.0.0.17) |

By data shape: duplicates 173 (100.000%); missing 175 (100.000%); normal 152 (100.000%); replicates 176 (100.000%); tiny 151 (100.000%); unequal 182 (100.000%); unsorted 169 (100.000%)

### survival (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| 3 curves | 373 | 373 | 0 | 0 | 0 | 100.000% | 0.000 (trend_chi2) |
| 3 curves + pairwise | 360 | 360 | 0 | 0 | 0 | 100.000% | 0.050 (pw_padj.A-B) |
| 4 curves | 388 | 388 | 0 | 0 | 0 | 100.000% | 0.000 (lr_p) |
| 4 curves + pairwise | 352 | 352 | 0 | 0 | 0 | 100.000% | 0.006 (pw_padj.A-D) |
| one curve | 710 | 710 | 0 | 0 | 0 | 100.000% | 0.000 (km_lo.A.1) |
| two curves | 766 | 766 | 0 | 0 | 0 | 100.000% | 0.000 (lr_chi2) |

By data shape: dataset 3 (100.000%); exp 512 (100.000%); heavy_censor 496 (100.000%); no_censor 524 (100.000%); ties 460 (100.000%); tiny 455 (100.000%); unbalanced 499 (100.000%)

### transform (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| column, Y abs, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| column, Y abs, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| column, Y abs, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| column, Y asin, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y asin, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y asin, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| column, Y asin, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| column, Y cos, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y cos, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y cos, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| column, Y cos, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y cos, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| column, Y exp, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y exp, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y exp, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| column, Y exp10, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y exp10, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, Y exp10, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| column, Y exp10, X user | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| column, Y exp10, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, Y exp2, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y exp2, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, Y exp2, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| column, Y inv, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| column, Y inv, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| column, Y inv, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y k_div_y, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| column, Y k_div_y, X none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| column, Y k_minus_y, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y k_minus_y, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| column, Y k_minus_y, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y k_minus_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y k_minus_y, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| column, Y k_minus_y, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y ln, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| column, Y ln, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y log, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| column, Y log, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, Y log, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y log2, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y log2, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| column, Y log2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| column, Y log2, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| column, Y log2, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| column, Y logit, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| column, Y neglog, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, Y neglog, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| column, Y neglog, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| column, Y none, X inv | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| column, Y none, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| column, Y none, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y none, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| column, Y probit, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| column, Y probit, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| column, Y probit, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| column, Y probit, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| column, Y probit, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| column, Y rank, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| column, Y rank, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| column, Y rank, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| column, Y rank, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y rank, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y round_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| column, Y round_k, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| column, Y round_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| column, Y round_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, Y sin, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| column, Y sin, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| column, Y sin, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| column, Y sqrt, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y sqrt, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| column, Y sqrt, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| column, Y sqrt, X none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y sqrt, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| column, Y sqrt, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| column, Y tan, X inv | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| column, Y tan, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| column, Y tan, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| column, Y tan, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y user, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| column, Y user, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y user, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| column, Y user, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y user, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y x_minus_y, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| column, Y x_minus_y, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| column, Y x_minus_y, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y x_minus_y, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y y2, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y y2, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| column, Y y2, X x_k | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| column, Y y_div_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| column, Y y_div_k, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| column, Y y_div_k, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y y_div_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y y_div_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y y_div_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| column, Y y_div_x, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| column, Y y_div_x, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, Y y_div_x, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| column, Y y_div_x, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, Y y_div_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, Y y_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| column, Y y_k, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| column, Y y_k, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y y_minus_k, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y y_minus_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y y_minus_k, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| column, Y y_minus_k, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| column, Y y_minus_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y y_minus_x, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y y_minus_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| column, Y y_plus_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| column, Y y_plus_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| column, Y y_plus_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| column, Y y_plus_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y y_pow_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| column, Y y_pow_k, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| column, Y y_pow_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| column, Y y_pow_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, Y y_times_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| column, Y y_times_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| column, Y y_times_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| column, Y y_times_x, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| column, Y y_times_x, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| column, Y zscore, X none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y zscore, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| column, Y zscore, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| column, Y zscore, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| column, eadie_hofstee | 34 | 34 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| column, hanes_woolf | 35 | 35 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, hill | 42 | 42 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| column, lineweaver_burk | 43 | 43 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| column, log_log | 32 | 32 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| column, mean_cv, Y exp, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.8) |
| column, mean_cv, hill | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| column, mean_cv_n, Y y_minus_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.8) |
| column, mean_cv_n, Y y_minus_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| column, mean_cv_n, Y y_plus_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| column, mean_cv_n, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.4) |
| column, mean_cv_n, hill | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.4) |
| column, mean_pm, Y abs, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.4) |
| column, mean_pm, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.4) |
| column, mean_pm, hill | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| column, mean_pm, lineweaver_burk | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.4) |
| column, mean_pm, scatchard | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| column, mean_sd, Y y_plus_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| column, mean_sd, Y y_times_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| column, mean_sd, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| column, mean_sd, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.6) |
| column, mean_sd, log_log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.7) |
| column, mean_sd_n, Y inv, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| column, mean_sd_n, Y sin, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.1) |
| column, mean_sd_n, Y user, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| column, mean_sd_n, Y y2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.3) |
| column, mean_sem, Y asin, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.6) |
| column, mean_sem, Y exp10, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| column, mean_sem, Y y_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.8) |
| column, mean_sem, Y y_times_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.3) |
| column, mean_sem, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| column, mean_sem, hill | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.5) |
| column, mean_sem, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| column, mean_sem_n, Y sin, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| column, mean_sem_n, eadie_hofstee | 3 | 0 | 3 | 0 | 0 | 100.000% | - |
| column, mean_sem_n, lineweaver_burk | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.4) |
| column, mean_sem_n, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| column, mean_ul, Y cos, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.2) |
| column, mean_ul, Y exp, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.4) |
| column, mean_ul, Y y_minus_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.8) |
| column, mean_ul, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| column, mean_ul, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| column, mean_ul, lineweaver_burk | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| column, mean_ul, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.4) |
| column, scatchard | 33 | 33 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| grouped, Y abs, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| grouped, Y asin, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, Y asin, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| grouped, Y exp, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, Y exp10, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| grouped, Y exp2, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, Y inv, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, Y k_div_y, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| grouped, Y k_div_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| grouped, Y k_div_y, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| grouped, Y k_minus_y, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| grouped, Y ln, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, Y ln, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| grouped, Y log, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, Y log, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| grouped, Y log, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| grouped, Y log2, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| grouped, Y log2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| grouped, Y logit, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| grouped, Y logit, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, Y logit, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| grouped, Y neglog, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| grouped, Y neglog, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| grouped, Y neglog, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| grouped, Y neglog, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| grouped, Y neglog, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| grouped, Y neglog, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| grouped, Y none, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| grouped, Y none, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| grouped, Y probit, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, Y probit, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| grouped, Y rank, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| grouped, Y rank, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| grouped, Y round_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| grouped, Y round_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| grouped, Y round_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| grouped, Y sin, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| grouped, Y sin, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| grouped, Y tan, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| grouped, Y tan, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| grouped, Y tan, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| grouped, Y tan, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| grouped, Y user, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| grouped, Y user, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, Y x_minus_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| grouped, Y x_minus_y, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| grouped, Y y2, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, Y y2, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, Y y_div_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| grouped, Y y_div_k, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| grouped, Y y_div_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, Y y_div_x, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| grouped, Y y_div_x, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| grouped, Y y_k, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| grouped, Y y_minus_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, Y y_minus_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| grouped, Y y_minus_x, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| grouped, Y y_minus_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| grouped, Y y_minus_x, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| grouped, Y y_plus_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| grouped, Y y_plus_k, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, Y y_plus_x, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| grouped, Y y_plus_x, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| grouped, Y y_pow_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, Y y_pow_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| grouped, Y zscore, X log | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| grouped, Y zscore, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| grouped, eadie_hofstee | 21 | 21 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| grouped, hanes_woolf | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| grouped, hill | 19 | 19 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| grouped, lineweaver_burk | 15 | 15 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| grouped, log_log | 16 | 16 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| grouped, mean_cv, Y log, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| grouped, mean_cv, Y y_div_x, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, mean_cv, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| grouped, mean_cv, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| grouped, mean_cv, scatchard | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| grouped, mean_cv_n, hill | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| grouped, mean_cv_n, scatchard | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| grouped, mean_pm, Y k_div_y, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| grouped, mean_pm, Y y_minus_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.5) |
| grouped, mean_pm, Y y_minus_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| grouped, mean_pm, hill | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| grouped, mean_pm, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| grouped, mean_sd, Y user, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| grouped, mean_sd, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| grouped, mean_sd, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.7) |
| grouped, mean_sd, scatchard | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| grouped, mean_sd_n, Y k_div_y, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.8) |
| grouped, mean_sd_n, Y neglog, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.5) |
| grouped, mean_sd_n, Y probit, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| grouped, mean_sd_n, Y round_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| grouped, mean_sd_n, Y tan, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.7) |
| grouped, mean_sd_n, Y x_minus_y, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| grouped, mean_sd_n, Y y_times_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.7) |
| grouped, mean_sd_n, eadie_hofstee | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| grouped, mean_sd_n, lineweaver_burk | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| grouped, mean_sem, Y exp10, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.1) |
| grouped, mean_sem, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| grouped, mean_sem, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| grouped, mean_sem, hill | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.4) |
| grouped, mean_sem, lineweaver_burk | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| grouped, mean_sem, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| grouped, mean_sem_n, Y sqrt, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| grouped, mean_sem_n, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| grouped, mean_ul, Y x_minus_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| grouped, mean_ul, Y zscore, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| grouped, mean_ul, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| grouped, mean_ul, hanes_woolf | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.8) |
| grouped, mean_ul, lineweaver_burk | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| grouped, replicates, Y abs, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, replicates, Y abs, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| grouped, replicates, Y asin, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| grouped, replicates, Y asin, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| grouped, replicates, Y asin, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| grouped, replicates, Y cos, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, replicates, Y exp, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| grouped, replicates, Y exp, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| grouped, replicates, Y exp10, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.6) |
| grouped, replicates, Y exp10, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.8) |
| grouped, replicates, Y exp2, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| grouped, replicates, Y exp2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| grouped, replicates, Y inv, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.8) |
| grouped, replicates, Y inv, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| grouped, replicates, Y inv, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.1) |
| grouped, replicates, Y inv, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.7) |
| grouped, replicates, Y k_div_y, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| grouped, replicates, Y k_div_y, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, Y k_minus_y, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, replicates, Y ln, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.1) |
| grouped, replicates, Y ln, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, replicates, Y ln, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| grouped, replicates, Y ln, X user | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| grouped, replicates, Y log, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| grouped, replicates, Y log, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| grouped, replicates, Y log, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| grouped, replicates, Y log, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| grouped, replicates, Y log2, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.1) |
| grouped, replicates, Y log2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| grouped, replicates, Y log2, X x_k | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, Y logit, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, Y logit, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.5) |
| grouped, replicates, Y neglog, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| grouped, replicates, Y neglog, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| grouped, replicates, Y none, X none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.7) |
| grouped, replicates, Y none, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.4) |
| grouped, replicates, Y probit, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| grouped, replicates, Y probit, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, replicates, Y rank, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.1) |
| grouped, replicates, Y rank, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| grouped, replicates, Y rank, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| grouped, replicates, Y round_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| grouped, replicates, Y sin, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.010 (y.0.0.0) |
| grouped, replicates, Y sin, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| grouped, replicates, Y sin, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| grouped, replicates, Y sin, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, replicates, Y sqrt, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.4) |
| grouped, replicates, Y sqrt, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.5) |
| grouped, replicates, Y tan, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| grouped, replicates, Y tan, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| grouped, replicates, Y tan, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| grouped, replicates, Y tan, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.6) |
| grouped, replicates, Y user, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.1) |
| grouped, replicates, Y user, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| grouped, replicates, Y user, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| grouped, replicates, Y user, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| grouped, replicates, Y user, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| grouped, replicates, Y x_minus_y, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| grouped, replicates, Y x_minus_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.7) |
| grouped, replicates, Y x_minus_y, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.4) |
| grouped, replicates, Y y2, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.6) |
| grouped, replicates, Y y2, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.3) |
| grouped, replicates, Y y_div_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, Y y_div_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| grouped, replicates, Y y_div_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| grouped, replicates, Y y_div_x, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.1) |
| grouped, replicates, Y y_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| grouped, replicates, Y y_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| grouped, replicates, Y y_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| grouped, replicates, Y y_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| grouped, replicates, Y y_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| grouped, replicates, Y y_minus_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.6) |
| grouped, replicates, Y y_minus_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| grouped, replicates, Y y_minus_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, Y y_minus_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, replicates, Y y_minus_x, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, Y y_plus_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.7) |
| grouped, replicates, Y y_plus_k, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, Y y_plus_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| grouped, replicates, Y y_pow_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| grouped, replicates, Y y_pow_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| grouped, replicates, Y y_pow_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| grouped, replicates, Y y_pow_k, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.5) |
| grouped, replicates, Y y_times_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| grouped, replicates, Y y_times_x, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| grouped, replicates, Y zscore, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| grouped, replicates, eadie_hofstee | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| grouped, replicates, hanes_woolf | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| grouped, replicates, hill | 14 | 14 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.10) |
| grouped, replicates, lineweaver_burk | 13 | 13 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| grouped, replicates, log_log | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| grouped, replicates, scatchard | 17 | 17 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| grouped, scatchard | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y abs, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, Y abs, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| xy, Y asin, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| xy, Y cos, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| xy, Y cos, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, Y exp, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, Y exp, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, Y exp, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| xy, Y exp, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| xy, Y exp10, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y exp10, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, Y exp10, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| xy, Y exp2, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| xy, Y exp2, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| xy, Y exp2, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| xy, Y inv, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| xy, Y inv, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| xy, Y inv, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y k_div_y, X ln | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| xy, Y k_div_y, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, Y k_div_y, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| xy, Y k_div_y, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| xy, Y k_div_y, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| xy, Y k_minus_y, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y k_minus_y, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, Y k_minus_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| xy, Y ln, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, Y ln, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| xy, Y ln, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, Y ln, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| xy, Y ln, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| xy, Y log, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| xy, Y log, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| xy, Y log, X none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y log, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| xy, Y log, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y log, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y log2, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| xy, Y log2, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| xy, Y log2, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| xy, Y log2, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| xy, Y logit, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| xy, Y logit, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y neglog, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, Y neglog, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, Y neglog, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, Y none, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y none, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| xy, Y none, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, Y probit, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, Y rank, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y rank, X ln | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| xy, Y rank, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y rank, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| xy, Y rank, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y round_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| xy, Y round_k, X none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| xy, Y round_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y round_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.7) |
| xy, Y sin, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.2) |
| xy, Y sin, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| xy, Y sin, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.003 (y.1.0.0) |
| xy, Y sin, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, Y sqrt, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, Y sqrt, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, Y sqrt, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y sqrt, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| xy, Y tan, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, Y tan, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| xy, Y tan, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y tan, X none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, Y tan, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y user, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y user, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, Y user, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| xy, Y user, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y x_minus_y, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| xy, Y x_minus_y, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, Y x_minus_y, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| xy, Y y2, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y y2, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, Y y2, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| xy, Y y2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| xy, Y y2, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y y_div_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, Y y_div_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| xy, Y y_div_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y y_div_x, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| xy, Y y_div_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| xy, Y y_div_x, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| xy, Y y_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, Y y_k, X none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| xy, Y y_k, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| xy, Y y_minus_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y y_minus_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| xy, Y y_minus_k, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, Y y_minus_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y y_minus_x, X ln | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| xy, Y y_minus_x, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| xy, Y y_minus_x, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| xy, Y y_minus_x, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, Y y_minus_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| xy, Y y_plus_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| xy, Y y_plus_k, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| xy, Y y_plus_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, Y y_plus_x, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| xy, Y y_plus_x, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, Y y_plus_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| xy, Y y_pow_k, X log | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, Y y_pow_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.1) |
| xy, Y y_pow_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| xy, Y y_pow_k, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| xy, Y y_pow_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| xy, Y y_times_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, Y y_times_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| xy, Y y_times_x, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, Y y_times_x, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, Y zscore, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| xy, Y zscore, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, eadie_hofstee | 20 | 20 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, hanes_woolf | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.8) |
| xy, hill | 33 | 33 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| xy, lineweaver_burk | 29 | 29 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| xy, log_log | 42 | 42 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| xy, mean_cv, Y exp, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.5) |
| xy, mean_cv, Y neglog, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_cv, Y y_times_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, mean_cv, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| xy, mean_cv, hanes_woolf | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, mean_cv, hill | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| xy, mean_cv, lineweaver_burk | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_cv, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.3) |
| xy, mean_cv, scatchard | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| xy, mean_cv_n, Y inv, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.3) |
| xy, mean_cv_n, Y log, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_cv_n, Y neglog, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, mean_cv_n, Y tan, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_cv_n, Y tan, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_cv_n, Y y_div_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.7) |
| xy, mean_cv_n, Y y_div_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, mean_cv_n, Y zscore, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| xy, mean_cv_n, hanes_woolf | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.5) |
| xy, mean_cv_n, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_pm, Y exp2, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_pm, Y k_div_y, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_pm, Y user, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.5) |
| xy, mean_pm, Y y2, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.4) |
| xy, mean_pm, Y y_plus_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_pm, hanes_woolf | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| xy, mean_pm, lineweaver_burk | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.6) |
| xy, mean_pm, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.5) |
| xy, mean_pm, scatchard | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| xy, mean_sd, Y abs, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.4) |
| xy, mean_sd, Y exp, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.5) |
| xy, mean_sd, Y k_minus_y, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.6) |
| xy, mean_sd, Y logit, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.8) |
| xy, mean_sd, Y user, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, mean_sd, Y user, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_sd, Y y_minus_k, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| xy, mean_sd, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| xy, mean_sd, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_sd, scatchard | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| xy, mean_sd_n, Y k_minus_y, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.3) |
| xy, mean_sd_n, Y log2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, mean_sd_n, Y probit, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.3) |
| xy, mean_sd_n, Y rank, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, mean_sd_n, Y round_k, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, mean_sd_n, Y tan, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| xy, mean_sd_n, Y tan, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_sd_n, Y y_div_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_sd_n, eadie_hofstee | 3 | 0 | 3 | 0 | 0 | 100.000% | - |
| xy, mean_sd_n, hanes_woolf | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.5) |
| xy, mean_sd_n, lineweaver_burk | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_sd_n, log_log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.3) |
| xy, mean_sem, Y none, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.3) |
| xy, mean_sem, Y x_minus_y, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| xy, mean_sem, eadie_hofstee | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| xy, mean_sem, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.3) |
| xy, mean_sem, hill | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_sem, lineweaver_burk | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_sem, log_log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.7) |
| xy, mean_sem, scatchard | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| xy, mean_sem_n, Y cos, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.2) |
| xy, mean_sem_n, Y logit, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.8) |
| xy, mean_sem_n, Y logit, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_sem_n, Y round_k, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.8) |
| xy, mean_sem_n, Y y_plus_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_sem_n, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| xy, mean_sem_n, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.4) |
| xy, mean_sem_n, hill | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, mean_sem_n, scatchard | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| xy, mean_ul, Y y_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.9) |
| xy, mean_ul, Y y_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, mean_ul, Y y_pow_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.4) |
| xy, mean_ul, eadie_hofstee | 1 | 0 | 1 | 0 | 0 | 100.000% | - |
| xy, mean_ul, hanes_woolf | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| xy, mean_ul, lineweaver_burk | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.5) |
| xy, mean_ul, log_log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, mean_ul, scatchard | 2 | 0 | 2 | 0 | 0 | 100.000% | - |
| xy, replicates, Y abs, X inv | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| xy, replicates, Y abs, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, replicates, Y asin, X none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, replicates, Y cos, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.3) |
| xy, replicates, Y cos, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.7) |
| xy, replicates, Y cos, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| xy, replicates, Y cos, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y exp, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| xy, replicates, Y exp, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y exp, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, replicates, Y exp, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, Y exp10, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (x.3) |
| xy, replicates, Y exp2, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| xy, replicates, Y exp2, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, replicates, Y exp2, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, Y exp2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.2) |
| xy, replicates, Y exp2, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.3) |
| xy, replicates, Y inv, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| xy, replicates, Y inv, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, replicates, Y k_div_y, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |
| xy, replicates, Y k_div_y, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.1) |
| xy, replicates, Y k_div_y, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| xy, replicates, Y k_minus_y, X none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, replicates, Y k_minus_y, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y k_minus_y, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, replicates, Y k_minus_y, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.2) |
| xy, replicates, Y ln, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| xy, replicates, Y ln, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, replicates, Y ln, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| xy, replicates, Y ln, X user | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| xy, replicates, Y ln, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, replicates, Y log, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, replicates, Y log, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.8) |
| xy, replicates, Y log, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| xy, replicates, Y log, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.7) |
| xy, replicates, Y log2, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, replicates, Y log2, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, Y log2, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.8) |
| xy, replicates, Y logit, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.9) |
| xy, replicates, Y logit, X none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.1) |
| xy, replicates, Y logit, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y logit, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| xy, replicates, Y logit, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.1) |
| xy, replicates, Y neglog, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| xy, replicates, Y neglog, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| xy, replicates, Y neglog, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| xy, replicates, Y neglog, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.7) |
| xy, replicates, Y neglog, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.5) |
| xy, replicates, Y neglog, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.6) |
| xy, replicates, Y none, X inv | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| xy, replicates, Y none, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, Y none, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, Y probit, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.4) |
| xy, replicates, Y probit, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.7) |
| xy, replicates, Y probit, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |
| xy, replicates, Y probit, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| xy, replicates, Y rank, X none | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| xy, replicates, Y rank, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, replicates, Y rank, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| xy, replicates, Y rank, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| xy, replicates, Y round_k, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.2) |
| xy, replicates, Y round_k, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, replicates, Y round_k, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.5) |
| xy, replicates, Y sin, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| xy, replicates, Y sin, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.1) |
| xy, replicates, Y sin, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.4) |
| xy, replicates, Y sqrt, X inv | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, Y sqrt, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.7) |
| xy, replicates, Y tan, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.8) |
| xy, replicates, Y tan, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.6) |
| xy, replicates, Y tan, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.7) |
| xy, replicates, Y tan, X x_plus_k | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.8) |
| xy, replicates, Y user, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, Y user, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| xy, replicates, Y user, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| xy, replicates, Y x_minus_y, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| xy, replicates, Y x_minus_y, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.6) |
| xy, replicates, Y x_minus_y, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y x_minus_y, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.7) |
| xy, replicates, Y x_minus_y, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.5) |
| xy, replicates, Y y2, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.1) |
| xy, replicates, Y y2, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.3) |
| xy, replicates, Y y2, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.7) |
| xy, replicates, Y y2, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y y2, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.4) |
| xy, replicates, Y y_div_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.8) |
| xy, replicates, Y y_div_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, Y y_div_k, X sqrt | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.4) |
| xy, replicates, Y y_div_k, X user | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| xy, replicates, Y y_div_k, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.8) |
| xy, replicates, Y y_div_x, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.2.3) |
| xy, replicates, Y y_div_x, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.1) |
| xy, replicates, Y y_k, X log | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| xy, replicates, Y y_k, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.8) |
| xy, replicates, Y y_k, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.1) |
| xy, replicates, Y y_minus_k, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| xy, replicates, Y y_minus_k, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, Y y_minus_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, replicates, Y y_minus_k, X x_plus_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.6) |
| xy, replicates, Y y_minus_x, X ln | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.6) |
| xy, replicates, Y y_minus_x, X none | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y y_minus_x, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, Y y_plus_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, replicates, Y y_plus_k, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, replicates, Y y_plus_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| xy, replicates, Y y_plus_x, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, replicates, Y y_plus_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.1) |
| xy, replicates, Y y_plus_x, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.3) |
| xy, replicates, Y y_plus_x, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| xy, replicates, Y y_plus_x, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| xy, replicates, Y y_plus_x, X x_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.9) |
| xy, replicates, Y y_pow_k, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.8) |
| xy, replicates, Y y_pow_k, X log | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.0) |
| xy, replicates, Y y_pow_k, X none | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.2.6) |
| xy, replicates, Y y_pow_k, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.3) |
| xy, replicates, Y y_pow_k, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.5) |
| xy, replicates, Y y_times_x, X ln | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.9) |
| xy, replicates, Y y_times_x, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.9) |
| xy, replicates, Y y_times_x, X none | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.3) |
| xy, replicates, Y y_times_x, X user | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.1.9) |
| xy, replicates, Y y_times_x, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| xy, replicates, Y y_times_x, X x_plus_k | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.2) |
| xy, replicates, Y zscore, X inv | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.1.3) |
| xy, replicates, Y zscore, X log | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, replicates, Y zscore, X none | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.3) |
| xy, replicates, Y zscore, X sqrt | 1 | 1 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| xy, replicates, Y zscore, X x_k | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.2.7) |
| xy, replicates, eadie_hofstee | 45 | 45 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| xy, replicates, hanes_woolf | 44 | 44 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.5) |
| xy, replicates, hill | 30 | 30 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.10) |
| xy, replicates, lineweaver_burk | 39 | 39 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| xy, replicates, log_log | 41 | 41 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.0) |
| xy, replicates, scatchard | 44 | 44 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| xy, scatchard | 28 | 28 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.9) |

By data shape: extreme 185 (100.000%); missing 191 (100.000%); normal 181 (100.000%); replicates 202 (100.000%); signs 213 (100.000%); summary 192 (100.000%); ties 205 (100.000%); tiny 199 (100.000%); unit 199 (100.000%)

### transform_conc (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| divide then ln | 42 | 42 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.9) |
| divide then log10 | 79 | 79 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |
| divide then log2 | 65 | 65 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| divide then none | 46 | 46 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| multiply then ln | 31 | 31 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.7) |
| multiply then log10 | 72 | 72 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| multiply then log2 | 27 | 27 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.4) |
| multiply then none | 39 | 39 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.1.6) |
| none then ln | 42 | 42 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.5) |
| none then log10 | 68 | 68 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.9) |
| none then log2 | 43 | 43 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.6) |
| none then none | 35 | 35 | 0 | 0 | 0 | 100.000% | 0.000 (y.0.0.3) |

By data shape: extreme 116 (100.000%); missing 114 (100.000%); negative 94 (100.000%); normal 92 (100.000%); replicates 93 (100.000%); zeros 80 (100.000%)

### transpose (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| column | 161 | 161 | 0 | 0 | 0 | 100.000% | 0.000 (y.2.0.0) |
| column, mean_cv | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.5.0.1) |
| column, mean_cv_n | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.5.0.2) |
| column, mean_pm | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.0) |
| column, mean_sd | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.2) |
| column, mean_sd_n | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.0) |
| column, mean_sem | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.0) |
| column, mean_sem_n | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.9.0.0) |
| column, mean_ul | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.2) |
| grouped | 72 | 72 | 0 | 0 | 0 | 100.000% | 0.000 (y.8.0.1) |
| grouped, mean_cv | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.6.0.0) |
| grouped, mean_pm | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.2) |
| grouped, mean_sd | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.0) |
| grouped, mean_sd_n | 6 | 6 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.1) |
| grouped, mean_sem | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.9.0.0) |
| grouped, mean_sem_n | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.5.0.2) |
| grouped, mean_ul | 7 | 7 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.2) |
| grouped, replicates | 105 | 105 | 0 | 0 | 0 | 100.000% | 0.000 (y.3.0.0) |
| xy | 68 | 68 | 0 | 0 | 0 | 100.000% | 0.000 (y.5.0.0) |
| xy, mean_cv | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.1) |
| xy, mean_cv_n | 2 | 2 | 0 | 0 | 0 | 100.000% | 0.000 (y.9.0.0) |
| xy, mean_pm | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.9.0.1) |
| xy, mean_sd | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.5.0.1) |
| xy, mean_sem | 4 | 4 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.1) |
| xy, mean_sem_n | 3 | 3 | 0 | 0 | 0 | 100.000% | 0.000 (y.5.0.1) |
| xy, mean_ul | 5 | 5 | 0 | 0 | 0 | 100.000% | 0.000 (y.7.0.1) |
| xy, replicates | 88 | 88 | 0 | 0 | 0 | 100.000% | 0.000 (y.1.0.1) |

By data shape: extreme 104 (100.000%); missing 99 (100.000%); normal 108 (100.000%); replicates 89 (100.000%); summary 95 (100.000%); tiny 94 (100.000%)

### ttest (R)

| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |
|---|---:|---:|---:|---:|---:|---:|---|
| Kolmogorov-Smirnov | 451 | 451 | 0 | 0 | 0 | 100.000% | 0.000 (p) |
| Mann-Whitney | 455 | 450 | 5 | 0 | 0 | 100.000% | 0.001 (p) |
| Welch | 451 | 429 | 22 | 0 | 0 | 100.000% | 0.002 (g_ci_hi) |
| Wilcoxon | 418 | 414 | 4 | 0 | 0 | 100.000% | 0.429 (p) |
| Wilcoxon (Pratt) | 416 | 410 | 6 | 0 | 0 | 100.000% | 0.001 (p) |
| lognormal Welch | 430 | 297 | 133 | 0 | 0 | 100.000% | 0.000 (p) |
| lognormal t | 440 | 303 | 137 | 0 | 0 | 100.000% | 0.000 (p) |
| paired t | 864 | 818 | 46 | 0 | 0 | 100.000% | 0.031 (pair_p) |
| ratio paired t | 922 | 610 | 312 | 0 | 0 | 100.000% | 0.011 (pair_p) |
| unpaired t | 459 | 447 | 12 | 0 | 0 | 100.000% | 0.000 (g_ci_lo) |

By data shape: constant 518 (100.000%); dataset 4 (100.000%); extreme 555 (100.000%); heavy 522 (100.000%); missing 531 (100.000%); normal 503 (100.000%); signs 528 (100.000%); skewed 538 (100.000%); ties 550 (100.000%); tiny 533 (100.000%); unbalanced 524 (100.000%)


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
| 63 | Smoothing curve (LOWESS) | With small smoothing spans (`r = 3` points, exact 2-point local fits), endpoints were dropped (`robust = 0`) and shifted to a neighbor's value | Robustness step divided `1e-15` residuals by a `1e-16` median residual; uncentered local regression also risked cancellation on offset data | Center local `(x - x_i, y - y_i)` coordinates and stop robustness iterations when median residual is at machine-precision noise (`≤ 1e-12 · scale`) | `smooth::tests::lowess_stops_robustness_when_median_residual_is_rounding_noise` |
| 64 | Intraclass correlation (ICC), Fisher *F* quantiles | Extreme-tail *F* quantiles with tiny Satterthwaite df (e.g., `df2 = 0.02`) stalled near `2⁻²⁰⁰`, shifting the upper bound of an ICC interval | 200-step linear bisection in `inv_reg_inc_beta` on `[0, 1]` could not reach `x < 2⁻²⁰⁰` and lost complement precision near `1` | Replace with `inv_reg_inc_beta_xy` (geometric squaring + log-bisection + linear bisection + complement symmetry) and `(one_minus_v / v) * (b / a)` in `FisherF::quantile` | `special::tests::inv_beta_reaches_extreme_tails`, `dist::tests::fisher_f_quantile_extreme_tiny_df` |
| 65 | Passing-Bablok regression (cusum test) | On `n = 3` points (or tied integer pairs) lying mathematically on the fitted line, 1-ULP rounding dust in `(y − b·x) − a` produced a spurious nonzero residual sign and `H = 1/√2` instead of `0` | Exact `> 0` / `< 0` sign test without a rounding-noise floor | Treat residuals within `1e-12 · max(|y_i| + |b·x_i|, |a|)` as zero (on the fitted line); documented in Guide | `agreement::tests::passing_bablok_edge_cases` |
| 66 | Poisson and logistic regression (multiple) | Estimates without a finite value (a group of counts of 0 fitted by its own coefficients) refused with "design matrix is singular (collinear predictors?)" | The fitted means tend to 0 and crush the weights: after some iterations, the weighted normal equations can no longer be solved, which was taken for collinearity | A design of full rank with the first weights is not collinear: stop, report that the fit did not converge, and keep the refusal for truly collinear columns | `logistic::tests::separation_of_counts_is_not_taken_for_collinearity` |
| 67 | Analysis of covariance (ANCOVA, found before its first release) | Two groups on exactly the same line: infinite *t* and `P = 0` for the difference of their adjusted means instead of an undefined test | The difference was not exactly `0` but `4e-16`, divided by a standard error of `0` | Rounding-noise rule of the sums of squares, `(64ε)²·Σy²`, applied to each difference as well; documented in Guide | `ancova::tests::exact_and_constant_data_follow_the_rule_of_the_noise` |
| 68 | Cohen’s kappa | Sparse ratings with agreement fixed by the margins could give SE ≈ 6×10⁻⁹ and a finite z test for a kappa with exactly zero variance | Subtracting nearly equal second moments lost precision | Sum squared centered influences, detect fixed agreement from the occupied categories and compute the kappa numerator from count-weighted disagreements to preserve exact zeros. The R oracle verifies the degenerate case independently with exact integer contrasts of the weights | `agreement::tests::kappa_determined_by_margins_has_zero_variance` |
| 69 | Nonlinear regression (profile-likelihood CI) | On a very flat profile, a bound too close to the estimate (99% CI of the rate of a one-phase decay: `K ≥ −2.456` instead of `−2.700`), or a finite bound where there is none (`−3.62` instead of `−∞`) | Refits stopped short of the minimum when the effects of two parameters nearly cancel (`Y0` and the plateau): the normal equations `JᵀJ` square the condition of `J` and lose the direction left free | Once the iterations stop, a last Gauss-Newton step solved by QR on `J` itself; the fit resumes if it lowers the sum of squares. Both cases checked by exact calculation (the model is linear at a given rate) | `nonlin::tests::profile_reaches_the_bound_when_two_parameters_nearly_cancel` |
| 70 | Nested *t* test and ANOVA; REML mixed models of one-way and three-way ANOVA | Nearly equal groups: *t* and the difference of the means off in their fifth digit (`−0.00896911` instead of `−0.00896944`, less than `1e-7` SE) | The maximum over `λ` was located by comparing likelihoods, which double precision cannot tell apart over about `1e-7`; with NOBOUND, the means of units were rounded near `1e9` before being compared | Find where the slope of the likelihood is zero (Brent's method); separate the deviations within subjects from the means of the subjects; compute the means of units on values minus the first one. Checked in 60-digit and exact rational arithmetic; documented in Guide | `mixed::tests::the_maximum_is_located_to_machine_precision`, `tests::nested_unit_means_keep_the_digits_of_values_near_1e9` |
| 71 | Cox regression | Very few subjects and covariates that order the events perfectly: every SE displayed as 0, with one-point CIs (7 subjects, 4 coefficients; `coxph` gives SEs of 1,494 to 17,269) | The coefficients grew until the sums of `exp(β·x)` overflowed: the likelihood was still finite, the information matrix was not, and its covariance became 0 | Refuse a step whose gradient or information is not finite: the SEs are enormous and every such coefficient has its warning, as documented in Guide | `cox::tests::overflowing_information_is_never_a_standard_error_of_zero` |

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
| Analysis of covariance, equal adjusted means with exact lines | Difference at the level of the rounding noise treated as zero (undefined *t*) | `emmeans`: rounding noise divided by a zero SE | Same rule in R; added to Guide |
| Log-rank & Gehan with zero events | `df = 0`, test not computed | `survdiff` formula `k' − 1 = −1` | Same rule in R; clarified in Guide |
| *t*-test with zero SE (two constant groups) | Refused | `t.test` only refuses data constant relative to their means | Explicit refusal in R |
| Zero-variance trend test (no events, all events, or single occupied row) | Refused | `prop.trend.test`: `NA`, or `lm` error on empty table | Documented refusal in R; clarified in Guide |
| Kruskal-Wallis | Centered form of *H* | `kruskal.test`: expanded form | Documented form computed in R with `rank` |
| Kolmogorov-Smirnov (Lilliefors) | Dallal & Wilkinson *P*; bound `">0.1000"` above `0.10` | `nortest::lillie.test` switches to Stephens above `0.10`, which can return `< 0.10` | Documented formula computed in R from `lillie.test` statistic |
| McNemar continuity-corrected χ² when `b = c` | `0` (correction cannot exceed discrepancy) | `mcnemar.test`: `1/(b + c)` | Documented formula in R; clarified in Guide |
| CMH continuity-corrected χ² when `|Σ(a_k − E_k)| < 0.5` | `0` (`max(0, |Δ| − 0.5)² / ΣV`, monotone in `|Δ|`) | `mantelhaen.test` drops Yates' 0.5 correction below `0.5`, creating a jump discontinuity | Documented monotone clamping in R; clarified in Guide |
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
| Poisson and negative binomial regression without finite estimates | "Warning" row (no convergence) | `glm` and `glm.nb` stop anywhere on the flat likelihood, with or without a warning | Rank of the design without the rows whose fitted count tends to 0: a lower rank means that some estimates are infinite |
| Negative binomial regression | Newton-Raphson on the coefficients and ln θ together, to `1e-9`; SE of θ at the final estimates | `MASS::glm.nb`: alternation stopped when θ changes by less than `1e-4`, SE of θ taken one iteration earlier | Likelihood maximized by `nlminb` from the `glm.nb` estimates, then Newton steps; SE from the observed information |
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
- OpenBLAS `dgemv` on Linux: vectorized matrix-vector products inside `glm.fit` (`fitted(fit)`) and `Z %*% g` can differ by 1 ULP between the SIMD main loop and scalar tail for identical covariate rows, breaking exact ties in ROC AUC and Harrell's C. The reference script computes linear predictors column-by-column in pure R (`linpred`) so identical rows receive bit-for-bit identical predictions.
- `lme4` with `bobyqa` in nested analyses: comparing deviances locates the optimum to about `1e-6` of `θ` (variances off by `1e-5`; *t* off in its fifth digit for nearly equal groups). The script refines it where the slope of `lme4`'s own deviance is zero and lets `lme4` rebuild the model there. Checked in 80-digit arithmetic; tolerances unchanged.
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
- `irr::icc` and `aov()` on heavily offset ratings (`~1e5`): rounding of raw sums of squares loses accuracy on mean squares; the script shifts the ratings matrix by its first entry (leaving every ICC invariant) before calling `irr::icc` and `aov()`.
- `mcr 1.3.3.1` (`calc_PaBa` C implementation): has an off-by-one upper-index check when the upper half-integer CI position equals `N + 0.5` (reading a zero past the sorted slopes array and producing an upper bound below the slope estimate), and encodes vertical ties (`dx = 0`) as `tan(π/2) ≈ 1.63e16` rather than `∞`. When either analytical CI index falls outside `[1, N]`, the script reports `(-Inf, Inf)`, matching Passing & Bablok (1983) and `mcr`'s documented unbounded convention.
- `stats::ks.test(..., exact = FALSE)`: R's `pkolmogorov_two_asymp` hardcodes `tol = 1e-6`, truncating the asymptotic Kolmogorov survival probability by up to `3e-5` near `H = 1`. The script computes the exact asymptotic Kolmogorov survival function to full double precision (matching `scipy.stats.kstwobign.sf`).
- `MASS::glm.nb` (NB2) on a few very large counts among zeros: `glm.fit` does not shorten steps that increase the deviance, so the fit can oscillate with period 2 and stop on a point that is not a maximum. With `y = 0 58 0 0 0 0 11 0 0 2 4 3` and `x = 1…12`, it returns `θ = 133440` (log likelihood `−109.1`), whereas the maximum is at `θ = 0.165946` (`−25.4923`), confirmed by `nlminb`. The script therefore maximizes the likelihood directly.
- `lm` on lines that fit closely (analysis of covariance with a residual noise of `1e-5` of the range): exact rational arithmetic on 428 such cases gave a relative error of up to `1.3e-8` on the *F* of the test of parallel lines (median `2.6e-11`), against `1.1e-9` (median `3.5e-12`) for Variance. The script adds one step of iterative refinement: the residuals recomputed from the coefficients are fitted again, and the covariate is tested on the deviations from the group means (`1.2e-9` off otherwise, when the groups are far apart). With a noise of `1e-5` of the range, both programs remain limited to about `1e-9` on the *F* of the slopes, whatever the method: the generated cases stop at `1e-4`.
- `DescTools::KendallTauB` (0.99.60) confidence interval is not symmetric under transposing X and Y when ties create unequal marginal totals (for example, on a 2×3 contingency table the 95% CI shifts from `[−0.2022, 0.6466]` to `[−0.2024, 0.6469]`), whereas on untied data and equal-column-marginal tables it agrees with the exact symmetric Brown–Benedetti (1977) / Agresti (2002) multinomial delta-method ASE to full machine precision. Variance implements the symmetric Brown–Benedetti formula (required for a symmetric correlation matrix), and `reference.R` computes the same symmetric ASE alongside `stats::cor.test(method = "kendall")`.
- `stats::factanal(..., factors = 1)` with its single default SMC start can stop at a suboptimal Heywood corner on weakly correlated multimodal correlation matrices (for example, on an 8-item near-noise matrix `χ² = 18.558` vs the global minimum `χ² = 17.452`). Both Variance and `reference.R` check multiple starts (and per-item boundary corners when a Heywood boundary is reached) to locate the global maximum-likelihood solution.
- R×C `fisher.test` (tables larger than 2×2): exact Freeman–Halton enumeration agrees with `stats::fisher.test()` to full double precision (`1e-9`) on every table within Variance's 250,000-node budget. When enumeration exceeds that budget (or R's FEXACT workspace), Variance falls back to fixed-seed Patefield (1981) Monte Carlo sampling (`B = 20,000`), and `reference.R` compares against exact `fisher.test` (or R's `simulate.p.value = TRUE, B = 50,000` on very large tables) within a `6·SE` sampling-error band.
- `DescTools::JonckheereTerpstraTest` (0.99.60): its compiled Fortran `jtpdf` subroutine returns out-of-range and negative exact P values on small untied designs (for example, `P = −0.1905` on three untied groups of 3 with `J = 25`, where the exact Harding convolution gives `16 / 1680 = 0.009524`), and its normal approximation omits the tie-variance correction on tied data. Variance implements exact Harding (1984) convolution (`N ≤ 100`, no ties) and the exact Kendall / Hollander–Wolfe tie-corrected variance otherwise; `reference.R` verifies `J` directly against `DescTools::JonckheereTerpstraTest(..., exact = FALSE)$statistic` and evaluates the exact Harding convolution (`dwilcox`) and tie-corrected normal P value.

### Comparator Refinements

The first version of the comparator scaled its absolute floor by the offset-to-range ratio for every quantity, inadvertently masking loss of precision on heavily offset data, including Variance defect #23 on NIST SmLs07–09 (where *F* was off by `6e-4`). The floor now depends strictly on each quantity's own scale: location quantities retain the largest absolute data value, whereas translation-invariant quantities (differences, SD, SS, statistics, *P*) use only the data range (or `1` for dimensionless quantities). Only against NIST certified values is the unavoidable `f64` input-rounding effect added.

For multiple-comparison CI bounds whose critical value comes from numerical integration (Tukey, Dunnett, Dunnett T3, Games-Howell), `bound = diff ± crit·SE`, so the `1e-6` numerical precision applies to the half-width: those bounds are scaled by the interval magnitude rather than the bound itself (which may lie near `0`, e.g., `2e-4` on a half-width of `1`). Multiplicative intervals (OR, RR, ratios) and closed-form critical values keep the bound's own scale.

A nonlinear fit is compared only when Variance's documented automatic initial values lead R's optimizer to the lowest minimum R finds across both those starts and the true parameters (and multiples thereof); otherwise the objective is multi-modal and the converged minimum depends on the starting point (an inherent property of local optimization noted in the Guide), so the case is marked "not covered". Profile-likelihood CI bounds are excluded in four regimes where no solver can determine them: `1/Y²` weighting (weighted SS has valleys where the curve crosses zero between points); target SS exceeding `11×` minimum SS (`F*/df > 10` at 1–2 df, entering degenerate regions); path-dependent bounds (chained search vs. best-fit restarts disagree); and bounds reached inside a degenerate valley (another parameter beyond `100·t*·SE`). Parameters and their bounds are scaled by their SE (`1e-5 SE`), since optimization stops near (not exactly at) the minimum.

Four additional scales were added with the expanded analysis suite: mixed-model Wald *F* (`z'z/q`, known to `2·√(F/q)` times fit precision, preventing false failures when `F ≈ 0`); matched three-way ANOVA mixed-model contrasts and CI bounds (scaled by SE, reported by R as `__mc_se`); standard-curve interpolated *X* and bounds (scaled by CI half-width, `__ix_scale`); and Poisson rate ratios (treated as exponentiated ratios). Mean-and-error tables (SD, SEM, %CV, with/without *N*, ± error, limits) were added as a new input table format.

The absolute floor (`1000·ε·n` for dimensionless quantities) could hide inaccurate ultra-small *P* values (such as `0` vs `1e-21`). A dedicated sweep over `P < 1e-10` uncovered defect #57. Remaining sub-`1e-17` differences occur only in extreme tails of the studentized range, correlation *P* when `r` rounds to `±1`, and the `2⁻⁶⁰` resolution of documented BKY *q*-value bisection, all of which display as `< 0.0001`.

Excluded generator combinations (uncomputable in IEEE 754 `f64` by any software): interactions or powers of a predictor near `1e9` in multiple linear regression (as in logistic regression); unstandardized correlation/cosine distances between rows when one variable is near `1e9` (all collapse to `0` within rounding); and clustering variables across only 2–4 rows (identical standardized columns yielding tied distances whose tie-breaking dictates the tree). In *k*-means, variables of magnitude `1e-8` are always standardized so the optimal partition remains unique.

