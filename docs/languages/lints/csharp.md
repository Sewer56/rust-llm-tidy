# Lints for C#

Check XML documentation, tests and namespace usage in C# files.

```bash
rust-llm-tidy --checks-only --all-lines Loader.cs
```

The C# checks skip declarations and XML docs in files with parse errors.  
See [reporting scope] for changed lines and [all codes] for severity levels.

## Codes

| Code      | Severity           | What to check                                |
| --------- | ------------------ | -------------------------------------------- |
| [DOC001]  | Error              | Missing `///` documentation                  |
| [DOC002]  | Error              | Missing `<exception>` tag                    |
| [DOC003]  | Warning            | No exception tag names a type in `cref`      |
| [DOC004]  | Warning            | Missing `<param>` tags                       |
| [DOC005]  | Warning            | A parameter missing from the tags            |
| [DOC006]  | Warning            | Placeholder text in docs                     |
| [DOC010]  | Error              | XML tags out of order                        |
| [DOC011]  | Warning / Reminder | Missing `<returns>` (`bool` only reminds)    |
| [TEST001] | Warning            | Test name that doesn't describe behavior     |
| [TEST002] | Reminder           | Missing test summary above the attributes    |
| [MOD003]  | Hint               | Full namespace where a shorter path may work |
| [MOD004]  | Hint               | Namespace with one caller                    |
| [SYM]     | Configurable       | Text or symbol match (default: reminder)     |

For readability checks, see [XML doc text].

## Examples

The examples use the default .NET console project imports.  
For each pair, run the CLI command on **Before** to see the finding.

### Multiple findings at once

This class lacks a summary.  
The method needs parameter, return and exception docs.

Before:

```csharp
public class Loader
{
    /// <summary>Loads a setting.</summary>
    public string Load(string key)
    {
        if (key != "mode") throw new ArgumentException("Unknown key");
        return "default";
    }
}
```

After:

```csharp
/// <summary>Loads default settings.</summary>
public class Loader
{
    /// <summary>Loads a setting.</summary>
    /// <param name="key">Setting name.</param>
    /// <returns>"default" for "mode".</returns>
    /// <exception cref="ArgumentException">Unknown key.</exception>
    public string Load(string key)
    {
        if (key != "mode") throw new ArgumentException("Unknown key");
        return "default";
    }
}
```

The method findings point to the first `///` line above `Load`.  
Keep tags in [DOC010] order, with `<returns>` before `<exception>`.

#### CLI output

```text
$ rust-llm-tidy --no-config --include DOC001 --include DOC002 --include DOC004 --include DOC011 Loader.cs
Loader.cs:1: error[DOC001]: non-private item is missing a doc comment.

Why: Readers need its purpose and contract without tracing the implementation.

Suggestions:
- Add `/// <summary>` docs describing its purpose and supported contract. (class `Loader`)
Loader.cs:3: error[DOC002]: member that can throw is missing an `<exception>` doc tag.

Why: Readers need to understand possible failures and when they occur.

Suggestions:
- Trace its throws and calls.
- Document each exception that can escape with `<exception cref="Type">` and the specific condition that causes it.
- Do not invent exceptions or change behavior to satisfy this lint. (fn `Load`)
Loader.cs:3: warning[DOC004]: member with parameters is missing `<param>` doc tags.

Why: Readers need parameter roles and constraints to supply appropriate inputs.

Suggestions:
- Add a `<param name="...">` tag for each declared parameter, describing its role and any constraints supported by the existing contract. (fn `Load`)
Loader.cs:3: warning[DOC011]: Method returns a value but has no `<returns>` tag.

Why: Readers need to understand what the returned value represents, not just its type.

Suggestions:
- Add a `<returns>` tag explaining what the value represents and any special cases callers need to handle.
- Describe only existing behavior. Do not invent guarantees or change the implementation to satisfy this lint. (fn `Load`)
Error: found 2 error(s)
```

### DOC001 - missing documentation

Use `///` on `public`, `internal` and `protected` declarations.

Before:

```csharp
public class Loader { }
```

After:

```csharp
/// <summary>Loads configured values from storage.</summary>
public class Loader { }
```

This covers classes, structs, interfaces, records, enums, delegates, methods,
properties, events, fields and constructors.  
Private declarations and those without a visibility modifier don't trigger
DOC001.

#### DOC001 CLI output

