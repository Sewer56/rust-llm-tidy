//! CLI behavior tests for `rust-llm-tidy`: dry-run and checks-only
//! reporting, failure modes, `--version`, and empty inputs.
//!
//! Every test runs the built CLI binary against a temp file or directory
//! and asserts on its exit code, stdout, and stderr.

use super::{binary, run, run_command, run_dir, temp_dir};
use rstest::rstest;
use std::fs;
use std::process::{Command, Output};

// ── Read-only modes ──────────────────────────────────────────────────────────

/// `--checks-only` still fails on invalid config.
#[test]
fn checks_only_should_fail_for_invalid_config() {
    let (output, _) = preview(
        "//! Module docs.\nfn example() {}\n",
        "lints",
        "include: [",
        "text",
        "--checks-only",
    );

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("config"), "{stderr}");
}

#[rstest]
#[case::defaults("", true)]
#[case::transforms_only("reorder,links", true)]
#[case::mixed("reorder,DOC009", false)]
fn checks_only_should_keep_selected_lints(#[case] include: &str, #[case] expect_doc001: bool) {
    // Arrange
    let source = "pub fn example() {}\n";

    // Act
    let (output, _) = preview(source, include, "{}", "text", "--checks-only");

    // Assert
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("DOC009"), "{stderr}");
    assert_eq!(stderr.contains("DOC001"), expect_doc001, "{stderr}");
}

/// `--checks-only` preserves configured `exclude` groups: an excluded lint
/// stays off without `--include`.
#[test]
fn checks_only_should_preserve_configured_exclude() {
    let config = "perf_hints: []\n\
                  symbol_rules: [{regex: needle, title: Review, message: finding, severity: error}]\n\
                  exclude:\n  - paths: [input.rs]\n    rules: [SYM]";
    let (output, _) = preview(
        "//! Module docs.\nfn example() { needle(); }\n",
        "",
        config,
        "text",
        "--checks-only",
    );

    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("SYM"), "{stderr}");
}

/// `--checks-only` preserves the configured include file scope: files
/// matching no whitelist group run nothing.
#[test]
fn checks_only_should_preserve_configured_include_paths() {
    let config = "include:\n  - paths: [config.yml]\n    rules: [lints]";
    let (output, _) = preview("fn example() {}\n", "", config, "text", "--checks-only");

    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "no findings expected");
}

/// `--checks-only` without `--include` preserves a configured `include`
/// whitelist: only the whitelisted lint runs.
#[test]
fn checks_only_should_preserve_configured_include_rules() {
    let config = "perf_hints: []\n\
                  symbol_rules: [{regex: needle, title: Review, message: finding, severity: error}]\n\
                  include:\n  - paths: [input.rs]\n    rules: [SYM]";
    let (output, _) = preview(
        "//! Module docs.\npub fn example() { needle(); }\n",
        "",
        config,
        "text",
        "--checks-only",
    );

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error[SYM]"), "{stderr}");
    assert!(!stderr.contains("DOC001"), "{stderr}");
}

/// `--checks-only` still rejects unknown rule selections.
#[test]
fn checks_only_should_reject_unknown_rules() {
    let (output, _) = preview(
        "//! Module docs.\nfn example() {}\n",
        "not_a_rule",
        "{}",
        "text",
        "--checks-only",
    );

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unknown op/rule"), "{stderr}");
}

