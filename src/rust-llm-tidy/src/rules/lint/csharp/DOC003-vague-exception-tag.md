# DOC003 - vague `<exception>` tag

**Warning** · Reports on all lines by default

<!-- guidance -->

The check warns if every `<exception>` tag omits `cref` or leaves it blank.

Before:

```csharp
public class Loader
{
    /// <summary>Loads a setting.</summary>
    /// <param name="key">Setting name.</param>
    /// <returns>"default" for "mode".</returns>
    /// <exception>Unknown key.</exception>
    public string Load(string key)
    {
        if (key != "mode") throw new ArgumentException("Unknown key");
        return "default";
    }
}
```

After:

```csharp
public class Loader
{
    /// <summary>Loads a setting.</summary>
    /// <param name="key">Setting name.</param>
    /// <returns>"default" for "mode".</returns>
    /// <exception cref="ArgumentException">Unknown key.</exception>
    public string Load(string key)
    {
        if (key != "mode") throw new ArgumentException("Unknown key");
        return "default";
    }
}
```

Why: Concrete exception types help readers connect failure conditions to
handling code.

Suggestions:
- Verify the member and its calls.
- Set each `cref` to the actual exception type that can escape.
- Describe the specific condition that causes each exception.
- Do not invent exceptions or change behavior to satisfy this lint.

<!-- /guidance -->

See [throw detection limits].

[throw detection limits]: DOC002-missing-exception-tag.md#remarks
