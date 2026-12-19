# rust-llm-tidy-cli

[![Crates.io][crates-badge]][Crates.io]
[![Docs.rs][docs-badge]][Docs.rs]
[![CI][ci-badge]][CI]

Tidy and lint Rust, C#, and Markdown files from the command line.  
For use in Rust code, see the [rust-llm-tidy library].

## Installation

```bash
cargo install rust-llm-tidy-cli
```

## Usage

`rust-llm-tidy` edits files in place and scans directories recursively.  
Without paths, it processes changed and untracked files in the current Git repo.

```bash
# Preview changes to a directory.
rust-llm-tidy --dry-run src

# Lint without editing and write the report to stdout as JSON.
rust-llm-tidy --checks-only --json src

# Apply only these two operations to one file.
rust-llm-tidy --include reorder --include vis src/lib.rs
```

### Flags

| Flag                   | Effect                                                            |
| ---------------------- | ----------------------------------------------------------------- |
| `--dry-run`            | Preview edits without writing files or running `post_process`     |
| `--checks-only`        | Lint only, without transforms, writes, or `post_process`          |
| `--include <RULE>`     | Run only these operations or lint codes (overrides `include`)     |
| `--exclude <RULE>`     | Skip these operations or lint codes (adds to `exclude`)           |
| `--extension <EXT>`    | Allow another extension without the leading dot                   |
| `--config <PATH>`      | Use this config instead of searching for `.rust-llm-tidy.yml`     |
| `--no-config`          | Ignore configuration files                                        |
| `--validate`           | Check the config without processing files                         |
| `--all-lines`          | Report all severities across whole files                          |
| `--diff-base <REF>`    | Compare against the merge base of the selected Git ref and `HEAD` |
| `--output-mode <MODE>` | Choose `text` (default) or `json`                                 |
| `--json`               | Short for `--output-mode json`                                    |
| `--version`            | Print the version and exit                                        |

You can repeat `--include`, `--exclude`, and `--extension`.  
See [operations] for language support and the [example config] for path rules.

`--diff-base` overrides `RUST_LLM_TIDY_DIFF_BASE`.  
With a baseline but no paths, the CLI scans the current directory recursively.  
See [reporting scope] for how the baseline affects findings.

### Exit status

Errors fail the run.  
Warnings, hints, and reminders alone do not.

`--dry-run` also exits non-zero if edits are needed.  
It checks the original files, so findings can differ after applying fixes.

### JSON output

`--json` sends findings and changes to stdout as one array instead of printing
text diagnostics to stderr.  
An empty report is `[]`.

You still get a report when lint errors or proposed edits fail the run.  
See the [JSON format] for fields and examples.

## License

Licensed under [Apache 2.0].

[Crates.io]: https://crates.io/crates/rust-llm-tidy-cli
[Docs.rs]: https://docs.rs/rust-llm-tidy-cli
[CI]: https://github.com/Sewer56/rust-llm-tidy/actions
[crates-badge]: https://img.shields.io/crates/v/rust-llm-tidy-cli.svg
[docs-badge]: https://docs.rs/rust-llm-tidy-cli/badge.svg
[ci-badge]: https://github.com/Sewer56/rust-llm-tidy/actions/workflows/rust.yml/badge.svg
[rust-llm-tidy library]: https://crates.io/crates/rust-llm-tidy
[operations]: https://github.com/Sewer56/rust-llm-tidy#operations
[example config]: https://github.com/Sewer56/rust-llm-tidy/blob/main/.rust-llm-tidy.example.yml
[reporting scope]: https://github.com/Sewer56/rust-llm-tidy/blob/main/docs/lints.md#reporting-scope
[JSON format]: https://github.com/Sewer56/rust-llm-tidy/blob/main/docs/lints.md#json-output
[Apache 2.0]: https://github.com/Sewer56/rust-llm-tidy/blob/main/LICENSE
