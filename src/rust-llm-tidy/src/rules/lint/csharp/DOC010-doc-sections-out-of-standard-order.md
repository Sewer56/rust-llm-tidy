# DOC010 - doc sections out of standard order

**Error** · Reports on all lines by default

<!-- guidance -->

For non-private types and members, use only the tags you need, in this order:

`inheritdoc`, `summary`, `typeparam`, `param`, `returns`, `value`,
`exception`, `remarks`, `example`, `seealso`.

Example (before):

```csharp
class Store
{
    /// <summary>Looks up a setting.</summary>
    /// <returns>The value, or <see langword="null"/> if unset.</returns>
    /// <param name="key">Environment variable name.</param>
    public string? Load(string key) => Environment.GetEnvironmentVariable(key);
}
```

After:

```csharp
class Store
{
    /// <summary>Looks up a setting.</summary>
    /// <param name="key">Environment variable name.</param>
    /// <returns>The value, or <see langword="null"/> if unset.</returns>
    public string? Load(string key) => Environment.GetEnvironmentVariable(key);
}
```

Why: It's easier to find a detail when it's always in the same place.

Suggestions:
- Move each tag with its text.

<!-- /guidance -->

The check reports the first pair out of order.
It only counts known opening tags at the start of a doc line.

For Rust section order, see [DOC010 for Rust].

[DOC010 for Rust]: ../rust/DOC010-doc-sections-out-of-standard-order.md
