//! The pins of slice 3, the catch table front end, over
//! synthetic tables the suite writes itself and over the
//! binary's ingest door.

use std::path::PathBuf;
use std::process::Command;

use greenharvest::bigint::BigInt;
use greenharvest::catchtable::{read_catch_table_text, read_catch_tables_text};
use greenharvest::ingest::{read_records_text, records_document};
use greenharvest::{build_plan, canonical_text, report_document};

fn binary() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_greenharvest"))
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Scratch {
        let path =
            std::env::temp_dir().join(format!("greenharvest-ingest-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("the scratch directory stands");
        Scratch(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const TABLE: &str = r#"{
  "format": "greenharvest-catch-table/1",
  "suite": "probe",
  "tests": [
    {"name": "alpha", "runtime_ms": 100},
    {"name": "beta", "runtime_ms": 50},
    {"name": "gamma", "runtime_ms": 10}
  ],
  "catches": [
    {"defect": "d1", "caught_by": ["alpha"]},
    {"defect": "d2", "caught_by": ["alpha", "beta"]}
  ]
}"#;

#[test]
fn test_ingest_transposes_a_catch_table_into_records() {
    let scratch = Scratch::new("transpose");
    let table_path = scratch.0.join("table.json");
    std::fs::write(&table_path, TABLE).expect("the table is written");
    let out_path = scratch.0.join("records.json");
    let output = Command::new(binary())
        .arg("ingest")
        .arg(&table_path)
        .arg("--out")
        .arg(&out_path)
        .output()
        .expect("the binary runs");
    assert!(output.status.success(), "the ingest door exits 0");
    assert!(
        output.stdout.is_empty(),
        "a table whose defects all stand caught prints nothing"
    );
    let written = std::fs::read_to_string(&out_path).expect("the record set is written");
    let expected = read_records_text(
        r#"{"format": "greenharvest-records/1", "suite": "probe", "tests": [
            {"name": "alpha", "runtime_ms": 100, "caught": ["d1", "d2"]},
            {"name": "beta", "runtime_ms": 50, "caught": ["d2"]},
            {"name": "gamma", "runtime_ms": 10, "caught": []}
        ]}"#,
    )
    .expect("the hand written record set reads");
    assert_eq!(written, canonical_text(&records_document(&expected)));
}

#[test]
fn test_a_defect_caught_by_no_test_is_named_and_stands_nowhere() {
    let table = read_catch_table_text(
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": [{"defect": "d9", "caught_by": []},
                        {"defect": "d1", "caught_by": ["alpha"]}]}"#,
    )
    .expect("the table reads");
    assert_eq!(table.uncaught, vec!["d9".to_string()]);
    assert!(
        table
            .record_set
            .tests
            .iter()
            .all(|test| !test.caught.contains(&"d9".to_string())),
        "the uncaught defect stands in no caught list"
    );
    // Through the door, the defect is named on standard output.
    let scratch = Scratch::new("uncaught");
    let table_path = scratch.0.join("table.json");
    std::fs::write(
        &table_path,
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": [{"defect": "d9", "caught_by": []}]}"#,
    )
    .expect("the table is written");
    let output = Command::new(binary())
        .arg("ingest")
        .arg(&table_path)
        .arg("--out")
        .arg(scratch.0.join("records.json"))
        .output()
        .expect("the binary runs");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).expect("the output is text"),
        "uncaught defect 'd9'\n"
    );
}

#[test]
fn test_a_catcher_naming_no_standing_test_is_refused() {
    let error = read_catch_table_text(
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": [{"defect": "d1", "caught_by": ["ghost"]}]}"#,
    )
    .expect_err("the unknown catcher refuses");
    assert_eq!(
        error.to_string(),
        "the defect d1 is recorded as caught by the test ghost, which the catch table does not carry"
    );
}

