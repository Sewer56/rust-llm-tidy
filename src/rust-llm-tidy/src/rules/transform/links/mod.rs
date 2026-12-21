//! Collapse inline links to reference form in Markdown and doc comments.
//!
//! [`fix_links`] scans `input` for inline links `[text](url)`, rewrites every
//! eligible occurrence to the reference form `[text]`, and records a
//! `[text]: url` definition.
//!
//! Threshold 1 hoists every eligible link, including a single use and
//! intra-doc `Self::…` / `crate::…` targets.
//!
//! Eligible `(text, url)` pairs:
//!
//! - appear at least `min_occurrences` times in the non-fenced input
//! - have no existing `[text]:` definition for the text
//! - use a valid label: non-blank and free of `[`/`]` bytes
//!
//! A label with an unescaped bracket or a blank label makes the hoisted
//! `[text]: url` line parse as paragraph text. Escaped brackets are declined
//! too, keeping the rule simple.
//!
//! A badge's outer `[![alt](img)](url)` link is therefore declined while its
//! flat inner image still hoists.
//!
//! Skipped forms stay unchanged:
//!
//! - autolinks (`<...>`)
//! - whitespace/newline-URL forms
//! - already-reference-style links (`[text][ref]`, `[text][]`, `[text]`)
//! - escaped `\[` opens (a literal bracket, never a link)
//! - links whose text already has a definition
//! - links whose text contains brackets or is blank
//! - links inside fenced code blocks
//!
//! Definitions are placed by content, not by file type:
//!
//! - Comment context: input carries lines with a marker from `prefixes`
//!   outside code fences. Each `[text]: url` definition goes at the end of
//!   every comment block using the label. Each is prefixed like that block.
//! - Links on lines outside a comment block are left alone.
//! - Markdown context (everything else): one document-scoped trailing
//!   definition block is appended at the end of the input. It is separated
//!   from a trailing paragraph by a blank line.
//!
//!   CommonMark forbids a link reference definition from interrupting a
//!   paragraph, so a separator is required.
//!
//! Definitions use the source's dominant line ending.
//!
//! The function is idempotent and returns a borrowed [`Cow`] with empty pairs
//! when nothing is eligible.
//!
//! # Performance
//!
//! The threshold-one path first rejects input without the exact `](`
//! inline-link shape, then parses each eligible occurrence once.
//!
//! Newlines use vectorized `memchr`; small candidate/span sets stay inline;
//! rewriting copies directly between saved spans with exact output capacity.
//!
//! Reference-only and link-free input returns [`Cow::Borrowed`] without
//! allocation.
//!
//! # Example
//!
//! ```rust
//! # use std::borrow::Cow;
//! use rust_llm_tidy::rules::transform::fix_links;
//!
//! // Markdown: a single use still hoists, with a trailing definition.
//! let input = "see [A](http://x)\n";
//! let expected = "see [A]\n\n[A]: http://x\n";
//! let (out, pairs) = fix_links(input, &[], 1);
//! assert_eq!(out.into_owned(), expected);
//! assert_eq!(pairs, [("[A](http://x)".to_string(), "[A]".to_string())]);
//! assert!(matches!(fix_links(expected, &[], 1).0, Cow::Borrowed(_)));
//! ```

use self::scan::{definition_text, doc_block_key, line_segments, step_fence};
use crate::rules::transform::tables::{split_terminator, strip_comment_prefix};
use fast::rewrite::{
    append_block_definitions, append_definitions, dominant_line_ending, replacement_pair,
    rewrite_links, rewrite_links_track, tally_links,
};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

mod fast;
mod scan;

/// Collapse each inline link `[text](url)` to reference form when its
/// `(text, url)` pair appears at least `min_occurrences` times in the
/// non-fenced input.
///
/// Comment lines are recognized by the markers in `prefixes`: a hoisted
/// link keeps its prefix. Each `[text]: url` definition lands inside
/// every comment block using the label.
///
/// Without any marker (plain markdown), one definition block is appended at
/// the end of the document.
///
/// `min_occurrences = 1` hoists every eligible link, single-use and
/// intra-doc included.
///
/// # Arguments
///
/// - `input` - the Markdown or commented source to rewrite.
/// - `prefixes` - the language's line-comment markers, longest first (e.g.
///   `["///", "//"]`); an empty slice handles plain markdown.
/// - `min_occurrences` - how often a `(text, url)` pair must occur to hoist;
///   values below 1 are treated as 1.
///
/// # Returns
///
/// The rewritten text plus one `(before, after)` pair per hoisted link, in
/// document order. Nothing eligible borrows `input` back with no pairs.
pub fn fix_links<'a>(
    input: &'a str,
    prefixes: &[&str],
    min_occurrences: usize,
) -> (Cow<'a, str>, Vec<(String, String)>) {
    if min_occurrences <= 1 {
        return fast::fix_links_one(input, prefixes);
    }

    fix_links_counted(input, prefixes, min_occurrences)
}

