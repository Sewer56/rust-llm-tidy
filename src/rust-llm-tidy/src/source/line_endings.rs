//! Dominant line-ending detection for source-preserving transforms.
//!
//! `dominant_line_ending` returns the line terminator (`"\r\n"` or `"\n"`)
//! that occurs most often in a source string. This lets text-transform
//! passes keep the source's line endings on in-place writes instead of
//! hardcoding `"\n"`.

use memchr::memchr;

/// Return the dominant line ending of `source`.
///
/// - CRLF: CRLF breaks are at least as common as bare LF, with at least one CRLF.
/// - LF: Returned otherwise, including when the source has no newlines.
/// - Lone `\r` is ignored because Rust source only uses `\n` or `\r\n`.
///
/// # Arguments
///
/// - `source`: the text whose line endings are examined.
///
/// # Returns
///
/// `"\r\n"` when CRLF breaks are at least as common as bare LF and at least
/// one exists; `"\n"` otherwise.
pub fn dominant_line_ending(source: &str) -> &'static str {
    let crlf = source.matches("\r\n").count();
    let lf = source.matches('\n').count().saturating_sub(crlf);
    if crlf > 0 && crlf >= lf { "\r\n" } else { "\n" }
}

/// Extend a declaration's exclusive end through its trailing comment and newline.
/// Both Rust and C# move complete lines, including the `\r` in a CRLF pair.
pub(crate) fn end_past_newline(source: &str, end: usize) -> usize {
    match memchr(b'\n', &source.as_bytes()[end..]) {
        Some(offset) => end + offset + 1,
        None => source.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lf() {
        assert_eq!(dominant_line_ending("a\nb\nc\n"), "\n");
    }

    #[test]
    fn crlf() {
        assert_eq!(dominant_line_ending("a\r\nb\r\nc\r\n"), "\r\n");
    }

    #[test]
    fn crlf_majority_wins() {
        // 2 CRLF + 1 bare LF -> CRLF (CRLF is at least as common as LF).
        assert_eq!(dominant_line_ending("a\r\nb\r\nc\n"), "\r\n");
    }

    #[test]
    fn crlf_equal_to_lf_still_crlf() {
        // 1 CRLF + 1 bare LF -> CRLF (the >= boundary: at least as common).
        assert_eq!(dominant_line_ending("a\r\nb\n"), "\r\n");
    }

    #[test]
    fn lf_majority_wins() {
        // 2 bare LF + 1 CRLF -> LF (LF strictly more common than CRLF).
        assert_eq!(dominant_line_ending("a\nb\nc\r\n"), "\n");
    }

    #[test]
    fn no_newline_defaults_to_lf() {
        assert_eq!(dominant_line_ending("no newlines at all"), "\n");
    }

    #[test]
    fn lone_cr_ignored() {
        // A lone \r (not followed by \n) is ignored; LF stays dominant.
        assert_eq!(dominant_line_ending("a\rb\nc\n"), "\n");
    }
}
