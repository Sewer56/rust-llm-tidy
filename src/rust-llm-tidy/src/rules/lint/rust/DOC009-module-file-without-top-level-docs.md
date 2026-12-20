# DOC009 - module file without top-level docs

**Error** · Reports on all lines by default

<!-- guidance -->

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

Why: A purpose-first header helps readers understand the module
without reading its implementation.

Suggestions:
- Read the module and relevant callers; document only supported facts.
- Start with one concise sentence explaining what the module does and why.
  Do not just restate its name. A simple module needs no more.
- If useful, outline responsibilities, entry points or constraints after a
  blank doc line.
- Use bullets for multiple topics.
- Link to item docs instead of repeating their details.
- For a Rust module root (`mod.rs`, or `foo.rs` with child modules), identify
  main entry points and relevant child-module responsibilities.
- Keep this change to header writing; do not move code.

<!-- /guidance -->

Empty modules need no introduction.
