# variance-analysis

The analyses of Variance: each one turns a data table and its parameters into a
`ResultBook` (results tabs, output tables, curves, comparisons, warnings).

An analysis is described by an `AnalysisDef`: an identifier, its family (the *Analyze* menu),
the table types it accepts, a declarative parameter schema (`spec::ParamSpec`) and a pure run
function. The `registry` lists every definition; the menus, the *Analyze Data* dialog, the
scripts and the recalculation engine all read it, so an analysis is added in one place.

## Contents

| Module | Analyses |
|---|---|
| `processing` | Transforms, normalization, baseline subtraction, outliers, reshaping and filtering of tables |
| `explore` | Descriptive statistics, frequency distributions, normality tests, Pearson/Spearman/Kendall and partial correlation, area under curve, PCA |
| `groups` | t tests, equivalence and non-inferiority, one-, two- and three-way ANOVA, ANCOVA, trend tests, nested designs, contingency tables (including Cochran's Q and CMH), agreement and reliability (kappas, ICC, Lin, Bland-Altman, Cronbach and McDonald), ROC curves and DeLong comparisons |
| `regression`, `nonlin` | Linear, Deming, Passing-Bablok, multiple, logistic, Poisson, negative binomial and Cox regression; splines; nonlinear regression with its equation library (`equations`) |
| `survival` | Kaplan-Meier curves and their comparison |
| `cluster` | Hierarchical and k-means clustering |
| `simulate`, `montecarlo` | Random data sets, and Monte Carlo repetition of an analysis of them |

The shared building blocks are `input` (reading groups, XY sets and variables from a table),
`build` (cells and tables of results), `spec` (parameter schema) and `narrative` (results
written as sentences).

## Design choices

- A run function is pure: it reads an `AnalysisInput` and returns a book or an
  `AnalysisError`. The engine stores the book in the results sheet and runs the analysis
  again when its data or its parameters change.
- Long analyses are split by result section: a struct holds the design read from the table
  (for example `OneWay` for the one-way ANOVA), and one method or function builds each tab.
- Errors are typed: `AnalysisError::Input` when the data do not suit the analysis,
  `AnalysisError::Stats` for a computation that failed, and `AnalysisError::Internal` for a
  panic caught by `run`, so that a bug never loses the data of the user.
- Numbers come from `variance-stats`; this crate only chooses the procedures, arranges the
  results and words them.

## Tests

```bash
cargo test -p variance-analysis
```

The tests (`tests.rs`) run every analysis on sample data of a table type it accepts and check
results against reference values. The validation bench (`crates/variance-validate`)
compares every analysis with R; a frozen sample of its cases runs with the workspace tests.
