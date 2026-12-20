# DOC008 - error variants out of alphabetical order

**Error** · Reports on all lines by default

Sort links to error variants in `# Errors` by name, respecting case.  
Keep the enum itself in its original order.

Before:

```rust
/// Checks the input length.
///
/// # Arguments
/// - `len` - Length in bytes.
///
/// # Returns
/// [`Ok`] for 1 to 8 bytes.
///
/// # Errors
/// - [`Error::TooLong`] above 8 bytes.
/// - [`Error::Empty`] for zero bytes.
pub fn check(len: usize) -> Result<(), Error> {
    if len == 0 { return Err(Error::Empty); }
    if len > 8 { return Err(Error::TooLong); }
    Ok(())
}

pub enum Error { TooLong, Empty }
```

After:

```rust
/// Checks the input length.
///
/// # Arguments
/// - `len` - Length in bytes.
///
/// # Returns
/// [`Ok`] for 1 to 8 bytes.
///
/// # Errors
/// - [`Error::Empty`] for zero bytes.
/// - [`Error::TooLong`] above 8 bytes.
pub fn check(len: usize) -> Result<(), Error> {
    if len == 0 { return Err(Error::Empty); }
    if len > 8 { return Err(Error::TooLong); }
    Ok(())
}

pub enum Error { TooLong, Empty }
```

The check only compares links to declared variants of a top-level error
enum in the same file.  
Both `[Error::Empty]` and `` [`crate::Error::Empty`] `` count.

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC008 src/lib.rs
src/lib.rs:1: error[DOC008]: `# Errors` lists variants of `Error` out of alphabetical order.

Why: Alphabetical entries help readers locate a known error variant.

Suggestions:
- Reorder the documented entries by variant name, keeping each trigger with its variant.
- Do not reorder the enum or change error behavior. (fn `check`)
Error: found 1 error(s)
```