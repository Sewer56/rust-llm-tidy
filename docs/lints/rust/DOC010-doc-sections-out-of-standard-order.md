# DOC010 - doc sections out of standard order

**Error** · Reports on all lines by default

Keep the Rust sections you need in this order.  
The check reports the first pair out of order and skips unknown sections.

- **Rust `pub` items:** `# Arguments`, `# Returns`, `# Examples`, `# Errors`,
  `# Panics`, `# Safety`, `# Remarks`.

Before:

```rust
/// Reads the first byte.
///
/// # Errors
/// [`ReadError::Empty`] if `bytes` is empty.
///
/// # Arguments
/// - `bytes` - Input buffer.
///
/// # Returns
/// The first byte.
pub fn first(bytes: &[u8]) -> Result<u8, ReadError> {
    bytes.first().copied().ok_or(ReadError::Empty)
}

pub enum ReadError { Empty }
```

After:

```rust
/// Reads the first byte.
///
/// # Arguments
/// - `bytes` - Input buffer.
///
/// # Returns
/// The first byte.
///
/// # Errors
/// [`ReadError::Empty`] if `bytes` is empty.
pub fn first(bytes: &[u8]) -> Result<u8, ReadError> {
    bytes.first().copied().ok_or(ReadError::Empty)
}

pub enum ReadError { Empty }
```

Rust matches the whole heading without regard to case.  
It accepts the [DOC004] aliases, `# Return`, `# Example`, and `# Note` or
`# Notes` for `# Remarks`.

Both languages allow consecutive sections of the same kind.

For C# XML tag order, see [DOC010 for C#].

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC010 src/lib.rs
src/lib.rs:1: error[DOC010]: sections out of canonical order: found `# Errors` before `# Arguments`.

Why: A consistent section order is easier for the reader to review.

Suggestions:
- Move the sections into canonical order: `# Arguments`, `# Returns`, `# Examples`, `# Errors`, `# Panics`, `# Safety`, `# Remarks`. (fn `first`)
Error: found 1 error(s)
```

[DOC004]: DOC004-missing-arguments-section.md
[DOC010 for C#]: ../csharp/DOC010-doc-sections-out-of-standard-order.md