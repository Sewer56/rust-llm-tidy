//! Shared link rewrite helpers plus the counted-threshold tally/rewrite core.
//!
//! The specialized threshold-one engine reuses this module's link iteration,
//! definition emission, and replacement-pair construction.

use crate::rules::transform::links::scan::{inline_links, is_reference_definition};
use std::collections::{HashMap, HashSet};

/// Append hoisted `[text]: url` definitions at the end of one comment block,
/// each on a new line carrying the block's `prefix`.
///
/// Ensures the block ends with a newline. The first definition then starts
/// on its own comment line (a trailing comment line without a newline still
/// yields separate lines).
///
/// Block definitions stay inside the comment; they never escape into
/// surrounding code.
///
/// See [`needs_blank_before_defs`] for the blank separator line.
pub(crate) fn append_block_definitions(
    buf: &mut String,
    prefix: &str,
    defs: &[(&str, &str)],
    le: &str,
) {
    if !buf.ends_with('\n') {
        buf.push_str(le);
    }

    if needs_blank_before_defs(buf, prefix) {
        buf.push_str(blank_line_prefix(prefix));
        buf.push_str(le);
    }

    for &(text, url) in defs {
        append_definition(buf, prefix, text, url, le);
    }
}

/// The prefix for a blank separator line: the block prefix minus the single
/// trailing space [`strip_comment_prefix`] keeps, so the line is `///`, not
/// `/// `.
///
/// [`strip_comment_prefix`]: crate::rules::transform::tables::strip_comment_prefix
#[inline]
pub(super) fn blank_line_prefix(prefix: &str) -> &str {
    prefix.strip_suffix(' ').unwrap_or(prefix)
}

/// Append hoisted `[text]: url` definitions at the end of `buf`, each on its
/// own line. A CRLF document stays CRLF after hoisting.
///
/// Lines use the source's dominant line ending (`le`). Ensures the buffer
/// ends with a newline so the first definition starts on its own line.
///
/// Inserts a blank separator line first when the document otherwise ends in
/// paragraph text. CommonMark forbids a link reference definition from
/// interrupting a paragraph. Glued definitions parse as text.
///
/// Documents already ending in a blank
/// line or reference definition continue that block contiguously.
pub(crate) fn append_definitions(buf: &mut String, hoist: &[(&str, &str)], le: &str) {
    if !buf.ends_with('\n') {
        buf.push_str(le);
    }

    if needs_blank_before_defs(buf, "") {
        buf.push_str(le);
    }

    for &(text, url) in hoist {
        append_definition(buf, "", text, url, le);
    }
}

/// True when definitions appended after `text` need a blank comment line first.
///
/// `text` is any slice ending in the block's last line: the output buffer for
/// the counted path, `input[..block.end]` for the specialized one.
///
/// CommonMark forbids a link reference definition from interrupting a
/// paragraph, so glued definitions parse as text and rustdoc reports broken
/// intra-doc links.
///
/// Blocks already ending in a blank line or a complete reference definition
/// are continued contiguously.
pub(super) fn needs_blank_before_defs(text: &str, prefix: &str) -> bool {
    let bytes = text.as_bytes();
    let mut end = bytes.len();
    if end > 0 && bytes[end - 1] == b'\n' {
        end -= 1;
        if end > 0 && bytes[end - 1] == b'\r' {
            end -= 1;
        }
    }

    let start = memchr::memrchr(b'\n', &bytes[..end]).map_or(0, |nl| nl + 1);
    let last_line = &text[start..end];
    let body = last_line
        .strip_prefix(prefix)
        .unwrap_or(last_line)
        .trim_start();
    !body.is_empty()
        && !(body.starts_with('[') && body.contains("]:") && is_reference_definition(body))
}

/// Append one `[text]: url` definition with an optional comment prefix.
#[inline]
pub(super) fn append_definition(buf: &mut String, prefix: &str, text: &str, url: &str, le: &str) {
    buf.push_str(prefix);
    buf.push('[');
    buf.push_str(text);
    buf.push_str("]: ");
    buf.push_str(url);
    buf.push_str(le);
}

