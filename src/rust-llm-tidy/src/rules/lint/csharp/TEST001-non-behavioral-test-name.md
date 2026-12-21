# TEST001 - non-behavioral test name

**Warning** · Reports on all lines by default

<!-- guidance -->

Name the test after the behavior you expect.
Avoid names like `test`, `test_*`, `case_*` and `test1`.

Example (before):

```csharp
public class LoaderTests
{
    [Fact]
    public void Test1()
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

Why: A failure like `Test1` tells you nothing about what broke.

Suggestions:
- Name what you test and what should happen.
- Add the condition if it matters, like `unknown_keys`.
- Follow the project's naming style.

<!-- /guidance -->

The check ignores case.

It recognizes `TestMethod`, `Test`, `Fact` and `Theory`, with or without
the `Attribute` suffix.

These tests use the [Loader example] and `global using Xunit;`.

[Loader example]: ../../../../../../docs/languages/lints/csharp.md#multiple-findings-at-once