/// `--checks-only` suppresses transform ops even when explicitly included:
/// the run stays read-only, reports no change records, and exits 0.
#[rstest]
#[case::reorder("//! Module docs.\nfn a() {}\nfn b() { a(); }\n", "reorder")]
#[case::visibility("//! Module docs.\npub(crate) mod m { pub fn f() {} }\n", "vis")]
#[case::links(
    "//! Module docs.\n/// See [A](https://example.invalid).\npub struct A;\n",
    "links"
)]
#[case::tables(
    "//! Module docs.\n/// | Name | Value | Description |\n/// | --- | --- | --- |\n/// | a | 1 | first |\n/// | longname | 200 | second item |\npub fn documented() {}\n",
    "tables"
)]
#[case::fences(
    "//! Module docs.\n/// Nested example:\n/// ```text\n/// ```rust\n/// tidy();\n/// ```\n/// ```\npub fn documented() {}\n",
    "fences"
)]
#[case::spacing(
    "//! Module docs.\n/// An item.\npub struct Packed {\n    /// d a.\n    a: u32,\n    /// d b.\n    b: u32,\n}\n",
    "spacing"
)]
fn checks_only_should_suppress_included_transforms(#[case] source: &str, #[case] op: &str) {
    let (output, consumed) = preview(source, op, "{}", "text", "--checks-only");

    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(consumed, source.as_bytes(), "source must stay unchanged");
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("success["),
        "suppressed {op} must not report change records: {stderr}"
    );
}

/// A whitelisted transform op stays suppressed under `--checks-only` while
/// whitelisted lints still run.
#[test]
fn checks_only_should_suppress_whitelisted_transforms() {
    let config = "include:\n  - paths: [input.rs]\n    rules: [links, DOC001]";
    let source =
        "//! Module docs.\n/// See [A](https://example.invalid).\npub fn documented() {}\n";
    let (output, consumed) = preview(source, "", config, "text", "--checks-only");

    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(consumed, source.as_bytes());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("success["), "links must not run: {stderr}");
}

// ── --dry-run ─────────────────────────────────────────────────────

#[test]
fn dry_run_should_preserve_lint_failure_when_edits_are_needed() {
    let source = "pub fn a() {}\npub fn b() { a(); }\n";

    let (output, consumed) = preview(source, "reorder,DOC001", "{}", "json", "--dry-run");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(consumed, source.as_bytes());
    assert!(String::from_utf8_lossy(&output.stderr).contains("found 2 error(s)"));
    let records: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert!(records.iter().any(|record| record["severity"] == "success"));
}

/// Preview reports needed edits or processing failures without writing source.
#[rstest]
#[case::clean("fn a() {}\n", "reorder", 0, None, None)]
#[case::empty("", "reorder", 0, None, None)]
#[case::reorder(
    "fn a() {}\nfn b() { a(); }\n",
    "reorder",
    1,
    Some("REORDER"),
    Some("dry-run found proposed transformations")
)]
#[case::crlf_reorder(
    "fn a() {}\r\nfn b() { a(); }\r\n",
    "reorder",
    1,
    Some("REORDER"),
    Some("dry-run found proposed transformations")
)]
#[case::visibility(
    "pub(crate) mod m { pub fn f() {} }\n",
    "vis",
    1,
    Some("VIS"),
    Some("dry-run found proposed transformations")
)]
#[case::links(
    "/// See [A](https://example.invalid).\npub struct A;\n",
    "links",
    1,
    Some("FIX"),
    Some("dry-run found proposed transformations")
)]
#[case::parse_failure(
    "not valid rust {{{",
    "reorder",
    1,
    None,
    Some("failed to process 1 file(s)")
)]
fn dry_run_should_report_status_without_writing_source(
    #[case] source: &str,
    #[case] rule: &str,
    #[values("text", "json")] mode: &str,
    #[case] exit: i32,
    #[case] change_code: Option<&str>,
    #[case] failure: Option<&str>,
) {
    let (output, consumed) = preview(source, rule, "{}", mode, "--dry-run");

    assert_eq!(output.status.code(), Some(exit), "{output:?}");
    assert_eq!(consumed, source.as_bytes());
    let stderr = String::from_utf8_lossy(&output.stderr);
    if let Some(failure) = failure {
        assert!(stderr.contains(failure), "{stderr}");
    }

    if mode == "json" {
        let records: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(records.len(), usize::from(change_code.is_some()));
        if let Some(code) = change_code {
            assert_eq!(records[0]["code"], code);
            assert_eq!(records[0]["severity"], "success");
        }
    } else {
        assert!(output.stdout.is_empty());
        if let Some(code) = change_code {
            assert!(stderr.contains(&format!("success[{code}]")), "{stderr}");
            assert!(!stderr.contains(source), "must not echo source: {stderr}");
        }
    }
}

