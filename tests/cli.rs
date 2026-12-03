//! Recorded conformance for the command line, the closing
//! slice's battery.
//!
//! Every case in tests/conformance/cli_cases.json was recorded
//! from the landed Python command line run as a black box, and
//! the boundary cases carry the port's stated answer where the
//! Python crashes or where a stated limit of the port spells a
//! message differently, each marked in the recording with the
//! Python outcome standing beside it. The recordings are
//! generated and never hand edited. The census of every
//! section is asserted here as well as carried in the
//! recording, so a regenerated recording that quietly drops a
//! case fails the suite.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use greenharvest::jsonvalue::{parse_json, JsonValue};

const TOTAL_CASES: usize = 99;
const BOUNDARY_CASES: usize = 8;

fn expected_sections() -> Vec<(&'static str, usize)> {
    vec![
        ("behaviours", 9),
        ("arguments", 56),
        ("refusals", 20),
        ("limits", 14),
    ]
}

const USAGE_TOP: &str =
    "usage: greenharvest {plan,restore,ingest,validate-report,validate-quarantine,validate-ingest,validate-restore,validate-remaining,validate-markdown,completions} ...\n";
const USAGE_PLAN: &str = "usage: greenharvest plan RECORDS --budget-ms BUDGET --out-dir OUT_DIR\n";
const USAGE_RESTORE: &str = "usage: greenharvest restore REMAINING QUARANTINE --out OUT\n";

fn usage_line(marker: &str) -> &'static str {
    match marker {
        "top" => USAGE_TOP,
        "plan" => USAGE_PLAN,
        "restore" => USAGE_RESTORE,
        _ => panic!("a usage marker names a parser, not {marker}"),
    }
}

const HELP_TOP: &str = "usage: greenharvest {plan,restore,ingest,validate-report,validate-quarantine,validate-ingest,validate-restore,validate-remaining,validate-markdown,completions} ...\nplan  plan removals under a runtime budget and write the report, the quarantine, and the remaining records\nrestore  rebuild the whole record set from the remaining records and the quarantine record\ningest  merge catch tables into a record set and name the defects no test catches\nvalidate-report  check a report against the records it was planned from\nvalidate-quarantine  check a quarantine record against the report that cleared it\nvalidate-ingest  check catch tables against the records they merge into\nvalidate-restore  check a restored record set against the remaining records and the quarantine record\nvalidate-remaining  check a remaining record set against the records and the report\nvalidate-markdown  check a markdown report against the report document it renders\ncompletions  print a shell completion script for one of bash, zsh, fish, or powershell\n-V, --version  print the version\n-h, --help  print this help\n";
const HELP_PLAN: &str = "usage: greenharvest plan RECORDS --budget-ms BUDGET --out-dir OUT_DIR\nplan removals under a runtime budget and write the report, the quarantine, and the remaining records\n--budget-ms BUDGET  the runtime budget in whole milliseconds\n--out-dir OUT_DIR  the directory the outputs are written to\n--emit-quarantine-list PATH  write the quarantined test names, one per line, to the path\n--strict-budget  exit 1 when the surviving and blocked runtime together exceed the budget\n-V, --version  print the version\n-h, --help  print this help\n";
const HELP_RESTORE: &str = "usage: greenharvest restore REMAINING QUARANTINE --out OUT\nrebuild the whole record set from the remaining records and the quarantine record\n--out OUT  the file the restored record set is written to\n-V, --version  print the version\n-h, --help  print this help\n";

fn help_line(marker: &str) -> &'static str {
    match marker {
        "top" => HELP_TOP,
        "plan" => HELP_PLAN,
        "restore" => HELP_RESTORE,
        _ => panic!("a usage marker names a parser, not {marker}"),
    }
}

fn binary() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_greenharvest"))
}

/// A scratch directory carrying the process id in its name,
/// removed when the guard drops.
struct Scratch {
    root: PathBuf,
}

impl Scratch {
    fn new(tag: &str) -> Scratch {
        let root =
            std::env::temp_dir().join(format!("greenharvest-cli-{}-{}", std::process::id(), tag));
        if root.exists() {
            std::fs::remove_dir_all(&root).expect("a stale scratch dir clears");
        }
        std::fs::create_dir_all(&root).expect("a scratch dir is created");
        Scratch { root }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn load() -> JsonValue {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/conformance/cli_cases.json");
    let text = std::fs::read_to_string(&path).expect("the recordings stand on disk");
    parse_json(&text).expect("the recordings parse")
}

fn field<'a>(value: &'a JsonValue, name: &str) -> &'a JsonValue {
    value
        .get(name)
        .unwrap_or_else(|| panic!("a case carries the field {name}"))
}

fn field_text<'a>(value: &'a JsonValue, name: &str) -> &'a str {
    field(value, name)
        .as_text()
        .unwrap_or_else(|| panic!("the field {name} stands as text"))
}

fn base64_decode(text: &str) -> Vec<u8> {
    fn value(byte: u8) -> Option<u8> {
        match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let mut out = Vec::new();
    let mut buffer: u32 = 0;
    let mut held = 0;
    for byte in text.bytes() {
        if byte == b'=' {
            break;
        }
        let digit = value(byte).expect("a recorded word is base64");
        buffer = (buffer << 6) | digit as u32;
        held += 6;
        if held >= 8 {
            held -= 8;
            out.push((buffer >> held) as u8);
        }
    }
    out
}

/// The bytes of one recorded argument word, a text standing as
/// itself and a byte word standing in base64.
fn word_bytes(value: &JsonValue) -> Vec<u8> {
    match value {
        JsonValue::Text(text) => text.clone().into_bytes(),
        JsonValue::Object(_) => base64_decode(field_text(value, "b64")),
        _ => panic!("an argument word stands as text or bytes"),
    }
}

fn os_word(bytes: &[u8]) -> OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(bytes.to_vec())
    }
    #[cfg(not(unix))]
    {
        OsString::from(String::from_utf8_lossy(bytes).into_owned())
    }
}

