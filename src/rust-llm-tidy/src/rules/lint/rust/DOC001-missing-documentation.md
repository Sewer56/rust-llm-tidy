# DOC001 - missing documentation

**Error** · Reports on all lines by default

<!-- guidance -->

Document non-private items, including `pub(crate)` and `pub(super)` items.

Example (before):

```rust
pub const MAX_RETRIES: usize = 3;
```

After:

```rust
/// How many times to retry a failed download.
pub const MAX_RETRIES: usize = 3;
```

Why: Callers shouldn't have to read the code to know what it does.

Suggestions:
- Start with a `///` comment that says what the item does.
- Check how callers use it before describing any limits or guarantees.

<!-- /guidance -->

Use `///`, `/** ... */` or `#[doc = "..."]` on functions, types, traits,
constants and statics.
The same rule covers methods, constants and types inside `impl` blocks.

Modules, imports, macros, `extern crate` and `impl` blocks themselves don't
need docs for this check.
