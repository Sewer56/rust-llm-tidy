# MOD004 - Keep code close to where it's used

**Hint** · Reports on all lines by default

<!-- guidance -->

If only one feature uses a namespace, consider moving it into that feature.

Example: Only the reports feature uses the CSV writer.

```text
Before                    After
App/                      App/
├── Reports/              └── Reports/
│   └── Report.cs             ├── Report.cs
└── Csv/                      └── Csv/
    └── CsvWriter.cs              └── CsvWriter.cs
```

Why: Related code is easier to find when it's kept together.

Suggestions:
- Leave shared code in place, and avoid moves that break a public API.
- Move the files into the feature's folder.
- Update the namespace declarations and `using` directives.

<!-- /guidance -->

In the example, rename `App.Csv` to `App.Reports.Csv` in `CsvWriter.cs`
and update `Report.cs` to use `using App.Reports.Csv;`.

See [Project limits] for uses the lint can miss.

For Rust modules, see [MOD004 for Rust].

## Project limits

The lint checks the nearest `.csproj` and the projects it references.
Unrelated projects can share namespace names without affecting each other.

- `App.Reports` and `App.Reports.Monthly` count as one feature here.
- If `App.Billing` also uses `App.Csv`, there's no hint.
- Calls from `[Test]`, `[TestMethod]`, `[Fact]` or `[Theory]` members don't
  count.
  Other tests may count.
- Check aliases, `global using`, reflection, string-built names, `nameof`,
  `dynamic`, implicit extension imports and source generators for hidden uses.

[Project limits]: #project-limits
[MOD004 for Rust]: ../rust/MOD004-sole-caller-module-nesting.md
