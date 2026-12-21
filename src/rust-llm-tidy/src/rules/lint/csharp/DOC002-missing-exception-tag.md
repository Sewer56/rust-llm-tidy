# DOC002 - missing `<exception>` tag

**Error** · Reports on all lines by default

<!-- guidance -->

List the exceptions callers can get from a non-private method or constructor.

Example (before):

```csharp
class Guard
{
    /// <summary>Checks a setting name.</summary>
    /// <param name="key">Name to check.</param>
    public void Check(string key)
    {
        if (key != "mode") throw new ArgumentException("Unknown key");
    }
}
```

After:

```csharp
class Guard
{
    /// <summary>Checks a setting name.</summary>
    /// <param name="key">Name to check.</param>
    /// <exception cref="ArgumentException">The key isn't "mode".</exception>
    public void Check(string key)
    {
        if (key != "mode") throw new ArgumentException("Unknown key");
    }
}
```

Why: Callers need to know which exceptions to catch and when.

Suggestions:
- Check the `throw` statements and any methods this code calls.
- Document only exceptions that reach the caller.
- Use `<exception cref="Type">` to name each one and say what causes it.

<!-- /guidance -->

## Remarks

DOC002 and [DOC003] follow call chains through the nearest `.csproj` and
literal `ProjectReference` paths.

- Caught throws still count. Overloads and same-named types can match.
- External libraries and framework APIs are out of scope.
- The scan skips MSBuild variables, wildcards, build-time references,
  external source lists, missing projects and nested repositories.
- Only repository `.gitignore` rules apply, except for explicit file paths.

[DOC003]: DOC003-vague-exception-tag.md
