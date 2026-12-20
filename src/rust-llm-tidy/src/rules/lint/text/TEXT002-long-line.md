# TEXT002 - long line

**Warning** · Reports on all lines by default

<!-- guidance -->

Wrap text at word boundaries to 80 characters or fewer per line.

Before:

```markdown
The CLI looks for a config file in the current directory and each parent up to the Git root.
```

After:

```markdown
The CLI looks for a config file in the current directory and each parent
up to the Git root.
```

Why: Long lines are harder to follow in narrow editors and side-by-side
reviews.

Suggestions:
- Preserve paragraph and list structure.
- Do not split code identifiers, code spans or URLs.
- A URL at the end of the line doesn't count. URLs mid-line count.
- Code blocks, table rows, link definitions and borders are exempt.

<!-- /guidance -->

Code spans, link labels, link targets and URLs in the middle of a line count.

## Trailing URLs

A URL must start a word and have a destination.
These schemes work in any letter case:

- `http://`, `https://`, `ftp://`, `ftps://`
- `ssh://`, `git://`, `ws://`, `wss://`
- `file://`, `mailto:`, `nxm://`, `r2:`

Trailing punctuation (`.`, `,`, `;`, `:`, `!`, `?`, `'`, `"`) and Markdown
closers (`>`, `]`, a backtick) still count.
A matching `)` stays with the URL, as in `https://a.test/x_(y)`.
