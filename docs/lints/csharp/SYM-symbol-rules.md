# SYM - symbol rules

**Configurable** · Reports reminders only on changed lines by default

Use [symbol rules] to flag calls or skip checks on specific methods.  
See [array matching] and [built-in symbols] for C# allocation checks.

```csharp
class C { byte[] buf = new byte[8]; }
```

For Rust symbols, see [SYM for Rust].

## CLI output

```text
$ rust-llm-tidy --no-config --all-lines --include SYM Loader.cs
Loader.cs:1: reminder[SYM]: PERF002: array initialization reminder: Regular array allocation zero-initializes elements.
Why: Zero initialization may be redundant if every element is overwritten.
Suggestions:
- Consider GC.AllocateUninitializedArray<T>(length) only when the runtime supports it and every element is initialized before any read.
- Keep regular allocation when zero values are needed. The API may still zero arrays containing references; no performance gain is guaranteed.
- Arrays with initializers are not a straightforward replacement. (array creation `new[]`)
```

[symbol rules]: ../../symbol-rules.md
[array matching]: ../../symbol-rules.md#usage-constraints
[built-in symbols]: ../../symbol-rules.md#built-in-symbols
[SYM for Rust]: ../rust/SYM-configured-symbol-policies.md