/// Return the dominant line ending used in `source`: `"\r\n"` when CRLF is at
/// least as common as LF, otherwise `"\n"`.
///
/// # Arguments
///
/// - `source`: the text whose line endings are tallied.
///
/// Mirrors `crate::source::line_endings::dominant_line_ending`.
/// Duplicated to avoid coupling this crate to the source module; keep in sync.
pub(crate) fn dominant_line_ending(source: &str) -> &'static str {
    let crlf = source.matches("\r\n").count();
    let lf = source.matches('\n').count().saturating_sub(crlf);
    if crlf > 0 && crlf >= lf { "\r\n" } else { "\n" }
}

/// Build one externally reported `[text]` -> `[text]` replacement pair.
/// \[text\]: url
#[inline]
pub(crate) fn replacement_pair(text: &str, url: &str) -> (String, String) {
    let mut before = String::with_capacity(text.len() + url.len() + 4);
    before.push('[');
    before.push_str(text);
    before.push_str("](");
    before.push_str(url);
    before.push(')');

    let mut after = String::with_capacity(text.len() + 2);
    after.push('[');
    after.push_str(text);
    after.push(']');
    (before, after)
}

/// Rewrite eligible inline links in `body` to `[text]`, then re-attach `prefix`
/// and `term`. Returns `Some(new_segment)` if any link was rewritten, else
/// `None`.
///
/// When `None`, the caller emits the original segment verbatim.
///
/// Output is allocated lazily: only once the first hoisted link is found. If
/// no link in `body` is hoisted, returns `None` with zero allocation.
///
/// `last` tracks how far the verbatim prefix of `body` has been emitted.
/// Non-hoisted inline links leave `last` alone so their bytes are emitted
/// verbatim in a later gap (or the trailing copy), exactly like the eager
/// version.
pub(crate) fn rewrite_links<'a>(
    prefix: &str,
    body: &'a str,
    term: &str,
    hoist: &HashSet<(&'a str, &'a str)>,
) -> Option<String> {
    rewrite_links_inner(prefix, body, term, hoist, |_, _| {})
}

/// Rewrite eligible inline links, reporting each hoisted occurrence via
/// `on_rewrite(text, url)` as it is rewritten.
///
/// The comment-block rewrite path uses this to collect which definitions
/// belong to the enclosing block.
pub(crate) fn rewrite_links_track<'a, F>(
    prefix: &str,
    body: &'a str,
    term: &str,
    hoist: &HashSet<(&'a str, &'a str)>,
    on_rewrite: F,
) -> Option<String>
where
    F: FnMut(&'a str, &'a str),
{
    rewrite_links_inner(prefix, body, term, hoist, on_rewrite)
}

/// Scan `body` for inline links (`[`-opening `(url)` forms) and tally each
/// `(text, url)`, recording first-seen order in `order`.
///
/// Reference-style, autolink, and whitespace-URL forms never match the inline
/// shape, so they are skipped.
///
/// Jumps between `[` bytes with [`str::find`] instead of walking every
/// character: the cost is O(number of brackets), not O(text). `[` is ASCII, so
/// byte offsets are valid char boundaries and behavior is identical to a
/// char-by-char scan.
pub(crate) fn tally_links<'a>(
    body: &'a str,
    counts: &mut HashMap<(&'a str, &'a str), usize>,
    order: &mut Vec<(&'a str, &'a str)>,
) {
    for link in inline_links(body) {
        let prev = counts.get(&(link.text, link.url)).copied().unwrap_or(0);
        if prev == 0 {
            order.push((link.text, link.url));
        }

        counts.insert((link.text, link.url), prev + 1);
    }
}

fn rewrite_links_inner<'a, F>(
    prefix: &str,
    body: &'a str,
    term: &str,
    hoist: &HashSet<(&'a str, &'a str)>,
    mut on_rewrite: F,
) -> Option<String>
where
    F: FnMut(&'a str, &'a str),
{
    let mut out: Option<String> = None;
    let mut last = 0usize;
    for link in inline_links(body) {
        if hoist.contains(&(link.text, link.url)) {
            let o = out.get_or_insert_with(|| {
                let mut s = String::with_capacity(prefix.len() + body.len() + term.len());
                s.push_str(prefix);
                s
            });
            o.push_str(&body[last..link.open]);
            o.push('[');
            o.push_str(link.text);
            o.push(']');
            on_rewrite(link.text, link.url);
            last = link.end;
        }
    }

    let mut o = out?;
    o.push_str(&body[last..]);
    o.push_str(term);
    Some(o)
}
