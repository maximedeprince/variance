<p align="right"><b>English</b> · <a href="README.fr.md">Français</a></p>

<p align="center">
  <img src="crates/variance/assets/variance.png" alt="Variance icon" width="104">
</p>

<h1 align="center">Variance</h1>

<p align="center">
  <b>Native biostatistics, curve fitting, and publication-grade scientific graphing — written in pure Rust.</b><br>
  Enter data, run validated statistical analyses, and export crisp figures: tables, analyses,
  graphs, and page layouts stay linked and recompute together.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-0F6B78?style=flat-square" alt="GPL-3.0-or-later license"></a>
  <img src="https://img.shields.io/badge/Rust-1.89%2B-B7410E?style=flat-square&logo=rust&logoColor=white" alt="Rust 1.89+">
  <img src="https://img.shields.io/badge/unsafe-forbidden-16A34A?style=flat-square" alt="unsafe forbidden">
  <a href="validation/REPORT.md"><img src="https://img.shields.io/badge/validated%20vs%20R-100%25%20(60%2C062)-059669?style=flat-square&logo=r&logoColor=white" alt="Validated against R"></a>
  <a href="CONTRIBUTING.md"><img src="https://img.shields.io/badge/PRs-welcome-2563EB?style=flat-square" alt="PRs welcome"></a>
</p>

<p align="center">
  <a href="https://github.com/maximedeprince/variance/releases/latest"><b>Download</b></a> ·
  <a href="docs/guide/en/00-index.md"><b>User Guide</b></a> ·
  <a href="validation/REPORT.md"><b>Validation Report</b></a> ·
  <a href="ARCHITECTURE.md"><b>Architecture</b></a> ·
  <a href="CONTRIBUTING.md"><b>Contributing</b></a> ·
  <a href="https://github.com/maximedeprince/variance/issues"><b>Issues</b></a>
</p>

<p align="center">
  <img src="docs/images/readme/demo.gif" alt="Variance walkthrough: Start window with Prism/Excel import, structured scientific tables with live Inspector, nonlinear curve fitting, One-Way ANOVA results, 1-click Check in R verification, four-panel publication layout, and dark mode">
</p>

<p align="center"><sub>A 15-second tour of the built-in demonstration project (<b>Help › Open the Demo Project</b>): structured tables, nonlinear curve fitting, statistical results with 1-click R verification, multi-panel layouts, and dark mode.</sub></p>

| **8** | **49** | **104** | **46** | **19** | **0** |
|:-:|:-:|:-:|:-:|:-:|:-:|
| specialized table types | statistical analyses | built-in equations | graph types | bilingual guide chapters (EN / FR) | discrepancies vs R over 60,062 comparisons |

<p align="center">
  <a href="#features">Features</a> ·
  <a href="#verify-any-result-in-r">Check in R</a> ·
  <a href="#validated-against-r">Validated against R</a> ·
  <a href="#installation--quick-start">Quick Start</a> ·
  <a href="#command-line-interface">CLI</a> ·
  <a href="#documentation">Documentation</a> ·
  <a href="#architecture--code-organization">Architecture</a> ·
  <a href="#quality--ci">Quality</a> ·
  <a href="#license">License</a>
</p>

---

> [!TIP]
> **Want to explore right away?** Download the standalone Windows executable from
> [**Releases**](https://github.com/maximedeprince/variance/releases/latest) (no installer or
> runtime required) and open **Help › Open the Demo Project** to inspect every table type,
> statistical test, curve fit, annotated figure, and page layout.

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
- **Worked sample datasets:** 32 built-in datasets across all 8 table types covering every major
  analysis family and matching the step-by-step examples in the guide.
- **Flexible import & drag-and-drop:** CSV, TXT, single or multi-worksheet Excel/ODS
  (`.xlsx`, `.xls`, `.xlsb`, `.ods`), and XML exchange files (`.xml`, `.pzfx`) with live
  preview, filters, unstacking, optional live links, and drag-and-drop onto the window.
- **Prism data import:** Open or drag-and-drop a `.prism`, `.prismt`, or `.pzfx` file (or import
  only selected tables via **File › Import Data…** / **File › Add Sheets from a File…**) to bring
  data tables (including replicate subcolumns, subcolumn titles, dates, elapsed times, exclusions,
  and categorical levels) and info sheets (notes and constants) into Variance. An import summary
  explains what transferred, links to the built-in Prism transition guide, and offers opt-in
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

