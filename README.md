<p align="right"><b>English</b> · <a href="README.fr.md">Français</a></p>

<p align="center">
  <img src="crates/variance/assets/variance.png" alt="Variance icon" width="104">
</p>

<h1 align="center">Variance</h1>

<p align="center">
  <b>Native biostatistics, curve fitting, and publication-grade scientific graphing, written in pure Rust.</b><br>
  Enter data, run validated statistical analyses, and export crisp figures: tables, analyses,
  graphs, and page layouts stay linked and recompute together.
</p>

<p align="center">
  <a href="https://variance-stats.org/app/?demo&amp;lang=en"><img src="docs/images/readme/button-try-en.svg" height="50" alt="Try it in your browser"></a>&nbsp;&nbsp;<a href="https://github.com/maximedeprince/variance/releases/latest"><img src="docs/images/readme/button-download-en.svg" height="50" alt="Download Variance"></a><br>
  <sub>Opens on a demo project in a few seconds: nothing to install, no account, and your data stays on your computer.</sub>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-0F6B78?style=flat-square" alt="GPL-3.0-or-later license"></a>
  <img src="https://img.shields.io/badge/Rust-1.89%2B-B7410E?style=flat-square&logo=rust&logoColor=white" alt="Rust 1.89+">
  <img src="https://img.shields.io/badge/unsafe-forbidden-16A34A?style=flat-square" alt="unsafe forbidden">
  <a href="validation/REPORT.md"><img src="https://img.shields.io/badge/R%20%C2%B7%20Dec%202026-100%25%20(100%2C057)-059669?style=flat-square&logo=r&logoColor=white" alt="December 2026 campaign against R and NIST"></a>
  <a href="validation/PYTHON_REPORT.md"><img src="https://img.shields.io/badge/verified%20vs%20Python-100%25%20(61%2F61%20%C2%B7%202%2C718%20scripts)-0284C7?style=flat-square&logo=python&logoColor=white" alt="Verified against Python (NumPy/SciPy)"></a>
  <a href="https://doi.org/10.5281/zenodo.24693963"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fzenodo.org%2Fapi%2Frecords%2F24693963&query=%24.doi&label=DOI&color=1682D4&style=flat-square&logo=zenodo&logoColor=white" alt="Zenodo DOI (latest release)"></a>
  <a href="CONTRIBUTING.md"><img src="https://img.shields.io/badge/PRs-welcome-2563EB?style=flat-square" alt="PRs welcome"></a>
</p>

<p align="center">
  <a href="https://variance-stats.org/"><b>Website</b></a> ·
  <a href="docs/guide/en/00-index.md"><b>User Guide</b></a> ·
  <a href="validation/REPORT.md"><b>Validation Report (R)</b></a> ·
  <a href="validation/PYTHON_REPORT.md"><b>Python Verification Report</b></a> ·
  <a href="ARCHITECTURE.md"><b>Architecture</b></a> ·
  <a href="CONTRIBUTING.md"><b>Contributing</b></a> ·
  <a href="https://github.com/maximedeprince/variance/issues"><b>Issues</b></a>
</p>

<p align="center">
  <a href="https://variance-stats.org/app/?demo&amp;lang=en"><img src="docs/images/readme/demo.gif" alt="Variance walkthrough: Start window with Prism/Excel import, structured scientific tables with live Inspector, nonlinear curve fitting, One-Way ANOVA results, 1-click Check in Python verification, raincloud plot, four-panel publication layout, then the French interface in dark mode"></a>
</p>

<p align="center"><sub>A 21-second tour of the built-in demonstration project (click it to open the same project in your browser): structured tables, nonlinear curve fitting, statistical results checked in R or Python in 1 click, raincloud plots, multi-panel layouts, and the French interface in dark mode.</sub></p>

| **8** | **61** | **104** | **48** | **20** | **0** |
|:-:|:-:|:-:|:-:|:-:|:-:|
| specialized table types | statistical analyses | built-in equations | graph types | bilingual guide chapters (EN / FR) | discrepancies in 100,057 R and NIST comparisons (Dec 2026) |

<p align="center">
  <a href="#try-it-in-your-browser">Try it online</a> ·
  <a href="#features">Features</a> ·
  <a href="#verify-any-result-in-r-or-python">Check in R &amp; Python</a> ·
  <a href="#validated-against-r">Validated against R</a> ·
  <a href="#installation--quick-start">Quick Start</a> ·
  <a href="#command-line-interface">CLI</a> ·
  <a href="#documentation">Documentation</a> ·
  <a href="#architecture--code-organization">Architecture</a> ·
  <a href="#quality--ci">Quality</a> ·
  <a href="#license">License</a>
</p>

---

## Try It in Your Browser