```text
$ rust-llm-tidy --no-config --include DOC001 Loader.cs
Loader.cs:1: error[DOC001]: non-private item is missing a doc comment.

Why: Readers need its purpose and contract without tracing the implementation.

Suggestions:
- Add `/// <summary>` docs describing its purpose and supported contract. (class `Loader`)
Error: found 1 error(s)
```

### DOC002 - missing `<exception>` tag

Document exceptions that can escape a non-private method or constructor.

Before:

```csharp
public class Loader
{
    /// <summary>Loads a setting.</summary>
    /// <param name="key">Setting name.</param>
    /// <returns>"default" for "mode".</returns>
    public string Load(string key)
    {
        if (key != "mode") throw new ArgumentException("Unknown key");
        return "default";
    }
}
```

After:

```csharp
public class Loader
{
    /// <summary>Loads a setting.</summary>
    /// <param name="key">Setting name.</param>
    /// <returns>"default" for "mode".</returns>
    /// <exception cref="ArgumentException">Unknown key.</exception>
    public string Load(string key)
    {
        if (key != "mode") throw new ArgumentException("Unknown key");
        return "default";
    }
}
```

#### DOC002 CLI output

```text
$ rust-llm-tidy --no-config --include DOC002 Loader.cs
Loader.cs:3: error[DOC002]: member that can throw is missing an `<exception>` doc tag.

Why: Readers need to understand possible failures and when they occur.

Suggestions:
- Trace its throws and calls.
- Document each exception that can escape with `<exception cref="Type">` and the specific condition that causes it.
- Do not invent exceptions or change behavior to satisfy this lint. (fn `Load`)
Error: found 1 error(s)
```

#### Remarks

DOC002 and [DOC003] follow call chains through the nearest `.csproj` and
literal `ProjectReference` paths.

- Caught throws still count. Overloads and same-named types can match.
- External libraries and framework APIs are out of scope.
- The scan skips MSBuild variables, wildcards, build-time references,
  external source lists, missing projects and nested repositories.
- Only repository `.gitignore` rules apply, except for explicit file paths.

### DOC003 - vague `<exception>` tag

DOC003 warns if every `<exception>` tag omits `cref` or leaves it blank.  
See [throw detection limits].

Before:

```csharp
public class Loader
{
    /// <summary>Loads a setting.</summary>
    /// <param name="key">Setting name.</param>
    /// <returns>"default" for "mode".</returns>
    /// <exception>Unknown key.</exception>
    public string Load(string key)
    {
        if (key != "mode") throw new ArgumentException("Unknown key");
        return "default";
    }
}
```

After:

```csharp
public class Loader
{
    /// <summary>Loads a setting.</summary>
    /// <param name="key">Setting name.</param>
    /// <returns>"default" for "mode".</returns>
    /// <exception cref="ArgumentException">Unknown key.</exception>
    public string Load(string key)
    {
        if (key != "mode") throw new ArgumentException("Unknown key");
        return "default";
    }
}
```

#### DOC003 CLI output

```text
$ rust-llm-tidy --no-config --include DOC003 Loader.cs
Loader.cs:3: warning[DOC003]: `<exception>` doc tags name no concrete exception type (`cref`).

Why: Concrete exception types help readers connect failure conditions to handling code.

Suggestions:
- Verify the member and its calls.
- Set each `cref` to the actual exception type that can escape.
- Describe the specific condition that causes each exception.
- Do not invent exceptions or change behavior to satisfy this lint. (fn `Load`)
```

### DOC004 - missing `<param>` tags

Document parameters on non-private methods, constructors and indexers.

Before:

```csharp
public class Loader
{
    /// <summary>Loads a setting.</summary>
    /// <returns>The value, or <see langword="null"/> if unset.</returns>
    public string? Load(string key) => Environment.GetEnvironmentVariable(key);
}
```

After:

```csharp
public class Loader
{
    /// <summary>Loads a setting.</summary>
    /// <param name="key">Environment variable name.</param>
    /// <returns>The value, or <see langword="null"/> if unset.</returns>
    public string? Load(string key) => Environment.GetEnvironmentVariable(key);
}
```

#### DOC004 CLI output

```text
$ rust-llm-tidy --no-config --include DOC004 Loader.cs
Loader.cs:3: warning[DOC004]: member with parameters is missing `<param>` doc tags.

Why: Readers need parameter roles and constraints to supply appropriate inputs.