/// The files standing under a directory, as relative paths to
/// their bytes, with a directory standing as its path and a
/// trailing slash over empty bytes.
fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
            .expect("a case dir reads")
            .map(|entry| entry.expect("a case entry reads").path())
            .collect();
        entries.sort();
        for entry in entries {
            // Normalize Windows path separators to `/` so snapshots match recorded POSIX keys.
            let rel = entry
                .strip_prefix(base)
                .expect("an entry stands under the case dir")
                .to_string_lossy()
                .replace('\\', "/");
            if entry.is_dir() {
                out.insert(format!("{rel}/"), Vec::new());
                walk(base, &entry, out);
            } else {
                out.insert(rel, std::fs::read(&entry).expect("a case file reads"));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

fn expected_snapshot(case: &JsonValue) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let files = field(case, "final_files");
    if let JsonValue::Object(pairs) = files {
        for (name, value) in pairs {
            let bytes = match value {
                JsonValue::Text(text) => text.clone().into_bytes(),
                _ => panic!("a recorded file stands as text"),
            };
            out.insert(name.clone(), bytes);
        }
    } else {
        panic!("the final files stand as an object");
    }
    out
}

/// The expected stream bytes of one step, the recorded text or
/// the line of the parser the recording names, the help text
/// where a null standard output stands at the clean code and
/// the usage line everywhere else.
fn expected_stream(expect: &JsonValue, stream: &str) -> Vec<u8> {
    match field(expect, stream) {
        JsonValue::Text(text) => text.clone().into_bytes(),
        JsonValue::Null => {
            let marker = field_text(expect, "usage");
            let clean_exit = matches!(field(expect, "exit"), JsonValue::Int(0));
            if stream == "stdout" && clean_exit {
                help_line(marker).as_bytes().to_vec()
            } else {
                usage_line(marker).as_bytes().to_vec()
            }
        }
        _ => panic!("a stream stands as text or as a usage marker"),
    }
}

fn run_case(case: &JsonValue) -> Result<(), String> {
    let label = format!(
        "{} / {}",
        field_text(case, "section"),
        field_text(case, "name")
    );
    let scratch = Scratch::new(&format!("case-{}", label.len()));
    let root = scratch.root.clone();
    if let JsonValue::Object(pairs) = field(case, "files") {
        for (name, value) in pairs {
            let text = match value {
                JsonValue::Text(text) => text,
                _ => return Err(format!("{label}: an input file stands as text")),
            };
            let path = root.join(name);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|err| format!("{label}: staging a parent failed: {err}"))?;
            }
            std::fs::write(&path, text)
                .map_err(|err| format!("{label}: staging an input failed: {err}"))?;
        }
    }
    if let JsonValue::List(dirs) = field(case, "dirs") {
        for dir in dirs {
            let name = dir
                .as_text()
                .ok_or_else(|| format!("{label}: a staged directory stands as text"))?;
            std::fs::create_dir_all(root.join(name))
                .map_err(|err| format!("{label}: staging a directory failed: {err}"))?;
        }
    }
    let steps = field(case, "steps")
        .as_list()
        .ok_or_else(|| format!("{label}: the steps stand as a list"))?;
    // Raw non-UTF-8 byte argv words (`b64` objects) stand only on Unix OS byte vectors.
    #[cfg(not(unix))]
    for step in steps {
        if let Some(words) = field(step, "argv").as_list() {
            if words
                .iter()
                .any(|word| matches!(word, JsonValue::Object(_)))
            {
                return Ok(());
            }
        }
    }
    for (index, step) in steps.iter().enumerate() {
        let argv: Vec<OsString> = field(step, "argv")
            .as_list()
            .ok_or_else(|| format!("{label}: an argv stands as a list"))?
            .iter()
            .map(|word| os_word(&word_bytes(word)))
            .collect();
        let output = Command::new(binary())
            .args(&argv)
            .current_dir(&root)
            .output()
            .map_err(|err| format!("{label}: step {index} did not run: {err}"))?;
        let expect = field(step, "expect");
        let wanted_exit = match field(expect, "exit") {
            JsonValue::Int(value) => *value,
            _ => return Err(format!("{label}: an exit stands as a whole number")),
        };
        if output.status.code() != Some(wanted_exit as i32) {
            return Err(format!(
                "{label}: step {index} exit {} stands against the recorded {}",
                output.status.code().unwrap_or(-1),
                wanted_exit
            ));
        }
        if output.stdout != expected_stream(expect, "stdout") {
            return Err(format!(
                "{label}: step {index} stdout {:?} stands against the recording",
                String::from_utf8_lossy(&output.stdout)
            ));
        }
        if output.stderr != expected_stream(expect, "stderr") {
            return Err(format!(
                "{label}: step {index} stderr {:?} stands against the recording",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
    }
    let standing = snapshot(&root);
    let recorded = expected_snapshot(case);
    if standing != recorded {
        let mut names: Vec<&String> = standing.keys().chain(recorded.keys()).collect();
        names.sort();
        names.dedup();
        for name in names {
            if standing.get(name) != recorded.get(name) {
                return Err(format!(
                    "{label}: the file {name} stands against the recording"
                ));
            }
        }
        return Err(format!(
            "{label}: the written files stand against the recording"
        ));
    }
    Ok(())
}

#[test]
fn test_cli_battery_matches_the_python_record() {
    let document = load();
    let recorded_total = match document.get("case_count") {
        Some(JsonValue::Int(value)) => *value as usize,
        _ => panic!("the recordings carry their case count"),
    };
    assert_eq!(recorded_total, TOTAL_CASES, "the recorded total stands");
    let recorded_boundary = match document.get("boundary_count") {
        Some(JsonValue::Int(value)) => *value as usize,
        _ => panic!("the recordings carry their boundary count"),
    };
    assert_eq!(recorded_boundary, BOUNDARY_CASES);
    let all = document
        .get("cases")
        .and_then(JsonValue::as_list)
        .expect("the recordings carry their cases");
    assert_eq!(all.len(), TOTAL_CASES, "the case list matches its count");
    let mut computed: BTreeMap<String, usize> = BTreeMap::new();
    let mut boundary = 0;
    for case in all {
        *computed
            .entry(field_text(case, "section").to_string())
            .or_insert(0) += 1;
        if case.get("boundary").is_some() {
            boundary += 1;
        }
    }
    assert_eq!(boundary, BOUNDARY_CASES, "the marked boundary cases stand");
    for (section, count) in expected_sections() {
        assert_eq!(
            computed.get(section),
            Some(&count),
            "the {section} section stands at its recorded count"
        );
    }
    let mut failures = Vec::new();
    for case in all {
        if let Err(problem) = run_case(case) {
            failures.push(problem);
        }
    }
    assert!(
        failures.is_empty(),
        "the battery disagrees with the record:\n{}",
        failures.join("\n")
    );
}

/// The budget word carrying a byte that is not UTF-8 text is
/// spelled in its refusal by its Python representation, the
/// surrogate escape of the byte standing in the wording and
/// never a replacement character.
// Raw non-UTF-8 byte argv words and `\udcff` surrogate escapes apply only on Unix byte argv.
#[cfg(unix)]
#[test]
fn test_a_budget_word_carrying_a_non_utf8_byte_is_spelled_by_its_representation() {
    let scratch = Scratch::new("budget-byte");
    let records = scratch.root.join("records.json");
    std::fs::write(
        &records,
        "{\"format\": \"greenharvest-records/1\", \"suite\": \"s\", \"tests\": [\
         {\"name\": \"test_a\", \"runtime_ms\": 10, \"caught\": []}]}\n",
    )
    .expect("the records document is staged");
    let mut budget = b"1".to_vec();
    budget.push(0xFF);
    budget.extend_from_slice(b"2");
    let output = Command::new(binary())
        .args([
            OsString::from("plan"),
            records.clone().into_os_string(),
            OsString::from("--budget-ms"),
            os_word(&budget),
            OsString::from("--out-dir"),
            OsString::from("out"),
        ])
        .current_dir(&scratch.root)
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        output.stderr,
        b"error: the budget '1\\udcff2' is not a whole number of milliseconds\n".to_vec()
    );
    assert!(
        !scratch.root.join("out").exists(),
        "a refused budget writes nothing"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn test_a_help_line_that_cannot_be_written_refuses() {
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("the full device stands");
    let output = Command::new(binary())
        .arg("--help")
        .stdout(std::process::Stdio::from(full))
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("the help line cannot be written to standard output"),
        "{stderr}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn test_ingest_lines_that_cannot_be_written_refuse() {
    let scratch = Scratch::new("full");
    let table = r#"{
  "format": "greenharvest-catch-table/1",
  "suite": "probe",
  "tests": [
    {"name": "alpha", "runtime_ms": 100},
    {"name": "beta", "runtime_ms": 50}
  ],
  "catches": [
    {"defect": "d1", "caught_by": ["alpha"]},
    {"defect": "d9", "caught_by": []}
  ]
}"#;
    let table_path = scratch.root.join("table.json");
    std::fs::write(&table_path, table).expect("the table is written");
    let out_path = scratch.root.join("records.json");
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("the full device stands");
    let output = Command::new(binary())
        .arg("ingest")
        .arg(&table_path)
        .arg("--out")
        .arg(&out_path)
        .stdout(std::process::Stdio::from(full))
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("the uncaught defect lines cannot be written to standard output"),
        "{stderr}"
    );
}

fn pin_stdout(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn pin_stderr(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

const HELP_TOP_TEXT: &str = "usage: greenharvest {plan,restore,ingest,validate-report,validate-quarantine,validate-ingest,validate-restore,validate-remaining,validate-markdown,completions} ...\nplan  plan removals under a runtime budget and write the report, the quarantine, and the remaining records\nrestore  rebuild the whole record set from the remaining records and the quarantine record\ningest  merge catch tables into a record set and name the defects no test catches\nvalidate-report  check a report against the records it was planned from\nvalidate-quarantine  check a quarantine record against the report that cleared it\nvalidate-ingest  check catch tables against the records they merge into\nvalidate-restore  check a restored record set against the remaining records and the quarantine record\nvalidate-remaining  check a remaining record set against the records and the report\nvalidate-markdown  check a markdown report against the report document it renders\ncompletions  print a shell completion script for one of bash, zsh, fish, or powershell\n-V, --version  print the version\n-h, --help  print this help\n";
const HELP_PLAN_TEXT: &str = "usage: greenharvest plan RECORDS --budget-ms BUDGET --out-dir OUT_DIR\nplan removals under a runtime budget and write the report, the quarantine, and the remaining records\n--budget-ms BUDGET  the runtime budget in whole milliseconds\n--out-dir OUT_DIR  the directory the outputs are written to\n--emit-quarantine-list PATH  write the quarantined test names, one per line, to the path\n--strict-budget  exit 1 when the surviving and blocked runtime together exceed the budget\n-V, --version  print the version\n-h, --help  print this help\n";
const HELP_RESTORE_TEXT: &str = "usage: greenharvest restore REMAINING QUARANTINE --out OUT\nrebuild the whole record set from the remaining records and the quarantine record\n--out OUT  the file the restored record set is written to\n-V, --version  print the version\n-h, --help  print this help\n";

const POLICY_RECORDS: &str = r#"{"format": "greenharvest-records/1", "suite": "policy suite", "tests": [{"name": "test_m100", "runtime_ms": 100, "caught": ["d1"]}, {"name": "test_m200", "runtime_ms": 200, "caught": ["d1"]}, {"name": "test_m300", "runtime_ms": 300, "caught": ["d1"]}, {"name": "test_solo", "runtime_ms": 4, "caught": ["d9"]}]}"#;

const TABLE_WITH_UNCAUGHT: &str = r#"{"format": "greenharvest-catch-table/1", "suite": "policy table", "tests": [{"name": "alpha", "runtime_ms": 100}, {"name": "beta", "runtime_ms": 50}], "catches": [{"defect": "d1", "caught_by": ["alpha"]}, {"defect": "d9", "caught_by": []}]}"#;

const TABLE_ALL_CAUGHT: &str = r#"{"format": "greenharvest-catch-table/1", "suite": "policy table", "tests": [{"name": "alpha", "runtime_ms": 100}, {"name": "beta", "runtime_ms": 50}], "catches": [{"defect": "d1", "caught_by": ["alpha"]}, {"defect": "d9", "caught_by": ["beta"]}]}"#;

fn run_policy_plan(tag: &str, extra: &[&str], budget: &str) -> (Scratch, std::process::Output) {
    let scratch = Scratch::new(tag);
    std::fs::write(scratch.root.join("records.json"), POLICY_RECORDS).expect("the records write");
    let mut argv: Vec<&str> = vec!["plan"];
    argv.extend_from_slice(extra);
    argv.extend_from_slice(&["records.json", "--budget-ms", budget, "--out-dir", "out"]);
    let output = Command::new(binary())
        .args(&argv)
        .current_dir(&scratch.root)
        .output()
        .expect("the binary runs");
    (scratch, output)
}

fn run_table_ingest(tag: &str, table: &str, extra: &[&str]) -> std::process::Output {
    let scratch = Scratch::new(tag);
    std::fs::write(scratch.root.join("table.json"), table).expect("the table writes");
    let mut argv: Vec<&str> = vec!["ingest"];
    argv.extend_from_slice(extra);
    argv.extend_from_slice(&["table.json", "--out", "merged.json"]);
    Command::new(binary())
        .args(&argv)
        .current_dir(&scratch.root)
        .output()
        .expect("the binary runs")
}

#[test]
fn test_the_version_flag_answers_at_the_top() {
    let expected = format!("greenharvest {}\n", env!("CARGO_PKG_VERSION"));
    for spelling in ["--version", "-V"] {
        let output = Command::new(binary())
            .args([spelling])
            .output()
            .expect("the binary runs");
        assert_eq!(output.status.code(), Some(0), "spelling {spelling}");
        assert_eq!(pin_stdout(&output), expected, "spelling {spelling}");
    }
}

#[test]
fn test_the_version_flag_answers_at_a_door() {
    let output = Command::new(binary())
        .args(["plan", "--version"])
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        pin_stdout(&output),
        format!("greenharvest {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn test_the_version_prefix_refuses() {
    let output = Command::new(binary())
        .args(["--ver"])
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(pin_stderr(&output), USAGE_TOP);
}

#[test]
fn test_a_valued_version_flag_refuses() {
    let output = Command::new(binary())
        .args(["--version=1"])
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(pin_stderr(&output), USAGE_TOP);
}

#[test]
fn test_the_top_help_describes_every_door() {
    let output = Command::new(binary())
        .args(["--help"])
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(pin_stdout(&output), HELP_TOP_TEXT);
}

#[test]
fn test_the_plan_help_describes_its_flags() {
    let output = Command::new(binary())
        .args(["plan", "--help"])
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(pin_stdout(&output), HELP_PLAN_TEXT);
}

#[test]
fn test_the_restore_help_describes_its_flag() {
    let output = Command::new(binary())
        .args(["restore", "--help"])
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(pin_stdout(&output), HELP_RESTORE_TEXT);
}

#[test]
fn test_a_switch_with_an_equals_value_refuses() {
    let output = Command::new(binary())
        .args(["plan", "--strict-budget=1"])
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(pin_stderr(&output), USAGE_PLAN);
}

#[test]
fn test_a_switch_consumes_no_value() {
    let (_scratch, output) = run_policy_plan("switch-position", &["--strict-budget"], "103");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn test_the_emit_quarantine_list_writes_the_quarantined_names() {
    let (scratch, output) =
        run_policy_plan("emit-list", &["--emit-quarantine-list", "names.txt"], "103");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        pin_stderr(&output)
    );
    let names = std::fs::read_to_string(scratch.root.join("names.txt")).expect("the list reads");
    assert_eq!(names, "test_m200\ntest_m300\n");
}

#[test]
fn test_the_emit_quarantine_list_of_an_empty_quarantine_is_empty() {
    let (scratch, output) = run_policy_plan(
        "emit-empty",
        &["--emit-quarantine-list", "names.txt"],
        "10000",
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        pin_stderr(&output)
    );
    let names = std::fs::read_to_string(scratch.root.join("names.txt")).expect("the list reads");
    assert_eq!(names, "");
}

#[test]
fn test_strict_budget_refuses_over_the_budget() {
    let (scratch, output) = run_policy_plan("strict-over", &["--strict-budget"], "103");
    assert_eq!(output.status.code(), Some(1));
    assert!(
        scratch.root.join("out").join("report.json").exists(),
        "the outputs stand written ahead of the policy exit"
    );
}

#[test]
fn test_strict_budget_answers_at_the_budget() {
    let (_scratch, output) = run_policy_plan("strict-at", &["--strict-budget"], "104");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        pin_stderr(&output)
    );
}

#[test]
fn test_the_plan_without_strict_budget_never_exits_one() {
    let (_scratch, output) = run_policy_plan("strict-absent", &[], "103");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        pin_stderr(&output)
    );
}

#[test]
fn test_fail_on_uncaught_exits_one_with_uncaught_defects() {
    let output = run_table_ingest(
        "uncaught-flag",
        TABLE_WITH_UNCAUGHT,
        &["--fail-on-uncaught"],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(pin_stdout(&output), "uncaught defect 'd9'\n");
}

#[test]
fn test_fail_on_uncaught_answers_zero_when_all_defects_are_caught() {
    let output = run_table_ingest("caught-flag", TABLE_ALL_CAUGHT, &["--fail-on-uncaught"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(pin_stdout(&output), "");
}

#[test]
fn test_ingest_without_the_flag_answers_zero_with_uncaught_defects() {
    let output = run_table_ingest("uncaught-plain", TABLE_WITH_UNCAUGHT, &[]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(pin_stdout(&output), "uncaught defect 'd9'\n");
}

const USAGE_COMPLETIONS: &str = "usage: greenharvest completions SHELL\n";

const HELP_COMPLETIONS_TEXT: &str = "usage: greenharvest completions SHELL\nprint a shell completion script for one of bash, zsh, fish, or powershell\n-V, --version  print the version\n-h, --help  print this help\n";

const SCRIPT_BASH: &str = r##"# bash completion for greenharvest, generated by greenharvest completions bash
_greenharvest() {
    local cur
    cur="${COMP_WORDS[COMP_CWORD]}"
    if [ "$COMP_CWORD" -eq 1 ]; then
        COMPREPLY=( $(compgen -W "plan restore ingest validate-report validate-quarantine validate-ingest validate-restore validate-remaining validate-markdown completions -h --help -V --version" -- "$cur") )
        return 0
    fi
    case "${COMP_WORDS[1]}" in
        plan)
            COMPREPLY=( $(compgen -W "-h --help -V --version --budget-ms --out-dir --emit-quarantine-list --strict-budget" -- "$cur") )
            ;;
        restore)
            COMPREPLY=( $(compgen -W "-h --help -V --version --out" -- "$cur") )
            ;;
        ingest)
            COMPREPLY=( $(compgen -W "-h --help -V --version --out --fail-on-uncaught" -- "$cur") )
            ;;
        validate-report)
            COMPREPLY=( $(compgen -W "-h --help -V --version" -- "$cur") )
            ;;
        validate-quarantine)
            COMPREPLY=( $(compgen -W "-h --help -V --version" -- "$cur") )
            ;;
        validate-ingest)
            COMPREPLY=( $(compgen -W "-h --help -V --version" -- "$cur") )
            ;;
        validate-restore)
            COMPREPLY=( $(compgen -W "-h --help -V --version" -- "$cur") )
            ;;
        validate-remaining)
            COMPREPLY=( $(compgen -W "-h --help -V --version" -- "$cur") )
            ;;
        validate-markdown)
            COMPREPLY=( $(compgen -W "-h --help -V --version" -- "$cur") )
            ;;
        completions)
            COMPREPLY=( $(compgen -W "bash zsh fish powershell" -- "$cur") )
            ;;
    esac
    return 0
}
complete -F _greenharvest greenharvest
"##;

