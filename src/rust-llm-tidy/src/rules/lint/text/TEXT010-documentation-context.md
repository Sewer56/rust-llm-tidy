# TEXT010 - documentation context

**AI reminder** · Reports only on changed lines by default

<!-- guidance -->

What does the reader need from this section?
If it already answers their question, leave it alone.

Why: Extra detail can hide the next step or an important warning.

Suggestions:
- In a README, say what the project does and show how to get started.
- In a guide, lead with what to do and what to expect.
- In reference docs, keep the exact rules, limits and exceptions.
- For maintainers, explain how the parts fit together.
- Put warnings before the step that could go wrong.
- Cut repetition before you reformat.
- Keep details that help readers make a choice or avoid a mistake.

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
