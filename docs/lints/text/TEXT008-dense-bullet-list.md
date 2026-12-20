# TEXT008 - dense bullet list

**Warning** · Reports on all lines by default

A bullet list over 10 lines triggers one warning at the start of the list.  
Wrapped lines and nested bullets count.

Before: six bullets take 12 lines.

```markdown
- Resolve configuration paths relative to the config file so scheduled
  jobs use the same inputs as local runs.
- Report unknown fields with source locations so users can correct
  typos before deployment.
- Retry connections with bounded backoff until the deadline so an
  unavailable service can't block shutdown.
- Keep upload checkpoints so the next attempt resumes from the last
  confirmed chunk.
- Show completed bytes and the remaining file count to distinguish slow
  transfers from stalled ones.
- Include the affected file and a recovery action in error reports so
  operators know what to try next.
```

After: group related steps under headings.

```markdown
### Configuration

- Resolve paths relative to the config file for consistent scheduled runs.
- Report unknown fields with source locations to help correct typos.

### Transfers

- Retry connections with bounded backoff until the deadline.
- Resume failed uploads from the last confirmed chunk.

### Diagnostics

- Show completed bytes and remaining files to identify stalled transfers.
- Include the affected file and a recovery action in error reports.
```

Blank lines and tables neither count nor end a list.  
Plain text, headings, code blocks and numbered lists reset the count.

## CLI output

```text
$ rust-llm-tidy --no-config --include TEXT008 README.md
README.md:1: warning[TEXT008]: bullet list spans more than 10 lines.
Why: Long bullet lists make related facts harder to locate, especially when items wrap across lines.
Suggestions:
  - Group related bullets under subheadings; use a table only for comparable fields.
  - Shorten wording where possible; do not join wrapped lines just to meet the budget.
  - Preserve necessary information, contracts, code identifiers, and list hierarchy. (file)
```