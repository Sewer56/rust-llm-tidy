# TEST001 - non-behavioral test name

**Warning** · Reports on all lines by default

<!-- guidance -->

Replace names like `test`, `test_load`, `case_load` and `Test1` with the
expected behavior.
The name check ignores case.

The check recognizes `TestMethod`, `Test`, `Fact` and `Theory`, with or
without the `Attribute` suffix.

Before:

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

Why: Behavioral names help readers understand a test's claim without opening
its body.

Suggestions:
- Rename it to describe the subject and expected behavior, adding a condition
  only when it matters.
- Use `subject_should_expectation[_when_condition]` in the project's casing
  style.

<!-- /guidance -->

These tests use the [Loader example] and `global using Xunit;`.

[Loader example]: ../../../../../../docs/languages/lints/csharp.md#multiple-findings-at-once
