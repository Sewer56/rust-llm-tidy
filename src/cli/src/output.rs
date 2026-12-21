//! Print findings and changes as text on stderr or JSON on stdout.

use core::num::NonZeroU32;
use rust_llm_tidy::reporting::{Change, Diagnostic, RunReport, Severity};
use serde::Serialize;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::env;
use std::io::{self, IsTerminal, Write};
use std::path::Path;
use termimad::crossterm::style::{Attribute, Color, ContentStyle, Stylize};
use termimad::{CompoundStyle, MadSkin};

/// Note printed once above the AI reminder group.
const AI_REMINDER_NOTE: &str = "Reminders for AI Language Models: guidance for AI agents, not required fixes.\n\
     AI reminders alone do not fail the check.\n";
/// Note printed once above the ordinary reminder group.
const REMINDER_NOTE: &str = "Reminders are prompts to consider, not required fixes. They cannot always\n\
be resolved and may remain even when the code is appropriate.\n\
Reminders alone do not fail the check.\n";

/// A finding or a change (`success` with a null title).
#[derive(Serialize)]
struct JsonRecord<'a> {
    /// `"src/lib.rs"`
    path: Cow<'a, str>,

    /// `42`
    line: Option<NonZeroU32>,

    /// `"error"`
    severity: &'static str,

    /// `"DOC001"`
    code: &'static str,

    /// The finding or change at this location.
    message: &'a str,

    /// Shared Markdown stays on each finding so a single record is self-contained.
    #[serde(skip_serializing_if = "Option::is_none")]
    guidance: Option<&'a str>,

    /// `"fn"`
    item_kind: &'a str,

    /// `"load"`
    item_name: Option<&'a str>,

    /// `"missing documentation"`
    title: Option<&'a str>,
}

/// Selects the CLI's lint-diagnostic output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum OutputMode {
    /// Human-readable `path:line: sev[CODE]: ...` diagnostics on stderr.
    Text,

    /// A single JSON array of all lint findings and dry-run change records on
    /// stdout.
    Json,
}

/// Render processing results before the entry point selects a failure exit code.
pub(crate) fn emit_report(report: &RunReport, json: bool) -> anyhow::Result<()> {
    let mut stderr = io::stderr().lock();
    for warning in &report.warnings {
        writeln!(stderr, "warning: {warning}")?;
    }

    if json {
        for file in &report.files {
            if let Some(error) = &file.failure {
                writeln!(stderr, "error processing {}: {error}", file.path.display())?;
            }
        }

        emit_json(report)?;
    } else {
        let styled = stderr.is_terminal()
            && env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
            && env::var_os("TERM").is_none_or(|term| term != "dumb");

        // Leave room for list indentation even in a nearly closed terminal pane.
        let width = styled.then(|| usize::from(termimad::terminal_size().0).max(16));
        write_text(&mut stderr, report, width)?;
    }

    for failure in &report.post_process_failures {
        let action = if failure.spawn_failed {
            "failed to spawn"
        } else {
            "failed"
        };

        writeln!(
            stderr,
            "post_process `{}` {action} on {}: {}",
            failure.command,
            failure.path.display(),
            failure.message
        )?;
    }

    Ok(())
}

/// Emit one array, even for empty or partially failed runs.
fn emit_json(report: &RunReport) -> anyhow::Result<()> {
    let count = report
        .files
        .iter()
        .map(|file| file.diagnostics.len() + file.changes.len())
        .sum();
    let mut records = Vec::with_capacity(count);

    // All diagnostics precede all changes, even across files.
    for file in &report.files {
        records.extend(file.diagnostics.iter().map(|d| project_lint(&file.path, d)));
    }

    for file in &report.files {
        records.extend(file.changes.iter().map(|c| project_change(&file.path, c)));
    }

    let doc = serde_json::to_string(&records)?;
    writeln!(io::stdout().lock(), "{doc}")?;
    Ok(())
}

/// Keep locations in report order within each lint and guidance variant.
/// Without a terminal width, emit raw Markdown.
fn write_text(output: &mut impl Write, report: &RunReport, width: Option<usize>) -> io::Result<()> {
    let mut groups = BTreeMap::new();
    for file in &report.files {
        for change in &file.changes {
            writeln!(output, "{}:{change}", file.path.display())?;
        }

        for d in &file.diagnostics {
            let key = (d.severity, d.code, d.title(), d.guidance.as_deref());
            groups
                .entry(key)
                .or_insert_with(Vec::new)
                .push((&file.path, d));
        }

        if let Some(error) = &file.failure {
            writeln!(output, "error processing {}: {error}", file.path.display())?;
        }
    }

    let mut skin = width.map(|_| terminal_skin());
    let mut previous = None;
    for ((severity, _, title, guidance), findings) in groups {
        if previous != Some(severity) {
            write_group_note(output, severity)?;
            previous = Some(severity);
        }

        let mut location = ContentStyle::default();
        if let Some(skin) = &mut skin {
            let color = severity_color(severity);
            skin.headers[1].set_fg(color);
            location = location.with(color);
        }

        if let Some(markdown) = guidance {
            let count = findings.len();
            let markdown = markdown.trim();
            match &skin {
                Some(skin) => {
                    let heading = format!("## {title} ({count})");
                    writeln!(
                        output,
                        "\n{}\n{}",
                        skin.text(&heading, width),
                        skin.text(markdown, width)
                    )?;
                }
                None => writeln!(output, "\n## {title} ({count})\n\n{markdown}\n")?,
            }
        }

        for (path, diagnostic) in findings {
            let line = format_args!("{}:{diagnostic}", path.display());
            writeln!(output, "{}", location.apply(line))?;
        }
    }

    Ok(())
}

