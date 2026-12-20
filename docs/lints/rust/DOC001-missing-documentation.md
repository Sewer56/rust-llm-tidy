# DOC001 - missing documentation

**Error** · Reports on all lines by default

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

Use `///`, `/** ... */` or `#[doc = "..."]` on functions, types, traits,
constants and statics.  
The same rule covers methods, constants and types inside `impl` blocks.

Modules, imports, macros, `extern crate` and `impl` blocks themselves don't
need docs for this check.

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC001 src/lib.rs
src/lib.rs:1: error[DOC001]: non-private item is missing a doc comment.

Why: Readers need its purpose and contract without tracing the implementation.

Suggestions:
- Add `///` docs describing its purpose and actual contract, based on the implementation and relevant callers. (fn `load`)
Error: found 1 error(s)
```