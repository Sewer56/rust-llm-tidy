# Tables

Add spaces so the `|` characters in a Markdown table line up.

```bash
rust-llm-tidy --include tables --dry-run README.md
```

Tables in comments keep their comment markers and indentation.

## Before

```markdown
| Name | Value |
| --- | --- |
| a | 1 |
| longname | 200 |
```

## After

```markdown
| Name     | Value |
| -------- | ----- |
| a        | 1     |
| longname | 200   |
```

## Config

This also aligns tables inside Markdown code blocks.  
Exclude files that need to show the original spacing:

```yaml
exclude:
  - paths: ["docs/tables.md"]
    rules: [tables]
```

## Library access

`rust_llm_tidy::rules::transform::fix_tables` works on text.  
For source files, use `tidy_source` to limit edits to standalone comments.

[Text transformation safety] · [Change reporting]

[Text transformation safety]: ../README.MD#text-transformation-safety
[Change reporting]: lints.md#change-reporting