- **46 graph types** across all 8 table families: XY (scatter, lines, areas, bars, individual
  replicates), one-factor (scatter, bars, box-and-whisker, violin, before-after, estimation plots),
  two-factor (grouped/stacked/separated bars, heat maps, forest plots), survival, parts of a whole,
  and multivariable (bubble plots, heat maps, dendrograms).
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

### 49 Linked Statistical Analyses

Start an analysis from any data table (**Analyze**) to create a linked results sheet. Edit a
single input cell and every downstream analysis, curve, significance bracket, and layout updates
automatically. Output tables can be graphed or chained into further analyses.

![One-Way ANOVA results sheet showing F, P, R², Brown-Forsythe and Bartlett tests, tabs for multiple comparisons, compact letters, residuals, narrative results, and the Check in R button](docs/images/readme/resultats-anova.png)

| Family | Included analyses |
|---|---|
| **Data processing** | Transforms (including concentration scaling), normalize, baseline subtraction & column math, prune rows, transpose, fraction of total, outlier detection (ROUT/Grubbs), reshape tables, filter rows, compute variables |
| **Describe & explore** | Descriptive statistics, row statistics, correlation (Pearson/Spearman), frequency distribution, normality tests, observed vs. expected, smoothing, derivative & integral, area under curve, PCA, multiple P values (FDR) |
| **Curves & regression** | Nonlinear regression, standard-curve interpolation, simple linear & logistic regression, spline & LOWESS smoothing, Deming regression, multiple linear, logistic & Poisson regression, Cox proportional hazards, function plotting |
| **Compare groups** | Unpaired/paired t tests, Welch, Mann-Whitney, Wilcoxon, one-sample tests, one-/two-/three-way ANOVA (ordinary, repeated measures, REML mixed model, Welch/Brown-Forsythe, Kruskal-Wallis, Friedman, post-hoc tests), row-by-row t tests, nested t test & ANOVA, contingency tables (Fisher/chi-square), McNemar, Bland-Altman, ROC curves |
| **Survival** | Kaplan-Meier survival curves, log-rank & Gehan-Breslow-Wilcoxon comparisons, hazard ratios |
| **Clustering** | Hierarchical clustering (dendrograms), k-means |
| **Simulate** | Random XY data, random groups, random 2×2 tables, Monte Carlo simulations |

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

### Verify Any Result in R

Every supported results sheet includes a **Check in R…** button that opens an interactive
verification dialog with three workflows:

- **Run in R now** — detects your local R installation (`PATH`, `VARIANCE_RSCRIPT`, or standard
  Windows/macOS/Linux folders), runs the independent R script in the background, and displays the
  side-by-side comparison table and agreement verdict right inside Variance.
- **Open in R / RStudio** — writes the commented `.R` script and companion `.csv` data to a
  temporary folder and opens the script directly in your default R editor.
- **Save script & data…** — exports the commented R script (English or French) and exact analyzed
  `.csv` data to a folder of your choice for archiving or publication supplementary materials.

Scripts use English by default. Set **Script language** in the dialog to change it. The script
prints `sessionInfo()` after the comparison to record the R and package versions used.

![Results sheet toolbar highlighting the Check in R button](docs/images/readme/check-in-r.png)

```text
Comparison with Variance

 Quantity                                  Variance     R            Agreement
 F                                         92.12422     92.12422     yes
 P value                                   4.021277e-11 4.021277e-11 yes
 R squared                                 0.897685     0.897685     yes
 Between groups: SS                        1285.528     1285.528     yes
 Brown-Forsythe test: P value              0.4604015    0.4604015    yes
 Bartlett's statistic (corrected)          2.589494     2.589494     yes
 Control vs. Treated A — CI, lower limit   -10.23395    -10.23395    yes
 …

R and Variance agree on all compared values (42 values).
```

