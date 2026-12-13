# Changelog

All notable changes to Variance are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.0] - 2026-12-13

### Added

- Variance runs in the browser, with nothing to install: <https://variance-stats.org/app/?demo>.
  Files are opened from the computer or dropped on the page, saved as downloads, and never sent
  anywhere. Running the checks in R or Python, automatic backups and printing stay in the
  desktop version.
- `--lang en|fr` option at startup (`?lang=fr` in the browser).
- Compare diagnostic markers using **DeLong’s test** on paired measurements or independent
  groups. View the overlaid ROC curves, confidence intervals for the AUC differences, adjusted
  pairwise comparisons and a global test for three or more curves.
- Assess agreement with **Cohen’s and Fleiss’ kappas**, **intraclass correlation** (six forms),
  **Lin’s concordance correlation** and **Passing-Bablok regression**. Check questionnaire
  reliability with **Cronbach’s alpha and McDonald’s omega**, including item-rest correlations
  and alpha after dropping each item.
- **Correlation** now includes Kendall’s tau-b, with exact P values for small untied samples.
  **Partial Correlation** reports Pearson or Spearman correlation before and after controlling
  for other variables, with a residuals plot.
- Compare groups after adjusting for a covariate with **ANCOVA** (adjusted means, multiple
  comparisons and parallel-slope test). **Equivalence and Non-Inferiority Tests** evaluate
  pre-specified margins on a mean difference or ratio for independent, paired or crossover data.
- Use **Fisher’s test** on larger contingency tables, with a reported fixed-seed Monte Carlo
  estimate when exact enumeration exceeds its budget. **Cochran’s Q** compares repeated
  binary responses and offers pairwise McNemar tests. **Stratified 2×2 Tables** estimates
  the common odds ratio and tests association (Cochran-Mantel-Haenszel) and homogeneity
  (Breslow-Day). **One-Way ANOVA** now offers the Jonckheere-Terpstra ordered trend test.
- Fit **negative binomial regression** for overdispersed counts and test overdispersion against
  Poisson. The power and sample-size calculator now covers one-way ANOVA, correlation and
  log-rank survival comparisons.
- The 61 analyses include standalone R and Python verification exports. The Start window offers
  44 worked datasets, including examples for cardiac biomarkers, an eight-item fatigue
  questionnaire and a trial across four hospitals. Both editions of the guide include worked
  examples and a chapter on agreement and reliability.

### Changed

- The **Agreement and Diagnostics** submenu groups rater agreement, scale reliability,
  method agreement and ROC analyses under **Analysis**.

### Fixed

- Nonlinear regression: a profile-likelihood confidence bound could lie too close to the
  estimate, or be finite instead of infinite, when the data barely determine the parameter
  (a decay measured on a few scattered points, for example).
- Nested t test and nested ANOVA, and the mixed models of one-way and three-way ANOVA: *t* and
  the difference between nearly equal groups could be off in their fifth significant digit.
- Cox regression: with very few subjects and covariates that order the events perfectly, every
  standard error could be shown as 0 with a one-point confidence interval. They are now very
  large, and each coefficient concerned has its warning.
- Cohen’s kappa now reports zero standard error when the marginal totals fix agreement
  exactly, including sparse rating tables. The z test is omitted when its denominator is zero.
- Reopening a 0.3.0 project preserves text-valued analysis parameters, including identifiers
  with leading zeros.
- Extreme-tail accuracy of the inverse regularized incomplete beta function (`inv_reg_inc_beta`)
  and Fisher *F* quantiles (`FisherF::quantile`), where linear bisection previously stalled at
  2⁻²⁰⁰ on tiny Satterthwaite degrees of freedom.
- Poisson and multiple logistic regressions whose estimates have no finite value (a group with
  only zeros, for example) could be refused with a message about collinear predictors; they now
  show a warning that the fit did not converge.
- **Check in R…** and **Check in Python…** of multiple regressions no longer report a difference
  when R² is 0 up to rounding.
- **Check in R…** and **Check in Python…** of three-way ANOVA no longer report a difference on
  the denominator degrees of freedom when each cell holds a single value.
