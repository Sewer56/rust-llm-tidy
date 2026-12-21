//! Trivia handling for classification: pending doc comments and attributes.
//!
//! Owns the pending run of attachable nodes captured while walking
//! top-level items: outer doc comments and `#[...]` attributes.
//!
//! Provides the attachment predicates that grow or skip that run, the
//! doc-comment extraction from it, and the attribute reads behind
//! `#[test]`/`#[cfg(test)]` detection.
//!
//! It also tracks the comment directly above the first attribute, which the
//! TEST002 rule reads as the item's summary comment.
//!
//! `doc_attribute_content`, `doc_attribute_value` and `is_outer_doc` are
//! shared beyond this module tree: the parse module re-exports them for
//! the language module's doc-region producer and the DOC009 rule.

use super::{child_of_kind, first_segment, text_of};
use tree_sitter::Node;

/// A pending run of attachable trivia (outer doc comments + attributes)
/// preceding an item, captured while walking the top-level nodes.
///
/// `doc` nodes are `///` (outer) line/block comments; `attr` nodes are
/// `#[...]` attribute items. Both attach to the following item.
#[derive(Default)]
pub(in super::super) struct PendingTrivia<'a> {
    pub(super) nodes: Vec<Node<'a>>,

    /// The first `#[...]` attribute item in the run, if any.
    first_attr: Option<Node<'a>>,

    /// The comment directly above [`Self::first_attr`], recorded when that
    /// attribute is pushed. `None` when the attribute opens the run.
    first_attr_comment: Option<Node<'a>>,

    /// The most recent comment node in the run, doc or transparent. Used when
    /// the item carries no attributes.
    last_comment: Option<Node<'a>>,
}

impl<'a> PendingTrivia<'a> {
    /// Reuse the node buffer between consecutive declarations in this scope.
    pub(super) fn clear(&mut self) {
        self.nodes.clear();
        self.first_attr = None;
        self.first_attr_comment = None;
        self.last_comment = None;
    }

    /// Track comments for TEST002, but attach only outer docs and attributes.
    pub(super) fn record(&mut self, node: Node<'a>) {
        match node.kind() {
            "attribute_item" => {
                // Comments below the first attribute cannot be the test summary.
                if self.first_attr.is_none() {
                    self.first_attr = Some(node);
                    self.first_attr_comment = self.last_comment;
                }

                self.nodes.push(node);
            }
            "line_comment" | "block_comment" => {
                self.last_comment = Some(node);
                if is_outer_doc(node) {
                    self.nodes.push(node);
                }
            }
            _ => {}
        }
    }

    /// True when a comment sits directly above the item's first attribute (or
    /// its body, when it carries no attributes).
    ///
    /// Accepts any line or block comment on the line directly above the
    /// boundary. Outer docs (`///`/`/** */`), inner docs (`//!`/`/*! */`),
    /// and plain `//`/`/* */` comments all count.
    ///
    /// The last line of a multi-line run counts. A blank line between the
    /// comment and the boundary breaks the run.
    pub(super) fn has_summary_comment(&self, body: Node<'a>, source: &str) -> bool {
        let (comment, target) = match self.first_attr {
            Some(attr) => (self.first_attr_comment, attr),
            None => (self.last_comment, body),
        };

        comment.is_some_and(|c| comment_adjacent(c, target, source))
    }

    /// Tree-sitter puts the attribute path and arguments inside `attribute_item`.
    fn attributes(&self) -> impl Iterator<Item = Node<'a>> + '_ {
        self.nodes
            .iter()
            .filter(|n| n.kind() == "attribute_item")
            .filter_map(|&node| child_of_kind(node, "attribute"))
    }

    /// The last path segment covers bare and framework markers like `#[tokio::test]`.
    pub(super) fn is_test_fn(&self, source: &str) -> bool {
        self.attributes().any(|attr| {
            matches!(
                attr_last_segment(attr, source),
                Some("test" | "rstest" | "test_case")
            )
        })
    }

    /// Only a single `test` argument qualifies, not `#[cfg(any(test, ...))]`.
    pub(in super::super) fn is_test_module(&self, source: &str) -> bool {
        for attr in self.attributes() {
            if attr_first_segment(attr, source) != Some("cfg") {
                continue;
            }

            let args = match attr.child_by_field_name("arguments") {
                Some(args) if args.kind() == "token_tree" && args.named_child_count() == 1 => args,
                _ => continue,
            };

            if let Some(arg) = args.named_child(0)
                && arg.kind() == "identifier"
                && text_of(arg, source) == Some("test")
            {
                return true;
            }
        }

        false
    }
}

