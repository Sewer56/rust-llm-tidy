# TEXT008 - long bullet list

**Warning** · Reports on all lines by default

<!-- guidance -->

Keep bullet lists to 10 lines or fewer.
Wrapped lines and nested bullets count, too.

For example, a list of 6 bullets takes up 12 lines if each bullet spans 2 lines.

Before:

```markdown
- Install the application.
- Create a configuration file.
- Choose a download folder.
- Sign in to your account.
- Start a download.
- Pause a download.
- Resume a download.
- Cancel a download.
- Check for updates.
- Change your password.
- Sign out.
```

After:

```markdown
### Setup

- Install the application.
- Create a configuration file.
- Choose a download folder.
- Sign in to your account.

### Downloads

- Start a download.
- Pause a download.
- Resume a download.
- Cancel a download.

### Account and maintenance

- Check for updates.
- Change your password.
- Sign out.
```

Why: Short lists are easier to scan.
Headings help readers find what they need.

Suggestions:
- Split long lists into smaller groups under headings.
- Use a table when comparing items.
- Remove repeated words without losing important details.

<!-- /guidance -->

The check warns once at the start of each long list.
Blank lines and tables neither count nor end a list.
Plain text, headings, code blocks and numbered lists reset the count.