Suggestions:
- Add a `<param name="...">` tag for each declared parameter, describing its role and any constraints supported by the existing contract. (fn `Load`)
```

### DOC005 - undocumented parameter

Add a `<param>` tag for each missing parameter.  
If there are no tags at all, see [DOC004].

Before:

```csharp
public class Loader
{
    /// <summary>Renders a key.</summary>
    /// <param name="key">Key to display.</param>
    /// <returns>The padded key.</returns>
    public string Render(string key, int width) => key.PadRight(width);
}
```

After:

```csharp
public class Loader
{
    /// <summary>Renders a key.</summary>
    /// <param name="key">Key to display.</param>
    /// <param name="width">Minimum output width.</param>
    /// <returns>The padded key.</returns>
    public string Render(string key, int width) => key.PadRight(width);
}
```

#### DOC005 CLI output

```text
$ rust-llm-tidy --no-config --include DOC005 Loader.cs
Loader.cs:3: warning[DOC005]: parameter(s) not documented in `<param>` tags: `width`.

Why: Omitted parameters leave readers guessing how to supply those inputs.

Suggestions:
- Add a `<param name="...">` tag for each listed parameter, describing its role and any constraints supported by the existing contract. (fn `Render`)
```

### DOC006 - placeholder text

Replace `TODO`, `FIXME` and `TBD` with the missing detail, even in private
members' docs.

Before:

```csharp
public class Loader
{
    /// <summary>TODO: document the default.</summary>
    private const int Timeout = 30;
}
```

After:

```csharp
public class Loader
{
    /// <summary>Default timeout in seconds.</summary>
    private const int Timeout = 30;
}
```

#### DOC006 CLI output

```text
$ rust-llm-tidy --no-config --include DOC006 Loader.cs
Loader.cs:3: warning[DOC006]: doc comment contains placeholder text (TODO/FIXME/TBD).

Why: Placeholders leave readers without an explanation of current behavior.

Suggestions:
- Replace the placeholder with an accurate description of the existing contract. (const `Timeout`)
```

### DOC011 - missing returns tag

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

#### DOC011 CLI output

```text
$ rust-llm-tidy --no-config --include DOC011 Loader.cs
Loader.cs:3: warning[DOC011]: Method returns a value but has no `<returns>` tag.

Why: Readers need to understand what the returned value represents, not just its type.

Suggestions:
- Add a `<returns>` tag explaining what the value represents and any special cases callers need to handle.
- Describe only existing behavior. Do not invent guarantees or change the implementation to satisfy this lint. (fn `Width`)
```

## XML doc text

[Text lints] check the text in `///` comments.

- Tags and attributes don't count toward length limits.
- Each XML tag starts a new paragraph.
- The checks skip the contents of `<code>` and `<example>`.
- [TEXT009] also checks ordinary line, trailing and block comments.

## Tests

Both checks recognize `TestMethod`, `Test`, `Fact` and `Theory`, with or
without the `Attribute` suffix.

These tests use the [Loader example] and `global using Xunit;`.

### TEST001 - non-behavioral test name

Replace names like `test`, `test_load`, `case_load` and `Test1` with the
expected behavior.  
The name check ignores case.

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

#### TEST001 CLI output

```text
$ rust-llm-tidy --no-config --include TEST001 Loader.cs
Loader.cs:3: warning[TEST001]: test method `Test1` uses a discouraged naming pattern.

Why: Behavioral names help readers understand a test's claim without opening its body.

Suggestions:
- Rename it to describe the subject and expected behavior, adding a condition only when it matters.
- Use `subject_should_expectation[_when_condition]` in the project's casing style. (fn `Test1`)
```

### TEST002 - test missing its summary comment

Put `//` or `///` immediately above the attributes, without a blank line.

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

#### TEST002 CLI output

```text
$ rust-llm-tidy --no-config --all-lines --include TEST002 Loader.cs
Loader.cs:3: reminder[TEST002]: test method `Load_rejects_unknown_keys` is missing a short explanatory comment above its attributes.

Why: Readers need to understand why this test matters without tracing its body.

Suggestions:
- Explain the requirement, edge case, or regression the test protects against.
- Add context rather than restating the test name.
- Consider Arrange–Act–Assert: setup, action, then assertions, separated by comments. (fn `Load_rejects_unknown_keys`)
```

## Namespaces

### MOD003 - full namespace qualification in code

Use an import or alias when it keeps the reference clear.  
Verify that the shorter path still resolves to the same symbol.

Before:

```csharp
class C { System.Text.StringBuilder Create() => new(); }
```

After:

```csharp
using System.Text;

class C { StringBuilder Create() => new(); }
```

For types, the hint suggests importing the parent namespace.  
For expressions, it keeps possible type and property names:

