# TEXT009 - forbidden characters

**Error** · Reports on all lines by default

Use plain punctuation in docs and comments.
The check flags these characters but leaves the fix to you.

By default, it rejects:

- En and em dashes (`U+2013`, `U+2014`)
- Curly single quotes and apostrophes (`U+2018`, `U+2019`)
- Curly double quotes (`U+201C`, `U+201D`)
- The ellipsis character (`U+2026`)

Headings and table cells count.
Code blocks, inline code and link destinations don't.

Example:

```text
Before: Load data—then exit.
After:  Load data, then exit.
```

## Custom characters

Use `extra_forbidden_characters` to add a rule without losing the defaults:

```yaml
extra_forbidden_characters:
  - characters: ["\u2022"]
    title: Use Markdown list markers
    message: Start list items with a hyphen.
    scope: { docs: true, comments: false }
```

`forbidden_characters` replaces the defaults.
An empty list clears them, but any extra entries still apply.

See the [example config] for custom messages and scope.

[example config]: ../../../../../../.rust-llm-tidy.example.yml
