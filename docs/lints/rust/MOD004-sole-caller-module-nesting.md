# MOD004 - sole-caller module nesting

**Hint** · Reports on all lines by default

If only `load` calls `xbe`, consider moving `xbe` under `load`.

Before:

```text
src/lib.rs       mod load; mod xbe;
src/load/mod.rs  pub fn go() {
                     crate::xbe::parse_xbe_header(); }
src/xbe.rs       pub fn parse_xbe_header() {}
```

After:

```text
src/lib.rs       mod load;
src/load/mod.rs  mod xbe; pub fn go() { xbe::parse_xbe_header(); }
src/load/xbe.rs  pub fn parse_xbe_header() {}
```

Include the caller's first reference in the files you check.  
That's where the hint appears.

- A caller and its nested modules count as one, even across files.
- `#[cfg(test)]` code doesn't count as a production caller.
- The check can miss calls from other crates, through traits or macros,
  or via `pub use` and short imports like `use xbe::parse_xbe_header`.
- The CLI warns once per run for a missing `Cargo.toml` and once per crate
  if it can't find the crate root.

For C# namespaces, see [MOD004 for C#].

## CLI output

```text
$ rust-llm-tidy --no-config --include MOD004 src/load/mod.rs
src/load/mod.rs:2: hint[MOD004]: module `crate::xbe` is referenced only by `crate::load` (1 reference).
Why:
- Nesting code under its caller makes call flow easier to follow.
Suggestions:
- Consider moving `xbe` to `crate::load::xbe`.
Update references; preserve behavior and public APIs.
- Keep the current layout if it better supports reuse or readability. (mod `xbe`)
```

[MOD004 for C#]: ../csharp/MOD004-sole-caller-namespace-placement.md