# variance-core

The data model of Variance: a project and its sheets, with no knowledge of statistics,
rendering or files. The crate only stores and edits state, so that a whole project can be
serialized, copied, compared or restored by undo.

## Contents

| Module | Role |
|---|---|
| `project`, `sheet`, `ids` | A `Project` is an ordered list of `Sheet`s (data, info, results, graph, layout) that refer to each other by `SheetId`; connected sheets form a family |
| `table` | `DataTable`: the eight table types, cells, data sets with subcolumns, X and Y formats, dates and elapsed times, editing operations |
| `results` | `ResultsSheet` and its `ResultBook`: the tabs, output tables, curves and comparisons an analysis produces |
| `graph` | `GraphSpec`: what a graph plots and how it is formatted (kinds, data set formats, axes, annotations) |
| `layout`, `info` | Page layouts; info sheets (constants and notes) |
| `style`, `markup`, `format` | Colors, schemes and symbols; the light text markup of notes; number and P value formats |
| `params`, `prefs` | Parameter sets of analyses; user preferences |
| `undo` | Transactions recording the sheets an operation changes, and the undo stack |
| `nan_serde`, `base64` | Serialization helpers (NaN and infinities in JSON, binary data as text) |

## Design choices

- Results are derived data: a results sheet stores its analysis, its input and its
  parameters, and the engine recomputes the book; user choices on outputs (highlights,
  excluded values) are stored next to it and applied again after each recalculation.
- Undo copies the sheets an operation touches, before and after. Continuous edits with the
  same label on the same sheets merge into one step.
- The file format is the serialized `Project`: a new field takes `#[serde(default)]` so
  that older files still open, and renaming a field or an enum variant would break them.

## Tests

```bash
cargo test -p variance-core
```
