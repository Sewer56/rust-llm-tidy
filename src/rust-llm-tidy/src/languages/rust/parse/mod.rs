//! Parses Rust items with spans, attached comments, and preamble/trailer offsets.
//!
//! - [`parse_source`] finds the top-level items that move together.
//! - [`impl_member_items`] finds individual associated items for diagnostics.

pub(crate) use self::classify::{doc_attribute_content, doc_attribute_value, is_outer_doc};
use self::classify::{for_each_item, source_item};
use crate::source::{ItemKind, ParseResult, SourceItem};
use tree_sitter::Node;

mod classify;

/// The items declared inside `impl` blocks: methods, associated consts,
/// and types.
///
/// Returns them as [`SourceItem`]s in source order, complementing the
/// top-level items in [`ParseResult`], which cover each `impl` as one
/// unit.
///
/// Each item's `start`/`end` byte offsets run from the member's leading
/// docs to its body end. They exist for diagnostics, not reordering.
///
/// Skip function bodies, trait impls and test modules.
/// A `#[cfg(test)]` on a method itself does not exempt it.
pub(crate) fn impl_member_items(source: &str, tree: &tree_sitter::Tree) -> Vec<SourceItem> {
    let mut out = Vec::new();
    collect_impl_members(tree.root_node(), false, source, &mut out);
    out
}

/// Parse a Rust source file and extract items with spans.
///
/// Uses tree-sitter to parse the file and walk the syntax tree, extracting byte
/// spans for each top-level item. Comments and attributes that syntactically
/// precede an item are pinned to it (comment-pinning).
///
/// Spans are laid back-to-back so each item carries the blank lines and `//`
/// comments preceding it when reordered. Each item's `end` is the byte after
/// its trailing newline, and every non-first item's `start` is the previous
/// item's `end`.
///
/// The span mechanics live in `build_items`.
///
/// # Arguments
///
/// - `source`: the Rust source text to parse.
///
/// # Errors
///
/// Returns an error when tree-sitter cannot allocate a parse:
/// - `Parser::set_language` rejects the language (should not happen with the
///   bundled grammar).
/// - `Parser::parse` returns `None` (tree-sitter failed to produce a tree).
///
/// tree-sitter performs error recovery, so syntactically invalid Rust still
/// yields a tree (possibly with `ERROR` nodes) rather than a parse error.
pub(crate) fn parse_source(source: &str) -> anyhow::Result<ParseResult> {
    let lang = tree_sitter_rust::LANGUAGE.into();
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&lang)?;
    let tree = parser
        .parse(source, None)
        .ok_or_else(|| anyhow::anyhow!("tree-sitter parse returned no tree"))?;

    let items = build_items(tree.root_node(), source);
    Ok(ParseResult::from_items(source, tree, items))
}

/// Descend `impl` bodies and non-test modules, collecting members into
/// `out`.
///
/// Only `impl` bodies contribute members (`in_impl_body`); elsewhere the
/// same kinds are top-level items the lint pass already checks, so
/// collecting them would duplicate diagnostics.
///
/// Only inspect the trait field or test attributes when deciding whether
/// to descend. The enclosing declaration does not need another copy.
fn collect_impl_members(
    container: Node<'_>,
    in_impl_body: bool,
    source: &str,
    out: &mut Vec<SourceItem>,
) {
    for_each_item(container, |node, kind, pending| {
        let inside_impl = match kind {
            ItemKind::Fn | ItemKind::Const | ItemKind::Type if in_impl_body => {
                out.push(source_item(node, kind, pending, source));
                return;
            }
            ItemKind::Impl if node.child_by_field_name("trait").is_none() => true,
            ItemKind::Mod if !pending.is_test_module(source) => false,
            _ => return,
        };

        if let Some(body) = node.child_by_field_name("body") {
            collect_impl_members(body, inside_impl, source, out);
        }
    });
}

/// Assign each item a span that carries the blank lines and `//` comments
/// preceding it, so reordering preserves that whitespace.
///
/// Spans are laid back-to-back. Each item's `start` is the previous item's
/// `end` (`preamble_end` for the first), and each `end` is the byte after the
/// item's trailing newline.
///
/// Consecutive spans touch with no overlap, so the gap between two
/// items' bodies falls inside the second item's span. For:
///
/// ```text
/// fn a() {}
///
/// // header
/// fn b() {}
/// ```
///
/// item `a` ends right after its own newline; item `b` starts there, so
/// `source[b.start..b.end]` contains the blank line and `// header`.
///
/// `start_line` uses the item's attached-trivia start (the first preceding
/// `#[...]` attribute or `///` doc comment) so diagnostic line numbers point at
/// the real leading docs/attrs. With no attached trivia, it falls back to
/// the item body start.
fn build_items(root: Node<'_>, source: &str) -> Vec<SourceItem> {
    // Child count also includes every doc line and attribute. Avoid reserving
    // a full SourceItem per comment in a heavily documented module.
    let mut items = Vec::with_capacity(root.named_child_count().min(64));
    for_each_item(root, |body, kind, pending| {
        source_item(body, kind, pending, source).push_top_level(source, &mut items);
    });
    items
}

