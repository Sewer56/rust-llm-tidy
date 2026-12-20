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
[DOC001]: ../../lints/csharp/DOC001-missing-documentation.md
[DOC002]: ../../lints/csharp/DOC002-missing-exception-tag.md
[DOC003]: ../../lints/csharp/DOC003-vague-exception-tag.md
[DOC004]: ../../lints/csharp/DOC004-missing-param-tags.md
[DOC005]: ../../lints/csharp/DOC005-undocumented-parameter.md
[DOC006]: ../../lints/csharp/DOC006-placeholder-text.md
[DOC010]: ../../lints/csharp/DOC010-doc-sections-out-of-standard-order.md
[DOC011]: ../../lints/csharp/DOC011-missing-returns-tag.md
[TEST001]: ../../lints/csharp/TEST001-non-behavioral-test-name.md
[TEST002]: ../../lints/csharp/TEST002-test-missing-its-summary-comment.md
[MOD003]: ../../lints/csharp/MOD003-full-namespace-qualification-in-code.md
[MOD004]: ../../lints/csharp/MOD004-sole-caller-namespace-placement.md
[SYM]: ../../lints/csharp/SYM-symbol-rules.md
[XML doc text]: #xml-doc-text
[text lints]: ../../text-lints.md
[TEXT009]: ../../lints/text/TEXT009-forbidden-characters.md