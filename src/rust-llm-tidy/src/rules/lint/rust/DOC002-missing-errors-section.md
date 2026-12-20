# DOC002 - missing `Errors` section

**Error** · Reports on all lines by default

<!-- guidance -->

For a `pub fn` returning `Result`, add `# Errors` and explain when it fails.

Before:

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
/// [`std::io::Error`] if reading the file as UTF-8 fails.
pub fn load() -> std::io::Result<String> {
    std::fs::read_to_string("config.toml")
}
```

Why: Readers need to understand possible failures and when they occur.

Suggestions:
- Add a `# Errors` section describing each error the implementation can return
  and its specific trigger.
- If it cannot return an error, say so.
- Do not invent errors or change behavior to satisfy this lint.

<!-- /guidance -->
