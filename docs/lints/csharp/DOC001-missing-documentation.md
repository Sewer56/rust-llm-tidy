# DOC001 - missing documentation

**Error** · Reports on all lines by default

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

This covers classes, structs, interfaces, records, enums, delegates, methods,
properties, events, fields and constructors.  
Private declarations and those without a visibility modifier don't trigger
DOC001.

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC001 Loader.cs
Loader.cs:1: error[DOC001]: non-private item is missing a doc comment.

Why: Readers need its purpose and contract without tracing the implementation.

Suggestions:
- Add `/// <summary>` docs describing its purpose and supported contract. (class `Loader`)
Error: found 1 error(s)
```