# MOD003 - full namespace qualification in code

**Hint** · Reports on all lines by default

<!-- guidance -->

Try a `use` statement to shorten a long path.

Example (before):

```rust
fn f() { std::sync::Arc::new(1); }
```

After:

```rust
use std::sync::Arc;

fn f() { Arc::new(1); }
```

Why: Writing out the full path every time makes code harder to read.

Suggestions:
- Import the item or its parent module.
- Keep the full path if shortening it causes confusion or conflicts.

<!-- /guidance -->

The check looks at the spelling of the path, not how the compiler resolves it.
An existing `use std::sync::Arc as Shared;` gives `Shared::new(1)` instead.

- The check recognizes `crate::`, `::`, `std`, `core`, `alloc` and names
  from unconditional `extern crate` declarations.
- It skips `self::`, `super::`, imported names and paths where a local name
  or `use ...::*` could change the meaning.
- It also skips imports, macros, attributes and functions containing `cfg`
  or `cfg_attr` conditions.

See [MOD003 for C#] for `using` and namespace aliases.

[MOD003 for C#]: ../csharp/MOD003-full-namespace-qualification-in-code.md
