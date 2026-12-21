//! Test Git file discovery and changed-line reporting in isolated repositories.

use common::binary;
use rstest::rstest;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::{TempDir, tempdir};

mod no_args;
// The folder root sits inside `tests/git_diff/`, so the sibling modules
// resolve at their `tests/` paths, not under this folder.
#[path = "../common.rs"]
mod common;
#[path = "../documentation_context.rs"]
mod documentation_context;
#[path = "../duplication.rs"]
mod duplication;

#[rstest]
#[case::new_token("long", "3", "PERF002", false, 2)]
#[case::size_only("int", "4", "PERF002", false, 0)]
#[case::all_override("int", "4", "PERF002", true, 2)]
#[case::independent_perf001("long", "3", "PERF001", true, 2)]
#[case::both_codes("long", "3", "PERF001,PERF002", true, 3)]
#[case::custom_array("long", "3", "", true, 1)]
fn array_reminders_should_respect_code_selection_and_changed_anchor(
    #[case] element: &str,
    #[case] size: &str,
    #[case] codes: &str,
    #[case] all_lines: bool,
    #[case] count: usize,
) {
    // Arrange
    let dir = init_repo().expect("Git is required for array reminder acceptance");
    let repo = dir.path();
    fs::write(
        repo.join(".rust-llm-tidy.yml"),
        format!(
            concat!(
                "perf_hints: [{}]\n",
                "symbol_rules:\n",
                "  - symbol: new[]\n    extensions: [cS]\n    array_kind: any\n",
                "    title: Custom array\n    message: custom array reminder\n"
            ),
            codes
        ),
    )
    .unwrap();
    let source = |element, size| {
        format!(
            "class C {{ void M() {{\nvar a = new {element}[\n{size}];\nvar b = new List<int>();\n}} }}\n"
        )
    };

    fs::write(repo.join("input.CS"), source("int", "3")).unwrap();
    git(repo, &["add", "."]);
    git(repo, &["commit", "--quiet", "-m", "baseline"]);
    fs::write(repo.join("input.CS"), source(element, size)).unwrap();
    let mut args = vec!["--json", "--diff-base", "HEAD", "--include", "SYM"];
    if all_lines {
        args.push("--all-lines");
    }

    // Act
    let records = run_json(repo, &args);

    // Assert
    assert_eq!(records.len(), count, "{records:?}");
    assert!(
        records
            .iter()
            .all(|record| record["severity"] == "reminder")
    );
    assert_eq!(
        fs::read_to_string(repo.join("input.CS")).unwrap(),
        source(element, size)
    );
}

#[test]
fn no_paths_should_reject_bad_explicit_baseline_without_selected_files() {
    // Arrange
    let dir = init_repo().expect("Git is required for baseline acceptance");
    let repo = dir.path();
    fs::write(repo.join(".rust-llm-tidy.yml"), "extensions: [rs]").unwrap();
    git(repo, &["add", "."]);
    git(repo, &["commit", "--quiet", "-m", "baseline"]);

    // Act
    let output = run(
        repo,
        &["--diff-base", "missing-reference", "--include", "links"],
    );

    // Assert
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("explicit baseline"));
}

#[rstest]
#[case::flag(Some("HEAD~1"), None)]
#[case::environment(None, Some("HEAD~1"))]
#[case::flag_wins(Some("HEAD~1"), Some("missing-reference"))]
fn no_paths_should_report_committed_reminders_against_explicit_baseline(
    #[case] flag: Option<&str>,
    #[case] environment: Option<&str>,
) {
    // Arrange
    let dir = baseline_repo(&[("input.rs", "fn f() {}\n")]);
    let repo = dir.path();
    fs::write(repo.join("input.rs"), "fn f() { Vec::new(); }\n").unwrap();
    git(repo, &["add", "input.rs"]);
    git(repo, &["commit", "--quiet", "-m", "change"]);
    assert!(git(repo, &["status", "--porcelain"]).is_empty());

    let mut command = Command::new(binary());
    command
        .current_dir(repo)
        .args(["--include", "SYM", "--json"])
        .env_remove("RUST_LLM_TIDY_DIFF_BASE");
    if let Some(flag) = flag {
        command.args(["--diff-base", flag]);
    }

    if let Some(environment) = environment {
        command.env("RUST_LLM_TIDY_DIFF_BASE", environment);
    }

    // Act
    let records = json_findings(&command.output().unwrap());

    // Assert
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["code"], "SYM");
    assert_eq!(records[0]["title"], "PERF001: API performance reminder");
    assert_eq!(records[0]["severity"], "reminder");
}