const SCRIPT_ZSH: &str = r##"#compdef greenharvest
# zsh completion for greenharvest, generated by greenharvest completions zsh
_greenharvest() {
    if (( CURRENT == 2 )); then
        compadd -- plan restore ingest validate-report validate-quarantine validate-ingest validate-restore validate-remaining validate-markdown completions -h --help -V --version
        return
    fi
    case "$words[2]" in
        plan) compadd -- -h --help -V --version --budget-ms --out-dir --emit-quarantine-list --strict-budget ;;
        restore) compadd -- -h --help -V --version --out ;;
        ingest) compadd -- -h --help -V --version --out --fail-on-uncaught ;;
        validate-report) compadd -- -h --help -V --version ;;
        validate-quarantine) compadd -- -h --help -V --version ;;
        validate-ingest) compadd -- -h --help -V --version ;;
        validate-restore) compadd -- -h --help -V --version ;;
        validate-remaining) compadd -- -h --help -V --version ;;
        validate-markdown) compadd -- -h --help -V --version ;;
        completions) compadd -- bash zsh fish powershell ;;
    esac
}
_greenharvest "$@"
"##;

const SCRIPT_FISH: &str = r##"# fish completion for greenharvest, generated by greenharvest completions fish
complete -c greenharvest -n "__fish_use_subcommand" -s h -l help -s V -l version
complete -c greenharvest -f -n "__fish_use_subcommand" -a "plan restore ingest validate-report validate-quarantine validate-ingest validate-restore validate-remaining validate-markdown completions"
complete -c greenharvest -n "__fish_seen_subcommand_from plan" -s h -l help -s V -l version -l budget-ms -l out-dir -l emit-quarantine-list -l strict-budget
complete -c greenharvest -n "__fish_seen_subcommand_from restore" -s h -l help -s V -l version -l out
complete -c greenharvest -n "__fish_seen_subcommand_from ingest" -s h -l help -s V -l version -l out -l fail-on-uncaught
complete -c greenharvest -n "__fish_seen_subcommand_from validate-report" -s h -l help -s V -l version
complete -c greenharvest -n "__fish_seen_subcommand_from validate-quarantine" -s h -l help -s V -l version
complete -c greenharvest -n "__fish_seen_subcommand_from validate-ingest" -s h -l help -s V -l version
complete -c greenharvest -n "__fish_seen_subcommand_from validate-restore" -s h -l help -s V -l version
complete -c greenharvest -n "__fish_seen_subcommand_from validate-remaining" -s h -l help -s V -l version
complete -c greenharvest -n "__fish_seen_subcommand_from validate-markdown" -s h -l help -s V -l version
complete -c greenharvest -n "__fish_seen_subcommand_from completions" -s h -l help -s V -l version
complete -c greenharvest -n "__fish_seen_subcommand_from completions" -a "bash zsh fish powershell"
"##;

