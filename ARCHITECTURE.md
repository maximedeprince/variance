# Variance Architecture

This document describes the design principles, crate boundaries, data flow, and extension points of
Variance. Every crate also has a concise `README.md` inside `crates/<name>/` detailing its
internal modules and test suite.

## 1. Design principles

1. **Strict layering.** Numerical procedures know nothing about data tables, files, or UI; the
   domain model knows nothing about statistics or rendering; the desktop GUI only displays state
   and queues commands. Every layer compiles and tests independently.
2. **A project is plain data.** A `Project` is a serializable (`serde`) tree of value types referencing
   sheets by stable integer IDs (`SheetId`), never by pointers. Saving, undoing, duplicating a
   family of sheets, and comparing projects reduce to cloning or serializing values.
3. **Results are derived.** A `ResultsSheet` stores its analysis ID, input sheet, selected data
   sets, and `ParamSet`. Its computed `ResultBook` (tabs, output tables, fitted curves, pairwise
   comparisons, compact letters) is recomputed on demand and is never the source of truth. User
   annotations on results (cell highlights, excluded output values, per-point styles) live beside
   the book and are reapplied after recalculation.
4. **Declarative over imperative.** Analysis options are declared as `ParamSpec` schemas shared by
   parameter dialogs, automation scripts, and serialization. Graphs are declared as `GraphSpec`
   values rendered through a single `DisplayList` pipeline shared by screen painting and every
   vector/raster export format.
5. **Defensive boundaries, zero `unsafe`.** `unsafe_code = "forbid"` is enforced workspace-wide.
   Analyses execute under `catch_unwind` inside `variance-analysis::run`, so a numerical edge
   case or unexpected panic surfaces as a message on the results sheet without losing user data.
6. **Small dependency footprint.** All statistical algorithms, expression evaluation, XML/Office
   packaging, and vector exports are implemented in pure Rust and verified against independent
   references.

## 2. Workspace crate map

```text
                 variance (egui desktop)          variance-cli
                             \                          /
                              └─── variance-engine ───┘
         ┌───────────┬──────────┬──────────┬───────────┬────────────┬──────────┐
    variance-   variance-  variance-  variance-   variance-    variance-   (core, stats)
     analysis     render       io      rexport     pyexport     script
      │    │         │         │        │   │       │   │
      │  variance-expr ────────┼────────┼───┴───────┘   │
      │    │         │         │        │               │
      └────┴─── variance-core ─┴────────┴───────────────┘    variance-stats (pure f64)

                 variance-validate ──► variance-analysis, variance-core
```

| Crate | Depends on | Responsibility |
|---|---|---|
| [`variance-stats`](crates/variance-stats/README.md) | - | Pure numerical & statistical procedures on `f64` slices (special functions, distributions, linear algebra, tests, regressions, mixed models, survival, clustering, reproducible PRNG) |
| [`variance-expr`](crates/variance-expr/README.md) | `stats` | Equation language parser, slot-based compiler, evaluator (explicit, implicit, and ODE models; implements `nonlin::Model`), and R/Python code generators (`rcode`, `pycode`) |
| [`variance-core`](crates/variance-core/README.md) | - | Serializable domain model (`Project`, `Sheet`, `DataTable`, `ResultsSheet`, `GraphSpec`, `LayoutSpec` with journal presets, `InfoSheet`, preferences, formatting, `UndoStack`) |
| [`variance-analysis`](crates/variance-analysis/README.md) | `core`, `stats`, `expr` | Declarative registry of 61 statistical analyses, parameter schemas, narrative summaries, `Copy Methods` generator (`methods/`), and the 104-equation library |
| [`variance-render`](crates/variance-render/README.md) | `core`, `stats` | Layout of graphs (48 graph kinds incl. `SuperPlot` and `Raincloud`), page layouts, and printable sheets into a `DisplayList`, plus SVG/PDF/EPS/EMF/WMF and raster (PNG/JPEG/TIFF/BMP/PCX) writers |
| [`variance-io`](crates/variance-io/README.md) | `core` | Atomic `.var`/`.vart` zip archives, CSV/TXT/Excel/ODS/XML/PZFX and `.prism`/`.prismt` (tables, info sheets, best-effort linked graphs) import, table export (CSV/TXT/XML/HTML), and Office Open XML (`.docx`/`.pptx`) writers |
| [`variance-script`](crates/variance-script/README.md) | - | Line-oriented automation script parser and interpreter decoupled from the app via the `ScriptHost` trait |
| [`variance-rexport`](crates/variance-rexport/README.md) | `core`, `analysis`, `expr` | Exports any of the 61 analyses as CSV + a commented, self-checking R script (`Check in R…`) in French or English |
| [`variance-pyexport`](crates/variance-pyexport/README.md) | `core`, `analysis`, `expr` | Exports any of the 61 analyses as CSV + a commented, self-checking Python (`NumPy` / `SciPy`) script (`Check in Python…`) in French or English |
| [`variance-engine`](crates/variance-engine/README.md) | all above | Application facade (`Session`): undo/redo transactions, dependency-order recalculation, file/family ops, demo project, `ScriptHost` implementation, multi-OS helpers (`system`) |
| [`variance-cli`](crates/variance-cli/README.md) | `engine` | Headless CLI for batch inspection, recalculation, script execution, conversion, and figure/table export |
| [`variance`](crates/variance/README.md) | `engine` | Native `egui`/`eframe` desktop application (menus, ribbon, navigator, sheet views, formatting dialogs, inspector, live EN/FR `i18n`, command palette, opt-in update check, built-in bilingual guide) |
| [`variance-validate`](crates/variance-validate/README.md) | `core`, `analysis` | Differential validation bench comparing Variance against R and NIST StRD certified datasets (intentionally independent of `variance-stats`) |

