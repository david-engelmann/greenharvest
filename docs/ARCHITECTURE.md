# Greenharvest Architecture

Greenharvest asks which tests earn their CI runtime and how to quarantine low-value tests under a millisecond budget without ever losing a defect catch. Implemented as a zero-dependency pure-Rust library (`src/lib.rs`) and CLI (`src/main.rs`), Greenharvest runs completely offline and deletes nothing on disk.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/how-it-works-light.svg" alt="How greenharvest works" width="900">
  </picture>
</p>

## Pipeline Stages

### 1. Strict JSON Reader and Catch-Table Union (`src/jsonvalue.rs`, `src/catchtable.rs`, `src/ingest.rs`)

Every JSON input (`greenharvest-catch-table/1`, `greenharvest-records/1`, `greenharvest-quarantine/1`, and `greenharvest-report/1`) passes through Greenharvest's pure-Rust JSON parser. Duplicate object keys at any nesting level are refused immediately with exit code `2`, and nesting depth is bounded at `4000` on an explicit large-stack worker thread so deeply nested inputs never trigger a process stack abort. On `ingest`, one or more sharded `greenharvest-catch-table/1` files are verified for suite and runtime agreement, transposed into `greenharvest-records/1`, and checked for uncaught defects.

### 2. Arbitrary-Precision `BigInt` Rational Ranking (`src/bigint.rs`, `src/rational.rs`, `src/ranking.rs`)

Each caught defect `d` caught by `k` tests contributes exact rational weight `1 / k` to each of its `k` catchers (`1` in full when `k == 1`). A test's total weighted catch score is summed using arbitrary-precision `BigInt` fractions and divided by its integer `runtime_ms` (`>= 1`) to yield an exact rational value score `weighted_catches / runtime_ms`. Tests sort by descending exact rational value, breaking ties by descending `weighted_catches`, then shorter `runtime_ms`, and then lexicographical test `name`. No IEEE-754 floating-point rounding enters the ranking or tie-break comparisons.

### 3. Budget Cut Line and Holdout Safety Block (`src/budget.rs`, `src/plan.rs`)

Given a strictly positive `--budget-ms` (`>= 1`), Greenharvest walks ranked tests from rank `1` downward, admitting tests into `survivors` while cumulative runtime stays at or below `budget_ms`. Tests below the cut line (`below_the_line`) are evaluated for quarantine in **reverse rank order** (lowest value first). For each candidate test, Greenharvest checks whether every defect caught by that test still has at least one unquarantined catcher remaining. If quarantining the test would leave any defect with zero surviving catchers, the removal pack receives `disposition = "blocked"`, the blocking defect IDs are recorded in `blocking_defects`, and the test stays in `remaining.json`.

### 4. Reversible Quarantine and Cross-Validators (`src/quarantine.rs`, `src/report.rs`, `src/render.rs`)

Unblocked removals are written with their full `name`, `runtime_ms`, and `caught` arrays to `quarantine.json` (`greenharvest-quarantine/1`) so `greenharvest restore` reproduces the pre-diet `greenharvest-records/1` record set in canonical written form (sorted keys, two-space indentation, and trailing newline). Six dedicated validation doors (`validate-ingest`, `validate-report`, `validate-quarantine`, `validate-remaining`, `validate-markdown`, and `validate-restore`) re-derive expected documents from first principles to prevent stale or hand-edited artifacts in CI.

## Packaging and Runtime Footprint

- **External Rust dependencies** `0` (`std` only)
- **Minimum Supported Rust Version** `1.65`
- **Network or subprocess calls** `0`
- **Release binary size (`aarch64-apple-darwin`)** `891.7 KiB`
- **Parser nesting bound** `4000`
