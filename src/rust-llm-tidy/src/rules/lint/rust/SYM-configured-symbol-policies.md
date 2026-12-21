# SYM - configured symbol policies

**Configurable** · Reports reminders only on changed lines by default

Use [symbol rules] to flag text or calls in Rust and C#.
You can also skip checks and edits on specific declarations.

For example, this vector starts with no space set aside for items:

```rust
fn example() { let items = Vec::<u8>::new(); }
```

If you know the byte count, try `Vec::<u8>::with_capacity(count)`.
See [SYM for C#] for the C# array reminder.

[symbol rules]: ../../../../../../docs/symbol-rules.md
[SYM for C#]: ../csharp/SYM-symbol-rules.md
