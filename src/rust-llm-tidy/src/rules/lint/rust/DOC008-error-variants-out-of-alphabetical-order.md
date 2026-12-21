# DOC008 - error variants out of alphabetical order

**Error** · Reports on all lines by default

<!-- guidance -->

Sort the links in `# Errors` by variant name.
The order is case-sensitive.

Example (before):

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

Why: Alphabetical order makes a specific error easier to find.

Suggestions:
- Move each error with the text that explains it.
- Leave the enum itself in its original order.

<!-- /guidance -->

The check only compares links to declared variants of a top-level error
enum in the same file.
Both `[Error::Empty]` and `` [`crate::Error::Empty`] `` count.
