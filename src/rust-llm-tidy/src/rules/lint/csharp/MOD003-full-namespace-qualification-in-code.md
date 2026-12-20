# MOD003 - full namespace qualification in code

**Hint** · Reports on all lines by default

<!-- guidance -->

Use an import or alias when it keeps the reference clear.
Verify that the shorter path still resolves to the same symbol.

Before:

```csharp
class C { System.Text.StringBuilder Create() => new(); }
```

After:

```csharp
using System.Text;

class C { StringBuilder Create() => new(); }
```

For types, the hint suggests importing the parent namespace.
For expressions, it keeps possible type and property names:

```csharp
using System.Threading.Tasks;
using Log = System.Console;

// System.Threading.Tasks.Task.Delay(1)
await Task.Delay(1);

// System.Console.WriteLine("Ready")
Log.WriteLine("Ready");
```

Why: Readers can find the item name faster without a long namespace prefix.

Suggestions:
- Only add a `using` directive if its target is a namespace.
- Retain namespace or type context when needed; use a type alias if the
  proposed import targets a containing type, not a namespace.
- Keep the full path if shortening would reduce clarity or create a name
  conflict.
- Verify the shorter path resolves to the same symbol; this hint uses syntax,
  not compiler name resolution.

<!-- /guidance -->

## Detection details

- The check recognizes `global::`, `System` and `Microsoft` unless a local
  name makes the path unclear.
- Paths starting with `global::` only reuse imports starting with `global::`,
  such as `using global::Vendor.Net;` for `global::Vendor.Net.Client`.
- If the parent is a type, use a type alias or keep the full path.
- The check skips imports, attributes, names it can't identify, paths with
  generic arguments and methods containing `#if`.

For Rust paths, see [MOD003 for Rust].

[MOD003 for Rust]: ../rust/MOD003-full-namespace-qualification-in-code.md
