//! Integration tests for the `check` and `all` subcommands of
//! `rust-llm-tidy`.
//!
//! These are kept separate from the reorder integration tests so the
//! documentation-lint behavior is exercised in isolation.
//!
//! Each test runs the built CLI binary against a fixture or temp file and
//! asserts on its exit code and stderr diagnostics.
//!
//! Child modules:
//! - `command_behavior`: `all` fix behavior on markdown files
//! - `comment_lexicons`: comment-family text budgets across languages
//! - `csharp`: C# XML-doc lints over the `.cs` fixtures
//! - `json_output`: `--output-mode json` record contracts
//! - `mod001_module_headers`: MOD001 module-header exclusion acceptance
//! - `mod001_module_size`: cross-language MOD001 acceptance
//! - `mod004_sole_caller`: MOD004 per-crate indexing over a workspace fixture
//! - `mod005_lone_mod`: MOD005 directory layout and read-only hints
//! - `python`: Python lints over the `.py` fixtures
//! - `rust`: Rust lints over the `.rs` fixtures
//!
//! Text-budget and wording modules:
//!
//! - `text001_paragraph_size`: TEXT001 paragraph budgets (markdown, Python)
//! - `text002_line_length`: TEXT002 over-long markdown lines
//! - `text003_sentence_length`: TEXT003 long Python docstring sentences
//! - `text004_header_opener`: TEXT004 three-sentence markdown openers
//! - `text006_verbose_synonyms`: TEXT006 wording hints in markdown
//! - `text007_passive_narration`: TEXT007 narration and passive-voice AI reminders
//! - `text008_list_density`: TEXT008 list budgets and CLI rule selection
//! - `text010_documentation_context`: TEXT010 documentation-context AI reminders
//!
//! The shared setup (diagnostic assertion, runners, and fixture/temp
//! helpers) lives at the bottom of this file.

use common::binary;
use core::sync::atomic::{AtomicU64, Ordering};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Output};

mod command_behavior;
mod comment_lexicons;
mod csharp;
mod forbidden_characters;
mod json_output;
mod mod001_module_headers;
mod mod001_module_size;
mod mod004_sole_caller;
mod mod005_lone_mod;
mod python;
mod rust;
mod text001_paragraph_size;
mod text002_line_length;
mod text003_sentence_length;
mod text004_header_opener;
mod text006_verbose_synonyms;
mod text007_passive_narration;
mod text008_list_density;
mod text010_documentation_context;
// The folder root sits inside `tests/doc_check/`, so the helpers shared by
// every test binary resolve at their sibling path, not under this folder.
#[path = "../common.rs"]
mod common;

static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

// ── Error handling ────────────────────────────────────────────────

/// `all` on a file with doc gaps reports them after reordering.
#[test]
fn all_reports_remaining_doc_gaps() {
    let dir = temp_dir();
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("gap.rs");
    fs::write(&file, "pub fn undocumented() {}\n").unwrap();

    let output = run_command(&[], &file);

    assert!(
        !output.status.success(),
        "all should fail on remaining doc gaps"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("DOC001"),
        "all should report doc gaps, got:\n{stderr}"
    );

    let _ = fs::remove_dir_all(&dir);
}

/// Assert that `stderr` contains the given diagnostic code and optional item
/// name.
fn assert_has_diagnostic(stderr: &str, code: &str, item_name: Option<&str>) {
    // A name in a shared example isn't a finding.
    let marker = format!("[{code}]:");
    assert!(
        stderr
            .lines()
            .any(|line| line.contains(&marker) && item_name.is_none_or(|name| line.contains(name))),
        "missing {code} for {item_name:?}:\n{stderr}"
    );
}

/// A non-existent path is rejected.
#[test]
fn check_nonexistent_path_fails() {
    let nonexistent = std::env::temp_dir().join(format!(
        "rust-llm-tidy-lint-missing-{}-{}.rs",
        std::process::id(),
        TEST_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));

    let output = run_command(&["--include", "lints"], &nonexistent);

    assert!(
        !output.status.success(),
        "non-existent path should exit non-zero"
    );
}

// ── Directory recursion ───────────────────────────────────────────

/// `check` descends into directories recursively.
#[test]
fn check_recursive_directory() {
    let dir = temp_dir();
    let sub = dir.join("sub");
    fs::create_dir_all(&sub).unwrap();

    // Clean file at the root.
    fs::copy(rust_fixture_dir().join("clean.rs"), dir.join("clean.rs")).unwrap();

    // Undocumented file in a nested dir.
    fs::write(sub.join("dirty.rs"), "pub fn dirty() {}\n").unwrap();

    let output = run_command(&["--include", "lints"], &dir);

    assert!(
        !output.status.success(),
        "directory with missing docs should fail"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("DOC001") && stderr.contains("dirty.rs"),
        "should flag the nested undocumented file, got:\n{stderr}"
    );

    let _ = fs::remove_dir_all(&dir);
}

// ── Helpers ───────────────────────────────────────────────────────

/// The directory holding the default-run mixed-language fixtures.
fn defaults_fixture_dir() -> PathBuf {
    fixture_dir().join("defaults")
}

