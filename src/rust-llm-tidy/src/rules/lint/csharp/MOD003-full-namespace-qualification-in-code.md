# MOD003 - full namespace qualification in code

**Hint** · Reports on all lines by default

<!-- guidance -->

Try a `using` directive or an alias to shorten a long name.

Example (before):

```csharp
class C { System.Text.StringBuilder Create() => new(); }
```

After:

```csharp
using System.Text;

class C { StringBuilder Create() => new(); }
```

Why: Writing out the full name every time makes code harder to read.

Suggestions:
- Import the namespace or use a type alias.
- Keep the full name if shortening it causes confusion or conflicts.

<!-- /guidance -->

## Detection details

The check looks at the spelling of the path, not how the compiler resolves it.

- The check recognizes `global::`, `System` and `Microsoft` unless a local
  name makes the path unclear.
- Paths starting with `global::` only reuse imports starting with `global::`,
  such as `using global::Vendor.Net;` for `global::Vendor.Net.Client`.
- If the parent is a type, use a type alias or keep the full path.
- The check skips imports, attributes, names it can't identify, paths with
  generic arguments and methods containing `#if`.

For Rust paths, see [MOD003 for Rust].

[MOD003 for Rust]: ../rust/MOD003-full-namespace-qualification-in-code.md
