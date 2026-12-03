# Variance — Project Status

Desktop biostatistics and scientific graphing workstation written in Rust.

## Current Status (v0.1.0)

Variance is feature-complete for its initial public release (`v0.1.0`). Across the 12-crate workspace:

- **Code quality:** `unsafe_code = "forbid"` is enforced workspace-wide; `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` (with `clippy::pedantic`), and the full test suite (`cargo test --workspace`) pass cleanly.
- **Statistical verification:** All **49 analyses** and all **104 built-in equations** are differentially validated against **R 4.6.2** and certified **NIST StRD** datasets (`validation/golden/` embeds **12,644 frozen R cases** checked offline by `cargo test`). Every analysis can also export a standalone, self-checking R script via **Check in R…** (`variance-rexport`).
- **Continuous integration:** GitHub Actions runs formatting, Clippy, and workspace tests across Windows, macOS, and Linux (`ci.yml`), builds multi-OS release packages for Windows x64, macOS arm64/x64, and Linux x64 with SHA-256 checksums (`release.yml`), runs live differential validation campaigns against R (`validation.yml`), audits RustSec advisories and licenses weekly (`audit.yml`), and lints workflow definitions (`actionlint.yml`).

## Workspace Architecture

| Crate | Scope |
|---|---|
| `variance-stats` | Pure numerical & statistical procedures on `f64` slices (distributions, hypothesis tests, linear / nonlinear / logistic / Cox regression, REML mixed-effects models, survival, PCA, clustering, smoothing, ROC curves, power, reproducible PRNG) |
| `variance-expr` | Equation expression language parser, compiler, and evaluator (explicit, implicit, and ODE models) |
| `variance-core` | Serializable domain model: projects, sheets, 8 table types, graphs, layouts, info/notes sheets, point styles, transactional undo history |
| `variance-analysis` | Declarative registry of 49 analyses, parameter schemas, narrative summaries, and 104 built-in equations |
| `variance-render` | Shared `DisplayList` graph, layout, and print-page rendering; PDF, SVG, EPS, EMF, WMF, PNG, JPEG, TIFF (RGB/CMYK), BMP, and PCX writers |
| `variance-io` | Atomic `.var`/`.vart` archives, delimited text / Excel / ODS / XML (`.pzfx`) import, table export (CSV/TXT/XML/HTML), and native `.docx`/`.pptx` generation |
| `variance-script` | Line-oriented `.vrs` automation script parser and interpreter (`ScriptHost`) |
| `variance-rexport` | Export of all 49 analyses to standalone, reproducible R scripts (**Check in R…**) |
| `variance-engine` | Application facade (`Session`): undo/redo transactions, dependency recalculation, family operations, linked files, 32 built-in sample datasets, printing, Office integration |
| `variance-cli` | Headless command-line interface for batch inspection, recalculation, scripting, conversion, and export |
| `variance-validate` | Differential validation harness comparing Variance against R and NIST StRD certified values |
| `variance` | Native `egui`/`eframe` desktop GUI: light/dark themes, ribbon, menus, navigator, inspector, dialogs, table/results/graph/notes editors, built-in bilingual guide, voice memos |

## Implemented Capabilities

- **Statistical engine & R reproducibility:** 49 analyses spanning descriptive statistics, *t*-tests and nonparametric equivalents, one-/two-/three-way ANOVA (ordinary, Welch/Brown-Forsythe, repeated measures, and REML mixed-effects models with compound symmetry, correlated/uncorrelated random slopes, AR(1), heterogeneous diagonal, and unstructured covariance), nested *t*-test/ANOVA, correlation, simple/multiple linear, Poisson, Deming, logistic, Cox (with Schoenfeld residuals), and nonlinear regression (104 built-in equations + user equations, global shared-parameter fits, profile-likelihood CIs, Cheng-Prusoff *K*ᵢ, Schild plots), survival curves, ROC, Bland-Altman, contingency/McNemar, normality, outliers (Grubbs, ROUT), PCA, hierarchical/*k*-means clustering, smoothing/splines, data transforms, power calculators, and Monte Carlo simulation. Plain-language **Narrative results** tabs and standalone **Check in R…** scripts cover every analysis.
- **Graphs & page layouts:** Over 35 graph types across all 8 table families, multi-table plotted data sets with per-series placement (`SeriesPlacement`), custom/broken/log/date/duration axes, serif/sans-serif/monospace fonts, rich-text mathematical typesetting (`\frac`, `\sqrt`, `\overline`, scripts, Greek/math symbols), mouse-draggable significance brackets, compact letter displays, survival number-at-risk tables, live Before/After preview in **Match Graphs to an Example**, and multi-graph page layouts with placeholders, explicit scale %, crop margins, free rotation, and linked vs. frozen snapshots.
- **Exports & interoperability:** Vector exports (`PDF`, `SVG`, `EPS`, `EMF`, `WMF`), raster exports (`PNG`, `JPEG`, `TIFF` including LZW CMYK, `BMP`, `PCX`), lossless vector image import (`SVG`, `EMF`, `WMF`) plus raster import, dedicated **Table Export Options** and **Word / PowerPoint Export Options** dialogs (native `.docx` / `.pptx` with selectable PNG DPI or vector EMF), atomic Windows vector EMF + 300 dpi PNG + DIB clipboard copy, multi-sheet printing / **Print to PDF**, and read-only `.pzfx` XML import.
- **Workspace, tables & automation:** Spreadsheet-style table editing, 32 realistic built-in sample datasets across all 8 table types, rich-text Info/Notes sheets with structured constants, linked families with transactional undo/redo, file-linked data refresh, batch `.vrs` scripts, and the headless `variance-cli` tool.
- **Built-in bilingual guide:** Embedded English and French User Guide & Statistics Tutorial (`docs/guide/en/`, `docs/guide/fr/`) with exact formulas, worked examples, live table of contents, and accent-insensitive search.

## Design Choices & Out of Scope

| Item | Rationale | What Variance offers instead |
|---|---|---|
| Proprietary online services (cloud storage, electronic lab notebooks, license servers) | Requires third-party servers and network accounts | Fully local, offline-first workflow |
| Undocumented binary formats of other software | Closed proprietary formats | Open `.var` JSON-in-zip format + read-only `.pzfx` XML import |
| Stepwise variable selection | Biases *P*-values, CIs, and out-of-sample generalization | Nested model comparison (*F*-test / likelihood ratio) and AICc |
| OLE embedding | Windows-specific COM technology | Embedded vector/raster images, embedded tables, file-linked imports |
| MAPI, Windows Search, ODBC | Platform-specific or external drivers | `mailto:` attachments, CSV/TSV and Excel/ODS spreadsheet import |

## Known Limitations

- **EMF:** exported metafiles use standard EMF records without EMF+ extensions.
- **PDF image import:** PNG, JPEG, GIF, BMP, TIFF, TGA, ICO, PCX, SVG, EMF, and WMF images can be imported onto graphs and layouts; embedding a PDF page as an image is not supported (PDF export is fully supported).
- **On-screen Info sheets:** tab stops converge over layout passes; very long lines with many tab stops may take a few frames to settle.
