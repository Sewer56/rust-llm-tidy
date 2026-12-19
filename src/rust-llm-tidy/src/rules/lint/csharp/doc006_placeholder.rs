//! `DOC006` - placeholder markers in doc comments.

use super::{DOCUMENTABLE, Declaration};
use crate::reporting::{Diagnostic, Severity};
use crate::rules::lint::{CODE_DOC_PLACEHOLDER, is_placeholder};

/// Report placeholder words in a declaration's XML documentation.
pub(super) fn check(decl: &Declaration<'_>) -> Vec<Diagnostic> {
    if !DOCUMENTABLE.contains(&decl.kind)
        || !decl.docs.iter().any(|line| contains_placeholder(line))
    {
        return Vec::new();
    }

    vec![
        decl.diagnostic(
            Severity::Warning,
            CODE_DOC_PLACEHOLDER,
            "placeholder text",
            "doc comment contains placeholder text (TODO/FIXME/TBD).\n\n\
         Why: Placeholders leave readers without an explanation of current behavior.\n\n\
         Suggestions:\n\
         - Replace the placeholder with an accurate description of the existing contract."
                .to_string(),
        ),
    ]
}

fn contains_placeholder(line: &str) -> bool {
    line.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .any(is_placeholder)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::csharp::parse::parse;

    #[test]
    fn placeholders_should_use_ascii_word_boundaries() {
        // Arrange
        let line = "todo_list fixme2 éTbD";

        // Act
        let found = contains_placeholder(line);

        // Assert
        assert!(found);
        assert!(!contains_placeholder("todo_list fixme2"));
    }

    #[test]
    fn diagnostic_should_request_accurate_contract_instead_of_placeholder() {
        let parsed = parse("/// <summary>TODO</summary>\npublic class Cache {}").unwrap();

        let diagnostics = super::super::run(&parsed);
        let diagnostic = diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == CODE_DOC_PLACEHOLDER)
            .unwrap();

        assert_eq!(
            diagnostic.message,
            "doc comment contains placeholder text (TODO/FIXME/TBD).\n\n\
             Why: Placeholders leave readers without an explanation of current behavior.\n\n\
             Suggestions:\n\
             - Replace the placeholder with an accurate description of the existing contract."
        );
    }
}
