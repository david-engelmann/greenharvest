# Greenharvest Operator Guide

Greenharvest is an offline, zero-dependency Rust CLI and library for evidence-backed test suite dieting. It reads measured per-test runtime and defect-catch evidence, ranks tests on exact rationals, proposes removals below a runtime budget, blocks any removal that would drop a caught defect, and emits a reversible quarantine manifest rather than deleting test files from your repository.

## Installation

### Build from Git with Cargo

Requires Rust `1.65` or newer.

```sh
cargo install --git https://github.com/david-engelmann/greenharvest --locked
```

### Prebuilt Release Archives

On Linux and macOS (`x86_64` and `aarch64`), install checksum-verified prebuilt archives via `install.sh` or download prebuilt archives via `cargo-binstall` once release assets are attached to a tag (`v0.16.0` and `v0.17.0` onward). Windows `x86_64` `.zip` archives are attached to GitHub Releases.

```sh
curl -fsSL https://raw.githubusercontent.com/david-engelmann/greenharvest/main/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
```

```sh
cargo binstall --git https://github.com/david-engelmann/greenharvest greenharvest
```

### Windows PowerShell, Completions, Manpage, and Container

On Windows `x86_64` (once `.zip` release archives are attached), run the SHA-256 verifying PowerShell installer, or build the non-root container image and install shell completions and the Unix manual page from a checkout.

```powershell
irm https://raw.githubusercontent.com/david-engelmann/greenharvest/main/install.ps1 | iex
```

```sh
# Shell completions (bash, zsh, fish, powershell) and Unix manpage
source completions/greenharvest.bash
cp completions/_greenharvest "${fpath[1]}/_greenharvest"  # zsh
cp completions/greenharvest.fish ~/.config/fish/completions/  # fish
# In PowerShell profile: . .\completions\greenharvest.ps1
install -d ~/.local/share/man/man1 && install -m 0644 man/greenharvest.1 ~/.local/share/man/man1/

# Multi-stage non-root container
docker build -t greenharvest .
docker run --rm -v "$PWD:/work:ro" greenharvest --help
```

## All Ten CLI Doors

Greenharvest exposes three primary operational doors (`ingest`, `plan`, and `restore`), six deterministic cross-validation doors for CI verification, and a tenth door, `completions`, which prints a shell completion script for one of bash, zsh, fish, or powershell.

```text
greenharvest ingest TABLE ... --out OUT
greenharvest plan RECORDS --budget-ms BUDGET --out-dir OUT_DIR
greenharvest restore REMAINING QUARANTINE --out OUT
greenharvest validate-ingest TABLE ... RECORDS
greenharvest validate-report RECORDS REPORT
greenharvest validate-quarantine REPORT QUARANTINE
greenharvest validate-remaining RECORDS REPORT REMAINING
greenharvest validate-markdown REPORT MARKDOWN
greenharvest validate-restore REMAINING QUARANTINE RESTORED
greenharvest completions SHELL
```

Every door exits `0` on success. Two policy switches answer at exit `1` so a calling pipeline can fail on the standing itself without reading the outputs. A `plan` run under `--strict-budget` exits `1` when the surviving and blocked runtime together exceed the budget, and an `ingest` run under `--fail-on-uncaught` exits `1` when a defect stands uncaught by every test. Every door exits `2` on usage refusal, malformed input, duplicate JSON keys, or validation mismatch.

## Step 1 Ingesting Defect Catch Tables

When mutation runs or `canaryfield` defect plantings execute across sharded CI jobs, each shard can record a defect-keyed table in format `greenharvest-catch-table/1`. Pass one or more shard files to `greenharvest ingest` to transpose and union them into a single `greenharvest-records/1` file.

```json
{
  "catches": [
    {
      "caught_by": ["test_alpha", "test_beta"],
      "defect": "seed-01"
    },
    {
      "caught_by": ["test_gamma"],
      "defect": "seed-02"
    },
    {
      "caught_by": [],
      "defect": "seed-03"
    }
  ],
  "format": "greenharvest-catch-table/1",
  "suite": "payments-unit",
  "tests": [
    {"name": "test_alpha", "runtime_ms": 120},
    {"name": "test_beta", "runtime_ms": 300},
    {"name": "test_gamma", "runtime_ms": 45}
  ]
}
```

```sh
greenharvest ingest shard-1.json shard-2.json --out records.json
greenharvest validate-ingest shard-1.json shard-2.json records.json
```

During multi-table union ingestion, all shards must name the same `suite`, any test appearing in multiple shards must carry an identical positive integer `runtime_ms`, and `ingest` prints one diagnostic line to standard output for each defect that no test in any shard caught (`uncaught defect 'seed-03'`). Pass `--fail-on-uncaught` to the `ingest` door to exit `1` whenever a defect stands uncaught by every test, so a pipeline can fail on that standing without reading the diagnostic lines itself.

### Converting Sub-Millisecond Runner Timings

Greenharvest requires each test's `runtime_ms` and `--budget-ms` to be strictly positive integers (`>= 1`). When converting `pytest --junitxml` or `cargo test` timing exports where fast unit tests report `0.0002s` or `0.0s`, clamp floored values with `max(1, round(seconds * 1000))` or express timings in microseconds (`max(1, round(seconds * 1_000_000))`) consistently across both `runtime_ms` and `--budget-ms`.

