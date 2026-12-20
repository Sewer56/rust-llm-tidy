# MOD001 - oversized module

**Warning** · Reports on all lines by default

The first line over the limit triggers one warning per file.  
With the default limit of 500, that's the 501st counted line.

Blank lines, comments and item docs count.  
The last line counts with or without a final newline.

## Counting options

```yaml
module_size:
  max_lines: 500
  include_non_code: false       # Opt in to selected config, data and prose.
  include_in_file_tests: false  # Count top-level Rust #[cfg(test)] modules.
  include_test_files: false     # Count Rust files under tests/.
  exclude_module_headers: true  # Skip leading file comments and module docs.
```

Module headers include Rust `//!` docs and Python module docstrings.  
Other languages always count tests.

For `.ini` and `.json`, also add the extensions to your config.

## CLI output

```text
$ rust-llm-tidy --no-config --include MOD001 src/big.rs
src/big.rs:501: warning[MOD001]: file has 612 lines outside `#[cfg(test)]` mod regions,
over the 500-line budget (module_size.max_lines).
Why:
- Large files make readers search farther and keep more context in mind.
- Focused modules help readers find responsibilities without scanning unrelated code.
- Large files cost LLMs more input tokens when read in full and leave less
  context for other relevant code.
Suggestions:
- Consider keeping entry points and orchestration near the top level, with
  implementation details in focused child modules.
- Group code by responsibility, such as parsing or validation. Domain names
  usually explain more than catch-all names like `utils`.
- Let orchestration read as calls to clear operations, such as `parse_imports`
  or `validate_config`.
- Free functions suit stateless work. Methods suit behavior that manages a
  type's state.
- Keep closely related code together. A split need not add new types,
  forwarding wrappers, or a wider public API.
- Preserve behavior and performance across the split. Avoid needless
  allocations, clones, or repeated work just to cross module boundaries.
- Update overview docs to explain responsibilities and point readers to the
  entry points. Keep useful documentation; a split should not remove it.
- In Rust, the module root (`mod.rs` or `foo.rs`) is the usual home for
  those entry points.
- Selective re-exports can expose child-module entry points without a
  forwarding wrapper.
Counting:
- Top-level `#[cfg(test)]` test modules are excluded.
  Other lines count, including comments and blank lines.
- Rust files in `tests/` directories are skipped. (file)
```