# variance-stats

The numerical and statistical engine of Variance, in pure Rust.

The crate knows nothing about data tables, projects or the user interface. Every procedure
takes plain slices of `f64` and returns a plain result structure, so that it can be tested
on its own against published reference values.

## Contents

| Layer | Modules |
|---|---|
| Numerics | `special` (gamma, beta and error functions), `quad`, `roots`, `linalg`, `random` |
| Distributions | `dist` (continuous and discrete laws), `range` (studentized range for multiple comparisons) |
| Descriptive statistics | `descriptive`, `freq`, `rank`, `outliers` |
| Tests | `ttest` (including equivalence), `anova`, `ancova`, `glm`, `mixed`, `multcomp`, `padjust`, `nonparam`, `normality`, `contingency`, `proportion`, `power` |
| Regression | `correlation`, `linreg`, `multireg`, `negbin`, `logistic`, `nonlin`, `smooth` |
| Survival, agreement and diagnosis | `survival`, `cox`, `roc` (including DeLong comparisons), `reliability` (Cronbach’s alpha and McDonald’s omega), `agreement` (Cohen's & Fleiss' kappas, ICC, Lin's CCC, Passing-Bablok) |
| Multivariate methods | `pca`, `cluster` |

Errors are reported with `StatsError`: not enough data, invalid argument, singular matrix,
or no convergence.

## Design choices

- Regressions work on transformed data and transform the results back exactly: centered and
  scaled predictors in `logistic` and `cox`, a response shifted by its first value in `glm`.
  The fits then stay accurate when the data are far from zero (values near 10⁹) or very
  small (10⁻⁸).
- Iterative fits report whether they converged (a `converged` flag, or a status for the
  nonlinear regression) instead of failing, and the analyses show it to the user.
- The random generator is seeded and reproducible, so that simulations and resampling give
  the same results from one run to the next.

## Tests

```bash
cargo test -p variance-stats
```

The unit tests compare each procedure with reference values that were published or computed
independently. The validation bench (`crates/variance-validate`) also compares the analyses
built on this crate with R.
