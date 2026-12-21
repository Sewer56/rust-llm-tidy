//! MOD004 hints for C# namespaces across files and projects.
//!
//! MOD004 measures namespace references across the project closure.
//! Cross-file tests spawn the CLI binary directly on the fixture
//! projects, mirroring the DOC002 pattern.

use crate::common::binary;
use crate::manifest_dir;
use crate::unix_separators;
use std::process::Command;

/// Unrelated projects measure namespaces separately: a shared
/// `App.Core` name with different callers flags once per project
/// instead of silencing each other.
#[test]
fn csharp_mod004_should_flag_each_project_when_two_projects_share_a_namespace() {
    let root = manifest_dir().join("tests/fixtures/doc/csharp/mod004_two_projects");

    let mut command = Command::new(binary());
    command
        .args(["--no-config", "--include", "MOD004"])
        .arg(&root);

    let output = command.output().unwrap();

    // Hint paths anchor inside each project, so normalize separators first.
    let stderr = unix_separators(&String::from_utf8_lossy(&output.stderr));

    assert!(
        output.status.success(),
        "hints never fail the run:\n{stderr}"
    );
    assert_eq!(stderr.matches("hint[MOD004]").count(), 2, "{stderr}");
    assert_eq!(
        stderr
            .matches("If only one feature uses a namespace")
            .count(),
        1,
        "{stderr}"
    );
    assert!(
        stderr.contains(
            "p1/Caller.cs:7: hint[MOD004]: Only `App.Run` uses `App.Core` (1 reference)."
        ),
        "{stderr}"
    );
    assert!(
        stderr.contains(
            "p2/Caller.cs:7: hint[MOD004]: Only `App.Web` uses `App.Core` (1 reference)."
        ),
        "{stderr}"
    );
}

/// Checking one file or both files puts the hint at the same line.
#[test]
fn csharp_mod004_should_flag_sole_caller_namespace_from_single_or_multiple_inputs() {
    let root = manifest_dir().join("tests/fixtures/doc/csharp/mod004_cross_file");
    let caller = root.join("caller/Caller.cs");
    let lib = root.join("lib/Lib.cs");

    for multiple in [false, true] {
        let mut command = Command::new(binary());
        command
            .args(["--no-config", "--include", "MOD004"])
            .arg(&caller);
        if multiple {
            command.arg(&lib);
        }

        let output = command.output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(
            output.status.success(),
            "hints never fail the run:\n{stderr}"
        );
        assert_eq!(stderr.matches("hint[MOD004]").count(), 1, "{stderr}");
        assert!(
            stderr.contains(
                "Caller.cs:7: hint[MOD004]: Only `App.Run` uses `App.Core` (1 reference)."
            ),
            "{stderr}"
        );
        assert!(stderr.contains("(namespace `Core`)"), "{stderr}");
    }
}

/// Excluding MOD004 suppresses the hint without touching the other
/// lints' silence on the fixture.
#[test]
fn csharp_mod004_should_stay_silent_when_excluded() {
    let root = manifest_dir().join("tests/fixtures/doc/csharp/mod004_cross_file");
    let caller = root.join("caller/Caller.cs");

    let mut command = Command::new(binary());
    command.args(["--no-config", "--include", "MOD004", "--exclude", "MOD004"]);
    command.arg(&caller);

    let output = command.output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(output.status.success(), "{stderr}");
    assert!(!stderr.contains("MOD004"), "{stderr}");
}
