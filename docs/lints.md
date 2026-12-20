# Lints

Check code and documentation without editing files:

```bash
rust-llm-tidy --checks-only src

# Check one rule, including on unchanged lines.
rust-llm-tidy --checks-only --include DOC001 --all-lines src/lib.rs
```

Only lint errors fail a check (return non-zero on CLI).  
For scripts and CI, see [JSON output] and [change reporting].

## Codes

The examples use Rust unless noted.  
See [lints for C#] for XML docs and [text lints] for other file types.

| Code      | Severity           | What to check                                       |
| --------- | ------------------ | --------------------------------------------------- |
| [DOC001]  | Error              | Missing documentation on a non-private item         |
| [DOC002]  | Error              | Missing `# Errors` on a `pub fn` returning `Result` |
| [DOC003]  | Warning            | No concrete error in `# Errors`                     |
| [DOC004]  | Warning            | Missing `# Arguments` on a `pub fn` with parameters |
| [DOC005]  | Warning            | A parameter missing from the argument section       |
| [DOC006]  | Warning            | `TODO`, `FIXME` or `TBD` in docs                    |
| [DOC008]  | Error              | Error variants out of alphabetical order            |
| [DOC009]  | Error              | Missing module docs in Rust or Python               |
| [DOC010]  | Error              | Rust sections or C# tags out of order               |
| [DOC011]  | Warning / Reminder | Missing return docs (`bool` only reminds)           |
| [TEXT001] | Error / Warning    | Paragraph or bullet over 240 characters             |
| [TEXT002] | Warning            | Line over 80 characters                             |
| [TEXT003] | Warning            | Sentence over 25 words                              |
| [TEXT004] | Warning            | Opener over 2 sentences or 160 characters           |
| [TEXT005] | Warning            | Code fence with no language or just `ignore`        |
| [TEXT006] | Hint               | Wordy phrases                                       |
| [TEXT007] | AI reminder        | Passive voice or implementation history             |
| [TEXT008] | Warning            | Bullet list over 10 source lines                    |
| [TEXT009] | Error              | Forbidden character in docs or comments             |
| [TEXT010] | AI reminder        | Audience of a documentation file                    |
| [TEST001] | Warning            | Test name that doesn't describe behavior            |
| [TEST002] | Reminder           | Missing test summary above the attributes           |
| [MOD001]  | Warning            | File over 500 lines by default                      |
| [MOD002]  | Error              | Function-local `use` without its own `#[cfg]`       |
| [MOD003]  | Hint               | Full namespace where a shorter path may work        |
| [MOD004]  | Hint               | Module or namespace with one caller                 |
| [MOD005]  | Hint               | Directory containing only `mod.rs`                  |
| [LEN001]  | Hint               | Rust function over 100 body lines by default        |
| [SYM]     | Configurable       | Text or symbol match (default: reminder)            |
| [DUP001]  | Reminder           | Repeated code in one file                           |

## Reporting scope

A finding's severity determines which lines the CLI reports on by default.

| Severity    | Meaning                                      | Default scope |
| ----------- | -------------------------------------------- | ------------- |
| Error       | A problem that fails the check               | All lines     |
| Warning     | A potential problem worth reviewing          | All lines     |
| Hint        | An improvement to consider                   | All lines     |
| Reminder    | Guidance for developers                      | Changed lines |
| AI reminder | Experimental guidance for AI assistants only | Changed lines |

You may for instance want to force `DOC001` to run only on changed lines, rather
than whole file:

```yaml
lint_scopes:
  DOC001: changed_lines
  SYM: all
```

This can also be done via `--all-lines` in the CLI.

### Git baseline

By default, the CLI compares the working tree with local `HEAD`.

```bash
# Include changes already committed on this branch.
rust-llm-tidy --checks-only --diff-base main src
```

- `--diff-base main` checks against different git reference.
    - Can also override `RUST_LLM_TIDY_DIFF_BASE`.
- Without paths, the CLI checks changed and untracked files.  
- With a baseline but no paths, it scans the current directory recursively.
- Without Git history, the CLI warns and skips changed-line findings.  

## Config

Use a code to skip one check or `lints` to skip them all:

```yaml
exclude:
  # Skip a single lint
  - paths: ["tests/**/*.rs"]
    rules: [DOC001]

  # Skip all lints
  - paths: ["**/generated/**/*"]
    rules: [lints]
```

To skip all processing, use `exclude_files` instead.  
See [example config].

## JSON output

`--json` (also `--output-mode json`) sends one array to stdout instead of
text diagnostics to stderr.

```bash
rust-llm-tidy --checks-only --include DOC001 --json src/lib.rs
```

For the [DOC001] example before the fix:

```json
[
  {
    "path": "src/lib.rs",
    "line": 1,
    "severity": "error",
    "code": "DOC001",
    "message": "non-private item is missing a doc comment.\n\nWhy: Readers need its purpose and contract without tracing the implementation.\n\nSuggestions:\n- Add `///` docs describing its purpose and actual contract, based on the implementation and relevant callers.",
    "item_kind": "fn",
    "item_name": "load",
    "title": "missing documentation"
  }
]
```

An empty report is `[]`.  
You still get a report when lint errors or proposed edits fail the run.

- `path` and `line` locate the finding.  
    - Lines start at 1 or use `null` when multiple.
- `code`, `title` and `message` identify and explain the finding.  
    - Changes have no `title` (`null`).
- `item_kind` and `item_name` describe the affected item.  
    - Unnamed items have `item_name: null`.
- `severity` is `error`, `warning`, `hint`, `reminder` or `ai_reminder` for
  findings and `success` for edits.

## Change reporting

Changes appear alongside findings in text and [JSON output].

| Operation | Code      | One record per                             |
| --------- | --------- | ------------------------------------------ |
| [tables]  | `FIX`     | File with realigned tables (`line: null`)  |
| [fences]  | `FIX`     | Changed opening or closing fence line      |
| [links]   | `FIX`     | Distinct link substitution (`line: null`)  |
| [reorder] | `REORDER` | Reported item move or member group reorder |
| [vis]     | `VIS`     | Item with narrower visibility              |
| [spacing] | `FIX`     | Inserted blank line                        |

For [spacing], the line points to the next member's first comment, attribute
or declaration in the input.

Example text output on stderr:

```text
src/lib.rs:2: success[REORDER]: rearrange fn run from pos 2 to pos 1 (before helper) (fn `run`)
```

## Library access

For changed-line reporting, `run` needs `RunOptions::git_changed` or
`diff_base`.  
For checks without Git, see [library usage].

[DOC001]: lints/rust/DOC001-missing-documentation.md
[DOC002]: lints/rust/DOC002-missing-errors-section.md
[DOC003]: lints/rust/DOC003-vague-errors-section.md
[DOC004]: lints/rust/DOC004-missing-arguments-section.md
[DOC005]: lints/rust/DOC005-undocumented-parameter.md
[DOC006]: lints/rust/DOC006-placeholder-text.md
[DOC008]: lints/rust/DOC008-error-variants-out-of-alphabetical-order.md
[DOC009]: lints/rust/DOC009-module-file-without-top-level-docs.md
[DOC010]: lints/rust/DOC010-doc-sections-out-of-standard-order.md
[DOC011]: lints/rust/DOC011-missing-returns-section-or-returns-tag.md
[TEXT001]: lints/text/TEXT001-oversized-paragraph.md
[TEXT002]: lints/text/TEXT002-long-line.md
[TEXT003]: lints/text/TEXT003-long-sentence.md
[TEXT004]: lints/text/TEXT004-header-opener-shape.md
[TEXT005]: lints/text/TEXT005-fenced-code-block-without-a-language-tag.md
[TEXT006]: lints/text/TEXT006-verbose-synonyms.md
[TEXT007]: lints/text/TEXT007-passive-voice-and-past-behaviour.md
[TEXT008]: lints/text/TEXT008-dense-bullet-list.md
[TEXT009]: lints/text/TEXT009-forbidden-characters.md
[TEXT010]: lints/text/TEXT010-documentation-context.md
[TEST001]: lints/rust/TEST001-non-behavioral-test-name.md
[TEST002]: lints/rust/TEST002-test-missing-its-summary-comment.md
[MOD001]: lints/rust/MOD001-oversized-module.md
[MOD002]: lints/rust/MOD002-function-local-use-without-cfg.md
[MOD003]: lints/rust/MOD003-full-namespace-qualification-in-code.md
[MOD004]: lints/rust/MOD004-sole-caller-module-nesting.md
[MOD005]: lints/rust/MOD005-lone-modrs-directory.md
[LEN001]: lints/rust/LEN001-oversized-function-or-method.md
[SYM]: lints/rust/SYM-configured-symbol-policies.md
[DUP001]: lints/rust/DUP001-same-file-textual-duplication.md
[lints for C#]: languages/lints/csharp.md
[text lints]: text-lints.md
[example config]: ../.rust-llm-tidy.example.yml
[JSON output]: #json-output
[change reporting]: #change-reporting
[tables]: tables.md
[fences]: fences.md
[links]: links.md
[reorder]: reorder.md
[vis]: vis.md
[spacing]: spacing.md
[library usage]: ../src/rust-llm-tidy/README.MD
