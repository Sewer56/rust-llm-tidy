# DOC009 - module file without top-level docs

**Error** · Reports on all lines by default

Use `//!` to describe the module before its first item.  
`///` describes only the item that follows it.

Before:

```rust
/// Loads the configured data.
pub fn load() {}
```

After:

```rust
//! Application settings.

/// Loads the configured data.
pub fn load() {}
```

In Python, put a module docstring first:

```python
"""Read application settings from the environment."""

import os
```

Empty modules need no introduction.

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC009 src/lib.rs
src/lib.rs:1: error[DOC009]: module file is missing `//!` module docs.

Why: A purpose-first header helps readers understand the module
without reading its implementation.

Suggestions:
- Read the module and relevant callers; document only supported facts.
- Start with one concise sentence explaining what the module does and why.
  Do not just restate its name. A simple module needs no more.
- If more detail is useful, put it below the summary, separated by a blank doc line.
- Use that detail to outline major responsibilities, entry points, or non-obvious constraints.
- Use bullets for multiple topics.
- Link to item docs instead of repeating their details.
- Add `//!` docs before the first top-level item.
- For a module root (`mod.rs`, or `foo.rs` with child modules), identify
  main entry points and relevant child-module responsibilities.
- Keep this change to header writing; do not move code. (file)
Error: found 1 error(s)
```