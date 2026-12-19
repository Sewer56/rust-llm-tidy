//! Method-length threshold settings under the top-level `method_length` key.

use serde::Deserialize;

/// Threshold applied when the `method_length` section or its `max_lines` key
/// is absent.
pub(crate) const DEFAULT_METHOD_LENGTH_MAX_LINES: usize = 100;

/// Cap measured body lines per function under the `method_length` key.
///
/// The effective threshold is `max_lines`; an absent section or key keeps
/// the default 100. `max_lines` must be `>= 1`.
#[derive(Debug, Deserialize, Clone, Copy)]
#[serde(default, deny_unknown_fields)]
pub struct MethodLengthConfig {
    /// Maximum counted body lines per function before LEN001 emits a hint.
    ///
    /// Counted lines are the non-blank, non-comment-only lines strictly
    /// between the body braces; the signature line never counts.
    pub max_lines: usize,
}

impl Default for MethodLengthConfig {
    fn default() -> Self {
        Self {
            max_lines: DEFAULT_METHOD_LENGTH_MAX_LINES,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_METHOD_LENGTH_MAX_LINES, MethodLengthConfig};
    use crate::config::compiled::load::{compile, load_error};
    use rstest::rstest;

    /// The public default sets the 100-line budget.
    #[test]
    fn max_lines_should_default_to_100() {
        assert_eq!(MethodLengthConfig::default().max_lines, 100);
    }

    /// Missing settings keep the default; an explicit budget wins.
    #[rstest]
    #[case::absent_section("exclude_files: []\n", DEFAULT_METHOD_LENGTH_MAX_LINES)]
    #[case::empty_section("method_length: {}\n", DEFAULT_METHOD_LENGTH_MAX_LINES)]
    #[case::configured("method_length:\n  max_lines: 40\n", 40)]
    fn max_lines_should_resolve_the_configured_budget(#[case] yaml: &str, #[case] expected: usize) {
        let compiled = compile(yaml, &[]);

        assert_eq!(compiled.method_length().max_lines, expected);
    }

    #[rstest]
    #[case::zero("max_lines: 0", "method_length.max_lines must be >= 1")] // <- zero budget
    #[case::unknown_key("max_lines: 10, budget: 5", "failed to parse YAML config")] // <- budget
    fn load_should_reject_invalid_budgets(#[case] settings: &str, #[case] expected: &str) {
        // Arrange
        let yaml = format!("method_length: {{{settings}}}"); // <- invalid budget

        // Act
        let error = load_error(&yaml); // <- rejected on load

        // Assert
        assert!(error.contains(expected), "{error}"); // <- specific cause
    }
}