**All 49 analyses in Variance are covered** — including descriptive statistics, two-group and
one-sample tests, one-/two-/three-way ANOVA (ordinary, repeated measures, REML mixed-effects models
with random slopes and AR(1)/diagonal/unstructured covariance structures via `lme4`/`nlme`,
Kruskal-Wallis, Friedman, and multiple comparisons), correlation, simple and multiple linear,
Deming, logistic, Poisson, Cox, and nonlinear regression, standard-curve interpolation, splines &
LOWESS, ROC curves, Bland-Altman, contingency & McNemar, Kaplan-Meier survival, PCA, hierarchical
& k-means clustering, data transforms/reshaping, and simulations.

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

Press **F1** (**Help › User Guide**) anytime to open the embedded guide (~16 hours of reading
across 6 User Guide chapters and 12 Statistics Tutorial chapters) documenting assumptions, exact
formulas, degrees of freedom, worked examples, and common pitfalls — compiled directly into the
binary with accent- and case-insensitive search.

### Layouts, Rich-Text Notes, Exports & Native Themes

- **Page layouts:** arrange multiple graphs, empty placeholders, frozen snapshots or live linked
  graphs with explicit scale, crop margins, and free rotation, embedded tables, raster or vector
  images, and rich-text annotations on a printable page by dragging or using **Arrange Graphs…**.
- **Info & notes sheets:** reusable project constants, rich-text formatting (bold, italic,
  underline, superscript/subscript, colors, indents, tab stops), and clickable web links.
- **Deterministic exports:** PDF, SVG, EPS, EMF, WMF (vector); PNG, JPEG, TIFF (RGB or LZW CMYK),
  BMP, PCX (raster at custom DPI); tables in CSV, TSV, XML, HTML (with full export options and live
  preview); native `.docx` (Word) and `.pptx` (PowerPoint) export with configurable layout, PNG DPI
  or vector EMF figures; atomic Windows vector EMF + 300 dpi PNG clipboard copy. Screen rendering
  and file exports share the exact same `DisplayList` and PDF font metrics.
- **Native project format:** atomic zip + JSON `.var` projects and `.vart` templates, automatic
  crash-recovery backups, multi-level coalesced undo/redo, and sheet locking.
- **Light & dark themes:** instant toggle in the top-right corner or **View › Theme** (graphs
  stay paper-white like print).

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

| Metric | Latest full campaign (suite `all`, seed `2029`) |
|---|---|
| **Test cases** | **60,048** *(60,002 generated across 43 analyses, 14 NIST StRD certified datasets, 32 classic R datasets)* |
| **Comparisons** | **60,062** *(NIST datasets verified against both R and certified values)* |
| **Individual quantities checked** | **2,702,604** |
| **Discrepancies** | **0** (**100% agreement**) |
| **Reference environment** | R 4.6.2 with pinned package versions ([`validation/r/packages.txt`](validation/r/packages.txt)) |

- **Strict tolerances:** `1e-9` relative for closed-form formulas, `1e-6` for numerical integration
  and iterative solvers (studentized range, multivariate *t*, REML), `1e-5` for nonlinear
  regression, plus a double-precision rounding floor. Tolerances are never loosened to hide a bug:
  the bench uncovered and helped fix **63 defects**, each locked down with a regression test
  ([`validation/DISCREPANCIES.md`](validation/DISCREPANCIES.md)).
- **Offline CI protection:** a frozen golden sample of **12,644 cases** across **all 49 analyses**
  (plus live verification of **all 104 built-in equations**) runs automatically inside
  `cargo test --workspace` without needing R installed.

See [`validation/README.md`](validation/README.md) and [`validation/REPORT.md`](validation/REPORT.md)
for methodology, tolerances, and full per-analysis results.

---

## Installation & Quick Start

### Windows Prebuilt Executable

