# Contributing to Variance

Thank you for your interest in contributing to Variance. This guide summarizes the build setup,
coding conventions, lint policy, and test suites expected for every change.

## Prerequisites

- **Rust** stable, edition 2024 (minimum supported version `1.89`, CI pins `1.92.0`).
- **Linux desktop builds** require standard X11 or Wayland development libraries and
  `xdg-desktop-portal` for native file dialogs.
- **R / Python (optional):** Only required when running live differential validation campaigns or
  R/Python export integration tests (`Rscript`, or Python 3 with `numpy` and `scipy`);
  `cargo test --workspace` runs cleanly without either installed.

## Building and running

```bash
# Build the whole workspace
cargo build --workspace

# Launch the desktop application
cargo run --release -p variance

# Run the headless CLI
cargo run -p variance-cli -- help
```

## Required checks before committing

Every commit must pass formatting, strict Clippy with warnings denied, and the full workspace test
suite:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

CI (`.github/workflows/ci.yml`) runs these exact checks on every push and pull request.

## Coding standards and lint policy

Workspace lints are configured centrally in root [`Cargo.toml`](Cargo.toml):

- **No `unsafe`:** `unsafe_code = "forbid"` applies to every crate.
- **Pedantic Clippy enabled:** `clippy::all` and `clippy::pedantic` are active across the entire
  workspace, including:
  - `clippy::too_many_lines` (functions stay under 100 lines);
  - `clippy::too_many_arguments` (prefer context/parameter structs over long argument lists);
  - `clippy::fn_params_excessive_bools` (prefer enums or option structs over boolean flags);
  - `clippy::type_complexity` (extract named type aliases for complex generic/closure types);
  - `clippy::doc_markdown`, `clippy::missing_errors_doc`, `clippy::missing_panics_doc`.
- **No blanket `#[allow(...)]`:** Workspace-wide exceptions are documented with their rationale in
  root `Cargo.toml`. When a local exception is genuinely unavoidable, use
  `#[expect(clippy::lint_name, reason = "...")]` so the compiler alerts you once it is no longer
  needed.
- **Formatting:** Standard `rustfmt` with `max_width = 100` (`rustfmt.toml`).
- **File size and modularity:** Keep non-test source files focused and under 1,000 lines (excluding
  purely declarative reference tables such as the equation library). Group modules by domain rather
  than adding `extra`/`more`/`misc` catch-all files.
- **Typed errors:** Use `thiserror` error enums per architectural layer (`StatsError`, `ExprError`,
  `CoreError`, `AnalysisError`, `IoError`, `ScriptError`, `RExportError`, `PyExportError`,
  `EngineError`, `ValidateError`, `AudioError`). Avoid `Result<_, String>` outside CLI/binary
  entry points.
- **Serialization compatibility:** `.var` files serialize `variance_core::Project` directly.
  Always annotate new struct fields with `#[serde(default)]` and never rename persisted fields or
  enum variants without migration support.

## Language and documentation conventions

- **Code, identifiers, comments, docstrings, and developer docs (`ARCHITECTURE.md`,
  `CONTRIBUTING.md`, crate `README.md`s) are written in English.**
- **Every file starts with a `//!` module doc comment.**
- **Every public item has `///` documentation**, including `# Errors` on fallible functions and
  `# Panics` where relevant. Document non-obvious private structs, fields, and helpers clearly so
  human reviewers can follow each module top-to-bottom without guesswork.
- **Proper names in docs:** Add recurring proper nouns or technical abbreviations (like `Variance`,
  `AICc`, `McNemar`) to `doc-valid-idents` in [`clippy.toml`](clippy.toml) rather than silencing
  `clippy::doc_markdown`.
- **Comments explain *why*, not *what*:** State statistical assumptions, numerical conditioning
  tricks, or UI invariants rather than narrating syntax.

## Testing

```bash
# Fast unit tests for a single crate
cargo test -p variance-stats
cargo test -p variance-analysis
cargo test -p variance

# Full workspace suite (includes the 12,644-case frozen R golden benchmark across all 49 analyses)
cargo test --workspace
```

- **Statistical tests:** Place unit tests alongside the implementation (`#[cfg(test)]`) and compare
  against independently computed or published reference values (e.g., R, NIST StRD, textbook worked
  examples). Never weaken tolerances to hide a discrepancy.
- **UI tests:** Headless UI tests live in `crates/variance/src/ui_tests.rs` using
  `eframe::Frame::_new_kittest` and the `Driver` event harness. Keep `#[cfg(test)]` blocks at the
  bottom of source files.
- **Differential validation against R:** When changing statistical code or adding an analysis, run
  the validation bench against R (see [`validation/README.md`](validation/README.md)):

```bash
# Install pinned R packages once
Rscript --vanilla validation/r/install.R

# Run a targeted campaign on one or more analyses
cargo run -p variance-validate --release -- campaign \
  --suite ttest,anova1 --seed 100 --count 1000 --out-dir target/validation/local
```

## License

By contributing to Variance, you agree that your contributions are licensed under the
[GNU General Public License v3.0 or later](LICENSE), without any additional terms or conditions.
