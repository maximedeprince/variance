# variance-validate

Differential validation suite for Variance's statistical analyses.

## Purpose

`variance-validate` checks Variance's numerical results against two independent
references:

1. **R** (`validation/r/reference.R`), invoked in batch over JSONL test cases via `Rscript`.
2. **NIST StRD** certified datasets (`validation/nist/*.dat`), compared without R.

A frozen sample of verified R reference outcomes lives under `validation/golden/*.jsonl` and
is replayed in `cargo test` without requiring an R installation.

## Layout

- `case.rs` — JSONL case, table specification, and outcome data structures plus I/O.
- `num.rs` — JSON representation of finite floats, `NaN`, and `±Inf`.
- `rng.rs` — Deterministic `xoshiro256**` PRNG (seeded via SplitMix64) and platform-independent
  decimal rounding.
- `tables.rs` — Converts serialized `TableSpec` values into `variance_core::DataTable`s.
- `generator/` — Pairwise covering design and deterministic case builders:
  - `mod.rs` — `Pairwise`, `Generator`, suite selection, and data shape helpers.
  - `suite_core.rs` — Core analyses (descriptive, t tests, one-sample, one/two-way ANOVA,
    correlation, simple linear regression, contingency, survival).
  - `suite_more/` — Extended suite grouped by domain (`groups.rs`, `regression.rs`,
    `explore.rs`, `processing.rs`).
  - `nist.rs` — Parser for NIST StRD `.dat` files.
- `runner.rs` — Executes cases through `variance_analysis::run` on a thread pool, catching
  panics.
- `extract/` — Reads named numeric quantities from `ResultBook`s (`groups.rs`, `regression.rs`,
  `explore.rs`, `processing.rs`, `cluster.rs`, `survival.rs`).
- `rbridge.rs` — Locates `Rscript` and runs `validation/r/reference.R`.
- `compare.rs` — Quantity-by-quantity comparison with scale- and rounding-aware tolerances.
- `report.rs` — Console summary and Markdown campaign reports.
- `shrink.rs` — Delta-debugging minimizer for divergent cases.
- `golden.rs` — Freezes verified reference results and replays them in `tests/golden.rs`.
- `main.rs` — CLI entry point (`generate`, `run`, `campaign`, `replay`, `shrink`, `freeze`,
  `golden`).

## Dependencies

Depends on `variance-core` and `variance-analysis` only (intentionally independent of
`variance-stats` so case generation shares no PRNG or statistical code with the code under
test).