#[test]
fn test_a_defect_standing_twice_in_the_table_is_refused() {
    let error = read_catch_table_text(
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": [{"defect": "d1", "caught_by": ["alpha"]},
                        {"defect": "d1", "caught_by": []}]}"#,
    )
    .expect_err("the repeated defect refuses");
    assert_eq!(
        error.to_string(),
        "the catch table lists the defect d1 twice"
    );
}

#[test]
fn test_a_test_standing_twice_in_the_table_is_refused() {
    let error = read_catch_table_text(
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100},
                      {"name": "alpha", "runtime_ms": 90}],
            "catches": []}"#,
    )
    .expect_err("the repeated test refuses");
    assert_eq!(
        error.to_string(),
        "the catch table lists the test name alpha twice"
    );
}

#[test]
fn test_a_catcher_repeated_in_one_row_is_refused() {
    let error = read_catch_table_text(
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": [{"defect": "d1", "caught_by": ["alpha", "alpha"]}]}"#,
    )
    .expect_err("the repeated catcher refuses");
    assert_eq!(
        error.to_string(),
        "the defect d1 names the test alpha more than once as a catcher"
    );
}

#[test]
fn test_the_ingested_records_plan_like_any_other() {
    let table = read_catch_table_text(TABLE).expect("the table reads");
    let direct = read_records_text(
        r#"{"format": "greenharvest-records/1", "suite": "probe", "tests": [
            {"name": "alpha", "runtime_ms": 100, "caught": ["d1", "d2"]},
            {"name": "beta", "runtime_ms": 50, "caught": ["d2"]},
            {"name": "gamma", "runtime_ms": 10, "caught": []}
        ]}"#,
    )
    .expect("the record set reads");
    assert_eq!(table.record_set, direct);
    let budget = BigInt::from_i64(120);
    let from_table = build_plan(&table.record_set, &budget).expect("the plan builds");
    let from_direct = build_plan(&direct, &budget).expect("the plan builds");
    assert_eq!(
        canonical_text(&report_document(&from_table)),
        canonical_text(&report_document(&from_direct))
    );
}

#[test]
fn test_a_table_with_a_wrong_format_name_is_refused() {
    let error = read_catch_table_text(
        r#"{"format": "greenharvest-records/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": []}"#,
    )
    .expect_err("the wrong format name refuses");
    assert!(
        error
            .to_string()
            .contains("rather than 'greenharvest-catch-table/1'"),
        "the refusal names the standing format, {error}"
    );
}

#[test]
fn test_an_unknown_field_in_the_table_is_refused() {
    let error = read_catch_table_text(
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe", "extra": 1,
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": []}"#,
    )
    .expect_err("the unknown field refuses");
    assert!(
        error.to_string().contains("carries fields"),
        "the refusal is the exactness wording, {error}"
    );
    let in_entry = read_catch_table_text(
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100, "caught": []}],
            "catches": []}"#,
    )
    .expect_err("the unknown entry field refuses");
    assert!(in_entry.to_string().contains("carries fields"));
}

const SHARD_A: &str = r#"{
  "format": "greenharvest-catch-table/1",
  "suite": "probe",
  "tests": [
    {"name": "alpha", "runtime_ms": 100},
    {"name": "beta", "runtime_ms": 50},
    {"name": "gamma", "runtime_ms": 10}
  ],
  "catches": [
    {"defect": "d1", "caught_by": ["alpha"]},
    {"defect": "d2", "caught_by": ["alpha", "beta"]}
  ]
}"#;

const SHARD_B: &str = r#"{
  "format": "greenharvest-catch-table/1",
  "suite": "probe",
  "tests": [
    {"name": "alpha", "runtime_ms": 100},
    {"name": "beta", "runtime_ms": 50},
    {"name": "delta", "runtime_ms": 25}
  ],
  "catches": [
    {"defect": "d3", "caught_by": ["delta"]},
    {"defect": "d4", "caught_by": []}
  ]
}"#;

