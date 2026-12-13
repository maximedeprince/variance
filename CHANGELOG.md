# Changelog

All notable changes to Variance are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Variance runs in the browser, with nothing to install: <https://variance-stats.org/app/?demo>.
  Files are opened from the computer or dropped on the page, saved as downloads, and never sent
  anywhere. Running the checks in R or Python, automatic backups and printing stay in the
  desktop version.
- `--lang en|fr` option at startup (`?lang=fr` in the browser).
- Five **agreement and reliability** analyses (bringing the registry from 49 to 54), each complete
  with **Copy Methods**, plain-language **Narrative results**, **Check in R…**, **Check in
  Python…**, differential R validation (frozen golden cases) and bilingual EN/FR guide sections:
  - **Cohen's Kappa (Two Raters)** (`kappa`), unweighted, linear and quadratic weights, with
    Fleiss-Cohen-Everitt standard errors, confidence interval, z test, maximum kappa and
    Landis-Koch benchmark.
  - **Fleiss' Kappa (Several Raters)** (`fleiss_kappa`), overall and per-category kappa with
    Fleiss-Nee-Landis standard errors and confidence interval.
  - **Intraclass Correlation (ICC)** (`icc`), one-way random, two-way random and two-way mixed
    models, absolute agreement or consistency, single rater or mean of the raters, F test against
    r0 (McGraw and Wong, 1996), Koo-Li benchmark and an *All forms* tab with the six Shrout-Fleiss
    forms.
  - **Lin's Concordance Correlation** (`ccc`), ρc with Fisher z confidence interval, precision r,
    accuracy Cb, scale and location shifts, and a B vs. A scatter plot with the line of identity.
  - **Passing-Bablok Regression** (`passing_bablok`), nonparametric shifted-median slope and
    intercept with distribution-free confidence intervals, cusum linearity test, fitted line on
    the input XY graph and Residuals output table.
- **Analysis of Covariance (ANCOVA)** (`ancova`): groups compared after adjustment for a
  covariate, from an XY table with one data set per group. Type II sums of squares (equal to
  Type III here), common slope, test of parallel lines, adjusted means with their confidence
  intervals, multiple comparisons (all pairs or against a control), compact letter display and
  parallel lines on the graph, with **Copy Methods**, **Narrative results**, **Check in R…**,
  **Check in Python…** and a built-in sample.
- **Equivalence and Non-Inferiority Tests** (`equivalence`): each group against a reference group
  (independent, paired or crossover data) or a reference value, on the difference of the means or
  the ratio of the geometric means, with two margins (TOST) or one, the matching 100(1 − 2α)%
  confidence interval and the usual two-tailed test beside it, with **Copy Methods**,
  **Narrative results**, **Check in R…**, **Check in Python…** and a built-in bioequivalence
  sample.
- **Compare ROC Curves (DeLong)** (`roc_compare`): compare two or more correlated ROC curves on the
  same subjects (with complete-case reporting) or one marker across independent groups (Student *t*
  test with Welch–Satterthwaite degrees of freedom matching `pROC`), with DeLong standard errors and
  confidence intervals, pairwise differences with multiplicity correction, omnibus chi-square test for
  three or more curves, overlaid ROC graph, **Copy Methods**, **Narrative results**, **Check in
  R…**, **Check in Python…**, 400 frozen R golden cases and a built-in cardiac-biomarkers sample.
- **Kendall's tau-b** rank correlation, a third option in **Correlation** (alongside Pearson and
  Spearman, in both XY and matrix/heatmap layouts), with exact P values for small untied samples
  (`n < 50`), tie-corrected normal approximation otherwise, and symmetric Brown–Benedetti
  asymptotic standard errors and confidence intervals, with **Copy Methods**, **Narrative
  results**, **Check in R…**, **Check in Python…** and differential R validation.
- **Partial Correlation** (`partial_corr`): Pearson or Spearman correlation between two variables
  adjusted linearly for one or more control variables (automatic QR rank detection drops collinear
  or constant controls), displayed side by side with the zero-order correlation and a residuals
  scatter plot with fitted line, with **Copy Methods**, **Narrative results**, **Check in R…**,
  **Check in Python…**, 400 frozen R golden cases and a built-in age-confounding sample.
- **Cronbach's Alpha and McDonald's Omega** (`cronbach`): internal consistency of a questionnaire
  or scale, reporting raw and standardized Cronbach's alpha with exact Feldt confidence interval,
  McDonald's omega total from a one-factor maximum-likelihood factor model (with Heywood-case and
  collinearity handling), item-total and corrected item-rest correlations, alpha-if-item-dropped,
  flagging or automatic reversal of reverse-scored items, item-diagnostics bar graph, **Copy
  Methods**, **Narrative results**, **Check in R…**, **Check in Python…**, 400 frozen R golden
  cases and a built-in eight-item fatigue questionnaire sample.
