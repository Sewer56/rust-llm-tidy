# DOC001 - missing documentation

**Error** · Reports on all lines by default

<!-- guidance -->

Document non-private items, including `pub(crate)` and `pub(super)` items.

Before:

```rust
pub fn load() {}
```

After:

```rust
/// Loads the configured data.
pub fn load() {}
```

Why: Readers need its purpose and contract without tracing the implementation.

Suggestions:
- Add `///` docs describing its purpose and actual contract, based on the
  implementation and relevant callers.

<!-- /guidance -->

Use `///`, `/** ... */` or `#[doc = "..."]` on functions, types, traits,
constants and statics.
The same rule covers methods, constants and types inside `impl` blocks.

Modules, imports, macros, `extern crate` and `impl` blocks themselves don't
need docs for this check.
