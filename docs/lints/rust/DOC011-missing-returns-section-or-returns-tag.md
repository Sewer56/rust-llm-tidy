# DOC011 - missing `Returns` section or `<returns>` tag

**Warning** · Reports on all lines by default  
**Reminder** for `bool` · Reports only on changed lines by default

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

Rust accepts `# Returns` or `# Return` on `pub fn` and skips:

- No declared return type, `()` and `!`.
- `Self`, `&Self` and `&mut Self` for method chaining.
- `Result<(), _>` and types like `core::fmt::Result` where success means
  `()`.  
  `Result` on its own could name a type that holds a value, so it counts.

C# uses `<returns>` on non-private, non-`void` methods.  
See [DOC011 for C#] for interface methods and an example.

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC011 src/lib.rs
src/lib.rs:1: warning[DOC011]: Function returns a value but has no `# Returns` section.

Why: Readers need to understand what the returned value represents, not just its type.

Suggestions:
- Add a `# Returns` section explaining what the value represents and any special cases callers need to handle.
- Describe only existing behavior. Do not invent guarantees or change the implementation to satisfy this lint. (fn `width`)
```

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

### CLI output (`bool` reminder)

```text
$ rust-llm-tidy --no-config --all-lines --include DOC011 src/lib.rs
src/lib.rs:1: reminder[DOC011]: Function returns `bool` but has no `# Returns` section.

Why: Readers should not have to inspect the implementation to understand what `true` and `false` mean.

Suggestions:
- No change is needed if the function name or summary already makes both outcomes clear.
- Otherwise, consider a short `# Returns` section explaining when the function returns `true` and when it returns `false`. (fn `has_data`)
```

[DOC011 for C#]: ../csharp/DOC011-missing-returns-tag.md