# variance-engine

Application layer shared by the desktop interface (`variance`) and the command-line tool
(`variance-cli`). Owns an open project, its undo/redo history, preferences, automatic
recalculation, scripts, exports and OS integration.

## Contents

| Module | Role |
|---|---|
| `session` | `Session` state, `EngineError` / `EngineResult`, transactional undo/redo (`modify`, `modify_coalesced`, `undo`, `redo`) and automatic project scripts |
| `session::files` | Opening, saving, resetting and crash-recovery autosave |
| `session::sheets` | Creating, deleting, renaming, duplicating and reordering sheets; repeating analyses and graphs from an example table (`analyze_like`) |
| `session::tables` | Data-table editing, dataset insertion/deletion keeping references aligned, and file import |
| `session::analyses` | Adding, configuring, re-simulating and recalculating analyses; automatic graphs/curves; saved custom equations |
| `session::graphs` | Editing graphs, layouts, notes sheets, point formats, result exclusions and matching graphs to an example |
| `session::export` | Exporting graphs/layouts, tables, info sheets and R verification scripts |
| `session::demo` | Built-in demonstration project covering every table type, analyses, annotated graphs and a layout |
| `ops` | Project-level operations: copies, renaming on disk, families/templates, project merge, printing, Word/PowerPoint/e-mail, linked data files, attachments and pictures |
| `samples` | Deterministic built-in sample data tables for every `TableKind` |
| `script_host` | `ScriptHost` implementation driving a `Session` (`run_script`) |
| `system` | Launching external OS tools (default opener, printer, file manager, `mailto:`, Windows file associations) |

## Design choices

- Every mutation of `Session::project` flows through `Session::modify` (or `modify_coalesced`
  / `modify_analysis`), which snapshots affected sheets into a `Transaction`, merges rapid
  interactive edits within `COALESCE_WINDOW`, and recomputes downstream results in dependency
  order.
- Re-exports `core`, `stats`, `analysis`, `render` and `io` so front-end crates depend on a
  single facade.

## Tests

```bash
cargo test -p variance-engine
```

Unit tests cover transactions, undo coalescing, recalculation, family duplication, linked
files, saved equations, Monte Carlo scripts, and save/open round-trips across all analyses.
`tests/r_export.rs` verifies R script generation across the demo project (and executes them
when `Rscript` is available).
