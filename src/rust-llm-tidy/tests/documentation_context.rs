//! TEXT010 documentation-context detection through file and buffer entry points.

use rstest::rstest;
use rust_llm_tidy::reporting::{Diagnostic, Severity};
use rust_llm_tidy::{RunOptions, SourceOptions, run, tidy_source};
use std::fs;

/// Markdown used by most cases: a blank first line, then text.
const BLANK_OPENER: &str = "\n# Guide\n\nBody text.\n";

// ── Context-free entry points ──

/// Buffers have no file context: TEXT010 never fires and never reads files.
#[test]
fn buffer_audits_should_never_emit_the_reminder() {
    let options = SourceOptions {
        include: vec!["TEXT010".into()],
        all_lines: true,
        ..SourceOptions::default()
    };

    let report = tidy_source(BLANK_OPENER, "md", &options).unwrap();

    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    assert_eq!(report.source.as_ref(), BLANK_OPENER);
}

// ── Detection signals ──

#[rstest]
#[case::readme("README.MD", None, "README filename")]
#[case::quickstart("QUICKSTART.md", None, "QUICKSTART filename")]
#[case::getting_started("GETTING_STARTED.mdx", None, "GETTING_STARTED filename")]
#[case::docs("docs/setup.md", None, "file is under docs/")]
#[case::docs_case("Docs/Setup.MARKDOWN", None, "file is under docs/")]
#[case::mkdocs("guide.md", Some(("mkdocs.yml", "site_name: docs\n")), "nearby mkdocs.yml")]
#[case::mdbook("guide.md", Some(("book.toml", "[book]\n")), "nearby book.toml")]
#[case::readthedocs("guide.md", Some((".readthedocs.yaml", "version: 2\n")), "nearby .readthedocs.yaml")]
fn detected_files_should_receive_one_reminder(
    #[case] target: &str,
    #[case] marker: Option<(&str, &str)>,
    #[case] reason: &str,
) {
    // Act
    let diagnostics = audit(target, BLANK_OPENER, marker);

    // Assert
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert_eq!(diagnostics[0].code, "TEXT010");
    assert_eq!(diagnostics[0].severity, Severity::AiReminder);
    assert_eq!(diagnostics[0].item_kind, "file");
    assert_eq!(diagnostics[0].title(), "documentation audience review");
    // Detection skips the blank opening line: the reminder anchors to line 2.
    assert_eq!(diagnostics[0].line, 2);
    assert!(
        diagnostics[0].message.contains(reason),
        "{:?}",
        diagnostics[0]
    );
}

/// Exclusion suppresses the reminder even in an all-lines audit.
#[test]
fn exclusion_should_suppress_the_reminder() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("docs/setup.md");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, BLANK_OPENER).unwrap();
    let options = RunOptions {
        paths: vec![path],
        include: vec!["TEXT010".into()],
        exclude: vec!["TEXT010".into()],
        all_lines: true,
        ..RunOptions::default()
    };

    let report = run(&options, None).unwrap();

    assert!(report.files[0].diagnostics.is_empty());
}

// ── Message and scope behavior ──

/// The reminder carries the shared guidance, including the audience branch.
#[test]
fn reminder_should_carry_the_documentation_guidance() {
    let diagnostics = audit("docs/setup.md", BLANK_OPENER, None);
    let message = diagnostics[0]
        .guidance
        .as_deref()
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");

    for expected in [
        "If this is end-user documentation, explain usage and relevant outcomes.",
        "the shortest useful getting-started path",
        "use a brief admonition near the section start",
        "leave suitable documentation unchanged",
    ] {
        assert!(
            message.contains(expected),
            "missing {expected} in {message:?}"
        );
    }
}

/// Changed-line scope without Git permission hides the reminder and warns.
#[test]
fn reminder_should_stay_hidden_without_changed_lines() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("docs/setup.md");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, BLANK_OPENER).unwrap();
    let options = RunOptions {
        paths: vec![path],
        include: vec!["TEXT010".into()],
        ..RunOptions::default()
    };

    let report = run(&options, None).unwrap();

    assert!(report.files[0].diagnostics.is_empty());
    assert_eq!(report.warnings.len(), 1, "{:?}", report.warnings);
}

#[rstest]
#[case::agents("docs/AGENTS.md", BLANK_OPENER)]
#[case::agent_case("AGENTS.MD", BLANK_OPENER)]
#[case::non_prose("docs/example.rs", "fn f() {}\n")]
#[case::similar_directory("mydocs/notes.md", BLANK_OPENER)]
#[case::similar_file("docs.md", BLANK_OPENER)]
fn undetected_files_should_stay_silent(#[case] target: &str, #[case] content: &str) {
    // Act
    let diagnostics = audit(target, content, None);

    // Assert
    assert!(diagnostics.is_empty());
}

fn audit(target: &str, content: &str, marker: Option<(&str, &str)>) -> Vec<Diagnostic> {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join(target);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, content).unwrap();
    if let Some((name, contents)) = marker {
        fs::write(directory.path().join(name), contents).unwrap();
    }

    let options = RunOptions {
        paths: vec![path],
        include: vec!["TEXT010".into()],
        all_lines: true,
        ..RunOptions::default()
    };

    run(&options, None).unwrap().files.remove(0).diagnostics
}