/// An empty directory is accepted and produces no output.
#[test]
fn empty_directory_should_run_cleanly() {
    let dir = temp_dir();
    fs::create_dir(&dir).unwrap();

    let (stdout, stderr, exit) = run_dir(&dir, &[]);
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(exit, 0, "empty directory should exit successfully");
    assert!(
        stdout.is_empty(),
        "stdout should be empty for empty directory"
    );
    assert!(stderr.is_empty(), "stderr should be empty on success");
}

/// Safety check: parse-invalid source must cause an error exit.
/// We verify that rust-llm-tidy exits non-zero when given a non-Rust file.
#[test]
fn invalid_source_should_abort_with_error() {
    let source = "not valid rust {{{";

    let (_stdout, stderr, exit) = run(source, &[]);

    assert_ne!(exit, 0, "rust-llm-tidy should exit non-zero on parse error");
    assert!(!stderr.is_empty(), "stderr should contain error message");
}

/// A non-existent path is rejected with an error exit.
#[test]
fn nonexistent_path_should_fail_with_error() {
    // Arrange
    let dir = tempfile::tempdir().unwrap();
    let nonexistent = dir.path().join("missing.rs"); // <- never created

    // Act
    let output = run_command(&["--include", "reorder"], &nonexistent); // <- missing path

    // Assert
    assert!(
        !output.status.success(), // <- path rejected
        "non-existent path should exit non-zero"
    );
    assert!(
        !String::from_utf8_lossy(&output.stderr).is_empty(),
        "stderr should report the missing path"
    );
}

/// Both modes report only the selected lint without writing source.
#[rstest]
#[case::warning("warning", 0)]
#[case::hint("hint", 0)]
#[case::reminder("reminder", 0)]
#[case::error("error", 1)]
fn preview_should_fail_only_for_error_findings(
    #[case] severity: &str,
    #[values("--checks-only", "--dry-run")] flag: &str,
    #[values("text", "json")] mode: &str,
    #[case] exit: i32,
) {
    // Arrange
    let source = "fn f() { needle(); }\n";
    let config = format!(
        "perf_hints: []\nsymbol_rules: [{{regex: needle, title: Review, message: finding, severity: {severity}}}]"
    );

    // Act
    let (output, consumed) = preview(source, "SYM", &config, mode, flag);

    // Assert
    assert_eq!(output.status.code(), Some(exit), "{output:?}");
    assert_eq!(consumed, source.as_bytes(), "source must stay unchanged");
    if mode == "json" {
        let records: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0]["severity"], severity);
        assert_eq!(records[0]["code"], "SYM");
    } else {
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(&format!("{severity}[SYM]")), "{stderr}");
    }
}

/// Run a read-only mode with isolated config and return the file's final bytes.
fn preview(source: &str, rule: &str, config: &str, mode: &str, flag: &str) -> (Output, Vec<u8>) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("input.rs");
    fs::write(&path, source).unwrap();
    fs::write(directory.path().join("config.yml"), config).unwrap();

    let output = Command::new(binary())
        .current_dir(directory.path())
        .env_remove("RUST_LLM_TIDY_DIFF_BASE")
        .args([
            "--config",
            "config.yml",
            "--all-lines",
            "--output-mode",
            mode,
            "input.rs",
        ])
        .args(
            rule.split(',')
                .filter(|rule| !rule.is_empty())
                .flat_map(|rule| ["--include", rule]),
        )
        .arg(flag)
        .output()
        .unwrap();

    (output, fs::read(path).unwrap())
}

/// `--version` prints the CLI package version for release identification.
#[test]
fn version_should_print_package_version() {
    let output = Command::new(binary()).arg("--version").output().unwrap();

    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        format!("rust-llm-tidy {}", env!("CARGO_PKG_VERSION"))
    );
}