#[cfg(test)]
mod tests {
    use super::impl_member_items;
    use super::parse_source;
    use crate::source::ItemKind;
    use rstest::rstest;

    /// Gap-anchored spans: each non-first item's `start` is the previous
    /// item's `end`, `end` includes the trailing newline.
    ///
    /// `start_line` points to the first attached attribute or doc comment,
    /// falling back to the declaration line.
    #[test]
    fn gap_anchored_spans_and_start_lines() {
        // Line map (1-based):
        //   1: //! doc
        //   2: fn b() {}
        //   3: (blank)
        //   4: // section header
        //   5: (blank)
        //   6: fn a() {}
        let source = "\
//! doc\n\
fn b() {}\n\
\n\
// section header\n\
\n\
fn a() {}\n";

        let parsed = parse_source(source).unwrap();

        // Two top-level items: b (line 2), a (line 6).
        assert_eq!(parsed.items.len(), 2, "two top-level items");

        // start_line uses the body start (no attached attrs/docs); the plain
        // `// section header` does not lower item a's start_line.
        assert_eq!(parsed.items[0].start_line(), 2, "item 0 on line 2");
        assert_eq!(parsed.items[1].start_line(), 6, "item 1 on line 6");

        // Gap-anchoring: item 1's start == item 0's end.
        assert_eq!(
            parsed.items[1].start, parsed.items[0].end,
            "item 1 start == item 0 end (gap-anchored)"
        );

        // Each item's end includes its trailing newline.
        let item0_body = &source[parsed.items[0].start..parsed.items[0].end];
        assert!(
            item0_body.ends_with('\n'),
            "item 0 end includes trailing \\n"
        );
        let item1_body = &source[parsed.items[1].start..parsed.items[1].end];
        assert!(
            item1_body.ends_with('\n'),
            "item 1 end includes trailing \\n"
        );

        // Item 1's slice carries the inter-item gap as leading trivia.
        assert!(
            item1_body.starts_with('\n'),
            "item 1 slice starts with carried gap (the \\n ending item 0's line)"
        );
        assert!(
            item1_body.contains("// section header"),
            "item 1 slice carries the // section header"
        );

        // Preamble is the module doc line.
        assert_eq!(&source[..parsed.preamble_end], "//! doc\n");

        // Trailer is empty (source ends right after the last item's newline).
        assert_eq!(parsed.trailer_start, source.len());
    }

    /// Last item without a trailing newline: `end` extends to `source.len()`.
    #[test]
    fn last_item_no_trailing_newline() {
        let source = "fn a() {}\nfn b() {}"; // no final \n
        let parsed = parse_source(source).unwrap();
        assert_eq!(parsed.items.len(), 2);
        assert_eq!(
            parsed.items[1].end,
            source.len(),
            "last item end == source.len() when no trailing newline"
        );

        // Trailer is empty.
        assert_eq!(parsed.trailer_start, source.len());
    }

    /// Only the first declaration owns its docs, attributes and trailing comment.
    #[test]
    fn parse_should_keep_adjacent_items_independent() {
        // Arrange
        let source =
            "//! File.\r\n/// First.\r\n#[test]\r\nfn first() {} // tail\r\n\r\nfn second() {}";

        // Act
        let parsed = parse_source(source).unwrap();

        // Assert
        let first = &parsed.items[0];
        let second = &parsed.items[1];
        assert_eq!(first.start_line(), 2);
        assert!(first.has_summary_comment() && first.is_test_fn());
        assert_eq!(first.doc_comments(), &[" First."]);
        assert_eq!(first.end, second.start);
        assert_eq!(&source[second.start..second.end], "\r\nfn second() {}");
        assert_eq!(second.start_line(), 6);
        assert!(second.doc_comments().is_empty());
        assert!(!second.is_test_fn() && !second.has_summary_comment());
    }