## Step 2 Planning a Suite Diet

Run `greenharvest plan` over `examples/records.json` with a `600` millisecond target budget.

```sh
greenharvest plan examples/records.json --budget-ms 600 --out-dir /tmp/gh-plan
```

The `plan` door writes four deterministic files inside `--out-dir`

- `report.json` in format `greenharvest-report/1` containing the full ranking, `survivors`, `below_the_line`, `quarantined`, `blocked`, `removal_packs`, and `totals`.
- `report.md` containing the human-readable Markdown diet table and per-test hold or quarantine explanations.
- `quarantine.json` in format `greenharvest-quarantine/1` carrying the complete `tests` array proposed for quarantine.
- `remaining.json` in format `greenharvest-records/1` carrying the surviving tests (including any test below the budget line that was held because removing it would lose a defect).

Two policy switches stand on the `plan` door. `--emit-quarantine-list PATH` writes the quarantined test names, one per line, to the path it names, after the four standing outputs stand written. `--strict-budget` exits `1` when the surviving and blocked runtime together exceed `--budget-ms`, so a pipeline can fail on that standing without reading the report itself.

Verify every emitted artifact in CI with the four plan validators.

```sh
greenharvest validate-report examples/records.json /tmp/gh-plan/report.json
greenharvest validate-quarantine /tmp/gh-plan/report.json /tmp/gh-plan/quarantine.json
greenharvest validate-remaining examples/records.json /tmp/gh-plan/report.json /tmp/gh-plan/remaining.json
greenharvest validate-markdown /tmp/gh-plan/report.json /tmp/gh-plan/report.md
```

## Step 3 Enforcing Quarantine Without Deleting Tests

Greenharvest never deletes test files. Instead, check `quarantine.json` into your repository (for example at `ci/quarantine.json`) so pull requests skip quarantined tests on the fast path while a nightly holdout job continues running them or `restore` brings them back instantly.

### Pytest Quarantine Hook (`conftest.py`)

When generating catch tables or `greenharvest-records/1` files from `pytest`, record each test's full `pytest` node ID (for example `tests/test_billing.py::test_invoice_rounding`) as its `name` so `quarantine.json` identifies every test uniquely across files. Then add a collection hook in `conftest.py` that matches `item.nodeid` against `ci/quarantine.json` (`tests` array) unless `RUN_QUARANTINED=1` is set, ensuring a retained test in another file that shares a bare function name is never skipped.

```python
import json
import os
import pathlib
import pytest

def pytest_collection_modifyitems(config, items):
    if os.environ.get("RUN_QUARANTINED") == "1":
        return
    qpath = pathlib.Path(__file__).resolve().parent / "ci" / "quarantine.json"
    if not qpath.is_file():
        return
    data = json.loads(qpath.read_text(encoding="utf-8"))
    quarantined = {entry["name"] for entry in data.get("tests", [])}
    keep, deselected = [], []
    for item in items:
        if item.nodeid in quarantined:
            deselected.append(item)
        else:
            keep.append(item)
    if deselected:
        config.hook.pytest_deselected(items=deselected)
        items[:] = keep
```

## Step 4 Lossless Restoration

To reverse a quarantine and reproduce the pre-diet `greenharvest-records/1` record set in canonical written form (sorted keys, two-space indentation, and trailing newline), run `greenharvest restore`, verify with `validate-restore`, and remove or empty `ci/quarantine.json` so pull-request runs immediately execute the restored tests again.

```sh
greenharvest restore /tmp/gh-plan/remaining.json /tmp/gh-plan/quarantine.json --out /tmp/gh-plan/restored.json
greenharvest validate-restore /tmp/gh-plan/remaining.json /tmp/gh-plan/quarantine.json /tmp/gh-plan/restored.json
cp /tmp/gh-plan/restored.json ci/records.json
rm -f ci/quarantine.json
```

Note that `validate-restore` requires at least one test across `remaining.json` and `quarantine.json` so non-empty suites round-trip cleanly.

The same restore path is exercised on the bundled fixture.

```
greenharvest plan examples/records.json --budget-ms 600 --out-dir /tmp/gh-plan
greenharvest restore /tmp/gh-plan/remaining.json /tmp/gh-plan/quarantine.json --out /tmp/gh-plan/restored.json
greenharvest validate-restore /tmp/gh-plan/remaining.json /tmp/gh-plan/quarantine.json /tmp/gh-plan/restored.json
diff examples/records.json /tmp/gh-plan/restored.json
```

The `diff` prints nothing. `validate-restore` exits at 0. The verbatim `report.md` from this run is `examples/report.md`. A walkthrough of the fixture is in `examples/README.md`.

## GitHub Actions CI Workflow

Verify committed diet plans and quarantine manifests automatically on every pull request.

```yaml
name: verify-suite-diet

on:
  pull_request:

permissions:
  contents: read

jobs:
  diet-audit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Install greenharvest
        run: cargo install --git https://github.com/david-engelmann/greenharvest --locked
      - name: Cross-validate committed suite diet artifacts
        run: |
          greenharvest validate-report examples/records.json examples/report.json
          greenharvest validate-quarantine examples/report.json examples/quarantine.json
          greenharvest validate-remaining examples/records.json examples/report.json examples/remaining.json
          greenharvest validate-markdown examples/report.json examples/report.md
```