const SCRIPT_POWERSHELL: &str = r##"# powershell completion for greenharvest, generated by greenharvest completions powershell
Register-ArgumentCompleter -CommandName greenharvest -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $elements = $commandAst.CommandElements
    if ($elements.Count -eq 1) {
        @('plan', 'restore', 'ingest', 'validate-report', 'validate-quarantine', 'validate-ingest', 'validate-restore', 'validate-remaining', 'validate-markdown', 'completions', '-h', '--help', '-V', '--version') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_) }
        return
    }
    switch ($elements[1].Value) {
        'plan' { @('-h', '--help', '-V', '--version', '--budget-ms', '--out-dir', '--emit-quarantine-list', '--strict-budget') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_) } }
        'restore' { @('-h', '--help', '-V', '--version', '--out') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_) } }
        'ingest' { @('-h', '--help', '-V', '--version', '--out', '--fail-on-uncaught') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_) } }
        'validate-report' { @('-h', '--help', '-V', '--version') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_) } }
        'validate-quarantine' { @('-h', '--help', '-V', '--version') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_) } }
        'validate-ingest' { @('-h', '--help', '-V', '--version') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_) } }
        'validate-restore' { @('-h', '--help', '-V', '--version') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_) } }
        'validate-remaining' { @('-h', '--help', '-V', '--version') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_) } }
        'validate-markdown' { @('-h', '--help', '-V', '--version') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_) } }
        'completions' { @('bash', 'zsh', 'fish', 'powershell') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) } }
    }
}
"##;

