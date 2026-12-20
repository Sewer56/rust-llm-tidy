//! `DOC003` - `<exception>` tags naming no concrete exception type.

use super::Declaration;
use crate::reporting::{Diagnostic, Severity};
use crate::rules::lint::CODE_VAGUE_ERRORS;

/// `DOC003` - members that can throw need `<exception>` tags with a
/// concrete `cref` type.
///
/// Fires on non-private members that can throw, directly or through
/// same-file calls, whose `<exception>` tags all lack a concrete
/// `cref` value.
pub(super) fn check(decl: &Declaration<'_>) -> Vec<Diagnostic> {
    let Some((tag_count, crefs)) = &decl.exception_scan else {
        return Vec::new();
    };
    if *tag_count == 0 || crefs.iter().any(|cref| !cref.trim().is_empty()) {
        return Vec::new();
    }

    vec![decl.diagnostic(
        Severity::Warning,
        CODE_VAGUE_ERRORS,
        "vague `<exception>` tag",
        include_str!("DOC003-vague-exception-tag.md"),
        "`<exception>` doc tags name no concrete exception type (`cref`).".to_string(),
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::csharp::parse::parse;

    #[test]
    fn diagnostic_should_request_verified_exception_types_and_conditions() {
        let parsed = parse(
            "class Cache {\n\
             /// <exception>Always thrown.</exception>\n\
             public void Load() { throw new System.InvalidOperationException(); }\n\
             }",
        )
        .unwrap();

        let diagnostics = super::super::run(&parsed);
        let diagnostic = diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == CODE_VAGUE_ERRORS)
            .unwrap();

        assert_eq!(
            diagnostic.message,
            "`<exception>` doc tags name no concrete exception type (`cref`)."
        );
    }
}
