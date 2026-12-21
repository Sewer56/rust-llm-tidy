# DOC003 - vague `<exception>` tag

**Warning** · Reports on all lines by default

<!-- guidance -->

Name the exception type in the `cref` attribute of each `<exception>` tag.

Example (before):

```csharp
class Guard
{
    /// <summary>Checks a setting name.</summary>
    /// <param name="key">Name to check.</param>
    /// <exception>Unknown key.</exception>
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

Why: Callers need the type to catch the right exception.

Suggestions:
- Check which exceptions can reach the caller.
- Set `cref` to the exception type, such as `ArgumentException`.
- Explain when the code throws it.

<!-- /guidance -->

For a member that can throw, DOC003 warns only if it has at least one
`<exception>` tag and none has a nonblank `cref`.
See [throw detection limits].

[throw detection limits]: DOC002-missing-exception-tag.md#remarks
