# TEST001 - non-behavioral test name

**Warning** · Reports on all lines by default

Replace names like `test`, `test_load`, `case_load` and `Test1` with the
expected behavior.  
The name check ignores case.

The check recognizes `TestMethod`, `Test`, `Fact` and `Theory`, with or
without the `Attribute` suffix.

These tests use the [Loader example] and `global using Xunit;`.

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

## CLI output

```text
$ rust-llm-tidy --no-config --include TEST001 Loader.cs
Loader.cs:3: warning[TEST001]: test method `Test1` uses a discouraged naming pattern.

Why: Behavioral names help readers understand a test's claim without opening its body.

Suggestions:
- Rename it to describe the subject and expected behavior, adding a condition only when it matters.
- Use `subject_should_expectation[_when_condition]` in the project's casing style. (fn `Test1`)
```

[Loader example]: ../../languages/lints/csharp.md#multiple-findings-at-once