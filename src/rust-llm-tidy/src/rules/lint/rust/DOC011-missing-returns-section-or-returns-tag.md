# DOC011 - missing `Returns` section or `<returns>` tag

**Warning** · Reports on all lines by default
**Reminder** for `bool` · Reports only on changed lines by default

<!-- guidance -->

Use `# Returns` to explain what the return value means.

```diff
 /// Reports the viewport width.
+///
+/// # Returns
+///
+/// The width in CSS pixels.
 pub fn width() -> u32 {
     let columns = 80;
     columns * 8
 }
```

You can omit `# Returns` when the body has one line of code or one
top-level statement or expression.
This whole `match` counts as one expression:

```rust
/// Uses port 80 if the requested port is zero.
pub fn http_port(port: u16) -> u16 {
    match port {
        0 => 80,
        n => n,
    }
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

[DOC011 for C#]: ../csharp/DOC011-missing-returns-tag.md
