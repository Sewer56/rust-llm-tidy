# TEXT010 - documentation context

**AI reminder** · Reports only on changed lines by default

This AI reminder asks who the documentation is for.  
It doesn't mean the text needs a change.

For Markdown-family files other than `AGENTS.md`, the first matching signal
wins:

1. The filename without its extension is `README`, `QUICKSTART` or
   `GETTING_STARTED`.
2. A documentation tool marker in the directory or a parent up to the
   repository root.
3. A `docs` directory in the path.

| Tool          | Marker                                         |
| ------------- | ---------------------------------------------- |
| MkDocs        | `mkdocs.yml`, `mkdocs.yaml`                    |
| Docusaurus    | `docusaurus.config.js` and `.ts`/`.mjs`/`.cjs` |
| VitePress     | `.vitepress/`                                  |
| VuePress      | `.vuepress/`                                   |
| mdBook        | `book.toml`                                    |
| Antora        | `antora.yml`                                   |
| Read the Docs | `.readthedocs.yml`, `.readthedocs.yaml`        |

The reminder points to the first eligible nonblank line, once per file.  
The check looks for markers without reading tool settings, so it can miss
custom layouts.

## CLI output

```text
$ rust-llm-tidy --no-config --all-lines --include TEXT010 docs/setup.md
docs/setup.md:1: ai_reminder[TEXT010]: documentation context detected (file is under docs/).
Review the changed section for its audience.
Why: Readers need clear guidance for their task, not a description of every underlying behavior.
Suggestions:
  - If this is end-user documentation, explain usage and relevant outcomes. Omit internal steps, implementation inventories, and development history unless they change what the reader must do or decide.
  - In a README, prioritize purpose and the shortest useful getting-started path. In a user guide, stay focused on the section's task. Do not expand either into a complete feature or configuration reference.
  - Before retaining a detail, ask: would removing it prevent the reader from completing the task, choosing correctly, or avoiding a meaningful mistake? If not, remove it.
  - If this is explicitly reference or maintainer documentation, preserve the completeness or internal detail its readers need. Still remove repetition and unrelated explanation.
  - Lead with the useful answer or action. Use short paragraphs, direct wording, and focused examples. Link to existing detail rather than repeating it.
  - If a critical prerequisite or warning needs emphasis, use a brief admonition near the section start or before the affected action. Follow supported project syntax; do not repeat the point or add callouts to every section.
  - Prune before reformatting. Do not keep unnecessary content by splitting it into bullets or moving it elsewhere. Preserve required contracts and consequential caveats. Do not invent behavior or guarantees; leave suitable documentation unchanged. (file)
```