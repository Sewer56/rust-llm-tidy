//! DUP001 compares the working tree against the requested Git baseline.

use super::{baseline_repo, git, run_json};
use rstest::rstest;
use rust_llm_tidy::config::DuplicationConfig;
use std::fs;

const BLOCK: &str = "load();\nclassify();\nrecord();\nflush();\nfinish();\n";
const CHECK: &[&str] = &["input.js", "--include", "DUP001", "--json"];
const DISCOVER: &[&str] = &["--include", "DUP001", "--json"];

// ── Baselines ────────────────────────────────────────────────────────────────

#[test]
fn duplication_should_compare_an_explicit_committed_baseline() {
    // Arrange
    let baseline = before_addition();
    let dir = baseline_repo(&[("input.js", &baseline)]);
    let repo = dir.path();
    fs::write(repo.join("input.js"), repeated()).unwrap();
    git(repo, &["add", "."]);
    git(repo, &["commit", "--quiet", "-m", "addition"]);

    // Act
    let findings = run_json(
        repo,
        &["--diff-base", "HEAD~1", "--include", "DUP001", "--json"],
    );

    // Assert
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0]["line"], baseline.lines().count() + 1);
    assert!(git(repo, &["status", "--porcelain"]).is_empty());
}

#[test]
fn duplication_should_ignore_staged_changes_reverted_in_the_worktree() {
    // Arrange
    let original = repeated();
    let dir = baseline_repo(&[("input.js", &original)]);
    let path = dir.path().join("input.js");
    fs::write(&path, format!("{original}{BLOCK}")).unwrap();
    git(dir.path(), &["add", "input.js"]);
    fs::write(&path, &original).unwrap();

    // Act
    let findings = run_json(dir.path(), CHECK);

    // Assert
    assert!(findings.is_empty(), "{findings:?}");
    assert_eq!(fs::read_to_string(path).unwrap(), original);
}

// ── Working tree ─────────────────────────────────────────────────────────────

#[rstest]
#[case::explicit_untracked(CHECK, false)]
#[case::explicit_staged(CHECK, true)]
#[case::implicit_untracked(DISCOVER, false)]
#[case::implicit_staged(DISCOVER, true)]
fn duplication_should_preserve_new_file_discovery(#[case] args: &[&str], #[case] staged: bool) {
    // Arrange
    let dir = baseline_repo(&[]);
    let repo = dir.path();
    fs::write(repo.join("input.js"), repeated()).unwrap();
    if staged {
        git(repo, &["add", "input.js"]);
    }

    // Act
    let findings = run_json(repo, args);

    // Assert
    assert_eq!(findings.len(), 1, "{findings:?}");
}

#[rstest]
#[case::all_changed("baseline();\n".into(), repeated(), false, 1)]
#[case::historical_edit(repeated(), repeated().replacen("classify();", "classify_new();", 1), false, 0)]
#[case::separated_short_runs(
    format!("{}old_a();\nold_b();\nrecord();\nold_d();\nold_e();\n", before_addition()),
    repeated(), false, 0
)]
#[case::deletion_only(format!("{}remove();\n", repeated()), repeated(), false, 0)]
#[case::empty_diff(repeated(), repeated(), false, 0)]
#[case::all_lines(repeated(), repeated(), true, 1)]
fn duplication_should_query_only_net_changed_runs(
    #[case] baseline: String,
    #[case] current: String,
    #[case] all_lines: bool,
    #[case] count: usize,
) {
    // Arrange
    let dir = baseline_repo(&[("input.js", &baseline)]);
    let path = dir.path().join("input.js");
    fs::write(&path, &current).unwrap();
    let mut args = CHECK.to_vec();
    if all_lines {
        args.push("--all-lines");
    }

    // Act
    let findings = run_json(dir.path(), &args);

    // Assert
    assert_eq!(findings.len(), count, "{findings:?}");
    assert_eq!(fs::read_to_string(path).unwrap(), current);
}

#[test]
fn duplication_should_report_the_added_copy() {
    // Arrange
    let baseline = before_addition();
    let dir = baseline_repo(&[("input.js", &baseline)]);
    let path = dir.path().join("input.js");
    let current = repeated();
    fs::write(&path, &current).unwrap();

    // Act
    let findings = run_json(dir.path(), CHECK);

    // Assert
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0]["line"], baseline.lines().count() + 1);
    assert_eq!(findings[0]["severity"], "reminder");
    assert!(
        findings[0]["message"]
            .as_str()
            .unwrap()
            .contains("Locations: 1-5, 6-10, 11-15.")
    );
    assert_eq!(fs::read_to_string(path).unwrap(), current);
}

fn before_addition() -> String {
    BLOCK.repeat(DuplicationConfig::default().min_occurrences - 1)
}

#[test]
fn duplication_should_respect_ignored_inputs() {
    // Arrange
    let dir = baseline_repo(&[(".gitignore", "ignored.js\n")]);
    fs::write(dir.path().join("ignored.js"), repeated()).unwrap();

    // Act
    let findings = run_json(
        dir.path(),
        &[".", "--all-lines", "--include", "DUP001", "--json"],
    );

    // Assert
    assert!(findings.is_empty(), "{findings:?}");
}

fn repeated() -> String {
    BLOCK.repeat(DuplicationConfig::default().min_occurrences)
}
