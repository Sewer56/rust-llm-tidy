# Text lints

Check documentation and comments for readability without rewriting them.

```bash
# Find long lines in the docs.
rust-llm-tidy --checks-only --include TEXT002 docs

# Review passive voice across whole files, including unchanged lines.
rust-llm-tidy --checks-only --include TEXT007 --all-lines src
```

See [all codes] for severity levels and [reporting scope] for changed lines.

## What counts as text?

Only the Markdown family uses the whole file.  
In source files, counts exclude comment markers and indentation.

| Language        | Text to check                                               |
| --------------- | ----------------------------------------------------------- |
| Markdown family | Markdown, MDX and plain text                                |
| Rust            | `//`, `///`, `//!`, `/** */` and `#[doc = "..."]`           |
| C#              | Text inside `///` XML tags, except `<code>` and `<example>` |
| Python          | Module, class and function docstrings, plus `#` comments    |
| Other languages | Recognized line and block comments                          |

Each comment group or docstring has its own paragraphs.  
[TEXT009] also checks ordinary comments, including trailing and block comments.

- Rust skips inner `#![doc = "..."]` attributes.
- Python skips other triple-quoted strings and doctests, including `...`
  continuations and expected output up to the next blank line.
- Block comments exclude leading `*` markers and tags such as `@param name`.

### Other languages

YAML and TOML support comment checks only.  
Even `--include` can't enable table or fence edits in these files.

The supported block markers depend on the language:

- `//` languages and SQL: `/* */` and `/** */`
- Lua: `--[[ ]]`
- Haskell and Elm: `{- -}`
- Emacs Lisp, Lisp and Scheme: `#| |#`
- MATLAB: `%{` and `%}` on their own lines
- PowerShell: `<# #>`
- AppleScript: `(* *)`

The checks ignore strings and heredoc contents.  
If the tool can't tell code from comments, it skips the file's text checks.

Examples include:

- Invalid Python, unterminated shell heredocs, Ruby `%w[...]` and nested
  JavaScript template expressions.
- YAML block scalars (`|` or `>`), even with anchors or tags.
- CMake bracket arguments and bracket comments.
- PowerShell here-strings and `$()` inside interpolated strings.

## TEXT001 - oversized paragraph

Paragraphs over 240 characters fail the check.  
Bullets over the same limit only warn, and each nested bullet counts separately.

Before:

```rust
/// Loads the configured data from disk, parses it, validates every field
/// against the schema, resolves relative paths against the config
/// directory, retries transient failures with bounded backoff, and logs a
/// one-line summary when the load settles.
pub fn load() {}
```

After:

```rust
/// Loads the configured data from disk and parses it.
///
/// - Validates every field against the schema.
/// - Resolves relative paths against the config directory.
/// - Retries transient failures with bounded backoff.
/// - Logs a one-line summary when the load settles.
pub fn load() {}
```

Code blocks, tables, headings, signatures and link definitions end the
paragraph without adding to its length.

### TEXT001 CLI output

```text
$ rust-llm-tidy --no-config --include TEXT001 src/lib.rs
src/lib.rs:1: error[TEXT001]: paragraph is 243 chars long.
Why: Dense paragraphs make it harder to find an idea and keep its context in mind.
Suggestions:
  - Split it at the nearest idea change with a blank line.
  - Keep each paragraph to 240 chars or fewer.
  - Convert list-like paragraphs into bullets.
  - Aim for one fact or checkable action per bullet, ideally at most 160 chars.
  - Move supporting remarks into their own sections; preserve necessary information, contracts, and code identifiers.
  - The check skips code blocks, tables, headings, signature lines, and link definitions. (file)
Error: found 1 error(s)
```

## TEXT002 - long line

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

### TEXT002 CLI output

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

### Trailing URLs

A URL must start a word and have a destination.  
These schemes work in any letter case:

