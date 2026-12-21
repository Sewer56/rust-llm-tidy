//! C# parsing: tree-sitter-c-sharp sources into the shared item model.
//!
//! [`parse`] walks a `compilation_unit` and emits one [`SourceItem`]
//! per top-level declaration: using directives, namespaces, types,
//! preprocessor directives, statements.
//!
//! Namespace and type bodies also carry [`TypeMember`] lists so
//! the reorder engine can permute members.
//!
//! # Spans
//!
//! Spans follow the source module's back-to-back layout.
//!
//! Each item's `end` is the byte after its trailing newline. Every non-first
//! item's `start` is the previous item's `end`.
//!
//! The blank lines and comments preceding an item travel with it.
//!
//! The first item's start extends over its own `///` doc-comment run
//! only; anything above lands in the preamble.
//!
//! # Members
//!
//! A body (namespace, class, struct, interface, record) emits members
//! only when its declaration list holds no preprocessor directive.
//!
//! - The grammar groups `#if`/`#else`/`#endif` runs into single
//!   `preproc_*` nodes.
//! - Other directives (`#region`, `#define`, ...) are standalone nodes.
//!
//! A body carrying any of them is kept whole rather than permuted: a
//! directive must never move independently of the code it governs.
//!
//! # Regions
//!
//! Items and members carry the preprocessor region id of their
//! declaration line from one [`Regions`] scan.
//!
//! A scan that rejects the source leaves region `0` everywhere. The
//! reorder pass re-checks the scan and degrades to a no-op. The
//! fallback never authorizes a move.
//!
//! # Children
//!
//! - `call_targets`: call-target naming without receiver typing.
//!
//! # Re-exports
//!
//! - `call_target_name`, `qualified_call_target`, `receiver_value_names`:
//!   the call-target reads, shared with the DOC002 analysis.

use super::regions::Regions;
use crate::source::line_endings::end_past_newline;
use crate::source::{ItemKind, ParseResult, SourceItem, TypeMember, VisibilityTier};
pub(crate) use call_targets::{call_target_name, qualified_call_target, receiver_value_names};

mod call_targets;

/// Attribute names marking a test method, per the accepted marker set; the
/// customary `Attribute` suffix is stripped before matching.
const TEST_MARKER_ATTRIBUTES: &[&str] = &["TestMethod", "Test", "Fact", "Theory"];

/// The declaration name of `node`, if it has a meaningful one.
///
/// Fields and event fields report their first declared variable. Their
/// `variable_declaration` child carries no field name, so it is found
/// by kind. Operators report their operator token. Everything else
/// reports its `name` field.
pub(crate) fn declaration_name(node: tree_sitter::Node<'_>, source: &str) -> Option<String> {
    let kind = node.kind();
    let text = |n: tree_sitter::Node<'_>| n.utf8_text(source.as_bytes()).unwrap_or("").to_string();
    if matches!(kind, "field_declaration" | "event_field_declaration") {
        let mut cursor = node.walk();
        let variable_declaration = node
            .children(&mut cursor)
            .find(|child| child.kind() == "variable_declaration")?;
        let mut declarators = variable_declaration.walk();
        let declarator = variable_declaration
            .children(&mut declarators)
            .find(|child| child.kind() == "variable_declarator")?;
        return declarator.child_by_field_name("name").map(text);
    }

    if kind == "operator_declaration" {
        return node.child_by_field_name("operator").map(text);
    }

    node.child_by_field_name("name").map(text)
}

/// The declared return-type text of a `method_declaration` node.
///
/// Methods only: constructors, properties, operators, and local
/// functions carry no return-type field, so they yield `None` by
/// construction. `void` methods still report `"void"`.
///
/// tree-sitter-c-sharp exposes the return type under the `returns`
/// field name (not `type`).
pub(crate) fn declared_return_type<'a>(
    node: tree_sitter::Node<'a>,
    source: &'a str,
) -> Option<&'a str> {
    if node.kind() != "method_declaration" {
        return None;
    }

    node.child_by_field_name("returns")
        .and_then(|ty| ty.utf8_text(source.as_bytes()).ok())
}

