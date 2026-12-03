# Greenharvest Comparison

Test suites accumulate redundant, slow checks for years because teams lack an evidence-backed way to retire tests without risking blind spots. Greenharvest occupies a distinct engineering niche alongside existing selection, coverage, and Gate Truth tools.

## Capability Matrix

| Approach | Primary goal | Uses defect-catch evidence? | Guarantees zero lost catches? | Reversible quarantine record? | Offline & deterministic? |
| --- | --- | --- | --- | --- | --- |
| **greenharvest** | Retire low-value tests safely under a runtime budget | Yes (planted canaries and mutants) | Yes (unique-catcher holdout block) | Yes (`greenharvest-quarantine/1`) | Yes (exact `BigInt` rationals) |
| Dynamic test-impact selection (`pytest-testmon`, Bazel) | Choose which tests to run per diff | No (code or dependency graph) | No (skips unmapped transitive paths) | No | Varies |
| Line or branch coverage pruning | Spot uncovered lines or duplicate line hits | No (execution reachability only) | No (assertion-free tests hit lines) | No | Yes |
| Standalone mutation frameworks (`mutmut`, `cargo-mutants`) | Generate mutants and score tests | Produces raw kill data | No cut-line or quarantine planner | No | Local runner |
| Manual suite deletion | Delete slow test files by intuition | Ad hoc | No | Git revert only | Manual |

## Boundary Within the Gate Truth Suite

Each Gate Truth tool answers one orthogonal verification question and hands clean local files to its neighbours.

- **ostensible** asks whether an individual test *can fail* when the code it touches is mutated. A tautological test that passes under every mutation catches zero defects.
- **canaryfield** plants realistic defect seeds across a codebase and scores which gates and tests catch or wave through each defect.
- **greenharvest** takes measured per-test runtime and defect-catch tables (such as sharded `canaryfield` or mutation tables), ranks every test by weighted catches per millisecond, proposes a cut line at `--budget-ms`, holds any test whose removal would lose a defect, and stages removals in `quarantine.json`.
- **catchledger** and **tameshi** operate one level higher, pricing whole CI checks from historical blocks and ruling whether an entire check stays required, moves to advisory, enters timed quarantine, or is retired.
