//! Run documentation, size, and duplication checks over facts and source text.

use crate::reporting::Diagnostic;
pub use crate::rules::registry::*;
use crate::text::measurement;
pub use crate::text::measurement::{Dialect, DocRegion, RegionLine, line_marker_regions};
pub(crate) use text::is_narration_marker;

mod comment_spans;
pub(crate) mod csharp;
pub(crate) mod doc009_missing_module_docs;
pub(crate) mod dup001_duplication;
mod forbidden_character_regions;
pub(crate) mod rust;
pub(crate) mod sole_caller;
pub(crate) mod symbols;
pub(crate) mod text;

/// Check explicit documentation regions in source order.
///
/// # Arguments
///
/// - `regions`: documentation regions with original source line numbers
///
/// # Returns
///
/// Diagnostics grouped by rule, in source order within each group.
pub fn run_region_checks(regions: Vec<DocRegion>) -> Vec<Diagnostic> {
    text::diagnostics(&measurement::measure(regions))
}

/// Check plain-text documentation or line-marker documentation selected
/// by extension.
///
/// # Arguments
///
/// - `source`: plain text or commented source
/// - `ext`: extension selecting the line-marker family
///
/// # Returns
///
/// Diagnostics grouped by rule, in source order within each group.
pub fn run_text_checks(source: &str, ext: &str) -> Vec<Diagnostic> {
    text::diagnostics(&measurement::analyze(source, ext))
}

/// Borrow examples and advice without page metadata or reference material.
fn guidance(page: &'static str) -> &'static str {
    let (_, body) = page
        .split_once("<!-- guidance -->")
        .expect("missing guidance start");
    let (body, _) = body
        .split_once("<!-- /guidance -->")
        .expect("missing guidance end");
    body.trim()
}

fn is_placeholder(word: &str) -> bool {
    word.eq_ignore_ascii_case("todo")
        || word.eq_ignore_ascii_case("fixme")
        || word.eq_ignore_ascii_case("tbd")
}

#[cfg(test)]
pub(crate) mod tests {
    use crate::reporting::Diagnostic;

    /// Select findings for one rule without changing their order.
    pub(crate) fn codes<'a>(diagnostics: &'a [Diagnostic], code: &str) -> Vec<&'a Diagnostic> {
        diagnostics.iter().filter(|d| d.code == code).collect()
    }
}
