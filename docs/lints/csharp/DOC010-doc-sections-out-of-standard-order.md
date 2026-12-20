# DOC010 - doc sections out of standard order

**Error** · Reports on all lines by default

Keep the C# tags you need in this order.  
The check reports the first pair out of order and skips unknown tags.

- **Non-private C# declarations:** `inheritdoc`, `summary`, `typeparam`,
  `param`, `returns`, `value`, `exception`, `remarks`, `example`, `seealso`.

Only opening tags at the start of a doc line count toward the tag order.  
Here `<param>` belongs before `<exception>`.

Before:

```csharp
public class Store
{
    /// <summary>Saves a setting.</summary>
    /// <exception cref="System.ArgumentException">Null or empty setting.</exception>
    /// <param name="setting">Value to save.</param>
    public void Save(string setting)
    {
        if (string.IsNullOrEmpty(setting)) throw new System.ArgumentException();
        Value = setting;
    }

    public string Value { get; private set; } = "";
}
```

After:

```csharp
public class Store
{
    /// <summary>Saves a setting.</summary>
    /// <param name="setting">Value to save.</param>
    /// <exception cref="System.ArgumentException">Null or empty setting.</exception>
    public void Save(string setting)
    {
        if (string.IsNullOrEmpty(setting)) throw new System.ArgumentException();
        Value = setting;
    }

    public string Value { get; private set; } = "";
}
```

For Rust section order, see [DOC010 for Rust].

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC010 src/Store.cs
src/Store.cs:3: error[DOC010]: XML doc tags out of canonical order: found `<exception>` before `<param>`.

Why: A consistent tag order is easier for the reader to review.

Suggestions:
- Move the tags into canonical order: `inheritdoc`, `summary`, `typeparam`, `param`, `returns`, `value`, `exception`, `remarks`, `example`, `seealso`. (fn `Save`)
Error: found 1 error(s)
```

[DOC010 for Rust]: ../rust/DOC010-doc-sections-out-of-standard-order.md