```csharp
using System.Threading.Tasks;
using Log = System.Console;

// System.Threading.Tasks.Task.Delay(1)
await Task.Delay(1);

// System.Console.WriteLine("Ready")
Log.WriteLine("Ready");
```

- The check recognizes `global::`, `System` and `Microsoft` unless a local
  name makes the path unclear.
- Paths starting with `global::` only reuse imports starting with `global::`,
  such as `using global::Vendor.Net;` for `global::Vendor.Net.Client`.
- If the parent is a type, use a type alias or keep the full path.
- The check skips imports, attributes, names it can't identify, paths with
  generic arguments and methods containing `#if`.

#### MOD003 CLI output

```text
$ rust-llm-tidy --no-config --include MOD003 example.cs
example.cs:1: hint[MOD003]: path `System.Text.StringBuilder` includes the full namespace.
Why: full namespace prefixes give readers longer lines to scan before reaching the item name, making code harder to understand.
Suggestions:
- If `System.Text` is a namespace and the result is clear, add `using System.Text;` at namespace or file scope and use `StringBuilder`.
- Retain namespace or type context when needed; use a type alias if the proposed import targets a containing type, not a namespace.
- Keep the full path if shortening would reduce clarity or create a name conflict.
- Verify the shorter path resolves to the same symbol; this hint uses syntax, not compiler name resolution. (fn `Create`)
```

### MOD004 - sole-caller namespace placement

If only `App.Web` uses `App.Storage`, consider `App.Web.Storage`.  
Calls from `App.Web.Pages` count toward `App.Web`, regardless of folders.

See [MOD004 project limits] before moving a namespace.

```csharp
namespace App.Web
{
    using App.Storage;

    class Site { Store store; }
}
```

#### MOD004 CLI output

```text
$ rust-llm-tidy --no-config --include MOD004 Caller.cs
Caller.cs:5: hint[MOD004]: namespace `App.Storage` is referenced only by `App.Web` (1 reference).
Why:
- Nesting code under its caller makes call flow easier to follow.
Suggestions:
- Consider nesting `App.Storage` as `App.Web.Storage`, with folders to match.
Update references; preserve behavior and public APIs.
- Keep the current layout if it better supports reuse or readability. (namespace `Storage`)
```

## SYM - symbol rules

Use [symbol rules] to flag calls or skip checks on specific methods.  
See [array matching] and [built-in symbols] for C# allocation checks.

```csharp
class C { byte[] buf = new byte[8]; }
```

### SYM CLI output

```text
$ rust-llm-tidy --no-config --all-lines --include SYM Loader.cs
Loader.cs:1: reminder[SYM]: PERF002: array initialization reminder: Regular array allocation zero-initializes elements.
Why: Zero initialization may be redundant if every element is overwritten.
Suggestions:
- Consider GC.AllocateUninitializedArray<T>(length) only when the runtime supports it and every element is initialized before any read.
- Keep regular allocation when zero values are needed. The API may still zero arrays containing references; no performance gain is guaranteed.
- Arrays with initializers are not a straightforward replacement. (array creation `new[]`)
```

## Library access

Call `tidy_source` with the `cs` extension for a single buffer.  
Use `run` for checks that need project references.

[reporting scope]: ../../lints.md#reporting-scope
[all codes]: ../../lints.md#codes
[DOC001]: #doc001---missing-documentation
[DOC002]: #doc002---missing-exception-tag
[DOC003]: #doc003---vague-exception-tag
[DOC004]: #doc004---missing-param-tags
[DOC005]: #doc005---undocumented-parameter
[DOC006]: #doc006---placeholder-text
[DOC010]: ../../lints.md#doc010-in-c
[DOC011]: #doc011---missing-returns-tag
[TEST001]: #test001---non-behavioral-test-name
[TEST002]: #test002---test-missing-its-summary-comment
[MOD003]: #mod003---full-namespace-qualification-in-code
[MOD004]: #mod004---sole-caller-namespace-placement
[SYM]: #sym---symbol-rules
[Loader example]: #multiple-findings-at-once
[throw detection limits]: #remarks
[XML doc text]: #xml-doc-text
[text lints]: ../../text-lints.md
[TEXT009]: ../../text-lints.md#text009---forbidden-characters
[MOD004 project limits]: ../../lints.md#mod004-in-c
[symbol rules]: ../../symbol-rules.md
[array matching]: ../../symbol-rules.md#usage-constraints
[built-in symbols]: ../../symbol-rules.md#built-in-symbols
