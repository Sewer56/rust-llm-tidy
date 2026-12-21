# DOC011 - missing `Returns` section or `<returns>` tag

**Warning** · Reports on all lines by default
**Reminder** for `bool` · Reports only on changed lines by default

<!-- guidance -->

Use `# Returns` to explain what the return value means.

Example (before):

```rust
/// Reports the viewport width.
pub fn width() -> u32 {
    640
}
```

After:

```rust
/// Reports the viewport width.
///
/// # Returns
///
/// The width in CSS pixels.
pub fn width() -> u32 {
    640
}
```

Why: A `u32` doesn't tell callers whether a width is in pixels or inches.

Suggestions:
- Describe the value and its units, if any.
- Explain special cases, like when a lookup returns `None`.
- For `bool`, explain `true` and `false` if either outcome is unclear.

<!-- /guidance -->

Rust accepts `# Returns` or `# Return` on `pub fn` and skips:

- No declared return type, `()` and `!`.
- `Self`, `&Self` and `&mut Self` for method chaining.
- `Result<(), _>` and types like `core::fmt::Result` where success means
  `()`.
  `Result` on its own could name a type that holds a value, so it counts.

C# uses `<returns>` on non-private, non-`void` methods.
See [DOC011 for C#] for interface methods and an example.

## `bool` reminder

Explain what `true` means if the name or summary leaves room for doubt.

Before:

```rust
/// Checks the input buffer.
///
/// # Arguments
/// - `bytes` - Input buffer.
pub fn has_data(bytes: &[u8]) -> bool {
    bytes.iter().any(|&byte| byte != 0)
}
```

After:

```rust
/// Checks the input buffer.
///
/// # Arguments
/// - `bytes` - Input buffer.
///
/// # Returns
/// `true` if any byte is nonzero, `false` otherwise.
pub fn has_data(bytes: &[u8]) -> bool {
    bytes.iter().any(|&byte| byte != 0)
}
```

[DOC011 for C#]: ../csharp/DOC011-missing-returns-tag.md
