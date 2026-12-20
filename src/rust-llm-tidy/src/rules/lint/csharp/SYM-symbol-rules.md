# SYM - symbol rules

**Configurable** · Reports reminders only on changed lines by default

Use [symbol rules] to flag calls or skip checks on specific methods.
See [array matching] and [built-in symbols] for C# allocation checks.

```csharp
class C { byte[] buf = new byte[8]; }
```

For Rust symbols, see [SYM for Rust].

[symbol rules]: ../../../../../../docs/symbol-rules.md
[array matching]: ../../../../../../docs/symbol-rules.md#usage-constraints
[built-in symbols]: ../../../../../../docs/symbol-rules.md#built-in-symbols
[SYM for Rust]: ../rust/SYM-configured-symbol-policies.md