    /// Single item: start == preamble_end, end extends through trailing newline.
    #[test]
    fn single_item() {
        let source = "//! doc\nfn main() {}\n";
        let parsed = parse_source(source).unwrap();
        assert_eq!(parsed.items.len(), 1);
        assert_eq!(parsed.items[0].start_line(), 2);
        assert_eq!(parsed.items[0].start, parsed.preamble_end);
        let body = &source[parsed.items[0].start..parsed.items[0].end];
        assert!(body.starts_with("fn main"));
        assert!(body.ends_with('\n'));
    }

    /// `#[cfg(test)]` attaches to the following `mod`, lowering its start to
    /// the attribute and marking it a test module.
    #[test]
    fn cfg_test_attaches_to_mod() {
        let source = "#[cfg(test)]\npub mod tests {}";
        let parsed = parse_source(source).unwrap();
        assert_eq!(parsed.items.len(), 1);
        assert!(parsed.items[0].is_test_module());

        // Attached trivia lowers start_line to the attribute line.
        assert_eq!(parsed.items[0].start_line(), 1);
        assert_eq!(parsed.items[0].start, 0);
    }

    /// Outer `///` doc comments attach to the following fn.
    #[test]
    fn outer_doc_attaches_to_fn() {
        let source = "/// Does the thing.\npub fn thing() {}";
        let parsed = parse_source(source).unwrap();
        assert_eq!(parsed.items.len(), 1);
        assert_eq!(parsed.items[0].doc_comments(), &[" Does the thing."]);
        assert_eq!(parsed.items[0].start_line(), 1);
    }

    /// `is_inline()` is true for an inline `mod foo { ... }` definition (body
    /// present) and false for a file-based `mod foo;` declaration (no body).
    #[test]
    fn is_inline_distinguishes_mod_definition_from_declaration() {
        let source = "mod file_decl;\nmod inline_def {}\n";
        let parsed = parse_source(source).unwrap();
        assert_eq!(parsed.items.len(), 2);
        assert_eq!(parsed.items[0].kind(), &ItemKind::Mod);
        assert!(
            parsed.items[0].name() == Some("file_decl"),
            "first mod is file_decl"
        );
        assert!(!parsed.items[0].is_inline(), "mod x; is not inline");
        assert_eq!(parsed.items[1].kind(), &ItemKind::Mod);
        assert!(
            parsed.items[1].name() == Some("inline_def"),
            "second mod is inline_def"
        );
        assert!(parsed.items[1].is_inline(), "mod x with a body is inline");
    }

    /// A top-level macro invocation (`foo!();`) is classified as
    /// [`ItemKind::MacroInvocation`].
    #[test]
    fn top_level_macro_invocation() {
        let source = "println!(\"x\");\nmacro_rules! m { () => {}; }\n";
        let parsed = parse_source(source).unwrap();
        assert_eq!(parsed.items.len(), 2);
        assert_eq!(parsed.items[0].kind(), &ItemKind::MacroInvocation);
        assert_eq!(parsed.items[0].name(), Some("println"));
        assert_eq!(parsed.items[1].kind(), &ItemKind::Macro);
        assert_eq!(parsed.items[1].name(), Some("m"));
    }

    /// Test markers classify `#[test]`, `#[rstest]`, and `#[test_case]` in
    /// both bare and scoped spellings.
    #[rstest]
    #[case::bare_test("#[test]\nfn f() {}")]
    #[case::scoped_test("#[tokio::test]\nfn f() {}")]
    #[case::rstest("#[rstest]\nfn f() {}")]
    #[case::scoped_rstest("#[rstest::rstest]\nfn f() {}")]
    #[case::test_case("#[test_case]\nfn f() {}")]
    #[case::scoped_test_case("#[test_case::test_case]\nfn f() {}")]
    fn test_markers_classify_as_tests(#[case] source: &str) {
        let parsed = parse_source(source).unwrap();

        assert!(
            parsed.items[0].is_test_fn(),
            "marker should classify as a test: {source}"
        );
    }

    /// An attribute that is not a test marker does not classify as a test.
    #[test]
    fn non_test_attribute_is_not_a_test() {
        let parsed = parse_source("#[cfg(test)]\nfn f() {}").unwrap();

        assert!(!parsed.items[0].is_test_fn());
    }

