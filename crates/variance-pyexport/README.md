# variance-pyexport

Exports a Variance results sheet to a pair of files: the analysed data as a UTF-8 BOM CSV
file, and a standalone, commented Python (`NumPy` / `SciPy`) script (French or English) that
reproduces the analysis step by step and prints a side-by-side comparison table against
Variance's computed values.

## Contents

| Module | Role |
|---|---|
| `lib` | Public API: `export`, `Request`, `Options`, `Export`, `PyExportError`, `Lang`, `COVERED`, `data_file_name` |
| `script` | Script assembly: localized header, CSV generation (with decimal-comma option), `Book` result reader, and `add_check()` / `VARIANCE_COMPARISON_TSV` comparison table |
| `analyses` | Per-analysis exporters covering all **61 / 61** registered analyses: `describe` (`descriptive`, `normality`), `explore` (`pca`, `auc`), `explore_more` (`row_stats`, `frequency`, `compare_expected`, `smooth`, `pstack`, `outliers`), `groups` (`ttest`, `one_sample`, `multiple_t`), `anova` (`anova1`, `anova2`), `anova3` (`anova3`, ordinary & matched REML), `nested` (`nested_t`, `nested_anova`), `mc` (shared post-hoc multiple comparisons), `agreement` (`kappa`, `fleiss_kappa`, `icc`, `ccc`, `passing_bablok`), `regression` (`correlation`, `linear`), `multireg` (`multiple_linear`, OLS, Poisson & negative binomial), `logistic` (`logistic_simple`, `multiple_logistic`), `cox` (`cox`, Efron/Breslow & Schoenfeld PH), `nonlin` (`nonlin`, `interpolate`, via `variance-expr::Equation::to_py_function`), `curves` (`deming`, `spline`, `plot_function`), `tables` (`contingency`, `mcnemar`), `survival` (`survival`), `diagnostic` (`roc`, `bland_altman`), plus dedicated modules for `ancova`, `equivalence`, `roc_compare`, `partial_corr`, `cronbach`, `cochran_q` and `cmh`, `cluster` (`hclust`, `kmeans`), `processing` (`transform`, `transform_conc`, `normalize`, `baseline`, `fraction_total`), `processing_reshape` (`prune`, `transpose`, `extract`, `select_transform`), and `simulate` (`sim_xy`, `sim_column`, `sim_contingency`, `monte_carlo`) |

## Design choices

- **Zero extra third-party Rust dependencies:** relies only on `variance-core`, `variance-analysis`,
  `variance-expr`, and `thiserror`.
- **Self-contained NumPy / SciPy scripts:** generated scripts require only Python 3, `numpy`, and
  `scipy` 1.9 or later (checked when the script starts: `pearsonr(alternative=…)` needs 1.9), print the Python/NumPy/SciPy versions at the end,
  and emit a machine-readable `VARIANCE_COMPARISON_TSV` block consumed by the **Check in Python…**
  dialog.
- **Honest option coverage:** all 61 analyses are covered; when a specialized option cannot be
  reproduced faithfully with pure `NumPy`/`SciPy` alone (the REML mixed-effects model of one-way
  repeated measures, two-way repeated-measures ANOVA, data entered as mean, SD and N, or the
  robust, Poisson, `1/SD²`-weighted and ROUT options of nonlinear regression), `export` returns
  `PyExportError::OptionNotCovered` with a clear message pointing to **Check in R…**
  (`variance-rexport`).

## Tests

```bash
cargo test -p variance-pyexport
```

Unit tests run everywhere without `NumPy`/`SciPy` (verifying 61 / 61 registry parity and
syntax-checking generated scripts whenever `python3`/`python` is on `PATH`). Integration tests in
`tests/py_scripts.rs` run generated scripts across all 61 analyses when Python with `numpy` and
`scipy` (pinned in
[`validation/python/requirements.txt`](../../validation/python/requirements.txt)) is available
(set `VARIANCE_PYTHON` to point to a specific interpreter or virtual environment; otherwise the
integration test skips cleanly). Set `VARIANCE_PYEXPORT_REPORT` to write a Markdown report like
[`validation/PYTHON_REPORT.md`](../../validation/PYTHON_REPORT.md), which is also checked in CI
by [`.github/workflows/python-verification.yml`](../../.github/workflows/python-verification.yml):

```bash
VARIANCE_PYTHON=/path/to/python VARIANCE_PYEXPORT_COUNT=3000 \
  VARIANCE_PYEXPORT_REPORT=validation/PYTHON_REPORT.md \
  cargo test --release -p variance-pyexport --test py_scripts -- --nocapture
```
