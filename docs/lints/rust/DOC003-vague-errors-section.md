# DOC003 - vague `Errors` section

**Warning** · Reports on all lines by default

Name the error and say when it occurs.  
An empty `# Errors` section or one without `::` triggers a warning.

Before:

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

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC003 src/lib.rs
src/lib.rs:1: warning[DOC003]: `# Errors` section has no `::` path naming a concrete error variant.

Why: Concrete error names help readers connect failure conditions to handling code.

Suggestions:
- Document each error the implementation can return and its specific trigger.
- Use variant paths where they exist.
- If the error type has no variants or the function cannot fail, document that contract.
- Do not invent variants or change behavior to silence this warning. (fn `load`)
```