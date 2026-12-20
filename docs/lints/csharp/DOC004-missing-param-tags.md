# DOC004 - missing `<param>` tags

**Warning** · Reports on all lines by default

Document parameters on non-private methods, constructors and indexers.

Before:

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

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC004 Loader.cs
Loader.cs:3: warning[DOC004]: member with parameters is missing `<param>` doc tags.

Why: Readers need parameter roles and constraints to supply appropriate inputs.

Suggestions:
- Add a `<param name="...">` tag for each declared parameter, describing its role and any constraints supported by the existing contract. (fn `Load`)
```