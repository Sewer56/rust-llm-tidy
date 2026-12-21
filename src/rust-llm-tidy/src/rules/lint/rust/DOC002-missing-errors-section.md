# DOC002 - missing `Errors` section

**Error** · Reports on all lines by default

<!-- guidance -->

Add `# Errors` to a `pub fn` that returns `Result`.

Example (before):

```rust
/// Loads the configuration.
///
/// # Returns
/// The contents of `config.toml`.
pub fn load() -> std::io::Result<String> {
    std::fs::read_to_string("config.toml")
}
```

After:

```rust
/// Loads the configuration.
///
/// # Returns
/// The contents of `config.toml`.
///
/// # Errors
/// [`std::io::Error`] if the file is missing, unreadable or not valid UTF-8.
pub fn load() -> std::io::Result<String> {
    std::fs::read_to_string("config.toml")
}
```

Why: Callers need to know what can go wrong and how to handle it.

Suggestions:
- List each error, including those the function passes on with `?`.
- Say what causes each one.
- If the function can't fail, say so rather than making up an error.

<!-- /guidance -->
