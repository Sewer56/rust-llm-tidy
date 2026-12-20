# TEST002 - test missing its summary comment

**Reminder** · Reports only on changed lines by default

<!-- guidance -->

Put `//` or `///` immediately above the attributes, without a blank line.

The check recognizes `TestMethod`, `Test`, `Fact` and `Theory`, with or
without the `Attribute` suffix.

Before:

```csharp
public class LoaderTests
{
    [Fact]
    public void Load_rejects_unknown_keys()
    {
        // Arrange
        var loader = new Loader();
        // Act
        var error = Record.Exception(() => loader.Load("unknown")); // <- bad key
        // Assert
        Assert.IsType<ArgumentException>(error); // <- rejected
    }
}
```

After:

```csharp
public class LoaderTests
{
    // An unknown setting must not silently fall back to the default.
    [Fact]
    public void Load_rejects_unknown_keys()
    {
        // Arrange
        var loader = new Loader();
        // Act
        var error = Record.Exception(() => loader.Load("unknown")); // <- bad key
        // Assert
        Assert.IsType<ArgumentException>(error); // <- rejected
    }
}
```

Why: Readers need to understand why this test matters without tracing its
body.

Suggestions:
- Explain the requirement, edge case, or regression the test protects against.
- Add context rather than restating the test name.
- Consider Arrange, Act, Assert: setup, action, then assertions, separated by
  comments.

<!-- /guidance -->

These tests use the [Loader example] and `global using Xunit;`.

[Loader example]: ../../../../../../docs/languages/lints/csharp.md#multiple-findings-at-once