The `raster` Cargo feature (enabled by default in `variance-render` and `variance-engine`) adds
PNG/JPEG/TIFF/BMP/PCX exports via `resvg` and `image`. Without it, `variance-render` remains
purely vector.

## 3. Data model and undo (`variance-core`)

- **`Project`** holds an ordered `Vec<Sheet>`, custom `ColorScheme`s, saved user `Equation`s, and
  project metadata. Sheets reference one another exclusively via `SheetId`.
- **`Sheet`** wraps an ID, name, highlight tag, lock flag, sticky notes, and a `SheetContent`
  variant: `Data(DataTable)`, `Info(InfoSheet)`, `Results(ResultsSheet)`, `Graph(GraphSpec)`, or
  `Layout(LayoutSpec)`.
- **`DataTable`** (`core::table`) models all eight table kinds (`TableKind`), X/Y formats
  (replicates, Mean/SD/SEM/N, dates, elapsed time), typed cells (value, exclusion flag, cell
  highlight), row and column titles, optional external file links (`DataLink`), and per-point style
  overrides (`PointFormat`). Grid positions are addressed via `GridCol`.
- **`InfoSheet`** (`core::info`) stores named constants and rich-text notes formatted with a light
  inline markup (`core::markup`: `<b>`, `<i>`, `<u>`, `<sup>`, `<sub>`, `<size=…>`, `<color=…>`,
  `<mono>`) and automatic URL detection, shared identically by the screen editor, PDF printing, and
  Word/PowerPoint exports.
- **`ResultsSheet`** (`core::results`) links an analysis ID, an input sheet (a data table or an
  output table of another results sheet for chained analyses), analyzed datasets, `ParamSet`, and
  the recomputed `ResultBook`.
- **`GraphSpec`** (`core::graph`) and **`LayoutSpec`** (`core::layout`) describe plot kinds
  (`GraphKind`), axes, per-dataset styling, legend placement, fitted curves, analysis overlays
  (pairwise significance brackets, compact letters, survival risk tables), and drawing annotations.
- **Linked families:** `Project::dependents`, `Project::downstream`, and `Project::family` traverse
  the directed graph `table → analyses → graphs → layouts` so deleting, duplicating, exporting, or
  recalculating a family stays consistent.

### Transactional undo

`undo::Transaction` snapshots only the sheets touched by an operation before mutating them and
commits their post-edit copies onto `UndoStack`. Continuous edits with the same label on the same
sheet set within `COALESCE_WINDOW` (1.5 s) merge into a single undo step
(`Session::modify_coalesced`). Undoing or redoing restores the snapshots and automatically
recalculates affected downstream results.

## 4. Statistical pipeline (`variance-stats`, `variance-expr`, `variance-analysis`)

- **`variance-stats`** operates purely on `f64` slices and returns plain structs or `StatsError`.
  Numerical stability is preserved under large constant offsets (values near `1e9`) or tiny scales
  (`1e-8`) by shifting/scaling predictors and responses internally and transforming results back
  exactly.
