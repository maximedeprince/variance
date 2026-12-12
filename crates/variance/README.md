# variance

Native desktop application for Variance built with `egui` and `eframe` on top of
`variance-engine`.

## Contents

| Module | Role |
|---|---|
| `main`, `app` | CLI options (`--demo`, `--sheet`, `--dialog`, `--screenshot`), `App` and `UiState`, frame loop, keyboard shortcuts, crash-recovery autosave, and external-link polling |
| `commands` | `Cmd` enum of every user action and domain dispatchers (`file`, `edit`, `view`, `insert`, `analysis`, `format`) |
| `menus`, `ribbon` | Ten top-level menus and the grouped ribbon toolbar (`project`, `annotate`), emitting `Cmd` values |
| `navigator` | Left project tree grouped by section or linked family, with search and multi-selection |
| `views` | Central editors for every sheet kind: spreadsheet data grid (`table`), results tabs and output tables (`results`), rich-text info sheets (`info`), interactive graph/layout canvas (`graph`), thumbnail gallery (`gallery`), and sticky notes (`notes`) |
| `format` | Non-destructive formatting dialogs (`axes`, `graph`) editing a working copy of `GraphSpec`, plus inline quick-format menus (`quick`) |
| `dialogs` | Unified `Dialog` enum and modal/tool windows by domain (`welcome`, `new_graph`, `analysis`, `check_in_r`, `check_in_python`, `palette`, `updates`, `params`, `equations`, `graph`, `layout`, `table`, `sheet`, `project`, `import`, `repeat`, `tools`) |
| `i18n` | Live bilingual English / French UI dictionary (`tr`, `sync`) with system-language auto-detection and zero-restart switching |
| `inspector` | Right-hand property panel (`graph`, `annotation`, and table format editors) |
| `objects`, `paint`, `thumbs` | Multi-object selection/alignment/grouping, `DisplayList` painter onto `egui`, and graph-type preview tiles |
| `guide` | Built-in bilingual (French/English) User Guide and Statistics Tutorial reader compiled from `docs/guide/` (`markdown`, `blocks`, `pages`) |
| `theme`, `icons`, `audio`, `prefs_store` | Light/dark themes and fonts, 16×16 procedural vector icons, WAV voice-memo recorder (`AudioError`), and local preferences/backup persistence |
| `web` | Browser version (WebAssembly): startup on the page, files opened through the browser and saved as downloads, stand-ins for the system dialogs, clipboard, and microphone. The page itself and its build script are in `web/` |
| `ui_tests` | Headless UI test suite driving views, dialogs, menus, and mouse/keyboard interactions via `eframe::Frame::_new_kittest` |

## Design choices

- **Command-driven UI:** Menus, ribbon buttons, keyboard shortcuts, context menus, and UI tests
  all queue `Cmd` variants into `App::ui.pending`, which are executed once per frame so every
  entry point shares the same code path and undo semantics.
- **Screen matches export:** `paint` renders the exact `DisplayList` produced by
  `variance-render` using fixed PDF-compatible font metrics, and hit-testing uses the same
  item `Tag`s attached during rendering.
- **Working-copy dialogs:** Complex formatting dialogs (`FormatAxesState`, `FormatGraphState`)
  mutate a cloned `GraphSpec` and commit atomically on **Apply** or **OK**, keeping undo clean.

## Running and testing

```bash
cargo run --release -p variance
cargo test -p variance
sh crates/variance/web/build.sh   # browser version, in target/web
```

Headless screenshot capture (used for visual checks and documentation figures):

```bash
cargo run -p variance -- --screenshot out.png --demo --theme light --sheet "Graph:Three groups"
# Sharper: the 1440 x 900 layout drawn at 1.5 pixels per point (--zoom acts as Ctrl+=)
cargo run -p variance -- --screenshot out.png --demo --size 2160x1350 --zoom 1.5
```
