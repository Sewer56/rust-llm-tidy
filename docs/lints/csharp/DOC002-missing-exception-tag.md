# DOC002 - missing `<exception>` tag

**Error** · Reports on all lines by default

Document exceptions that can escape a non-private method or constructor.

Before:

```csharp
public class Loader
{
    /// <summary>Loads a setting.</summary>
    /// <param name="key">Setting name.</param>
    /// <returns>"default" for "mode".</returns>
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

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC002 Loader.cs
Loader.cs:3: error[DOC002]: member that can throw is missing an `<exception>` doc tag.

Why: Readers need to understand possible failures and when they occur.

Suggestions:
- Trace its throws and calls.
- Document each exception that can escape with `<exception cref="Type">` and the specific condition that causes it.
- Do not invent exceptions or change behavior to satisfy this lint. (fn `Load`)
Error: found 1 error(s)
```

## Remarks

DOC002 and [DOC003] follow call chains through the nearest `.csproj` and
literal `ProjectReference` paths.

- Caught throws still count. Overloads and same-named types can match.
- External libraries and framework APIs are out of scope.
- The scan skips MSBuild variables, wildcards, build-time references,
  external source lists, missing projects and nested repositories.
- Only repository `.gitignore` rules apply, except for explicit file paths.

[DOC003]: DOC003-vague-exception-tag.md