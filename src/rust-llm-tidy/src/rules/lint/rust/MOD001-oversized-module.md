# MOD001 - oversized module

**Warning** · Reports on all lines by default

<!-- guidance -->

The first line over the limit triggers one warning per file.
With the default limit of 500, that's the 501st counted line.

Why:
- Large files make readers search farther and keep more context in mind.
- Focused modules help readers find responsibilities without scanning
  unrelated code.
- Large files cost LLMs more input tokens when read in full and leave less
  context for other relevant code.

Suggestions:
- Group code by responsibility, such as parsing or validation.
  Keep related code together and avoid catch-all names like `utils`.
- Keep entry points near the top level. Consider moving implementation
  details into child modules with operations like `validate_config`.
- Avoid new types, forwarding wrappers or a wider API just to split a file.
- Preserve behavior and performance across the split. Avoid needless
  allocations, clones, or repeated work just to cross module boundaries.
- Keep useful documentation and update the overview to point to entry points.
- In Rust, consider re-exporting entry points from `mod.rs` or `foo.rs`.

<!-- /guidance -->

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
