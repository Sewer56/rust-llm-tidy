# MOD004 - sole-caller namespace placement

**Hint** · Reports on all lines by default

<!-- guidance -->

If only `App.Web` uses `App.Storage`, consider `App.Web.Storage`.
Calls from `App.Web.Pages` count toward `App.Web`, regardless of folders.

```csharp
namespace App.Web
{
    using App.Storage;

    class Site { Store store; }
}
```

Why:
- Nesting code under its caller makes call flow easier to follow.

Suggestions:
- Match folders to the namespace. Update references; preserve behavior and
  public APIs.
- Keep the current layout if it better supports reuse or readability.

<!-- /guidance -->

See [Project limits] before moving a namespace.

For Rust modules, see [MOD004 for Rust].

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
