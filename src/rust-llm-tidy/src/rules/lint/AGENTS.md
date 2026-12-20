# Diagnostic guidance

- Keep `message` to one line, including detection-specific measurements,
  locations and suggested replacements.
- Keep shared `guidance` in a Markdown file beside the lint, linked from
  the lint index.
  Embed it using `guidance(include_str!(...))`.
- Enclose shared advice and examples in `<!-- guidance -->` and
  `<!-- /guidance -->`.
  Keep detection details and metadata outside.
- Use `Why:` to explain the impact on readers.
- Use `Suggestions:` for concrete, safe actions.
  Preserve behavior, contracts and performance.
  Never encourage invented documentation or mechanical refactoring just to
  satisfy a lint.
- Use `Hint` for judgment-based improvements, not required contracts.
- Test detection-specific messages separately from the shared guidance.
