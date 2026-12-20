# MOD003 - full namespace qualification in code

**Hint** · Reports on all lines by default

<!-- guidance -->

Shorten a path when the import keeps its meaning clear.
Check that it still resolves to the same item.

Before:

```rust
fn f() { std::sync::Arc::new(1); }
```

After:

```rust
use std::sync::Arc;

fn f() { Arc::new(1); }
```

Why: Readers can find the item name faster without a long namespace prefix.

Suggestions:
- Import a parent module if the bare name loses context: for example, import
  `std::process` and use `process::id()`, not `id()`.
- Keep the full path if shortening would reduce clarity or create a name
  conflict.
- Verify the shorter path resolves to the same item; this hint uses syntax,
  not compiler name resolution.

<!-- /guidance -->

An existing `use std::sync::Arc as Shared;` gives `Shared::new(1)` instead.

- The check recognizes `crate::`, `::`, `std`, `core`, `alloc` and names
  from unconditional `extern crate` declarations.
- It skips `self::`, `super::`, imported names and paths where a local name
  or `use ...::*` could change the meaning.
- It also skips imports, macros, attributes and functions containing `cfg`
  or `cfg_attr` conditions.

See [MOD003 for C#] for `using` and namespace aliases.

[MOD003 for C#]: ../csharp/MOD003-full-namespace-qualification-in-code.md
