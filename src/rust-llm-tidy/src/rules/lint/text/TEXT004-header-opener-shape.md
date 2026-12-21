# TEXT004 - header opener shape

**Warning** · Reports on all lines by default

<!-- guidance -->

Keep the opening paragraph to two sentences and 160 characters at most.

Example (before):

```rust
/// Loads settings from disk.
/// It checks each field against the schema.
/// It also reports any missing fields.
pub fn load() { /* implementation omitted */ }
```

After:

```rust
/// Loads settings from disk.
///
/// - Checks each field against the schema.
/// - Reports any missing fields.
pub fn load() { /* implementation omitted */ }
```

Why: Readers skim the first line to decide whether to keep reading.

Suggestions:
- Lead with the main point.
- Move details to a new paragraph or use one fact per bullet.
- Put links on a separate line.
  A URL alone or after one word adds no characters to the count.

<!-- /guidance -->

The check covers the first paragraph of a file, module or item's docs and
the first paragraph after a heading.
Consecutive headings share one opener.
For an opening bullet, only the two-sentence limit applies.

The sentence check looks for `.`, `!` or `?` followed by whitespace.
It skips decimals, URLs and `e.g.` before a lowercase word.

A URL on its own line adds no characters, even with one word before it.
These examples follow the [trailing URL rules]:

```markdown
https://example.test/reference
See <https://example.test/reference>
Reference: https://example.test/reference
```

[trailing URL rules]: TEXT002-long-line.md#trailing-urls
