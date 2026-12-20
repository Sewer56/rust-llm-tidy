# DOC006 - placeholder text

**Warning** · Reports on all lines by default

<!-- guidance -->

Replace whole-word `TODO`, `FIXME` and `TBD` markers with the missing detail.

Before:

```rust
/// TODO: document the default.
pub const TIMEOUT_SECONDS: u32 = 30;
```

After:

```rust
/// Default timeout in seconds.
pub const TIMEOUT_SECONDS: u32 = 30;
```

Why: Placeholders leave readers without an explanation of current behavior.

Suggestions:
- Replace it with documentation of the implemented behavior, not a promise of
  future behavior.

<!-- /guidance -->
