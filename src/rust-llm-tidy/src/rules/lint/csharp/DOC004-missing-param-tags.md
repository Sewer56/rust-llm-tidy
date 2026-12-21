# DOC004 - missing `<param>` tags

**Warning** · Reports on all lines by default

<!-- guidance -->

Use `<param>` to tell callers what to pass to non-private methods,
constructors and indexers.

```diff
 /// <summary>Loads a setting.</summary>
+/// <param name="key">The setting name without the APP_ prefix.</param>
 /// <returns>The value, or <see langword="null"/> if unset.</returns>
 public string? Load(string key)
 {
     string name = "APP_" + key;
     return Environment.GetEnvironmentVariable(name);
 }
```

You can omit `<param>` tags when the body has one line of code or one
top-level statement or expression.
For an indexer, every accessor must qualify.
Both accessors are simple. A summary is enough:

```csharp
/// <summary>Gets or replaces the name at a zero-based index.</summary>
public string this[int i]
{
    get { return names[i]; }
    set => names[i] = value;
}
```

Why: Passing `APP_PORT` would make `Load` look up `APP_APP_PORT`.

Suggestions:
- Add a `<param name="...">` tag for each parameter.
- Say what to pass and which values the code accepts.

<!-- /guidance -->
