//! TEXT001: paragraph and bullet size limits over the plaintext analysis.

use crate::reporting::diagnostic::{Diagnostic, Severity};
use crate::rules::lint::guidance;
use crate::rules::registry::CODE_PARAGRAPH_SIZE;
use crate::text::measurement::{Document, ParagraphKind};

/// Maximum measured paragraph size before TEXT001 fires.
const PARAGRAPH_LIMIT: usize = 240;

/// TEXT001 diagnostics for `doc`: one per paragraph whose measured size exceeds
/// the limit, in source order.
pub(super) fn diagnostics(doc: &Document) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    for para in &doc.paragraphs {
        if para.size <= PARAGRAPH_LIMIT {
            continue;
        }

        let (severity, kind) = match para.kind {
            ParagraphKind::Plain => (Severity::Error, "paragraph"),
            ParagraphKind::Bullet => (Severity::Warning, "bullet"),
        };

        diags.push(Diagnostic {
            title: Some("oversized paragraph".into()),
            severity,
            code: CODE_PARAGRAPH_SIZE,
            message: format!(
                "{kind} has {} characters; limit: {PARAGRAPH_LIMIT}.",
                para.size
            ),
            guidance: Some(guidance(include_str!("TEXT001-oversized-paragraph.md")).into()),
            line: para.first_line,
            item_kind: "file".into(),
            item_name: None,
        });
    }

    diags
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::lint::run_text_checks;
    use crate::rules::lint::tests::codes;
    use indoc::formatdoc;

    // Builds a `///` comment paragraph of `words` filler words.
    fn paragraph_source(words: usize) -> String {
        (0..words)
            .map(|i| format!("/// w{i}"))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"
    }

    // ── TEXT001: paragraph and bullet budgets ──

    // Over-limit plain paragraph -> TEXT001 Error at the first line, with a
    // measurement summary plus restructuring guidance.
    #[test]
    fn text_checks_should_preserve_information_when_shortening_plain_paragraph() {
        let source = paragraph_source(80);

        let diags = run_text_checks(&source, "rs");

        let found = codes(&diags, CODE_PARAGRAPH_SIZE);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].severity, Severity::Error);
        assert_eq!(found[0].line, 1);
        assert!(found[0].message.starts_with("paragraph has "));
        assert!(found[0].message.ends_with("characters; limit: 240."));
        let advice = found[0].guidance.as_deref().unwrap();
        assert!(advice.contains("blank line where the topic changes"));
        assert!(advice.contains(&format!("{PARAGRAPH_LIMIT} characters or fewer")));
    }

    // Paragraph at or under the limit is silent.
    #[test]
    fn text_checks_silent_on_paragraph_within_limit() {
        let source = paragraph_source(30);
        let diags = run_text_checks(&source, "rs");
        assert!(codes(&diags, CODE_PARAGRAPH_SIZE).is_empty());
    }

    // Paragraph size counts chars, not bytes: 240 multibyte chars are over
    // 240 bytes yet must stay at the limit and stay silent.
    #[test]
    fn text_checks_measure_multibyte_paragraph_in_chars() {
        let source = format!("/// {}\n", "é".repeat(240));
        let diags = run_text_checks(&source, "rs");
        assert!(codes(&diags, CODE_PARAGRAPH_SIZE).is_empty());
    }

    // A paragraph measuring exactly 240 chars is at the limit, not over it.
    #[test]
    fn text_checks_silent_on_paragraph_at_exact_limit() {
        let source = format!("/// {}\n", "x".repeat(240));
        let diags = run_text_checks(&source, "rs");
        assert!(codes(&diags, CODE_PARAGRAPH_SIZE).is_empty());
    }

    // The Error is reported at the paragraph's first line, not where the
    // budget overflowed.
    #[test]
    fn text_checks_report_paragraph_at_its_first_line() {
        let source = formatdoc! {"
            /// short intro

            {}
        ", "/// ".to_string() + &"y".repeat(300)};
        let diags = run_text_checks(&source, "rs");
        let found = codes(&diags, CODE_PARAGRAPH_SIZE);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 3);
    }

    // Long bullets get a warning with advice on splitting steps.
    #[test]
    fn text_checks_should_preserve_information_when_shortening_bullet() {
        let bullet = "- ".to_string() + &"word ".repeat(60);
        let source = format!("{bullet}\n");

        let diags = run_text_checks(&source, "md");

        let found = codes(&diags, CODE_PARAGRAPH_SIZE);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].severity, Severity::Warning);
        assert_eq!(found[0].line, 1);
        assert!(found[0].message.starts_with("bullet has "));
        assert!(found[0].message.ends_with("characters; limit: 240."));
        let advice = found[0].guidance.as_deref().unwrap();
        assert!(advice.contains("give each fact or step its own bullet"));
        assert!(advice.contains(&format!("{PARAGRAPH_LIMIT} characters or fewer")));
    }

    // Bullet within the limit is silent.
    #[test]
    fn text_checks_silent_on_bullet_within_limit() {
        let source = format!("- {}\n", "word ".repeat(10));
        let diags = run_text_checks(&source, "md");
        assert!(codes(&diags, CODE_PARAGRAPH_SIZE).is_empty());
    }

    // Bullet content never inflates the enclosing paragraph's budget.
    #[test]
    fn text_checks_exclude_bullets_from_paragraph_budget() {
        let prose = "sentence ".repeat(20);
        let bullet = "- ".to_string() + &"word ".repeat(20);

        // Text alone stays under 240; adding the bullet words would cross it.
        let source = format!("{prose}\n{bullet}\n");
        assert!(prose.trim().len() < 240);
        let diags = run_text_checks(&source, "md");
        assert!(codes(&diags, CODE_PARAGRAPH_SIZE).is_empty());
    }

    // Code-span chars count toward the paragraph budget: a span whose chars
    // push the total over the limit fires TEXT001.
    #[test]
    fn text_checks_count_code_span_chars_in_paragraph_budget() {
        let prose = "x".repeat(200);
        let span = format!("`{}`", "y".repeat(60));
        let source = format!("/// {prose} {span}\n");

        // Measured 263 chars: the span counts in full.
        let diags = run_text_checks(&source, "rs");
        let found = codes(&diags, CODE_PARAGRAPH_SIZE);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].severity, Severity::Error);
        assert_eq!(found[0].line, 1);
    }

    // Span and URL lines stay paragraph members: the lines join into one
    // paragraph whose full text crosses the limit, firing one Error.
    #[test]
    fn text_checks_error_on_paragraph_joined_across_segment_lines() {
        let source = formatdoc! {"
            /// Loads `config` from the given path.
            /// Docs live at https://example.com/config.
            /// Merge [defaults](crate::defaults) after loading.
            /// {}
        ", "z".repeat(200)};
        let diags = run_text_checks(&source, "rs");
        let found = codes(&diags, CODE_PARAGRAPH_SIZE);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].severity, Severity::Error);
        assert_eq!(found[0].line, 1);
    }

    // Code-span chars count toward the bullet budget: a bullet whose span
    // pushes it over the limit warns.
    #[test]
    fn text_checks_count_code_spans_in_bullet_budget() {
        let bullet = format!(
            "- {} `cargo test --all-features --workspace --all-targets`",
            "word ".repeat(40)
        );
        let source = format!("{bullet}\n");
        let diags = run_text_checks(&source, "md");
        let found = codes(&diags, CODE_PARAGRAPH_SIZE);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].severity, Severity::Warning);
        assert_eq!(found[0].line, 1);
    }
}
