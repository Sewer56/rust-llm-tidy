# SYM - configured symbol policies

**Configurable** · Reports reminders only on changed lines by default

Use [symbol rules] to match text, check Rust and C# calls, or exclude
declarations from checks and edits.

For example, the built-in capacity reminder checks `Vec::new()`:

```rust
fn example() { let items = Vec::<u8>::new(); }
```

See [SYM for C#] for the C# array reminder.

## CLI output

```text
$ rust-llm-tidy --no-config --all-lines --include SYM src/lib.rs
src/lib.rs:1: reminder[SYM]: PERF001: API performance reminder: `Vec::new()` starts with zero capacity.

Why: filling it afterwards can repeatedly reallocate as it grows.

Suggestions:
- If the expected element count is known, use `Vec::with_capacity(count)`.
- Keep `Vec::new()` when the final size is unknown; a wrong guess wastes memory. (call `Vec::<u8>::new`)
```

[symbol rules]: ../../symbol-rules.md
[SYM for C#]: ../csharp/SYM-symbol-rules.md