# DOC004 - missing `<param>` tags

**Warning** · Reports on all lines by default

<!-- guidance -->

Document parameters on non-private methods, constructors and indexers.

Example (before):

```csharp
public class Loader
{
    /// <summary>Loads a setting.</summary>
    /// <returns>The value, or <see langword="null"/> if unset.</returns>
    public string? Load(string key) => Environment.GetEnvironmentVariable(key);
}
```

After:

```csharp
public class Loader
{
    /// <summary>Loads a setting.</summary>
    /// <param name="key">Environment variable name.</param>
    /// <returns>The value, or <see langword="null"/> if unset.</returns>
    public string? Load(string key) => Environment.GetEnvironmentVariable(key);
}
```

Why: A `string` could be a setting name, a file path or the value itself.

Suggestions:
- Add a `<param name="...">` tag for each parameter.
- Say what to pass and which values the code accepts.

<!-- /guidance -->