- **`variance-expr`** compiles equation text into flat-slot `Program`s (inputs, parameters,
  locals) with zero name lookups during evaluation, supporting `IF()`, standard and distribution
  functions, implicit equations (root finding), and ODEs (`Y' = …`, RK4 integration). `Equation`
  implements `variance_stats::nonlin::Model`.
- **`variance-analysis`** exposes a static `registry()` of `AnalysisDef` entries organized by
  family (`processing`, `explore`, `groups`, `regression`, `nonlin`, `survival`, `cluster`,
  `simulate`, `montecarlo`):

```rust
AnalysisDef {
    id: "anova1",                      // stable identifier (files, scripts, validation)
    name: "One-Way ANOVA",
    family: Family::GroupComparison,   // Analyze menu section
    tables: &[TableKind::Column],      // accepted table kinds (empty = all)
    description: "…",
    params: anova1_params,             // fn() -> Vec<ParamSpec>
    run: run_anova1,                   // fn(&AnalysisInput) -> AnalysisResult<ResultBook>
    graph: GraphHint::None,            // automatic graph creation hint
}
```

`analysis::run` merges caller parameters with schema defaults, resolves datasets, runs the analysis
under `catch_unwind` (wrapping panics in `AnalysisError::Internal`), and applies shared numeric
and P-value display formatting.

## 5. Application facade (`variance-engine`)

`Session` (`crates/variance-engine/src/session/`) is the single entry point for mutating a
project. Every edit routes through `Session::modify`, `Session::modify_coalesced`, or
`Session::modify_analysis`, which:

1. opens an undo transaction covering the affected sheets;
2. applies the mutation;
3. commits the undo step and marks the session dirty;
4. recalculates downstream analyses in topological dependency order.

`variance-engine` also provides file/autosave handling, sheet and family operations (including
`analyze_like` for repeating an analysis workflow on a new table), built-in sample tables, the
demonstration project, Office/mail/OS launch helpers (`ops`, `system`), and the `ScriptHost`
implementation (`script_host`).

## 6. Rendering and export pipeline (`variance-render`)

```text
GraphSpec + Data ──► graph/ (margins, scales, axes, legend, annotations) ──► kinds/ (per-family marks)
LayoutSpec ────────► page.rs                                                       │
Any sheet ─────────► print.rs (paginated A4: tables, results, notes via notes.rs)  │
                                                                                   ▼
                                       DisplayList (primitives in pt, top-left origin, hit-test Tags)
        ┌────────┬────────┬────────┬────────┬────────┴───────┬──────────────────────────┐
      svg.rs   pdf.rs   eps.rs   emf.rs   wmf.rs         raster.rs                paint.rs (GUI)
                                                  (SVG → resvg → PNG/JPEG/TIFF/BMP/PCX)
```

- Every primitive in `DisplayList` carries a `Tag` (`DataSet`, `Curve`, `XAxis`, `Legend`,
  `Annotation`, `LayoutItem`, …). The desktop UI uses tags for mouse hit-testing and double-click
  formatting; file writers ignore them.
- Text geometry uses embedded standard PDF font metrics (`metrics.rs`: Helvetica, Times,
  Courier, and Symbol families), so layout is deterministic across operating systems and screen
  rendering matches PDF/SVG/raster exports.
- `scale.rs` handles linear, logarithmic, probability, and broken (2- or 3-segment) axes with
  automatic range and tick selection.
- `pdf.rs` emits multi-page PDFs directly via `pdf-writer` (standard fonts, compressed/DCT images,
  alpha `ExtGState`); `svg.rs` and `eps.rs` emit vector text directly; `emf.rs` and `wmf.rs` encode
  Windows metafiles record by record; `raster.rs` renders via `resvg` and supports RGB, grayscale,
  monochrome, and LZW-compressed CMYK TIFF.
- `fonts.rs` embeds DejaVu Sans, the last resort of the raster formats and of the desktop UI: every
  sign is drawn in the browser and on systems that have none of the usual fonts.

## 7. Files and automation (`variance-io`, `variance-script`, `variance-rexport`, `variance-pyexport`)

- **Native `.var` / `.vart` archives (`io::project`):** Deflated zip containing `manifest.json`
  (app name, schema version) and `project.json` (serialized `Project`). Writes go to a sibling
  `.tmp` file, flush to disk, and round-trip verify before atomic rename. Files written by newer
  schema versions are rejected with a clear `IoError`.
