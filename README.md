<p align="center">
  <a href="https://github.com/david-engelmann/greenharvest">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/greenharvest-lockup-dark.svg">
      <img src="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/greenharvest-lockup-light.svg" alt="greenharvest" height="56">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/david-engelmann/greenharvest/blob/main/docs/GUIDE.md"><b>Operator Guide</b></a> |
  <a href="https://david-engelmann.github.io/greenharvest/">Published Docs</a> |
  <a href="https://github.com/david-engelmann/greenharvest/tree/main/examples">Examples</a> |
  <a href="https://github.com/david-engelmann/greenharvest/blob/main/docs/ARCHITECTURE.md">Architecture</a> |
  <a href="https://github.com/david-engelmann/greenharvest/blob/main/docs/FORMATS.md">Wire Formats</a> |
  <a href="https://github.com/david-engelmann/greenharvest/blob/main/docs/PERFORMANCE.md">Performance</a> |
  <a href="https://david-engelmann.github.io/greenharvest/api/greenharvest/index.html">Rust API</a> |
  <a href="https://github.com/david-engelmann/greenharvest/blob/main/docs/COMPARISON.md">Comparison</a> |
  <a href="https://github.com/david-engelmann/greenharvest/blob/main/docs/FAQ.md">FAQ</a> |
  <a href="https://github.com/david-engelmann/greenharvest/releases">Releases</a>
</p>

<p align="center">
  <a href="https://github.com/david-engelmann/greenharvest/actions/workflows/ci.yml"><img src="https://github.com/david-engelmann/greenharvest/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://david-engelmann.github.io/greenharvest/"><img src="https://img.shields.io/badge/docs-GitHub%20Pages-16a34a" alt="Published docs"></a>
  <a href="https://github.com/david-engelmann/greenharvest/blob/main/Cargo.toml"><img src="https://img.shields.io/badge/MSRV-1.65-informational" alt="MSRV 1.65"></a>
  <a href="https://github.com/david-engelmann/greenharvest/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>
</p>

# greenharvest

Suite dieting with a safety proof. Tests are ranked by measured value, a cut line is proposed, and every removal ships with its canary and mutation record, its overlap with surviving tests, and a reversible quarantine before deletion.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/terminal-showcase-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/terminal-showcase-light.svg" alt="greenharvest terminal showcase over synthetic examples" width="900">
  </picture>
</p>

## What this is

Suites grow in one direction forever, because deletion feels riskier than bloat and selection systems decide what runs without ever asking what deserves to exist. Greenharvest is the deletion half with holdout discipline. It ranks tests by measured value, proposes the cut line, and ships every removal with the evidence that the suite still catches what the removed test caught. Removals sit in quarantine before deletion, so the diet never produces a fast, green, blind suite by accident. The boundary with its siblings is one sentence. Ostensible asks whether a test can fail, greenharvest asks which tests earn their runtime.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/how-it-works-light.svg" alt="How greenharvest ranks tests and enforces holdout safety" width="900">
  </picture>
</p>

## Scope

| greenharvest does | greenharvest does not |
| --- | --- |
| Rank tests by weighted catches per millisecond, compared as exact rationals | Run your tests, plant defects, or generate mutants (it reads catch evidence from `canaryfield` or a mutation tool) |
| Propose a cut line at `--budget-ms` and hold any test whose removal would lose a caught defect | Edit, delete, or skip test files (your runner reads `quarantine.json` to skip quarantined tests) |
| Write `quarantine.json` and `remaining.json`, and rebuild the original record set with `restore` | Make network calls |
| Merge sharded catch tables with `ingest` and name every defect no test catches | Pick which tests run for a given diff, which is the job of test-impact selection |
| Check each output against its inputs with the `validate-*` commands | Price or rule on whole CI checks, which `catchledger` and `tameshi` do |

## Install

