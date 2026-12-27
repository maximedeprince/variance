# Variance: Project Status

Desktop biostatistics and scientific graphing workstation written in Rust.

## Current Status

Across the **13-crate workspace**:

- **Code quality:** `unsafe_code = "forbid"` is enforced workspace-wide; `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` (with `clippy::pedantic`), and the full test suite (`cargo test --workspace`) pass cleanly.
- **Statistical verification:** The registry contains **61 analyses** and **104 built-in equations**. The December 13 R and NIST campaign (seed `731204`) checked **100,043 cases**, **100,057 comparisons** and **4,170,582 quantities** across the registry. There were 95,955 agreements, 4,097 mutual refusals, 5 comparisons outside reference coverage and **0 discrepancies**. Every case was run again on the code of version 0.4.0, after the last corrections; the report lists the reference versions ([full results](../validation/REPORT.md)). The regression suite checks **17,399 frozen R cases** offline with `cargo test`. Every analysis can export a standalone, self-checking verification script in **R** via **Check in R…** (`variance-rexport`) and in **Python (`NumPy` / `SciPy`)** via **Check in Python…** (`variance-pyexport`), backed by its own report (`validation/PYTHON_REPORT.md`: **2,718** executed scripts across all 61 analyses, **86,819** quantities compared, **0** discrepancies) and dedicated CI workflow (`python-verification.yml`).
- **Continuous integration:** GitHub Actions runs formatting, Clippy, and workspace tests across Windows, macOS, and Linux (`ci.yml`), builds multi-OS release packages for Windows x64 (`.exe`/`.zip`), macOS arm64 & x64 (`.dmg`), and Linux x64 (`.tar.gz` with `.desktop` & `install.sh`) with verified `SHA256SUMS.txt` (`release.yml`), runs live differential validation campaigns against R (`validation.yml`), verifies exported `NumPy`/`SciPy` scripts in Python (`python-verification.yml`), audits RustSec advisories and licenses weekly (`audit.yml`), and lints workflow definitions (`actionlint.yml`).

## Workspace Architecture

| Crate | Scope |
|---|---|
| `variance-stats` | Pure numerical & statistical procedures on `f64` slices (distributions, hypothesis tests, linear / nonlinear / logistic / Cox regression, REML mixed-effects models, survival, PCA, clustering, smoothing, ROC curves, power, reproducible PRNG) |
| `variance-expr` | Equation expression language parser, compiler, evaluator (explicit, implicit, and ODE models), and R/Python function generators (`rcode`, `pycode`) |
| `variance-core` | Serializable domain model: projects, sheets, 8 table types, 48 graph kinds, layouts with 9 scientific journal presets, info/notes sheets, point styles, transactional undo history |
| `variance-analysis` | Declarative registry of 61 analyses, parameter schemas, narrative summaries, manuscript **Copy Methods** generator (`methods/`), and 104 built-in equations |
| `variance-render` | Shared `DisplayList` graph, layout, and print-page rendering; PDF, SVG, EPS, EMF, WMF, PNG, JPEG, TIFF (RGB/CMYK), BMP, and PCX writers |
| `variance-io` | Atomic `.var`/`.vart` archives, delimited text / Excel / ODS / XML (`.pzfx`) and `.prism`/`.prismt` (tables, info sheets, best-effort linked graphs) import, table export (CSV/TXT/XML/HTML), and native `.docx`/`.pptx` generation |
| `variance-script` | Line-oriented `.vrs` automation script parser and interpreter (`ScriptHost`) |
| `variance-rexport` | Export of all 61 analyses to standalone, reproducible R scripts (**Check in R…**) |
| `variance-pyexport` | Export of all 61 analyses to standalone, reproducible Python (`NumPy` / `SciPy`) scripts (**Check in Python…**) |
| `variance-engine` | Application facade (`Session`): undo/redo transactions, dependency recalculation, family operations, linked files, 44 built-in sample datasets, multi-OS detection/launch helpers, printing, Office integration |
| `variance-cli` | Headless command-line interface for batch inspection, recalculation, scripting, conversion, and export |
| `variance-validate` | Differential validation harness comparing Variance against R and NIST StRD certified values |
| `variance` | Native `egui`/`eframe` desktop GUI: live bilingual EN/FR interface (`i18n`), light/dark themes, command palette (`Ctrl+K`), opt-in update check, ribbon, menus, navigator, inspector, dialogs, table/results/graph/notes editors, built-in bilingual guide, voice memos |

## Implemented Capabilities

