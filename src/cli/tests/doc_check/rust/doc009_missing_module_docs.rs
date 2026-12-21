//! DOC009 module files without top-level docs over the Rust fixtures.
//!
//! Every test runs `--include DOC009` on a fixture in
//! `tests/fixtures/doc/rust/` and asserts on its exit code and stderr
//! diagnostics. The shared runner helper lives in `mod.rs`.

use super::{run_command, rust_fixture_dir};

/// Missing headers fail with purpose, shape, and module-root navigation guidance.
#[test]
fn doc009_should_explain_header_writing_when_module_docs_are_missing() {
    let path = rust_fixture_dir().join("doc009_missing_module_docs.rs");
    let expected = ":1: error[DOC009]: Add `//!` or `#![doc = ...]` before the first item. (file)";

    let output = run_command(&["--include", "DOC009"], &path);

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_ne!(
        output.status.code().unwrap_or(-1),
        0,
        "a module file without top-level docs should fail"
    );
    assert!(
        stderr.contains(expected),
        "DOC009 must render its pinned line-1 diagnostic:\n{stderr}"
    );
    assert!(stderr.contains("put `//!` or `#![doc = \"...\"]` before the first item"));
    assert!(stderr.contains("list the main entry points"));
    assert_eq!(
        stderr.matches("DOC009").count(),
        1,
        "one finding per file, never per item:\n{stderr}"
    );
}