fn project_lint<'a>(path: &'a Path, d: &'a Diagnostic) -> JsonRecord<'a> {
    JsonRecord {
        path: path.to_string_lossy(),
        line: NonZeroU32::new(d.line as u32),
        severity: match d.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Hint => "hint",
            Severity::Reminder => "reminder",
            Severity::AiReminder => "ai_reminder",
        },
        code: d.code,
        message: &d.message,
        guidance: d.guidance.as_deref(),
        item_kind: &d.item_kind,
        item_name: d.item_name.as_deref(),
        title: Some(d.title()),
    }
}

fn project_change<'a>(path: &'a Path, c: &'a Change) -> JsonRecord<'a> {
    JsonRecord {
        path: path.to_string_lossy(),
        line: c.line,
        severity: "success",
        code: c.code,
        message: &c.message,
        guidance: None,
        item_kind: c.kind.as_str(),
        item_name: c.name.as_deref(),
        title: None,
    }
}

fn terminal_skin() -> MadSkin {
    let mut skin = MadSkin::default();
    skin.headers[1].compound_style = CompoundStyle::with_attr(Attribute::Bold);
    skin.inline_code = CompoundStyle::with_fg(Color::Cyan);
    skin.bullet.set_fg(Color::Cyan);
    skin.code_block.left_margin = 2;
    skin.code_block
        .set_fgbg(termimad::gray(21), termimad::gray(4));
    skin
}

/// Write the note introducing a severity's group, before its first diagnostic.
///
/// Hints have no note: the `hint` token in each diagnostic already names the
/// group.
fn write_group_note(output: &mut impl Write, severity: Severity) -> io::Result<()> {
    match severity {
        Severity::Reminder => write!(output, "\n{REMINDER_NOTE}"),
        Severity::AiReminder => write!(output, "\n{AI_REMINDER_NOTE}"),
        _ => Ok(()),
    }
}

fn severity_color(severity: Severity) -> Color {
    match severity {
        Severity::Error => Color::Red,
        Severity::Warning => Color::Yellow,
        Severity::Hint => Color::Cyan,
        Severity::Reminder => Color::Green,
        Severity::AiReminder => Color::Magenta,
    }
}

#[cfg(test)]
mod tests {
    use super::project_lint;
    use rstest::rstest;
    use rust_llm_tidy::reporting::{Diagnostic, FileReport, RunReport, Severity};
    use std::path::Path;

    /// Minimal finding at `line`; rendering reads only its severity and code.
    fn diagnostic(severity: Severity, line: usize) -> Diagnostic {
        Diagnostic {
            title: None,
            severity,
            code: "DOC999",
            message: "finding".into(),
            guidance: None,
            line,
            item_kind: "fn".into(),
            item_name: None,
        }
    }

    #[rstest]
    #[case::builtin("DOC001", Some("missing documentation"), "missing documentation", "")]
    #[case::symbol("SYM", Some("API reminder"), "API reminder", "API reminder: ")]
    #[case::untitled_known("DOC001", None, "DOC001", "")]
    #[case::untitled_unknown("DOC999", None, "DOC999", "")]
    #[case::untitled_symbol("SYM", None, "SYM", "")]
    fn report_should_preserve_message_and_project_producer_title(
        #[case] code: &'static str,
        #[case] title: Option<&str>,
        #[case] expected_title: &str,
        #[case] prefix: &str,
    ) {
        let report = RunReport {
            files: vec![FileReport {
                path: "input.rs".into(),
                diagnostics: vec![Diagnostic {
                    severity: Severity::Warning,
                    code,
                    title: title.map(Into::into),
                    message: "complete finding summary".into(),
                    guidance: None,
                    line: 1,
                    item_kind: "fn".into(),
                    item_name: None,
                }],
                ..FileReport::default()
            }],
            ..RunReport::default()
        };
        let mut rendered = Vec::new();

        super::write_text(&mut rendered, &report, None).unwrap();
        let json = serde_json::to_value(project_lint(
            Path::new("input.rs"),
            &report.files[0].diagnostics[0],
        ))
        .unwrap();

        assert_eq!(json["title"], expected_title);
        assert_eq!(json["message"], "complete finding summary");
        assert_eq!(
            String::from_utf8(rendered).unwrap(),
            format!("input.rs:1: warning[{code}]: {prefix}complete finding summary (fn)\n")
        );
    }

