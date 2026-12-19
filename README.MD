# rust-llm-tidy

[![Crates.io][crates-badge]][Crates.io CLI]
[![CI][ci-badge]][CI]

Opinionated linter for my Rust, C#, and Markdown preferences.

Made for the following reasons:
- Auto feedback when style rules are violated.
- Helping avoid LLM slop at work.
- Stop unnecessary LLM use, wasting tokens & power.

> **⚠ AI Garbage - personal tooling, not production software.**
>
> Just a disclaimer.
>
> This is pure garbage.
> 
> Although I review the code for correctness, and patch by hand as I go.<br/>
> This is just pure garbage. Period.

## Quick Start

```bash
cargo install rust-llm-tidy-cli
```

Or download your platform's `.7z` from the [latest release] and extract
the binary to a directory on your `PATH`.

**By default, `rust-llm-tidy` edits files in place.**  
Start with a preview:

```bash
# Preview changes without writing. Exits non-zero if edits are needed.
rust-llm-tidy --dry-run src/main.rs

# Lint only. No transforms, writes, or post_process commands.
rust-llm-tidy --checks-only src

# Tidy and lint a file or a directory (recursively).
rust-llm-tidy src/main.rs
rust-llm-tidy src

# No paths: tidy changed and untracked files in the current Git repo.
rust-llm-tidy
```

Reminders default to changed lines; other severities default to whole files.  
Use `--all-lines` to report everything.  
See [reporting scope] for details.

## Operations

By default, all operations run where supported.  
Use `--include` to pick operations or `--exclude` to skip them.

| Operation | Description                                | Languages                            | Edits files |
| --------- | ------------------------------------------ | ------------------------------------ | ----------- |
| [tables]  | Align Markdown tables                      | `md` family, `rs`, `cs`, `py`, `pyi` | Yes         |
| [fences]  | Fix nested code fences                     | `md` family, `rs`, `cs`, `py`, `pyi` | Yes         |
| [links]   | Convert inline links to reference links    | `md` family, `rs`                    | Yes         |
| [reorder] | Reorder items for easier review            | `rs`, `cs`                           | Yes         |
| [vis]     | Reduce unnecessary public visibility       | `rs`                                 | Yes         |
| [spacing] | Add blank lines between documented members | `rs`, `cs`                           | Yes         |
| [lints]   | Check code and documentation               | All supported                        | No          |

The `md` family includes `.md`, `.markdown`, `.txt`, `.text`, and `.mdx`.  
For custom checks, see [text lints] and [symbol rules].

### Text transformation safety

Table, fence, and link fixes can edit:

- **Markdown and plaintext:** the whole document, including examples.
- **Source files:** only standalone comments verified by the parser.  
  These fixes skip files with parse errors, even with `--include`.

## Configuration

To customize the defaults, copy the [annotated example config] to
`.rust-llm-tidy.yml`.

The CLI searches from the current directory up to the Git root.  
The first config it finds wins.

Use `--config <PATH>` to pick a different file, `--no-config` to ignore it,
or `--validate` to check it without processing files.

## Documentation

- [CLI reference] for flags, exit status, and JSON output
- [Library usage] for processing files or in-memory source from Rust
- [GitHub Action] for CI. By default, it pushes fixes to the PR branch.
- [Developer Manual] and [Contributing Guide]

## License

Licensed under [Apache 2.0].

[Crates.io CLI]: https://crates.io/crates/rust-llm-tidy-cli
[CI]: https://github.com/Sewer56/rust-llm-tidy/actions
[crates-badge]: https://img.shields.io/crates/v/rust-llm-tidy-cli.svg
[ci-badge]: https://github.com/Sewer56/rust-llm-tidy/actions/workflows/rust.yml/badge.svg
[latest release]: https://github.com/Sewer56/rust-llm-tidy/releases/latest
[reporting scope]: docs/lints.md#reporting-scope
[tables]: docs/tables.md
[fences]: docs/fences.md
[links]: docs/links.md
[reorder]: docs/reorder.md
[vis]: docs/vis.md
[spacing]: docs/spacing.md
[lints]: docs/lints.md
[text lints]: docs/text-lints.md
[symbol rules]: docs/symbol-rules.md
[annotated example config]: .rust-llm-tidy.example.yml
[CLI reference]: src/cli/README.MD
[Library usage]: src/rust-llm-tidy/README.MD
[GitHub Action]: https://github.com/Sewer56/rust-llm-tidy-action
[Developer Manual]: https://reloaded-project.github.io/reloaded-templates-rust/manual/
[Contributing Guide]: https://reloaded-project.github.io/reloaded-templates-rust/manual/#contributing
[Apache 2.0]: LICENSE
