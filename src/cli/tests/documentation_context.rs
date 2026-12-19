//! TEXT010 documentation reminders for changed files discovered through Git.

use super::{baseline_repo, git, run_json};
use rstest::rstest;
use std::fs;
use tempfile::TempDir;

const BASELINE: &str = "# Title\n\nBaseline.\n";
const CHECK: &[&str] = &["--include", "TEXT010", "--json"];
const CURRENT: &str = "# Title\n\nIntro.\n\nMore.\n";

#[rstest]
#[case::readme("README.MD", false, "README filename")]
#[case::docs("docs/setup.md", false, "file is under docs/")]
#[case::marker("guide.md", true, "nearby mkdocs.yml")]
fn reminder_should_anchor_at_the_first_changed_line(
    #[case] target: &str,
    #[case] mkdocs: bool,
    #[case] reason: &str,
) {
    // Arrange
    let dir = edited_document(target, mkdocs);

    // Act
    let findings = run_json(dir.path(), CHECK);

    // Assert
    assert_eq!(findings.len(), 1, "{findings:?}");
    let finding = &findings[0];
    assert_eq!(finding["code"], "TEXT010");
    assert_eq!(finding["severity"], "ai_reminder");
    assert_eq!(finding["line"], 3);
    assert_eq!(finding["item_kind"], "file");
    assert!(
        finding["message"].as_str().unwrap().contains(reason),
        "{finding}"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join(target)).unwrap(),
        CURRENT
    );
}

#[rstest]
#[case::untracked(false)]
#[case::staged(true)]
fn reminder_should_cover_new_documentation_files(#[case] staged: bool) {
    // Arrange
    let dir = baseline_repo(&[]);
    let repo = dir.path();
    fs::create_dir(repo.join("docs")).unwrap();
    fs::write(repo.join("docs/new-guide.md"), "# New\n\nBody text.\n").unwrap();
    if staged {
        git(repo, &["add", "docs/new-guide.md"]);
    }

    // Act
    let findings = run_json(repo, CHECK);

    // Assert
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0]["line"], 1);
    assert!(
        findings[0]["message"]
            .as_str()
            .unwrap()
            .contains("file is under docs/"),
        "{findings:?}"
    );
}

#[rstest]
#[case::all_lines(&["--include", "TEXT010", "--all-lines", "--json"], Some(1))]
#[case::excluded(&["--include", "TEXT010", "--exclude", "TEXT010", "--json"], None)]
#[case::unrelated_rule(&["--include", "TEXT002", "--json"], None)]
fn reminder_should_follow_all_lines_and_rule_selection(
    #[case] args: &[&str],
    #[case] expected_line: Option<u64>,
) {
    // Arrange
    let dir = edited_document("README.MD", false);

    // Act
    let findings = run_json(dir.path(), args);

    // Assert
    assert_eq!(
        findings.len(),
        usize::from(expected_line.is_some()),
        "{findings:?}"
    );
    if let Some(line) = expected_line {
        assert_eq!(findings[0]["line"], line);
    }
}

fn edited_document(target: &str, mkdocs: bool) -> TempDir {
    let mut files = vec![(target, BASELINE)];
    if mkdocs {
        files.push(("mkdocs.yml", "site_name: docs\n"));
    }

    let dir = baseline_repo(&files);
    fs::write(dir.path().join(target), CURRENT).unwrap();
    dir
}
