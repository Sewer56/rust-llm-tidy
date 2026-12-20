# TEXT009 - forbidden characters

**Error** · Reports on all lines by default

Forbidden characters cause errors in docs and comments.  
The check never replaces them.

By default, it rejects:

- En and em dashes (`U+2013`, `U+2014`)
- Curly single quotes and apostrophes (`U+2018`, `U+2019`)
- Curly double quotes (`U+201C`, `U+201D`)
- The ellipsis character (`U+2026`)

Headings and table cells count.  
Code blocks, inline code and link destinations don't.

```text
Before: Load data—then exit.
After:  Load data, then exit.
```

## CLI output

```text
$ rust-llm-tidy --no-config --include TEXT009 README.md
README.md:1: error[TEXT009]: Use natural phrasing without em dashes: forbidden character '—' (U+2014).
Why: Direct sentences and a conversational rhythm make writing easier to follow.
Suggestions:
- Write like a person talking to another person, not an AI composing a response.
- Avoid em dashes. Use direct sentences and a natural, conversational rhythm.
- Rewrite the sentence, using a comma, colon, parentheses, or full stop where it fits the meaning.
- Do not mechanically replace every dash with the same punctuation. Preserve the meaning and technical precision. (file)
Error: found 1 error(s)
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

[example config]: ../../../.rust-llm-tidy.example.yml