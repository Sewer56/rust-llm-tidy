# rust-llm-tidy

Lint and transform source with the same library the `rust-llm-tidy` CLI uses.

> Personal tooling, primarily for correcting LLM output.  
> Review changes before applying them to important source.

## Usage

Add the library to your project with `cargo add rust-llm-tidy`.

- `tidy_source` processes a string without accessing files or running commands.
- `run` processes files and directories, including checks across files.

Both return reports so you decide what to print and when to fail.

### In-memory source

```rust
use rust_llm_tidy::{SourceOptions, tidy_source};

fn main() {
    // Check for missing documentation on public items.
    let options = SourceOptions {
        include: vec!["DOC001".into()],
        ..SourceOptions::default()
    };
    let report = tidy_source("pub fn load() {}\n", "rs", &options).unwrap();
    assert_eq!(report.diagnostics[0].code, "DOC001");
}
```

`tidy_source` skips reminders by default because buffers have no Git diff.  
Set `SourceOptions::all_lines` to `true` to include them.

### Files and directories

Set `RunOptions::paths` and call `run(&options, None)` to preview changes.  
For custom rules, pass `Some(&config)` after `config::load_and_compile`.

These `RunOptions` settings are off by default:

- `apply` writes changes to disk.
- `git_changed` selects changed and untracked files when you omit paths.
- `cargo_discovery` lets the library run Cargo to discover Rust projects.
- `post_process` allows configured commands to run only when `apply` is on.

Check the report for partial results before calling `report.ensure_success()`.

## Documentation

[API documentation] · [Reporting scope] · [Symbol rules]

## License

Licensed under [Apache 2.0].

[API documentation]: https://docs.rs/rust-llm-tidy
[Reporting scope]: https://github.com/Sewer56/rust-llm-tidy/blob/main/docs/lints.md#reporting-scope
[Symbol rules]: https://github.com/Sewer56/rust-llm-tidy/blob/main/docs/symbol-rules.md
[Apache 2.0]: https://github.com/Sewer56/rust-llm-tidy/blob/main/LICENSE