/// Extract the text of each outer doc comment from the pending trivia nodes,
/// in source order.
///
/// Covers both equivalent spellings of an outer doc line:
///
/// - `/// foo` / `/** foo */` comments: the `doc` field child (`doc_comment`)
///   preserves the leading space (e.g. ` foo`).
/// - The trailing newline (part of the `doc_comment` node for line comments)
///   is stripped to match syn's `#[doc = " foo"]` value semantics.
/// - `#[doc = "..."]` attributes: the literal's `string_content` text (sans
///   surrounding quotes) is the value syn stores for the attribute form.
///   A `#[doc = " foo"]` line yields ` foo` - identical to the `/// foo`
///   form.
///
/// List-form `#[doc(...)]` (e.g. `#[doc(hidden)]`) and non-`doc` attributes
/// contribute no doc text.
pub(super) fn extract_doc_comments(trivia: &[Node], source: &str) -> Vec<String> {
    let mut docs = Vec::new();
    for node in trivia {
        match node.kind() {
            "line_comment" | "block_comment" => {
                if !is_outer_doc(*node) {
                    continue;
                }

                if let Some(doc) = node.child_by_field_name("doc")
                    && let Ok(text) = doc.utf8_text(source.as_bytes())
                {
                    // Line doc comments include the trailing newline in the
                    // `doc_comment` node; block docs do not. Strip trailing
                    // newlines.
                    docs.push(text.trim_end_matches(['\n', '\r']).to_string());
                }
            }
            "attribute_item" => {
                if let Some(content) = doc_attribute_content(*node, source)
                    && let Ok(text) = content.utf8_text(source.as_bytes())
                {
                    docs.push(text.to_string());
                }
            }
            _ => {}
        }
    }

    docs
}

/// True when a `line_comment`/`block_comment` node is an OUTER doc comment
/// (`///` or `/** */`), i.e. it has an `outer` field.
///
/// Shared by attachment classification here and the language module's Rust
/// doc-region producer.
///
/// # Arguments
///
/// - `node` - the `line_comment` or `block_comment` node to test.
pub(crate) fn is_outer_doc(node: Node) -> bool {
    node.child_by_field_name("outer").is_some()
}

/// Extract the `string_content` node of a `#[doc = "..."]` attribute
/// item: the literal's text between its quotes, positioned where the
/// text starts in the file.
///
/// Shared by doc-comment extraction here and the language module's Rust
/// doc-region producer, which reads the value's lines from the node's
/// text and start row.
///
/// Returns `None` when `item` is not a doc attribute with a single
/// string value:
///
/// - a list form (`#[doc(hidden)]`) or any attribute named other than
///   `doc`,
/// - a scoped path (`#[path::doc = "..."]`),
/// - a value that is not one string literal.
///
/// # Arguments
///
/// - `item` - the `attribute_item` node to read.
/// - `source` - the full source text for text extraction.
pub(crate) fn doc_attribute_content<'a>(item: Node<'a>, source: &str) -> Option<Node<'a>> {
    doc_attribute_value(item, source)
        .filter(|value| value.kind() == "string_literal")
        .and_then(|value| child_of_kind(value, "string_content"))
}

/// Read an unscoped `doc` assignment without evaluating it.
///
/// # Arguments
///
/// - `item`: inner or outer attribute.
/// - `source`: Rust source containing `item`.
///
/// # Returns
///
/// The assigned expression or [`None`] for other attributes.
pub(crate) fn doc_attribute_value<'a>(item: Node<'a>, source: &str) -> Option<Node<'a>> {
    let attr = child_of_kind(item, "attribute")?;

    // The attribute path must be exactly `doc` (a plain identifier, not scoped).
    let path = attr_path(attr)?;
    if path.kind() != "identifier" || path.utf8_text(source.as_bytes()).ok()? != "doc" {
        return None;
    }

    attr.child_by_field_name("value")
}

/// First path segment of an `attribute` node's path (e.g. `cfg` in `#[cfg(...)]`).
fn attr_first_segment<'a>(attr: Node<'a>, source: &'a str) -> Option<&'a str> {
    attr_path(attr).and_then(|p| first_segment(p, source))
}

/// Last path segment of an `attribute` node's path (e.g. `test` in
/// `#[tokio::test]`).
fn attr_last_segment<'a>(attr: Node<'a>, source: &'a str) -> Option<&'a str> {
    let path = attr_path(attr)?;
    match path.kind() {
        "identifier" => path.utf8_text(source.as_bytes()).ok(),
        "scoped_identifier" => path
            .child_by_field_name("name")
            .and_then(|n| n.utf8_text(source.as_bytes()).ok()),
        _ => None,
    }
}

/// The attribute's path child (identifier/scoped_identifier/etc.).
fn attr_path(attr: Node<'_>) -> Option<Node<'_>> {
    let count = attr.named_child_count() as u32;
    (0..count).find_map(|i| {
        let c = attr.named_child(i)?;
        matches!(c.kind(), "identifier" | "scoped_identifier").then_some(c)
    })
}

/// True when `comment` ends on the line directly above `target`.
///
/// A line comment carries its trailing newline in the node, so its end
/// position already sits on the next line; a block comment does not.
fn comment_adjacent(comment: Node<'_>, target: Node<'_>, source: &str) -> bool {
    let end = comment.end_byte();
    let ends_with_newline = end > 0 && source.as_bytes()[end - 1] == b'\n';

    comment.end_position().row - usize::from(ends_with_newline) + 1 == target.start_position().row
}
