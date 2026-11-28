# Changelog

All notable changes to greenharvest are recorded in this file.

## 0.17.0 on 2026-11-28

- Run the full suite and gate on Linux, macOS, and Windows in hosted CI with clippy warnings denied, refresh the crate root rustdoc across all nine doors, and re-export the catch table readers and format names at the crate root.
- Refresh the published benchmark figures and binary footprint from a hosted ubuntu-latest run of `scripts/bench.py`.
- Ship the first binary-bearing GitHub release with per-target archives and `SHA256SUMS` so `install.sh`, `install.ps1`, and `cargo-binstall` install end to end.

- Align `Cargo.toml` package metadata (`version = "0.16.0"`, `rust-version = "1.65"`, `repository`, `homepage`, `documentation`, `readme`, `keywords`, `categories`, `binstall`) and `.crate` archive `exclude` rules.
- Add storefront installation, quickstart, and test-runner quarantine integration sections in `README.md`, full six-document mdBook handbook under `docs/` and `book/`, bespoke dark and light SVG architecture diagrams under `docs/media/`, rate-limit-safe checksum-verifying `install.sh`, `SECURITY.md`, `CONTRIBUTING.md`, `CITATION.cff`, `deny.toml`, `.editorconfig`, `.gitattributes`, GitHub issue templates, and `.github/workflows/{release.yml,docs.yml,clean-install.yml}`.

## 0.16.0 on 2026-11-27

- Complete 18 closed verification rounds covering `suitediet-records/1` ingestion, duplicate-JSON-key refusal, exact `BigInt` rational ranking, budget cut-line planning with unique-catch holdout protection, reversible `suitediet-quarantine/1` generation and restoration, `suitediet-report/1` JSON and Markdown rendering, sharded `greenharvest-catch-table/1` union ingestion, and nine CLI doors (`plan`, `restore`, `ingest`, and six cross-validation doors).