/// The `///` doc-comment lines directly above `node`, in source order.
///
/// A doc run is the longest chain of `///` comment siblings. Each
/// node sits on the line immediately above the next, with no blank
/// line between. The closest one sits directly above `node`.
///
/// Each entry keeps the text after `///` (so `/// Summary.` yields
/// `" Summary."`).
pub(crate) fn doc_comment_texts(node: tree_sitter::Node<'_>, source: &str) -> Vec<String> {
    doc_lines(doc_run_node(node, source), source)
}

/// 1-based line of `node`'s `///` doc run start, if it has one.
pub(crate) fn doc_run_start_line(node: tree_sitter::Node<'_>, source: &str) -> Option<usize> {
    doc_run_node(node, source).map(|run| run.start_position().row + 1)
}

/// True when a comment sits on the line directly above `node`, i.e. above
/// its attribute list when it carries one.
///
/// Accepts a `///` doc run or a plain `//` block. A blank line between the
/// comment and `node` breaks the run, and a comment below the attributes
/// does not count.
pub(crate) fn has_leading_comment(node: tree_sitter::Node<'_>, source: &str) -> bool {
    adjacent_comment_above(node, source).is_some()
}

/// True when `node` carries an attribute naming one of the accepted test
/// markers, matching the attribute name with its customary `Attribute`
/// suffix stripped.
pub(crate) fn has_test_marker(node: tree_sitter::Node<'_>, source: &str) -> bool {
    let mut cursor = node.walk();
    node.children(&mut cursor).any(|child| {
        child.is_named() && child.kind() == "attribute_list" && {
            let mut attrs = child.walk();
            child.children(&mut attrs).any(|attribute| {
                if !attribute.is_named() {
                    return false;
                }

                let Some(name) = attribute.child_by_field_name("name") else {
                    return false;
                };

                let Ok(text) = name.utf8_text(source.as_bytes()) else {
                    return false;
                };

                let bare = text.rsplit('.').next().unwrap_or(text);
                let bare = bare.strip_suffix("Attribute").unwrap_or(bare);
                TEST_MARKER_ATTRIBUTES
                    .iter()
                    .any(|marker| marker.eq_ignore_ascii_case(bare))
            })
        }
    })
}

/// Item kind of one declaration-list member.
///
/// Shared by the parse and the lint walk so members classify identically in
/// both.
pub(crate) fn member_kind(kind: &str) -> ItemKind {
    match kind {
        "field_declaration" => ItemKind::Const,
        "event_declaration" | "event_field_declaration" => ItemKind::Event,
        "constructor_declaration" => ItemKind::Constructor,
        "destructor_declaration" => ItemKind::Destructor,
        "delegate_declaration" => ItemKind::Delegate,
        "enum_declaration" => ItemKind::Enum,
        "property_declaration" | "indexer_declaration" => ItemKind::Property,
        "operator_declaration" | "conversion_operator_declaration" => ItemKind::Operator,
        "method_declaration" => ItemKind::Fn,
        "using_directive" => ItemKind::Using,
        "namespace_declaration" => ItemKind::Namespace,
        "class_declaration" => ItemKind::Class,
        "struct_declaration" => ItemKind::Struct,
        "interface_declaration" => ItemKind::Interface,
        "record_declaration" => ItemKind::Record,
        _ => ItemKind::Other,
    }
}

/// Named parameter identifiers of a method, constructor, delegate, or
/// indexer declaration; empty for other declarations.
pub(crate) fn parameter_names(node: tree_sitter::Node<'_>, source: &str) -> Vec<String> {
    let mut params = Vec::new();
    let Some(list) = node
        .child_by_field_name("parameters")
        .filter(|p| p.kind() == "parameter_list" || p.kind() == "bracketed_parameter_list")
    else {
        return params;
    };

    let mut cursor = list.walk();
    for child in list.children(&mut cursor) {
        if !child.is_named() || child.kind() != "parameter" {
            continue;
        }

        if let Some(name) = child
            .child_by_field_name("name")
            .map(|n| n.utf8_text(source.as_bytes()).unwrap_or("").to_string())
        {
            params.push(name);
        }
    }

    params
}

