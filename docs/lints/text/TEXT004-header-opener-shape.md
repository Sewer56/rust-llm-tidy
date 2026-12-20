# TEXT004 - header opener shape

**Warning** · Reports on all lines by default

Keep the opening paragraph to two sentences and 160 characters.  
Only the sentence limit applies to an opening bullet.

The opener is the first paragraph of a file, module or item's docs, or the
first paragraph after a heading.  
Consecutive headings share one opener.

Before:

```rust
/// Loads the configured data from disk and parses it into the schema,
/// resolving relative paths against the configured base directory for
/// every caller in the process.
pub fn load() {}
```

After:

```rust
/// Loads the configured data from disk and parses it.
///
/// - Resolves relative paths against the config directory.
/// - Serves every caller in the process.
pub fn load() {}
```

The sentence check looks for `.`, `!` or `?` followed by whitespace.  
It skips decimals, URLs and `e.g.` before a lowercase word.

A URL on its own line adds no characters, even with one word before it.  
These examples follow the [trailing URL rules]:

```markdown
https://example.test/reference
See <https://example.test/reference>
Reference: https://example.test/reference
```

## CLI output

```text
$ rust-llm-tidy --no-config --include TEXT004 src/lib.rs
src/lib.rs:1: warning[TEXT004]: opener paragraph is 162 chars long; maximum is 160.
Why: A long opener delays the main point and makes the section harder to scan.
Suggestions:
  - Lead with the main point, ideally in one short sentence.
  - Keep a plain opener to 160 measured chars or fewer.
  - Move supporting details below the opener without losing necessary information.
  - Use bullets for distinct facts, one fact per bullet.
  - Keep a connected explanation in a separate short paragraph.
  - Put links on a separate line. A URL alone, or one word followed by a URL, does not count toward the opener's character limit. (file)
```

[trailing URL rules]: TEXT002-long-line.md#trailing-urls