    /// `has_summary_comment` accepts a comment directly above the attributes
    /// and rejects one missing, detached, or below them.
    #[rstest]
    #[case::plain_above("// Note.\n#[test]\nfn f() {}", true)]
    #[case::doc_above("/// Note.\n#[test]\nfn f() {}", true)]
    #[case::doc_blank_line("/// Note.\n\n#[test]\nfn f() {}", false)]
    #[case::doc_block_above("/** Note. */\n#[test]\nfn f() {}", true)]
    #[case::doc_block_blank_line("/** Note. */\n\n#[test]\nfn f() {}", false)]
    #[case::multi_line_doc_above("/// One.\n/// Two.\n#[test]\nfn f() {}", true)]
    #[case::nearer_plain_comment("/// Old.\n\n// Summary.\n#[test]\nfn f() {}", true)]
    #[case::block_above("/* Note. */\n#[test]\nfn f() {}", true)]
    #[case::block_blank_line("/* Note. */\n\n#[test]\nfn f() {}", false)]
    #[case::inner_doc_above("//! Note.\n#[test]\nfn f() {}", true)]
    #[case::module_doc_blank_line("//! Note.\n\n#[test]\nfn f() {}", false)]
    #[case::blank_line("// Note.\n\n#[test]\nfn f() {}", false)]
    #[case::below_attributes("#[test]\n// Note.\nfn f() {}", false)]
    #[case::comment_between_attributes("#[test]\n// Note.\n#[ignore]\nfn f() {}", false)]
    #[case::crlf_plain_above("// Note.\r\n#[test]\r\nfn f() {}", true)]
    #[case::crlf_blank_line("// Note.\r\n\r\n#[test]\r\nfn f() {}", false)]
    #[case::no_comment("#[test]\nfn f() {}", false)]
    fn summary_comment_reflects_comment_adjacency(#[case] source: &str, #[case] expected: bool) {
        let parsed = parse_source(source).unwrap();

        assert_eq!(parsed.items[0].has_summary_comment(), expected, "{source}");
    }

    // ── impl_member_items: impl-block members for the DOC rules ──

    /// Member collection covers pub methods, attaches their `///` docs, and
    /// reports the doc line as the diagnostic start line.
    #[test]
    fn impl_member_items_collects_documented_pub_methods() {
        let source = "//! doc\npub struct S;\nimpl S {\n    /// Docs.\n    pub fn a(&self, x: u32) -> u32 { x }\n    fn b(&self) {}\n}\n";
        let parsed = parse_source(source).unwrap();

        let members = impl_member_items(source, parsed.syntax_tree());

        // The private method classifies too; the rules skip it downstream.
        assert_eq!(members.len(), 2);
        assert_eq!(members[0].name().as_deref(), Some("a"));
        assert_eq!(members[0].doc_comments(), &[" Docs."]);
        assert_eq!(members[0].start_line(), 4);
        assert_eq!(members[0].params(), &["x"]);
        assert_eq!(members[1].name().as_deref(), Some("b"));
    }

    /// Collection recurses into non-test modules but skips test modules.
    #[test]
    fn impl_member_items_skips_test_modules_only() {
        let source = "//! doc\nmod inner {\n    pub struct S;\n    impl S { pub fn a(&self) {} }\n}\n\
            #[cfg(test)]\nmod tests {\n    pub struct T;\n    impl T { pub fn b(&self) {} }\n}\n";
        let parsed = parse_source(source).unwrap();

        let members = impl_member_items(source, parsed.syntax_tree());

        assert_eq!(members.len(), 1);
        assert_eq!(members[0].name().as_deref(), Some("a"));
    }

    /// Associated consts and types are members too; `use` inside an impl is
    /// not a documentable member.
    #[test]
    fn impl_member_items_covers_associated_consts_and_types() {
        let source = "//! doc\npub struct S;\nimpl S {\n    const C: u32 = 1;\n    type T = u32;\n    use std::io;\n}\n";
        let parsed = parse_source(source).unwrap();

        let members = impl_member_items(source, parsed.syntax_tree());

        assert_eq!(members.len(), 2);
        assert!(members.iter().any(|m| m.name().as_deref() == Some("C")));
        assert!(members.iter().any(|m| m.name().as_deref() == Some("T")));
    }

    /// A doc run survives an error-recovery node between it and the member:
    /// unrecognized nodes are transparent, as at top level.
    #[test]
    fn impl_member_items_keeps_docs_across_error_nodes() {
        let source = "//! doc\npub struct S;\nimpl S {\n    /// Docs.\n    @@@ junk tokens\n    pub fn a(&self) {}\n}\n";
        let parsed = parse_source(source).unwrap();

        let members = impl_member_items(source, parsed.syntax_tree());

        assert_eq!(members.len(), 1);
        assert_eq!(members[0].name().as_deref(), Some("a"));
        assert_eq!(members[0].doc_comments(), &[" Docs."]);
    }
}