- `http://`, `https://`, `ftp://`, `ftps://`
- `ssh://`, `git://`, `ws://`, `wss://`
- `file://`, `mailto:`, `nxm://`, `r2:`

Trailing punctuation (`.`, `,`, `;`, `:`, `!`, `?`, `'`, `"`) and Markdown
closers (`>`, `]`, a backtick) still count.  
A matching `)` stays with the URL, as in `https://a.test/x_(y)`.

## TEXT003 - long sentence

Sentences over 25 words trigger a warning.  
Wrapping a sentence across lines doesn't shorten it.

Before:

```rust
/// Loads the configured data from disk, parses it, and validates every field
/// against the schema before the loader resolves relative paths and retries
/// transient failures with a bounded backoff policy.
pub fn load() {}
```

After:

```rust
/// Loads the configured data from disk and parses it.
///
/// - Validates every field against the schema.
/// - Resolves relative paths and retries transient failures with bounded
///   backoff.
pub fn load() {}
```

The check counts words separated by whitespace and splits at `.`, `!` and
`?` outside inline code.  
Decimals like `3.5` and abbreviations like `e.g.` can split a sentence early.

### TEXT003 CLI output

```text
$ rust-llm-tidy --no-config --include TEXT003 src/lib.rs
src/lib.rs:1: warning[TEXT003]: sentence is 30 words long.
Why:
  - Long sentences can be harder to understand.
  - According to a study, readers understand about 90% at 14 words per sentence.
  - It reports under 10% at 43 words.
Suggestions:
  - Split this sentence where the idea changes.
  - Keep sentences to 25 words or fewer.
  - Aim for 14 words when the meaning allows.
  - Preserve meaning, conditions, and guarantees. (file)
```

## TEXT004 - header opener shape

Keep the opening paragraph to two sentences and 160 characters.  
Only the sentence limit applies to an opening bullet.

The opener is the first paragraph of a file, module or item's docs, or the
first paragraph after a heading.  
Consecutive headings share one opener.

Before:

```rust
/// Loads the configured data from disk and parses it into the schema,
/// resolving relative paths against the configured base directory for
/// every caller in the process.
pub fn load() {}
```

After:

```rust
/// Loads the configured data from disk and parses it.
///
/// - Resolves relative paths against the config directory.
/// - Serves every caller in the process.
pub fn load() {}
```

The sentence check looks for `.`, `!` or `?` followed by whitespace.  
It skips decimals, URLs and `e.g.` before a lowercase word.

A URL on its own line adds no characters, even with one word before it.  
These examples follow the [trailing URL rules]:

```markdown
https://example.test/reference
See <https://example.test/reference>
Reference: https://example.test/reference
```

### TEXT004 CLI output

```text
$ rust-llm-tidy --no-config --include TEXT004 src/lib.rs
src/lib.rs:1: warning[TEXT004]: opener paragraph is 162 chars long; maximum is 160.
Why: A long opener delays the main point and makes the section harder to scan.
Suggestions:
  - Lead with the main point, ideally in one short sentence.
  - Keep a plain opener to 160 measured chars or fewer.
  - Move supporting details below the opener without losing necessary information.
  - Use bullets for distinct facts, one fact per bullet.
  - Keep a connected explanation in a separate short paragraph.
  - Put links on a separate line. A URL alone, or one word followed by a URL, does not count toward the opener's character limit. (file)
```

## TEXT005 - fenced code block without a language tag

Tag each opening fence with its language.  
A missing tag or the exact tag `ignore` triggers a warning.

Before:

````markdown
~~~
cargo build
~~~

~~~ignore
cargo test
~~~
````

After:

````markdown
~~~sh
cargo build
~~~

~~~sh
cargo test
~~~
````

The check skips closing fences, indented code and C# XML docs.  
It accepts other tags, including `rust,ignore`, `ignore,foo` and `Ignore`,
without compiling the example.

### TEXT005 CLI output

