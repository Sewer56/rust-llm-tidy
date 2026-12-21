# DOC001 - missing documentation

**Error** · Reports on all lines by default

<!-- guidance -->

Document `public`, `internal` and `protected` types and members.

Example (before):

```csharp
class Clock
{
    public static DateTime Now => DateTime.UtcNow;
}
```

After:

```csharp
class Clock
{
    /// <summary>Gets the current time in UTC.</summary>
    public static DateTime Now => DateTime.UtcNow;
}
```

Why: Callers shouldn't have to read the code to know what it does.

Suggestions:
- Add a `/// <summary>` that says what the type or member does.
- Mention any limits callers need to know.

<!-- /guidance -->

This covers classes, structs, interfaces, records, enums, delegates, methods,
properties, events, fields and constructors.

Private declarations and those without a visibility modifier don't trigger
DOC001.
