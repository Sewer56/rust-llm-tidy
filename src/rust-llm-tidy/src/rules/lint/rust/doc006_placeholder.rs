//! `DOC006` - placeholder text in doc comments.
//!
//! [`check`] fires on documentable items whose doc comments contain a
//! placeholder marker (`TODO`, `FIXME`, or `TBD`).

use super::is_documentable;
use crate::reporting::{Diagnostic, Severity};
use crate::rules::lint::{CODE_DOC_PLACEHOLDER, is_placeholder};
use crate::source::SourceItem;

/// Report placeholder words in a documentable item's rustdoc.
pub(super) fn check(item: &SourceItem) -> Vec<Diagnostic> {
    if !is_documentable(item.kind())
        || !item
            .doc_comments()
            .iter()
            .any(|line| contains_placeholder(line))
    {
        return Vec::new();
    }

    vec![Diagnostic {
        title: Some("placeholder text".into()),
        severity: Severity::Warning,
        code: CODE_DOC_PLACEHOLDER,
        message: "doc comment contains placeholder text (TODO/FIXME/TBD).\n\n\
                  Why: Placeholders leave readers without an explanation of current behavior.\n\n\
                  Suggestions:\n\
                  - Replace it with \
                  documentation of the implemented behavior, not a promise of future behavior."
            .to_string(),
        line: item.start_line(),
        item_kind: item.kind().to_string(),
        item_name: item.name().map(str::to_string),
    }]
}

fn contains_placeholder(line: &str) -> bool {
    line.split(|c: char| !c.is_alphanumeric() && c != '_')
        .any(is_placeholder)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::lint::rust::tests::parse_one;

    // ── DOC006: doc placeholder ──

    // TODO marker in doc -> warning.
    #[test]
    fn check_should_request_implemented_behavior_when_docs_contain_a_placeholder() {
        let item = parse_one("/// TODO: implement.\npub fn task() {}");

        let diags = check(&item);

        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, CODE_DOC_PLACEHOLDER);
        assert_eq!(
            diags[0].message,
            "doc comment contains placeholder text (TODO/FIXME/TBD).\n\n\
             Why: Placeholders leave readers without an explanation of current behavior.\n\n\
             Suggestions:\n\
             - Replace it with \
             documentation of the implemented behavior, not a promise of future behavior."
        );
    }

    #[rstest::rstest]
    #[case::punctuation("FiXmE: broken.", true)]
    #[case::ellipsis("Something ... here.", false)]
    #[case::clean("A clean doc.", false)]
    #[case::embedded("todo_list fixme2 éTbD", false)]
    fn check_should_match_whole_marker_words(#[case] line: &str, #[case] expected: bool) {
        // Arrange
        let item = parse_one(&format!("/// {line}\npub fn task() {{}}"));

        // Act
        let diagnostics = check(&item);

        // Assert
        assert_eq!(diagnostics.len(), usize::from(expected));
    }

    // todo inside non-documentable item (impl) -> skipped.
    #[test]
    fn test_doc_placeholder_non_documentable() {
        let item = parse_one("/// TODO.\nimpl Foo {}");
        assert!(check(&item).is_empty());
    }
}
