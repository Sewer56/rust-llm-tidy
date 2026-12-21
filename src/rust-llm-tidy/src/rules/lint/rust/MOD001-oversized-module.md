# MOD001 - oversized module

**Warning** · Reports on all lines by default

<!-- guidance -->

Look for parts of a large file that could stand on their own.

Why: It's hard to find one task in a file that handles several.

Suggestions:
- Group related code by task, like parsing or validation.
- Name each module after its job, like `parser` rather than `utils`.
- Keep the public API and behavior the same.
- Avoid extra allocations, clones or repeated work.
- Update the module docs so readers know where to start.

<!-- /guidance -->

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