- **Statistical engine & independent verification:** 61 analyses spanning descriptive statistics, *t*-tests and nonparametric equivalents, one-/two-/three-way ANOVA (ordinary, Welch/Brown-Forsythe, repeated measures, and REML mixed-effects models with compound symmetry, correlated/uncorrelated random slopes, AR(1), heterogeneous diagonal, and unstructured covariance), nested *t*-test/ANOVA, ANCOVA, equivalence and non-inferiority, Jonckheere-Terpstra trend, Pearson/Spearman/Kendall and partial correlation, simple/multiple linear, Poisson and negative binomial, Deming, Passing-Bablok, logistic, Cox (with Schoenfeld residuals), and nonlinear regression (104 built-in equations + user equations, global shared-parameter fits, profile-likelihood CIs, Cheng-Prusoff *K*ᵢ, Schild plots), survival curves, ROC and DeLong comparisons, Bland-Altman, Lin's concordance correlation, Cohen's and Fleiss' kappas, intraclass correlation (ICC), Cronbach’s alpha and McDonald’s omega, contingency tables (Fisher R×C), McNemar, Cochran’s Q and stratified 2×2 tables (CMH and Breslow-Day), normality, outliers (Grubbs, ROUT), PCA, hierarchical/*k*-means clustering, smoothing/splines, data transforms, power calculators, and Monte Carlo simulation. Plain-language **Narrative results** tabs, manuscript-ready **Copy Methods** paragraphs (all 61 analyses), **Check in R…** (all 61 analyses), and **Check in Python…** (all 61 analyses with `NumPy`/`SciPy`) support transparent reporting.
- **Graphs & page layouts:** **48 graph types** across all 8 table families, including native **SuperPlot** (Nested tables, Lord et al. 2020) and **Raincloud plot** (Column/Nested tables), **9 scientific journal figure presets** (*Nature* 89/183 mm, *Science* 55/120 mm, *Cell* 85/174 mm, *PNAS* 87/178 mm, *PLOS* 190.5 mm), multi-table plotted data sets with per-series placement (`SeriesPlacement`), custom/broken/log/date/duration axes, serif/sans-serif/monospace fonts, rich-text mathematical typesetting (`\frac`, `\sqrt`, `\overline`, scripts, Greek/math symbols), mouse-draggable significance brackets, compact letter displays, survival number-at-risk tables, live Before/After preview in **Match Graphs to an Example**, and multi-graph page layouts with placeholders, explicit scale %, crop margins, free rotation, and linked vs. frozen snapshots.
- **Exports & interoperability:** Vector exports (`PDF`, `SVG`, `EPS`, `EMF`, `WMF`), raster exports (`PNG`, `JPEG`, `TIFF` including LZW CMYK, `BMP`, `PCX`), lossless vector image import (`SVG`, `EMF`, `WMF`) plus raster import, dedicated **Table Export Options** and **Word / PowerPoint Export Options** dialogs (native `.docx` / `.pptx` with selectable PNG DPI or vector EMF), atomic Windows vector EMF + 300 dpi PNG + DIB clipboard copy, multi-sheet printing / **Print to PDF**, and read-only `.pzfx` XML and `.prism`/`.prismt` import (data tables, info sheets, and best-effort linked graphs).
- **Workspace, multi-OS UX & automation:** Multi-OS desktop support (Windows, macOS with `⌘`/`⇧`/`⌥` shortcuts, Linux with `.desktop` & `install.sh`), live bilingual **English / French** interface with OS auto-detection, keyboard **Command Palette** (`Ctrl+K` / `⌘K`) that also finds the analyses by everyday words, **Which Test?** (four questions at most lead to the right analysis, its settings and its table), strictly manual/opt-in **Check for Updates…** (zero background network traffic), spreadsheet-style table editing, 44 built-in sample datasets across all 8 table types, rich-text Info/Notes sheets with structured constants, linked families with transactional undo/redo, file-linked data refresh, batch `.vrs` scripts, and the headless `variance-cli` tool.
- **Built-in bilingual guide:** Embedded English and French User Guide (7 chapters) & Statistics Tutorial (13 chapters) (`docs/guide/en/`, `docs/guide/fr/`) with exact formulas, worked examples, live table of contents, and accent-insensitive search.

## Design Choices & Out of Scope

| Item | Rationale | What Variance offers instead |
|---|---|---|
| Proprietary online services (cloud storage, electronic lab notebooks, license servers) | Requires third-party servers and network accounts | Fully local, offline-first workflow |
| Undocumented binary formats of other software | Closed proprietary formats | Open `.var` JSON-in-zip format + read-only `.pzfx` XML and `.prism`/`.prismt` import (tables, info sheets, best-effort linked graphs) |
| Stepwise variable selection | Biases *P*-values, CIs, and out-of-sample generalization | Nested model comparison (*F*-test / likelihood ratio) and AICc |
| OLE embedding | Windows-specific COM technology | Embedded vector/raster images, embedded tables, file-linked imports |
| MAPI, Windows Search, ODBC | Platform-specific or external drivers | `mailto:` attachments, CSV/TSV and Excel/ODS spreadsheet import |

## Known Limitations

- **EMF:** exported metafiles use standard EMF records without EMF+ extensions.
- **PDF image import:** PNG, JPEG, GIF, BMP, TIFF, TGA, ICO, PCX, SVG, EMF, and WMF images can be imported onto graphs and layouts; embedding a PDF page as an image is not supported (PDF export is fully supported).
- **On-screen Info sheets:** tab stops converge over layout passes; very long lines with many tab stops may take a few frames to settle.
