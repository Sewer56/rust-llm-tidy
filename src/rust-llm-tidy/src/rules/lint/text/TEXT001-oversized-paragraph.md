# TEXT001 - oversized paragraph

**Error or Warning** · Reports on all lines by default

<!-- guidance -->

Keep paragraphs and bullets to 240 characters or fewer.

Example (before):

```rust
/// Reads settings from disk and checks each field against the schema.
/// The loader looks up relative paths from the folder that contains the
/// config file.
/// If the disk is busy, it retries up to three times.
/// It logs a short summary after the last attempt.
pub fn load() { /* implementation omitted */ }
```

After:

```rust
/// Reads settings from disk and checks each field against the schema.
///
/// - Looks up relative paths from the folder that contains the config file.
/// - Retries up to three times if the disk is busy.
/// - Logs a short summary after the last attempt.
pub fn load() { /* implementation omitted */ }
```

Why: A key detail can get lost in a long paragraph.

Suggestions:
- Leave a blank line where the topic changes.
- For a list, give each fact or step its own bullet.
- Keep conditions with the steps they apply to.

<!-- /guidance -->

Long paragraphs trigger errors.
Long bullets only trigger warnings.
Each nested bullet counts separately.

Code blocks, tables, headings, signatures and link definitions end the
paragraph without adding to its length.
