//! No-args git discovery: which files a bare `rust-llm-tidy` run picks up.

use super::{git, init_repo, run, run_json, sorted_paths};
use rstest::rstest;
use std::fs;
use tempfile::TempDir;

/// No args + only a deleted file -> nothing to do, exit 0.
#[test]
fn no_args_empty_diff_succeeds() {
    // Arrange
    let dir = match tracked_file("a.rs", "fn a() {}\n") {
        Some(dir) => dir,
        None => return,
    };

    let repo = dir.path();

    // Delete the only file (deletions are skipped by --diff-filter=ACMR).
    fs::remove_file(repo.join("a.rs")).unwrap();

    // Act
    let out = run(repo, &["--no-config"]);

    // Assert
    assert!(
        out.status.success(),
        "empty diff must succeed (0 files processed): {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Empty diff still fails when the config is invalid.
///
/// Config validation runs up front, before the empty-list short-circuit
/// (REQ-006 half: "config still validated up front").
#[test]
fn no_args_empty_diff_with_bad_config_errors() {
    // Arrange
    let dir = match tracked_file("a.rs", "fn a() {}\n") {
        Some(dir) => dir,
        None => return,
    };

    let repo = dir.path();

    // Empty diff: delete the only file (deletions skipped by --diff-filter=ACMR).
    fs::remove_file(repo.join("a.rs")).unwrap();
    let cfg = repo.join(".rust-llm-tidy.yml");

    // include + exclude both present -> config-load error.
    fs::write(
        &cfg,
        "include:\n  - rules: [tables]\nexclude:\n  - rules: [reorder]\n",
    )
    .unwrap();

    // Act
    let out = run(repo, &["--config", cfg.to_str().unwrap()]);

    // Assert
    assert!(
        !out.status.success(),
        "empty diff must still hard-fail on an invalid config: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// No args from nested cwd + relative diff -> root-level tracked file is processed.
#[test]
fn no_args_nested_cwd_ignores_relative_diff_config() {
    // Arrange
    let dir = match tracked_file("a.rs", "fn a() {}\n") {
        Some(dir) => dir,
        None => return,
    };

    let repo = dir.path();
    fs::write(repo.join("a.rs"), "fn a() {}\nfn b() { a(); }\n").unwrap();
    git(repo, &["config", "diff.relative", "true"]);
    let nested = repo.join("nested");
    fs::create_dir_all(&nested).unwrap();

    // Act
    let out = run(&nested, &["--no-config", "--include", "reorder"]);

    // Assert
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let actual = fs::read_to_string(repo.join("a.rs")).unwrap();
    assert!(actual.find("fn b").unwrap() < actual.find("fn a").unwrap());
}

/// No args outside a git repo -> non-zero exit, helpful stderr.
#[test]
fn no_args_not_in_repo_errors() {
    // Arrange
    let dir = tempfile::tempdir().unwrap();

    // Act
    let out = run(dir.path(), &["--no-config"]);

    // Assert
    assert!(
        !out.status.success(),
        "no args + not in a repo must exit non-zero"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !stderr.is_empty(),
        "stderr should tell the user to pass paths: {stderr}"
    );
}

/// No args + uncommitted change -> file is tidied in place via the default
/// command.
#[test]
fn no_args_processes_git_diff() {
    // Arrange
    let file = "a file 'quoted'.rs";
    let dir = match tracked_file(file, "fn b() { a(); }\nfn a() {}\n") {
        Some(dir) => dir,
        None => return,
    };

    let repo = dir.path();

    // Stage an unsorted change: callee-first is non-standard.
    fs::write(repo.join(file), "fn a() {}\nfn b() { a(); }\n").unwrap();
    git(repo, &["add", file]);

    // Act
    let out = run(repo, &["--no-config", "--include", "reorder"]);

    // Assert
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let actual = fs::read_to_string(repo.join(file)).unwrap();
    assert!(actual.find("fn b").unwrap() < actual.find("fn a").unwrap()); // caller first
}

/// No-args git-diff mode selects changed files of newly allowed extensions.
///
/// Extensions: `.py`, `.cs`, `.markdown`, matched case-insensitively
/// through the same allowed list. A follow-up run finds nothing left to
/// change.
#[test]
fn no_args_selects_newly_allowed_extensions() {
    // Arrange
    let dir = match init_repo() {
        Some(dir) => dir,
        None => return,
    };

    let repo = dir.path();
    let py = repo.join("notes.py");
    let cs = repo.join("Doc.CS");
    let md = repo.join("README.MARKDOWN");
    fs::write(&py, "# | a | b |\n# | --- | --- |\n# | 1 | 22 |\n").unwrap();
    fs::write(&cs, "// | a | b |\n// | --- | --- |\n// | 1 | 22 |\n").unwrap();
    fs::write(&md, "| a | b |\n| --- | --- |\n| 1 | 22 |\n").unwrap();
    git(repo, &["add", "."]);

    // Act
    let out = run(repo, &["--no-config", "--include", "tables"]);

    // Assert
    assert!(
        out.status.success(),
        "git-diff must allow .py/.CS/.MARKDOWN: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    for name in ["notes.py", "Doc.CS", "README.MARKDOWN"] {
        assert!(
            stderr.contains(name),
            "{name} must be selected and table-fixed: {stderr}"
        );
    }

    assert_eq!(
        stderr.matches("tables were aligned").count(),
        3,
        "each staged file must report one table fix: {stderr}"
    );

    // The fixes are in place, so a second no-args run finds nothing.
    let out = run(repo, &["--no-config", "--include", "tables"]);
    assert!(
        out.status.success(),
        "second git-diff run should succeed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !String::from_utf8_lossy(&out.stderr).contains("success[FIX]"),
        "second run must emit zero change records"
    );
}

/// A staged `.MD`/`.RS` change is selected by the no-args git-diff path,
/// so the allowed-extension match is case-insensitive there too.
#[test]
fn no_args_selects_uppercase_extension_variants() {
    // Arrange
    let dir = match init_repo() {
        Some(dir) => dir,
        None => return,
    };

    let repo = dir.path();
    fs::write(repo.join("lib.RS"), "fn b() { a(); }\nfn a() {}\n").unwrap();
    fs::write(
        repo.join("README.MD"),
        "| Name | Value |\n| --- | --- |\n| a | 1 |\n| long | 2 |\n",
    )
    .unwrap();
    git(repo, &["add", "."]);
    git(repo, &["commit", "--quiet", "-m", "init"]);

    // Stage an unsorted change on `.RS` (caller-before-callee is standard).
    fs::write(repo.join("lib.RS"), "fn a() {}\nfn b() { a(); }\n").unwrap();
    git(repo, &["add", "lib.RS"]);

    // Stage an unaligned table change on `.MD`.
    fs::write(
        repo.join("README.MD"),
        "| Name | Value |\n| --- | --- |\n| a        | 1   |\n",
    )
    .unwrap();
    git(repo, &["add", "README.MD"]);

    // Act
    let out = run(
        repo,
        &["--no-config", "--include", "reorder", "--include", "tables"],
    );

    // Assert
    assert!(
        out.status.success(),
        "git-diff must allow .RS/.MD variants: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("success[REORDER]"),
        "staged .RS must be selected and reordered: {stderr}"
    );
    assert!(
        stderr.contains("success[FIX]"),
        "staged .MD must be selected and table-fixed: {stderr}"
    );
}

/// Untracked files are discovered repo-wide from any cwd, not only under the
/// invocation directory, and keep repo-root spelling.
#[test]
fn no_args_should_discover_repo_wide_untracked_files_from_any_cwd() {
    // Arrange
    let dir = match tracked_file("baseline.rs", "fn a() {}\n") {
        Some(dir) => dir,
        None => return,
    };

    let repo = dir.path();
    let nested = repo.join("nested");
    let sibling = repo.join("sibling");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir_all(&sibling).unwrap();
    for name in ["root_new.rs", "nested/new.rs", "sibling/new.rs"] {
        fs::write(repo.join(name), "#[test]\nfn summarised() {}\n").unwrap();
    }

    let args = ["--no-config", "--include", "TEST002", "--json"];

    // Act
    let root_paths = sorted_paths(&run(repo, &args));
    let nested_paths = sorted_paths(&run(&nested, &args));

    // Assert
    assert_eq!(root_paths, nested_paths, "cwd must not change discovery");
    assert_eq!(root_paths.len(), 3, "{root_paths:?}");
    for suffix in ["root_new.rs", "nested/new.rs", "sibling/new.rs"] {
        assert!(
            root_paths.iter().any(|path| path.ends_with(suffix)),
            "{suffix} missing from {root_paths:?}"
        );
    }
}

/// No-args discovery is the git diff plus untracked files: an unchanged
/// tracked file stays invisible while an untracked file is selected.
///
/// The `--all-lines` cases remove line gating, so a mistakenly discovered
/// unchanged file would report and fail the run.
#[rstest]
#[case::unchanged_tracked("tracked.rs", false, false)]
#[case::untracked("new.rs", false, true)]
#[case::unchanged_tracked_all_lines("tracked.rs", true, false)]
#[case::untracked_all_lines("new.rs", true, true)]
fn no_args_should_discover_untracked_but_not_unchanged_files(
    #[case] name: &str,
    #[case] all_lines: bool,
    #[case] discovered: bool,
) {
    // Arrange
    let dir = match tracked_file("tracked.rs", "#[test]\nfn summarised() {}\n") {
        Some(dir) => dir,
        None => return,
    };

    let repo = dir.path();
    if name != "tracked.rs" {
        fs::write(repo.join(name), "#[test]\nfn summarised() {}\n").unwrap();
    }

    let mut args = vec!["--no-config", "--include", "TEST002", "--json"];
    if all_lines {
        args.push("--all-lines");
    }

    // Act
    let findings = run_json(repo, &args);

    // Assert
    assert_eq!(findings.len(), usize::from(discovered), "{findings:?}");
}

/// Untracked files honour `.gitignore` under the default `--exclude-standard`.
#[rstest]
#[case::untracked("new.rs", true)]
#[case::ignored("ignored.rs", false)]
fn no_args_should_exclude_ignored_untracked_files(#[case] name: &str, #[case] discovered: bool) {
    // Arrange
    let dir = match tracked_file(".gitignore", "ignored.rs\n") {
        Some(dir) => dir,
        None => return,
    };

    let repo = dir.path();
    fs::write(repo.join(name), "#[test]\nfn summarised() {}\n").unwrap();

    // Act
    let findings = run_json(repo, &["--no-config", "--include", "TEST002", "--json"]);

    // Assert
    assert_eq!(findings.len(), usize::from(discovered), "{findings:?}");
}

fn tracked_file(name: &str, contents: &str) -> Option<TempDir> {
    let dir = init_repo()?;
    fs::write(dir.path().join(name), contents).unwrap();
    git(dir.path(), &["add", name]);
    git(dir.path(), &["commit", "--quiet", "-m", "init"]);
    Some(dir)
}