/// Counted implementation used for configurable thresholds above one and as a
/// differential correctness oracle for the specialized threshold-one engine.
fn fix_links_counted<'a>(
    input: &'a str,
    prefixes: &[&str],
    min_occurrences: usize,
) -> (Cow<'a, str>, Vec<(String, String)>) {
    // Fast path: no link-opening bracket means nothing can change.
    if !input.contains('[') {
        return (Cow::Borrowed(input), Vec::new());
    }

    // Pass 1: tally eligible inline links (outside code fences) and record
    // the texts of every existing `[text]:` definition.
    //
    // The texts prevent re-definition, and the pass detects whether the
    // input is comment-block content.
    //
    // Splitting each line once (into content/body) feeds the fence step, the
    // link tally, and the comment-context detection. The `contains('[')`
    // guard skips link work for the common bracket-less line.
    let mut fence_stack: Vec<(char, usize)> = Vec::new();
    let mut counts: HashMap<(&str, &str), usize> = HashMap::new();
    let mut order: Vec<(&str, &str)> = Vec::new();
    let mut existing: HashSet<&str> = HashSet::new();
    let mut doc_context = false;
    for (_, segment) in line_segments(input) {
        let (content, _) = split_terminator(segment);
        let (prefix, body) = strip_comment_prefix(content, prefixes);
        let fence_delim = step_fence(&mut fence_stack, body);

        // Content-based comment-context detection: a marker-prefixed line
        // outside a code fence (including a fence delimiter that itself
        // carries the marker).
        if !prefix.is_empty() && (fence_delim || fence_stack.is_empty()) {
            doc_context = true;
        }

        if fence_delim || !fence_stack.is_empty() {
            continue;
        }

        if !body.contains('[') {
            continue;
        }

        if let Some(key) = definition_text(body) {
            existing.insert(key);
        }

        tally_links(body, &mut counts, &mut order);
    }

    // Hoist set: pairs seen at least `min_occurrences` times whose text is not
    // already defined.
    //
    // `existing.insert(text)` returns false for pre-existing definitions and
    // also dedups by text. We therefore never emit two `[text]:` lines for
    // one text. The first-seen `(text, url)` for a repeated text wins.
    let mut hoist: Vec<(&str, &str)> = Vec::new();
    let mut hoist_set: HashSet<(&str, &str)> = HashSet::new();
    for &(text, url) in &order {
        if counts[&(text, url)] >= min_occurrences && existing.insert(text) {
            hoist_set.insert((text, url));
            hoist.push((text, url));
        }
    }

    if hoist.is_empty() {
        return (Cow::Borrowed(input), Vec::new());
    }

    let le = dominant_line_ending(input);
    if doc_context {
        rewrite_doc_context(input, prefixes, &hoist_set, le)
    } else {
        rewrite_markdown(input, prefixes, &hoist_set, &hoist, le)
    }
}

/// Rewrite eligible inline links in comment-block context.
///
/// Hoisted links inside a marker-prefixed block become `[text]`; a
/// `[text]: url` definition is appended to every block that uses the label.
///
/// Links on lines outside a comment block are never rewritten or defined.
/// Output is allocated lazily, so an untouched input costs only the per-line
/// `[` check.
fn rewrite_doc_context<'a>(
    input: &'a str,
    prefixes: &[&str],
    hoist_set: &HashSet<(&'a str, &'a str)>,
    le: &'a str,
) -> (Cow<'a, str>, Vec<(String, String)>) {
    // Lazily-allocated output; stays `None` when nothing actually changes.
    let mut out: Option<String> = None;
    let mut fence_stack: Vec<(char, usize)> = Vec::new();

    // The comment block currently being emitted, its prefix, and its
    // hoisted pairs (defined-when-flushed), tracked for O(1) dedup.
    let mut cur_block: Option<&str> = None;
    let mut cur_defs: Vec<(&str, &str)> = Vec::new();
    let mut cur_defs_seen: HashSet<(&str, &str)> = HashSet::new();
    let mut hoisted: Vec<(&str, &str)> = Vec::new();
    let mut hoisted_seen: HashSet<(&str, &str)> = HashSet::new();

    for (seg_start, segment) in line_segments(input) {
        let (content, term) = split_terminator(segment);
        let (prefix, body) = strip_comment_prefix(content, prefixes);
        let block_key = doc_block_key(prefix);

        // Close the previous block the moment the line leaves it.
        //
        // Leaving means a new block, a non-comment line, or a fence carries
        // a different key. So each using comment gets exactly one
        // in-comment definition copy.
        if block_key != cur_block {
            flush_block_defs(&mut out, cur_block, &mut cur_defs, &mut cur_defs_seen, le);
            cur_block = block_key;
        }

        let fence_delim = step_fence(&mut fence_stack, body);
        if fence_delim || !fence_stack.is_empty() || prefix.is_empty() || !body.contains('[') {
            // Fence line, fenced line, or line outside a comment block:
            // never rewritten.
            if let Some(o) = out.as_mut() {
                o.push_str(segment);
            }

            continue;
        }

        // A non-fenced comment line with a link: hoist eligible pairs,
        // collecting the ones used in this block for its definition lines.
        match rewrite_links_track(prefix, body, term, hoist_set, |t, u| {
            if cur_defs_seen.insert((t, u)) {
                cur_defs.push((t, u));
            }

            if hoisted_seen.insert((t, u)) {
                hoisted.push((t, u));
            }
        }) {
            Some(rewritten) => {
                let o = ensure_output(&mut out, input, seg_start);
                o.push_str(&rewritten);
            }
            None => {
                if let Some(o) = out.as_mut() {
                    o.push_str(segment);
                }
            }
        }
    }

    flush_block_defs(&mut out, cur_block, &mut cur_defs, &mut cur_defs_seen, le);

    if hoisted.is_empty() {
        return (Cow::Borrowed(input), Vec::new());
    }

    let pairs = hoisted
        .iter()
        .map(|&(text, url)| replacement_pair(text, url))
        .collect();
    (
        Cow::Owned(out.expect("hoisted pairs imply changed output")),
        pairs,
    )
}

/// Rewrite eligible inline links in Markdown context (no marker-prefixed
/// lines), appending one document-scoped trailing definition block at the end.
fn rewrite_markdown<'a>(
    input: &'a str,
    prefixes: &[&str],
    hoist_set: &HashSet<(&'a str, &'a str)>,
    hoist: &[(&str, &str)],
    le: &'a str,
) -> (Cow<'a, str>, Vec<(String, String)>) {
    let mut out: Option<String> = None;
    let mut fence_stack: Vec<(char, usize)> = Vec::new();
    for (seg_start, segment) in line_segments(input) {
        let (content, term) = split_terminator(segment);
        let (_, body) = strip_comment_prefix(content, prefixes);
        let fence_delim = step_fence(&mut fence_stack, body);
        if fence_delim || !fence_stack.is_empty() || !body.contains('[') {
            if let Some(o) = out.as_mut() {
                o.push_str(segment);
            }

            continue;
        }

        match rewrite_links("", body, term, hoist_set) {
            Some(rewritten) => {
                let o = ensure_output(&mut out, input, seg_start);
                o.push_str(&rewritten);
            }
            None => {
                if let Some(o) = out.as_mut() {
                    o.push_str(segment);
                }
            }
        }
    }

    // Append hoisted `[text]: url` definitions at the end of the document.
    // Definitions use the source's dominant line ending, so CRLF stays CRLF.
    let mut buf = out.unwrap_or_else(|| {
        let mut s = String::with_capacity(input.len());
        s.push_str(input);
        s
    });
    append_definitions(&mut buf, hoist, le);

    // One `[text](url)` -> `[text]` pair per hoisted link, in hoist order.
    let pairs = hoist
        .iter()
        .map(|&(text, url)| replacement_pair(text, url))
        .collect();
    (Cow::Owned(buf), pairs)
}

