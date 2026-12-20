# DOC005 - undocumented parameter

**Warning** · Reports on all lines by default

Add a `<param>` tag for each missing parameter.  
If there are no tags at all, see [DOC004].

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

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC005 Loader.cs
Loader.cs:3: warning[DOC005]: parameter(s) not documented in `<param>` tags: `width`.

Why: Omitted parameters leave readers guessing how to supply those inputs.

Suggestions:
- Add a `<param name="...">` tag for each listed parameter, describing its role and any constraints supported by the existing contract. (fn `Render`)
```

[DOC004]: DOC004-missing-param-tags.md