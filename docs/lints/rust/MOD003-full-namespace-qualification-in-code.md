# MOD003 - full namespace qualification in code

**Hint** · Reports on all lines by default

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

An existing `use std::sync::Arc as Shared;` gives `Shared::new(1)` instead.

- The check recognizes `crate::`, `::`, `std`, `core`, `alloc` and names
  from unconditional `extern crate` declarations.
- It skips `self::`, `super::`, imported names and paths where a local name
  or `use ...::*` could change the meaning.
- It also skips imports, macros, attributes and functions containing `cfg`
  or `cfg_attr` conditions.

See [MOD003 for C#] for `using` and namespace aliases.

## CLI output

```text
$ rust-llm-tidy --no-config --include MOD003 example.rs
example.rs:1: hint[MOD003]: path `std::sync::Arc::new` includes the full namespace.
Why: full namespace prefixes give readers longer lines to scan before reaching the item name, making code harder to understand.
Suggestions:
- If clear at the call site, add `use std::sync::Arc;` at module scope and use `Arc::new`.
- Import a parent module if the bare name loses context: for example, import `std::process` and use `process::id()`, not `id()`.
- Keep the full path if shortening would reduce clarity or create a name conflict.
- Verify the shorter path resolves to the same item; this hint uses syntax, not compiler name resolution. (fn `f`)
```

If the file already imports `Arc`:

```text
$ rust-llm-tidy --no-config --include MOD003 example.rs
example.rs:3: hint[MOD003]: path `std::sync::Arc::new` includes the full namespace.
Why: full namespace prefixes give readers longer lines to scan before reaching the item name, making code harder to understand.
Suggestions:
- If clear at the call site, use `Arc::new`; `Arc` is already imported.
- Import a parent module if the bare name loses context: for example, import `std::process` and use `process::id()`, not `id()`.
- Keep the full path if shortening would reduce clarity or create a name conflict.
- Verify the shorter path resolves to the same item; this hint uses syntax, not compiler name resolution. (fn `f`)
```

[MOD003 for C#]: ../csharp/MOD003-full-namespace-qualification-in-code.md