/// Append a comment block's collected definition lines to `out`.
///
/// This resets the accumulator (with the dedup set), so the next block
/// starts fresh. No-op when the block rewrote nothing.
fn flush_block_defs(
    out: &mut Option<String>,
    prefix: Option<&str>,
    defs: &mut Vec<(&str, &str)>,
    seen: &mut HashSet<(&str, &str)>,
    le: &str,
) {
    if defs.is_empty() {
        return;
    }

    let prefix = prefix.expect("definitions imply an open comment block");
    let o = out.get_or_insert_with(String::new);
    append_block_definitions(o, prefix, defs, le);
    defs.clear();
    seen.clear();
}

/// Lazily allocate `out`, copying the verbatim prefix `input[..seg_start]`.
#[inline]
fn ensure_output<'a>(out: &'a mut Option<String>, input: &str, seg_start: usize) -> &'a mut String {
    out.get_or_insert_with(|| {
        let mut s = String::with_capacity(input.len());
        s.push_str(&input[..seg_start]);
        s
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::borrow::Cow;

    /// The Rust doc-marker family the `rs` tier passes.
    const RUST_DOC: &[&str] = &["///", "//!"];

    #[test]
    fn no_bracket_returns_borrowed() {
        let input = "hello world\nno links here\n";
        let (out, pairs) = fix_links(input, RUST_DOC, 1);
        assert!(matches!(out, Cow::Borrowed(_)), "no link -> borrowed");
        assert!(pairs.is_empty());
        assert_eq!(&*out, input);
    }

    #[test]
    fn hoists_repeated_inline_link() {
        // Acceptance case (a): two occurrences -> two `[A]` + one definition.
        let input = "see [A](http://x) and [A](http://x)\n";
        let expected = "see [A] and [A]\n\n[A]: http://x\n";
        let (out, pairs) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected, "repeated inline link should be hoisted");
        assert_eq!(pairs, [("[A](http://x)".into(), "[A]".into())]);
    }

    #[test]
    fn single_occurrence_markdown_hoists() {
        // Acceptance case (b): a link used once in Markdown is still hoisted
        // by default, gaining a trailing definition.
        let input = "only [A](http://x) once\n";
        let expected = "only [A] once\n\n[A]: http://x\n";
        let (out, pairs) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected, "single Markdown link should hoist");
        assert_eq!(pairs, [("[A](http://x)".into(), "[A]".into())]);
    }

    #[test]
    fn link_inside_code_fence_untouched() {
        // Acceptance case (c): links inside a fenced code block are not hoisted.
        let input = "\
text
```rust
[A](http://x) and [A](http://x)
```
after
";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, input, "links inside code fences must not be hoisted");
    }

    #[test]
    fn mismatched_marker_inside_fence_is_content() {
        // A `~~~` line inside a backtick fence is code-block content, not a
        // second opener.
        //
        // The `` ``` `` closer therefore really closes the block, and the
        // link after it is still hoisted.
        let input = "```text\n~~~\n```\nsee [A](http://x) here\n";
        let expected = "```text\n~~~\n```\nsee [A] here\n\n[A]: http://x\n";
        let (out, pairs) = fix_links(input, RUST_DOC, 1);
        assert_eq!(
            &*out, expected,
            "fence must close despite the inner `~~~` line"
        );
        assert_eq!(pairs, [("[A](http://x)".into(), "[A]".into())]);
    }

    #[test]
    fn mismatched_marker_inside_doc_fence_is_content() {
        // Same case inside a `///` comment: the doc fence closes and the link
        // after it hoists with an in-comment definition.
        let input = "/// ```text\n/// ~~~\n/// ```\n/// see [A](http://x) here\n";
        let expected = "/// ```text\n/// ~~~\n/// ```\n/// see [A] here\n///\n/// [A]: http://x\n";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected);
    }

    #[test]
    fn short_same_marker_run_inside_fence_is_content() {
        // A shorter run of the opener's marker cannot close it, and must not
        // open a nested block either; the 4-backtick closer still closes.
        let input = "````text\n```\nsee [A](http://x) inside\n````\nsee [B](http://y) after\n";
        let expected =
            "````text\n```\nsee [A](http://x) inside\n````\nsee [B] after\n\n[B]: http://y\n";
        let (out, pairs) = fix_links(input, RUST_DOC, 1);
        assert_eq!(
            &*out, expected,
            "only the link outside the fence should hoist"
        );
        assert_eq!(pairs, [("[B](http://y)".into(), "[B]".into())]);
    }

    #[test]
    fn autolink_and_whitespace_url_untouched() {
        // Acceptance case (d): `<...>` autolink and whitespace URLs are skipped.
        let input = "see [A](<http://x>) and [B](http://x y)\n";
        let (out, pairs) = fix_links(input, RUST_DOC, 1);
        assert!(matches!(out, Cow::Borrowed(_)), "non-inline forms borrowed");
        assert!(pairs.is_empty());
        assert_eq!(&*out, input);
    }

    #[test]
    fn badge_link_hoists_inner_image_only() {
        // A repeated badge hoists only its flat inner image: occurrences keep
        // the inline `[![alt]](url)` shape and the definition carries the
        // flat `[alt]` label.
        //
        // Both engines agree.
        let input = "[![Crates.io](https://img.shields.io/crates/v/t.svg)](https://crates.io/crates/t)\n\
                     [![Crates.io](https://img.shields.io/crates/v/t.svg)](https://crates.io/crates/t)\n";
        let expected = "[![Crates.io]](https://crates.io/crates/t)\n\
                        [![Crates.io]](https://crates.io/crates/t)\n\
                        \n\
                        [Crates.io]: https://img.shields.io/crates/v/t.svg\n";

        let (out, pairs) = fix_links(input, RUST_DOC, 1);

        assert_eq!(&*out, expected, "badge must hoist via its inner image");
        assert_eq!(
            pairs,
            [(
                "[Crates.io](https://img.shields.io/crates/v/t.svg)".into(),
                "[Crates.io]".into()
            )]
        );

        let (counted_out, counted_pairs) = fix_links(input, RUST_DOC, 2);
        assert_eq!(
            counted_out.into_owned(),
            expected,
            "counted engine must hoist the same inner image"
        );
        assert_eq!(counted_pairs, pairs);
    }

    #[test]
    fn flat_image_hoists_in_both_engines() {
        // A flat image `![alt](img)` hoists exactly like a flat link.
        //
        // Each occurrence becomes `![alt]` (the `!` sits outside the
        // rewritten span) and one `[alt]: img` definition is appended, in
        // both engines.
        let input = "lead ![logo](i.png) mid ![logo](i.png)\n";
        let expected = "lead ![logo] mid ![logo]\n\n[logo]: i.png\n";

        let (out, pairs) = fix_links(input, RUST_DOC, 1);

        assert_eq!(&*out, expected, "flat image must keep hoisting");
        assert_eq!(pairs, [("[logo](i.png)".into(), "[logo]".into())]);

        let (counted_out, counted_pairs) = fix_links(input, RUST_DOC, 2);
        assert_eq!(
            counted_out.into_owned(),
            expected,
            "counted engine must hoist the same image"
        );
        assert_eq!(counted_pairs, pairs);
    }

    #[test]
    fn bracket_text_link_untouched() {
        // Repeated links with `[`/`]` in their text have no valid hoisted
        // label, and escaped `\[x](u)` is literal text. Both engines
        // return these inputs byte-identical.
        for input in [
            "[text [x]](u) and [text [x]](u)\n",
            "[\\[x\\]](u) and [\\[x\\]](u)\n",
            "\\[x](u) and \\[x](u)\n",
            "[[x]](u) and [[x]](u)\n",
            "[a [b] c](u) repeated [a [b] c](u)\n",
        ] {
            let (out, pairs) = fix_links(input, RUST_DOC, 1);

            assert!(matches!(out, Cow::Borrowed(_)), "declined: {input:?}");
            assert!(pairs.is_empty(), "no pairs for {input:?}");
            assert_eq!(&*out, input);

            let (counted_out, counted_pairs) = fix_links(input, RUST_DOC, 2);
            assert!(
                matches!(counted_out, Cow::Borrowed(_)),
                "counted declines: {input:?}"
            );
            assert!(counted_pairs.is_empty(), "counted no pairs for {input:?}");
            assert_eq!(&*counted_out, input);
        }
    }

    #[test]
    fn blank_text_link_untouched() {
        // A repeated link with whitespace-only text never hoists: both
        // engines return the input byte-identical.
        for input in [
            "[ ](u) and [ ](u)\n",
            "[\t](u) and [\t](u)\n",
            "[](u) and [](u)\n",
        ] {
            let (out, pairs) = fix_links(input, RUST_DOC, 1);

            assert!(
                matches!(out, Cow::Borrowed(_)),
                "blank text declines hoist: {input:?}"
            );
            assert!(pairs.is_empty(), "no pairs for {input:?}");
            assert_eq!(&*out, input);

            let (counted_out, counted_pairs) = fix_links(input, RUST_DOC, 2);
            assert!(
                matches!(counted_out, Cow::Borrowed(_)),
                "counted declines: {input:?}"
            );
            assert!(counted_pairs.is_empty(), "counted no pairs for {input:?}");
            assert_eq!(&*counted_out, input);
        }
    }

    #[test]
    fn corrupted_badge_definition_line_untouched() {
        // A badge-shaped `[![Crates.io]]: url` line (paragraph text, not a
        // definition) stays byte-identical while flat links elsewhere still
        // hoist, in both engines.
        let input = "\
[![Crates.io]]: https://crates.io/crates/t
see [A](http://x) and [A](http://x)
";
        let expected = "\
[![Crates.io]]: https://crates.io/crates/t
see [A] and [A]

[A]: http://x
";

        let (out, pairs) = fix_links(input, RUST_DOC, 1);

        assert_eq!(&*out, expected, "corrupted definition stays untouched");
        assert_eq!(pairs, [("[A](http://x)".into(), "[A]".into())]);

        let (counted_out, counted_pairs) = fix_links(input, RUST_DOC, 2);
        assert_eq!(
            counted_out.into_owned(),
            expected,
            "counted engine keeps the corrupted line untouched"
        );
        assert_eq!(counted_pairs, pairs);
    }

    #[test]
    fn doc_comment_prefix_preserved() {
        // Acceptance case (f): the `///` prefix is preserved on rewritten links
        // and the definition lands inside the comment, on the same prefix.
        let input = "/// see [A](http://x) and [A](http://x)\n";
        let expected = "/// see [A] and [A]\n///\n/// [A]: http://x\n";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected);
    }

    #[test]
    fn already_reference_style_is_borrowed() {
        // Acceptance case (g): re-running on reference-style output is a no-op.
        let input = "see [A] and [A]\n\n[A]: http://x\n";
        let (out, pairs) = fix_links(input, RUST_DOC, 1);
        assert!(matches!(out, Cow::Borrowed(_)));
        assert!(pairs.is_empty());
        assert_eq!(&*out, input);
    }

    #[rstest::rstest]
    #[case::markdown("", "http://z")]
    #[case::empty_destination("", "<>")]
    #[case::doc_comment("/// ", "http://z")]
    fn links_should_stay_inline_when_already_defined(#[case] prefix: &str, #[case] dest: &str) {
        // Arrange
        let input = format!("{prefix}[A](http://x) [A](http://x)\n{prefix}[A]: {dest}\n");

        // Act
        let (out, pairs) = fix_links(&input, RUST_DOC, 1);

        // Assert
        assert!(matches!(out, Cow::Borrowed(_)));
        assert_eq!(out, input);
        assert!(pairs.is_empty());
    }

    #[test]
    fn same_text_different_url_hoists_first_only() {
        // Two pairs share text "A" with different URLs. To avoid emitting two
        // `[A]:` definitions, only the first-seen pair is hoisted; the second
        // pair stays inline.
        let input = "[A](http://x) [A](http://x) [A](http://y) [A](http://y)\n";
        let (out, pairs) = fix_links(input, RUST_DOC, 1);
        let s = &*out;
        assert!(s.contains("[A]: http://x"), "first pair hoisted:\n{s}");
        assert!(
            !s.contains("[A]: http://y"),
            "second pair not re-defined:\n{s}"
        );
        assert!(
            s.contains("[A](http://y)"),
            "second pair stays inline:\n{s}"
        );
        assert_eq!(pairs, [("[A](http://x)".into(), "[A]".into())]);
    }

    #[test]
    fn same_text_different_url_in_doc_block_hoists_first_only() {
        // In Rust context, the first-seen URL in a comment wins: the `http://x`
        // pair collapses, the conflicting `http://y` uses stay inline.
        let input = "/// [A](http://x) [A](http://x) [A](http://y) [A](http://y)\n";
        let expected = "/// [A] [A] [A](http://y) [A](http://y)\n///\n/// [A]: http://x\n";
        let (out, pairs) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected);
        assert_eq!(pairs, [("[A](http://x)".into(), "[A]".into())]);
    }

    #[test]
    fn multiple_hoisted_pairs_rewrite_each_line() {
        // Two distinct repeated pairs on different lines are both hoisted.
        let input = "see [A](u) and [A](u)\nthen [B](v) again [B](v)\n";
        let (out, pairs) = fix_links(input, RUST_DOC, 1);
        let s = &*out;
        assert!(s.contains("see [A] and [A]"), "A hoisted:\n{s}");
        assert!(s.contains("then [B] again [B]"), "B hoisted:\n{s}");
        assert!(s.contains("[A]: u"), "A definition:\n{s}");
        assert!(s.contains("[B]: v"), "B definition:\n{s}");
        assert_eq!(
            pairs,
            [
                ("[A](u)".into(), "[A]".into()),
                ("[B](v)".into(), "[B]".into())
            ]
        );
    }

    #[test]
    fn multi_comment_repro_duplicates_defs_per_comment() {
        // The reported repro: the same intra-doc pairs in two separate `///`
        // comments.
        //
        // Each comment keeps its own `[text]` uses plus its own duplicated
        // definition lines. No definition appears at EOF or between comments,
        // so every comment stays rustdoc-clean.
        let input = "\
/// See [field](Self::field) and [path](crate::path).
pub struct S;

/// [field](Self::field) again and [path](crate::path).
impl S {}
";
        let expected = "\
/// See [field] and [path].
///
/// [field]: Self::field
/// [path]: crate::path
pub struct S;

/// [field] again and [path].
///
/// [field]: Self::field
/// [path]: crate::path
impl S {}
";
        let (out, pairs) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected);
        assert_eq!(
            pairs,
            [
                ("[field](Self::field)".into(), "[field]".into()),
                ("[path](crate::path)".into(), "[path]".into())
            ]
        );
    }

    #[test]
    fn intra_doc_target_forms_hoist() {
        // Self::, super::, self::, crate::, bare identifiers and qualified
        // paths all hoist on the same terms as plain URLs, each with an
        // in-comment definition.
        let input = "/// [a](self::a) [b](super::b) [c](crate::c) [d](d) [e](foo::Bar::method)\n";
        let expected = "\
/// [a] [b] [c] [d] [e]
///
/// [a]: self::a
/// [b]: super::b
/// [c]: crate::c
/// [d]: d
/// [e]: foo::Bar::method
";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected);
    }

    #[test]
    fn single_use_in_one_comment_hoists() {
        // A link used once in a single `///` comment still hoists by default,
        // gaining its in-comment definition.
        let input = "/// see [A](http://x) once\n";
        let expected = "/// see [A] once\n///\n/// [A]: http://x\n";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected);
    }

    #[test]
    fn doc_comment_no_trailing_newline_hoists_on_own_line() {
        // A rewritten doc-comment line at EOF without a trailing newline still
        // receives its definition on a separate comment line, never glued onto
        // the rewritten line.
        let input = "/// see [A](http://x) and [A](http://x)";
        let expected = "/// see [A] and [A]\n///\n/// [A]: http://x\n";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected);
    }

    #[test]
    fn single_use_in_two_comments_duplicates_def() {
        // A link used once in each of two separate comments: both comments are
        // rewritten and each gets its own in-comment definition copy.
        let input = "\
/// first [A](http://x)
pub fn a() {}

/// again [A](http://x)
pub fn b() {}
";
        let expected = "\
/// first [A]
///
/// [A]: http://x
pub fn a() {}

/// again [A]
///
/// [A]: http://x
pub fn b() {}
";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected);
    }

    #[test]
    fn inner_doc_comment_parity() {
        // `//!` inner doc comments are handled exactly like `///` blocks.
        let input = "//! see [A](http://x) once\n";
        let expected = "//! see [A] once\n//!\n//! [A]: http://x\n";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected);
    }

    #[test]
    fn non_doc_commented_link_not_rewritten_and_borrowed() {
        // Rust context: one `///` line exists, but the only inline link sits
        // on a non-doc-comment line (a string literal).
        //
        // It is never rewritten and gets no definition, so the pass returns
        // the input borrowed.
        let input = "\
/// some doc
pub fn f() {
    let s = \"see [A](http://x)\";
}
";
        let (out, pairs) = fix_links(input, RUST_DOC, 1);
        assert!(
            matches!(out, Cow::Borrowed(_)),
            "link on a non-doc line must not change the input"
        );
        assert!(pairs.is_empty());
        assert_eq!(&*out, input);
    }

    #[test]
    fn markdown_defs_separated_from_trailing_paragraph() {
        // A definition cannot interrupt a paragraph, so a document ending in
        // paragraph text gets one blank line before the definition block.
        let input = "see [A](http://x) and [A](http://x)\ntext\n";
        let expected = "see [A] and [A]\ntext\n\n[A]: http://x\n";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected, "blank line must separate defs");
    }

    #[test]
    fn markdown_defs_after_trailing_blank_line_add_no_extra() {
        // A document already ending in a blank line keeps exactly that one
        // separator; no second blank line is inserted.
        let input = "see [A](http://x) and [A](http://x)\n\n";
        let expected = "see [A] and [A]\n\n[A]: http://x\n";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected, "existing blank line must not double");
    }

    #[test]
    fn markdown_defs_continue_existing_definition_block() {
        // A document ending in a complete reference definition appends the new
        // definitions contiguously, with no blank line between them.
        let input = "see [A](http://x) and [A](http://x)\n\n[B]: http://y\n";
        let expected = "see [A] and [A]\n\n[B]: http://y\n[A]: http://x\n";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected, "definitions must stay contiguous");
    }

    #[test]
    fn definition_shaped_trailing_line_still_gets_blank() {
        // `[x]:` (no destination) and `[x]: junk` (trailing junk after the
        // destination, no valid title) are paragraph text, not definitions.
        //
        // Appended definitions therefore need a blank separator after them.
        for bad in ["[x]:", "[x]: not a valid dest title junk"] {
            let input = format!("see [A](http://x) and [A](http://x)\n{bad}\n");
            let (out, _) = fix_links(&input, RUST_DOC, 1);
            let expected = format!("see [A] and [A]\n{bad}\n\n[A]: http://x\n");
            assert_eq!(&*out, expected, "must separate after pseudo-def {bad:?}");
        }
    }

    #[test]
    fn definition_with_title_counts_as_definition() {
        // A complete definition carrying a title keeps the contiguous append.
        let input = "see [A](http://x) and [A](http://x)\n\n[B]: http://y \"t\"\n";
        let expected = "see [A] and [A]\n\n[B]: http://y \"t\"\n[A]: http://x\n";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected, "titled definition stays contiguous");
    }

    #[test]
    fn crlf_markdown_defs_get_crlf_blank_separator() {
        // The blank separator uses the source's dominant line ending: every
        // `\n` in the output stays part of a `\r\n`.
        let input = "see [A](http://x) and [A](http://x)\r\ntext\r\n";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        let s = out.into_owned();
        assert!(
            s.contains("text\r\n\r\n[A]: http://x\r\n"),
            "CRLF blank separator expected: {s:?}"
        );
    }

    #[test]
    fn idempotent_on_hoisted_output() {
        // Re-running `fix_links` on its own output is a borrowed no-op for
        // every hoisted shape.
        //
        // Shapes: flat links, flat images, badges hoisted via their inner
        // image, and a corrupted badge definition line coexisting with a
        // hoisted flat link.
        let cases = [
            "see [A](http://x) and [A](http://x)\n",
            "lead ![logo](i.png) mid ![logo](i.png)\n",
            "[![Crates.io](https://img.shields.io/crates/v/t.svg)](https://crates.io/crates/t)\n\
             [![Crates.io](https://img.shields.io/crates/v/t.svg)](https://crates.io/crates/t)\n",
            "[![Crates.io]]: https://crates.io/crates/t\nsee [A](http://x) and [A](http://x)\n",
        ];
        for input in cases {
            let once = fix_links(input, RUST_DOC, 1).0.into_owned();
            let (twice, pairs) = fix_links(&once, RUST_DOC, 1);
            assert!(
                matches!(twice, Cow::Borrowed(_)),
                "re-run must borrow for {input:?}"
            );
            assert!(pairs.is_empty(), "no pairs on re-run for {input:?}");
            assert_eq!(&*twice, &once, "fix_links must be idempotent for {input:?}");
        }
    }

    #[test]
    fn optimized_is_idempotent_on_diverse_cases() {
        // Broad corpus: `fix_links` must stay idempotent on every input.
        //
        // - repeated vs single-use links
        // - reference definitions
        // - autolinks, whitespace URLs
        // - links inside code fences
        // - doc-comment prefixes, intra-doc forms
        // - nested brackets, blank-text links
        // - badges hoisted via their inner image (outer bracket-bearing
        //   link declined)
        // - unbalanced edge cases, non-ASCII text, multi-comment Rust inputs
        let cases: &[&str] = &[
            "",
            "no brackets at all\n",
            "single line, no trailing newline",
            "see [A](http://x) once and [B](http://y) once\n",
            "[ref]: http://x\n",
            "[A][] and [A][ref]\n",
            "see [A](http://x) and [A](http://x)\n",
            "[A](u) [A](u) [B](v) [B](v) [C](w)\n",
            "[A](http://x) [A](http://x) [A](http://y) [A](http://y)\n",
            "[A](http://x) [A](http://x)\n[A]: http://z\n",
            "see [A](<http://x>) and [B](http://x y)\n",
            "[A]() is an empty url\n",
            "text\n```rust\n[A](u) and [A](u)\n```\nafter\n",
            "~~~\n[A](u) [A](u)\n~~~\n",
            "~~~text\n```rust\n[A](u) [A](u)\n```\n~~~\n",
            "```text\n~~~\n```\n[A](u) after\n",
            "````text\n```\n[A](u) inside\n````\n[B](v) after\n",
            "/// ```text\n/// ~~~\n/// ```\n/// [A](u) after\n",
            "/// see [A](u) and [A](u)\n",
            "//! [A](u) [A](u)\n",
            "/// [A](u) once only\n",
            "see [A] and [A]\n\n[A]: http://x\n",
            "[a [b] c](u) repeated [a [b] c](u)\n",
            "[[x]](u) and [[x]](u)\n",
            "[ ](u) and [ ](u)\n",
            "/// [![b](i)](u) and [![b](i)](u)\n",
            "[not a link\n",
            "[no](paren\n",
            "text [only] bracket\n",
            "a](b) without open\n",
            "[A]: http://a\n[B]: http://b\n[A](u) [A](u)\n",
            "[A]: http://a(junk\n[A](u) [A](u)\n",
            "/// [A](u) [A](u)\n/// [A]: http://x(junk\n",
            "[B]: http://x(y)z \"ti(tle)\"\n[A](u) [A](u)\n",
            "café [A](u) déjà [A](u) vu\n",
            "emoji 😀 [A](u) 🚀 [A](u)\n",
            "/// 日本語 [A](u) and [A](u)\n",
            "[A](u) once then more [A](u) twice and [A](u) twice\n",
            "see [A](u) and [A](u)",
            "see [A](u) and [A](u)\r\n",
            "    /// [A](u) [A](u)\n",
            // Rust-context single-use and intra-doc cases.
            "/// [A](u) single use\n",
            "/// [A](u) and [A](u)",
            "/// [field](Self::field) and [path](crate::path)\n",
            "/// [a](self::a) [b](super::b)\n",
            "/// [A](http://x) [A](http://x) [A](http://y) [A](http://y)\n",
            "/// [A](u)\npub fn a() {}\n\n/// [A](u)\npub fn b() {}\n",
            "//! [A](u) single use\n",
            "/// some doc\nlet s = \"[A](u)\";\n",
        ];
        for &input in cases {
            let (fast_out, fast_pairs) = fix_links(input, RUST_DOC, 1);
            let (counted_out, counted_pairs) = fix_links_counted(input, RUST_DOC, 1);
            assert_eq!(
                counted_out, fast_out,
                "specialized output differs from counted engine for {input:?}"
            );
            assert_eq!(
                counted_pairs, fast_pairs,
                "specialized pairs differ from counted engine for {input:?}"
            );
            let once = fast_out.into_owned();
            let twice = fix_links(&once, RUST_DOC, 1).0.into_owned();
            assert_eq!(twice, once, "not idempotent for input {input:?}");
        }
    }

    #[test]
    fn malformed_definition_lines_do_not_block_hoist() {
        // Each line is definition-shaped but malformed: CommonMark leaves it
        // as paragraph text.
        //
        // The label is therefore free to hoist, and the appended definition
        // needs a blank separator after it.
        //
        // `definition_text` and `is_reference_definition` share one parser,
        // so both reject these.
        //
        // Labels need one non-space character. Unescaped `[` can never be in
        // a label. An absent, unclosed, or unbalanced destination, an
        // unclosed angle form, and a title glued to an angle destination all
        // leave paragraph text.
        //
        // (`[A]:u` is valid: whitespace after the colon is optional, and a
        // bare destination may contain quotes.)
        let bad_lines = [
            "[A]:",
            "[A] : u",
            "[ ]: u",
            "[A[x]: u",
            "[A]: http://x(junk",
            "[A]: http://x((y) z",
            "[A]: <u",
            "[A]: <a<b>",
            "[A]: <u>\"t\"",
        ];
        for bad in bad_lines {
            let input = format!("see [A](http://x) and [A](http://x)\n{bad}\n");
            let (out, pairs) = fix_links(&input, RUST_DOC, 1);
            let expected = format!("see [A] and [A]\n{bad}\n\n[A]: http://x\n");
            assert_eq!(
                &*out, expected,
                "malformed definition {bad:?} must not block hoisting"
            );
            assert_eq!(
                pairs,
                [("[A](http://x)".into(), "[A]".into())],
                "pairs for {bad:?}"
            );
        }
    }

    #[test]
    fn complete_definition_forms_stay_contiguous() {
        // Complete CommonMark definitions: the trailing append stays
        // contiguous (no blank separator) for every accepted form.
        let good_lines = [
            "[B]: http://y",
            "[B]:http://y",
            "[B]: http://x(y)z",
            "[B]: http://x\\(y\\)",
            "[B]: <http://x>",
            "[B]: <u\\>v>",
            "[B]: http://y \"t\"",
            "[B]: http://y 't'",
            "[B]: http://y (t)",
            "[B]: http://y (t (u))",
        ];
        for good in good_lines {
            let input = format!("see [A](http://x) and [A](http://x)\n\n{good}\n");
            let (out, _) = fix_links(&input, RUST_DOC, 1);
            let expected = format!("see [A] and [A]\n\n{good}\n[A]: http://x\n");
            assert_eq!(
                &*out, expected,
                "valid definition {good:?} must stay contiguous"
            );
        }
    }

    #[test]
    fn doc_block_malformed_def_line_gets_blank_separator() {
        // A malformed `[A]:`-shaped line at the end of a doc-comment block is
        // paragraph text.
        //
        // `needs_blank_before_defs` inserts the blank comment line before
        // the hoisted in-comment definition.
        for bad in ["[A]:", "[A]: http://x(junk", "[A]: <u>\"t\""] {
            let input = format!("/// see [A](http://x) and [A](http://x)\n/// {bad}\n");
            let (out, _) = fix_links(&input, RUST_DOC, 1);
            let expected = format!("/// see [A] and [A]\n/// {bad}\n///\n/// [A]: http://x\n");
            assert_eq!(
                &*out, expected,
                "doc pseudo-definition {bad:?} must get a blank separator"
            );
        }

        // A complete definition at the block end stays contiguous.
        let input = "/// see [A](u) and [A](u)\n/// [B]: http://y\n";
        let expected = "/// see [A] and [A]\n/// [B]: http://y\n/// [A]: u\n";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        assert_eq!(&*out, expected, "complete doc definition stays contiguous");
    }

    #[test]
    fn crlf_definitions_use_crlf() {
        // CRLF input: the hoisted `[A]: http://x` definition must end with
        // `\r\n`, and every `\n` in the appended block is part of `\r\n`.
        let input = "see [A](http://x) and [A](http://x)\r\n";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        let s = out.into_owned();
        assert!(
            s.contains("[A]: http://x\r\n"),
            "hoisted definition must end with CRLF: {s:?}"
        );
        assert_eq!(
            s.matches('\n').count(),
            s.matches("\r\n").count(),
            "every newline must be CRLF: {s:?}"
        );
    }

    #[test]
    fn lf_definitions_use_lf() {
        // LF input: no `\r` should appear in the appended definition.
        let input = "see [A](http://x) and [A](http://x)\n";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        let s = out.into_owned();
        assert!(
            s.contains("[A]: http://x\n"),
            "hoisted definition must end with LF: {s:?}"
        );
        assert!(!s.contains('\r'), "no CR in LF output: {s:?}");
    }

    #[test]
    fn crlf_no_trailing_newline_uses_crlf_guard() {
        // CRLF input without a trailing newline: the `ends_with('\n')` guard
        // in `append_definitions` must push `le` ("\r\n") before the first
        // definition.
        //
        // Every `\n` in the output must be part of `\r\n`.
        let input = "intro\r\nsee [A](http://x) and [A](http://x)";
        let (out, _) = fix_links(input, RUST_DOC, 1);
        let s = out.into_owned();
        assert!(
            s.contains("[A]: http://x\r\n"),
            "hoisted definition must end with CRLF: {s:?}"
        );
        assert_eq!(
            s.matches('\n').count(),
            s.matches("\r\n").count(),
            "every newline must be CRLF: {s:?}"
        );
    }

    #[test]
    fn idempotent_on_crlf_output() {
        // Re-running on CRLF reference-style output must stay CRLF (borrowed).
        let input = "see [A](http://x) and [A](http://x)\r\n";
        let once = fix_links(input, RUST_DOC, 1).0.into_owned();
        let (twice, pairs) = fix_links(&once, RUST_DOC, 1);
        assert!(
            matches!(twice, Cow::Borrowed(_)),
            "idempotent re-run must be borrowed"
        );
        assert!(pairs.is_empty(), "no hoist on idempotent re-run");
        assert_eq!(&*twice, &once, "idempotent on CRLF output");
        assert_eq!(
            once.matches('\n').count(),
            once.matches("\r\n").count(),
            "every newline must be CRLF: {once:?}"
        );
    }

    #[test]
    fn counted_threshold_one_matches_the_fast_engine() {
        // A threshold of 1 must reproduce the default always-hoist contract
        // byte-for-byte on both Markdown and Rust doc-comment inputs.
        let cases: &[&str] = &[
            "see [A](http://x) and [A](http://x)\n",
            "only [A](http://x) once\n",
            "/// [field](Self::field) and [path](crate::path)\n",
            "/// see [A](http://x) once\n",
            "/// [café](a)\nfn f() {}\n/// [café](a) and [B](b)\n",
        ];
        for &input in cases {
            let (out, pairs) = fix_links(input, RUST_DOC, 1);
            let (min_out, min_pairs) = fix_links_counted(input, RUST_DOC, 1);
            assert_eq!(
                min_out.into_owned(),
                out.into_owned(),
                "threshold 1 must match default for {input:?}"
            );
            assert_eq!(
                min_pairs, pairs,
                "threshold 1 must report the same pairs for {input:?}"
            );
        }
    }

    #[test]
    fn threshold_two_keeps_single_use_inline() {
        // With a threshold of 2, a single-occurrence pair stays inline (no
        // record, input borrowed) in both Markdown and Rust doc-comment context.
        let markdown = "only [A](http://x) once\n";
        let (out, pairs) = fix_links(markdown, RUST_DOC, 2);
        assert!(
            matches!(out, Cow::Borrowed(_)),
            "single markdown use below threshold stays borrowed"
        );
        assert!(pairs.is_empty());
        assert_eq!(&*out, markdown);

        let rust = "/// see [A](http://x) once\n";
        let (out, pairs) = fix_links(rust, RUST_DOC, 2);
        assert!(
            matches!(out, Cow::Borrowed(_)),
            "single doc-comment use below threshold stays borrowed"
        );
        assert!(pairs.is_empty());
        assert_eq!(&*out, rust);
    }

    #[test]
    fn counted_links_should_skip_fenced_copies() {
        // Arrange
        let input = "[A](http://x)\n```text\n[A](http://x)\n```\nplain\n[A](http://x)\n";

        // Act
        let (out, pairs) = fix_links(input, RUST_DOC, 2);

        // Assert
        assert_eq!(
            out,
            "[A]\n```text\n[A](http://x)\n```\nplain\n[A]\n\n[A]: http://x\n"
        );
        assert_eq!(pairs, [("[A](http://x)".into(), "[A]".into())]);
    }

    #[test]
    fn threshold_two_still_hoists_repeated_pair() {
        // A threshold of 2 must still hoist a pair that appears twice.
        let input = "see [A](http://x) and [A](http://x)\n";
        let expected = "see [A] and [A]\n\n[A]: http://x\n";
        let (out, pairs) = fix_links(input, RUST_DOC, 2);
        assert_eq!(out.into_owned(), expected);
        assert_eq!(pairs, [("[A](http://x)".into(), "[A]".into())]);
    }

    #[test]
    fn empty_prefix_family_hoists_doc_marker_lines_as_markdown() {
        // Without a marker family, `///` lines are plain paragraph text,
        // so links hoist in markdown context.
        //
        // The definition lands in the trailing block, not inside a comment.
        let input = "/// see [A](http://x) and [A](http://x)\n";
        let expected = "/// see [A] and [A]\n\n[A]: http://x\n";
        let (out, pairs) = fix_links(input, &[], 1);
        assert_eq!(&*out, expected);
        assert_eq!(pairs, [("[A](http://x)".into(), "[A]".into())]);
    }

    #[test]
    fn hash_prefix_family_hoists_with_marker_kept() {
        // A `#` family hoists like the Rust doc family: occurrences keep
        // their marker and the definition lands inside the comment block.
        let input = "# see [A](http://x) once\n";
        let expected = "# see [A] once\n#\n# [A]: http://x\n";
        let (out, _) = fix_links(input, &["#"], 1);
        assert_eq!(&*out, expected);
    }
}
