# Greenharvest Performance and Footprint

Greenharvest executes completely in-process with zero external crates, zero network calls, and zero subprocess spawns. Exact rational value scores are computed over custom base-`10^9` `BigInt` numerators and denominators (`src/bigint.rs`, `src/rational.rs`), avoiding IEEE-754 floating-point drift while keeping planning latency well under a second even on five-thousand-test suites.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/benchmark-chart-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/benchmark-chart-light.svg" alt="greenharvest synthetic benchmark latency chart" width="900">
  </picture>
</p>

## Measured Synthetic Benchmarks

Measured over five timed iterations (after warm-up) on a hosted `ubuntu-latest` runner (x86_64 Linux) with `rustc 1.100.0 (0ef1bc386 2026-11-09)` against the `--release` `greenharvest` binary.

| Synthetic workload | `greenharvest plan` median | `greenharvest validate-report` median |
| --- | ---: | ---: |
| `100` tests / `50` planted defects | `3.21 ms` | `3.21 ms` |
| `1,000` tests / `400` planted defects | `26.20 ms` | `26.72 ms` |
| `5,000` tests / `1,500` planted defects | `238.33 ms` | `203.80 ms` |

## Scaling Characteristics and Resource Bounds

- **Rational ranking (`src/ranking.rs`)** Each defect caught by `k` tests adds `1 / k` to each catcher's exact rational sum, followed by `O(T log T)` exact cross-multiplied comparison sorting (`a_num * b_den` vs `b_num * a_den`).
- **Reverse-rank holdout evaluation (`src/plan.rs`)** Candidate removals below `--budget-ms` are evaluated from lowest value upward while tracking surviving catch counts per defect so holding unique catchers adds negligible overhead.
- **Parser recursion ceiling (`src/jsonvalue.rs`)** JSON nesting is capped at `4000` levels on a dedicated large-stack worker thread so deeply nested inputs refuse cleanly without stack overflow.
- **Binary footprint** `1008.1 KiB` `--release` binary (`x86_64-unknown-linux-gnu`) with `0` external Rust dependencies.

## Reproducing Locally

Run the self-contained synthetic benchmark harness from a repository checkout.

```sh
cargo build --release --locked
python3 scripts/bench.py --bin target/release/greenharvest
```
