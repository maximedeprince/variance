# variance-rexport

Exports a Variance results sheet to a pair of files: the analysed data as a UTF-8 BOM CSV
file, and a commented R script (French or English) that reproduces the analysis step by step
and prints a side-by-side comparison table against Variance's computed values.

## Contents

| Module | Role |
|---|---|
| `lib` | Public API: `export`, `Request`, `Options`, `Export`, `RExportError`, `COVERED` |
| `script` | Script assembly: localized header, numbered sections, wrapped comments, and final `check()` comparison table |
| `data` | CSV generation (`wide`, `xy_wide`, unique column names, decimal-comma option) and the R data-loading block |
| `rcode` | Exact R string/numeric literals, CSV escaping, and `@key@` template substitution |
| `book` | Thin adapter reading Variance `ResultBook` values on top of `variance_core::results` helpers |
| `analyses` | Per-analysis exporters covering all 49 analyses in the Variance registry plus shared multiple-comparison helpers (`mc`) |

## Design choices

- Every exported script is self-contained and uses base R wherever possible (`t.test`, `aov`,
  `chisq.test`, `fisher.test`, `cor.test`, `lm`, `glm`, `nls`, `prcomp`, `hclust`, `kmeans`);
  optional packages are loaded only when needed (`lme4` for mixed models and random slopes,
  `nlme` for AR(1)/diagonal/unstructured REML covariance structures, `survival` / `MASS` for
  Kaplan-Meier and Cox regression).
- Reading sections, rows and displayed numbers from a `ResultBook` delegates to the shared
  helpers in `variance_core::results`, avoiding duplication with `variance-validate`.
- Unsupported analyses or options return typed `RExportError` values with clear user-facing
  messages.

## Tests

```bash
cargo test -p variance-rexport
```

Unit tests run everywhere without R. Integration tests in `tests/r_scripts.rs` run hundreds of
exported scripts through `Rscript` when R is installed (and skip cleanly otherwise).
