//! TEXT010: documentation-context AI reminder for likely user documentation.
//!
//! Unlike the measured text rules, this check needs file context: a path,
//! its ancestors, and the run's changed-line eligibility.
//!
//! The shared [`super::diagnostics`] dispatcher never emits it, so
//! context-free buffer and region entry points stay silent.
//!
//! Detection lives in `crate::pipeline::lint_context::documentation`;
//! each detection signal shares the same audience guidance.

use crate::reporting::diagnostic::{Diagnostic, Severity};
use crate::rules::lint::guidance;
use crate::rules::registry::CODE_DOCUMENTATION_CONTEXT;

/// Title carried by the reminder, shared by every detection signal.
const TITLE: &str = "documentation audience review";

/// One reminder anchored at `line`, naming the detection `reason`.
///
/// The guidance asks for an audience review, not a rewrite.
pub(crate) fn reminder(line: usize, reason: &str) -> Diagnostic {
    Diagnostic {
        title: Some(TITLE.into()),
        severity: Severity::AiReminder,
        code: CODE_DOCUMENTATION_CONTEXT,
        message: format!("documentation context detected ({reason})."),
        guidance: Some(guidance(include_str!("TEXT010-documentation-context.md")).into()),
        line,
        item_kind: "file".to_string(),
        item_name: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The message names the evidence and the guidance explains the review.
    #[test]
    fn reminder_should_state_the_evidence_and_the_review_request() {
        let finding = reminder(7, "nearby mkdocs.yml");

        assert_eq!(finding.code, CODE_DOCUMENTATION_CONTEXT);
        assert_eq!(finding.severity, Severity::AiReminder);
        assert_eq!(finding.line, 7);
        assert_eq!(finding.title(), TITLE);
        assert_eq!(finding.item_kind, "file");
        assert_eq!(
            finding.message,
            "documentation context detected (nearby mkdocs.yml)."
        );
        assert!(
            finding
                .guidance
                .as_deref()
                .unwrap()
                .contains("Review the changed section for its audience.")
        );
    }

    /// Keep the audience checks and safeguards together.
    #[test]
    fn reminder_should_keep_the_agreed_guidance() {
        let finding = reminder(1, "file is under docs/");

        let advice = finding
            .guidance
            .as_deref()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        for expected in [
            "If this is end-user documentation, explain usage and relevant outcomes.",
            "shortest useful getting-started path",
            "would removing it prevent the reader from completing the task",
            "preserve the completeness or internal detail its readers need",
            "Lead with the useful answer or action.",
            "use a brief admonition near the section start or before the affected action",
            "Prune before reformatting.",
            "leave suitable documentation unchanged",
        ] {
            assert!(advice.contains(expected), "missing: {expected}");
        }
    }
}
