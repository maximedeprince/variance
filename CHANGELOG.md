# Changelog

All notable changes to Variance are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.5.0] - 2026-12-27

### Added

- **Which Test?**, in the Start window, the **Analysis** menu, **Choose an Analysis** and the Command
  Palette: four questions at most lead to the right analysis, with the reason for the choice, its
  settings, the type of table and the way to lay out the data, and the other choices, such as the
  nonparametric version. If the active table suits, the analysis opens with its settings filled in;
  otherwise the Start window opens on the right type of table. The help asks what kind of values you
  have, never whether a normality test is significant.
- **Choose an Analysis** and the Command Palette find the analyses by everyday words, in French and in
  English, with or without accents: "compare 3 groups", "before after", "khi deux"…

### Fixed

- French guide: menus, windows, fields and choices are named as the French interface shows them,
  instead of by their English names. What the app shows in English, such as the tables of results,
  is still quoted in English.
- Guide: exporting a table or results is described as the app does it, through the **Export Table**
  window and its settings, instead of a file picker with four file types.
- Guide: survival tables do take start and end dates; the sentence of chapter 3 that said otherwise
  is gone.
- English guide: settings, buttons and tabs that had other names are named as the app shows them
  (Start window, **Save as default**, **Simulation** tab, **Open .py script**, **Example**…).
- French interface: the drop-down palette lists show **Niveaux de gris**, as the **Palette** menu does;
  the name kept in files and preferences is unchanged.
- French interface: the **Residuals** results tab is named **Résidus**, and the French guide calls it so.
- French interface: the calculator writes **ESM** for the standard error of the mean, as the rest of the
  app does.
- French guide and README: a Layout sheet is called a **planche** throughout, as the app calls it,
  instead of « layout » or « mise en page ».
- Data tables: values typed very fast, as a barcode reader does, or while the window is busy with a
  long recalculation each go to their own cell. They could stick together, lose digits or land in
  another row, without any message; with a screen reader running, an arrow key among them could even
  close Variance.

### Known issues

- On Linux, another program of your session can cut Variance off from the screen reader and from the
  **Open** and **Save** windows of the system until Variance restarts. It gets no access to your data.
  The flaw is in the `zbus` library
  ([RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724)); the library that speaks to
  the screen reader does not accept its corrected version yet.

## [0.4.1] - 2026-12-23

### Changed

- French interface: the right-click menus of graphs, layouts and tables, the quick format
  menus, the pictures of the table formats, the file types and the messages that were still in
  English are translated. The shortcuts shown in the menus name the keys of a French keyboard
  (Maj, Suppr, Échap). The tables of results and their summaries stay in English.
- The demonstration project opens on a figure instead of a table of numbers.
- **Format Graph**, **Format Axes**, the Inspector and the menus show only the settings that the
  type of graph draws. A double-click on a bubble plot, a heat map, a pie or a forest plot no longer
  opens symbols, error bars and lines that changed nothing, but its own settings: the variables of
  a bubble plot, for example, which were only in the Inspector. The commands that would change
  nothing are gray.
- Pie, donut, stacked bar and dot matrix of a table with several data sets: **Format Graph** has the
  list of the data sets, to choose the one shown.

### Fixed

- Linux: graphs exported as PNG, JPEG, TIFF, BMP or PCX had no text at all when Arial, Times
  New Roman and Courier New were missing, as they usually are. The equivalent fonts of the
  system are now used, and DejaVu Sans, embedded in Variance, comes last.
- In the browser, some thirty signs (x̄, xₙ, arrows, separators…) appeared as empty squares in
  the guide, the menus and the character palette.
- Heat map: a data set added from another table showed the values of the first table. Hidden data
  sets were drawn as well.
- Survival curves: a curve added from another table had the error bars and the ticks of the censored
  subjects of the first table.
- Pie, donut, stacked bar and dot matrix: after a category equal to zero, the parts no longer had
  the colors of the legend.
- Estimation plot: when the median had been chosen for another type of graph, the center lines were
  the medians, beside the interval of the difference of the means. They are always the means.
- Several settings had no effect: on survival curves, the text and the hidden entries of the legend,
  the style, the direction and the hiding of the error bars; on grouped graphs, the color of the
  line and the hidden symbols of points joined by lines, the fill and the border of box plots, the
  color of the error bars of scatter plots.
- Bubble plot: hiding the legend left the scales of colors and sizes.
- Column, grouped and survival graphs could show a second Y axis that their data did not follow. Only
  XY graphs have one.
- Very small P values are written “P < 0.0001” instead of “P = <0.0001” on significance
  brackets, in their dialog, in the calculators and in the summary of partial correlation.
- One-way ANOVA: with all values identical, the Jonckheere-Terpstra test could show P = 1 for
  some group sizes instead of refusing the data.
- Shapiro-Wilk test on three values: *P* could be off by up to 3 × 10⁻⁸ when the values are
  nearly equidistant.
- Smoothing spline: with X values far from zero compared with their range, such as the dates of an
  imported workbook (numbers near 46,000) over a few months, the curve was off, most often by a few
  percent of the range of Y and sometimes by much more. It no longer depends on the origin or the
  unit of X. An X column in the **Dates** format starts at zero and was not affected.
- Smoothing spline: with few distinct X values and many knots, the curve could oscillate far
  outside the data. Fewer knots are then used; the results give their number and a warning.
- Multiple logistic regression: with groups as the only predictors, a group with exactly one half
  of events could be classified below a cutoff of 0.5. The *P* value of the area under the ROC
  curve could also change with the order of the rows when two subjects have the same predicted
  probability.
- Passing-Bablok regression: with decimal measurements (in steps of 0.1 or 0.01, for example),
  rounding could misplace the pairwise slopes equal to −1. The slope and its interval were then a
  little off, most often by about 1% of the width of the interval, sometimes more with few samples.
  The result of the cusum test could also change with the order of the rows.
- Nonlinear regression: with weights 1/Y² and profile-likelihood intervals, a limit could be too far
  from the estimate or too close to it, shown as unknown, or given where there is none. Among 962
  simulated exponential decays with these settings, 44 had a wrong limit; 4 still do.
- McDonald's omega is computed to full precision. It had about seven correct digits, fewer when it
  was close to 0.
- **Check in R…** and **Check in Python…** of a smoothing spline leave aside the data sets with too
  few points, as Variance does, instead of comparing the wrong curves.
- **Check in R…** no longer reports a difference between two values that are both zero up to
  rounding: difference of two equal means (three-way ANOVA with matched values, for example),
  coefficient of a multiple regression, Hosmer-Lemeshow statistic. Nor does it on a *q* value that
  cannot be computed.
- **Check in R…** of a nonlinear regression looks for the limits of the intervals as Variance does,
  and no longer expects interpolated values from a fit that did not converge. Like **Check in
  Python…**, it no longer reports a difference on a parameter close to zero compared with its
  standard error.
- In a narrow window, a long message of the status bar no longer covers the zoom: it is cut, and
  shown whole when the pointer is over it.
- Guide: in the `Import` command of the scripts, the X values are column 1, not column 0.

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

[Unreleased]: https://github.com/maximedeprince/variance/compare/v0.5.0...HEAD
[0.5.0]: https://github.com/maximedeprince/variance/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/maximedeprince/variance/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/maximedeprince/variance/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/maximedeprince/variance/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/maximedeprince/variance/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/maximedeprince/variance/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/maximedeprince/variance/releases/tag/v0.1.0