- **Fisher's exact test on general R×C contingency tables** (Freeman–Halton extension): exact
  enumeration up to 250,000 search nodes (matching R's `fisher.test()`), automatically switching
  to fixed-seed Patefield Monte Carlo simulation (20,000 tables, announced clearly with simulation
  count, seed and warning) on very large tables, with **Copy Methods**, **Narrative results**,
  **Check in R…**, **Check in Python…** and differential R validation.
- **Cochran's Q Test (Repeated Proportions)** (`cochran_q`): compare binary (0/1) outcomes across
  three or more matched conditions on the same subjects, reporting Cochran's Q, Wilson score
  confidence intervals per condition, pairwise McNemar post-hoc comparisons (exact binomial or
  chi-square, with Holm, Bonferroni, Holm–Šídák or Benjamini–Hochberg adjustment), positive-rate
  bar chart, **Copy Methods**, **Narrative results**, **Check in R…**, **Check in Python…**, 400
  frozen R golden cases and a built-in four-treatment crossover sample.
- **Jonckheere-Terpstra trend test** for ordered independent groups (e.g., increasing doses), an
  option in **One-Way ANOVA** (nonparametric, unpaired): exact Harding convolution P values when
  untied (`N ≤ 100`) and exact tie-corrected normal approximation otherwise, supporting two-sided,
  increasing and decreasing alternatives, optional Dunn post-hoc comparisons, **Copy Methods**,
  **Narrative results**, **Check in R…**, **Check in Python…** and differential R validation.
- **Stratified 2×2 Tables (Cochran-Mantel-Haenszel)** (`cmh`): conditional association across
  stratified 2×2 tables (both aggregated cell-count tables and subject-level rows), reporting the
  Cochran–Mantel–Haenszel χ² test (with optional continuity correction), Mantel–Haenszel common
  odds ratio with Robins–Breslow–Greenland confidence interval, crude pooled odds ratio (flagging
  Simpson's paradox in the narrative), Breslow–Day test of homogeneity (with optional Tarone
  adjustment), per-stratum forest plot, **Copy Methods**, **Narrative results**, **Check in R…**,
  **Check in Python…**, 400 frozen R golden cases and a built-in four-hospital multicenter trial
  sample.
- **Negative binomial regression** for overdispersed counts, a new type of **Multiple Linear
  Regression**: rate ratios, dispersion θ with its standard error, likelihood ratio test of
  overdispersion against Poisson, comparison of nested models, **Copy Methods**, **Check in R…**
  and **Check in Python…**. The **Narrative results** of counts now state whether the model
  predicts better than the intercept alone.
- **Power and sample size** calculator (**Tools › Calculators…**): one-way ANOVA (exact, from the
  noncentral *F* distribution), correlation and log-rank survival comparison, next to the *t* tests
  and two proportions.
- Five built-in sample datasets for the new analyses (biopsy grading for Cohen's kappa, chest
  X-ray ratings for Fleiss' kappa, knee-angle measurements for ICC, blood glucose assays with
  an outlier for Passing-Bablok, and ticks counted on voles for the negative binomial regression;
  37 built-in samples in total).
- New bilingual guide chapter **22. Agreement between raters and reliability** (EN & FR) and
  sections on Lin's CCC and Passing-Bablok regression in chapter **19. Method comparison and ROC
  curves**.

### Fixed

- Extreme-tail accuracy of the inverse regularized incomplete beta function (`inv_reg_inc_beta`)
  and Fisher *F* quantiles (`FisherF::quantile`), where linear bisection previously stalled at
  2⁻²⁰⁰ on tiny Satterthwaite degrees of freedom.
- Poisson and multiple logistic regressions whose estimates have no finite value (a group with
  only zeros, for example) could be refused with a message about collinear predictors; they now
  show a warning that the fit did not converge.
- **Check in R…** and **Check in Python…** of multiple regressions no longer report a difference
  when R² is 0 up to rounding.
- Start window: a long example name no longer covers **Also draw its graph**, and the descriptions
  of the Multivariable and Nested tables are translated into French.

### Security

- Updated `serde_json` to 1.0.157 (RUSTSEC-2026-0649, 0650 and 0659). Variance does not use the
  features these advisories are about.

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

[Unreleased]: https://github.com/maximedeprince/variance/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/maximedeprince/variance/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/maximedeprince/variance/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/maximedeprince/variance/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/maximedeprince/variance/releases/tag/v0.1.0
