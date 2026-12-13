# Variance Verification Against Python (`NumPy` / `SciPy`)

This report verifies the standalone Python scripts exported by **Check in Python…** (`crates/variance-pyexport`) across all **61 covered analyses** (full 61 / 61 parity with Variance's analysis registry). It is intentionally separate from the differential validation against **R 4.6.2** and **NIST StRD** ([`REPORT.md`](REPORT.md)): here, every generated test case is exported to its real `.py` script and companion `.csv` file (alternating English and French comments, and both decimal-point `,` and decimal-comma `;` CSV formats), executed in Python with `NumPy` and `SciPy`, and checked row by row against Variance's computed results.

- **Reference stack:** Python 3.11.0, NumPy 2.4.6, SciPy 1.17.1
- **Pinned dependencies:** [`validation/python/requirements.txt`](python/requirements.txt)
- **Campaign parameters:** 61 covered analyses, seed `2026`, target count `3000`
- **Executed scripts:** **2,718** (1,363 English, 1,355 French; 908 with decimal comma / semicolon CSV)
- **Individual quantities compared:** **86,819**
- **Disagreements / errors:** **0** (**100.000%** agreement)
- **Cleanly declined (`OptionNotCovered` → Check in R):** 62 cases (93 degenerate cases refused by Variance)
- **Reproduce locally:** `VARIANCE_PYEXPORT_SEED=2026 VARIANCE_PYEXPORT_COUNT=3000 VARIANCE_PYEXPORT_REPORT=validation/PYTHON_REPORT.md cargo test --release -p variance-pyexport --test py_scripts -- --nocapture`

## Summary by Analysis

| Analysis ID | Analysis | Scripts run | Values compared | Declined (→ Check in R) | Disagreements | Agreement |
|---|---|---:|---:|---:|---:|---:|
| `ancova` | Analysis of Covariance (ANCOVA) | 49 | 3,473 | 0 | 0 | 100.000% |
| `anova1` | One-Way ANOVA | 112 | 2,579 | 19 | 0 | 100.000% |
| `anova2` | Two-Way ANOVA | 37 | 1,283 | 42 | 0 | 100.000% |
| `anova3` | Three-Way ANOVA | 63 | 5,855 | 0 | 0 | 100.000% |
| `auc` | Area Under Curve | 35 | 285 | 0 | 0 | 100.000% |
| `baseline` | Baseline Subtraction and Column Arithmetic | 27 | 680 | 0 | 0 | 100.000% |
| `bland_altman` | Bland-Altman Agreement | 48 | 528 | 0 | 0 | 100.000% |
| `ccc` | Lin's Concordance Correlation | 41 | 410 | 0 | 0 | 100.000% |
| `cmh` | Stratified 2×2 Tables (Cochran-Mantel-Haenszel) | 40 | 1,026 | 0 | 0 | 100.000% |
| `cochran_q` | Cochran's Q Test (Repeated Proportions) | 48 | 1,228 | 0 | 0 | 100.000% |
| `compare_expected` | Observed vs. Expected Frequencies | 27 | 229 | 0 | 0 | 100.000% |
| `contingency` | Contingency Table Tests | 76 | 837 | 0 | 0 | 100.000% |
| `correlation` | Correlation | 59 | 748 | 0 | 0 | 100.000% |
| `cox` | Cox Proportional Hazards Regression | 54 | 2,294 | 0 | 0 | 100.000% |
| `cronbach` | Cronbach's Alpha and McDonald's Omega | 51 | 919 | 0 | 0 | 100.000% |
| `deming` | Deming Regression | 47 | 609 | 0 | 0 | 100.000% |
| `descriptive` | Descriptive Statistics | 63 | 3,401 | 0 | 0 | 100.000% |
| `equivalence` | Equivalence and Non-Inferiority Tests | 43 | 1,261 | 0 | 0 | 100.000% |
| `extract` | Reshape Table | 18 | 576 | 0 | 0 | 100.000% |
| `fleiss_kappa` | Fleiss' Kappa (Several Raters) | 39 | 1,148 | 0 | 0 | 100.000% |
| `fraction_total` | Share of Total | 27 | 466 | 0 | 0 | 100.000% |
| `frequency` | Frequency Distribution | 35 | 1,239 | 0 | 0 | 100.000% |
| `hclust` | Hierarchical Clustering | 35 | 916 | 0 | 0 | 100.000% |
| `icc` | Intraclass Correlation (ICC) | 44 | 2,407 | 0 | 0 | 100.000% |
| `interpolate` | Standard Curve Interpolation | 44 | 1,689 | 0 | 0 | 100.000% |
| `kappa` | Cohen's Kappa (Two Raters) | 40 | 452 | 0 | 0 | 100.000% |
| `kmeans` | K-means Clustering | 27 | 2,158 | 0 | 0 | 100.000% |
| `linear` | Simple Linear Regression | 81 | 2,613 | 0 | 0 | 100.000% |
| `logistic_simple` | Simple Logistic Regression | 48 | 1,045 | 0 | 0 | 100.000% |
| `mcnemar` | McNemar's Test (Paired Proportions) | 35 | 461 | 0 | 0 | 100.000% |
| `monte_carlo` | Monte Carlo Simulation | 13 | 757 | 0 | 0 | 100.000% |
| `multiple_linear` | Multiple Linear Regression | 67 | 3,812 | 1 | 0 | 100.000% |
| `multiple_logistic` | Multiple Logistic Regression | 51 | 2,086 | 0 | 0 | 100.000% |
| `multiple_t` | Row-by-Row t Tests | 48 | 5,836 | 0 | 0 | 100.000% |
| `nested_anova` | Nested One-way ANOVA | 44 | 357 | 0 | 0 | 100.000% |
| `nested_t` | Nested t Test | 44 | 458 | 0 | 0 | 100.000% |
| `nonlin` | Nonlinear Regression | 71 | 2,124 | 0 | 0 | 100.000% |
| `normality` | Normality Tests | 67 | 1,096 | 0 | 0 | 100.000% |
| `normalize` | Normalize | 27 | 713 | 0 | 0 | 100.000% |
| `one_sample` | One-Sample Tests | 64 | 681 | 0 | 0 | 100.000% |
| `outliers` | Outlier Detection | 35 | 323 | 0 | 0 | 100.000% |
| `partial_corr` | Partial Correlation | 46 | 639 | 0 | 0 | 100.000% |
| `passing_bablok` | Passing-Bablok Regression | 40 | 594 | 0 | 0 | 100.000% |
| `pca` | Principal Component Analysis (PCA) | 45 | 2,436 | 0 | 0 | 100.000% |
| `plot_function` | Function Curve | 35 | 2,700 | 0 | 0 | 100.000% |
| `prune` | Thin Out Rows | 18 | 337 | 0 | 0 | 100.000% |
| `pstack` | Multiple P Values (FDR) | 27 | 523 | 0 | 0 | 100.000% |
| `roc` | ROC Curve | 47 | 3,463 | 0 | 0 | 100.000% |
| `roc_compare` | Compare ROC Curves (DeLong) | 53 | 2,006 | 0 | 0 | 100.000% |
| `row_stats` | Per-Row Summary | 27 | 560 | 0 | 0 | 100.000% |
| `select_transform` | Filter Rows and Compute Variables | 18 | 1,040 | 0 | 0 | 100.000% |
| `sim_column` | Random Groups | 18 | 165 | 0 | 0 | 100.000% |
| `sim_contingency` | Random 2×2 Table | 18 | 82 | 0 | 0 | 100.000% |
| `sim_xy` | Random XY Data | 18 | 258 | 0 | 0 | 100.000% |
| `smooth` | Curve Smoothing, Derivative and Integral | 39 | 1,081 | 0 | 0 | 100.000% |
| `spline` | Smoothing Curve (Spline, LOWESS) | 34 | 2,107 | 0 | 0 | 100.000% |
| `survival` | Survival Curves (Kaplan-Meier) | 89 | 3,718 | 0 | 0 | 100.000% |
| `transform` | Transform | 52 | 1,427 | 0 | 0 | 100.000% |
| `transform_conc` | Rescale X (Concentrations) | 18 | 347 | 0 | 0 | 100.000% |
| `transpose` | Transpose Table | 18 | 242 | 0 | 0 | 100.000% |
| `ttest` | Two-Group Comparisons | 134 | 2,036 | 0 | 0 | 100.000% |
| **Total (61 analyses)** | | **2,718** | **86,819** | **62** | **0** | **100.000%** |

## Comparison Rules & Tolerances

Each generated script embeds its own `close_enough(variance_val, python_val, rtol, atol)` checker (`|v − p| ≤ max(atol, rtol · max(|v|, |p|))`):

- **Default tolerance:** `rtol = 1e-4`, `atol = 1e-6` across general statistics and derived quantities, tightened to `1e-5` / `1e-6` (down to `1e-12` absolute on small P values) for exact tests, chi-square, post-hoc multiple comparisons, and nested REML.
- **Nonlinear regression (`nonlin`):** parameter estimates, standard errors, profile-likelihood confidence intervals, and interpolated unknown intervals scale with parameter SE / CI half-width (matching `variance-rexport`), accounting for Levenberg-Marquardt convergence precision.
- **Non-finite quantities:** `NaN` agrees with `NaN` (values Variance leaves blank as uncomputable must also be `NaN` in Python); infinities agree only with matching sign.

## Options Cleanly Declined (Pointing to Check in R)

When an analysis uses a specialized option that pure `NumPy` / `SciPy` cannot reproduce faithfully without extra dependencies, `variance-pyexport` returns `PyExportError::OptionNotCovered` with an explicit message directing the user to **Check in R…** (which covers all 61 analyses). Reasons exercised during this run:

- `anova1`: the mixed-effects model (REML) of repeated measures (Check in R reproduces it)
- `anova2`: two-way ANOVA with repeated measures (Check in R reproduces it)
- `multiple_linear`: a count regression fit that Variance flags as unreliable (no convergence or Poisson boundary)

## Tested Variants by Analysis

<details>
<summary><b>Analysis of Covariance (ANCOVA)</b> (<code>ancova</code>): 49 scripts, 3,473 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| all, bonferroni | 3 | 300 | 0 |
| all, fdr_bh | 2 | 198 | 0 |
| all, fdr_bky | 2 | 120 | 0 |
| all, fdr_by | 2 | 211 | 0 |
| all, fisher | 1 | 148 | 0 |
| all, hochberg | 1 | 43 | 0 |
| all, holm_sidak | 3 | 274 | 0 |
| all, sidak | 2 | 128 | 0 |
| all, tukey | 1 | 76 | 0 |
| control, bonferroni | 2 | 152 | 0 |
| control, fdr_bh | 2 | 109 | 0 |
| control, fdr_bky | 1 | 92 | 0 |
| control, fdr_by | 2 | 128 | 0 |
| control, fisher | 2 | 136 | 0 |
| control, hochberg | 2 | 142 | 0 |
| control, holm_sidak | 1 | 63 | 0 |
| control, sidak | 4 | 272 | 0 |
| no comparisons | 16 | 881 | 0 |

</details>

<details>
<summary><b>One-Way ANOVA</b> (<code>anova1</code>): 112 scripts, 2,579 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| Friedman | 6 | 41 | 0 |
| Friedman + bonferroni (all) | 1 | 18 | 0 |
| Friedman + dunnett (control) | 2 | 33 | 0 |
| Friedman + dunnett_t3 (control) | 1 | 6 | 0 |
| Friedman + fdr_by (control) | 1 | 9 | 0 |
| Friedman + fisher (all) | 1 | 18 | 0 |
| Friedman + fisher (control) | 1 | 12 | 0 |
| Friedman + hochberg (control) | 1 | 6 | 0 |
| Friedman + holm_sidak (all) | 1 | 6 | 0 |
| Friedman + trend | 6 | 33 | 0 |
| Jonckheere-Terpstra (decreasing) | 1 | 7 | 0 |
| Jonckheere-Terpstra (decreasing) + fdr_bh (control) | 1 | 19 | 0 |
| Jonckheere-Terpstra (decreasing) + games_howell (control) | 1 | 16 | 0 |
| Jonckheere-Terpstra (decreasing) + newman_keuls (control) | 1 | 7 | 0 |
| Jonckheere-Terpstra (decreasing) + trend | 1 | 7 | 0 |
| Jonckheere-Terpstra (increasing) + fdr_by (all) | 1 | 19 | 0 |
| Jonckheere-Terpstra (increasing) + games_howell (control) | 1 | 13 | 0 |
| Jonckheere-Terpstra (increasing) + trend | 2 | 13 | 0 |
| Jonckheere-Terpstra (two) + bonferroni (all) | 2 | 24 | 0 |
| Jonckheere-Terpstra (two) + newman_keuls (control) | 1 | 10 | 0 |
| Jonckheere-Terpstra (two) + sidak (control) | 1 | 16 | 0 |
| Kruskal-Wallis | 3 | 17 | 0 |
| Kruskal-Wallis + dunnett (all) | 1 | 11 | 0 |
| Kruskal-Wallis + fdr_bh (control) | 1 | 9 | 0 |
| Kruskal-Wallis + fdr_bky (control) | 1 | 12 | 0 |
| Kruskal-Wallis + fdr_by (all) | 2 | 29 | 0 |
| Kruskal-Wallis + fisher (all) | 2 | 65 | 0 |
| Kruskal-Wallis + games_howell (all) | 2 | 24 | 0 |
| Kruskal-Wallis + holm_sidak (all) | 1 | 18 | 0 |
| Kruskal-Wallis + trend | 6 | 38 | 0 |
| Kruskal-Wallis + tukey (control) | 1 | 9 | 0 |
| RM ANOVA (GG) | 2 | 34 | 0 |
| RM ANOVA (GG) + fdr_bh (control) | 1 | 23 | 0 |
| RM ANOVA (GG) + newman_keuls (control) | 1 | 29 | 0 |
| RM ANOVA (GG) + trend | 5 | 85 | 0 |
| RM ANOVA (GG) + tukey (all) | 1 | 41 | 0 |
| RM ANOVA (GG), log | 2 | 34 | 0 |
| RM ANOVA (GG), log + dunnett (control) | 1 | 33 | 0 |
| RM ANOVA (GG), log + fisher (control) | 1 | 57 | 0 |
| RM ANOVA (GG), log + holm_sidak (all) | 1 | 53 | 0 |
| RM ANOVA (uncorrected) | 1 | 17 | 0 |
| RM ANOVA (uncorrected) + fdr_by (control) | 1 | 41 | 0 |
| RM ANOVA (uncorrected) + hochberg (control) | 1 | 29 | 0 |
| RM ANOVA (uncorrected) + trend | 1 | 17 | 0 |
| RM ANOVA (uncorrected), log + hochberg (control) | 1 | 29 | 0 |
| Welch/Brown-Forsythe | 1 | 22 | 0 |
| Welch/Brown-Forsythe + bonferroni (control) | 1 | 42 | 0 |
| Welch/Brown-Forsythe + fdr_bh (all) | 1 | 86 | 0 |
| Welch/Brown-Forsythe + fdr_bh (control) | 1 | 44 | 0 |
| Welch/Brown-Forsythe + fdr_bky (control) | 2 | 76 | 0 |
| Welch/Brown-Forsythe + fdr_by (all) | 1 | 44 | 0 |
| Welch/Brown-Forsythe + trend | 7 | 202 | 0 |
| Welch/Brown-Forsythe, log | 1 | 26 | 0 |
| Welch/Brown-Forsythe, log + dunnett (control) | 2 | 132 | 0 |
| Welch/Brown-Forsythe, log + fdr_bh (all) | 1 | 116 | 0 |
| Welch/Brown-Forsythe, log + fdr_bky (all) | 1 | 32 | 0 |
| Welch/Brown-Forsythe, log + trend | 1 | 30 | 0 |
| ordinary | 4 | 72 | 0 |
| ordinary + bonferroni (all) | 2 | 68 | 0 |
| ordinary + dunnett_t3 (all) | 2 | 236 | 0 |
| ordinary + fdr_bh (control) | 1 | 42 | 0 |
| ordinary + fdr_by (all) | 1 | 36 | 0 |
| ordinary + sidak (all) | 1 | 42 | 0 |
| ordinary + trend | 2 | 40 | 0 |
| ordinary, log | 1 | 18 | 0 |
| ordinary, log + holm_sidak (control) | 1 | 24 | 0 |
| ordinary, log + trend | 3 | 62 | 0 |

</details>

<details>
<summary><b>Two-Way ANOVA</b> (<code>anova2</code>): 37 scripts, 1,283 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| additive model | 2 | 38 | 0 |
| additive model + bonferroni (main_cols, all) | 1 | 23 | 0 |
| additive model + bonferroni (main_rows, per_row) | 1 | 23 | 0 |
| additive model + bonferroni (within_cols, per_row) | 1 | 91 | 0 |
| additive model + bonferroni (within_rows, all) | 1 | 67 | 0 |
| additive model + fdr_bh (within_cols, all) | 1 | 25 | 0 |
| additive model + fdr_bky (main_rows, per_row) | 1 | 31 | 0 |
| additive model + fdr_bky (within_cols, all) | 1 | 23 | 0 |
| additive model + fdr_bky (within_rows, all) | 1 | 23 | 0 |
| additive model + fisher (main_cols, per_row) | 1 | 31 | 0 |
| additive model + fisher (main_rows, all) | 1 | 23 | 0 |
| additive model + hochberg (main_cols, all) | 1 | 31 | 0 |
| additive model + hochberg (main_rows, per_row) | 1 | 25 | 0 |
| additive model + hochberg (within_cols, per_row) | 1 | 27 | 0 |
| additive model + hochberg (within_rows, per_row) | 1 | 43 | 0 |
| additive model + holm_sidak (main_rows, per_row) | 1 | 25 | 0 |
| additive model + holm_sidak (within_cols, all) | 1 | 37 | 0 |
| additive model + holm_sidak (within_rows, all) | 1 | 23 | 0 |
| additive model + sidak (main_cols, per_row) | 1 | 31 | 0 |
| additive model + sidak (within_cols, per_row) | 1 | 55 | 0 |
| additive model + tukey (main_rows, per_row) | 1 | 43 | 0 |
| full model | 4 | 97 | 0 |
| full model + bonferroni (main_cols, per_row) | 1 | 38 | 0 |
| full model + bonferroni (within_cols, per_row) | 1 | 28 | 0 |
| full model + fdr_bh (main_rows, all) | 1 | 38 | 0 |
| full model + fdr_bh (main_rows, per_row) | 1 | 28 | 0 |
| full model + fdr_bky (main_rows, per_row) | 1 | 38 | 0 |
| full model + fisher (main_cols, all) | 1 | 50 | 0 |
| full model + holm_sidak (within_cols, all) | 1 | 50 | 0 |
| full model + holm_sidak (within_rows, per_row) | 1 | 50 | 0 |
| full model + sidak (main_cols, per_row) | 1 | 20 | 0 |
| full model + tukey (within_cols, all) | 1 | 34 | 0 |
| full model + tukey (within_rows, per_row) | 1 | 74 | 0 |

</details>

<details>
<summary><b>Three-Way ANOVA</b> (<code>anova3</code>): 63 scripts, 5,855 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| 2×2×2, full model | 1 | 47 | 0 |
| 2×2×2, full model + dunnett (rows), consolidate b | 1 | 66 | 0 |
| 2×2×2, full model + hochberg (all) | 1 | 118 | 0 |
| 2×2×2, full model + tukey (rows) | 1 | 66 | 0 |
| 2×2×2, full model + tukey (rows_control) | 1 | 66 | 0 |
| 2×2×2, full model, consolidate c | 1 | 62 | 0 |
| 2×2×2, full model, matched A | 1 | 40 | 0 |
| 2×2×2, full model, matched A + bonferroni (control) | 1 | 68 | 0 |
| 2×2×2, full model, matched A + tukey (all), consolidate c | 1 | 152 | 0 |
| 2×2×2, full model, matched B + fdr_bh (control) | 1 | 54 | 0 |
| 2×2×2, full model, matched B + holm_sidak (rows_control) | 1 | 42 | 0 |
| 2×2×2, full model, matched C + sidak (one_factor) | 1 | 88 | 0 |
| 2×2×2, full model, matched C, consolidate c | 1 | 40 | 0 |
| 2×2×2, main effects, matched A + tukey (control), consolidate b | 1 | 52 | 0 |
| 2×2×2, main effects, matched B + sidak (rows) | 1 | 28 | 0 |
| 2×2×3, full model + fisher (below), consolidate b | 1 | 90 | 0 |
| 2×2×3, full model + tukey (below) | 1 | 90 | 0 |
| 2×2×3, full model, matched B + fdr_bky (rows_control), consolidate b | 1 | 46 | 0 |
| 2×2×3, full model, matched C | 1 | 44 | 0 |
| 2×2×3, full model, matched C + holm_sidak (below) | 1 | 56 | 0 |
| 2×2×3, main effects + dunnett (one_factor) | 1 | 134 | 0 |
| 2×2×3, main effects, matched A + dunnett (below) | 1 | 52 | 0 |
| 2×2×3, main effects, matched B + fisher (rows_control) | 1 | 32 | 0 |
| 2×3×2, full model + fdr_bky (all) | 1 | 198 | 0 |
| 2×3×2, full model + fdr_bky (one_factor) | 1 | 114 | 0 |
| 2×3×2, full model + sidak (rows) | 1 | 70 | 0 |
| 2×3×2, full model + tukey (rows) | 1 | 70 | 0 |
| 2×3×2, full model, matched B + bonferroni (below) | 1 | 68 | 0 |
| 2×3×2, full model, matched B + dunnett (rows_control), consolidate c | 1 | 48 | 0 |
| 2×3×2, full model, matched C + fdr_bky (control) | 1 | 66 | 0 |
| 2×3×2, full model, matched C + sidak (rows_control) | 1 | 48 | 0 |
| 2×3×2, main effects + fdr_bh (control), consolidate c | 1 | 60 | 0 |
| 2×3×2, main effects + hochberg (below) | 1 | 50 | 0 |
| 2×3×2, main effects + holm_sidak (all), consolidate b | 1 | 170 | 0 |
| 2×3×2, main effects, matched A + hochberg (control), consolidate b | 1 | 50 | 0 |
| 2×3×2, main effects, matched B + tukey (one_factor), consolidate c | 1 | 124 | 0 |
| 2×3×2, main effects, matched B, consolidate b | 1 | 28 | 0 |
| 2×3×2, main effects, matched C + sidak (rows) | 1 | 32 | 0 |
| 3×2×2, full model + bonferroni (one_factor), consolidate c | 1 | 162 | 0 |
| 3×2×2, full model + dunnett (control) | 1 | 110 | 0 |
| 3×2×2, full model + fdr_bh (one_factor) | 1 | 114 | 0 |
| 3×2×2, full model + fdr_bh (rows_control) | 1 | 70 | 0 |
| 3×2×2, full model + holm_sidak (control), consolidate c | 1 | 88 | 0 |
| 3×2×2, full model + tukey (below), consolidate b | 1 | 82 | 0 |
| 3×2×2, full model, matched C + fisher (all) | 1 | 308 | 0 |
| 3×2×2, full model, matched C + hochberg (all), consolidate c | 1 | 176 | 0 |
| 3×2×2, full model, matched C, consolidate b | 1 | 44 | 0 |
| 3×2×2, main effects | 1 | 38 | 0 |
| 3×2×2, main effects + sidak (control), consolidate c | 1 | 82 | 0 |
| 3×2×2, main effects, matched A + fisher (all), consolidate b | 1 | 292 | 0 |
| 3×2×3, full model + bonferroni (rows), consolidate c | 1 | 84 | 0 |
| 3×2×3, full model + hochberg (one_factor) | 1 | 162 | 0 |
| 3×2×3, full model + sidak (rows_control) | 1 | 80 | 0 |
| 3×2×3, full model, matched A + tukey (rows_control), consolidate c | 1 | 58 | 0 |
| 3×2×3, full model, matched B + holm_sidak (rows), consolidate c | 1 | 56 | 0 |
| 3×2×3, main effects, consolidate c | 1 | 44 | 0 |
| 3×2×3, main effects, matched C + bonferroni (all) | 1 | 646 | 0 |
| 3×3×2, full model, matched A + fdr_bky (one_factor), consolidate b | 1 | 140 | 0 |
| 3×3×2, full model, matched A + sidak (below), consolidate c | 1 | 74 | 0 |
| 3×3×2, full model, matched C + dunnett (below) | 1 | 74 | 0 |
| 3×3×2, main effects + fisher (rows) | 1 | 56 | 0 |
| 3×3×2, main effects, matched A + fdr_bh (below), consolidate b | 1 | 46 | 0 |
| 3×3×2, main effects, matched B + hochberg (rows), consolidate b | 1 | 40 | 0 |

</details>

<details>
<summary><b>Area Under Curve</b> (<code>auc</code>): 35 scripts, 285 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| baseline first | 11 | 95 | 0 |
| baseline last | 13 | 95 | 0 |
| baseline value | 11 | 95 | 0 |

</details>

<details>
<summary><b>Baseline Subtraction and Column Arithmetic</b> (<code>baseline</code>): 27 scripts, 680 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| column, difference (first_row) | 1 | 35 | 0 |
| column, difference (first_rows) | 1 | 20 | 0 |
| column, percent (last_row) | 1 | 38 | 0 |
| column, percent_diff (last_row) | 1 | 26 | 0 |
| column, product (column) | 1 | 8 | 0 |
| column, sum (column) | 1 | 4 | 0 |
| grouped, difference (column) | 1 | 16 | 0 |
| grouped, difference (last_row) | 1 | 11 | 0 |
| grouped, mean_cv_n, percent_diff (first_row) | 1 | 18 | 0 |
| grouped, product (first_rows) | 1 | 29 | 0 |
| grouped, ratio (column) | 1 | 13 | 0 |
| grouped, replicates, percent (column) | 1 | 20 | 0 |
| grouped, replicates, percent (last_rows) | 1 | 44 | 0 |
| grouped, replicates, ratio (column) | 1 | 6 | 0 |
| xy, mean_sem, ratio (last_row) | 1 | 26 | 0 |
| xy, percent (column) | 1 | 13 | 0 |
| xy, product (first_rows) | 1 | 29 | 0 |
| xy, ratio (first_rows) | 1 | 33 | 0 |
| xy, ratio (last_rows) | 1 | 49 | 0 |
| xy, replicates, percent (first_rows) | 1 | 33 | 0 |
| xy, replicates, percent_diff (column) | 1 | 29 | 0 |
| xy, replicates, percent_diff (first_row) | 1 | 27 | 0 |
| xy, replicates, percent_diff (last_rows) | 1 | 9 | 0 |
| xy, replicates, product (column) | 1 | 6 | 0 |
| xy, replicates, sum (column) | 1 | 47 | 0 |
| xy, replicates, sum (first_row) | 1 | 54 | 0 |
| xy, sum (last_row) | 1 | 37 | 0 |

</details>

<details>
<summary><b>Bland-Altman Agreement</b> (<code>bland_altman</code>): 48 scripts, 528 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| diff | 12 | 132 | 0 |
| diff_ba | 11 | 121 | 0 |
| percent | 14 | 154 | 0 |
| ratio | 11 | 121 | 0 |

</details>

<details>
<summary><b>Lin's Concordance Correlation</b> (<code>ccc</code>): 41 scripts, 410 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| 90% CI | 12 | 120 | 0 |
| 95% CI | 16 | 160 | 0 |
| 99% CI | 13 | 130 | 0 |

</details>

<details>
<summary><b>Stratified 2×2 Tables (Cochran-Mantel-Haenszel)</b> (<code>cmh</code>): 40 scripts, 1,026 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| heterogeneous (counts, cc, tarone) | 1 | 27 | 0 |
| heterogeneous (counts, nocc, bd) | 1 | 27 | 0 |
| heterogeneous (raw, cc, tarone) | 1 | 30 | 0 |
| heterogeneous (raw, nocc, bd) | 1 | 27 | 0 |
| homogeneous (counts, cc, bd) | 1 | 30 | 0 |
| homogeneous (counts, nocc, tarone) | 1 | 21 | 0 |
| homogeneous (raw, cc, bd) | 1 | 21 | 0 |
| homogeneous (raw, nocc, tarone) | 1 | 27 | 0 |
| missing (counts, cc, tarone) | 1 | 33 | 0 |
| missing (counts, nocc, bd) | 1 | 27 | 0 |
| missing (counts, nocc, tarone) | 3 | 90 | 0 |
| missing (raw, nocc, bd) | 1 | 24 | 0 |
| null (counts, nocc, bd) | 1 | 27 | 0 |
| null (raw, cc, bd) | 2 | 54 | 0 |
| null (raw, cc, tarone) | 2 | 45 | 0 |
| null (raw, nocc, bd) | 1 | 21 | 0 |
| simpson (counts, cc, tarone) | 1 | 21 | 0 |
| simpson (counts, nocc, bd) | 1 | 27 | 0 |
| simpson (raw, cc, tarone) | 1 | 32 | 0 |
| simpson (raw, nocc, bd) | 1 | 30 | 0 |
| small (counts, cc, bd) | 2 | 40 | 0 |
| small (counts, nocc, bd) | 1 | 21 | 0 |
| small (counts, nocc, tarone) | 1 | 21 | 0 |
| small (raw, nocc, tarone) | 1 | 20 | 0 |
| sparse (counts, cc, bd) | 1 | 32 | 0 |
| sparse (counts, nocc, bd) | 1 | 24 | 0 |
| sparse (counts, nocc, tarone) | 1 | 29 | 0 |
| sparse (raw, cc, bd) | 1 | 23 | 0 |
| sparse (raw, nocc, tarone) | 2 | 55 | 0 |
| zero_margin (counts, cc, bd) | 1 | 24 | 0 |
| zero_margin (counts, cc, tarone) | 1 | 27 | 0 |
| zero_margin (counts, nocc, tarone) | 1 | 27 | 0 |
| zero_margin (raw, nocc, bd) | 1 | 21 | 0 |
| zero_margin (raw, nocc, tarone) | 1 | 21 | 0 |

</details>

<details>
<summary><b>Cochran's Q Test (Repeated Proportions)</b> (<code>cochran_q</code>): 48 scripts, 1,228 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| common (chi/bonferroni) | 2 | 82 | 0 |
| common (chi_cc/fdr_bh) | 1 | 53 | 0 |
| common (chi_cc/holm) | 1 | 29 | 0 |
| common (exact/holm_sidak) | 1 | 53 | 0 |
| common (exact/none) | 1 | 53 | 0 |
| common (omnibus) | 1 | 20 | 0 |
| missing (chi/holm_sidak) | 1 | 29 | 0 |
| missing (exact/none) | 1 | 20 | 0 |
| missing (omnibus) | 4 | 59 | 0 |
| moderate (chi/holm_sidak) | 1 | 20 | 0 |
| moderate (chi_cc/fdr_bh) | 1 | 40 | 0 |
| moderate (exact/holm) | 1 | 40 | 0 |
| moderate (exact/none) | 1 | 29 | 0 |
| moderate (omnibus) | 3 | 60 | 0 |
| null (chi/none) | 1 | 40 | 0 |
| null (chi_cc/holm) | 1 | 29 | 0 |
| null (omnibus) | 4 | 83 | 0 |
| rare (chi_cc/bonferroni) | 1 | 29 | 0 |
| rare (chi_cc/none) | 1 | 53 | 0 |
| rare (exact/holm) | 1 | 29 | 0 |
| rare (omnibus) | 3 | 57 | 0 |
| small (chi/bonferroni) | 1 | 29 | 0 |
| small (exact/none) | 1 | 29 | 0 |
| small (omnibus) | 3 | 42 | 0 |
| strong (chi/holm) | 1 | 40 | 0 |
| strong (chi_cc/bonferroni) | 1 | 29 | 0 |
| strong (chi_cc/fdr_bh) | 1 | 29 | 0 |
| strong (exact/none) | 1 | 29 | 0 |
| strong (omnibus) | 1 | 20 | 0 |
| two_cond (chi_cc/none) | 1 | 13 | 0 |
| two_cond (exact/bonferroni) | 1 | 13 | 0 |
| two_cond (exact/fdr_bh) | 1 | 13 | 0 |
| two_cond (exact/none) | 1 | 13 | 0 |
| two_cond (omnibus) | 2 | 22 | 0 |

</details>

<details>
<summary><b>Observed vs. Expected Frequencies</b> (<code>compare_expected</code>): 27 scripts, 229 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| 2 categories, auto | 6 | 30 | 0 |
| 2 categories, binomial | 5 | 25 | 0 |
| 2 categories, chi | 4 | 28 | 0 |
| 3 categories, auto | 1 | 9 | 0 |
| 3 categories, chi | 2 | 18 | 0 |
| 4 categories, auto | 1 | 11 | 0 |
| 4 categories, chi | 3 | 33 | 0 |
| 6 categories, auto | 2 | 30 | 0 |
| 6 categories, chi | 3 | 45 | 0 |

</details>

<details>
<summary><b>Contingency Table Tests</b> (<code>contingency</code>): 76 scripts, 837 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| 2x2 auto | 10 | 122 | 0 |
| 2x2 chi | 7 | 125 | 0 |
| 2x2 chi_yates | 11 | 197 | 0 |
| 2x2 fisher | 7 | 78 | 0 |
| rx2 auto | 4 | 44 | 0 |
| rx2 chi | 5 | 59 | 0 |
| rx2 chi_yates | 5 | 59 | 0 |
| rx2 fisher | 3 | 3 | 0 |
| rx2 trend | 8 | 16 | 0 |
| rxc auto | 2 | 24 | 0 |
| rxc chi | 5 | 68 | 0 |
| rxc chi_yates | 3 | 36 | 0 |
| rxc fisher | 6 | 6 | 0 |

</details>

<details>
<summary><b>Correlation</b> (<code>correlation</code>): 59 scripts, 748 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| Kendall (XY) | 8 | 73 | 0 |
| Kendall (matrix) | 10 | 180 | 0 |
| Pearson (XY) | 12 | 89 | 0 |
| Pearson (matrix) | 8 | 168 | 0 |
| Spearman (XY) | 9 | 70 | 0 |
| Spearman (matrix) | 12 | 168 | 0 |

</details>

<details>
<summary><b>Cox Proportional Hazards Regression</b> (<code>cox</code>): 54 scripts, 2,294 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| breslow ties, 1 covariates | 9 | 270 | 0 |
| breslow ties, 1 covariates + group | 1 | 54 | 0 |
| breslow ties, 2 covariates | 6 | 174 | 0 |
| breslow ties, 2 covariates + group | 4 | 199 | 0 |
| breslow ties, 3 covariates | 4 | 162 | 0 |
| breslow ties, 3 covariates + group | 2 | 81 | 0 |
| efron ties, 1 covariates | 3 | 90 | 0 |
| efron ties, 1 covariates + group | 4 | 216 | 0 |
| efron ties, 2 covariates | 1 | 42 | 0 |
| efron ties, 2 covariates + group | 8 | 390 | 0 |
| efron ties, 3 covariates | 8 | 379 | 0 |
| efron ties, 3 covariates + group | 4 | 237 | 0 |

</details>

<details>
<summary><b>Cronbach's Alpha and McDonald's Omega</b> (<code>cronbach</code>): 51 scripts, 919 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| collinear (reverse=auto) | 3 | 43 | 0 |
| collinear (reverse=none) | 2 | 30 | 0 |
| heywood (reverse=auto) | 2 | 38 | 0 |
| heywood (reverse=none) | 2 | 46 | 0 |
| likert (reverse=auto) | 2 | 38 | 0 |
| likert (reverse=none) | 3 | 55 | 0 |
| missing (reverse=auto) | 4 | 86 | 0 |
| missing (reverse=none) | 4 | 90 | 0 |
| offset (reverse=auto) | 2 | 32 | 0 |
| offset (reverse=none) | 4 | 60 | 0 |
| reversed (reverse=auto) | 1 | 13 | 0 |
| reversed (reverse=none) | 4 | 90 | 0 |
| skewed (reverse=auto) | 3 | 69 | 0 |
| skewed (reverse=none) | 2 | 40 | 0 |
| two_items (reverse=auto) | 2 | 14 | 0 |
| two_items (reverse=none) | 3 | 21 | 0 |
| unidimensional (reverse=auto) | 2 | 44 | 0 |
| unidimensional (reverse=none) | 1 | 13 | 0 |
| weak (reverse=auto) | 2 | 46 | 0 |
| weak (reverse=none) | 3 | 51 | 0 |

</details>

<details>
<summary><b>Deming Regression</b> (<code>deming</code>): 47 scripts, 609 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| equal errors | 22 | 290 | 0 |
| known errors (SD ratio 0.25) | 3 | 39 | 0 |
| known errors (SD ratio 1) | 13 | 180 | 0 |
| known errors (SD ratio 4) | 9 | 100 | 0 |

</details>

<details>
<summary><b>Descriptive Statistics</b> (<code>descriptive</code>): 63 scripts, 3,401 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| standard | 33 | 1,769 | 0 |
| with 10th/90th percentiles | 30 | 1,632 | 0 |

</details>

<details>
<summary><b>Equivalence and Non-Inferiority Tests</b> (<code>equivalence</code>): 43 scripts, 1,261 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| equivalence, one_sample, difference | 4 | 140 | 0 |
| equivalence, one_sample, ratio | 3 | 117 | 0 |
| equivalence, paired, difference | 1 | 15 | 0 |
| equivalence, welch, difference | 1 | 16 | 0 |
| equivalence, welch, ratio | 1 | 45 | 0 |
| non-inferiority, equal, difference | 3 | 78 | 0 |
| non-inferiority, equal, ratio | 5 | 132 | 0 |
| non-inferiority, one_sample, difference | 6 | 176 | 0 |
| non-inferiority, one_sample, ratio | 2 | 80 | 0 |
| non-inferiority, paired, difference | 7 | 180 | 0 |
| non-inferiority, paired, ratio | 4 | 77 | 0 |
| non-inferiority, welch, difference | 5 | 169 | 0 |
| non-inferiority, welch, ratio | 1 | 36 | 0 |

</details>

<details>
<summary><b>Reshape Table</b> (<code>extract</code>): 18 scripts, 576 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| column table | 11 | 350 | 0 |
| xy table | 7 | 226 | 0 |

</details>

<details>
<summary><b>Fleiss' Kappa (Several Raters)</b> (<code>fleiss_kappa</code>): 39 scripts, 1,148 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| 2 raters × 2 categories | 1 | 22 | 0 |
| 2 raters × 3 categories | 3 | 81 | 0 |
| 2 raters × 4 categories | 2 | 64 | 0 |
| 2 raters × 5 categories | 2 | 74 | 0 |
| 3 raters × 3 categories | 4 | 103 | 0 |
| 3 raters × 4 categories | 3 | 96 | 0 |
| 3 raters × 5 categories | 4 | 148 | 0 |
| 4 raters × 2 categories | 4 | 88 | 0 |
| 4 raters × 3 categories | 1 | 27 | 0 |
| 4 raters × 4 categories | 1 | 32 | 0 |
| 4 raters × 5 categories | 2 | 74 | 0 |
| 6 raters × 2 categories | 3 | 66 | 0 |
| 6 raters × 3 categories | 2 | 54 | 0 |
| 6 raters × 4 categories | 2 | 64 | 0 |
| 6 raters × 5 categories | 1 | 37 | 0 |
| 8 to 20 raters × 2 categories | 1 | 22 | 0 |
| 8 to 20 raters × 3 categories | 1 | 27 | 0 |
| 8 to 20 raters × 4 categories | 1 | 32 | 0 |
| 8 to 20 raters × 5 categories | 1 | 37 | 0 |

</details>

<details>
<summary><b>Share of Total</b> (<code>fraction_total</code>): 27 scripts, 466 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| column total | 12 | 296 | 0 |
| grand total | 8 | 77 | 0 |
| row total | 7 | 93 | 0 |

</details>

<details>
<summary><b>Frequency Distribution</b> (<code>frequency</code>): 35 scripts, 1,239 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| auto bins | 18 | 502 | 0 |
| none bins | 10 | 408 | 0 |
| width bins | 7 | 329 | 0 |

</details>

<details>
<summary><b>Hierarchical Clustering</b> (<code>hclust</code>): 35 scripts, 916 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| centroid of columns, manhattan, standardize | 1 | 14 | 0 |
| centroid of columns, minkowski, none | 1 | 8 | 0 |
| centroid of rows, cosine, standardize | 1 | 24 | 0 |
| centroid of rows, euclidean, center | 1 | 17 | 0 |
| centroid of rows, pearson, standardize | 1 | 29 | 0 |
| complete of columns, cosine, center | 1 | 10 | 0 |
| complete of columns, minkowski, standardize | 1 | 14 | 0 |
| complete of rows, manhattan, center | 1 | 37 | 0 |
| complete of rows, minkowski, none | 1 | 15 | 0 |
| group_average of columns, euclidean, none | 1 | 8 | 0 |
| group_average of columns, pearson, none | 1 | 13 | 0 |
| group_average of rows, cosine, center | 1 | 54 | 0 |
| group_average of rows, euclidean, standardize | 2 | 79 | 0 |
| median of columns, cosine, none | 1 | 9 | 0 |
| median of rows, cosine, standardize | 1 | 35 | 0 |
| median of rows, euclidean, standardize | 1 | 6 | 0 |
| median of rows, manhattan, standardize | 1 | 44 | 0 |
| median of rows, minkowski, center | 1 | 23 | 0 |
| median of rows, pearson, none | 1 | 60 | 0 |
| simple_average of columns, manhattan, none | 1 | 9 | 0 |
| simple_average of columns, minkowski, none | 1 | 13 | 0 |
| simple_average of rows, cosine, standardize | 1 | 48 | 0 |
| simple_average of rows, euclidean, standardize | 1 | 61 | 0 |
| simple_average of rows, manhattan, none | 1 | 48 | 0 |
| simple_average of rows, pearson, center | 1 | 50 | 0 |
| single of columns, pearson, standardize | 1 | 11 | 0 |
| single of rows, euclidean, center | 1 | 28 | 0 |
| single of rows, euclidean, none | 1 | 10 | 0 |
| single of rows, euclidean, standardize | 1 | 61 | 0 |
| ward of columns, euclidean, center | 1 | 10 | 0 |
| ward of columns, manhattan, standardize | 1 | 13 | 0 |
| ward of rows, cosine, none | 1 | 5 | 0 |
| ward of rows, minkowski, standardize | 1 | 41 | 0 |
| ward of rows, pearson, center | 1 | 9 | 0 |

</details>

<details>
<summary><b>Intraclass Correlation (ICC)</b> (<code>icc</code>): 44 scripts, 2,407 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| oneway, average | 6 | 324 | 0 |
| oneway, single | 7 | 378 | 0 |
| twoway_mixed, agreement, average | 5 | 275 | 0 |
| twoway_mixed, agreement, single | 3 | 165 | 0 |
| twoway_mixed, consistency, average | 4 | 220 | 0 |
| twoway_mixed, consistency, single | 4 | 220 | 0 |
| twoway_random, agreement, average | 3 | 165 | 0 |
| twoway_random, agreement, single | 5 | 275 | 0 |
| twoway_random, consistency, average | 2 | 110 | 0 |
| twoway_random, consistency, single | 5 | 275 | 0 |

</details>

<details>
<summary><b>Standard Curve Interpolation</b> (<code>interpolate</code>): 44 scripts, 1,689 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| 4pl, 1 unknowns | 1 | 25 | 0 |
| 4pl, 1 unknowns, 1/Y² | 1 | 49 | 0 |
| 4pl, 2 unknowns | 3 | 117 | 0 |
| 4pl, 3 unknowns | 6 | 246 | 0 |
| 4pl, 3 unknowns, 1/Y² | 2 | 63 | 0 |
| 4pl, 4 unknowns | 5 | 304 | 0 |
| 4pl, 4 unknowns, 1/Y² | 1 | 69 | 0 |
| hyperbola, 2 unknowns | 4 | 131 | 0 |
| hyperbola, 4 unknowns | 4 | 149 | 0 |
| line, 1 unknowns | 2 | 76 | 0 |
| line, 1 unknowns, 1/Y² | 1 | 19 | 0 |
| line, 2 unknowns | 2 | 43 | 0 |
| line, 2 unknowns, 1/Y² | 2 | 69 | 0 |
| line, 4 unknowns | 1 | 62 | 0 |
| line, 4 unknowns, 1/Y² | 1 | 28 | 0 |
| quadratic, 1 unknowns | 1 | 21 | 0 |
| quadratic, 1 unknowns, 1/Y² | 1 | 23 | 0 |
| quadratic, 2 unknowns | 1 | 24 | 0 |
| quadratic, 2 unknowns, 1/Y² | 2 | 73 | 0 |
| quadratic, 3 unknowns, 1/Y² | 1 | 31 | 0 |
| quadratic, 4 unknowns | 1 | 35 | 0 |
| quadratic, 4 unknowns, 1/Y² | 1 | 32 | 0 |

</details>

<details>
<summary><b>Cohen's Kappa (Two Raters)</b> (<code>kappa</code>): 40 scripts, 452 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| 2×2, linear | 4 | 42 | 0 |
| 2×2, none | 4 | 48 | 0 |
| 2×2, quadratic | 4 | 44 | 0 |
| 3×3, linear | 4 | 44 | 0 |
| 3×3, none | 2 | 24 | 0 |
| 3×3, quadratic | 4 | 44 | 0 |
| 4×4, linear | 3 | 33 | 0 |
| 4×4, none | 4 | 48 | 0 |
| 4×4, quadratic | 1 | 11 | 0 |
| 5×5, linear | 3 | 33 | 0 |
| 5×5, none | 4 | 48 | 0 |
| 5×5, quadratic | 3 | 33 | 0 |

</details>

<details>
<summary><b>K-means Clustering</b> (<code>kmeans</code>): 27 scripts, 2,158 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| 2 groups, k = 1, hartigan, center | 1 | 27 | 0 |
| 2 groups, k = 1, hartigan, standardize | 1 | 51 | 0 |
| 2 groups, k = 1, lloyd, standardize | 2 | 137 | 0 |
| 2 groups, k = 1, macqueen, center | 1 | 52 | 0 |
| 2 groups, k = 2, hartigan, standardize | 2 | 103 | 0 |
| 2 groups, k = 2, lloyd, none | 1 | 52 | 0 |
| 2 groups, k = 2, lloyd, standardize | 1 | 54 | 0 |
| 2 groups, k = 2, macqueen, standardize | 1 | 50 | 0 |
| 3 groups, k = 1, hartigan, none | 2 | 119 | 0 |
| 3 groups, k = 3, hartigan, standardize | 1 | 75 | 0 |
| 3 groups, k = 3, lloyd, center | 1 | 81 | 0 |
| 3 groups, k = 3, lloyd, none | 1 | 60 | 0 |
| 3 groups, k = 3, macqueen, center | 1 | 78 | 0 |
| 3 groups, k = 3, macqueen, standardize | 1 | 126 | 0 |
| 4 groups, k = 1, lloyd, standardize | 2 | 223 | 0 |
| 4 groups, k = 1, macqueen, none | 2 | 241 | 0 |
| 4 groups, k = 4, hartigan, center | 1 | 112 | 0 |
| 4 groups, k = 4, lloyd, none | 1 | 107 | 0 |
| 4 groups, k = 4, lloyd, standardize | 3 | 299 | 0 |
| 4 groups, k = 4, macqueen, standardize | 1 | 111 | 0 |

</details>

<details>
<summary><b>Simple Linear Regression</b> (<code>linear</code>): 81 scripts, 2,613 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| free | 11 | 297 | 0 |
| free + comparison of lines | 5 | 217 | 0 |
| free + comparison of lines, means of replicates | 5 | 225 | 0 |
| free + comparison of lines, replicates | 6 | 274 | 0 |
| free, means of replicates | 8 | 203 | 0 |
| free, replicates | 6 | 98 | 0 |
| through a point | 11 | 406 | 0 |
| through a point, means of replicates | 13 | 358 | 0 |
| through a point, replicates | 16 | 535 | 0 |

</details>

<details>
<summary><b>Simple Logistic Regression</b> (<code>logistic_simple</code>): 48 scripts, 1,045 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| slope 0 | 10 | 227 | 0 |
| slope 0.5 | 10 | 234 | 0 |
| slope 1 | 9 | 200 | 0 |
| slope 2 | 9 | 229 | 0 |
| slope 4 | 10 | 155 | 0 |

</details>

<details>
<summary><b>McNemar's Test (Paired Proportions)</b> (<code>mcnemar</code>): 35 scripts, 461 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| chi-square | 11 | 144 | 0 |
| chi-square (corrected) | 11 | 145 | 0 |
| exact | 13 | 172 | 0 |

</details>

<details>
<summary><b>Monte Carlo Simulation</b> (<code>monte_carlo</code>): 13 scripts, 757 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| contingency power (high) | 2 | 50 | 0 |
| contingency power (moderate) | 2 | 50 | 0 |
| contingency power (null) | 3 | 75 | 0 |
| t-test power (high) | 3 | 291 | 0 |
| t-test power (moderate) | 1 | 97 | 0 |
| t-test power (null) | 2 | 194 | 0 |

</details>

<details>
<summary><b>Multiple Linear Regression</b> (<code>multiple_linear</code>): 67 scripts, 3,812 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| Poisson | 1 | 47 | 0 |
| Poisson + group | 1 | 47 | 0 |
| Poisson + group, Age near 1e9 | 1 | 56 | 0 |
| Poisson + group, terms (triple) | 1 | 101 | 0 |
| Poisson, comparison, Age near 1e9 | 1 | 35 | 0 |
| Poisson, interactions | 1 | 38 | 0 |
| Poisson, interactions, comparison | 1 | 44 | 0 |
| Poisson, no intercept + group, interactions, comparison | 1 | 92 | 0 |
| Poisson, no intercept, terms (power), comparison | 1 | 29 | 0 |
| Poisson, no intercept, terms (triple), comparison | 1 | 74 | 0 |
| Poisson, terms (power) | 2 | 85 | 0 |
| Poisson, terms (power), comparison | 1 | 35 | 0 |
| Poisson, terms (triple) | 1 | 83 | 0 |
| least squares | 2 | 73 | 0 |
| least squares + group | 2 | 87 | 0 |
| least squares + group, comparison | 1 | 56 | 0 |
| least squares + group, comparison, Age near 1e9 | 1 | 70 | 0 |
| least squares + group, interactions | 1 | 54 | 0 |
| least squares + group, interactions, comparison | 1 | 91 | 0 |
| least squares + group, terms (power) | 1 | 47 | 0 |
| least squares + group, terms (power), comparison | 1 | 70 | 0 |
| least squares + group, terms (power), comparison, Y near 1e9 | 1 | 77 | 0 |
| least squares + group, terms (triple) | 1 | 96 | 0 |
| least squares + group, terms (triple), comparison | 1 | 63 | 0 |
| least squares, interactions | 3 | 113 | 0 |
| least squares, interactions, comparison | 1 | 98 | 0 |
| least squares, interactions, comparison, constant predictor | 1 | 33 | 0 |
| least squares, no intercept + group | 1 | 55 | 0 |
| least squares, no intercept + group, interactions, comparison | 2 | 142 | 0 |
| least squares, no intercept + group, interactions, constant predictor | 1 | 54 | 0 |
| least squares, no intercept + group, terms (power), comparison | 1 | 64 | 0 |
| least squares, no intercept + group, terms (triple), comparison | 1 | 92 | 0 |
| least squares, no intercept, Age near 1e9 | 1 | 41 | 0 |
| least squares, no intercept, interactions | 1 | 20 | 0 |
| least squares, no intercept, interactions, comparison | 1 | 92 | 0 |
| least squares, no intercept, terms (power) | 1 | 41 | 0 |
| least squares, no intercept, terms (triple), comparison | 1 | 78 | 0 |
| least squares, terms (power), comparison | 3 | 140 | 0 |
| least squares, terms (triple) | 1 | 40 | 0 |
| least squares, terms (triple), Dose = Age + Weight | 1 | 68 | 0 |
| negative binomial | 1 | 52 | 0 |
| negative binomial + group | 1 | 43 | 0 |
| negative binomial + group, comparison | 1 | 67 | 0 |
| negative binomial + group, interactions, comparison, Age × 1e-8 | 1 | 98 | 0 |
| negative binomial + group, terms (triple), Age × 1e-8 | 1 | 91 | 0 |
| negative binomial + group, terms (triple), comparison | 1 | 67 | 0 |
| negative binomial, Age near 1e9 | 1 | 25 | 0 |
| negative binomial, interactions | 3 | 93 | 0 |
| negative binomial, interactions, comparison | 2 | 188 | 0 |
| negative binomial, no intercept + group, comparison | 1 | 61 | 0 |
| negative binomial, no intercept + group, terms (triple), comparison | 1 | 61 | 0 |
| negative binomial, no intercept, interactions | 1 | 19 | 0 |
| negative binomial, no intercept, terms (power) | 1 | 37 | 0 |
| negative binomial, no intercept, terms (triple), comparison | 1 | 79 | 0 |
| negative binomial, terms (power) | 1 | 43 | 0 |
| negative binomial, terms (power), comparison | 1 | 67 | 0 |

</details>

<details>
<summary><b>Multiple Logistic Regression</b> (<code>multiple_logistic</code>): 51 scripts, 2,086 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| effect 0 | 3 | 98 | 0 |
| effect 0 + group | 6 | 271 | 0 |
| effect 0 + group, interactions | 2 | 4 | 0 |
| effect 0, interactions | 1 | 58 | 0 |
| effect 0.5 | 4 | 192 | 0 |
| effect 0.5 + group | 2 | 134 | 0 |
| effect 0.5 + group, interactions | 2 | 108 | 0 |
| effect 0.5, interactions | 3 | 118 | 0 |
| effect 1 | 3 | 145 | 0 |
| effect 1 + group | 7 | 337 | 0 |
| effect 1 + group, interactions | 3 | 219 | 0 |
| effect 1, interactions | 4 | 120 | 0 |
| effect 2 | 3 | 100 | 0 |
| effect 2 + group | 1 | 2 | 0 |
| effect 2 + group, interactions | 4 | 118 | 0 |
| effect 2, interactions | 3 | 62 | 0 |

</details>

<details>
<summary><b>Row-by-Row t Tests</b> (<code>multiple_t</code>): 48 scripts, 5,836 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| mann_whitney, fdr_bh | 1 | 35 | 0 |
| mann_whitney, fdr_bky | 2 | 140 | 0 |
| mann_whitney, fdr_by | 2 | 245 | 0 |
| mann_whitney, holm_sidak | 1 | 98 | 0 |
| mann_whitney, sidak | 1 | 98 | 0 |
| paired, bonferroni | 3 | 135 | 0 |
| paired, fdr_bh | 1 | 180 | 0 |
| paired, fdr_bky | 2 | 180 | 0 |
| paired, fdr_by | 3 | 522 | 0 |
| paired, hochberg | 2 | 288 | 0 |
| paired, holm_sidak | 2 | 234 | 0 |
| paired, none | 2 | 126 | 0 |
| paired, sidak | 2 | 369 | 0 |
| pooled, bonferroni | 1 | 45 | 0 |
| pooled, fdr_bh | 3 | 567 | 0 |
| pooled, fdr_bky | 1 | 126 | 0 |
| pooled, hochberg | 1 | 27 | 0 |
| pooled, none | 1 | 108 | 0 |
| pooled, sidak | 1 | 171 | 0 |
| student, bonferroni | 2 | 351 | 0 |
| student, fdr_bh | 1 | 54 | 0 |
| student, hochberg | 2 | 243 | 0 |
| student, holm_sidak | 2 | 342 | 0 |
| student, none | 1 | 72 | 0 |
| student, sidak | 2 | 171 | 0 |
| welch, bonferroni | 1 | 72 | 0 |
| welch, fdr_by | 1 | 72 | 0 |
| welch, hochberg | 1 | 270 | 0 |
| welch, holm_sidak | 1 | 225 | 0 |
| welch, sidak | 2 | 270 | 0 |

</details>

<details>
<summary><b>Nested One-way ANOVA</b> (<code>nested_anova</code>): 44 scripts, 357 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| 3 groups, keep | 5 | 50 | 0 |
| 3 groups, nobound | 4 | 28 | 0 |
| 3 groups, remove | 9 | 67 | 0 |
| 4 groups, keep | 9 | 85 | 0 |
| 4 groups, nobound | 11 | 73 | 0 |
| 4 groups, remove | 6 | 54 | 0 |

</details>

<details>
<summary><b>Nested t Test</b> (<code>nested_t</code>): 44 scripts, 458 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| 2 groups, keep | 16 | 182 | 0 |
| 2 groups, nobound | 12 | 106 | 0 |
| 2 groups, remove | 16 | 170 | 0 |

</details>

<details>
<summary><b>Nonlinear Regression</b> (<code>nonlin</code>): 71 scripts, 2,124 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| 4pl, profile CI | 6 | 206 | 0 |
| 4pl, profile CI, HillSlope = 1 | 3 | 69 | 0 |
| 4pl, profile CI, HillSlope shared | 5 | 206 | 0 |
| 4pl, symmetric CI | 1 | 46 | 0 |
| 4pl, symmetric CI, HillSlope = 1 | 1 | 38 | 0 |
| 4pl, symmetric CI, HillSlope shared | 2 | 69 | 0 |
| decay, profile CI | 3 | 114 | 0 |
| decay, profile CI, K shared | 2 | 76 | 0 |
| decay, profile CI, Plateau = 10 | 2 | 60 | 0 |
| decay, symmetric CI | 1 | 19 | 0 |
| decay, symmetric CI, 1/Y² | 1 | 38 | 0 |
| decay, symmetric CI, K shared | 2 | 76 | 0 |
| decay, symmetric CI, Plateau = 10 | 1 | 30 | 0 |
| decay, symmetric CI, means | 1 | 38 | 0 |
| growth, profile CI | 1 | 30 | 0 |
| growth, profile CI, 1/Y² | 2 | 30 | 0 |
| growth, profile CI, 1/Y², Y0 = 10 | 1 | 22 | 0 |
| growth, symmetric CI | 3 | 75 | 0 |
| growth, symmetric CI, K shared | 1 | 15 | 0 |
| growth, symmetric CI, means, K shared | 1 | 15 | 0 |
| mm, profile CI | 4 | 120 | 0 |
| mm, profile CI, 1/Y², Km shared | 1 | 15 | 0 |
| mm, profile CI, Km shared | 1 | 15 | 0 |
| mm, symmetric CI | 3 | 75 | 0 |
| mm, symmetric CI, 1/Y² | 3 | 75 | 0 |
| mm, symmetric CI, 1/Y², Km shared | 1 | 30 | 0 |
| mm, symmetric CI, Km = 5 | 2 | 44 | 0 |
| mm, symmetric CI, Km shared | 2 | 45 | 0 |
| poly2, profile CI | 5 | 151 | 0 |
| poly2, profile CI, B1 = 2 | 1 | 30 | 0 |
| poly2, profile CI, B2 shared | 1 | 38 | 0 |
| poly2, symmetric CI | 2 | 56 | 0 |
| poly2, symmetric CI, B1 = 2 | 3 | 90 | 0 |
| poly2, symmetric CI, B2 shared | 1 | 38 | 0 |
| poly2, symmetric CI, means, B1 = 2 | 1 | 30 | 0 |

</details>

<details>
<summary><b>Normality Tests</b> (<code>normality</code>): 67 scripts, 1,096 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| lognormal + likelihood | 1 | 30 | 0 |
| lognormal + likelihood, some tests | 2 | 5 | 0 |
| lognormal, some tests | 3 | 24 | 0 |
| normal | 13 | 157 | 0 |
| normal + likelihood | 14 | 219 | 0 |
| normal + likelihood, some tests | 1 | 25 | 0 |
| normal + lognormal | 8 | 211 | 0 |
| normal + lognormal + likelihood | 10 | 260 | 0 |
| normal + lognormal + likelihood, some tests | 7 | 87 | 0 |
| normal + lognormal, some tests | 1 | 3 | 0 |
| normal, some tests | 7 | 75 | 0 |

</details>

<details>
<summary><b>Normalize</b> (<code>normalize</code>): 27 scripts, 713 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| column, 0% first, 100% value | 1 | 7 | 0 |
| column, 0% smallest, 100% sum | 1 | 12 | 0 |
| column, 0% value, 100% largest | 1 | 14 | 0 |
| column, 0% value, 100% mean | 1 | 12 | 0 |
| column, mean_sem, 0% value, 100% last | 1 | 26 | 0 |
| grouped, 0% first, 100% largest | 1 | 26 | 0 |
| grouped, 0% value, 100% last | 1 | 12 | 0 |
| grouped, 0% value, 100% mean | 1 | 17 | 0 |
| grouped, 0% value, 100% value | 1 | 14 | 0 |
| grouped, mean_sem, 0% smallest, 100% mean | 1 | 18 | 0 |
| grouped, replicates, 0% first, 100% last | 1 | 60 | 0 |
| grouped, replicates, 0% first, 100% sum | 1 | 26 | 0 |
| grouped, replicates, 0% smallest, 100% sum | 1 | 20 | 0 |
| xy, 0% first, 100% last | 1 | 8 | 0 |
| xy, 0% smallest, 100% largest | 1 | 26 | 0 |
| xy, 0% smallest, 100% last | 1 | 39 | 0 |
| xy, 0% smallest, 100% value | 1 | 21 | 0 |
| xy, 0% value, 100% sum | 1 | 24 | 0 |
| xy, mean_sd, 0% first, 100% largest | 1 | 36 | 0 |
| xy, replicates, 0% first, 100% mean | 1 | 26 | 0 |
| xy, replicates, 0% first, 100% sum | 1 | 26 | 0 |
| xy, replicates, 0% first, 100% value | 1 | 64 | 0 |
| xy, replicates, 0% smallest, 100% last | 1 | 50 | 0 |
| xy, replicates, 0% smallest, 100% mean | 2 | 37 | 0 |
| xy, replicates, 0% value, 100% largest | 1 | 85 | 0 |
| xy, replicates, 0% value, 100% value | 1 | 7 | 0 |

</details>

<details>
<summary><b>One-Sample Tests</b> (<code>one_sample</code>): 64 scripts, 681 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| Wilcoxon | 8 | 63 | 0 |
| Wilcoxon (Pratt) | 11 | 126 | 0 |
| t | 26 | 320 | 0 |
| t on logarithms | 19 | 172 | 0 |

</details>

<details>
<summary><b>Outlier Detection</b> (<code>outliers</code>): 35 scripts, 323 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| grubbs | 11 | 110 | 0 |
| iterative | 13 | 63 | 0 |
| rout | 11 | 150 | 0 |

</details>

<details>
<summary><b>Partial Correlation</b> (<code>partial_corr</code>): 46 scripts, 639 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| pearson (collinear, 1 ctrl) | 1 | 14 | 0 |
| pearson (collinear, 2 ctrl) | 1 | 14 | 0 |
| pearson (confounded, 3 ctrl) | 1 | 14 | 0 |
| pearson (constant_z, 2 ctrl) | 1 | 14 | 0 |
| pearson (constant_z, 3 ctrl) | 1 | 14 | 0 |
| pearson (constant_z, auto ctrl) | 1 | 14 | 0 |
| pearson (missing, 1 ctrl) | 1 | 14 | 0 |
| pearson (normal, 3 ctrl) | 1 | 14 | 0 |
| pearson (normal, auto ctrl) | 1 | 14 | 0 |
| pearson (offset, 2 ctrl) | 1 | 14 | 0 |
| pearson (offset, auto ctrl) | 1 | 14 | 0 |
| pearson (skewed, 3 ctrl) | 1 | 14 | 0 |
| pearson (small, 2 ctrl) | 1 | 14 | 0 |
| pearson (small, 3 ctrl) | 1 | 12 | 0 |
| pearson (ties, 1 ctrl) | 1 | 14 | 0 |
| spearman (collinear, 2 ctrl) | 1 | 14 | 0 |
| spearman (collinear, 3 ctrl) | 1 | 14 | 0 |
| spearman (collinear, auto ctrl) | 1 | 14 | 0 |
| spearman (confounded, 1 ctrl) | 1 | 14 | 0 |
| spearman (confounded, 2 ctrl) | 2 | 28 | 0 |
| spearman (confounded, auto ctrl) | 1 | 14 | 0 |
| spearman (constant_z, 1 ctrl) | 2 | 28 | 0 |
| spearman (constant_z, 2 ctrl) | 1 | 14 | 0 |
| spearman (constant_z, 3 ctrl) | 2 | 28 | 0 |
| spearman (missing, 2 ctrl) | 1 | 14 | 0 |
| spearman (missing, 3 ctrl) | 2 | 28 | 0 |
| spearman (missing, auto ctrl) | 1 | 14 | 0 |
| spearman (normal, 1 ctrl) | 1 | 14 | 0 |
| spearman (normal, 2 ctrl) | 2 | 28 | 0 |
| spearman (offset, 1 ctrl) | 1 | 14 | 0 |
| spearman (offset, 2 ctrl) | 1 | 14 | 0 |
| spearman (offset, 3 ctrl) | 1 | 14 | 0 |
| spearman (skewed, 1 ctrl) | 2 | 28 | 0 |
| spearman (skewed, 2 ctrl) | 1 | 14 | 0 |
| spearman (skewed, auto ctrl) | 1 | 14 | 0 |
| spearman (small, 1 ctrl) | 1 | 14 | 0 |
| spearman (small, auto ctrl) | 1 | 11 | 0 |
| spearman (ties, 2 ctrl) | 1 | 14 | 0 |
| spearman (ties, 3 ctrl) | 1 | 14 | 0 |
| spearman (ties, auto ctrl) | 1 | 14 | 0 |

</details>

<details>
<summary><b>Passing-Bablok Regression</b> (<code>passing_bablok</code>): 40 scripts, 594 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| 90% CI, 1 set(s) | 4 | 44 | 0 |
| 90% CI, 2 set(s) | 10 | 220 | 0 |
| 95% CI, 1 set(s) | 10 | 110 | 0 |
| 95% CI, 2 set(s) | 3 | 66 | 0 |
| 99% CI, 1 set(s) | 12 | 132 | 0 |
| 99% CI, 2 set(s) | 1 | 22 | 0 |

</details>

<details>
<summary><b>Principal Component Analysis (PCA)</b> (<code>pca</code>): 45 scripts, 2,436 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| center, fixed | 4 | 212 | 0 |
| center, kaiser | 2 | 100 | 0 |
| center, parallel | 4 | 218 | 0 |
| center, threshold | 4 | 195 | 0 |
| center, variance | 5 | 197 | 0 |
| standardize, fixed | 6 | 308 | 0 |
| standardize, kaiser | 6 | 366 | 0 |
| standardize, parallel | 3 | 165 | 0 |
| standardize, threshold | 4 | 267 | 0 |
| standardize, variance | 7 | 408 | 0 |

</details>

<details>
<summary><b>Function Curve</b> (<code>plot_function</code>): 35 scripts, 2,700 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| Exponential decay, one phase, d1 (family) | 1 | 100 | 0 |
| Exponential decay, one phase, d2 | 3 | 180 | 0 |
| Exponential decay, one phase, integral (family) | 1 | 100 | 0 |
| Exponential decay, one phase, none (family) | 1 | 60 | 0 |
| Gaussian peak, d1 (family) | 1 | 140 | 0 |
| Gaussian peak, d2 (family) | 1 | 140 | 0 |
| Gaussian peak, integral | 2 | 120 | 0 |
| Gaussian peak, integral (family) | 1 | 140 | 0 |
| Gaussian peak, none | 1 | 40 | 0 |
| Lorentzian peak, d1 | 1 | 60 | 0 |
| Lorentzian peak, d1 (family) | 1 | 100 | 0 |
| Lorentzian peak, d2 (family) | 1 | 100 | 0 |
| Lorentzian peak, integral | 1 | 60 | 0 |
| Lorentzian peak, none | 1 | 40 | 0 |
| Michaelis-Menten, d1 | 1 | 60 | 0 |
| Michaelis-Menten, d2 | 1 | 60 | 0 |
| Michaelis-Menten, d2 (family) | 1 | 100 | 0 |
| Michaelis-Menten, integral (family) | 1 | 100 | 0 |
| Michaelis-Menten, none (family) | 1 | 60 | 0 |
| Polynomial, degree 2, d1 (family) | 1 | 100 | 0 |
| Polynomial, degree 2, d2 | 1 | 60 | 0 |
| Polynomial, degree 2, integral | 1 | 60 | 0 |
| Polynomial, degree 2, none (family) | 1 | 60 | 0 |
| Sine wave, d1 | 2 | 120 | 0 |
| Sine wave, d2 (family) | 1 | 100 | 0 |
| Sine wave, integral | 1 | 60 | 0 |
| Sine wave, none (family) | 1 | 60 | 0 |
| custom, d1 (family) | 1 | 100 | 0 |
| custom, d2 | 1 | 60 | 0 |
| custom, integral (family) | 1 | 100 | 0 |
| custom, none (family) | 1 | 60 | 0 |

</details>

<details>
<summary><b>Thin Out Rows</b> (<code>prune</code>): 18 scripts, 337 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| average every 2 | 4 | 63 | 0 |
| average every 3 | 2 | 20 | 0 |
| average every 4 | 2 | 24 | 0 |
| range (both) | 3 | 53 | 0 |
| range (max) | 2 | 58 | 0 |
| range (min) | 3 | 63 | 0 |
| range (none) | 2 | 56 | 0 |

</details>

<details>
<summary><b>Multiple P Values (FDR)</b> (<code>pstack</code>): 27 scripts, 523 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| bonferroni | 3 | 47 | 0 |
| fdr_bh | 3 | 54 | 0 |
| fdr_bky | 3 | 80 | 0 |
| fdr_by | 3 | 58 | 0 |
| hochberg | 4 | 103 | 0 |
| holm | 3 | 40 | 0 |
| holm_sidak | 4 | 80 | 0 |
| sidak | 4 | 61 | 0 |

</details>

<details>
<summary><b>ROC Curve</b> (<code>roc</code>): 47 scripts, 3,463 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| score CI, exact intervals | 13 | 956 | 0 |
| score CI, wilson intervals | 11 | 864 | 0 |
| wald CI, exact intervals | 11 | 823 | 0 |
| wald CI, wilson intervals | 12 | 820 | 0 |

</details>

<details>
<summary><b>Compare ROC Curves (DeLong)</b> (<code>roc_compare</code>): 53 scripts, 2,006 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| paired, 2 markers, auto, none | 1 | 15 | 0 |
| paired, 2 markers, higher, bonferroni | 1 | 15 | 0 |
| paired, 2 markers, higher, fdr_bh | 1 | 15 | 0 |
| paired, 2 markers, higher, holm | 1 | 15 | 0 |
| paired, 2 markers, lower, bonferroni | 1 | 15 | 0 |
| paired, 2 markers, lower, fdr_bh | 1 | 15 | 0 |
| paired, 2 markers, lower, holm | 2 | 18 | 0 |
| paired, 3 markers, auto, fdr_bh | 1 | 36 | 0 |
| paired, 3 markers, auto, holm | 1 | 36 | 0 |
| paired, 3 markers, higher, fdr_bh | 1 | 36 | 0 |
| paired, 3 markers, higher, holm | 1 | 36 | 0 |
| paired, 3 markers, higher, holm_sidak | 1 | 36 | 0 |
| paired, 3 markers, higher, none | 1 | 36 | 0 |
| paired, 3 markers, lower, holm | 1 | 36 | 0 |
| paired, 3 markers, lower, none | 1 | 36 | 0 |
| paired, 4 markers, auto, bonferroni | 1 | 61 | 0 |
| paired, 4 markers, auto, fdr_bh | 2 | 122 | 0 |
| paired, 4 markers, auto, holm | 1 | 11 | 0 |
| paired, 4 markers, auto, holm_sidak | 2 | 122 | 0 |
| paired, 4 markers, auto, none | 1 | 61 | 0 |
| paired, 4 markers, higher, holm | 1 | 61 | 0 |
| paired, 4 markers, higher, none | 2 | 122 | 0 |
| paired, 4 markers, lower, bonferroni | 1 | 11 | 0 |
| paired, 4 markers, lower, holm_sidak | 2 | 122 | 0 |
| paired, 4 markers, lower, none | 1 | 61 | 0 |
| unpaired, 2 groups, auto, holm_sidak | 1 | 16 | 0 |
| unpaired, 2 groups, auto, none | 1 | 6 | 0 |
| unpaired, 2 groups, higher, bonferroni | 1 | 16 | 0 |
| unpaired, 2 groups, higher, fdr_bh | 1 | 16 | 0 |
| unpaired, 2 groups, higher, holm | 2 | 32 | 0 |
| unpaired, 2 groups, lower, holm_sidak | 1 | 16 | 0 |
| unpaired, 3 groups, auto, bonferroni | 3 | 117 | 0 |
| unpaired, 3 groups, higher, fdr_bh | 2 | 59 | 0 |
| unpaired, 3 groups, higher, holm_sidak | 1 | 20 | 0 |
| unpaired, 3 groups, lower, bonferroni | 1 | 39 | 0 |
| unpaired, 3 groups, lower, fdr_bh | 1 | 39 | 0 |
| unpaired, 3 groups, lower, holm_sidak | 1 | 39 | 0 |
| unpaired, 3 groups, lower, none | 1 | 39 | 0 |
| unpaired, 4 groups, auto, bonferroni | 1 | 67 | 0 |
| unpaired, 4 groups, auto, holm | 1 | 67 | 0 |
| unpaired, 4 groups, auto, none | 1 | 67 | 0 |
| unpaired, 4 groups, higher, bonferroni | 1 | 67 | 0 |
| unpaired, 4 groups, higher, fdr_bh | 1 | 67 | 0 |
| unpaired, 4 groups, higher, holm_sidak | 1 | 67 | 0 |

</details>

<details>
<summary><b>Per-Row Summary</b> (<code>row_stats</code>): 27 scripts, 560 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| entire row | 27 | 560 | 0 |

</details>

<details>
<summary><b>Filter Rows and Compute Variables</b> (<code>select_transform</code>): 18 scripts, 1,040 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| filter Age > 200, 0 new, all variables | 1 | 4 | 0 |
| filter Age > 200, 1 new, some variables | 1 | 4 | 0 |
| filter Age > 200, 2 new, all variables | 1 | 4 | 0 |
| filter Age > 40 AND Weight < 80, 1 new, all variables | 2 | 168 | 0 |
| filter Age > 40 AND Weight < 80, 2 new, some variables | 1 | 114 | 0 |
| filter Age > 45, 0 new, all variables | 1 | 67 | 0 |
| filter Age > 45, 1 new, all variables | 1 | 12 | 0 |
| filter Age > 45, 1 new, some variables | 1 | 48 | 0 |
| filter Body_mass < 25, 1 new, all variables | 1 | 20 | 0 |
| filter Body_mass < 25, 1 new, some variables | 2 | 104 | 0 |
| filter Body_mass < 25, 2 new, all variables | 1 | 4 | 0 |
| filter Dose >= 2 OR Treated == 1, 1 new, all variables | 1 | 52 | 0 |
| filter Dose >= 2 OR Treated == 1, 1 new, some variables | 1 | 64 | 0 |
| filter none, 0 new, some variables | 1 | 7 | 0 |
| filter none, 1 new, all variables | 2 | 368 | 0 |

</details>

<details>
<summary><b>Random Groups</b> (<code>sim_column</code>): 18 scripts, 165 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| cauchy | 3 | 24 | 0 |
| double | 2 | 17 | 0 |
| gaussian | 3 | 27 | 0 |
| none | 2 | 32 | 0 |
| poisson | 3 | 24 | 0 |
| relative | 2 | 17 | 0 |
| t | 3 | 24 | 0 |

</details>

<details>
<summary><b>Random 2×2 Table</b> (<code>sim_contingency</code>): 18 scripts, 82 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| case_control | 4 | 20 | 0 |
| cross_sectional | 8 | 32 | 0 |
| prospective | 6 | 30 | 0 |

</details>

<details>
<summary><b>Random XY Data</b> (<code>sim_xy</code>): 18 scripts, 258 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| Exponential decay, one phase, cauchy | 1 | 13 | 0 |
| Exponential decay, one phase, double | 1 | 13 | 0 |
| Exponential decay, one phase, gaussian | 1 | 13 | 0 |
| Exponential decay, one phase, none | 1 | 25 | 0 |
| Exponential decay, one phase, poisson | 1 | 13 | 0 |
| Exponential decay, one phase, relative | 1 | 13 | 0 |
| Exponential decay, one phase, t | 1 | 13 | 0 |
| Michaelis-Menten, cauchy | 2 | 26 | 0 |
| Michaelis-Menten, double | 3 | 39 | 0 |
| Michaelis-Menten, gaussian | 1 | 13 | 0 |
| Michaelis-Menten, none | 1 | 25 | 0 |
| Michaelis-Menten, poisson | 1 | 13 | 0 |
| Michaelis-Menten, relative | 2 | 26 | 0 |
| Michaelis-Menten, t | 1 | 13 | 0 |

</details>

<details>
<summary><b>Curve Smoothing, Derivative and Integral</b> (<code>smooth</code>): 39 scripts, 1,081 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| d1, 0 neighbors, degree 2 | 1 | 4 | 0 |
| d1, 2 neighbors, degree 0 | 1 | 69 | 0 |
| d1, 2 neighbors, degree 0, smoothed first | 1 | 15 | 0 |
| d1, 2 neighbors, degree 2 | 1 | 45 | 0 |
| d1, 2 neighbors, degree 2, smoothed first | 1 | 21 | 0 |
| d1, 2 neighbors, degree 4, smoothed first | 1 | 72 | 0 |
| d1, 2 neighbors, degree 6 | 1 | 24 | 0 |
| d1, 3 neighbors, degree 2 | 1 | 60 | 0 |
| d1, 5 neighbors, degree 6, smoothed first | 1 | 10 | 0 |
| d2, 0 neighbors, degree 0, smoothed first | 1 | 60 | 0 |
| d2, 1 neighbors, degree 0 | 1 | 26 | 0 |
| d2, 1 neighbors, degree 2 | 1 | 40 | 0 |
| d2, 2 neighbors, degree 0 | 1 | 12 | 0 |
| d2, 2 neighbors, degree 4, smoothed first | 1 | 24 | 0 |
| d2, 3 neighbors, degree 2 | 1 | 9 | 0 |
| d2, 3 neighbors, degree 4 | 1 | 1 | 0 |
| d2, 3 neighbors, degree 6, smoothed first | 1 | 18 | 0 |
| d2, 5 neighbors, degree 2, smoothed first | 1 | 18 | 0 |
| integral, 0 neighbors, degree 2, smoothed first | 1 | 21 | 0 |
| integral, 1 neighbors, degree 2, smoothed first | 1 | 6 | 0 |
| integral, 1 neighbors, degree 6 | 2 | 57 | 0 |
| integral, 2 neighbors, degree 2, smoothed first | 1 | 9 | 0 |
| integral, 2 neighbors, degree 4, smoothed first | 1 | 16 | 0 |
| integral, 3 neighbors, degree 0 | 1 | 38 | 0 |
| integral, 5 neighbors, degree 2 | 1 | 54 | 0 |
| smooth, 0 neighbors, degree 0 | 1 | 24 | 0 |
| smooth, 0 neighbors, degree 2 | 2 | 70 | 0 |
| smooth, 0 neighbors, degree 4 | 1 | 48 | 0 |
| smooth, 0 neighbors, degree 6 | 1 | 2 | 0 |
| smooth, 1 neighbors, degree 4 | 1 | 11 | 0 |
| smooth, 2 neighbors, degree 0 | 1 | 2 | 0 |
| smooth, 2 neighbors, degree 2 | 2 | 53 | 0 |
| smooth, 3 neighbors, degree 2 | 1 | 28 | 0 |
| smooth, 5 neighbors, degree 2 | 1 | 36 | 0 |
| smooth, 5 neighbors, degree 4 | 1 | 33 | 0 |
| smooth, 5 neighbors, degree 6 | 1 | 45 | 0 |

</details>

<details>
<summary><b>Smoothing Curve (Spline, LOWESS)</b> (<code>spline</code>): 34 scripts, 2,107 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| akima | 7 | 456 | 0 |
| cubic | 7 | 408 | 0 |
| lowess | 7 | 480 | 0 |
| segments | 7 | 430 | 0 |
| smoothing | 6 | 333 | 0 |

</details>

<details>
<summary><b>Survival Curves (Kaplan-Meier)</b> (<code>survival</code>): 89 scripts, 3,718 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| 3 curves | 13 | 575 | 0 |
| 3 curves + pairwise | 8 | 405 | 0 |
| 4 curves | 18 | 1,006 | 0 |
| 4 curves + pairwise | 12 | 776 | 0 |
| one curve | 16 | 160 | 0 |
| two curves | 22 | 796 | 0 |

</details>

<details>
<summary><b>Transform</b> (<code>transform</code>): 52 scripts, 1,427 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| column, Y abs, X none | 1 | 16 | 0 |
| column, Y probit, X sqrt | 1 | 12 | 0 |
| column, Y round_k, X ln | 1 | 8 | 0 |
| column, Y sin, X none | 1 | 8 | 0 |
| column, Y user, X user | 1 | 35 | 0 |
| column, Y y_div_k, X inv | 1 | 5 | 0 |
| column, Y y_minus_k, X log | 1 | 32 | 0 |
| column, eadie_hofstee | 1 | 29 | 0 |
| column, hanes_woolf | 1 | 10 | 0 |
| column, hill | 1 | 14 | 0 |
| column, lineweaver_burk | 1 | 20 | 0 |
| column, log_log | 2 | 22 | 0 |
| column, mean_sd, lineweaver_burk | 1 | 32 | 0 |
| column, scatchard | 1 | 11 | 0 |
| grouped, Y log2, X ln | 1 | 6 | 0 |
| grouped, Y tan, X ln | 1 | 20 | 0 |
| grouped, Y y_minus_x, X none | 1 | 10 | 0 |
| grouped, Y y_times_x, X log | 1 | 8 | 0 |
| grouped, Y zscore, X sqrt | 1 | 20 | 0 |
| grouped, log_log | 1 | 4 | 0 |
| grouped, mean_sem_n, lineweaver_burk | 1 | 62 | 0 |
| grouped, replicates, Y k_minus_y, X x_plus_k | 1 | 20 | 0 |
| grouped, replicates, Y y_minus_k, X x_k | 1 | 6 | 0 |
| grouped, replicates, hanes_woolf | 2 | 20 | 0 |
| grouped, replicates, hill | 2 | 42 | 0 |
| grouped, replicates, log_log | 1 | 35 | 0 |
| xy, Y exp, X inv | 1 | 14 | 0 |
| xy, Y k_div_y, X none | 1 | 30 | 0 |
| xy, Y k_div_y, X user | 1 | 30 | 0 |
| xy, Y y2, X none | 1 | 22 | 0 |
| xy, Y zscore, X x_k | 1 | 10 | 0 |
| xy, eadie_hofstee | 2 | 73 | 0 |
| xy, hill | 2 | 64 | 0 |
| xy, log_log | 1 | 11 | 0 |
| xy, mean_sd_n, Y user, X log | 1 | 112 | 0 |
| xy, replicates, Y k_minus_y, X inv | 1 | 51 | 0 |
| xy, replicates, Y ln, X x_plus_k | 1 | 5 | 0 |
| xy, replicates, Y sqrt, X user | 1 | 30 | 0 |
| xy, replicates, Y y_pow_k, X none | 1 | 51 | 0 |
| xy, replicates, eadie_hofstee | 1 | 114 | 0 |
| xy, replicates, hanes_woolf | 2 | 44 | 0 |
| xy, replicates, hill | 1 | 23 | 0 |
| xy, replicates, lineweaver_burk | 2 | 63 | 0 |
| xy, replicates, scatchard | 2 | 173 | 0 |

</details>

<details>
<summary><b>Rescale X (Concentrations)</b> (<code>transform_conc</code>): 18 scripts, 347 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| divide then ln | 2 | 36 | 0 |
| divide then log10 | 2 | 34 | 0 |
| divide then log2 | 2 | 31 | 0 |
| divide then none | 1 | 9 | 0 |
| multiply then ln | 1 | 17 | 0 |
| multiply then log10 | 2 | 55 | 0 |
| multiply then log2 | 1 | 11 | 0 |
| multiply then none | 1 | 36 | 0 |
| none then ln | 1 | 25 | 0 |
| none then log10 | 2 | 48 | 0 |
| none then log2 | 2 | 34 | 0 |
| none then none | 1 | 11 | 0 |

</details>

<details>
<summary><b>Transpose Table</b> (<code>transpose</code>): 18 scripts, 242 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| column | 5 | 76 | 0 |
| column, mean_sd | 1 | 12 | 0 |
| grouped | 1 | 18 | 0 |
| grouped, mean_cv_n | 1 | 16 | 0 |
| grouped, replicates | 4 | 41 | 0 |
| xy | 2 | 40 | 0 |
| xy, mean_cv | 1 | 12 | 0 |
| xy, replicates | 3 | 27 | 0 |

</details>

<details>
<summary><b>Two-Group Comparisons</b> (<code>ttest</code>): 134 scripts, 2,036 values compared, 0 disagreements</summary>

| Variant | Scripts run | Values compared | Disagreements |
|---|---:|---:|---:|
| Kolmogorov-Smirnov | 8 | 40 | 0 |
| Mann-Whitney | 14 | 182 | 0 |
| Welch | 10 | 220 | 0 |
| Wilcoxon | 15 | 180 | 0 |
| Wilcoxon (Pratt) | 7 | 84 | 0 |
| lognormal Welch | 13 | 195 | 0 |
| lognormal t | 8 | 120 | 0 |
| paired t | 25 | 498 | 0 |
| ratio paired t | 24 | 282 | 0 |
| unpaired t | 10 | 235 | 0 |

</details>

