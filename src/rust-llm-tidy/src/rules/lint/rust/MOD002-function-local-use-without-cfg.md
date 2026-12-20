# MOD002 - function-local `use` without `#[cfg]`

**Error** · Reports on all lines by default

<!-- guidance -->

Move imports outside the function unless the `use` itself has a `#[cfg]`.

Before:

```rust
fn inspect(path: &str) {
    use std::path::Path;
    println!("{}", Path::new(path).display());
}
```

After:

```rust
use std::path::Path;

fn inspect(path: &str) {
    println!("{}", Path::new(path).display());
}
```

Why: readers can find module-scope imports without searching function bodies.

Suggestions:
- Move it to the containing module's imports, keeping visibility private.
  Preserve its target and alias; check for name or trait-method conflicts.
- Preserve any enclosing compilation conditions when moving it.
  Keep it local if needed, with the real `#[cfg]` condition on the `use`.

<!-- /guidance -->

An enclosing `#[cfg]` or a `#[cfg_attr(...)]` on the import doesn't count.
