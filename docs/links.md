# Links

Convert inline links to reference links so you can update a URL in one place.

```bash
rust-llm-tidy --include links --dry-run README.md
```

## Before

```markdown
Read the [guide](https://example.org) or share the [guide](https://example.org).
```

## After

```markdown
Read the [guide] or share the [guide].

[guide]: https://example.org
```

In Markdown and plain text, the URL goes at the end of the file.  
In Rust, each group of comments has its own definitions and link counts.

The following stay inline:

- Links in fenced code blocks and escaped links such as `\[x](u)`.
- Links with an existing definition, a blank label or brackets in the label.
  In a badge like `[![alt](img)](url)`, only the inner image can change.

## Config

By default, even a single link becomes a reference.  
To convert a link only when the same label and URL appear more than once:

```yaml
links:
  min_occurrences: 2
  by_extension: { rs: 3 }  # Require three uses in a Rust comment group.
```

To preserve inline examples outside fenced blocks, exclude the file:

```yaml
exclude:
  - paths: ["docs/links.md"]
    rules: [links]
```

## Library access

`rust_llm_tidy::rules::transform::fix_links` works on text.  
For Rust source, use `tidy_source` to limit edits to standalone comments.

[Text transformation safety] · [Change reporting]

[Text transformation safety]: ../README.MD#text-transformation-safety
[Change reporting]: lints.md#change-reporting
