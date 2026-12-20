# TEXT002 - long line

**Warning** · Reports on all lines by default

Wrap lines at 80 characters.  
Code spans, link labels, link targets and URLs in the middle of a line count.

Before:

```markdown
The CLI looks for a config file in the current directory and each parent up to the Git root.
```

After:

```markdown
The CLI looks for a config file in the current directory and each parent
up to the Git root.
```

The check skips code blocks, table rows, decorative borders and link
definitions.  

A URL at the end of a line doesn't count toward the limit.

## CLI output

```text
$ rust-llm-tidy --no-config --include TEXT002 README.md
README.md:1: warning[TEXT002]: line is 92 chars long.
Why: Long lines are harder to follow in narrow editors and side-by-side reviews.
Suggestions:
  - Wrap prose at word boundaries to 80 chars or fewer per line.
  - Preserve paragraph and list structure; do not split code identifiers, code spans, or URLs.
  - A URL at the end of the line is excluded from the count; URLs mid-line count.
  - Code blocks, table rows, and link definitions are exempt.
  - Borders are ignored. (file)
```

## Trailing URLs

A URL must start a word and have a destination.  
These schemes work in any letter case:

- `http://`, `https://`, `ftp://`, `ftps://`
- `ssh://`, `git://`, `ws://`, `wss://`
- `file://`, `mailto:`, `nxm://`, `r2:`

Trailing punctuation (`.`, `,`, `;`, `:`, `!`, `?`, `'`, `"`) and Markdown
closers (`>`, `]`, a backtick) still count.  
A matching `)` stays with the URL, as in `https://a.test/x_(y)`.