- **Import & export (`io::import`, `io::xml`, `io::prism`, `io::export`, `io::office`):**
  Delimited text (separator detection, `*` exclusions, `<Info>`/`<Notes>` sections), Excel/ODS
  (`calamine`), XML exchange (including `.pzfx` import), `.prism`/`.prismt` archives (data tables,
  info sheets, and best-effort linked graph sheets with skipped-sheet reporting), CSV/TXT/XML/HTML
  table export, and self-contained `.docx`/`.pptx` generation.
- **Scripting (`variance-script`):** `parser` turns `.vrs` scripts into statements (`ForEach`,
  `ForEachSheet`, inline `<data>…</data>` blocks); `interp` executes them through `ScriptHost` with
  `%N`/`%F`/`%X`/`%S` substitution and `Table`/`WTable` output collection.
- **R verification export (`variance-rexport`):** Produces a UTF-8 BOM CSV of the analyzed data
  and a standalone, localized R script covering all 61 analyses that re-runs the analysis and
  prints a side-by-side agreement table against Variance's displayed values.
- **Python verification export (`variance-pyexport`):** Produces a UTF-8 BOM CSV and a standalone,
  localized Python (`NumPy` / `SciPy`) script covering all 61 analyses (using `variance-expr`'s
  `pycode` generator for equations and custom expressions) and prints a side-by-side comparison
  table; specialized options that pure `SciPy` cannot match return `PyExportError::OptionNotCovered`
  pointing to Check in R.

## 8. Desktop GUI (`variance`)

Immediate-mode `egui`/`eframe` desktop application organized by domain under `crates/variance/src/`:

| Module / folder | Role |
|---|---|
| `main.rs`, `app.rs` | Startup flags (`--demo`, `--sheet`, `--dialog`, `--lang`, `--theme`, `--screenshot`), `App` / `UiState`, frame loop, keyboard shortcuts (with macOS `⌘`/`⇧`/`⌥` adaptation), autosave, external link refresh |
| `commands/` | `Cmd` enum and six domain dispatchers (`file`, `edit`, `view`, `insert`, `analysis`, `format`) |
| `menus.rs`, `ribbon/` | Ten top-level menus and grouped ribbon toolbar (`project`, `annotate`) |
| `navigator.rs` | Left project tree (section and linked-family views, search, Ctrl+click multi-selection) |
| `views/` | Sheet editors: `table/` (spreadsheet grid), `results.rs` (tabs, Copy Methods, Check in R / Python), `info/` (constants & rich-text notes), `graph/` (interactive canvas, drawing tools, context menus), `gallery.rs`, `notes.rs` |
| `format/` | Non-destructive working-copy dialogs (`axes/` with journal presets, `graph/`) and inline quick-format menus (`quick.rs`) |
| `dialogs/` | Unified `Dialog` enum and modal/tool windows grouped by topic (`welcome`, `new_graph`, `analysis`, `which_test/`, `everyday_words`, `check_in_r`, `check_in_python`, `palette`, `updates`, `params`, `equations`, `graph`, `layout`, `table`, `sheet`, `project`, `import`, `export`, `repeat`, `tools`) |
| `inspector/` | Right-hand contextual inspector (`graph`, `annotation`, and table format) |
| `i18n.rs` | Live bilingual English / French interface dictionary (`tr`, `sync`) with OS language auto-detection |
| `objects.rs`, `paint.rs`, `thumbs.rs` | Multi-object selection/alignment/grouping, `DisplayList` painter, graph-type preview tiles |
| `guide/` | Built-in bilingual (FR/EN) User Guide & Statistics Tutorial compiled from `docs/guide/` |
| `theme.rs`, `icons/`, `audio.rs`, `prefs_store.rs` | Light/dark themes, 16×16 procedural vector icons, WAV voice memo recorder (`AudioError`), preferences persistence |
| `web/` (and `crates/variance/web/`) | Browser version: startup on the page's canvas, stand-ins for the file dialogs, clipboard, and microphone; loading page and build script |
| `ui_tests.rs` | Headless UI tests (`eframe::Frame::_new_kittest`) including mouse/keyboard scenarios (`Driver`) |