fn run_completions(args: &[&str]) -> std::process::Output {
    let mut argv: Vec<&str> = vec!["completions"];
    argv.extend_from_slice(args);
    Command::new(binary())
        .args(&argv)
        .output()
        .expect("the binary runs")
}

#[test]
fn test_the_bash_completion_script_stands_as_generated() {
    let output = run_completions(&["bash"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        pin_stderr(&output)
    );
    assert_eq!(pin_stdout(&output), SCRIPT_BASH);
}

#[test]
fn test_the_zsh_completion_script_stands_as_generated() {
    let output = run_completions(&["zsh"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        pin_stderr(&output)
    );
    assert_eq!(pin_stdout(&output), SCRIPT_ZSH);
}

#[test]
fn test_the_fish_completion_script_stands_as_generated() {
    let output = run_completions(&["fish"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        pin_stderr(&output)
    );
    assert_eq!(pin_stdout(&output), SCRIPT_FISH);
}

#[test]
fn test_the_powershell_completion_script_stands_as_generated() {
    let output = run_completions(&["powershell"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        pin_stderr(&output)
    );
    assert_eq!(pin_stdout(&output), SCRIPT_POWERSHELL);
}

fn committed_script(relative: &str) -> Vec<u8> {
    std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative))
        .expect("the committed script reads")
}

#[test]
fn test_the_committed_bash_script_matches_the_generated_script() {
    let output = run_completions(&["bash"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        committed_script("completions/greenharvest.bash"),
        output.stdout
    );
}

#[test]
fn test_the_committed_zsh_script_matches_the_generated_script() {
    let output = run_completions(&["zsh"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(committed_script("completions/_greenharvest"), output.stdout);
}

#[test]
fn test_the_committed_fish_script_matches_the_generated_script() {
    let output = run_completions(&["fish"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        committed_script("completions/greenharvest.fish"),
        output.stdout
    );
}

#[test]
fn test_the_committed_powershell_script_matches_the_generated_script() {
    let output = run_completions(&["powershell"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        committed_script("completions/greenharvest.ps1"),
        output.stdout
    );
}

#[test]
fn test_an_unknown_shell_refuses() {
    let output = run_completions(&["tcsh"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(pin_stderr(&output), USAGE_COMPLETIONS);
    assert!(output.stdout.is_empty(), "a refusal prints no script");
}

#[test]
fn test_the_completions_help_describes_the_door() {
    let output = run_completions(&["--help"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        pin_stderr(&output)
    );
    assert_eq!(pin_stdout(&output), HELP_COMPLETIONS_TEXT);
}

#[test]
fn test_the_completions_version_answers() {
    let output = run_completions(&["--version"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        pin_stderr(&output)
    );
    assert_eq!(
        pin_stdout(&output),
        format!("greenharvest {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn test_a_missing_shell_refuses() {
    let output = run_completions(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(pin_stderr(&output), USAGE_COMPLETIONS);
    assert!(output.stdout.is_empty(), "a refusal prints no script");
}

#[test]
fn test_an_extra_positional_refuses() {
    let output = run_completions(&["bash", "extra"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(pin_stderr(&output), USAGE_TOP);
    assert!(output.stdout.is_empty(), "a refusal prints no script");
}

// Slice 24 pins, the man page and the citation file.

fn committed_text(relative: &str) -> String {
    std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative))
        .expect("the committed file reads")
}

fn plain(text: &str) -> String {
    text.replace("\\-", "-")
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
}

fn man_section(text: &str, name: &str) -> String {
    let marker = format!(".SH {name}");
    let start = text
        .find(&marker)
        .expect("the man page carries the section");
    let rest = &text[start..];
    let end = rest[marker.len()..]
        .find(".SH ")
        .map(|at| at + marker.len())
        .unwrap_or(rest.len());
    plain(&rest[..end])
}

fn help_text(args: &[&str]) -> String {
    let output = Command::new(binary())
        .args(args)
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(0), "the help door exits clean");
    String::from_utf8(output.stdout).expect("the help text is utf8")
}

fn help_doors() -> Vec<(String, String)> {
    let top = help_text(&["--help"]);
    let mut doors = Vec::new();
    for line in top.lines() {
        let mut parts = line.splitn(2, "  ");
        let name = parts.next().unwrap_or("");
        if name.is_empty() || name.starts_with('-') || name.starts_with("usage") {
            continue;
        }
        if let Some(desc) = parts.next() {
            doors.push((name.to_string(), desc.trim().to_string()));
        }
    }
    doors
}

#[test]
fn test_the_man_page_header_carries_the_crate_version() {
    let man = committed_text("man/greenharvest.1");
    let header = format!("greenharvest {}", env!("CARGO_PKG_VERSION"));
    assert!(
        man.contains(&header),
        "the man page header carries the crate version"
    );
}

#[test]
fn test_the_citation_file_carries_the_crate_version() {
    let citation = committed_text("CITATION.cff");
    let field = format!("version: \"{}\"", env!("CARGO_PKG_VERSION"));
    assert!(
        citation.contains(&field),
        "the citation file carries the crate version"
    );
}

#[test]
fn test_the_man_page_synopsis_names_every_door() {
    let man = committed_text("man/greenharvest.1");
    let synopsis = man_section(&man, "SYNOPSIS");
    for (name, _) in help_doors() {
        let line = format!("greenharvest {name}");
        assert!(
            synopsis.contains(&line),
            "the synopsis names the {name} door"
        );
    }
}

#[test]
fn test_the_man_page_commands_section_describes_every_door() {
    let man = committed_text("man/greenharvest.1");
    let commands = man_section(&man, "COMMANDS");
    for (name, desc) in help_doors() {
        let head = format!(".B {name}");
        assert!(
            commands.contains(&head),
            "the commands section names the {name} door"
        );
        assert!(
            commands.contains(&desc),
            "the commands section states the {name} description"
        );
    }
}

#[test]
fn test_the_man_page_names_every_flag_the_help_names() {
    let man = plain(&committed_text("man/greenharvest.1"));
    let mut helps = vec![help_text(&["--help"])];
    for (name, _) in help_doors() {
        helps.push(help_text(&[&name, "--help"]));
    }
    let mut flags: Vec<String> = Vec::new();
    for help in &helps {
        for token in help.split_whitespace() {
            let token = token.trim_end_matches(',');
            if token.starts_with("--") || token == "-V" || token == "-h" {
                let flag = token.to_string();
                if !flags.contains(&flag) {
                    flags.push(flag);
                }
            }
        }
    }
    assert!(!flags.is_empty(), "the helps name their flags");
    for flag in &flags {
        assert!(man.contains(flag), "the man page names the {flag} flag");
    }
}

#[test]
fn test_the_man_page_exit_status_names_the_exit_one_conditions() {
    let man = committed_text("man/greenharvest.1");
    let status = man_section(&man, "EXIT STATUS");
    assert!(status.contains(".B 1"), "the exit status names exit 1");
    assert!(
        status.contains("strict"),
        "the exit 1 entry names the strict budget condition"
    );
    assert!(
        status.contains("uncaught"),
        "the exit 1 entry names the uncaught defect condition"
    );
}

#[test]
fn test_the_man_page_places_each_flag_on_its_door() {
    let man = committed_text("man/greenharvest.1");
    let commands = man_section(&man, "COMMANDS");
    let synopsis = man_section(&man, "SYNOPSIS");
    let doors = help_doors();
    let mut heads: Vec<(String, usize)> = doors
        .iter()
        .map(|(name, _)| {
            let head = format!(".B {name}");
            let at = commands
                .find(&head)
                .expect("the commands section heads the door");
            (name.clone(), at)
        })
        .collect();
    heads.push((
        "-V".to_string(),
        commands
            .find(".B -V,")
            .expect("the commands section heads the global spellings"),
    ));
    heads.sort_by_key(|(_, at)| *at);
    for (name, _) in &doors {
        let help = help_text(&[name, "--help"]);
        let mut flags: Vec<String> = Vec::new();
        for token in help.split_whitespace() {
            let token = token.trim_end_matches(',');
            if token.starts_with("--") && token != "--version" && token != "--help" {
                let flag = token.to_string();
                if !flags.contains(&flag) {
                    flags.push(flag);
                }
            }
        }
        let start = heads
            .iter()
            .find(|(head, _)| head == name)
            .map(|(_, at)| *at)
            .expect("the door head stands");
        let end = heads
            .iter()
            .map(|(_, at)| *at)
            .filter(|at| *at > start)
            .min()
            .unwrap_or(commands.len());
        let entry = &commands[start..end];
        for flag in &flags {
            assert!(
                entry.contains(flag),
                "the {name} entry names its {flag} flag"
            );
            assert!(
                synopsis.contains(flag),
                "the synopsis names the {name} door's {flag} flag"
            );
        }
        if name == "plan" {
            assert!(
                flags.iter().any(|flag| flag == "--strict-budget"),
                "the plan help names the strict budget flag"
            );
        }
    }
}

#[test]
fn test_the_man_page_and_citation_dates_stand_together_and_current() {
    let man = committed_text("man/greenharvest.1");
    let citation = committed_text("CITATION.cff");
    let changelog = committed_text("CHANGELOG.md");
    let head_line = changelog
        .lines()
        .find(|line| line.starts_with("## "))
        .expect("the changelog carries a head entry");
    let release_date = head_line
        .split_whitespace()
        .last()
        .expect("the head entry carries its date");
    let man_date = man
        .split('"')
        .find(|part| {
            part.len() == 10
                && part.chars().nth(4) == Some('-')
                && part.chars().nth(7) == Some('-')
                && part.chars().all(|c| c.is_ascii_digit() || c == '-')
        })
        .expect("the man page header carries its date");
    assert!(
        man_date >= release_date,
        "the man page date stands at or after the latest release date"
    );
    let citation_field = format!("date-released: \"{man_date}\"");
    assert!(
        citation.contains(&citation_field),
        "the citation release date matches the man page date"
    );
}

/// The guide's doors section, standing between its heading
/// and the first step heading after it.
fn guide_doors_section(guide: &str) -> &str {
    let start = guide
        .find("CLI Doors")
        .expect("the guide carries a doors section");
    let rest = &guide[start..];
    let end = rest.find("\n## ").map(|at| at + 1).unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn test_the_guide_names_every_door_the_top_help_names() {
    let guide = committed_text("docs/GUIDE.md");
    let section = guide_doors_section(&guide);
    for (name, _) in help_doors() {
        let line = format!("greenharvest {name} ");
        assert!(
            section.contains(&line),
            "the guide's doors section names the {name} door"
        );
    }
}

#[test]
fn test_the_guide_names_the_policy_flags() {
    let guide = committed_text("docs/GUIDE.md");
    let mut flags: Vec<String> = Vec::new();
    for door in ["plan", "ingest"] {
        let help = help_text(&[door, "--help"]);
        for token in help.split_whitespace() {
            let token = token.trim_end_matches(',');
            if token.starts_with("--") && token != "--version" && token != "--help" {
                let flag = token.to_string();
                if !flags.contains(&flag) {
                    flags.push(flag);
                }
            }
        }
    }
    assert!(!flags.is_empty(), "the door helps name their switches");
    for flag in &flags {
        assert!(guide.contains(flag), "the guide names the {flag} switch");
    }
}

#[test]
fn test_the_guide_names_the_exit_one_conditions() {
    let guide = committed_text("docs/GUIDE.md");
    let section = guide_doors_section(&guide);
    assert!(
        section.contains("exits `1`"),
        "the guide's doors section names exit 1"
    );
    assert!(
        section.contains("--strict-budget"),
        "the exit passage names the strict budget condition"
    );
    assert!(
        section.contains("--fail-on-uncaught"),
        "the exit passage names the uncaught defect condition"
    );
}

/// The candidate runtime spellings the census proof puts to
/// the two readers, the standing spellings standing first and
/// the plausible neighbours a later slice might reach for
/// standing after them.
const RUNTIME_SPELLING_CANDIDATES: [&str; 13] = [
    "runtime_ms",
    "runtime_us",
    "runtime_ns",
    "runtime_s",
    "runtime_sec",
    "runtime_seconds",
    "runtime_min",
    "runtime_minutes",
    "runtime_millis",
    "runtime_milliseconds",
    "runtime_microseconds",
    "runtime_nanoseconds",
    "runtime",
];

fn spelling_accepted_by_the_table_reader(spelling: &str) -> bool {
    let table = format!(
        "{{\"format\": \"greenharvest-catch-table/1\", \"suite\": \"census suite\", \"tests\": [{{\"name\": \"alpha\", \"{spelling}\": 1}}], \"catches\": [{{\"defect\": \"d1\", \"caught_by\": [\"alpha\"]}}]}}"
    );
    let output = run_table_ingest(&format!("census-table-{spelling}"), &table, &[]);
    output.status.code() == Some(0)
}

fn spelling_accepted_by_the_records_reader(spelling: &str) -> bool {
    let scratch = Scratch::new(&format!("census-records-{spelling}"));
    let records = format!(
        "{{\"format\": \"greenharvest-records/1\", \"suite\": \"census suite\", \"tests\": [{{\"name\": \"alpha\", \"{spelling}\": 1, \"caught\": [\"d1\"]}}]}}"
    );
    std::fs::write(scratch.root.join("records.json"), records).expect("the records write");
    let output = Command::new(binary())
        .args([
            "plan",
            "records.json",
            "--budget-ms",
            "1000",
            "--out-dir",
            "out",
        ])
        .current_dir(&scratch.root)
        .output()
        .expect("the binary runs");
    output.status.code() == Some(0)
}

/// The runtime spellings a formats section names, in the
/// order the section first names them.
fn documented_runtime_spellings(section: &str) -> Vec<String> {
    let mut spellings: Vec<String> = Vec::new();
    for (at, _) in section.match_indices("runtime_") {
        let word: String = section[at..]
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || *c == '_')
            .collect();
        if !spellings.contains(&word) {
            spellings.push(word);
        }
    }
    spellings
}

#[test]
fn test_the_formats_name_the_microsecond_runtime_field() {
    let formats = committed_text("docs/FORMATS.md");
    let catch_rules = formats
        .split("## 1.")
        .nth(1)
        .expect("the formats document carries the catch table section")
        .split("## 2.")
        .next()
        .expect("the catch table section stands before the records section");
    let records_rules = formats
        .split("## 2.")
        .nth(1)
        .expect("the formats document carries the records section")
        .split("## 3.")
        .next()
        .expect("the records section stands before the quarantine section");
    let mut accepted: Vec<String> = Vec::new();
    for spelling in RUNTIME_SPELLING_CANDIDATES {
        let table = spelling_accepted_by_the_table_reader(spelling);
        let records = spelling_accepted_by_the_records_reader(spelling);
        assert_eq!(
            table, records,
            "the two readers agree on the {spelling} spelling"
        );
        if table {
            accepted.push(spelling.to_string());
        }
    }
    assert!(
        !accepted.is_empty(),
        "the readers accept a runtime spelling"
    );
    let mut derived = accepted.clone();
    derived.sort();
    for (section, name) in [(catch_rules, "catch table"), (records_rules, "records")] {
        let mut documented = documented_runtime_spellings(section);
        documented.sort();
        assert_eq!(
            documented, derived,
            "the {name} field rules name exactly the runtime spellings the readers accept"
        );
    }
    assert!(
        formats.contains("ceiling"),
        "the formats document states the ceiling conversion"
    );
}

#[test]
fn test_the_faq_names_the_microsecond_field() {
    let faq = committed_text("docs/FAQ.md");
    let answer = faq
        .split("## How should I handle sub-millisecond")
        .nth(1)
        .expect("the FAQ carries the sub-millisecond answer");
    assert!(
        answer.contains("runtime_us"),
        "the sub-millisecond answer names runtime_us"
    );
}
