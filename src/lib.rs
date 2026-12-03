//! Greenharvest ranks tests by measured value, proposes a cut line
//! under a millisecond runtime budget, and manages reversible
//! quarantine and independent artifact validation without deleting
//! tests.
//!
//! Defect-keyed `greenharvest-catch-table/1` inputs transpose and
//! merge through `read_catch_table` and `read_catch_tables` into a
//! normalized `greenharvest-records/1` `RecordSet` with strict
//! duplicate-key refusal. Exact arbitrary-precision `BigInt` and
//! `Rational` arithmetic ranks each test by weighted defect catches
//! per millisecond, `build_plan` and `build_quarantine` hold any test
//! that uniquely catches a defect in the suite while staging cleared
//! candidates into `greenharvest-quarantine/1` and `remaining.json`,
//! `restore_records` reconstructs the full record set, and the six
//! validator functions audit reports, markdown summaries, quarantine
//! packs, remaining suites, restores, and ingested tables against
//! independent truth.

pub mod bigint;
pub mod budget;
pub mod catchtable;
pub mod errors;
pub mod ingest;
pub mod jsonvalue;
pub mod plan;
pub mod pytext;
pub mod quarantine;
pub mod ranking;
pub mod rational;
pub mod render;
pub mod report;
pub mod serialize;
pub mod tables;

pub use budget::parse_budget;
pub use catchtable::{
    read_catch_table, read_catch_table_text, read_catch_tables, read_catch_tables_text,
    validate_ingest, CatchTable, CATCH_TABLE_FORMAT,
};
pub use errors::GreenharvestError;
pub use ingest::{
    read_quarantine, read_quarantine_text, read_records, read_records_text, read_remaining,
    read_remaining_text, read_restored, read_restored_text, Quarantine, RecordSet, TestRecord,
    QUARANTINE_FORMAT, RECORDS_FORMAT,
};
pub use jsonvalue::JsonValue;
pub use plan::{build_plan, Plan, RemovalPack};
pub use quarantine::{
    build_quarantine, remaining_records, restore_records, validate_quarantine, validate_restore,
};
pub use ranking::{derive_catchers, rank_tests, RankedTest};
pub use render::canonical_text;
pub use report::{
    markdown_text, read_markdown, read_report, read_report_text, report_document,
    validate_markdown, validate_remaining, validate_report, REPORT_FORMAT,
};
