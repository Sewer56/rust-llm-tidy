# DOC010 - doc sections out of standard order

**Error** · Reports on all lines by default

<!-- guidance -->

For `pub` items, use only the sections you need, in this order:

`# Arguments`, `# Returns`, `# Examples`, `# Errors`, `# Panics`, `# Safety`,
`# Remarks`.

Example (before):

```rust
/// Reads the first byte.
///
/// # Returns
/// The first byte, or [`None`] for empty input.
///
/// # Arguments
/// - `bytes`: Input buffer.
pub fn first(bytes: &[u8]) -> Option<u8> {
    bytes.first().copied()
}
```

After:

```rust
/// Reads the first byte.
///
/// # Arguments
/// - `bytes`: Input buffer.
///
/// # Returns
/// The first byte, or [`None`] for empty input.
pub fn first(bytes: &[u8]) -> Option<u8> {
    bytes.first().copied()
}
```

Why: It's easier to find a detail when it's always in the same place.

Suggestions:
- Move each heading with its text.

<!-- /guidance -->

The check reports the first pair out of order and skips unknown sections.

Rust matches the whole heading without regard to case.
It accepts the [DOC004] aliases, `# Return`, `# Example`, and `# Note` or
`# Notes` for `# Remarks`.

Both languages allow consecutive sections of the same kind.

For C# XML tag order, see [DOC010 for C#].

[DOC004]: DOC004-missing-arguments-section.md
[DOC010 for C#]: ../csharp/DOC010-doc-sections-out-of-standard-order.md
