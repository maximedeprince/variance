# variance-script

Parser and interpreter for Variance automation scripts (`.vrs` files and scripts stored
inside project files).

## Contents

| Module | Role |
|---|---|
| `lib` | Public API: `ScriptHost` trait, `HostError` / `HostResult`, `ScriptError` |
| `parser` | Line-oriented parser stripping `//` and `/* … */` comments, quoted arguments, `ForEach` / `ForEachSheet` loops and `<data>…</data>` blocks |
| `interp` | Interpreter (`run`), placeholder substitution (`%N`, `%F`, `%X`, `%S`), `Table` / `WTable` collection, and command dispatch |

## Design choices

- The crate has no dependency on `variance-core` or `variance-engine`: every project or
  file-system action goes through `ScriptHost`, which keeps the interpreter testable with a
  plain in-memory mock.
- Errors carry the 1-based source line in `ScriptError`; host implementations return
  `HostError` so every failure path is typed.

## Tests

```bash
cargo test -p variance-script
```

The tests cover loop/comment/inline-data parsing, Monte Carlo style `WTable` loops, file
import loops and `WCol` / `WBlock` extraction.
