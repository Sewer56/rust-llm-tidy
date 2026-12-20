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

Test checks recognize `TestMethod`, `Test`, `Fact` and `Theory`, with or
without the `Attribute` suffix.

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

#### Findings

The CLI also shows the guidance for each group. Here are just the locations:

```text
Loader.cs:1: error[DOC001]: non-private item is missing a doc comment. (class `Loader`)
Loader.cs:3: error[DOC002]: member that can throw is missing an `<exception>` doc tag. (fn `Load`)
Loader.cs:3: warning[DOC004]: member with parameters is missing `<param>` doc tags. (fn `Load`)
Loader.cs:3: warning[DOC011]: Method returns a value but has no `<returns>` tag. (fn `Load`)
Error: found 2 error(s)
```

## XML doc text

[Text lints] check the text in `///` comments.

- Tags and attributes don't count toward length limits.
- Each XML tag starts a new paragraph.
- The checks skip the contents of `<code>` and `<example>`.
- [TEXT009] also checks ordinary line, trailing and block comments.

## Library access

Call `tidy_source` with the `cs` extension for a single buffer.  
Use `run` for checks that need project references.

[reporting scope]: ../../lints.md#reporting-scope
[all codes]: ../../lints.md#codes
[DOC001]: ../../../src/rust-llm-tidy/src/rules/lint/csharp/DOC001-missing-documentation.md
[DOC002]: ../../../src/rust-llm-tidy/src/rules/lint/csharp/DOC002-missing-exception-tag.md
[DOC003]: ../../../src/rust-llm-tidy/src/rules/lint/csharp/DOC003-vague-exception-tag.md
[DOC004]: ../../../src/rust-llm-tidy/src/rules/lint/csharp/DOC004-missing-param-tags.md
[DOC005]: ../../../src/rust-llm-tidy/src/rules/lint/csharp/DOC005-undocumented-parameter.md
[DOC006]: ../../../src/rust-llm-tidy/src/rules/lint/csharp/DOC006-placeholder-text.md
[DOC010]: ../../../src/rust-llm-tidy/src/rules/lint/csharp/DOC010-doc-sections-out-of-standard-order.md
[DOC011]: ../../../src/rust-llm-tidy/src/rules/lint/csharp/DOC011-missing-returns-tag.md
[TEST001]: ../../../src/rust-llm-tidy/src/rules/lint/csharp/TEST001-non-behavioral-test-name.md
[TEST002]: ../../../src/rust-llm-tidy/src/rules/lint/csharp/TEST002-test-missing-its-summary-comment.md
[MOD003]: ../../../src/rust-llm-tidy/src/rules/lint/csharp/MOD003-full-namespace-qualification-in-code.md
[MOD004]: ../../../src/rust-llm-tidy/src/rules/lint/csharp/MOD004-sole-caller-namespace-placement.md
[SYM]: ../../../src/rust-llm-tidy/src/rules/lint/csharp/SYM-symbol-rules.md
[XML doc text]: #xml-doc-text
[text lints]: ../../text-lints.md
[TEXT009]: ../../../src/rust-llm-tidy/src/rules/lint/text/TEXT009-forbidden-characters.md