#[test]
fn test_ingest_unions_two_catch_tables_into_one_record_set() {
    let scratch = Scratch::new("union");
    let shard_a = scratch.0.join("shard-a.json");
    std::fs::write(&shard_a, SHARD_A).expect("the first shard is written");
    let shard_b = scratch.0.join("shard-b.json");
    std::fs::write(&shard_b, SHARD_B).expect("the second shard is written");
    let out_path = scratch.0.join("records.json");
    let output = Command::new(binary())
        .arg("ingest")
        .arg(&shard_a)
        .arg(&shard_b)
        .arg("--out")
        .arg(&out_path)
        .output()
        .expect("the binary runs");
    assert!(output.status.success(), "the ingest door exits 0");
    assert_eq!(
        String::from_utf8(output.stdout).expect("the output is text"),
        "uncaught defect 'd4'\n"
    );
    let written = std::fs::read_to_string(&out_path).expect("the record set is written");
    let expected = read_records_text(
        r#"{"format": "greenharvest-records/1", "suite": "probe", "tests": [
            {"name": "alpha", "runtime_ms": 100, "caught": ["d1", "d2"]},
            {"name": "beta", "runtime_ms": 50, "caught": ["d2"]},
            {"name": "delta", "runtime_ms": 25, "caught": ["d3"]},
            {"name": "gamma", "runtime_ms": 10, "caught": []}
        ]}"#,
    )
    .expect("the hand written record set reads");
    assert_eq!(written, canonical_text(&records_document(&expected)));
}

#[test]
fn test_a_defect_caught_in_one_table_stands_caught_in_the_union() {
    let table = read_catch_tables_text(&[
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": [{"defect": "d5", "caught_by": []}]}"#,
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100},
                      {"name": "beta", "runtime_ms": 50}],
            "catches": [{"defect": "d5", "caught_by": ["beta"]}]}"#,
    ])
    .expect("the union reads");
    assert!(
        table.uncaught.is_empty(),
        "a defect caught in one table prints no uncaught line for the union"
    );
    let beta = table
        .record_set
        .record_named("beta")
        .expect("beta stands in the union");
    assert_eq!(beta.caught, vec!["d5".to_string()]);
}

#[test]
fn test_a_defect_caught_in_no_table_is_named_once_for_the_union() {
    let table = read_catch_tables_text(&[
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": [{"defect": "d9", "caught_by": []}]}"#,
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": [{"defect": "d9", "caught_by": []}]}"#,
    ])
    .expect("the union reads");
    assert_eq!(table.uncaught, vec!["d9".to_string()]);
    let scratch = Scratch::new("union-uncaught");
    let shard_a = scratch.0.join("shard-a.json");
    std::fs::write(
        &shard_a,
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": [{"defect": "d9", "caught_by": []}]}"#,
    )
    .expect("the first shard is written");
    let shard_b = scratch.0.join("shard-b.json");
    std::fs::write(
        &shard_b,
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": [{"defect": "d9", "caught_by": []}]}"#,
    )
    .expect("the second shard is written");
    let output = Command::new(binary())
        .arg("ingest")
        .arg(&shard_a)
        .arg(&shard_b)
        .arg("--out")
        .arg(scratch.0.join("records.json"))
        .output()
        .expect("the binary runs");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).expect("the output is text"),
        "uncaught defect 'd9'\n",
        "the defect prints once for the union, not once per table"
    );
}

#[test]
fn test_tables_disagreeing_on_the_suite_are_refused() {
    let error = read_catch_tables_text(&[
        r#"{"format": "greenharvest-catch-table/1", "suite": "checkout",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": []}"#,
        r#"{"format": "greenharvest-catch-table/1", "suite": "billing",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": []}"#,
    ])
    .expect_err("the suite disagreement refuses");
    assert_eq!(
        error.to_string(),
        "the catch tables do not agree on the suite, 'checkout' against 'billing'"
    );
}

#[test]
fn test_a_test_at_two_runtimes_across_tables_is_refused() {
    let error = read_catch_tables_text(&[
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": []}"#,
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 90}],
            "catches": []}"#,
    ])
    .expect_err("the two runtimes refuse");
    assert_eq!(
        error.to_string(),
        "the test alpha stands at two runtimes across the catch tables, 100 and 90"
    );
}

