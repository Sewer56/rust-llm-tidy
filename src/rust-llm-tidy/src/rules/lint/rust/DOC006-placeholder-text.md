# DOC006 - placeholder text

**Warning** · Reports on all lines by default

<!-- guidance -->

Replace `TODO`, `FIXME` and `TBD` in docs with the missing information.

Example (before):

```rust
/// TODO: document the default.
pub const TIMEOUT_SECONDS: u32 = 30;
```

After:

```rust
/// Default timeout in seconds.
pub const TIMEOUT_SECONDS: u32 = 30;
```

Why: A `TODO` doesn't tell readers how the code works.

Suggestions:
- Check the code before describing what it does.
- Include any units, defaults or limits that matter to callers.

<!-- /guidance -->

Only whole words count.
