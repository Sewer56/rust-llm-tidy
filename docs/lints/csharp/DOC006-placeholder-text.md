# DOC006 - placeholder text

**Warning** · Reports on all lines by default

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

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC006 Loader.cs
Loader.cs:3: warning[DOC006]: doc comment contains placeholder text (TODO/FIXME/TBD).

Why: Placeholders leave readers without an explanation of current behavior.

Suggestions:
- Replace the placeholder with an accurate description of the existing contract. (const `Timeout`)
```