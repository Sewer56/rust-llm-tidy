//! Count nonblank lines for the reorder safety check.

use ahash::AHashMap;

/// Ignore blank lines but retain indentation and trailing spaces on other lines.
pub(super) fn count_lines(source: &str) -> AHashMap<&str, usize> {
    // Estimate one line per 24 bytes to avoid a separate counting pass.
    let estimate = source.len() / 24 + 1;
    let mut map = AHashMap::with_capacity(estimate);
    for line in source.lines() {
        if line.trim().is_empty() {
            continue;
        }

        *map.entry(line).or_insert(0) += 1;
    }

    map
}