    /// One AI group covers every file, and only AI findings open it.
    #[test]
    fn report_should_group_ai_reminders_across_files() {
        let report = RunReport {
            files: vec![
                FileReport {
                    path: "a.rs".into(),
                    diagnostics: vec![diagnostic(Severity::AiReminder, 1)],
                    ..FileReport::default()
                },
                FileReport {
                    path: "b.rs".into(),
                    diagnostics: vec![
                        diagnostic(Severity::Reminder, 3),
                        diagnostic(Severity::AiReminder, 4),
                    ],
                    ..FileReport::default()
                },
            ],
            ..RunReport::default()
        };
        let mut rendered = Vec::new();

        super::write_text(&mut rendered, &report, None).unwrap();
        let text = String::from_utf8(rendered).unwrap();

        // Ordinary reminders first, then the single AI group in file order.
        let positions = [
            "b.rs:3: reminder[DOC999]",
            "Reminders for AI Language Models",
            "a.rs:1: ai_reminder[DOC999]",
            "b.rs:4: ai_reminder[DOC999]",
        ]
        .map(|needle| {
            text.find(needle)
                .unwrap_or_else(|| panic!("missing {needle}: {text}"))
        });

        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{text}");
        assert_eq!(text.matches("Reminders for AI Language Models").count(), 1);
        assert_eq!(text.matches("Reminders are prompts to consider").count(), 1);
    }

    /// The same code and title can carry different configured advice.
    #[test]
    fn report_should_group_across_files_without_merging_variants() {
        // Arrange
        let finding = |line, advice: &'static str| Diagnostic {
            guidance: Some(advice.into()),
            ..diagnostic(Severity::Warning, line)
        };
        let report = RunReport {
            files: vec![
                FileReport {
                    path: "a.rs".into(),
                    diagnostics: vec![finding(1, "Advice A"), finding(1, "Advice B")],
                    ..FileReport::default()
                },
                FileReport {
                    path: "b.rs".into(),
                    diagnostics: vec![finding(2, "Advice A")],
                    ..FileReport::default()
                },
            ],
            ..RunReport::default()
        };

        // Act
        let mut output = Vec::new();
        super::write_text(&mut output, &report, None).unwrap();

        // Assert
        let text = String::from_utf8(output).unwrap();
        let (first, second) = text.split_once("Advice B").unwrap();
        assert_eq!(first.matches("Advice A").count(), 1);
        assert!(first.contains("a.rs:1:"));
        assert!(first.contains("b.rs:2:"));
        assert!(second.contains("a.rs:1:"));
    }

    #[rstest]
    #[case::terminal(Some(40), true)]
    #[case::redirected(None, false)]
    fn report_should_render_markdown_only_in_terminals(
        #[case] width: Option<usize>,
        #[case] styled: bool,
    ) {
        // Arrange
        let advice = "Use `load`:\n\n```rust\nload();\n```";
        let report = RunReport {
            files: vec![FileReport {
                path: "a*b.rs".into(),
                diagnostics: vec![Diagnostic {
                    guidance: Some(advice.into()),
                    message: "use `load`".into(),
                    ..diagnostic(Severity::Error, 3)
                }],
                ..FileReport::default()
            }],
            ..RunReport::default()
        };

        // Act
        let mut output = Vec::new();
        super::write_text(&mut output, &report, width).unwrap();
        let text = String::from_utf8(output).unwrap();

        // Assert
        assert_eq!(text.contains("\x1b["), styled);
        assert_eq!(text.contains("```rust"), !styled);
        assert!(text.contains("load();"));
        assert!(text.contains("a*b.rs:3: error[DOC999]: use `load` (fn)"));
    }

    /// Untitled findings fall back to their code as the JSON title.
    #[test]
    fn project_lint_serializes_hint_severity() {
        let finding = Diagnostic {
            title: None,
            severity: Severity::Hint,
            code: "DOC999",
            message: String::from("consider pre-allocating the buffer"),
            guidance: None,
            line: 3,
            item_kind: String::from("fn"),
            item_name: Some(String::from("load")),
        };

        let json = serde_json::to_string(&project_lint(Path::new("src/lib.rs"), &finding)).unwrap();

        assert_eq!(
            json,
            "{\"path\":\"src/lib.rs\",\"line\":3,\"severity\":\"hint\",\
             \"code\":\"DOC999\",\"message\":\"consider pre-allocating the buffer\",\
             \"item_kind\":\"fn\",\"item_name\":\"load\",\"title\":\"DOC999\"}"
        );
    }
}
