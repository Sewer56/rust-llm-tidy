# TEXT003 - long sentence

**Warning** · Reports on all lines by default

Sentences over 25 words trigger a warning.  
Wrapping a sentence across lines doesn't shorten it.

Before:

```rust
/// Loads the configured data from disk, parses it, and validates every field
/// against the schema before the loader resolves relative paths and retries
/// transient failures with a bounded backoff policy.
pub fn load() {}
```

After:

```rust
/// Loads the configured data from disk and parses it.
///
/// - Validates every field against the schema.
/// - Resolves relative paths and retries transient failures with bounded
///   backoff.
pub fn load() {}
```

The check counts words separated by whitespace and splits at `.`, `!` and
`?` outside inline code.  
Decimals like `3.5` and abbreviations like `e.g.` can split a sentence early.

## CLI output

```text
$ rust-llm-tidy --no-config --include TEXT003 src/lib.rs
src/lib.rs:1: warning[TEXT003]: sentence is 30 words long.
Why:
  - Long sentences can be harder to understand.
  - According to a study, readers understand about 90% at 14 words per sentence.
  - It reports under 10% at 43 words.
Suggestions:
  - Split this sentence where the idea changes.
  - Keep sentences to 25 words or fewer.
  - Aim for 14 words when the meaning allows.
  - Preserve meaning, conditions, and guarantees. (file)
```