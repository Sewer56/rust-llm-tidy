//! `DOC009` - module file without top-level docs.
//!
//! [`check`] fires once per file that has top-level items but no module
//! docs in its preamble: no `//!` line and no `#![doc = ...]` attribute.
//! `///` outer docs on the first item do not count, and item-less files
//! never fire.
//!
//! The diagnostic guides header writing and module-root navigation, not code moves.

use crate::languages::rust::parse::doc_attribute_value;
use crate::reporting::{Diagnostic, Severity};
use crate::rules::lint::CODE_MISSING_MODULE_DOCS;
use crate::rules::lint::doc009_missing_module_docs::header_guidance;
use crate::source::ParseResult;

/// `DOC009` - module files must carry top-level docs.
///
/// Fires once when all the following hold:
///
/// - the file has at least one top-level item;
/// - the file preamble holds no module doc: a `//!` line comment or a
///   `#![doc = ...]` attribute with an assigned value.
///
/// The preamble is the source before the first top-level item, bounded by
/// [`ParseResult::preamble_end`]. That boundary sits after any `///` docs
/// and attributes attached to the first item, so outer docs never
/// satisfy the check.
///
/// `//!` lines after the first item fall outside the preamble. Files with
/// no top-level items are exempt: there is no module content to
/// document.
///
/// # Arguments
///
/// - `parsed` - the parsed source result whose preamble is inspected for
///   module docs.
pub(super) fn check(parsed: &ParseResult) -> Vec<Diagnostic> {
    // Malformed syntax makes item spans and `preamble_end` unreliable;
    // skip doc checking rather than fire on a garbage boundary.
    let root = parsed.syntax_tree().root_node();
    if root.has_error() || parsed.items.is_empty() {
        return Vec::new();
    }

    // Scan the preamble for module docs: inner `//!` lines and
    // `#![doc = ...]` attributes.
    let mut cursor = root.walk();
    for node in root.named_children(&mut cursor) {
        if node.start_byte() >= parsed.preamble_end {
            break;
        }

        let is_doc = match node.kind() {
            "line_comment" => node.child_by_field_name("inner").is_some(),
            "inner_attribute_item" => doc_attribute_value(node, &parsed.source).is_some(),
            _ => false,
        };

        if is_doc {
            return Vec::new();
        }
    }

    vec![Diagnostic {
        title: Some("module file without top-level docs".into()),
        severity: Severity::Error,
        code: CODE_MISSING_MODULE_DOCS,
        message: "Add `//!` or `#![doc = ...]` before the first item.".into(),
        guidance: Some(header_guidance().into()),
        line: 1,
        item_kind: "file".to_string(),
        item_name: None,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::rust::parse::parse_source;

    /// Run the DOC009 rule over `source`, as `run_all` does.
    fn lint(source: &str) -> Vec<Diagnostic> {
        check(&parse_source(source).unwrap())
    }

    // ── DOC009: module file without top-level docs ──

    // Items with no module docs -> one error at the file's first line.
    // Metadata and section structure are pinned here.
    #[test]
    fn fires_when_items_have_no_module_docs() {
        let diags = lint("pub fn load() {}\n");

        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, CODE_MISSING_MODULE_DOCS);
        assert_eq!(diags[0].severity, Severity::Error);
        assert_eq!(diags[0].line, 1);
        assert_eq!(diags[0].item_kind, "file");
        assert_eq!(diags[0].item_name, None);
        assert_eq!(
            diags[0].message,
            "Add `//!` or `#![doc = ...]` before the first item."
        );
        assert!(
            diags[0]
                .guidance
                .as_deref()
                .unwrap()
                .contains("do not move code")
        );
    }

    // `///` outer docs attach to the first item, not the preamble.
    #[test]
    fn fires_when_only_outer_docs_on_first_item() {
        let diags = lint("/// Loads the thing.\npub fn load() {}\n");
        assert_eq!(diags.len(), 1);
    }

    // A `//!` line in the preamble satisfies detection.
    #[test]
    fn silent_when_preamble_carries_module_docs() {
        assert!(lint("//! Loads records.\npub fn load() {}\n").is_empty());
    }

    // `#![...]` inner attributes precede the module docs -> still satisfied.
    #[test]
    fn silent_when_module_docs_follow_inner_attributes() {
        let source = "#![allow(dead_code)]\n//! Loads records.\npub fn load() {}\n";
        assert!(lint(source).is_empty());
    }

    // Item-less file -> exempt; there is no module content to document.
    #[test]
    fn silent_when_file_has_no_items() {
        let source = "// Only a comment.\n#![allow(dead_code)]\n";
        assert!(lint(source).is_empty());
    }

    // A `//!` line after the first item sits outside the preamble.
    #[test]
    fn fires_when_module_doc_lookalike_follows_first_item() {
        let source = "fn a() {}\n//! lookalike\nfn b() {}\n";
        assert_eq!(lint(source).len(), 1);
    }

    // An indented `//!` line still counts as a module doc.
    #[test]
    fn silent_when_module_doc_line_is_indented() {
        let source = "    //! Loads records.\npub fn load() {}\n";
        assert!(lint(source).is_empty());
    }

    // A `//!` lookalike inside a plain comment is not a module doc.
    #[test]
    fn fires_when_lookalike_sits_inside_plain_comment() {
        let source = "// //! not a module doc\npub fn load() {}\n";
        assert_eq!(lint(source).len(), 1);
    }

    // Parse errors make spans unreliable; never fire on broken syntax.
    #[test]
    fn silent_when_syntax_is_malformed() {
        let source = "pub fn load() {}\nfn broken( {}\n";
        assert!(lint(source).is_empty());
    }

    // Only inner docs in the preamble count.
    #[rstest::rstest]
    #[case::literal(r#"#![doc = "Records."]"#, 0)]
    #[case::readme(r#"#![doc = include_str!("../README.md")]"#, 0)]
    #[case::outer(r#"#[doc = "Records."]"#, 1)] // <- item docs
    #[case::hidden("#![doc(hidden)]", 1)] // <- no assignment
    #[case::comment("/*\n//! Records.\n*/", 1)] // <- plain comment
    fn check_should_recognize_module_docs(#[case] header: &str, #[case] errors: usize) {
        // Arrange
        let source = format!("{header}\npub fn load() {{}}\n"); // <- header
        let parsed = parse_source(&source).unwrap(); // <- parse header
        assert!(!parsed.syntax_tree().root_node().has_error());

        // Act
        let diagnostics = check(&parsed); // <- DOC009

        // Assert
        assert_eq!(diagnostics.len(), errors); // <- missing docs
    }
}
