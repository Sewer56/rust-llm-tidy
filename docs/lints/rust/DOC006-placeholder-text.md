# DOC006 - placeholder text

**Warning** · Reports on all lines by default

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

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC006 src/lib.rs
src/lib.rs:1: warning[DOC006]: doc comment contains placeholder text (TODO/FIXME/TBD).

Why: Placeholders leave readers without an explanation of current behavior.

Suggestions:
- Replace it with documentation of the implemented behavior, not a promise of future behavior. (const `TIMEOUT_SECONDS`)
```