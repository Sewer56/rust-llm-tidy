//! Match Rust declarations to their leading comments and attributes.
//!
//! The file and impl walkers share the same attachment rules. Each walker
//! decides which declarations to keep and how much surrounding text to include.

use self::signature::{
    classify_visibility, extract_param_names, field_ident_text, find_macro_invocation,
    first_ident_of_type, last_path_segment, result_error_type, return_kind, returns_result,
};
use self::trivia::{PendingTrivia, extract_doc_comments};
pub(crate) use self::trivia::{doc_attribute_content, doc_attribute_value, is_outer_doc};
use crate::languages::body::has_simple_body;
use crate::source::{ItemKind, SourceItem};
use tree_sitter::Node;

mod signature;
mod trivia;

/// Only recognized items consume pending docs. An error-recovery node between
/// `///` and the declaration must not cause the walker to lose that comment.
pub(super) fn for_each_item<'tree>(
    container: Node<'tree>,
    mut visit: impl FnMut(Node<'tree>, ItemKind, &PendingTrivia<'tree>),
) {
    let mut pending = PendingTrivia::default();
    let mut cursor = container.walk();
    for node in container.named_children(&mut cursor) {
        let kind = match node.kind() {
            "function_item" => ItemKind::Fn,
            "struct_item" => ItemKind::Struct,
            "enum_item" => ItemKind::Enum,
            "union_item" => ItemKind::Union,
            "type_item" => ItemKind::Type,
            "impl_item" => ItemKind::Impl,
            "mod_item" => ItemKind::Mod,
            "trait_item" => ItemKind::Trait,
            "const_item" => ItemKind::Const,
            "static_item" => ItemKind::Static,
            "use_declaration" => ItemKind::Use,
            "extern_crate_declaration" => ItemKind::Extern,
            "macro_definition" => ItemKind::Macro,
            "foreign_mod_item" => ItemKind::Other,
            "macro_invocation" => ItemKind::MacroInvocation,
            // Keep the statement wrapper so the span includes the `;` in `foo!();`.
            "expression_statement"
                if node.named_child_count() == 1 && find_macro_invocation(node).is_some() =>
            {
                ItemKind::MacroInvocation
            }
            _ => {
                pending.record(node);
                continue;
            }
        };

        visit(node, kind, &pending);
        pending.clear();
    }
}

/// Build the diagnostic span first. The file walker extends it to whole lines
/// for reordering, without changing the line reported by lints.
pub(super) fn source_item<'tree>(
    body: Node<'tree>,
    kind: ItemKind,
    pending: &PendingTrivia<'tree>,
    source: &str,
) -> SourceItem {
    let first = pending.nodes.first().copied().unwrap_or(body);
    let span = first.start_byte()..body.end_byte();
    let mut item = SourceItem {
        doc_comments: extract_doc_comments(&pending.nodes, source),
        has_summary_comment: pending.has_summary_comment(body, source),
        ..SourceItem::at(kind, span, first.start_position().row + 1)
    };

    // Most declarations share a name and visibility. An impl has a target
    // instead of a name, and a macro invocation takes its name from its path.
    match kind {
        ItemKind::Impl => {
            item.impl_target = body
                .child_by_field_name("type")
                .and_then(|ty| first_ident_of_type(ty, source));
            item.is_trait_impl = body.child_by_field_name("trait").is_some();
        }
        ItemKind::MacroInvocation => {
            item.name = find_macro_invocation(body)
                .and_then(|node| node.child_by_field_name("macro"))
                .and_then(|path| last_path_segment(path, source));
        }
        ItemKind::Macro => item.name = field_ident_text(body, "name", source),
        ItemKind::Use | ItemKind::Extern => item.visibility = classify_visibility(body),
        ItemKind::Other => {}
        _ => {
            item.name = field_ident_text(body, "name", source);
            item.visibility = classify_visibility(body);
        }
    }

    match kind {
        ItemKind::Fn => {
            item.has_simple_body = has_simple_body(body);
            item.params = extract_param_names(body, source);
            item.is_test_fn = pending.is_test_fn(source);
            item.returns_result = returns_result(body, source);
            item.result_error_type = result_error_type(body, source);
            item.return_kind = return_kind(body, source);
        }
        ItemKind::Mod => {
            item.is_test_module = pending.is_test_module(source);
            item.is_inline = body.child_by_field_name("body").is_some();
        }
        _ => {}
    }

    item
}

/// First named child of `node` whose kind equals `kind`.
fn child_of_kind<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    let count = node.named_child_count() as u32;
    (0..count).find_map(|i| {
        let c = node.named_child(i)?;
        (c.kind() == kind).then_some(c)
    })
}

/// Leftmost identifier `&str` of a path/type node.
fn first_segment<'a>(node: Node<'a>, source: &'a str) -> Option<&'a str> {
    match node.kind() {
        "identifier" | "type_identifier" => node.utf8_text(source.as_bytes()).ok(),
        "scoped_identifier" | "scoped_type_identifier" => node
            .child_by_field_name("path")
            .and_then(|p| first_segment(p, source)),
        "generic_type" => node
            .child_by_field_name("type")
            .and_then(|t| first_segment(t, source)),
        _ => None,
    }
}

/// True when `node` has any named child whose kind satisfies `pred`.
fn named_child_exists(node: Node<'_>, pred: impl Fn(&str) -> bool) -> bool {
    let count = node.named_child_count() as u32;
    (0..count).any(|i| node.named_child(i).is_some_and(|c| pred(c.kind())))
}

/// Text of a node if it is a simple identifier-ish leaf.
fn text_of<'a>(node: Node<'a>, source: &'a str) -> Option<&'a str> {
    if matches!(node.kind(), "identifier" | "type_identifier") {
        node.utf8_text(source.as_bytes()).ok()
    } else {
        None
    }
}