#[test]
fn test_a_catcher_standing_in_another_table_stands() {
    let table = read_catch_tables_text(&[
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": [{"defect": "d1", "caught_by": ["beta"]}]}"#,
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "beta", "runtime_ms": 50}],
            "catches": []}"#,
    ])
    .expect("the union reads");
    let beta = table
        .record_set
        .record_named("beta")
        .expect("beta stands in the union");
    assert_eq!(beta.caught, vec!["d1".to_string()]);
}

#[test]
fn test_a_catcher_standing_in_no_table_is_refused_for_the_union() {
    let error = read_catch_tables_text(&[
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 100}],
            "catches": [{"defect": "d1", "caught_by": ["ghost"]}]}"#,
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "beta", "runtime_ms": 50}],
            "catches": []}"#,
    ])
    .expect_err("the unknown catcher refuses");
    assert_eq!(
        error.to_string(),
        "the defect d1 is recorded as caught by the test ghost, which the catch table does not carry"
    );
}

#[test]
fn test_the_union_plans_like_any_other_record_set() {
    let table = read_catch_tables_text(&[SHARD_A, SHARD_B]).expect("the union reads");
    let direct = read_records_text(
        r#"{"format": "greenharvest-records/1", "suite": "probe", "tests": [
            {"name": "alpha", "runtime_ms": 100, "caught": ["d1", "d2"]},
            {"name": "beta", "runtime_ms": 50, "caught": ["d2"]},
            {"name": "delta", "runtime_ms": 25, "caught": ["d3"]},
            {"name": "gamma", "runtime_ms": 10, "caught": []}
        ]}"#,
    )
    .expect("the record set reads");
    assert_eq!(table.record_set, direct);
    let budget = BigInt::from_i64(120);
    let from_union = build_plan(&table.record_set, &budget).expect("the plan builds");
    let from_direct = build_plan(&direct, &budget).expect("the plan builds");
    assert_eq!(
        canonical_text(&report_document(&from_union)),
        canonical_text(&report_document(&from_direct))
    );
}

#[test]
fn test_a_records_runtime_in_microseconds_reads_at_the_ceiling() {
    let set = read_records_text(
        r#"{"format": "greenharvest-records/1", "suite": "probe", "tests": [
            {"name": "alpha", "runtime_us": 400, "caught": ["d1"]},
            {"name": "beta", "runtime_us": 1000, "caught": []},
            {"name": "gamma", "runtime_us": 1001, "caught": []},
            {"name": "delta", "runtime_us": 2500, "caught": []}
        ]}"#,
    )
    .expect("the microsecond readings stand");
    let runtimes: Vec<String> = set
        .tests
        .iter()
        .map(|test| test.runtime_ms.to_decimal_string())
        .collect();
    assert_eq!(runtimes, vec!["1", "1", "3", "2"]);
}

#[test]
fn test_a_catch_table_runtime_in_microseconds_reads_at_the_ceiling() {
    let table = read_catch_table_text(
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_us": 400},
                      {"name": "beta", "runtime_us": 1500}],
            "catches": [{"defect": "d1", "caught_by": ["alpha"]}]}"#,
    )
    .expect("the microsecond table reads");
    let runtimes: Vec<String> = table
        .record_set
        .tests
        .iter()
        .map(|test| test.runtime_ms.to_decimal_string())
        .collect();
    assert_eq!(runtimes, vec!["1", "2"]);
}

#[test]
fn test_a_microsecond_runtime_of_zero_refuses() {
    let error = read_records_text(
        r#"{"format": "greenharvest-records/1", "suite": "probe", "tests": [
            {"name": "alpha", "runtime_us": 0, "caught": []}
        ]}"#,
    )
    .expect_err("the zero microsecond runtime refuses");
    assert_eq!(
        error.to_string(),
        "the test alpha carries a runtime that is not a positive whole number of microseconds"
    );
}

