# Greenharvest FAQ

## Does Greenharvest delete test files from my repository?

No. Greenharvest never deletes or modifies source or test files. Every proposed removal is written to `quarantine.json` (`suitediet-quarantine/1`) alongside `remaining.json` (`suitediet-records/1`). Test runners read `quarantine.json` (`tests` list) to skip quarantined tests on fast pull-request jobs, and `greenharvest restore` reproduces the pre-diet record set in canonical written form (sorted keys, two-space indentation, and trailing newline) at any time.

## Why can total runtime in `remaining.json` exceed `--budget-ms`?

Safety takes precedence over the runtime target. Greenharvest draws the initial cut line so `survivors` above the line fit within `--budget-ms` (`survivor_runtime_ms <= budget_ms`), then walks `below_the_line` tests from lowest value upward. Whenever quarantining a test would leave *any* caught defect with zero surviving catchers, Greenharvest marks that test `"blocked"` and retains it inside `remaining.json` alongside `survivors`. As a result, `totals.defects_after` always equals `totals.defects_before` (`lost_defects` is always empty), even when holding unique catchers leaves total runtime in `remaining.json` above `--budget-ms`.

## Why does Greenharvest use `BigInt` rationals instead of `f64` floats?

Suppose `test_a` shares a defect across `3` catchers and runs in `70 ms` (`1 / 210` catches per ms) while `test_b` shares `2` defects across `6` catchers and runs in `70 ms` (`2 / 420 = 1 / 210`). IEEE-754 floating-point sums over harmonic fractions (`1/3 + 1/7 + 1/11`) can introduce rounding drift that flips test rankings across platforms or summation orders. Greenharvest computes exact arbitrary-precision `BigInt` numerators and denominators for every test's weighted catch score and compares `a_num * b_den` against `b_num * a_den` exactly, rendering six-decimal display strings only at formatting time.

## Why does the order of quarantine evaluation matter when two tests share a defect?

Suppose `test_epsilon` (`260 ms`, value `0.001923`) and `test_zeta` (`240 ms`, value `0.002083`) both catch defect `d6` and both fall below the `600 ms` budget cut line in `examples/records.json`. Greenharvest evaluates removals from lowest value upward. First, `test_epsilon` is quarantined safely because `test_zeta` still stands among the tests catching `d6`. Next, when `test_zeta` is evaluated, `test_epsilon` is already quarantined, making `test_zeta` the *last remaining* catcher of `d6`. Greenharvest therefore holds `test_zeta` (`disposition = "blocked"`) and keeps the faster of the two overlapping tests.

## Why do format names start with `suitediet-` while the catch table uses `greenharvest-`?

The repository was seeded under the working name `suitediet` before being renamed to `greenharvest`. Under the Gate Truth contract discipline, pinned wire identifiers (`suitediet-records/1`, `suitediet-quarantine/1`, `suitediet-report/1`, and `# suitediet diet report`) remain immutable so recorded conformance corpora and downstream consumers never break, while formats introduced after the rename (`greenharvest-catch-table/1`) carry the `greenharvest-` stem.

## How should I handle sub-millisecond unit tests that report `0 ms`?

`suitediet-records/1`, `greenharvest-catch-table/1`, and `--budget-ms` require strictly positive integers (`>= 1`) so value per unit time (`weighted_catches / runtime_ms`) is never division by zero. A test entry may carry the field `runtime_us`, a strictly positive whole number of microseconds, in place of `runtime_ms`, and the reading converts it to milliseconds by the ceiling, so a measurement of four hundred microseconds stands at `1` millisecond and no runtime is understated. Carry sub-millisecond measurements in `runtime_us` where the producer can emit the field. Where it cannot, clamp sub-millisecond measurements to `1` (`max(1, round(seconds * 1000))`) or scale all durations and `--budget-ms` to microseconds (`max(1, round(seconds * 1_000_000))`) consistently.

## How do I check that a restore matches the input record set?

Run `greenharvest restore` over the `remaining.json` and `quarantine.json` of a plan, then `diff` the restored file against the original records. On `examples/records.json` under a 600 millisecond budget, that `diff` prints nothing, and `greenharvest validate-restore` exits at 0. The artifacts of that run are the files in `examples/`.

