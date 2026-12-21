# DOC003 - vague `Errors` section

**Warning** · Reports on all lines by default

<!-- guidance -->

Name the errors in `# Errors` and say when each can happen.

Example (before):

```rust
/// Loads the application mode.
///
/// # Returns
/// The value of `APP_MODE`.
///
/// # Errors
/// Returns an error.
pub fn load() -> Result<String, std::env::VarError> {
    std::env::var("APP_MODE")
}
```

After:

```rust
/// Loads the application mode.
///
/// # Returns
/// The value of `APP_MODE`.
///
/// # Errors
/// - [`std::env::VarError::NotPresent`] if `APP_MODE` is unset.
/// - [`std::env::VarError::NotUnicode`] if it isn't valid Unicode.
pub fn load() -> Result<String, std::env::VarError> {
    std::env::var("APP_MODE")
}
```

Why: Callers can match on a named error and decide what to do next.

Suggestions:
- List each possible variant by its path, like `VarError::NotPresent`.
- If the type has no variants, name the type and explain what went wrong.
- If the function can't fail, say so even if the warning stays.

<!-- /guidance -->

The check warns if `# Errors` is empty or contains no `::` path.
