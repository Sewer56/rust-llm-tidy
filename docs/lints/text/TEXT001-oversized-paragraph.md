# TEXT001 - oversized paragraph

**Error or Warning** · Reports on all lines by default

Paragraphs over 240 characters fail the check.  
Bullets over the same limit only warn, and each nested bullet counts separately.

Before:

```rust
/// Loads the configured data from disk, parses it, validates every field
/// against the schema, resolves relative paths against the config
/// directory, retries transient failures with bounded backoff, and logs a
/// one-line summary when the load settles.
pub fn load() {}
```

After:

```rust
/// Loads the configured data from disk and parses it.
///
/// - Validates every field against the schema.
/// - Resolves relative paths against the config directory.
/// - Retries transient failures with bounded backoff.
/// - Logs a one-line summary when the load settles.
pub fn load() {}
```

Code blocks, tables, headings, signatures and link definitions end the
paragraph without adding to its length.

## CLI output

```text
$ rust-llm-tidy --no-config --include TEXT001 src/lib.rs
src/lib.rs:1: error[TEXT001]: paragraph is 243 chars long.
Why: Dense paragraphs make it harder to find an idea and keep its context in mind.
Suggestions:
  - Split it at the nearest idea change with a blank line.
  - Keep each paragraph to 240 chars or fewer.
  - Convert list-like paragraphs into bullets.
  - Aim for one fact or checkable action per bullet, ideally at most 160 chars.
  - Move supporting remarks into their own sections; preserve necessary information, contracts, and code identifiers.
  - The check skips code blocks, tables, headings, signature lines, and link definitions. (file)
Error: found 1 error(s)
```