Download the latest release from the
[**GitHub Releases**](https://github.com/maximedeprince/variance/releases/latest) page:

- `Variance-<version>-windows-x64.exe` — standalone desktop app (statically linked CRT, zero dependencies)
- `Variance-<version>-windows-x64.zip` — desktop app + `variance-cli.exe` + third-party licenses
- `SHA256SUMS.txt` — SHA-256 verification checksums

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
```

<p align="center">
  <img src="docs/images/readme/accueil.png" width="680" alt="Variance Start window showing table type cards, format settings, live preview, and Demo Project / Guide buttons">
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
<summary><b>Browse all 19 embedded guide chapters (English &amp; French)</b></summary>

| # | English | Français |
|---:|---|---|
| — | [Guide home](docs/guide/en/00-index.md) | [Accueil du guide](docs/guide/fr/00-index.md) |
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

</details>

Developer & validation references:

- [**ARCHITECTURE.md**](ARCHITECTURE.md) — layered design, crate dependency graph, rendering pipeline, and extension guides
- [**CONTRIBUTING.md**](CONTRIBUTING.md) — build setup, strict lint rules, coding conventions, and testing workflow
- [**validation/README.md**](validation/README.md) · [**validation/REPORT.md**](validation/REPORT.md) · [**validation/DISCREPANCIES.md**](validation/DISCREPANCIES.md) — differential validation against R and NIST StRD
- [**docs/STATUS.md**](docs/STATUS.md) — release status, architecture overview, scope, and known limitations

---

## Architecture & Code Organization

Variance is structured as a cleanly layered Cargo workspace of **12 single-responsibility crates**
(every crate includes its own `README.md`; see [ARCHITECTURE.md](ARCHITECTURE.md) for full details):

| Crate | Responsibility |
|---|---|
| [`variance-stats`](crates/variance-stats/README.md) | Pure numerical & statistical algorithms on `f64` slices (special functions, distributions, linear algebra, tests, regressions, mixed models, survival, clustering) |
| [`variance-expr`](crates/variance-expr/README.md) | Equation language parser, compiler, and evaluator (explicit, implicit, and ODE models) |
| [`variance-core`](crates/variance-core/README.md) | Serializable domain model (`Project`, `Sheet`, `DataTable`, `GraphSpec`, `LayoutSpec`, `InfoSheet`, `UndoStack`) |
| [`variance-analysis`](crates/variance-analysis/README.md) | Declarative registry of 49 analyses, parameter schemas, narrative summaries, and 104-equation library |
| [`variance-render`](crates/variance-render/README.md) | Pure `DisplayList` graph/layout/print engine + SVG, PDF, EPS, EMF, WMF, PNG, JPEG, TIFF, BMP, and PCX writers |
| [`variance-io`](crates/variance-io/README.md) | Atomic `.var`/`.vart` zip archives, CSV/TXT/Excel/XML/PZFX/Prism data import, table export, and `.docx`/`.pptx` generation |
| [`variance-script`](crates/variance-script/README.md) | Decoupled `.vrs` automation script parser and interpreter (`ScriptHost` trait) |
| [`variance-rexport`](crates/variance-rexport/README.md) | CSV + localized, self-checking R verification script generator (`Check in R…`) |
| [`variance-engine`](crates/variance-engine/README.md) | Application facade (`Session`): transactional undo/redo, dependency recalculation, family ops, demo project |
| [`variance-cli`](crates/variance-cli/README.md) | Headless batch command-line interface |
| [`variance`](crates/variance/README.md) | Native `egui`/`eframe` desktop GUI (`commands/`, `dialogs/`, `views/`, `format/`, `inspector/`, `ribbon/`, `guide/`) |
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
cargo test --workspace                                  # 330+ tests (unit, headless UI, 12,644 frozen R cases)
```

| Workflow | Trigger | Purpose |
|---|---|---|
| [**CI**](.github/workflows/ci.yml) | push to `main`, PR, manual | `rustfmt`, `clippy --all-targets -D warnings`, full workspace test suite |
| [**Release builds**](.github/workflows/release.yml) | push to `main`, tag `vX.Y.Z`, manual | Windows x64 (`.exe`/`.zip`), macOS arm64/x64 (`.dmg`), Linux x64 (`.tar.gz`), `SHA256SUMS.txt`, and GitHub Release on tags |
| [**Dependency audit**](.github/workflows/audit.yml) | manifest/lockfile changes, weekly, manual | `cargo-deny` (`deny.toml`): RustSec advisories, permissive licenses, crates.io provenance |
| [**Workflow lint**](.github/workflows/actionlint.yml) | workflow edits | `actionlint` + `shellcheck` validation |
| [**Validation against R**](.github/workflows/validation.yml) | push to `main`, weekly, manual | Live differential campaign comparing Variance against R 4.6.2 |

---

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

Open-source dependencies retain their respective licenses; the full list and license texts are
bundled with published releases (`THIRD-PARTY-LICENSES.html`).

GraphPad Prism is a registered trademark of GraphPad Software, LLC. Variance is an independent
open-source project with no affiliation with GraphPad Software.