[**Open Variance online**](https://variance-stats.org/app/?demo&lang=en) to inspect
every table type, statistical test, curve fit, annotated figure, and page layout of the
demonstration project, or [start from an empty project](https://variance-stats.org/app/?lang=en)
and drop your own file on the page. It is the same Rust code compiled to WebAssembly: everything is
calculated on your computer, without a server, and no file leaves the page.

| In the browser | What the desktop version adds |
|---|---|
| Every table type, analysis, equation, and graph | **Check in R** / **Check in Python** run in one click (the browser saves the script for you to run) |
| Opening `.var`, Excel, CSV, `.prism`, and `.pzfx` files, and pasting cells from a spreadsheet | Automatic backups, and preferences kept between sessions |
| Figures saved as PDF, SVG, PNG, Word, or PowerPoint | Graphs copied straight into Word or PowerPoint, and printing |
| Projects saved as `.var` files, to carry on in the desktop version | Files linked to a table, and the `variance-cli` command line |

The first visit downloads about 6 MB. The interface is made for a computer, with a mouse and a
keyboard. For daily work, download the package for [**Windows, macOS, or Linux**](#installation--quick-start).

---

## Features

### Tables Designed for Statistics

Every table matches the experimental design of the analysis it prepares. Variance provides eight
purpose-built table types: **XY**, **One factor**, **Two factors**, **Contingency**, **Survival**,
**Proportions**, **Multivariable**, and **Nested**. Replicates live side by side in subcolumns,
and pre-summarized inputs (mean with SD, SEM, or %CV, with or without N) can be entered directly.
The **Inspector** on the right lets you adjust table type, X/Y format, or replicate count without
re-entering data.

![XY table in the demonstration project: two triplicate dose-response series with the right-hand Inspector showing table type, value format, and datasets](docs/images/readme/table-donnees.png)

- **Spreadsheet workflow:** copy/paste, numeric series, row/column insertion, and dot or comma
  decimal separators.
- **Non-destructive exclusions & styling:** excluded values remain visible while leaving all
  calculations; cell highlights and per-point overrides (**Point Style**).
- **Worked sample datasets:** 44 built-in datasets across all 8 table types covering every major
  analysis family and matching the step-by-step examples in the guide.
- **Flexible import & drag-and-drop:** CSV, TXT, single or multi-worksheet Excel/ODS
  (`.xlsx`, `.xls`, `.xlsb`, `.ods`), and XML exchange files (`.xml`, `.pzfx`) with live
  preview, filters, unstacking, optional live links, and drag-and-drop onto the window.
- **Prism import:** Open or drag-and-drop a `.prism`, `.prismt`, or `.pzfx` file (or import
  only selected sheets via **File › Import Data…** / **File › Add Sheets from a File…**) to bring
  data tables (including replicate subcolumns, subcolumn titles, dates, elapsed times, exclusions,
  and categorical levels), info sheets (notes and constants), and (for `.prism`/`.prismt`
  archives) best-effort linked graph sheets (graph type, titles, orientation, legend, and axis
  titles/scales/ranges) into Variance. An import summary explains what transferred (and reports
  any skipped tables or graphs), links to the built-in Prism transition guide, and offers opt-in
  **Create Graphs…** with per-table graph suggestions.

### Publication-Ready Graphs

Every table receives a linked graph by default that updates automatically whenever data or
analyses change, and regressions overlay their fitted curves and confidence bands directly.

<table>
  <tr>
    <td valign="top"><img src="docs/images/readme/graphe-dose-reponse.png" width="400" alt="Two sigmoid dose-response curves fitted by nonlinear regression with error bars and confidence bands"></td>
    <td valign="top"><img src="docs/images/readme/graphe-comparaisons.png" width="400" alt="Grouped scatter plot with mean, SEM error bars, and Tukey significance brackets"></td>
  </tr>
  <tr>
    <td align="center"><sub>Nonlinear regression: fitted curves, error bars, confidence bands</sub></td>
    <td align="center"><sub>One-factor scatter plot, mean ± SEM, Tukey brackets</sub></td>
  </tr>
  <tr>
    <td valign="top"><img src="docs/images/readme/graphe-barres-erreurs.png" width="400" alt="Side-by-side grouped bar chart with mean and SD error bars"></td>
    <td valign="top"><img src="docs/images/readme/graphe-survie.png" width="400" alt="Kaplan-Meier survival curves with censoring ticks and number-at-risk table"></td>
  </tr>
  <tr>
    <td align="center"><sub>Grouped bars, mean ± SD</sub></td>
    <td align="center"><sub>Kaplan-Meier survival curves &amp; number-at-risk table</sub></td>
  </tr>
  <tr>
    <td valign="top"><img src="docs/images/readme/graphe-bulles.png" width="400" alt="Multivariable bubble plot with color by sex, size by age, and confidence ellipses"></td>
    <td valign="top"><img src="docs/images/readme/graphe-anneau.png" width="400" alt="Donut chart of four categories with percentage labels"></td>
  </tr>
  <tr>
    <td align="center"><sub>Bubble plot: color, size, and group confidence ellipses</sub></td>
    <td align="center"><sub>Parts of a whole (donut chart)</sub></td>
  </tr>
</table>

- **48 graph types** across all 8 table families: XY (scatter, lines, areas, bars, individual
  replicates), one-factor & nested (native **SuperPlot** for biological/technical replicates,
  **Raincloud plot**, scatter, bars, box-and-whisker, violin, before-after, estimation plots),
  two-factor (grouped/stacked/separated bars, heat maps, forest plots), survival, parts of a whole,
  and multivariable (bubble plots, heat maps, dendrograms).
- **9 scientific journal figure presets:** apply column widths, plot dimensions, and publication
  typography for *Nature* (89 / 183 mm), *Science* (55 / 120 mm), *Cell* (85 / 174 mm), *PNAS*
  (87 / 178 mm), and *PLOS* (190.5 mm) in one click from **Format Axes**, the **Inspector**, or
  **Page Size…**.
- **Analysis-driven annotations:** mouse-draggable pairwise significance brackets (asterisks or
  P values), compact letter displays, survival number-at-risk tables, plus logarithmic,
  probability, and broken axes.
- **Multi-table graphs & rich objects:** combine data sets from multiple tables on one graph with
  per-series stacking or superimposition; choose sans-serif, serif, or monospace fonts; double-click
  any axis, dataset, curve, bracket, or legend to format it; add rich text (superscripts,
  subscripts, stacked fractions, radicals, overlines, LaTeX-style symbols), shapes, arrows,
  embedded tables, and raster or vector (`SVG`, `EMF`, `WMF`) pictures; harmonize multiple graphs
  with **Match Graphs to an Example** (live Before / After preview).

<p align="center">
  <img src="docs/images/readme/types-de-graphes.png" width="600" alt="Graph Type dialog showing thumbnails and live preview on the active dataset">
</p>

### 61 Linked Statistical Analyses

Start an analysis from any data table (**Analyze**) to create a linked results sheet. Edit a
single input cell and every downstream analysis, curve, significance bracket, and layout updates
automatically. Output tables can be graphed or chained into further analyses. Every results sheet
also includes **Copy Methods**, which generates a manuscript-ready *Statistical Analysis*
paragraph citing the exact test, model options, confidence level, and Variance version across all
61 analyses.

![One-Way ANOVA results sheet showing F, P, R², Brown-Forsythe and Bartlett tests, tabs for multiple comparisons, compact letters, residuals, narrative results, and the Copy Methods, Check in R and Check in Python buttons](docs/images/readme/resultats-anova.png)

| Family | Included analyses |
|---|---|
| **Data processing** | Transforms (including concentration scaling), normalize, baseline subtraction & column math, prune rows, transpose, fraction of total, outlier detection (ROUT/Grubbs), reshape tables, filter rows, compute variables |
| **Describe & explore** | Descriptive statistics, row statistics, correlation (Pearson, Spearman, Kendall), partial correlation, frequency distribution, normality tests, observed vs. expected, smoothing, derivative & integral, area under curve, PCA, multiple P values (FDR) |
| **Curves & regression** | Nonlinear regression, standard-curve interpolation, simple linear & logistic regression, spline & LOWESS smoothing, Deming & Passing-Bablok regression, multiple linear, logistic, Poisson & negative binomial regression, Cox proportional hazards, function plotting |
| **Compare groups** | Unpaired/paired t tests, Welch, Mann-Whitney, Wilcoxon, one-sample tests, one-/two-/three-way ANOVA (ordinary, repeated measures, REML mixed model, Welch/Brown-Forsythe, Kruskal-Wallis, Friedman, post-hoc tests), row-by-row t tests, nested t test & ANOVA, ANCOVA, equivalence and non-inferiority, Jonckheere-Terpstra trend, contingency tables (Fisher, chi-square), McNemar, Cochran's Q, stratified 2×2 tables (CMH and Breslow-Day) |
| **Agreement and Diagnostics** | Cohen's and Fleiss' kappas, ICC, Lin's concordance, Bland-Altman, Cronbach's alpha and McDonald's omega, ROC curves and DeLong comparisons |
| **Survival** | Kaplan-Meier survival curves, log-rank & Gehan-Breslow-Wilcoxon comparisons, hazard ratios |
| **Clustering** | Hierarchical clustering (dendrograms), k-means |
| **Simulate** | Random XY data, random groups, random 2×2 tables, Monte Carlo simulations |

When you are not sure which one you need, **Which Test?** asks four questions at most: the goal, the
groups, the same subjects or not, and the kind of values. It then gives the analysis and the reason
for the choice, its settings, the table it needs, and the other choices, such as the nonparametric
version. If the active table suits, a button opens the analysis with its settings filled in. The help
never asks whether a normality test is significant: [chapter 11 of the
guide](docs/guide/en/11-choosing-a-test.md) says why. The searches also find an analysis by everyday
words, such as “compare 3 groups” or “before after”.

<p align="center">
  <img src="docs/images/readme/choix-du-test.png" width="600" alt="Which Test? window: the four answers given, the one-way ANOVA recommended with the reason for the choice, its settings, the table it needs, four other choices, and the Open the Analysis button">
</p>

### Nonlinear Regression & 104-Equation Library

<table>
  <tr>
    <td valign="top"><img src="docs/images/readme/regression-parametres.png" width="400" alt="Nonlinear regression parameter dialog open on the Dose-response agonists family"></td>
    <td valign="top"><img src="docs/images/readme/regression-resultats.png" width="400" alt="Nonlinear regression results table with Bottom, Top, LogEC50, HillSlope, EC50, standard errors, profile-likelihood confidence intervals, R², and AICc"></td>
  </tr>
  <tr>
    <td align="center"><sub>Equation library &amp; model configuration</sub></td>
    <td align="center"><sub>Parameter estimates, SE, profile-likelihood CIs, AICc</sub></td>
  </tr>
</table>

- **104 built-in equations** across 15 families: lines & polynomials, exponentials, growth,
  dose-response (agonists, inhibitors, specialty models), saturation & competitive binding,
  binding & enzyme kinetics, peaks & distributions, periodic functions, linear-quadratic, and
  standard curves.
- **Custom equation language (`variance-expr`):** user-defined explicit, implicit (root-solved),
  and differential (`Y' = …`, RK4-integrated) equations saved right inside the project.
- **Full fitting toolkit:** Levenberg-Marquardt optimizer, global fits with shared parameters,
  constraints, weighting (`1/Y²`, `1/X²`, …), robust fitting with ROUT outlier detection,
  asymptotic and profile-likelihood confidence intervals, confidence/prediction bands, AICc and
  extra sum-of-squares F model comparison, and unknown interpolation.

### Verify Any Result in R or Python

#### Check in R (all 61 analyses)

Every supported results sheet includes a **Check in R…** button that opens an interactive
verification dialog with three workflows:

- **Run in R now**: detects your local R installation (`PATH`, `VARIANCE_RSCRIPT`, or standard
  Windows/macOS/Linux folders), runs the independent R script in the background, and displays the
  side-by-side comparison table and agreement verdict right inside Variance.
- **Open in R / RStudio**: writes the commented `.R` script and companion `.csv` data to a
  temporary folder and opens the script directly in your default R editor.
- **Save script & data…**: exports the commented R script (English or French) and exact analyzed
  `.csv` data to a folder of your choice for archiving or publication supplementary materials.

Scripts use English by default. Set **Script language** in the dialog to change it. The script
prints `sessionInfo()` after the comparison to record the R and package versions used.

![Results sheet toolbar with the Copy Methods, Check in R and Check in Python buttons](docs/images/readme/check-in-r.png)

```text
Comparison with Variance

 Quantity                                  Variance     R            Agreement
 F                                         92.12422     92.12422     yes
 P value                                   4.021277e-11 4.021277e-11 yes
 R squared                                 0.897685     0.897685     yes
 Between groups: SS                        1285.528     1285.528     yes
 Brown-Forsythe test: P value              0.4604015    0.4604015    yes
 Bartlett's statistic (corrected)          2.589494     2.589494     yes
 Control vs. Treated A - CI, lower limit   -10.23395    -10.23395    yes
 …

R and Variance agree on all compared values (42 values).
```

**All 61 analyses in Variance are covered**, including descriptive statistics, two-group and
one-sample tests, one-/two-/three-way ANOVA (ordinary, repeated measures, REML mixed-effects models
with random slopes and AR(1)/diagonal/unstructured covariance structures via `lme4`/`nlme`,
Kruskal-Wallis, Friedman, and multiple comparisons), correlation, simple and multiple linear,
Deming, Passing-Bablok, logistic, Poisson, negative binomial, Cox, and nonlinear regression, standard-curve
interpolation, splines & LOWESS, ROC curves, Bland-Altman, Lin's concordance correlation, Cohen's
and Fleiss' kappas, intraclass correlation (ICC), contingency & McNemar, Kaplan-Meier survival,
PCA, hierarchical & k-means clustering, data transforms/reshaping, and simulations.

#### Check in Python (`NumPy` / `SciPy`, all 61 analyses)

Every results sheet across **all 61 analyses** also offers **Check in Python…**
(`variance-pyexport`), with the same three workflows (**Run in Python now**, **Open in editor**,
**Save script & data…**), localized EN/FR comments, automatic Python / `NumPy` / `SciPy` version
reporting, and side-by-side verification against Variance's computed values, spanning descriptive
statistics, normality, outliers, group comparisons, one-/two-/three-way ANOVA (including matched
REML three-way and nested REML), correlation, simple/multiple linear, Poisson, negative binomial, Deming,
Passing-Bablok, logistic, Cox (Efron/Breslow & Schoenfeld PH), nonlinear regression and
standard-curve interpolation, splines & LOWESS, function plotting, ROC, Bland-Altman, Lin's
concordance correlation, Cohen's & Fleiss' kappas, ICC, contingency & McNemar, Kaplan-Meier
survival, PCA, hierarchical & *k*-means clustering, data transforms/reshaping, and simulations.

Specialized options that pure `NumPy`/`SciPy` cannot faithfully match without extra packages (such
as the REML mixed-effects model of one-way repeated measures, two-way repeated-measures ANOVA,
data entered as mean, SD and N, or the robust, Poisson, 1/SD²-weighted and ROUT options of
nonlinear regression) report a clear message directing you to **Check
in R…**.

Exported Python scripts are verified independently by their own test suite and CI workflow
([**Verification against Python**](.github/workflows/python-verification.yml)): **2,718** executed
scripts across all 61 analyses (English & French, decimal point & decimal comma), **86,819**
quantities compared, **0 discrepancies** (see
[`validation/PYTHON_REPORT.md`](validation/PYTHON_REPORT.md) and pinned versions in
[`validation/python/requirements.txt`](validation/python/requirements.txt)).

### Built-In Bilingual Guide (English & French)

<table>
  <tr>
    <td valign="top"><img src="docs/images/readme/guide-accueil-en.png" width="400" alt="Variance built-in guide home page with table of contents, search, FR/EN toggle, and chapter cards"></td>
    <td valign="top"><img src="docs/images/readme/guide-chapitre-en.png" width="400" alt="Curve fitting chapter in the built-in statistics tutorial showing exact formulas and section navigation"></td>
  </tr>
  <tr>
    <td align="center"><sub>Guide home: chapter cards, instant search, FR / EN toggle</sub></td>
    <td align="center"><sub>Statistics tutorial: exact formulas &amp; worked examples</sub></td>
  </tr>
</table>

Press **F1** (**Help › User Guide**) anytime to open the embedded guide (~17 hours of reading
across 7 User Guide chapters and 13 Statistics Tutorial chapters) documenting assumptions, exact
formulas, degrees of freedom, worked examples, and common pitfalls, compiled directly into the
binary with accent- and case-insensitive search.

### Layouts, Rich-Text Notes, Exports, Bilingual UI & Productivity

- **Page layouts:** arrange multiple graphs, empty placeholders, frozen snapshots or live linked
  graphs with explicit scale, crop margins, and free rotation, embedded tables, raster or vector
  images, and rich-text annotations on a printable page by dragging or using **Arrange Graphs…**;
  apply any of the **9 journal figure presets** directly from **Page Size…** or the **Inspector**.
- **Info & notes sheets:** reusable project constants, rich-text formatting (bold, italic,
  underline, superscript/subscript, colors, indents, tab stops), and clickable web links.
- **Deterministic exports:** PDF, SVG, EPS, EMF, WMF (vector); PNG, JPEG, TIFF (RGB or LZW CMYK),
  BMP, PCX (raster at custom DPI); tables in CSV, TSV, XML, HTML (with full export options and live
  preview); native `.docx` (Word) and `.pptx` (PowerPoint) export with configurable layout, PNG DPI
  or vector EMF figures; atomic Windows vector EMF + 300 dpi PNG clipboard copy. Screen rendering
  and file exports share the exact same `DisplayList` and PDF font metrics.
- **Native project format:** atomic zip + JSON `.var` projects and `.vart` templates, automatic
  crash-recovery backups, multi-level coalesced undo/redo, and sheet locking.
- **Live bilingual interface (EN / FR) & themes:** automatic OS language detection (French on
  French systems, English otherwise) with instant, zero-restart switching via **View › Language**,
  **Preferences › View**, or the Command Palette; instant light/dark theme toggle (graphs stay
  paper-white like print).
- **Command Palette & opt-in updates:** press **Ctrl+K** (**⌘K** on macOS) to fuzzy-search sheets,
  commands, compatible analyses (by name or by everyday words), language, and theme from the
  keyboard; **Help › Check for Updates…** checks GitHub Releases strictly on demand (zero automatic
  background connections).

![Four-graph layout in dark mode](docs/images/readme/theme-sombre.png)

---

## Development and validation

A substantial portion of Variance’s code was generated with AI assistance. The project aims to keep its source code readable and documented so that contributors and reviewers can inspect how analyses are implemented.

Scientific software needs to produce results that others can check independently. Variance’s test suite compares results against R, and **Check in R** exports the analyzed data and a script that reruns the analysis and records the R and package versions used. Reports of discrepancies are welcome. A minimal dataset and the analysis settings help contributors reproduce and investigate them.

## Validated Against R

Variance is continuously checked by a dedicated differential validation suite
([`crates/variance-validate`](crates/variance-validate/README.md)) against **R 4.6.2** and
certified **NIST StRD** datasets across extreme regimes: Gaussian and skewed data, ties, missing
values, tiny sample sizes, unbalanced groups, huge offsets (`10⁹`), tiny scales (`10⁻⁸`), censored
survival data, and sparse contingency tables. R is used solely as an external reference oracle;
zero R code is reused inside Variance.

| Metric | December 13, 2026 (seed `731204`) | November 25, 2026 (seed `2029`) |
|---|---|---|
| **Test cases** | **100,043** (99,997 generated across 61 analyses, 14 NIST datasets, 32 classic R dataset cases) | **60,048** *(60,002 generated across 43 analyses, 14 NIST StRD certified datasets, 32 classic R datasets)* |
| **Comparisons** | **100,057** | **60,062** *(NIST datasets verified against both R and certified values)* |
| **Individual quantities checked** | **4,170,582** | **2,702,604** |
| **Discrepancies** | **0** (95,955 agreements, 4,097 mutual refusals and 5 comparisons outside reference coverage) | **0** (**100% agreement**) |
| **Reference environment** | R 4.6.2 ([versions used](validation/REPORT.md)) | R 4.6.2 |

- **Strict tolerances:** `1e-9` relative for closed-form formulas, `1e-6` for numerical integration
  and iterative solvers (studentized range, multivariate *t*, REML), `1e-5` for nonlinear
  regression, plus a double-precision rounding floor. Tolerances are never loosened to hide a bug:
  the bench uncovered and helped fix **80 defects**, each locked down with a regression test
  ([`validation/DISCREPANCIES.md`](validation/DISCREPANCIES.md)).
- **Offline CI protection:** a frozen golden sample of **17,399 cases** across **all 61 analyses**
  (plus live verification of **all 104 built-in equations**) runs automatically inside
  `cargo test --workspace` without needing R installed.

See [`validation/README.md`](validation/README.md) and [`validation/REPORT.md`](validation/REPORT.md)
for methodology, tolerances, and full per-analysis results.

---

## Installation & Quick Start

### Prebuilt Packages (Windows, macOS & Linux)

Download the latest release from the
[**GitHub Releases**](https://github.com/maximedeprince/variance/releases/latest) page:

| Platform | File | Contents |
|---|---|---|
| **Windows (x64)** | `Variance-<version>-windows-x64.exe` | Standalone desktop app (statically linked CRT, zero dependencies) |
| **Windows (x64)** | `Variance-<version>-windows-x64.zip` | Desktop app + `variance-cli.exe` + third-party licenses |
| **macOS (Apple Silicon)** | `Variance-<version>-macos-arm64.dmg` | `Variance.app` (with `variance-cli`) and third-party licenses |
| **macOS (Intel)** | `Variance-<version>-macos-x64.dmg` | `Variance.app` (with `variance-cli`) and third-party licenses |
| **Linux (x64)** | `Variance-<version>-linux-x64.tar.gz` | `variance`, `variance-cli`, `variance.desktop`, `install.sh`, and licenses |
| **All platforms** | `SHA256SUMS.txt` | Verified SHA-256 checksums for every release file |

- **macOS first launch:** The `.dmg` bundle is ad-hoc signed (not Apple-notarized), so macOS
  blocks its first launch. After dragging `Variance.app` to `/Applications`, open it once, then
  click **Open Anyway** in **System Settings › Privacy & Security** (on macOS 14 and earlier,
  right-click `Variance.app` › **Open** also works), or run
  `xattr -dr com.apple.quarantine /Applications/Variance.app`. Open projects via **File › Open…**
  or drag-and-drop onto the Variance window.
- **Linux desktop launcher:** Extract the archive and run `./install.sh` to install `variance` and
  `variance-cli` into `~/.local/bin` along with the icon and desktop entry (`variance.desktop`).

Between tagged releases, every push to `main` publishes fresh artifacts for 7 days under
[**Actions › Release builds**](https://github.com/maximedeprince/variance/actions/workflows/release.yml).

### Build from Source

Requires [Rust](https://rustup.rs) stable `1.89+` (edition 2024; CI tests with `1.92.0`). On
Linux, install standard X11/Wayland development libraries and `xdg-desktop-portal` for native file
dialogs.

```bash
git clone https://github.com/maximedeprince/variance.git
cd variance
cargo build --release
```

This builds two binaries in `target/release/`:

| Binary | Purpose |
|---|---|
| `variance` | Native desktop application (`egui` / `eframe`) |
| `variance-cli` | Headless batch processing & export CLI |

Launch the desktop app (or pass a `.var` project file directly):

```bash
cargo run --release -p variance
# Headless screenshot capture (great for visual regression checks & docs):
cargo run --release -p variance -- \
  --screenshot preview.png --demo --theme light --sheet "Graph:Three groups" --size 1440x900
# Sharper figures: --zoom enlarges the interface as Ctrl+= does (here the 1440 x 900 layout
# drawn at 1.5 pixels per point)
cargo run --release -p variance -- \
  --screenshot preview.png --demo --theme light --sheet "Graph:Three groups" --size 2160x1350 --zoom 1.5
```

The version for the browser is built into `target/web`, a static folder for any web server. It takes
the WebAssembly target and the `wasm-bindgen` command of the version named in `Cargo.lock`:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
sh crates/variance/web/build.sh
python -m http.server --directory target/web   # then open http://localhost:8000/?demo
```

<p align="center">
  <img src="docs/images/readme/accueil.png" width="680" alt="Variance Start window showing table type cards, format settings, live preview, and Demo project / Which Test? / Guide buttons">
</p>

---

## Command-Line Interface

`variance-cli` brings every headless batch workflow and `.vrs` automation script to terminals and
CI pipelines:

```bash
variance-cli demo ./demo                          # generate demo project + PNG figures
variance-cli info study.var                       # list sheets and metadata
variance-cli recalc study.var --save              # recalculate all analyses in dependency order
variance-cli export study.var all ./figures --format pdf
variance-cli export study.var "Dose-response" figure.png --dpi 600
variance-cli export study.var "About this demo" notes.pdf
variance-cli table study.var "Table 1" data.csv
variance-cli run pipeline.vrs --project study.var --save updated.var
variance-cli convert legacy.pzfx study.var
variance-cli analyses                             # print full analysis catalog
variance-cli equations                            # print 104-equation library
```

---

## Documentation

<details>
<summary><b>Browse all 20 embedded guide chapters (English &amp; French)</b></summary>

| # | English | Français |
|---:|---|---|
| - | [Guide home](docs/guide/en/00-index.md) | [Accueil du guide](docs/guide/fr/00-index.md) |
| **User Guide** | | |
| 1 | [Getting started](docs/guide/en/01-getting-started.md) | [Premiers pas](docs/guide/fr/01-getting-started.md) |
| 2 | [The interface](docs/guide/en/02-interface.md) | [L'interface](docs/guide/fr/02-interface.md) |
| 3 | [Data tables](docs/guide/en/03-data-tables.md) | [Les tables de données](docs/guide/fr/03-data-tables.md) |
| 4 | [Graphs](docs/guide/en/04-graphs.md) | [Les graphes](docs/guide/fr/04-graphs.md) |
| 5 | [Layouts, results and notes sheets](docs/guide/en/05-layouts-results-info.md) | [Layouts, résultats et feuilles de notes](docs/guide/fr/05-layouts-results-info.md) |
| 6 | [Import, export, print](docs/guide/en/06-import-export-print.md) | [Importer, exporter, imprimer](docs/guide/fr/06-import-export-print.md) |
| 7 | [Coming from GraphPad Prism?](docs/guide/en/07-prism-transition.md) | [Vous venez de GraphPad Prism ?](docs/guide/fr/07-prism-transition.md) |
| **Statistics Tutorial** | | |
| 1 | [Principles of statistics](docs/guide/en/10-statistics-principles.md) | [Principes de statistique](docs/guide/fr/10-statistics-principles.md) |
| 2 | [Choosing an analysis](docs/guide/en/11-choosing-a-test.md) | [Choisir une analyse](docs/guide/fr/11-choosing-a-test.md) |
| 3 | [Data processing](docs/guide/en/12-data-processing.md) | [Traitement des données](docs/guide/fr/12-data-processing.md) |
| 4 | [Describing and exploring](docs/guide/en/13-describing-and-exploring.md) | [Décrire et explorer](docs/guide/fr/13-describing-and-exploring.md) |
| 5 | [Comparing groups](docs/guide/en/14-comparing-groups.md) | [Comparer des groupes](docs/guide/fr/14-comparing-groups.md) |
| 6 | [Contingency tables](docs/guide/en/15-contingency-tables.md) | [Tables de contingence](docs/guide/fr/15-contingency-tables.md) |
| 7 | [Correlation and regression](docs/guide/en/16-correlation-regression.md) | [Corrélation et régression](docs/guide/fr/16-correlation-regression.md) |
| 8 | [Curve fitting](docs/guide/en/17-curve-fitting.md) | [Ajustement de courbes](docs/guide/fr/17-curve-fitting.md) |
| 9 | [Survival analysis](docs/guide/en/18-survival.md) | [Analyse de survie](docs/guide/fr/18-survival.md) |
| 10 | [Method comparison and ROC curves](docs/guide/en/19-method-comparison-roc.md) | [Comparaison de méthodes et courbes ROC](docs/guide/fr/19-method-comparison-roc.md) |
| 11 | [Multivariate analyses](docs/guide/en/20-multivariate.md) | [Analyses multivariées](docs/guide/fr/20-multivariate.md) |
| 12 | [Simulation](docs/guide/en/21-simulation.md) | [Simulation](docs/guide/fr/21-simulation.md) |
| 13 | [Agreement between raters and reliability](docs/guide/en/22-agreement-reliability.md) | [Accord entre évaluateurs et fiabilité](docs/guide/fr/22-agreement-reliability.md) |

</details>

Developer & validation references:

- [**ARCHITECTURE.md**](ARCHITECTURE.md): layered design, crate dependency graph, rendering pipeline, and extension guides
- [**CONTRIBUTING.md**](CONTRIBUTING.md): build setup, strict lint rules, coding conventions, and testing workflow
- [**validation/README.md**](validation/README.md) · [**validation/REPORT.md**](validation/REPORT.md) · [**validation/DISCREPANCIES.md**](validation/DISCREPANCIES.md): differential validation against R and NIST StRD (all 61 analyses)
- [**validation/PYTHON_REPORT.md**](validation/PYTHON_REPORT.md) · [**validation/python/requirements.txt**](validation/python/requirements.txt): independent Python (`NumPy` / `SciPy`) verification report for **Check in Python…** (all 61 analyses)
- [**docs/STATUS.md**](docs/STATUS.md): release status, architecture overview, scope, and known limitations

---

## Architecture & Code Organization

Variance is structured as a cleanly layered Cargo workspace of **13 single-responsibility crates**
(every crate includes its own `README.md`; see [ARCHITECTURE.md](ARCHITECTURE.md) for full details):

| Crate | Responsibility |
|---|---|
| [`variance-stats`](crates/variance-stats/README.md) | Pure numerical & statistical algorithms on `f64` slices (special functions, distributions, linear algebra, tests, regressions, mixed models, survival, clustering) |
| [`variance-expr`](crates/variance-expr/README.md) | Equation language parser, compiler, evaluator (explicit, implicit, and ODE models), and R/Python function generators |
| [`variance-core`](crates/variance-core/README.md) | Serializable domain model (`Project`, `Sheet`, `DataTable`, `GraphSpec`, `LayoutSpec` with journal presets, `InfoSheet`, `UndoStack`) |
| [`variance-analysis`](crates/variance-analysis/README.md) | Declarative registry of 61 analyses, parameter schemas, narrative summaries, `Copy Methods` generator, and 104-equation library |
| [`variance-render`](crates/variance-render/README.md) | Pure `DisplayList` graph/layout/print engine (48 graph types) + SVG, PDF, EPS, EMF, WMF, PNG, JPEG, TIFF, BMP, and PCX writers |
| [`variance-io`](crates/variance-io/README.md) | Atomic `.var`/`.vart` zip archives, CSV/TXT/Excel/ODS/XML/PZFX and `.prism`/`.prismt` (tables, info sheets, best-effort linked graphs) import, table export, and `.docx`/`.pptx` generation |
| [`variance-script`](crates/variance-script/README.md) | Decoupled `.vrs` automation script parser and interpreter (`ScriptHost` trait) |
| [`variance-rexport`](crates/variance-rexport/README.md) | CSV + localized, self-checking R verification script generator (`Check in R…`, all 61 analyses) |
| [`variance-pyexport`](crates/variance-pyexport/README.md) | CSV + localized, self-checking Python (`NumPy` / `SciPy`) verification script generator (`Check in Python…`, all 61 analyses) |
| [`variance-engine`](crates/variance-engine/README.md) | Application facade (`Session`): transactional undo/redo, dependency recalculation, family ops, demo project, multi-OS helpers |
| [`variance-cli`](crates/variance-cli/README.md) | Headless batch command-line interface |
| [`variance`](crates/variance/README.md) | Native `egui`/`eframe` desktop GUI, also built for the browser (`web/`) (`commands/`, `dialogs/`, `views/`, `format/`, `inspector/`, `ribbon/`, `i18n`, `guide/`) |
| [`variance-validate`](crates/variance-validate/README.md) | Differential validation bench against R and NIST StRD certified datasets |

---

## Quality & CI

> [!NOTE]
> `unsafe_code = "forbid"` is enforced across the entire workspace. Analyses run under
> `catch_unwind` so a numerical failure or unexpected edge case is reported cleanly on the results
> sheet without crashing or losing user data.

```bash
cargo fmt --all -- --check                              # formatting (rustfmt.toml, width 100)
cargo clippy --workspace --all-targets -- -D warnings   # clippy::all + clippy::pedantic, 0 warnings
cargo test --workspace                                  # 400+ tests (unit, headless UI, 17,399 frozen R cases)
```

| Workflow | Trigger | Purpose |
|---|---|---|
| [**CI**](.github/workflows/ci.yml) | push to `main`, PR, manual | `rustfmt`, `clippy --all-targets -D warnings` (and for the browser version), full workspace test suite (Windows, macOS, Linux) |
| [**GitHub Pages**](.github/workflows/pages.yml) | push to `main`, PR, after a release, manual | [Website](https://variance-stats.org/) and the version for the browser |
| [**Release builds**](.github/workflows/release.yml) | push to `main`, tag `vX.Y.Z`, manual | Windows x64 (`.exe`/`.zip`), macOS arm64/x64 (`.dmg`), Linux x64 (`.tar.gz`), `SHA256SUMS.txt`, and GitHub Release on tags |
| [**Dependency audit**](.github/workflows/audit.yml) | manifest/lockfile changes, weekly, manual | `cargo-deny` (`deny.toml`): RustSec advisories, permissive licenses, crates.io provenance |
| [**Workflow lint**](.github/workflows/actionlint.yml) | workflow edits | `actionlint` + `shellcheck` validation |
| [**Validation against R**](.github/workflows/validation.yml) | push to `main`, weekly, manual | Live differential campaign comparing Variance against R 4.6.2 (61 analyses) |
| [**Verification against Python**](.github/workflows/python-verification.yml) | push to `main`, PR, weekly, manual | Live verification of exported `NumPy` / `SciPy` scripts across all 61 analyses |

---

## Citing Variance

If you use Variance in a publication, you can cite it via the permanent Zenodo Concept DOI
(**[10.5281/zenodo.24693963](https://doi.org/10.5281/zenodo.24693963)**, which always resolves to
the latest release and lists the version-specific DOI of every archived release), or use GitHub's
**Cite this repository** button powered by [`CITATION.cff`](CITATION.cff):

```bibtex
@software{deprince_variance,
  author    = {Deprince, Maxime},
  title     = {Variance},
  publisher = {Zenodo},
  doi       = {10.5281/zenodo.24693963},
  url       = {https://doi.org/10.5281/zenodo.24693963}
}
```

## Contributing

Contributions, bug reports, feature ideas, and pull requests are all welcome! Feel free to
[open an issue](https://github.com/maximedeprince/variance/issues) or submit a PR. Please read
[**CONTRIBUTING.md**](CONTRIBUTING.md) for build setup, strict lint rules, documentation
conventions, and testing commands.

## License

© 2026 Variance contributors.

Variance is free software licensed under the **GNU General Public License v3.0 or later**
([LICENSE](LICENSE)). You may use, study, share, and modify it freely under the terms of the
GPLv3+, ensuring that Variance and its derivative works remain free and open source.

Unless explicitly stated otherwise, any contribution intentionally submitted for inclusion in
Variance shall be licensed under the GPL-3.0-or-later, without any additional terms or conditions.

Open-source dependencies, and the DejaVu Sans font embedded in the programs, retain their
respective licenses; the full list and license texts are bundled with published releases
(`THIRD-PARTY-LICENSES.html`).

GraphPad Prism is a registered trademark of GraphPad Software, LLC. Variance is an independent
open-source project with no affiliation with GraphPad Software.
