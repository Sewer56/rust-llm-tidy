//! Space statements in Rust and C# blocks.

use super::{SpacingEdit, attachment_line_start, has_blank_line, overlaps_span};
use crate::source::ItemKind;
use core::ops::Range;
use tree_sitter::Node;

/// Collect missing blank lines in one block.
///
/// # Arguments
///
/// - `block`: Statement block.
/// - `source`: Parsed file text.
/// - `protected`: Excluded byte ranges.
/// - `out`: File edits.
pub(super) fn check(
    block: Node<'_>,
    source: &str,
    protected: &[Range<usize>],
    out: &mut Vec<SpacingEdit>,
) {
    let mut previous = None;
    let mut leading = None;
    let mut end = block.start_byte();
    let mut cursor = block.walk();
    for node in block.named_children(&mut cursor) {
        // Blank lines and directives break attachment.
        let kind = node.kind();
        let directive = kind.starts_with("preproc_");
        let gap = &source[end..node.start_byte()];
        if directive || has_blank_line(gap) {
            previous = None;
            leading = None;
        }

        end = node.end_byte();
        if directive || matches!(kind, "label" | "inner_attribute_item" | "empty_statement") {
            continue;
        }

        // Leave trailing comments with the previous statement.
        if matches!(
            kind,
            "comment" | "line_comment" | "block_comment" | "attribute_item"
        ) {
            // Rust doc comments can consume the next gap's first newline.
            if source.as_bytes()[end - 1] == b'\n' {
                end -= 1;
            }

            if leading.is_none() && attachment_line_start(node, source).is_some() {
                leading = Some(node);
            }

            continue;
        }

        // Wait for a statement so we never insert before `}`.
        let first = leading.take().unwrap_or(node);
        let prev = match previous.replace(node) {
            Some(prev) => prev,
            None => continue,
        };

        let comment = first != node && first.kind() != "attribute_item" && gap.contains('\n');
        if !comment && !ends_scope(prev, source) {
            continue;
        }

        let byte = match attachment_line_start(first, source) {
            Some(byte) => byte,
            None => continue,
        };

        if protected
            .iter()
            .any(|r| overlaps_span(r, prev.start_byte(), end))
        {
            continue;
        }

        out.push(SpacingEdit {
            byte,
            line: first.start_position().row as u32 + 1,
            kind: ItemKind::Other,
            prev: if comment { "statement" } else { "scope" }.into(),
            next: if comment { "comment" } else { "statement" }.into(),
        });
    }
}

fn ends_scope(node: Node<'_>, source: &str) -> bool {
    // Include Rust bindings like `let x = unsafe { ... };`.
    let text = &source[node.byte_range()];
    let tail = text.strip_suffix(';').unwrap_or(text).trim_end();
    if !tail.ends_with('}') {
        return false;
    }

    // A multiline condition can have a one-line body.
    let end = node.start_byte() + tail.len();
    let body = match node.named_descendant_for_byte_range(end - 1, end) {
        Some(body) => body,
        None => return false,
    };

    matches!(body.kind(), "block" | "match_block" | "switch_body")
        && body.start_position().row != body.end_position().row
}

#[cfg(test)]
mod tests {
    use super::super::fix_spacing;
    use indoc::indoc;
    use rstest::rstest;

    // ── Statement gaps ───────────────────────────────────────────────────────

    #[rstest]
    #[case::sections(indoc! {"
        class C { void Test() {
            // Arrange
            Prepare();
            // Act
            Run(); // measure this
            // Assert
            // Check the output.
            Check();
        } }
    "}, "cs", &[4, 6])]
    #[case::scopes(indoc! {"
        fn save() {
            let n = items.len();
            for i in 0..n {
                process(i);
            }
            let data = unsafe {
                read()
            };
            validate(data);
            /* Save the
               result. */
            write(data);
        }
    "}, "rs", &[6, 9, 10])]
    #[case::branches(indoc! {"
        class C { void Run() {
            if (ready) {
                Start();
            } else {
                Wait();
            }
            Finish();
        } }
    "}, "cs", &[7])]
    #[case::detached(indoc! {"
        fn load() {
            if ready { start(); }
            let data = unsafe { read() };
            /* inline */ read_header();
            // Read the entries.

            read_entries();
            /// Details.

            fn helper() {}
        }
    "}, "rs", &[])]
    fn spacing_should_separate_steps(
        #[case] source: &str,
        #[case] ext: &str,
        #[case] lines: &[u32],
    ) {
        // Arrange
        let mut expected = String::new();
        for (i, line) in source.split_inclusive('\n').enumerate() {
            if lines.contains(&(i as u32 + 1)) {
                expected.push('\n');
            }

            expected.push_str(line);
        }

        // Act
        let (output, edits) = fix_spacing(source, ext, &[]).unwrap();

        // Assert
        assert_eq!(output, expected);
        assert!(edits.iter().map(|edit| edit.line).eq(lines.iter().copied()));
        assert!(fix_spacing(&output, ext, &[]).unwrap().1.is_empty());
    }
}
