# Greenharvest Performance and Footprint

Greenharvest executes completely in-process with zero external crates, zero network calls, and zero subprocess spawns. Exact rational value scores are computed over custom base-`10^9` `BigInt` numerators and denominators (`src/bigint.rs`, `src/rational.rs`), avoiding IEEE-754 floating-point drift while keeping planning latency well under a second even on five-thousand-test suites.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/benchmark-chart-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/benchmark-chart-light.svg" alt="greenharvest synthetic benchmark latency chart" width="900">
  </picture>
</p>

## Measured Synthetic Benchmarks

Measured over five timed iterations (after warm-up) on `arm64-darwin` with `rustc 1.99.1 (58cf8f9c3 2026-10-13) (Homebrew)` against the `--release` `greenharvest` binary.

| Synthetic workload | `greenharvest plan` median | `greenharvest validate-report` median |
| --- | ---: | ---: |
| `100` tests / `50` planted defects | `22.50 ms` | `22.29 ms` |
| `1,000` tests / `400` planted defects | `78.49 ms` | `65.82 ms` |
| `5,000` tests / `1,500` planted defects | `520.35 ms` | `509.61 ms` |

## Scaling Characteristics and Resource Bounds

- **Rational ranking (`src/ranking.rs`)** Each defect caught by `k` tests adds `1 / k` to each catcher's exact rational sum, followed by `O(T log T)` exact cross-multiplied comparison sorting (`a_num * b_den` vs `b_num * a_den`).
- **Reverse-rank holdout evaluation (`src/plan.rs`)** Candidate removals below `--budget-ms` are evaluated from lowest value upward while tracking surviving catch counts per defect so holding unique catchers adds negligible overhead.
- **Parser recursion ceiling (`src/jsonvalue.rs`)** JSON nesting is capped at `4000` levels on a dedicated large-stack worker thread so deeply nested inputs refuse cleanly without stack overflow.
- **Binary footprint** `891.7 KiB` `--release` binary (`aarch64-apple-darwin`) with `0` external Rust dependencies.

## Reproducing Locally

Run the self-contained synthetic benchmark harness from a repository checkout.

```sh
cargo build --release --locked
python3 scripts/bench.py --bin target/release/greenharvest
```