// ── `all` subcommand ──────────────────────────────────────────────

/// A lint-clean file still fails preview when its declarations need reordering.
#[test]
fn dry_run_should_fail_when_lint_clean_source_needs_reordering() {
    let path = rust_fixture_dir().join("clean.rs");
    let output = run_command(&["--dry-run"], &path);

    assert!(
        !output.status.success(),
        "dry-run must fail for proposed reordering: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("success[REORDER]"));
}

/// The directory holding the Rust lint fixtures.
fn rust_fixture_dir() -> PathBuf {
    fixture_dir().join("rust")
}

/// The directory holding fix fixtures.
fn fix_fixture_dir() -> PathBuf {
    manifest_dir().join("tests").join("fixtures").join("fix")
}

/// A markdown paragraph over 240 chars built from short (under-80) lines, so
/// only TEXT001 fires on it.
fn oversized_paragraph_md() -> String {
    let lines: String = (0..10)
        .map(|i| format!("sentence number {i} carries some filler text\n"))
        .collect();
    format!("# Title\n\n{lines}\nTrailer.\n")
}

/// The reorder fixture root; callers join the language dir (`rust` or
/// `csharp`) before the fixture name.
fn reorder_fixture_dir() -> PathBuf {
    manifest_dir()
        .join("tests")
        .join("fixtures")
        .join("reorder")
}

/// Run `rust-llm-tidy --include lints` on a lexicon-family fixture and
/// return its (stderr, exit_code).
fn run_lexicon_fixture(name: &str) -> (String, i32) {
    let path = fixture_dir().join(name);
    let output = run_command(&["--include", "lints"], &path);
    (
        String::from_utf8_lossy(&output.stderr).to_string(),
        output.status.code().unwrap_or(-1),
    )
}

/// Run `rust-llm-tidy --include lints` on a Python fixture and return its
/// (stderr, exit_code).
fn run_python_fixture(name: &str) -> (String, i32) {
    let path = python_fixture_dir().join(name);
    let output = run_command(&["--include", "lints"], &path);
    (
        String::from_utf8_lossy(&output.stderr).to_string(),
        output.status.code().unwrap_or(-1),
    )
}

/// Build `rust-llm-tidy <args> <path>` and run it, returning captured output.
fn run_command(args: &[&str], path: &Path) -> Output {
    let mut cmd = Command::new(binary());
    cmd.args(["--no-config", "--all-lines"])
        .args(args)
        .arg(path);
    cmd.output()
        .unwrap_or_else(|e| panic!("failed to spawn rust-llm-tidy on {}: {e}", path.display()))
}

/// The directory holding the Python lint fixtures.
fn python_fixture_dir() -> PathBuf {
    fixture_dir().join("python")
}

/// The directory holding the shared, cross-language lint fixtures.
fn fixture_dir() -> PathBuf {
    manifest_dir().join("tests").join("fixtures").join("doc")
}

/// Return `CARGO_MANIFEST_DIR` for resolving fixture paths.
fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Run MOD003 on hermetic source with an explicit, empty configuration.
fn run_qualified_path_source(source: &str, extension: &str) -> (String, i32) {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join(".rust-llm-tidy.yml");
    let path = directory.path().join(format!("example.{extension}"));
    fs::write(&config, "{}\n").unwrap();
    fs::write(&path, source).unwrap();

    let output = Command::new(binary())
        .arg("--config")
        .arg(config)
        .args(["--include", "MOD003"])
        .arg(&path)
        .output()
        .unwrap_or_else(|e| panic!("failed to spawn rust-llm-tidy on {}: {e}", path.display()));
    (
        String::from_utf8_lossy(&output.stderr).to_string(),
        output.status.code().unwrap_or(-1),
    )
}

/// Writes `content` to a numbered temp `.md` file and returns its path.
fn temp_md(content: &str) -> PathBuf {
    let path = temp_file("md");
    fs::write(&path, content).unwrap();
    path
}

/// Create a numbered temporary file path with the given extension.
fn temp_file(ext: &str) -> PathBuf {
    let seq = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = process::id();
    std::env::temp_dir().join(format!("rust-llm-tidy-all-{}-{}.{}", pid, seq, ext))
}

/// Write `content` to `rel` (a relative path inside a fresh temp dir)
/// and return the file's path; parent directories are created.
fn temp_named_file(rel: &str, content: &str) -> PathBuf {
    let path = temp_dir().join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, content).unwrap();
    path
}

/// Create a numbered temporary directory.
fn temp_dir() -> PathBuf {
    let seq = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = process::id();
    std::env::temp_dir().join(format!("rust-llm-tidy-lint-dir-{}-{}", pid, seq))
}

/// A markdown file whose line 1 carries a narration marker and line 2 a
/// passive construction, so both TEXT007 classes are observable.
fn text007_marker_and_passive_md() -> String {
    "This no longer panics.\nErrors are returned by the scanner.\n".to_string()
}

/// Rewrite path separators in CLI diagnostics to `/`.
///
/// The CLI reports native separators, so assertions anchoring on
/// fixture-relative paths must spell them Unix-style on every platform.
fn unix_separators(stderr: &str) -> String {
    stderr.replace('\\', "/")
}
