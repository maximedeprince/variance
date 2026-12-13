# Differential Validation of Variance Against R

This directory and the `crates/variance-validate` crate implement a differential testing harness. Large batches of test cases are generated deterministically from a seed. Variance evaluates them through its public analysis registry (the exact same code path used by the desktop application) while R recomputes them with its own statistical functions. Every numerical output is then compared: test statistics, degrees of freedom, P values, parameter estimates, standard errors, and confidence interval bounds. R is used strictly as an external oracle: no R source code is incorporated into Variance.

## Contents

| Path | Role |
|---|---|
| `crates/variance-validate` | Case generation, Variance execution, result parsing, comparison engine, report generation, minimal test-case shrinking, and frozen golden suite |
| `validation/r/reference.R` | Reference implementation in R emitting the same result keys as Variance |
| `validation/r/packages.txt` | Pinned R package versions used by the harness |
| `validation/r/install.R` | Local installer for the pinned R package versions |
| `validation/r/datasets.R` | Exporter for classic R datasets (`sleep`, `PlantGrowth`, `ToothGrowth`, `survival::lung`, etc.) as validation cases |
| `validation/datasets/` | Classic R dataset validation cases (`datasets` suite) |
| `validation/nist/` | NIST StRD ANOVA and linear regression reference datasets with certified values (`nist` suite) |
| `validation/golden/` | Frozen golden subset (17,399 cases with stored R results across all 61 analyses), verified by `cargo test` without R (~120 s in debug mode) |
| `validation/DISCREPANCIES.md` | Catalog of every discrepancy discovered and how each was resolved, embedded in every generated report |
| `validation/REPORT.md` | Full report from the latest large-scale validation campaign |
| `.github/workflows/validation.yml` | CI campaign on every push (3,000 cases, `all` suite) plus a scheduled weekly large campaign and manual workflow dispatch |

**Data provenance:** Classic datasets come from R's `datasets` package (R Core Team) and `survival` (T. Therneau); all are published datasets cited in R's documentation. NIST StRD files are works of the United States Government (public domain) with source citations in their headers. Synthetic campaign datasets are generated pseudo-randomly from the specified seed.

## Prerequisites

- Rust toolchain (see `rust-toolchain.toml`).
- R 4.6.2 and the packages pinned in `packages.txt`:

```bash
Rscript --vanilla validation/r/install.R
```

`Rscript` is located via the `VARIANCE_RSCRIPT` environment variable, then on `PATH`, then in standard Windows R installation directories.

## Usage

Run a full campaign (generate, execute Variance, run R, compare, and write `report.md` and `report.html`):

```bash
cargo run -p variance-validate --release -- campaign --suite all --seed 731204 --count 100000 --out-dir target/validation/full-731204
```

The command exits with status code `1` if any discrepancy remains.

Suites can be combined with commas (`--suite core,nist,datasets`), `--suite all` runs every suite, and individual analyses can also be targeted directly (`--suite nonlin,cox`). The `nist` suite additionally compares Variance directly against NIST StRD certified values as a second oracle independent of R.

Replay a single case with detailed outputs from both engines and any discrepant quantities:

```bash
cargo run -p variance-validate --release -- replay --cases target/validation/full-731204/cases.jsonl --id ttest-731204-42
```

Shrink a failing case to a minimal reproducer (removing values, rows, or groups and rounding values while preserving the same discrepancy):

```bash
cargo run -p variance-validate --release -- shrink --cases target/validation/full-731204/cases.jsonl --id ttest-731204-42 --out min.jsonl
```

Regenerate the frozen golden suite from a completed campaign:

```bash
cargo run -p variance-validate --release -- freeze --dir target/validation/full-731204 --out validation/golden
```

Individual pipeline stages are also available as standalone subcommands: `generate`, `run`, `reference`, and `compare`.

R executes a snapshot copy of the reference script placed alongside the outputs (`reference-used.R`), allowing `reference.R` to be edited safely while a campaign is running and preserving an exact record of the script that produced the results.

