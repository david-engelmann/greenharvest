# greenharvest Documentation

Greenharvest asks which tests earn their CI runtime by ranking measured defect catches per millisecond on exact rationals, proposing a budget cut line, blocking any removal that would lose a caught defect, and staging removals in a reversible quarantine record without deleting files from disk.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/how-it-works-light.svg" alt="How greenharvest works" width="900">
  </picture>
</p>

## Handbook Contents

- [Operator Guide](GUIDE.md) Step-by-step installation, all ten CLI doors, catch-table sharding, test-runner quarantine integration, and GitHub Actions workflows.
- [Architecture](ARCHITECTURE.md) Exact `BigInt` rational ranking, budget cut-line and holdout block mechanics, parser bounds, and Gate Truth suite boundaries.
- [Wire Formats](FORMATS.md) Deterministic JSON and Markdown schemas across `greenharvest-records/1`, `greenharvest-quarantine/1`, `greenharvest-report/1`, and `greenharvest-catch-table/1`.
- [Performance](PERFORMANCE.md) Measured synthetic throughput, latency charts, and reproducible `scripts/bench.py` harness.
- [Rust API Reference](https://david-engelmann.github.io/greenharvest/api/greenharvest/index.html) Generated crate documentation for library callers.
- [Comparison](COMPARISON.md) Technical comparison against dynamic test-impact selection, coverage pruning, mutation tools, and sibling Gate Truth repositories.
- [FAQ](FAQ.md) Direct answers to common engineering, sub-millisecond timing, budget exceedance, and historical format-naming questions.
- [Examples](../examples/README.md) Bundled `examples/records.json` plan, the captured report, and the restore round trip whose `diff` prints nothing.
- [Changelog](../CHANGELOG.md) Release milestone summaries.
- [Security Policy](../SECURITY.md) Execution model and private vulnerability reporting.
- [Contributing](../CONTRIBUTING.md) Contract-first development rules and exact-final-head local gates.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/gate-truth-arc-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/gate-truth-arc-light.svg" alt="Gate Truth verification suite" width="900">
  </picture>
</p>
