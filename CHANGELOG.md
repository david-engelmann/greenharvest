# Changelog

All notable changes to greenharvest are recorded in this file.

## 0.26.0 on 2026-12-02

- Complete slice 26, the operator prose brought current with the binary and the shipped image exercised in CI. The guide counts ten doors and names the policy switches and the three exit standings, the formats document and the FAQ name the microsecond runtime field, and a docker job builds the committed Dockerfile and runs a door from the built image.

## 0.25.0 on 2026-12-01

- Complete slice 25, cargo deny standing in CI against the deny.toml policy, and the PowerShell installer named in the README Install section.

## 0.24.0 on 2026-12-01

- The man page and the citation file stand current with the crate. The man page names all ten doors in its synopsis, describes each door under its own command with the flags its help names, and names both exit 1 conditions, and the citation file carries the crate version and the release date. Eight pins in the command line suite hold both surfaces against the binary's own help output, so drift in either surface breaks the gate loudly.

## 0.23.0 on 2026-11-30

- Regenerate the four committed completion scripts under completions/ so they stand byte identical to the scripts the completions door prints, and pin the identity in the CLI suite so a spec change or a hand edit breaks the gate until the copies are regenerated.

## 0.22.0 on 2026-11-30

- Align the crate version with the release line and complete the changelog with the entries for the four releases since the handover, and state the closure discipline that moves the crate version and the changelog entry in the same commit as the README count from this release on.

## 0.21.0 on 2026-11-29

- Add the completions door, the tenth door, printing deterministic shell completion scripts for bash, zsh, fish, and powershell, generated from the tool's own spec tables so the scripts and the parsers cannot drift apart.

## 0.20.0 on 2026-11-29

- Read sub-millisecond runtimes from a runtime_us field standing beside runtime_ms, converting to milliseconds by the ceiling so no runtime is ever understated, with fractional runtime spellings refused as a format matter.

## 0.19.0 on 2026-11-29

- Add the version answer at every door and the described help, and the policy flags, the quarantine list emission for runner scripts, the strict budget exit, and the fail on uncaught exit.

## 0.18.0 on 2026-11-28

- Teach validate-restore to read an empty restored record set, so every file the restore door writes passes the validation door, and check the binary's writings to standard output, so a run whose output cannot be written no longer reports success with its answer lost.

## 0.17.0 on 2026-11-28

- Run the full suite and gate on Linux, macOS, and Windows in hosted CI with clippy warnings denied, refresh the crate root rustdoc across all nine doors, and re-export the catch table readers and format names at the crate root.
- Refresh the published benchmark figures and binary footprint from a hosted ubuntu-latest run of `scripts/bench.py`.
- Ship the first binary-bearing GitHub release with per-target archives and `SHA256SUMS` so `install.sh`, `install.ps1`, and `cargo-binstall` install end to end.

- Align `Cargo.toml` package metadata (`version = "0.16.0"`, `rust-version = "1.65"`, `repository`, `homepage`, `documentation`, `readme`, `keywords`, `categories`, `binstall`) and `.crate` archive `exclude` rules.
- Add storefront installation, quickstart, and test-runner quarantine integration sections in `README.md`, full six-document mdBook handbook under `docs/` and `book/`, bespoke dark and light SVG architecture diagrams under `docs/media/`, rate-limit-safe checksum-verifying `install.sh`, `SECURITY.md`, `CONTRIBUTING.md`, `CITATION.cff`, `deny.toml`, `.editorconfig`, `.gitattributes`, GitHub issue templates, and `.github/workflows/{release.yml,docs.yml,clean-install.yml}`.

## 0.16.0 on 2026-11-27

- Complete 18 closed verification rounds covering `suitediet-records/1` ingestion, duplicate-JSON-key refusal, exact `BigInt` rational ranking, budget cut-line planning with unique-catch holdout protection, reversible `suitediet-quarantine/1` generation and restoration, `suitediet-report/1` JSON and Markdown rendering, sharded `greenharvest-catch-table/1` union ingestion, and nine CLI doors (`plan`, `restore`, `ingest`, and six cross-validation doors).
