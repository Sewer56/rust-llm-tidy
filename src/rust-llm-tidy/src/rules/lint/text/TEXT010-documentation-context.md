# TEXT010 - documentation context

**AI reminder** · Reports only on changed lines by default

<!-- guidance -->

Review the changed section for its audience.
It might need no changes.

Why: Readers need clear guidance for their task, not a description of every
underlying behavior.

Suggestions:
- If this is end-user documentation, explain usage and relevant outcomes.
  Omit internal steps or history unless they change what readers must do.
- In a README, prioritize purpose and the shortest useful getting-started path.
  In a user guide, focus on the section's task.
- Before retaining a detail, ask: would removing it prevent the reader from
  completing the task, choosing correctly, or avoiding a meaningful mistake?
  If not, remove it.
- For reference or maintainer docs, preserve the completeness or internal
  detail its readers need. Remove repetition and unrelated explanation.

Presentation:
- Lead with the useful answer or action. Use short paragraphs, direct wording,
  and focused examples. Link to existing detail rather than repeating it.
- For critical warnings, use a brief admonition near the section start or
  before the affected action. Follow the project's syntax.
- Prune before reformatting. Keep required contracts and consequential
  caveats. Do not invent behavior or guarantees; leave suitable documentation
  unchanged.

<!-- /guidance -->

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
