# DOC006 - placeholder text

**Warning** · Reports on all lines by default

<!-- guidance -->

Replace `TODO`, `FIXME` and `TBD` with the missing detail, even in private
members' docs.

Before:

```csharp
public class Loader
{
    /// <summary>TODO: document the default.</summary>
    private const int Timeout = 30;
}
```

After:

```csharp
public class Loader
{
    /// <summary>Default timeout in seconds.</summary>
    private const int Timeout = 30;
}
```

Why: Placeholders leave readers without an explanation of current behavior.

Suggestions:
- Replace the placeholder with an accurate description of the existing
  contract.

<!-- /guidance -->