#[test]
fn test_a_microsecond_runtime_that_is_not_a_whole_number_refuses() {
    let error = read_records_text(
        r#"{"format": "greenharvest-records/1", "suite": "probe", "tests": [
            {"name": "alpha", "runtime_us": 1.5, "caught": []}
        ]}"#,
    )
    .expect_err("the fractional microsecond runtime refuses");
    assert_eq!(
        error.to_string(),
        "the test alpha carries a runtime that is not a positive whole number of microseconds"
    );
}

#[test]
fn test_a_test_carrying_both_runtime_fields_refuses() {
    let error = read_records_text(
        r#"{"format": "greenharvest-records/1", "suite": "probe", "tests": [
            {"name": "alpha", "runtime_ms": 2, "runtime_us": 1500, "caught": []}
        ]}"#,
    )
    .expect_err("the two runtime fields refuse");
    assert_eq!(
        error.to_string(),
        "a test record in the records document carries fields ['caught', 'name', 'runtime_ms', 'runtime_us'] rather than ['caught', 'name', 'runtime_ms'] or ['caught', 'name', 'runtime_us']"
    );
}

#[test]
fn test_a_mixed_document_reads_both_runtime_spellings() {
    let set = read_records_text(
        r#"{"format": "greenharvest-records/1", "suite": "probe", "tests": [
            {"name": "alpha", "runtime_ms": 7, "caught": []},
            {"name": "beta", "runtime_us": 2500, "caught": []}
        ]}"#,
    )
    .expect("the mixed document reads");
    let runtimes: Vec<String> = set
        .tests
        .iter()
        .map(|test| test.runtime_ms.to_decimal_string())
        .collect();
    assert_eq!(runtimes, vec!["7", "3"]);
}

#[test]
fn test_the_converted_runtime_flows_into_the_plan() {
    let set = read_records_text(
        r#"{"format": "greenharvest-records/1", "suite": "probe", "tests": [
            {"name": "alpha", "runtime_us": 1500, "caught": ["d1"]}
        ]}"#,
    )
    .expect("the microsecond reading stands");
    let tight = build_plan(&set, &BigInt::from_i64(1)).expect("the tight plan builds");
    assert!(
        tight.survivors.is_empty(),
        "the converted two milliseconds exceed a budget of one"
    );
    let fitting = build_plan(&set, &BigInt::from_i64(2)).expect("the fitting plan builds");
    assert_eq!(fitting.survivor_runtime_ms.to_decimal_string(), "2");
}

#[test]
fn test_a_microsecond_catch_table_merges_at_the_converted_runtime() {
    let merged = read_catch_tables_text(&[
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 2}],
            "catches": []}"#,
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_us": 1500}],
            "catches": []}"#,
    ])
    .expect("the converted standings agree");
    assert_eq!(
        merged.record_set.tests[0].runtime_ms.to_decimal_string(),
        "2",
        "the merged test stands at the converted runtime"
    );
    let error = read_catch_tables_text(&[
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_ms": 2}],
            "catches": []}"#,
        r#"{"format": "greenharvest-catch-table/1", "suite": "probe",
            "tests": [{"name": "alpha", "runtime_us": 2500}],
            "catches": []}"#,
    ])
    .expect_err("the converted disagreement refuses");
    assert_eq!(
        error.to_string(),
        "the test alpha stands at two runtimes across the catch tables, 2 and 3"
    );
}

#[test]
fn test_the_records_written_from_a_microsecond_reading_carry_milliseconds_alone() {
    let set = read_records_text(
        r#"{"format": "greenharvest-records/1", "suite": "probe", "tests": [
            {"name": "alpha", "runtime_us": 400, "caught": ["d1"]}
        ]}"#,
    )
    .expect("the microsecond reading stands");
    let written = canonical_text(&records_document(&set));
    assert!(
        !written.contains("runtime_us"),
        "no written document carries the microsecond field"
    );
    let reread = read_records_text(&written).expect("the written document reads back");
    assert_eq!(reread.tests[0].runtime_ms.to_decimal_string(), "1");
}