/// Parse a C# source file into the shared item model.
///
/// # Errors
///
/// Returns an error when the tree-sitter-c-sharp grammar cannot be
/// constructed, the parser rejects the language, or tree-sitter fails
/// to produce a syntax tree.
///
/// Syntactically invalid C# still parses (error-recovered); the reorder
/// pass declines such trees.
pub(crate) fn parse(source: &str) -> anyhow::Result<ParseResult> {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&super::c_sharp_language()?)?;
    let tree = parser
        .parse(source, None)
        .ok_or_else(|| anyhow::anyhow!("tree-sitter parse returned no tree"))?;

    let regions = Regions::scan(source);
    let mut items = Vec::with_capacity(tree.root_node().named_child_count().min(64));
    {
        let mut cursor = tree.root_node().walk();
        for node in tree.root_node().named_children(&mut cursor) {
            if node.kind() != "comment" {
                build_item(node, source, regions.as_ref()).push_top_level(source, &mut items);
            }
        }
    }

    Ok(ParseResult::from_items(source, tree, items))
}

/// The visibility tier of `node` from its `modifier` children.
///
/// Explicit modifiers only: `public` maps to [`VisibilityTier::Pub`],
/// and `internal` plus the `protected` family (including
/// `protected internal` and `private protected`) to
/// [`VisibilityTier::PubRestricted`].
///
/// Explicit `private` and no modifier at all map to
/// [`VisibilityTier::Private`].
pub(crate) fn visibility_of(node: tree_sitter::Node<'_>, source: &str) -> Option<VisibilityTier> {
    let mut saw_public = false;
    let mut saw_non_private = false;
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if !child.is_named() || child.kind() != "modifier" {
            continue;
        }

        match child.utf8_text(source.as_bytes()).unwrap_or("") {
            "public" => saw_public = true,
            "internal" | "protected" => saw_non_private = true,
            _ => {}
        }
    }

    Some(if saw_public {
        VisibilityTier::Pub
    } else if saw_non_private {
        VisibilityTier::PubRestricted
    } else {
        VisibilityTier::Private
    })
}

/// Start the item at its XML docs but use the declaration line for its region.
fn build_item(node: tree_sitter::Node<'_>, source: &str, regions: Option<&Regions>) -> SourceItem {
    let docs = doc_run_node(node, source);
    let first = docs.unwrap_or(node);
    let span = first.start_byte()..node.end_byte();
    let kind = top_level_kind(node.kind());
    let members = body_list(node)
        .filter(|list| !has_preproc_child(*list))
        .map(|list| build_members(list, source, regions))
        .unwrap_or_default();

    SourceItem {
        name: declaration_name(node, source),
        visibility: visibility_of(node, source),
        doc_comments: doc_lines(docs, source),
        params: parameter_names(node, source),
        is_test_fn: has_test_marker(node, source),
        region: region_of(regions, node),
        members,
        ..SourceItem::at(kind, span, first.start_position().row + 1)
    }
}

fn doc_lines(first: Option<tree_sitter::Node<'_>>, source: &str) -> Vec<String> {
    let mut current = match first {
        Some(comment) => comment,
        None => return Vec::new(),
    };

    let mut docs = Vec::new();
    loop {
        let text = current.utf8_text(source.as_bytes()).unwrap_or("");
        if let Some(rest) = text.strip_prefix("///") {
            docs.push(rest.to_string());
        }

        match current.next_named_sibling() {
            Some(next) if next.kind() == "comment" => current = next,
            _ => break,
        }
    }

    docs
}

/// The first `///` comment node of `node`'s doc run, if it has one.
///
/// A non-`///` comment ends the walk without discarding the run collected
/// so far. The run stays attached to the item. The plain comment above it
/// stays in the preamble (or in the previous item's span).
fn doc_run_node<'t>(node: tree_sitter::Node<'t>, source: &str) -> Option<tree_sitter::Node<'t>> {
    let mut current = node;
    while let Some(comment) = adjacent_comment_above(current, source) {
        let text = comment.utf8_text(source.as_bytes()).ok()?;
        if !text.starts_with("///") {
            break;
        }

        current = comment;
    }

    (current != node).then_some(current)
}

/// The comment sibling sitting on the line immediately above `node`, if any.
fn adjacent_comment_above<'t>(
    node: tree_sitter::Node<'t>,
    source: &str,
) -> Option<tree_sitter::Node<'t>> {
    let prev = node.prev_named_sibling()?;
    if prev.kind() != "comment" {
        return None;
    }

    let gap = &source[prev.end_byte()..node.start_byte()];
    is_adjacent_line(gap).then_some(prev)
}

