# TEST002 - test missing its summary comment

**Reminder** · Reports only on changed lines by default

<!-- guidance -->

Put `//` or `///` directly above the test attributes, with no blank line.

Example (before):

```csharp
public class LoaderTests
{
    [Fact]
    public void Load_should_reject_unknown_keys()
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
    public void Load_should_reject_unknown_keys()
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

Why: The test name says what happens, but may not say why it matters.

Suggestions:
- Explain the requirement or the bug this test guards against.
- Skip details the name already covers.
- For longer tests, use comments to label the steps: Arrange, Act, Assert.

<!-- /guidance -->

The check recognizes `TestMethod`, `Test`, `Fact` and `Theory`, with or
without the `Attribute` suffix.

These tests use the [Loader example] and `global using Xunit;`.

[Loader example]: ../../../../../../docs/languages/lints/csharp.md#multiple-findings-at-once
