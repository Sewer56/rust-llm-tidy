# DOC001 - missing documentation

**Error** · Reports on all lines by default

<!-- guidance -->

Use `///` on `public`, `internal` and `protected` declarations.

Before:

```csharp
public class Loader { }
```

After:

```csharp
/// <summary>Loads configured values from storage.</summary>
public class Loader { }
```

Why: Readers need its purpose and contract without tracing the implementation.

Suggestions:
- Add `/// <summary>` docs describing its purpose and supported contract.

<!-- /guidance -->

This covers classes, structs, interfaces, records, enums, delegates, methods,
properties, events, fields and constructors.

Private declarations and those without a visibility modifier don't trigger
DOC001.