/// Sorted paths from a successful `--json` run.
fn sorted_paths(output: &Output) -> Vec<String> {
    let findings = json_findings(output);
    let mut paths: Vec<String> = findings
        .iter()
        .map(|finding| {
            finding["path"]
                .as_str()
                .expect("path is a string")
                .to_owned()
        })
        .collect();
    paths.sort();
    paths
}

/// TEST002 reports only when a test's declaration line is in the diff.
///
/// A body-only edit leaves the declaration line unchanged and stays silent;
/// an added test produces a finding; `--all-lines` audits unchanged tests too.
#[rstest]
#[case::body_only("#[test]\nfn summarised() {\n    assert!(false);\n}\n", false, vec![])]
#[case::added_test(
    "#[test]\nfn summarised() {\n    assert!(false);\n}\n\n#[test]\nfn added() {}\n",
    false,
    vec![6]
)]
#[case::all_lines(
    "#[test]\nfn summarised() {\n    assert!(false);\n}\n\n#[test]\nfn added() {}\n",
    true,
    vec![1, 6]
)]
fn test002_should_gate_on_the_declaration_line(
    #[case] current: &str,
    #[case] all_lines: bool,
    #[case] expected_lines: Vec<usize>,
) {
    // Arrange
    let dir = baseline_repo(&[(
        "input.rs",
        "#[test]\nfn summarised() {\n    assert!(true);\n}\n",
    )]);
    let repo = dir.path();
    let path = repo.join("input.rs");
    fs::write(&path, current).unwrap();
    git(repo, &["add", "input.rs"]);
    git(repo, &["commit", "--quiet", "-m", "change"]);

    let mut args = vec!["--diff-base", "HEAD~1", "--include", "TEST002", "--json"];
    if all_lines {
        args.push("--all-lines");
    }

    // Act
    let findings = run_json(repo, &args);

    // Assert
    let lines: Vec<usize> = findings
        .iter()
        .map(|finding| finding["line"].as_u64().unwrap() as usize)
        .collect();
    assert_eq!(lines, expected_lines, "{findings:?}");
    assert!(
        findings
            .iter()
            .all(|finding| finding["code"] == "TEST002" && finding["severity"] == "reminder"),
        "{findings:?}"
    );
}

fn run_json(repo: &Path, args: &[&str]) -> Vec<serde_json::Value> {
    json_findings(&run(repo, args))
}

fn run(current_dir: &Path, args: &[&str]) -> Output {
    Command::new(binary())
        .current_dir(current_dir)
        .args(args)
        .output()
        .expect("failed to spawn")
}

// ── Git fixtures ────────────────────────────────────────────────────────────

fn baseline_repo(files: &[(&str, &str)]) -> TempDir {
    let dir = init_repo().expect("Git is required for baseline tests");
    let repo = dir.path();
    fs::write(repo.join(".rust-llm-tidy.yml"), "{}\n").unwrap();
    for (name, contents) in files {
        let path = repo.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    git(repo, &["add", "."]);
    git(repo, &["commit", "--quiet", "-m", "baseline"]);
    dir
}

/// Let discovery tests skip when Git is unavailable.
fn init_repo() -> Option<TempDir> {
    let version = Command::new("git").arg("--version").output().ok()?;
    if !version.status.success() {
        return None;
    }

    let dir = tempdir().unwrap();
    git(dir.path(), &["init", "--quiet"]);
    git(dir.path(), &["config", "user.email", "t@t"]);
    git(dir.path(), &["config", "user.name", "t"]);
    Some(dir)
}

fn git(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(repo)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("failed to run git {}: {e}", args.join(" ")));
    assert!(
        out.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn json_findings(output: &Output) -> Vec<serde_json::Value> {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
