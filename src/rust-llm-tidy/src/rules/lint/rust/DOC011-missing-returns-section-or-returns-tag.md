# DOC011 - missing `Returns` section or `<returns>` tag

**Warning** · Reports on all lines by default
**Reminder** for `bool` · Reports only on changed lines by default

<!-- guidance -->

Explain what a return value means, including units or special cases.
Missing docs for `bool` only trigger a reminder.

Before:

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

Why: Readers need to understand what the returned value represents, not just
its type.

Suggestions:
- For non-boolean values, add a `# Returns` section explaining what the value
  represents and any special cases callers need to handle.
- Describe only existing behavior. Do not invent guarantees or change the
  implementation to satisfy this lint.
- For `bool`, no change is needed if the name or summary makes both outcomes
  clear. Otherwise, explain when the result is `true` or `false`.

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
