# variance-io

File formats read and written by Variance: native project archives, delimited text and
spreadsheet import, XML exchange documents, table and result export, and Office Open XML
export (Word and PowerPoint).

## Contents

| Module | Role |
|---|---|
| `project` | Native project files (`.var`) and templates (`.vart`): deflated zip container with `manifest.json` and `project.json`, saved atomically via a temporary file verified before rename |
| `import` | Delimited text (`.csv`, `.txt`, `.tsv`, `.dat`, `.prn`) with UTF-8 / Latin-1 detection and `<Info>` / `<Notes>` sections, and spreadsheets (`.xlsx`, `.xls`, `.xlsb`, `.ods`) through `calamine`, plus filtering, transposing and unstacking |
| `xml` | XML exchange format for data tables, info constants and notes (writes `VarianceFile` `.xml`; imports `.pzfx` / Prism XML including nested tables, subcolumn titles, dates, elapsed times, and categorical metadata) |
| `prism` | Read-only import of `.prism` / `.prismt` archives: data tables, info sheets (notes and constants), and best-effort linked graph sheets (type, titles, orientation, legend, axis titles/scales/ranges). Resolves sheet order and column metadata from JSON, reads stored CSV values, and reports skipped tables or graphs. |
| `export` | Data tables and result books formatted as CSV, tab-separated text, XML or HTML |
| `office` | Minimal Word (`.docx`) and PowerPoint (`.pptx`) zip packages built directly from embedded PNG pictures, tables and formatted notes |

## Design choices

- `project::save` writes to a `.var.tmp` sibling, syncs it to disk and reads it back with
  `read_project` before replacing the target path, so an interrupted write never corrupts an
  existing project.
- Office exports (`office::docx` and `office::pptx`) emit self-contained Office Open XML
  packages using only `zip`, with no external Office dependency.
- All fallible operations return `IoResult<T>` (`Result<T, IoError>`), distinguishing I/O
  failures, format errors and files written by newer versions of Variance.

## Tests

```bash
cargo test -p variance-io
```

The tests cover native project and template round-trips, XML import/export and entity
decoding, CSV/unstack/info-section import, delimited/XML/HTML export, and Word/PowerPoint
package generation.
