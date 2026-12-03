# Greenharvest Wire Formats

Greenharvest reads and writes four versioned JSON formats and one deterministic Markdown report format. Every JSON reader refuses duplicate object keys at any depth and enforces a `4000` nesting ceiling, and every JSON writer emits canonical sorted-key output with a trailing newline.

The record, quarantine, and Markdown report documents use the format identifiers `greenharvest-records/1`, `greenharvest-quarantine/1`, `greenharvest-report/1`, and the heading `# greenharvest diet report`. Those strings are the values the tool reads and writes today. The catch-table format uses `greenharvest-catch-table/1`.

## 1. `greenharvest-catch-table/1`

Defect-keyed input table accepted by `greenharvest ingest` and `greenharvest validate-ingest`.

```json
{
  "catches": [
    {
      "caught_by": ["test_alpha", "test_beta"],
      "defect": "d2"
    }
  ],
  "format": "greenharvest-catch-table/1",
  "suite": "synthetic-suite",
  "tests": [
    {"name": "test_alpha", "runtime_ms": 120},
    {"name": "test_beta", "runtime_ms": 300}
  ]
}
```

### Field Rules

- `format` must equal `"greenharvest-catch-table/1"`.
- `suite` must be a non-empty string, and all tables passed to a multi-shard `ingest` call must carry the exact same `suite`.
- `tests` lists distinct non-empty test `name` strings, each carrying exactly one runtime field, either strictly positive integer `runtime_ms` (`>= 1`) or strictly positive integer `runtime_us` (`>= 1`) in whole microseconds, and a test carrying both fields or neither refuses. A `runtime_us` value converts to milliseconds by the ceiling, `(runtime_us + 999) / 1000` in exact integer arithmetic, and the converted value is the test's runtime for every later standing. Across multiple shards, any shared test name must carry the exact same runtime, compared as converted values, so the two spellings of one runtime agree.
- `catches` lists distinct non-empty `defect` strings within a single table, where every entry in `caught_by` must name a test declared in the unioned `tests` set across the supplied tables.

## 2. `greenharvest-records/1`

Test-keyed suite record format consumed by `plan`, emitted as `remaining.json` by `plan` and `restored.json` by `restore`, and emitted by `ingest`.

```json
{
  "format": "greenharvest-records/1",
  "suite": "synthetic-suite",
  "tests": [
    {
      "caught": ["d1", "d2", "d3"],
      "name": "test_alpha",
      "runtime_ms": 120
    }
  ]
}
```

### Field Rules

- `format` must equal `"greenharvest-records/1"`.
- `suite` must be a non-empty string.
- `tests` contains test objects sorted canonically on emission, each with non-empty `name`, exactly one runtime field standing as either integer `runtime_ms >= 1` or integer `runtime_us >= 1` in whole microseconds and converting to milliseconds by the ceiling, and `caught` holding distinct non-empty defect identifier strings. A test carrying both runtime fields or neither refuses. Every document the tool writes carries `runtime_ms` alone, the microsecond spelling standing as an input spelling only. When passed to `plan`, `tests` must contain at least one test.

## 3. `greenharvest-quarantine/1`

Reversible quarantine manifest written to `quarantine.json` by `plan` and consumed by `restore` and `validate-quarantine`.

```json
{
  "format": "greenharvest-quarantine/1",
  "suite": "synthetic-suite",
  "tests": [
    {
      "caught": ["d6"],
      "name": "test_epsilon",
      "runtime_ms": 260
    },
    {
      "caught": [],
      "name": "test_eta",
      "runtime_ms": 90
    }
  ]
}
```

### Field Rules

- `format` must equal `"greenharvest-quarantine/1"`.
- `suite` names the suite string from `records.json`.
- `tests` preserves the complete `name`, `runtime_ms`, and `caught` record of every quarantined test so `restore` reproduces the pre-plan `greenharvest-records/1` record set in canonical written form (sorted keys, two-space indentation, and trailing newline).

## 4. `greenharvest-report/1`

Full machine-readable diet report written to `report.json` by `plan` and verified by `validate-report`, `validate-quarantine`, `validate-remaining`, and `validate-markdown`.

### Top-Level Fields

- `format` equals `"greenharvest-report/1"`.
- `suite` names the suite string from `records.json`.
- `budget_ms` holds the strictly positive integer budget (`>= 1`) passed via `--budget-ms`.
- `survivors` lists test names above the budget cut line in rank order, and `survivor_runtime_ms` holds their summed runtime (`<= budget_ms`).
- `below_the_line` lists test names below the budget cut line, partitioned into `quarantined` and `blocked`.
- `ranking` holds ranked entries ordered by descending exact rational value `weighted_catches / runtime_ms`, breaking ties by descending `weighted_catches`, then shorter `runtime_ms`, and then lexicographical `name`.
- `removal_packs` lists every test below the budget cut line in reverse rank order (lowest value evaluated first), carrying `disposition` (`"quarantine"` or `"blocked"`), `blocking_defects` (defects that would be lost), `overlap` (surviving catchers per defect), and `record`.
- `totals` records `defects_before`, `defects_after`, `defects_before_list`, `defects_after_list`, and `lost_defects` (`[]`, because Greenharvest blocks any removal that would lose a defect).

## 5. Deterministic Markdown Report (`report.md`)

Rendered alongside `report.json` under heading `# greenharvest diet report` with sections `## Ranking`, `## Removal packs`, and `## Totals`. Verified byte for byte against `report.json` via `greenharvest validate-markdown`.
