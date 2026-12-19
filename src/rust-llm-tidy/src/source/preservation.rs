//! Line-multiset safety verification.
//!
//! Partially vendored from rust-reorder (MIT); modified based on
//! <https://github.com/umwelt-ai/rust-reorder>.

use crate::source::line_endings::dominant_line_ending;
use anyhow::{Result, bail, ensure};
use line_count::count_lines;

mod line_count;

/// Verify that reordering preserves nonblank lines and their occurrence counts.
///
/// Ignore whitespace-only lines because reordering adjusts gaps between groups.
///
/// # Arguments
///
/// - `original`: source before reordering.
/// - `output`: reordered source.
///
/// # Returns
///
/// [`Ok`] when the line counts and dominant line ending match.
///
/// # Errors
///
/// [`anyhow::Error`] if the dominant line ending changes between CRLF and LF,
/// or if reordering adds, drops, duplicates or edits a nonblank line.
pub fn verify_line_preservation(original: &str, output: &str) -> Result<()> {
    let orig_le = dominant_line_ending(original);
    let out_le = dominant_line_ending(output);
    ensure!(
        orig_le == out_le,
        "line-ending mismatch: original dominant {orig_le:?} but output dominant {out_le:?}",
    );
    let mut counts = count_lines(original);

    for line in output.lines() {
        if line.trim().is_empty() {
            continue;
        }

        match counts.get_mut(line) {
            None => {
                bail!(
                    "line multiset mismatch: line {:?} appears in output but not in original",
                    line,
                );
            }
            Some(0) => {
                bail!(
                    "line multiset mismatch: line {:?} appears more times in output than in original",
                    line,
                );
            }
            Some(c) => *c -= 1,
        }
    }

    // Any remaining positive count is a line dropped from the output.
    for (line, count) in &counts {
        ensure!(
            *count == 0,
            "line multiset mismatch: line {:?} appears {} time(s) in original but 0 time(s) in output",
            line,
            count,
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_lines_pass() {
        assert!(verify_line_preservation("a\nb\nc\n", "a\nb\nc\n").is_ok());
    }

    #[test]
    fn reordered_lines_pass() {
        assert!(verify_line_preservation("a\nb\nc\n", "c\nb\na\n").is_ok());
    }

    #[test]
    fn dropped_line_fails() {
        assert!(verify_line_preservation("a\nb\nc\n", "a\nc\n").is_err());
    }

    #[test]
    fn duplicated_line_fails() {
        assert!(verify_line_preservation("a\nb\n", "a\nb\nb\n").is_err());
    }

    #[test]
    fn blank_lines_ignored() {
        assert!(verify_line_preservation("a\n\nb\n", "a\nb\n").is_ok());
    }

    #[test]
    fn crlf_to_lf_flip_rejected() {
        // The additive guard rejects a CRLF -> LF flip with different
        // dominant ending, even though every non-blank line survives.
        //
        // Same content alone does not pass: the old `str::lines()` multiset
        // could not detect this flip.
        assert!(verify_line_preservation("a\r\nb\r\n", "a\nb\n").is_err());
    }

    #[test]
    fn crlf_preserved_reorder_passes() {
        // Reordered CRLF: content multiset equal and dominant ending preserved.
        assert!(verify_line_preservation("a\r\nb\r\n", "b\r\na\r\n").is_ok());
    }
}
