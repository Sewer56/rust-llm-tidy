# DOC006 - placeholder text

**Warning** · Reports on all lines by default

<!-- guidance -->

Replace `TODO`, `FIXME` and `TBD` in docs with the missing information.

Example (before):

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

Why: A `TODO` doesn't tell readers how the code works.

Suggestions:
- Check the code before describing what it does.
- Include any units, defaults or limits that matter to callers.

<!-- /guidance -->