- **Check in Python…** no longer reports false differences for the D’Agostino-Pearson test of
  perfectly symmetric values, McDonald’s omega at the limit of its factor model, and principal
  components of equal variance. Its scripts no longer stop with an error on survival curves
  where one group has no event, on Cox models with a possibly infinite coefficient, or when
  comparing the normal and lognormal distributions on identical values.
- Start window: a long example name no longer covers **Also draw its graph**, and the descriptions
  of the Multivariable and Nested tables are translated into French.

### Security

- Local document links in notes and constants show the file path for confirmation. Attachments
  show their name and type before opening or downloading. Variance blocks executable files,
  unsupported document types and links to network shares.
- Companion CSV files for R and Python verification protect text labels that a spreadsheet
  could interpret as formulas.
- Updated `serde_json` to 1.0.157 (RUSTSEC-2026-0649, 0650 and 0659). Variance does not use the
  features these advisories are about.

### Known issues

- On macOS, use **File › Open** or drag the `.var` file onto the Variance window to open a
  project. Double-clicking a project in the Finder remains unsupported.
- **Check in R…** of a three-way ANOVA with matched values can report a difference between two
  equal means. It is a rounding error of about 10⁻¹⁵, not a disagreement on the results.

## [0.3.0] - 2026-12-05

### Added

- macOS packages (Apple Silicon and Intel `.dmg`) and a Linux package (x86_64 `.tar.gz` with a
  desktop launcher) next to the Windows ones. The checks now run on Windows, macOS and Linux.
- **Check in Python**: every analysis (all 49) can be verified by an independent NumPy / SciPy
  script, run from Variance or saved with its data.
- French interface, switched live from **View › Language** or the preferences. It follows the
  system language by default.
- SuperPlot (nested replicates) and raincloud graph types.
- Journal figure presets (Nature, Science, Cell, PNAS, PLOS) and **Copy Methods**, a
  statistical analysis paragraph for manuscripts.
- Command Palette (**Ctrl+K**, **⌘K** on macOS) and an opt-in check for new versions.
- Import of the graph sheets linked to the imported tables of `.prism` archives.
- Citation metadata (`CITATION.cff`); the release notes give the Zenodo DOI.
- `--zoom` option of the screenshot mode.

### Changed

- Copy Methods writes from the options an analysis ran with and from its results.
- Journal presets use the text sizes of each journal's artwork guidelines.
- The guide opens in the language of the interface, and the French guide names the French menus.
- The README screenshots and demo animation show the current interface.

### Fixed

- The Kolmogorov-Smirnov P value is reported as two-tailed whatever the tails option.
- R scripts find the same root of an implicit equation as Variance.
- The update check ranks a stable version above its pre-releases.
- The Prism import summary counts the graph sheets it skips.

### Security

- On Windows, a name containing a typographic quote (’) could end the PowerShell literal used
  to open or print a file, and the rest of the name ran as a command. Such quotes are now
  escaped.
- A line break in a sheet, column or equation name could turn the rest of the name into code in
  the R and Python scripts that Variance runs. Names now stay on their comment line.
- A crafted `.xls`, `.xlsb` or `.ods` file could crash Variance or exhaust its memory on import
  ([RUSTSEC-2026-0628](https://rustsec.org/advisories/RUSTSEC-2026-0628)). Variance now reads
  spreadsheets with calamine 0.39.

### Known issues

- On macOS, double-clicking a `.var` file in the Finder does not open it: use **File › Open**
  or drag the file onto the Variance window.

## [0.2.0] - 2026-12-02

### Added

- Import of Prism files (`.prism`, `.prismt`, `.pzfx`): data tables and info sheets, with a
  guided summary.
- A guide chapter on moving from Prism to Variance, in English and French.
- Create Graphs dialog with suggestions from the data, selective import of sheets and
  spreadsheet worksheets, and drag-and-drop of files onto the window.

### Changed

- The Start window lists recent files in a menu next to Open.

### Fixed

- Ctrl+wheel and trackpad pinch zoom on graph and layout canvases.

## [0.1.1] - 2026-11-30

### Fixed

- Mann-Whitney test and R verification issues reported on 0.1.0.

## [0.1.0] - 2026-11-29

First public release.

[0.4.0]: https://github.com/maximedeprince/variance/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/maximedeprince/variance/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/maximedeprince/variance/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/maximedeprince/variance/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/maximedeprince/variance/releases/tag/v0.1.0