```text
$ rust-llm-tidy --no-config --include TEXT005 README.md
README.md:1: warning[TEXT005]: fenced code block has no language tag.
Why:
  - Language tags give readers language cues and useful syntax highlighting.
  - Tested examples help readers apply them correctly.
Suggestions:
  - Prefer compilable Rust examples tagged ```rust and tested with doctests.
  - Use ```rust,ignore only when a doctest genuinely cannot compile or run; explain why.
  - Tag other languages accurately, such as ```sh; reserve ```text for plain text. (file)
README.md:5: warning[TEXT005]: fenced code block uses bare `ignore`.
Why:
  - Language tags give readers language cues and useful syntax highlighting.
  - Tested examples help readers apply them correctly.
  - Bare `ignore` skips Rust doctest compilation and execution.
Suggestions:
  - Prefer compilable Rust examples: replace `ignore` with `rust` and pass doctests.
  - Use ```rust,ignore only when a doctest genuinely cannot compile or run; explain why.
  - Tag other languages accurately, such as ```sh; reserve ```text for plain text. (file)
```

## TEXT006 - verbose synonyms

Consider shorter wording when it preserves the meaning.

```text
Before: We utilize this helper in order to show the value.
After:  We use this helper to show the value.
```

Keep precise technical terms.  
For example, `canonical form` can mean that equivalent values share one
representation.  
`Usual form` loses that guarantee.

- The first match on each line wins, with ties going to the longest phrase.
- Matching ignores ASCII case and uses only forms in the [wording dictionary].
  Letters, digits and `_` extend a word.
- Phrases can span spaces but not punctuation, code or line breaks.
  The check skips inline code and code blocks.

### TEXT006 CLI output

```text
$ rust-llm-tidy --no-config --include TEXT006 README.md
README.md:1: hint[TEXT006]: wording has a simpler alternative: `utilize`.
Why: Unnecessary formal wording and framing can make the point harder to understand.
Suggestions:
  - Before: `utilize`
  - After: `use`
  - Preserve meaning and adjust grammar to fit.
  - Use the alternative only if it preserves technical meaning, uncertainty, and required wording. (file)
```

For `Use the canonical form.` the advice depends on the meaning:

```text
$ rust-llm-tidy --no-config --include TEXT006 guide.md
guide.md:1: hint[TEXT006]: wording has a simpler alternative: `canonical`.
Why: Unnecessary formal wording and framing can make the point harder to understand.
Suggestions:
  - Before: `canonical`
  - After: `standard` or `usual`, depending on meaning; keep and explain precise technical uses such as `canonical form`
  - Preserve meaning and adjust grammar to fit.
  - Use the alternative only if it preserves technical meaning, uncertainty, and required wording. (file)
```

## TEXT007 - passive voice and past behaviour

This AI reminder flags possible passive voice and implementation history.  
Check the meaning before rewriting.

```text
Before: Errors are returned by the scanner.
After:  The scanner returns errors.