/// Item kind of a top-level `compilation_unit` child.
fn top_level_kind(kind: &str) -> ItemKind {
    match kind {
        "using_directive" => ItemKind::Using,
        "namespace_declaration" | "file_scoped_namespace_declaration" => ItemKind::Namespace,
        "class_declaration" => ItemKind::Class,
        "struct_declaration" => ItemKind::Struct,
        "interface_declaration" => ItemKind::Interface,
        "record_declaration" => ItemKind::Record,
        "enum_declaration" => ItemKind::Enum,
        "delegate_declaration" => ItemKind::Delegate,
        _ => ItemKind::Other,
    }
}

/// The `declaration_list` body of a namespace or type declaration, if any.
fn body_list(node: tree_sitter::Node<'_>) -> Option<tree_sitter::Node<'_>> {
    node.child_by_field_name("body")
        .filter(|body| body.kind() == "declaration_list")
}

/// True when `list` holds any preprocessor directive node.
fn has_preproc_child(list: tree_sitter::Node<'_>) -> bool {
    let mut cursor = list.walk();
    list.children(&mut cursor)
        .any(|c| c.is_named() && c.kind().starts_with("preproc"))
}

/// Build the member list of one `declaration_list` body, tiling spans
/// back-to-back.
///
/// The first member starts right after the opening
/// brace's newline. Later members start at the previous member's
/// end.
///
/// Each member's end is the byte after its trailing newline.
///
/// A body whose members do not each occupy their own lines emits no
/// members instead. Line-tiled spans cannot represent the body. It
/// stays whole rather than permuting into a guessed rewrite.
///
/// That covers several members on one line. It also covers a first
/// member sharing the opening brace's row or preceded by any bytes on
/// that row. Finally, it covers a last member sharing the closing
/// brace's line.
///
/// Blank lines and comments on their own rows after the brace stay
/// tileable: they travel with the first member.
fn build_members(
    list: tree_sitter::Node<'_>,
    source: &str,
    regions: Option<&Regions>,
) -> Vec<TypeMember> {
    let open = list.child(0).filter(|b| b.kind() == "{");
    let closing_row = list
        .child(list.child_count().saturating_sub(1))
        .map(|brace| brace.start_position().row);
    let brace_end = open.map_or(list.start_byte(), |b| b.end_byte());
    let mut start = skip_one_line_ending(brace_end, source);
    let mut previous_row = open.map(|b| b.end_position().row);
    let mut members = Vec::with_capacity(list.named_child_count().min(64));
    let mut cursor = list.walk();
    for node in list.named_children(&mut cursor) {
        if node.kind() == "comment" {
            continue;
        }

        // A shared line would move part of a neighboring declaration or brace.
        if previous_row.is_some_and(|row| row >= node.start_position().row)
            || closing_row.is_some_and(|row| row <= node.end_position().row)
        {
            return Vec::new();
        }

        if members.is_empty() && open.is_some() {
            let gap = &source[brace_end..node.start_byte()];
            if gap
                .split_once('\n')
                .is_some_and(|(before, _)| !before.trim_matches('\r').is_empty())
            {
                return Vec::new();
            }
        }

        let end = end_past_newline(source, node.end_byte());
        members.push(TypeMember::new(
            start,
            end,
            region_of(regions, node),
            member_kind(node.kind()),
            declaration_name(node, source),
        ));
        start = end;
        previous_row = Some(node.end_position().row);
    }

    members
}

/// The preprocessor region id of `node`'s declaration line.
fn region_of(regions: Option<&Regions>, node: tree_sitter::Node<'_>) -> u32 {
    regions
        .map(|r| r.id_of_line(node.start_position().row + 1))
        .unwrap_or(0)
}

/// True when `gap` is exactly one line ending plus horizontal whitespace,
/// so the two nodes sit on adjacent source lines.
fn is_adjacent_line(gap: &str) -> bool {
    let Some((before, after)) = gap.split_once('\n') else {
        return false;
    };

    before.chars().all(|c| c == '\r') && after.chars().all(|c| c == ' ' || c == '\t')
}

/// Leave the opening brace's newline outside the first member's span.
fn skip_one_line_ending(pos: usize, source: &str) -> usize {
    match &source.as_bytes()[pos..] {
        [b'\r', b'\n', ..] => pos + 2,
        [b'\n', ..] => pos + 1,
        _ => pos,
    }
}