## Generated Cases

For each analysis, every option affecting the computation and every data-shape category is treated as an experimental factor. Initial cases systematically cover every pair of factor levels (pairwise combinatorial design), and subsequent cases sample levels randomly.

Synthetic datasets span diverse numerical regimes: Gaussian, skewed (log-normal), heavy-tailed, tied values, missing data, small samples (*n* = 2 or 3), unbalanced groups, constant data, extreme magnitudes (offset by 10⁹ or scaled by 10⁻⁸), zeros, and negative values. Specialized generators cover censored survival times with ties, contingency tables with zero cells or rows, and summary mean-and-error tables (SD, SEM, or %CV, with or without *N*, ± error, or upper/lower bounds).

- **`core` suite**: descriptive statistics, *t*-tests and nonparametric equivalents, one-sample tests, one-way ANOVA (ordinary, Welch and Brown-Forsythe, repeated measures, REML mixed-effects model, Kruskal-Wallis, Friedman, Jonckheere-Terpstra, multiple comparisons), two-way ANOVA (ordinary, repeated measures on one or both factors, GLM or mixed-effects), Pearson, Spearman and Kendall correlations, simple linear regression, contingency tables (including Fisher's exact test for R×C tables), and survival analysis.
- **`more` suite**: normality tests, ANCOVA, equivalence and noninferiority, partial correlation, Cronbach's alpha and McDonald's omega, DeLong comparisons of ROC curves, Cochran's Q, stratified 2×2 tables (Cochran–Mantel–Haenszel and Breslow–Day), McNemar's test, Cohen's and Fleiss' kappas, intraclass correlation (ICC), Lin's concordance correlation, Bland-Altman, Deming and Passing-Bablok regression, ROC curves, simple and multiple logistic regression, Cox proportional hazards regression, multiple linear regression (OLS, Poisson and negative binomial, interactions, polynomial terms, nested model comparison), PCA, nonlinear regression (4PL sigmoid, exponential decay/growth, Michaelis-Menten, polynomial; `1/Y²` weighting; fixed or shared parameters; asymptotic and profile-likelihood CIs), standard curve interpolation, three-way ANOVA (ordinary, mixed-effects matching, multiple comparisons, consolidated table), row-by-row multiple *t*-tests, nested *t*-test and nested ANOVA, data processing (transforms including pharmacological, concentration rescaling, normalization, baseline subtraction, smoothing, derivative/integral, row pruning, transposition, extraction/variable selection, fraction of total, row statistics, outlier detection, multiple P-value adjustment, observed vs. expected, frequency distribution, area under the curve), and hierarchical / *k*-means clustering.
- **`all` suite**: combines `core`, `more`, `nist`, and `datasets`.

## Tolerances

A numerical quantity agrees if `|v − r| ≤ rel · max(|v|, |r|) + floor`, where:

- **`rel`** = `1e-9` for closed-form formulas, and `1e-6` for numerical integration or iterative optimization (studentized range, multivariate *t*, REML).
- **`floor`** = `1000 · ε · n` times the quantity's natural scale (double-precision rounding noise):
  - Location quantities (mean, quantile, CI bound of a mean, intercept): largest absolute data value.
  - Translation-invariant quantities (mean difference, SD, SE, difference CI): data range.
  - Sums of squares: `n · range²`.
  - Slopes: `range(Y) / range(X)`.
  - Dimensionless quantities (test statistics, *P*, *R*²): `1`.

A large common data offset (values near `1e9` or `1e12` differing only in their trailing digits) therefore does **not** widen the tolerance of translation-invariant quantities: both engines must retain full precision. Both Variance and the R reference achieve this by shifting values relative to a common reference (exact subtraction for nearby floats).

Against NIST certified values, the comparator additionally accounts for the unavoidable rounding of decimal inputs to IEEE 754 `f64`, because certified values are computed on exact decimals.

Special rules:

- **Fisher's test on R×C tables**: exact probabilities use the ordinary P-value tolerance. When enumeration exceeds the work limit, Variance samples 20,000 tables with fixed margins. R either enumerates the tables or independently samples 50,000. For each Monte Carlo estimate, the comparison includes six binomial standard errors and six times its probability resolution, `1/(B+1)`, where `B` is the number of draws.
- **P values**: relative agreement on the logarithmic scale is also accepted; any two P values below `1e-300` agree.
- **Display-rounded text values**: half a unit in the last displayed place would be accepted, though none of the covered analyses rely on this (*t*, df, *F*, and χ² are stored in numeric cells and compared at full precision).
- **Non-finite values**: `NaN`, `NA`, and infinities agree with each other, except `+∞` against `−∞`.
- **Exponentiated ratios** (odds ratio, hazard ratio, rate ratio, and their CI bounds): an absolute error in the exponent becomes a relative error, so the relative tolerance scales by `|ln(value)|`.
- **Mixed-effects models** (one-, two-, and three-way ANOVA, nested analyses): R reports the attainable precision per case, derived from the curvature of the REML deviance and residual conditioning. Difference CI bounds are scaled by the interval magnitude; three-way mixed-model contrasts by their SE; and Wald *F* statistics by `2·√(F/q)` (precision near `F = 0`).
- **Nonlinear regression**: `rel = 1e-5`, since optimization stops once relative sum-of-squares decrease drops below `1e-12` (roughly `1e-6·√df` SE from the exact minimum). Parameters and their CI bounds are scaled by their SE. R reports per-case attainable precision for documented numerical derivatives near zero (step `1e-6 × max(|θ|, 1e-6)`) and for ill-conditioned SEs. Multi-modal fits where the documented starting values do not lead to the global minimum (under R's optimizer or Variance's documented algorithm replayed in R) are marked "not covered", and profile-likelihood CI bounds are excluded in the four degenerate regimes where no solver can determine them (see [`DISCREPANCIES.md`](DISCREPANCIES.md)). Standard curve interpolated X values and their bounds are scaled by the CI half-width.
- ***k*-means**: compared on well-separated clusters only when two independent 100-start R runs reach the exact same objective minimum (confirming a unique optimum, which Variance also reaches with 100 starts).

Tolerances are **never** widened to hide a discrepancy. Every discrepancy is investigated: either it is a documented methodological choice (R is aligned with Variance's documented method and the difference is noted in the Guide), or it is a defect in Variance (fixed with a dedicated regression test; see [`DISCREPANCIES.md`](DISCREPANCIES.md)).

---

## Independent Verification Against Python (`NumPy` / `SciPy`)

Variance runs the scripts exported by **Check in Python…** for all 61 registered analyses using the pinned NumPy and SciPy versions.

| Path | Role |
|---|---|
| `crates/variance-pyexport/tests/py_scripts.rs` | Generates pairwise cases via `variance-validate` across all 61 analyses, exports real `.py` + `.csv` pairs (EN/FR, dot/comma decimals), executes them in Python, and checks every row of the comparison table |
| `validation/python/requirements.txt` | Pinned `numpy` and `scipy` versions used for reproducible verification |
| `validation/PYTHON_REPORT.md` | Script counts, numerical comparisons and discrepancies from the verification run, broken down by analysis and option |
| `.github/workflows/python-verification.yml` | Dedicated CI workflow running on pushes/PRs touching analysis or Python-export code, plus weekly and manual runs |

Reproduce the report locally:

```bash
pip install -r validation/python/requirements.txt
VARIANCE_PYEXPORT_SEED=2026 VARIANCE_PYEXPORT_COUNT=3000 \
  VARIANCE_PYEXPORT_REPORT=validation/PYTHON_REPORT.md \
  cargo test --release -p variance-pyexport --test py_scripts -- --nocapture
```
