# DOC011 - missing returns tag

**Warning** · Reports on all lines by default  
**Reminder** for `bool` · Reports only on changed lines by default

Use `<returns>` for non-private methods that return a value.

Before:

```csharp
public interface IViewport
{
    /// <summary>Measures the viewport.</summary>
    int Width();
}
```

After:

```csharp
public interface IViewport
{
    /// <summary>Measures the viewport.</summary>
    /// <returns>The width in CSS pixels.</returns>
    int Width();
}
```

Without a visibility modifier, interface methods count only if they have
no body.  
The check skips `void`, constructors, properties and operators.

For Rust `# Returns` docs, see [DOC011 for Rust].

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC011 Loader.cs
Loader.cs:3: warning[DOC011]: Method returns a value but has no `<returns>` tag.

Why: Readers need to understand what the returned value represents, not just its type.

Suggestions:
- Add a `<returns>` tag explaining what the value represents and any special cases callers need to handle.
- Describe only existing behavior. Do not invent guarantees or change the implementation to satisfy this lint. (fn `Width`)
```

[DOC011 for Rust]: ../rust/DOC011-missing-returns-section-or-returns-tag.md