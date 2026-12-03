# Security Policy

## Supported Versions

Security fixes land on the latest `0.16.x` and subsequent `0.x` release line on `main`. Earlier tags do not receive backported patches.

## Security Model

Greenharvest makes zero network calls, spawns zero external processes, and deletes no files from disk. It reads local JSON and Markdown files supplied on the command line, enforces strict duplicate-JSON-key refusal and a `4000` nesting depth bound across its pure-Rust parser, compares value scores on exact arbitrary-precision rationals (`BigInt`), and routes every proposed suite removal through a reversible `greenharvest-quarantine/1` document while blocking any removal that would lose a uniquely caught defect. Never commit real test telemetry, internal repository paths, or private defect logs into test fixtures.

## Reporting a Vulnerability

Do not open a public issue for a suspected security vulnerability. Report vulnerabilities privately through [GitHub Security Advisories](https://github.com/david-engelmann/greenharvest/security/advisories/new) with synthetic inputs only, naming the affected version and the relevant section of `CONTRACT.md`. Every report receives an initial review within seven days, and confirmed fixes ship with a regression pin in the test suite before public disclosure.
