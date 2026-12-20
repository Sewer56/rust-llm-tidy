# Vis: who can use a Rust item?

Inside a `pub(crate)` module, `vis` changes `pub fn` to `pub(crate) fn`.  
This makes it clear that only code in this crate can call the function.

```bash
rust-llm-tidy --include vis --dry-run src/lib.rs
```

## Before

```rust
pub(crate) mod settings {
    pub fn load() {}
}
```

## After

```rust
pub(crate) mod settings {
    pub(crate) fn load() {}
}
```

In a `pub(super)` module, the function becomes `pub(super)` instead.

## What stays public

If you expose `load` with `pub use`, other crates can call it.  
In this example, `vis` leaves `pub fn load` alone:

```rust
pub(crate) mod settings {
    pub fn load() {}
}

pub use settings::load;
```

- The CLI looks for `pub use` across the crate when it can find its modules.  
  For standalone files, it checks only the file itself.
- With `pub use settings::*`, the tool leaves every named `pub` item in the
  crate alone.
- The rule skips `impl` members, `macro_rules!` definitions and items that
  already use `pub(...)`.

## Library access

Enable `RunOptions::cargo_discovery` for crate-wide checks.  
Otherwise, `run` treats each file independently.

[Library usage] · [Change reporting]

[Library usage]: ../src/rust-llm-tidy/README.MD
[Change reporting]: lints.md#change-reporting
