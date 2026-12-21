# DOC011 - missing returns tag

**Warning** · Reports on all lines by default
**Reminder** for `bool` · Reports only on changed lines by default

<!-- guidance -->

Use `<returns>` for non-private methods that return a value.

```diff
 public interface IViewport
 {
     /// <summary>Measures the viewport.</summary>
+    /// <returns>The width in CSS pixels.</returns>
     int Width();
 }
```

You can omit `<returns>` when the body has one line of code or one
top-level statement or expression.
This whole `=>` body is one expression:

```csharp
/// <summary>Checks whether the index is in range.</summary>
public bool HasIndex(int i) =>
    i >= 0 && i < names.Length;
```

Why: An `int` doesn't tell callers whether a width is in pixels or inches.

Suggestions:
- Describe the value and its units, if any.
- Explain special cases, like when a lookup returns `null`.
- For `bool`, explain `true` and `false` if either outcome is unclear.

<!-- /guidance -->

Without a visibility modifier, interface methods count only if they have
no body.
The check skips `void`, constructors, properties and operators.

For Rust `# Returns` docs, see [DOC011 for Rust].

[DOC011 for Rust]: ../rust/DOC011-missing-returns-section-or-returns-tag.md
