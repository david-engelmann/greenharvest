//! Cross-platform portability and crate-root API surface pins.

use std::path::PathBuf;
use std::process::Command;

use greenharvest::{
    read_catch_table, read_catch_table_text, read_catch_tables, read_catch_tables_text, CatchTable,
    CATCH_TABLE_FORMAT, QUARANTINE_FORMAT, RECORDS_FORMAT, REPORT_FORMAT,
};

fn scratch_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "greenharvest-portability-{}-{tag}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the scratch directory stands");
    dir
}

#[test]
fn crate_root_reexports_round_trip() {
    assert_eq!(CATCH_TABLE_FORMAT, "greenharvest-catch-table/1");
    assert_eq!(RECORDS_FORMAT, "greenharvest-records/1");
    assert_eq!(QUARANTINE_FORMAT, "greenharvest-quarantine/1");
    assert_eq!(REPORT_FORMAT, "greenharvest-report/1");

    let table_a = "{\"format\": \"greenharvest-catch-table/1\", \"suite\": \"demo\", \
        \"tests\": [{\"name\": \"t1\", \"runtime_ms\": 5}], \
        \"catches\": [{\"defect\": \"d1\", \"caught_by\": [\"t1\"]}, \
        {\"defect\": \"d_none\", \"caught_by\": []}]}\n";
    let table_b = "{\"format\": \"greenharvest-catch-table/1\", \"suite\": \"demo\", \
        \"tests\": [{\"name\": \"t2\", \"runtime_ms\": 8}], \
        \"catches\": [{\"defect\": \"d2\", \"caught_by\": [\"t2\"]}]}\n";

    let single: CatchTable = read_catch_table_text(table_a).expect("single table parses");
    assert_eq!(single.uncaught, vec!["d_none".to_string()]);
    assert_eq!(single.record_set.tests.len(), 1);

    let merged: CatchTable =
        read_catch_tables_text(&[table_a, table_b]).expect("table union parses");
    assert_eq!(merged.record_set.tests.len(), 2);

    let dir = scratch_dir("reexports");
    let path_a = dir.join("a.json");
    let path_b = dir.join("b.json");
    std::fs::write(&path_a, table_a).expect("table a writes");
    std::fs::write(&path_b, table_b).expect("table b writes");
    let from_disk = read_catch_table(&path_a).expect("single disk table reads");
    assert_eq!(from_disk.record_set, single.record_set);
    let union_disk = read_catch_tables(&[path_a, path_b]).expect("disk union reads");
    assert_eq!(union_disk.record_set, merged.record_set);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn plan_trims_trailing_backslash_in_out_dir_refusal() {
    let dir = scratch_dir("backslash-trim");
    let records = dir.join("records.json");
    std::fs::write(
        &records,
        "{\"format\": \"greenharvest-records/1\", \"suite\": \"s\", \
         \"tests\": [{\"name\": \"t1\", \"runtime_ms\": 10, \"caught\": [\"d1\"]}]}\n",
    )
    .expect("records write");
    // Pre-create out/report.json as a directory on Unix, or block out\\ on Windows via a file.
    #[cfg(windows)]
    {
        let out_dir = dir.join("out");
        std::fs::create_dir_all(out_dir.join("report.json")).expect("blocking directory stands");
        let output = Command::new(env!("CARGO_BIN_EXE_greenharvest"))
            .args([
                "plan",
                "records.json",
                "--budget-ms",
                "10",
                "--out-dir",
                "out\\",
            ])
            .current_dir(&dir)
            .output()
            .expect("greenharvest runs");
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            "error: the output at out/report.json cannot be written\n"
        );
    }
    #[cfg(not(windows))]
    {
        // On POSIX, "out\\" names a literal directory ending in backslash; preserve that literal
        // backslash in the diagnostic while trimming a trailing forward slash on "out/".
        let out_backslash = dir.join("out\\");
        std::fs::create_dir_all(out_backslash.join("report.json"))
            .expect("blocking directory stands");
        let output = Command::new(env!("CARGO_BIN_EXE_greenharvest"))
            .args([
                "plan",
                "records.json",
                "--budget-ms",
                "10",
                "--out-dir",
                "out\\",
            ])
            .current_dir(&dir)
            .output()
            .expect("greenharvest runs");
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            "error: the output at out\\/report.json cannot be written\n"
        );

        let out_slash = dir.join("out");
        std::fs::create_dir_all(out_slash.join("report.json")).expect("blocking directory stands");
        let slash_output = Command::new(env!("CARGO_BIN_EXE_greenharvest"))
            .args([
                "plan",
                "records.json",
                "--budget-ms",
                "10",
                "--out-dir",
                "out/",
            ])
            .current_dir(&dir)
            .output()
            .expect("greenharvest runs");
        assert_eq!(slash_output.status.code(), Some(2));
        assert_eq!(
            String::from_utf8_lossy(&slash_output.stderr),
            "error: the output at out/report.json cannot be written\n"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
