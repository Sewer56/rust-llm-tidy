# DOC005 - undocumented parameter

**Warning** · Reports on all lines by default

Name each parameter except `self` under `# Arguments`.  
Use the whole name: `filename` doesn't cover `name`.

Before:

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

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC005 src/lib.rs
src/lib.rs:1: warning[DOC005]: parameter(s) not documented in the `# Arguments` section: `width`.

Why: Omitted parameters leave readers guessing how to supply those inputs.

Suggestions:
- Describe these existing parameters and their actual roles and constraints.
- Do not add parameters or change behavior to satisfy this lint. (fn `format`)
```