Widgets never mutate complex project state directly: menus, ribbon tools, shortcuts, context menus,
and UI tests all enqueue `Cmd` variants processed at the end of the frame.

A data table handles keystrokes in the order they came, however many a frame brings:
`App::raw_input_hook` leaves for the next frame the events that this one could not handle in order
(`views/table/order.rs`).

### The version for the browser

The same crates compile for `wasm32-unknown-unknown` (`crates/variance/web/build.sh`, profile `web`).
Three seams keep the rest of the code unaware of it:

- **Files** go through `variance_io::fs`: `std::fs` on the desktop, files kept in memory in the
  browser. What is written under a bare name is handed to the user as a download at the end of the
  frame (`web/files.rs`).
- **System dialogs and the clipboard** (`rfd`, `arboard`) have stand-ins of the same name in `web/`.
  A page cannot wait for an answer: `pick_file()` opens the chooser of the browser and returns
  `None`, and the command that asked runs again once the file has been read.
- **Programs** (R, Python, Office, the printer) are out of reach: `system.rs` reports it, and the
  dialogs offer to save the file instead (`dialogs::RUNS_PROGRAMS`).

The query of the address takes the startup flags: `?demo&sheet=Layout&theme=dark&lang=fr`. The
website publishes the result under `app/` (`site/build.py --app target/web`).

## 9. Validation against R (`variance-validate`)

`crates/variance-validate` and `validation/` form a differential testing harness comparing all 61
of Variance's analyses and all 104 built-in equations against R (`validation/r/reference.R`) and
certified NIST StRD datasets across pairwise-covered option combinations and extreme numerical
regimes (`1e9` offsets, `1e-8` scales, ties, missing data, censoring, zero-count cells). A frozen
17,399-case golden sample under `validation/golden/` runs inside `cargo test` without requiring R.

## 10. Extension points

### Adding a statistical analysis
1. Add the numerical procedure (if new) in `crates/variance-stats/src/` with independent reference
   unit tests.
2. Add a module under the appropriate family folder in `crates/variance-analysis/src/` (`groups/`,
   `regression/`, `explore/`, `processing/`, …).
3. Define its parameter schema (`fn() -> Vec<ParamSpec>`), its pure `run(&AnalysisInput) ->
   AnalysisResult<ResultBook>` using helpers in `build.rs`, and its `AnalysisDef` entry in `defs()`.
4. Add reference-value tests in `crates/variance-analysis/src/tests.rs` and differential cases in
   `crates/variance-validate/src/generator/` + `validation/r/reference.R`. Menus, dialogs,
   scripts, and `every_analysis_runs_on_sample_data` pick up the new analysis automatically.
5. Give it its everyday words, in English and in French, in
   `crates/variance/src/dialogs/everyday_words.rs` (a test asks for them). If a common question
   leads to it, add it to the answers of **Which Test?** (`dialogs/which_test/`) and to the table
   "From goal to analysis" of chapter 11 of both guides: a test compares the two.

### Adding a graph kind
1. Add the variant to `GraphKind` in `crates/variance-core/src/graph/kinds.rs` (label, family,
   axes, categorical flag) with `#[serde(default)]` compatibility on any new formatting fields.
2. Implement extent calculation, legend entries, and drawing in the matching module under
   `crates/variance-render/src/kinds/`.
3. Add it to the graph-type catalog in `crates/variance/src/dialogs/new_graph.rs`. The
   `every_graph_kind_renders` test in `variance-render` exercises it immediately.

### Adding a library equation
Add a `LibEquation` entry to `LIBRARY` in `crates/variance-analysis/src/equations.rs` with its
family, source expression, initial-value rules, default constraints, and derived parameters.
`every_library_equation_parses_and_has_rules` validates it automatically.

### Adding a dialog or UI command
1. Add the variant to `Cmd` (`crates/variance/src/commands/mod.rs`) and dispatch it in the
   matching domain file (`file`, `edit`, `view`, `insert`, `analysis`, or `format`).
2. If it opens a modal window, add a variant to `Dialog` (`crates/variance/src/dialogs/mod.rs`),
   box large state structs, place its UI in the relevant `dialogs/<domain>.rs` module, and cover it
   in `crates/variance/src/ui_tests.rs`.

### Adding a script command
Extend the parser and interpreter in `crates/variance-script`, add any needed host operation to
`ScriptHost`, and implement it in `crates/variance-engine/src/script_host.rs`.
