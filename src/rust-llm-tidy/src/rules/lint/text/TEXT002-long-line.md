# TEXT002 - long line

**Warning** · Reports on all lines by default

<!-- guidance -->

Wrap lines at 80 characters or fewer.

Example (before): one line in the file.

```markdown
The CLI looks for a config file in the current directory and each parent up to the Git root.
```

After: two lines in the file.

```markdown
The CLI looks for a config file in the current directory and each parent
up to the Git root.
```

Why: Long lines can force readers to scroll sideways in a diff.

Suggestions:
- Start a new line between words.
- Don't split names, inline code or URLs across lines.
- URLs at the end of a line don't count towards the 80-character limit.

<!-- /guidance -->

The check skips code blocks, table rows, link definitions and borders.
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
