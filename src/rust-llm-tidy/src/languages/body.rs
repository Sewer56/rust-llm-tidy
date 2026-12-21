//! Identify simple bodies for Rust and C# documentation checks.

use tree_sitter::Node;

/// Checks whether DOC004 and DOC011 can skip a member.
///
/// # Arguments
///
/// - `member`: a Rust function or C# member declaration.
///
/// # Returns
///
/// `true` for one line of code or one top-level statement or expression.
/// For an indexer with accessors, each accessor must pass.
pub(crate) fn has_simple_body(member: Node<'_>) -> bool {
    if let Some(body) = member.child_by_field_name("body") {
        return simple_body(body);
    }

    if member.kind() != "indexer_declaration" {
        return false;
    }

    // C# indexers share parameter docs across all accessors.
    let list = match member.child_by_field_name("accessors") {
        Some(list) => list,
        None => return member.child_by_field_name("value").is_some_and(simple_body),
    };

    let mut cursor = list.walk();
    let mut accessors = list.named_children(&mut cursor).filter(|n| !n.is_extra());
    accessors.next().is_some_and(has_simple_body) && accessors.all(has_simple_body)
}

fn simple_body(body: Node<'_>) -> bool {
    if body.has_error() {
        return false;
    }

    match body.kind() {
        "arrow_expression_clause" => return true,
        "block" => {}
        _ => return false,
    }

    let mut cursor = body.walk();
    let mut first_row = None;
    for node in body.named_children(&mut cursor).filter(|n| !n.is_extra()) {
        match node.kind() {
            "attribute_item" | "inner_attribute_item" | "empty_statement" => continue,
            "preproc_if" => return false, // One branch can hide several statements.
            _ => {}
        }

        // A second statement must end on the line where the first started.
        match first_row {
            None => first_row = Some(node.start_position().row),
            Some(row) if node.end_position().row != row => return false,
            _ => {}
        }
    }

    first_row.is_some()
}
