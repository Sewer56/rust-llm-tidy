# Text lints

Check documentation and comments for readability:

```bash
# Find long lines in the docs.
rust-llm-tidy --checks-only --include TEXT002 docs

# Review passive voice across whole files, including unchanged lines.
rust-llm-tidy --checks-only --include TEXT007 --all-lines src
```

See [all codes] for severity levels and [reporting scope] for changed lines.

## What counts as text?

Text lints check the entire file for Markdown, MDX and plain text.  
In other supported files, they check recognized comments and docstrings.

- **Rust:** Checks `//`, `///`, `//!`, `/** */` and `#[doc = "..."]`.
  Skips inner `#![doc = "..."]` attributes.
- **C#:** Checks text inside `///` XML tags, except `<code>` and `<example>`.
- **Python:** Checks module, class and function docstrings and `#` comments.
  Skips other triple-quoted strings and `>>>` doctests, including `...`
  continuations and expected output up to the next blank line.
- **Block comments:** Counts exclude leading `*` markers and tags such as
  `@param name`.

[TEXT009] also checks ordinary comments, including trailing and block comments.

### Supported extensions

File extensions are case-insensitive.

| Language or family           | Extensions                                     |
| ---------------------------- | ---------------------------------------------- |
| Markdown and MDX             | `.md`, `.markdown`, `.mdx`                     |
| Plain text                   | `.txt`, `.text`                                |
| Rust                         | `.rs`                                          |
| C#                           | `.cs`                                          |
| Python                       | `.py`, `.pyi`                                  |
| Ada                          | `.ada`                                         |
| AppleScript                  | `.applescript`                                 |
| Bazel and CMake              | `.bzl`, `.cmake`                               |
| C and C++                    | `.c`, `.h`, `.cpp`, `.cc`, `.hpp`              |
| Configuration files          | `.conf`, `.toml`, `.yaml`, `.yml`              |
| Dart                         | `.dart`                                        |
| Elm, Haskell and PureScript  | `.elm`, `.hs`, `.purs`                         |
| Erlang                       | `.erl`                                         |
| Go                           | `.go`                                          |
| GraphQL                      | `.graphql`, `.gql`                             |
| JavaScript and TypeScript    | `.js`, `.mjs`, `.ts`, `.tsx`                   |
| JSONC and JSON5              | `.jsonc`, `.json5`                             |
| JVM languages and Gradle     | `.java`, `.kt`, `.scala`, `.groovy`, `.gradle` |
| Less and SCSS                | `.less`, `.scss`                               |
| Lisp family                  | `.lisp`, `.el`, `.clj`, `.cljc`, `.scm`        |
| Lua                          | `.lua`                                         |
| MATLAB, Julia and R          | `.m`, `.jl`, `.r`                              |
| Nim                          | `.nim`                                         |
| Perl, PHP and Ruby           | `.pl`, `.php`, `.rb`                           |
| PowerShell                   | `.ps1`, `.psm1`, `.psd1`                       |
| Protocol Buffers and Thrift  | `.proto`, `.thrift`                            |
| Shell scripts                | `.sh`, `.bash`, `.zsh`, `.ksh`, `.fish`        |
| Solidity                     | `.sol`                                         |
| SQL                          | `.sql`                                         |
| Swift                        | `.swift`                                       |
| TeX, LaTeX and BibTeX        | `.tex`, `.ltx`, `.sty`, `.cls`, `.bst`         |
| Verilog, SystemVerilog, VHDL | `.v`, `.sv`, `.vhd`                            |
| Zig                          | `.zig`                                         |

Table and fence edits work only in Markdown, MDX, plain text, Rust,
C# and Python.

For other extensions, `--include` can't enable these edits.

## Codes

| Code      | Severity        | What to check                                |
| --------- | --------------- | -------------------------------------------- |
| [TEXT001] | Error / Warning | Paragraph or bullet over 240 characters      |
| [TEXT002] | Warning         | Line over 80 characters                      |
| [TEXT003] | Warning         | Sentence over 25 words                       |
| [TEXT004] | Warning         | Opener over 2 sentences or 160 characters    |
| [TEXT005] | Warning         | Code fence with no language or just `ignore` |
| [TEXT006] | Hint            | Wordy phrases                                |
| [TEXT007] | AI reminder     | Passive voice or implementation history      |
| [TEXT008] | Warning         | Bullet list over 10 source lines             |
| [TEXT009] | Error           | Forbidden character in docs or comments      |
| [TEXT010] | AI reminder     | Audience of a documentation file             |

## Library access

Use `run` for file context such as TEXT010.  
`tidy_source` needs `SourceOptions::all_lines` to include default reminders.

The lower-level `run_text_checks` and `run_region_checks` functions in
`rust_llm_tidy::rules::lint` return findings without Git filtering.

[all codes]: lints.md#codes
[reporting scope]: lints.md#reporting-scope
[TEXT001]: ../src/rust-llm-tidy/src/rules/lint/text/TEXT001-oversized-paragraph.md
[TEXT002]: ../src/rust-llm-tidy/src/rules/lint/text/TEXT002-long-line.md
[TEXT003]: ../src/rust-llm-tidy/src/rules/lint/text/TEXT003-long-sentence.md
[TEXT004]: ../src/rust-llm-tidy/src/rules/lint/text/TEXT004-header-opener-shape.md
[TEXT005]: ../src/rust-llm-tidy/src/rules/lint/text/TEXT005-fenced-code-block-without-a-language-tag.md
[TEXT006]: ../src/rust-llm-tidy/src/rules/lint/text/TEXT006-verbose-synonyms.md
[TEXT007]: ../src/rust-llm-tidy/src/rules/lint/text/TEXT007-passive-voice-and-past-behaviour.md
[TEXT008]: ../src/rust-llm-tidy/src/rules/lint/text/TEXT008-dense-bullet-list.md
[TEXT009]: ../src/rust-llm-tidy/src/rules/lint/text/TEXT009-forbidden-characters.md
[TEXT010]: ../src/rust-llm-tidy/src/rules/lint/text/TEXT010-documentation-context.md
