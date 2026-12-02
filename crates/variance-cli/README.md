# variance-cli

Batch command-line interface built on top of `variance-engine` for headless project
inspection, recalculation, script execution, file conversion and graph/table export.

## Commands

| Command | Action |
|---|---|
| `info <project>` | List sheets by section with table dimensions, graph kind or analysis status |
| `recalc <project> [--save]` | Recalculate every analysis in dependency order |
| `run <script.vrs> [--project <file>] [--save <file>]` | Run an automation script |
| `export <project> <sheet\|all> <output> [--format <fmt>] [--dpi <n>]` | Export one sheet or every graph and layout (PDF, SVG, EPS, EMF, WMF, PNG, TIFF, JPEG, BMP) |
| `table <project> <sheet> <output>` | Export a data table or results sheet (CSV, TXT, XML, HTML) |
| `convert <input> <output.var>` | Convert a project, an XML/PZFX exchange file, or supported tables from a `.prism` file into a native `.var` project |
| `demo <folder> [--format <fmt>] [--dpi <n>]` | Generate the demonstration project and export all of its graphs |
| `analyses` / `equations` | List the analysis registry and built-in equation library |

## Usage

```bash
cargo run -p variance-cli -- help
```
