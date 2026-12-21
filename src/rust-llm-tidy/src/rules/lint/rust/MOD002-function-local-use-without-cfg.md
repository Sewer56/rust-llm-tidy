# MOD002 - function-local `use` without `#[cfg]`

**Error** · Reports on all lines by default

<!-- guidance -->

Group imports at the top of the module unless the `use` has its own `#[cfg]`.

Example (before):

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

Why: Readers can see what the module uses without searching each function.

Suggestions:
- Keep the import private and keep any alias.
- Check for name clashes, including methods from different traits.
- Keep the same build conditions when moving the import.
- For a local import, put the actual `#[cfg]` condition on the `use`.

<!-- /guidance -->

An enclosing `#[cfg]` or a `#[cfg_attr(...)]` on the import doesn't count.
