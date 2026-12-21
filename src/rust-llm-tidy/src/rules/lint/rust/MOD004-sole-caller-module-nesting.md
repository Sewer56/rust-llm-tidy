# MOD004 - Keep code close to where it's used

**Hint** · Reports on all lines by default

<!-- guidance -->

If only one feature uses a module, consider moving it into that feature.

Example: Only the reports feature uses the CSV writer.

```text
Before                    After
src/                      src/
├── lib.rs                ├── lib.rs
├── reports/              └── reports/
│   └── mod.rs                ├── mod.rs
└── csv.rs                    └── csv.rs
```

Why: Related code is easier to find when it's kept together.

Suggestions:
- Leave shared code in place, and avoid moves that break a public API.
- Move the module and its `mod` declaration into the feature.
- Update imports and paths to the module.

<!-- /guidance -->

In the example, move `mod csv;` from `lib.rs` to `reports/mod.rs`.
In that file, replace `crate::csv::write_row` with `csv::write_row`.

The hint points to the first use of the module.

- `reports` and `reports::monthly` count as one feature here.
- If `billing` also uses `crate::csv`, there's no hint.
- The lint ignores uses in `#[cfg(test)]` code.
- The check can miss calls from other crates, through traits or macros,
  or via `pub use` and short imports like `use csv::write_row`.
- The CLI warns once per run for a missing `Cargo.toml` and once per crate
  if it can't find the crate root.

For C# namespaces, see [MOD004 for C#].

[MOD004 for C#]: ../csharp/MOD004-sole-caller-namespace-placement.md
