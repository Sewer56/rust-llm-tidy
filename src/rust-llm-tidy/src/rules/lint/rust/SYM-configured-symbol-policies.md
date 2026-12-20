# SYM - configured symbol policies

**Configurable** · Reports reminders only on changed lines by default

Use [symbol rules] to match text, check Rust and C# calls, or exclude
declarations from checks and edits.

For example, the built-in capacity reminder checks `Vec::new()`:

```rust
fn example() { let items = Vec::<u8>::new(); }
```

See [SYM for C#] for the C# array reminder.

[symbol rules]: ../../../../../../docs/symbol-rules.md
[SYM for C#]: ../csharp/SYM-symbol-rules.md
