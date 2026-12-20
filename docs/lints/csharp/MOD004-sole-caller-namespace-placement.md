# MOD004 - sole-caller namespace placement

**Hint** · Reports on all lines by default

If only `App.Web` uses `App.Storage`, consider `App.Web.Storage`.  
Calls from `App.Web.Pages` count toward `App.Web`, regardless of folders.

See [Project limits] before moving a namespace.

```csharp
namespace App.Web
{
    using App.Storage;

    class Site { Store store; }
}
```

For Rust modules, see [MOD004 for Rust].

## CLI output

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

## Project limits

C# counts namespaces in the nearest `.csproj` and its project references.  
Unrelated projects can share namespace names without affecting each other.

- Calls from `[Test]`, `[TestMethod]`, `[Fact]` or `[Theory]` members don't
  count.  
  Other tests may count.
- Check aliases, `global using`, reflection, string-built names, `nameof`,
  `dynamic`, implicit extension imports and source generators for hidden uses.

[Project limits]: #project-limits
[MOD004 for Rust]: ../rust/MOD004-sole-caller-module-nesting.md