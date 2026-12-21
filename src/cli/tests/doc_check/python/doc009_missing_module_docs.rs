//! Missing Python module-docstring diagnostics over the Python fixtures.
//!
//! Every test runs the built CLI binary and asserts on its exit code and
//! stderr diagnostics.

use crate::{python_fixture_dir, run_command};

/// Missing docstrings fail with guidance for placing the docstring first.
#[test]
fn doc009_should_explain_header_writing_when_module_docstring_is_missing() {
    let path = python_fixture_dir().join("doc009_missing_docstring.py");
    let expected = ":1: error[DOC009]: Add a module docstring at the top of the file. (file)";

    let output = run_command(&["--include", "DOC009"], &path);

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_ne!(
        output.status.code().unwrap_or(-1),
        0,
        "a module without a docstring should fail"
    );
    assert!(
        stderr.contains(expected),
        "DOC009 must render its pinned line-1 diagnostic:\n{stderr}"
    );
    assert!(stderr.contains("In Python, put a module docstring first"));
    assert!(stderr.contains("Describe the module's purpose in one sentence"));
    assert_eq!(
        stderr.matches("DOC009").count(),
        1,
        "one finding per module, never per statement:\n{stderr}"
    );
}