Before: This no longer panics.
After:  This returns an error. (Only if that's what the code does.)
```

### TEXT007 CLI output

```text
$ rust-llm-tidy --no-config --all-lines --include TEXT007 src/lib.rs
src/lib.rs:1: ai_reminder[TEXT007]: passive construction: `are returned`.
Why: Passive actions can obscure who does what. Readers usually need current behavior, not implementation history.
Suggestions:
  - Check the implementation before rewriting; this heuristic can flag valid state descriptions and runtime history.
  - For passive actions, name the actor and action when known; do not invent an actor or change the meaning.
  - For implementation history, state verified current behavior in present tense; remove old/new comparisons and redundant `now` or `currently` labels.
  - Delete sentences only when they contain implementation history alone; do not invent replacement behavior.
  - Preserve valid state descriptions, runtime history, exact conditions, guarantees, limitations, and code identifiers.
  - Keep implementation history out of comments and API docs, including internals, tests, and helpers. Use release or migration notes only for a genuine public-API compatibility concern. (file)
```

### Detection details

Each line gets at most one reminder.  
Passive voice takes priority over history wording.

- Passive voice: a form of `be` followed by a likely past participle.
  State descriptions such as `is required` and `is deprecated` pass.
- History: `no longer`, `previously` or `prior to this change`.
  Runtime descriptions such as `before validation` pass.

See [detection exceptions] for more examples.

### When to run TEXT007

TEXT007 defaults to changed lines.  
Use `--all-lines` or `lint_scopes: {TEXT007: all}` to check whole files.

To turn it off:

```yaml
passive_narration:
  enable: false
```

Explicitly including `TEXT007` overrides this setting, but including `lints`
doesn't.  
Exclusions and [reporting scope] still apply.

### Release notes

By default, the history check skips `CHANGELOG*`, `MIGRATION*` and files
under `releases/`, regardless of case.  
Passive voice still counts.

To check both in release notes:

```yaml
passive_narration:
  suppress_in_release_notes: false
```

## TEXT008 - dense bullet list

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

### TEXT008 CLI output

```text
$ rust-llm-tidy --no-config --include TEXT008 README.md
README.md:1: warning[TEXT008]: bullet list spans more than 10 lines.
Why: Long bullet lists make related facts harder to locate, especially when items wrap across lines.
Suggestions:
  - Group related bullets under subheadings; use a table only for comparable fields.
  - Shorten wording where possible; do not join wrapped lines just to meet the budget.
  - Preserve necessary information, contracts, code identifiers, and list hierarchy. (file)
```

## TEXT009 - forbidden characters

Forbidden characters cause errors in docs and comments.  
The check never replaces them.

By default, it rejects:

- En and em dashes (`U+2013`, `U+2014`)
- Curly single quotes and apostrophes (`U+2018`, `U+2019`)
- Curly double quotes (`U+201C`, `U+201D`)
- The ellipsis character (`U+2026`)

Headings and table cells count.  
Code blocks, inline code and link destinations don't.

```text
Before: Load data—then exit.
After:  Load data, then exit.
```

### TEXT009 CLI output

```text
$ rust-llm-tidy --no-config --include TEXT009 README.md
README.md:1: error[TEXT009]: Use natural phrasing without em dashes: forbidden character '—' (U+2014).
Why: Direct sentences and a conversational rhythm make writing easier to follow.
Suggestions:
- Write like a person talking to another person, not an AI composing a response.
- Avoid em dashes. Use direct sentences and a natural, conversational rhythm.
- Rewrite the sentence, using a comma, colon, parentheses, or full stop where it fits the meaning.
- Do not mechanically replace every dash with the same punctuation. Preserve the meaning and technical precision. (file)
Error: found 1 error(s)
```

### Custom characters

Use `extra_forbidden_characters` to add a rule without losing the defaults:

```yaml
extra_forbidden_characters:
  - characters: ["\u2022"]
    title: Use Markdown list markers
    message: Start list items with a hyphen.
    scope: { docs: true, comments: false }
```

`forbidden_characters` replaces the defaults.  
An empty list clears them, but any extra entries still apply.

See the [example config] for custom messages and scope.

## TEXT010 - documentation context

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

### TEXT010 CLI output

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

## Library access

Use `run` for file context such as TEXT010.  
`tidy_source` needs `SourceOptions::all_lines` to include default reminders.

The lower-level `run_text_checks` and `run_region_checks` functions in
`rust_llm_tidy::rules::lint` return findings without Git filtering.

[all codes]: lints.md#codes
[reporting scope]: lints.md#reporting-scope
[TEXT009]: #text009---forbidden-characters
[trailing URL rules]: #trailing-urls
[wording dictionary]: ../src/rust-llm-tidy/src/rules/lint/text/text006_verbose_synonyms/suggestions.rs
[detection exceptions]: ../src/rust-llm-tidy/src/rules/lint/text/text007_passive_narration/mod.rs
[example config]: ../.rust-llm-tidy.example.yml
