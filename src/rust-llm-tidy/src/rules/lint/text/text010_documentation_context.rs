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
const TITLE: &str = "review docs for the intended reader";

/// One reminder anchored at `line`, naming the detection `reason`.
///
/// The guidance asks for an audience review, not a rewrite.
pub(crate) fn reminder(line: usize, reason: &str) -> Diagnostic {
    Diagnostic {
        title: Some(TITLE.into()),
        severity: Severity::AiReminder,
        code: CODE_DOCUMENTATION_CONTEXT,
        message: format!("Check whether these docs meet the reader's needs ({reason})."),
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
            "Check whether these docs meet the reader's needs (nearby mkdocs.yml)."
        );
        assert!(
            finding
                .guidance
                .as_deref()
                .unwrap()
                .contains("What does the reader need from this section?")
        );
    }

    /// Keep the audience checks and safeguards together.
    #[test]
    fn reminder_should_keep_the_agreed_guidance() {
        let finding = reminder(1, "file is under docs/");

        let advice = finding.guidance.as_deref().unwrap();
        for expected in [
            "what to do and what to expect",
            "show how to get started",
            "make a choice or avoid a mistake",
            "keep the exact rules, limits and exceptions",
            "For maintainers",
            "Put warnings before the step",
            "Cut repetition before you reformat",
            "leave it alone",
        ] {
            assert!(advice.contains(expected), "missing: {expected}");
        }
    }
}
