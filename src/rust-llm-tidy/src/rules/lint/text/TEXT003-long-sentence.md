# TEXT003 - long sentence

**Warning** · Reports on all lines by default

<!-- guidance -->

Keep each sentence to 25 words or fewer.

Example (before):

```rust
/// Reads the settings from disk and checks each field against the schema
/// before looking up all relative paths from the folder that contains the
/// config file.
pub fn load() { /* implementation omitted */ }
```

After:

```rust
/// Reads the settings from disk and checks each field against the schema.
/// It then looks up all relative paths from the config file's folder.
pub fn load() { /* implementation omitted */ }
```

Why: Readers can lose the main point when one sentence covers several steps.

Suggestions:
- Start a new sentence when the action or topic changes.
- Keep each condition with the step it affects.

<!-- /guidance -->

Wrapping a sentence across lines doesn't shorten it.

The check counts words separated by whitespace and splits at `.`, `!` and
`?` outside inline code.
Decimals like `3.5` and abbreviations like `e.g.` can split a sentence early.
