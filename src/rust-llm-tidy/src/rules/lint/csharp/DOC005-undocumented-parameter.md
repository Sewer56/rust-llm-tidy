# DOC005 - undocumented parameter

**Warning** · Reports on all lines by default

<!-- guidance -->

Add a `<param>` tag for each missing parameter.

Before:

```csharp
public class Loader
{
    /// <summary>Renders a key.</summary>
    /// <param name="key">Key to display.</param>
    /// <returns>The padded key.</returns>
    public string Render(string key, int width) => key.PadRight(width);
}
```

After:

```csharp
public class Loader
{
    /// <summary>Renders a key.</summary>
    /// <param name="key">Key to display.</param>
    /// <param name="width">Minimum output width.</param>
    /// <returns>The padded key.</returns>
    public string Render(string key, int width) => key.PadRight(width);
}
```

Why: Omitted parameters leave readers guessing how to supply those inputs.

Suggestions:
- Add a `<param name="...">` tag for each listed parameter, describing its
  role and any constraints supported by the existing contract.

<!-- /guidance -->

If there are no tags at all, see [DOC004].

[DOC004]: DOC004-missing-param-tags.md
