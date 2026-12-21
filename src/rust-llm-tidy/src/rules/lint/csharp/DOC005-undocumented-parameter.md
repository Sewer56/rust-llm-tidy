# DOC005 - undocumented parameter

**Warning** · Reports on all lines by default

<!-- guidance -->

Check each `<param>` tag against the parameter names in the code.

Example (before):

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

Why: A name like `width` doesn't say whether it's a minimum or a maximum.

Suggestions:
- Add a `<param name="...">` tag for each missing name.
- Explain what it controls and give any units or limits.

<!-- /guidance -->

If there are no tags at all, see [DOC004].

[DOC004]: DOC004-missing-param-tags.md