Install from source with Cargo (Rust `1.65` or newer), install checksum-verified prebuilt archives on Linux and macOS (`x86_64` and `aarch64`) via `install.sh`, or download prebuilt archives via `cargo-binstall` once release archives are attached (`v0.16.0` and `v0.17.0` onward, with Windows `.zip` archives on the [Releases](https://github.com/david-engelmann/greenharvest/releases) page). On Windows, install the zip archive with the checksum-verifying PowerShell installer at `install.ps1`.

```sh
cargo install --git https://github.com/david-engelmann/greenharvest --locked
```

```sh
curl -fsSL https://raw.githubusercontent.com/david-engelmann/greenharvest/main/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
cargo binstall --git https://github.com/david-engelmann/greenharvest greenharvest
```

```powershell
irm https://raw.githubusercontent.com/david-engelmann/greenharvest/main/install.ps1 | iex
```

## Quickstart

Run `greenharvest plan` over `examples/records.json` under a `600` millisecond target budget to emit `report.json`, `report.md`, `quarantine.json`, and `remaining.json`, then restore the pre-diet suite record set in canonical written form from `remaining.json` and `quarantine.json`.

```sh
git clone https://github.com/david-engelmann/greenharvest.git
cd greenharvest
greenharvest plan examples/records.json --budget-ms 600 --out-dir /tmp/gh-plan
cat /tmp/gh-plan/report.md
greenharvest restore /tmp/gh-plan/remaining.json /tmp/gh-plan/quarantine.json --out /tmp/gh-plan/restored.json
diff examples/records.json /tmp/gh-plan/restored.json
```

The final `diff` prints nothing, because the restored record set is byte-identical to the input. The report below is the verbatim `report.md` from this run.

```markdown
# greenharvest diet report

The suite synthetic-suite under a budget of 600 milliseconds. The survivors stand at 465 milliseconds of runtime.

## Ranking

| Rank | Test | Runtime ms | Weighted catches | Value | Catches | Unique catches |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | test_gamma | 45 | 1.000000 | 0.022222 | 1 | 1 |
| 2 | test_alpha | 120 | 2.000000 | 0.016667 | 3 | 1 |
| 3 | test_beta | 300 | 1.000000 | 0.003333 | 2 | 0 |
| 4 | test_zeta | 240 | 0.500000 | 0.002083 | 1 | 0 |
| 5 | test_delta | 500 | 1.000000 | 0.002000 | 1 | 1 |
| 6 | test_epsilon | 260 | 0.500000 | 0.001923 | 1 | 0 |
| 7 | test_eta | 90 | 0.000000 | 0.000000 | 0 | 0 |

## Removal packs

- test_eta is proposed for quarantine.
- test_epsilon is proposed for quarantine. Overlap with the tests still standing after the plan. d6 is also caught by test_zeta.
- test_delta is held in the suite. Its removal would lose d5. Overlap with the tests still standing after the plan. d5 is also caught by no other test still standing.
- test_zeta is held in the suite. Its removal would lose d6. Overlap with the tests still standing after the plan. d6 is also caught by no other test still standing.

## Totals

The suite catches 6 defects before the plan and 6 after the proposed removals.
The plan loses no defect.
```

When defect-catch evidence arrives from sharded mutation or `canaryfield` jobs, transpose and union those shards into `greenharvest-records/1` with `greenharvest ingest shard-1.json shard-2.json --out records.json`.

## Verification and Footprint

Run the full local gate from a clean checkout.

```sh
cargo test --locked
cargo fmt --check
cargo clippy --offline --all-targets
cargo package --locked
```

| Property | Value |
| --- | --- |
| External crate dependencies | `0` (`std` only) |
| Minimum Supported Rust Version | `1.65` |
| Release binary size (`x86_64-unknown-linux-gnu`) | `1008.1 KiB` |
| Ranking arithmetic | Arbitrary-precision `BigInt` rationals |
| Network calls or file deletions | `0` |

## The Gate Truth Suite

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/gate-truth-arc-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/greenharvest/main/docs/media/gate-truth-arc-light.svg" alt="Gate Truth verification suite architecture" width="900">
  </picture>
</p>

| Tool | Question answered | Primary evidence |
| --- | --- | --- |
| [stillgate](https://github.com/david-engelmann/stillgate) | Did the required check actually run? | Branch protection, workflow YAML, and job history |
| [finaltree](https://github.com/david-engelmann/finaltree) | What exact tree did the gate run on? | Working-tree SHA-256 fingerprint bound to stamped logs |
| [blindgate](https://github.com/david-engelmann/blindgate) | What files did the gate actually read? | Linux `strace` descriptor and path reconstruction |
| [hookdoctor](https://github.com/david-engelmann/hookdoctor) | Do hooks enforce their declared rules? | Hook definitions reconciled against execution denials |
| [ostensible](https://github.com/david-engelmann/ostensible) | Can the test actually fail? | Static tautology scan and `pytest` mutations |
| [canaryfield](https://github.com/david-engelmann/canaryfield) | Does the harness catch planted defects? | Seeded defect classes scored across real gates |
| [greenharvest](https://github.com/david-engelmann/greenharvest) | Which tests earn their CI runtime? | Exact rational value ranking and reversible quarantine |
| [catchledger](https://github.com/david-engelmann/catchledger) | What has each check caught, and at what cost? | Conservative post-block Git DAG attribution and USD cost |
| [tameshi](https://github.com/david-engelmann/tameshi) | Keep, demote, quarantine, or kill this check? | 30-defect and 14-day floor-gated unsigned ruling PRs |

## Documentation

| If you want to... | Read |
| --- | --- |
| Browse the searchable handbook with diagrams | [Published documentation](https://david-engelmann.github.io/greenharvest/) |
| Install, shard catch tables, and wire `quarantine.json` into runners | [Operator Guide](https://github.com/david-engelmann/greenharvest/blob/main/docs/GUIDE.md) |
| Understand exact `BigInt` rational ranking and holdout safety proofs | [Architecture](https://github.com/david-engelmann/greenharvest/blob/main/docs/ARCHITECTURE.md) |
| Integrate JSON or Markdown schemas into downstream tooling | [Wire Formats](https://github.com/david-engelmann/greenharvest/blob/main/docs/FORMATS.md) |
| Compare `greenharvest` against test-impact selection and coverage | [Comparison](https://github.com/david-engelmann/greenharvest/blob/main/docs/COMPARISON.md) and [FAQ](https://github.com/david-engelmann/greenharvest/blob/main/docs/FAQ.md) |
| Review threat boundaries, vulnerability reporting, and contribution gates | [Security Policy](https://github.com/david-engelmann/greenharvest/blob/main/SECURITY.md) and [Contributing](https://github.com/david-engelmann/greenharvest/blob/main/CONTRIBUTING.md) |

## Status

- Slice 2 is built and proven on synthetic targets only
- Slice 2 reads one measured record set per suite in the format greenharvest-records/1, holding each test's runtime in whole milliseconds and the defects it caught, and refuses a record set it cannot read exactly
- Slice 2 ranks tests by measured value under the stated rule, where a defect counts in full to its only catcher and divided among its catchers otherwise and value is weighted catches per millisecond compared as exact rationals
- Slice 2 draws the cut line at a runtime budget and ships a removal pack for every test below it, and a defect whose catchers would all be removed blocks the removal and is printed as the block, so the plan loses no catch
- Slice 2 moves every proposed removal into a quarantine record in the format greenharvest-quarantine/1 carrying the full records, deletes nothing, and restores the suite record exactly from the remaining records and the quarantine record
- Slice 2 is the Round 1 work increment and is built on a local branch, and the round closes only after audit and two-axis review and red team and owner approval
- Rust port slice 1 is built on a local branch and carries the records reading and the ranking and the plan and the quarantine and the restore and the report behind two doors, proven by recorded conformance drawn from the Python, and its audit and two axis review and red team stand landed with the fix pass their findings ordered
- Rust port slice 2 is built on a local branch and carries the Python command line whole in the binary, proven by a recorded command line battery drawn from the Python and by recorded conformance, and the Python package and its suite stand retired, and its audit and two axis review and red team stand landed with no findings at or above minor
- Slice 3 is the catch table front end the ground of the contract promised as later work, a third door named ingest reading a catch table in the format greenharvest-catch-table/1, the defect keyed reading of the same evidence, and writing the record set it transposes to in greenharvest-records/1, naming every defect no test caught
- Slice 4 is the catch table union, the ingest door reading one or more catch tables and writing the record set of their union, so a mutation run sharded across several tables ingests as the one body of evidence it is, with the suites of the tables agreeing, a test standing at one runtime across them, and a defect named uncaught only when no table's test caught it
- Seeded in October 2026. Part of the impatient programming portfolio, in the Gate Truth arc

## Licence

MIT. See LICENSE.
