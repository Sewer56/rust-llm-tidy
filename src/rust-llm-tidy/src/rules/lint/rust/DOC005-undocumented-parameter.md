# DOC005 - undocumented parameter

**Warning** · Reports on all lines by default

<!-- guidance -->

Check that `# Arguments` names each parameter except `self`.

Example (before):

```rust
/// Formats text.
///
/// # Arguments
/// - `text` - Text to format.
///
/// # Returns
/// The padded text.
pub fn format(text: &str, width: usize) -> String {
    format!("{text:width$}")
}
```

After:

```rust
/// Formats text.
///
/// # Arguments
/// - `text` - Text to format.
/// - `width` - Minimum output width.
///
/// # Returns
/// The padded text.
pub fn format(text: &str, width: usize) -> String {
    format!("{text:width$}")
}
```

Why: A name like `width` doesn't say whether it's a minimum or a maximum.

Suggestions:
- Use the exact parameter name: `filename` doesn't cover `name`.
- Explain what it controls and give any units or limits.

<!-- /guidance -->
