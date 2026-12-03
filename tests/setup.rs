//! The seed pins of the Python setup suite, re-expressed in
//! Rust under their own names, reading the same files for the
//! same sentences. The gate sentence stands at the wording
//! the closing slice of the port gives it.

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).expect("a seed file stands on disk")
}

#[test]
fn test_seed_files_present() {
    let readme = read("README.md");
    let licence = read("LICENSE");
    let gitignore = read(".gitignore");
    assert!(readme.contains("# greenharvest"));
    assert!(readme.contains("Suite dieting with a safety proof"));
    assert!(readme.contains("## Licence"));
    assert!(licence.contains("MIT License"));
    assert!(gitignore.contains("__pycache__/"));
    assert!(gitignore.contains(".env"));
}

#[test]
fn test_agents_template_and_annex() {
    let agents = read("AGENTS.md");
    let marker = "<!-- repo annex below this line -->";
    assert!(agents.starts_with("# AGENTS.md"));
    assert!(agents.contains(
        "This repo is one of the repos in David Engelmann's 39 repo storefront perfection program"
    ));
    assert!(agents.contains(marker));
    let annex = agents
        .split(marker)
        .nth(1)
        .expect("the annex stands below its marker");
    assert!(annex.contains(
        "Ostensible asks whether a test can fail, greenharvest asks which tests earn their runtime"
    ));
    assert!(annex.contains("The tool deletes nothing"));
    assert!(annex.contains("reversible quarantine"));
    assert!(annex.contains("synthetic fixtures only and no network in the tool or the tests"));
    assert!(annex.contains("The local gate is cargo test"));
    assert!(annex.contains("closed round count stands in the README and moves only at a closure"));
}

#[test]
fn test_the_changelog_records_the_releases_since_the_handover() {
    let changelog = read("CHANGELOG.md");
    for entry in [
        "## 0.18.0 on 2026-11-28",
        "## 0.19.0 on 2026-11-29",
        "## 0.20.0 on 2026-11-29",
        "## 0.21.0 on 2026-11-29",
        "## 0.22.0 on 2026-11-30",
    ] {
        assert!(
            changelog.contains(entry),
            "the changelog carries the {entry} entry"
        );
    }
}

#[test]
fn test_the_changelog_head_entry_matches_the_crate_version() {
    let changelog = read("CHANGELOG.md");
    let head_entry = changelog
        .lines()
        .find(|line| line.starts_with("## "))
        .expect("the changelog carries an entry");
    let expected = format!("## {} on ", env!("CARGO_PKG_VERSION"));
    assert!(
        head_entry.starts_with(&expected),
        "the changelog head entry {head_entry} names the crate version"
    );
}

#[test]
fn test_the_ci_carries_a_cargo_deny_job() {
    let ci = read(".github/workflows/ci.yml");
    assert!(
        ci.contains("EmbarkStudios/cargo-deny-action"),
        "the CI workflow carries the cargo deny action"
    );
    assert!(
        ci.contains("command: check"),
        "the deny job runs the check command"
    );
}

#[test]
fn test_the_readme_names_the_powershell_installer() {
    let readme = read("README.md");
    let install = readme
        .split("## Install")
        .nth(1)
        .expect("the README carries an Install section")
        .split("## Quickstart")
        .next()
        .expect("the Install section stands before Quickstart");
    assert!(
        install.contains("install.ps1"),
        "the Install section names the PowerShell installer"
    );
    assert!(
        install.contains("```powershell"),
        "the Install section carries a PowerShell block"
    );
    assert!(
        install.contains(
            "irm https://raw.githubusercontent.com/david-engelmann/greenharvest/main/install.ps1 | iex"
        ),
        "the Install section carries the installer's one-line command"
    );
}

#[test]
fn test_the_docs_index_counts_the_doors_as_ten() {
    let index = read("docs/README.md");
    assert!(
        index.contains("all ten CLI doors"),
        "the handbook index counts the doors as ten"
    );
}

#[test]
fn test_the_ci_builds_the_container_image() {
    let ci = read(".github/workflows/ci.yml");
    assert!(
        ci.contains("docker build"),
        "the CI workflow builds the container image"
    );
    assert!(
        ci.contains("docker run"),
        "the CI workflow runs a door from the container image"
    );
}
