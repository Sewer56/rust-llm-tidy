# DOC009 - module file without top-level docs

**Error** · Reports on all lines by default

<!-- guidance -->

Start each module with a short description of what it does.

In Rust, put `//!` or `#![doc = "..."]` before the first item.
`///` and `#[doc = "..."]` describe the following item.

Example (before):

```rust
/// Default timeout in seconds.
pub const TIMEOUT: u32 = 30;
```

After:

```rust
//! Sets the defaults for network requests.

/// Default timeout in seconds.
pub const TIMEOUT: u32 = 30;
```

In Python, put a module docstring first:

```python
"""Read application settings from the environment."""

import os
```

Why: A short introduction helps readers decide if this is the right module.

Suggestions:
- Check what the module does and how callers use it.
- Describe the module's purpose in one sentence.
- For a larger module, list the main entry points and what each does.
- Link to the details instead of repeating them.
- Change just the docs; do not move code.

<!-- /guidance -->

Empty modules need no introduction.
