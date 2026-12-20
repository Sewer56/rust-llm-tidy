# Reorder

Put Rust functions before the helpers they call.  
For C# member order, see [reorder for C#].

```bash
rust-llm-tidy --include reorder --dry-run src/main.rs
```

## Before

```rust
fn zeta() {}
fn check() {}
fn setup() {}
fn alpha() {}
fn run() { setup(); check(); }
fn main() { run(); }
```

## After

```rust
fn main() { run(); }

fn run() { setup(); check(); }

fn setup() {}

fn check() {}

fn alpha() {}

fn zeta() {}
```

`run` calls `setup` before `check`, so they appear in that order.  
Unrelated functions like `alpha` and `zeta` sort alphabetically.

## Rust item order

The first three groups keep their original order.  
Use `rustfmt` to sort imports and module declarations.

```rust
// 1. extern crate, external macro calls and items outside the groups below.
extern crate core;

// 2. Imports.
use std::fs;

// 3. Modules, except inline #[cfg(test)] modules.
mod alpha {}

// 4. Top-level calls to local macros follow their definitions.
macro_rules! say_hello { () => {}; }

say_hello!();

// 5. Constants and statics.
const MAX: usize = 100;

// 6. Types. App comes first because it refers to Config.
struct App { config: Config }

struct Config { value: i32 }

// 7. Traits.
trait Drawable { fn draw(&self); }

// 8. The type's own methods come before its trait implementations.
impl App { fn new() -> Self { todo!() } }

impl Drawable for App { fn draw(&self) { todo!() } }

// 9. Public, restricted, then private functions. Each group puts main first.
pub fn public_fn() { private_helper(); }

pub(crate) fn crate_fn() {}

fn main() {}

fn private_helper() {}

// 10. Inline test modules keep their relative order.
#[cfg(test)]
mod tests {}
```

Within groups 5 to 7, items come before the ones they reference.  
The `impl` blocks follow the order of their types, with unmatched blocks last.

## Config

To skip generated files without disabling other operations:

```yaml
exclude:
  - paths: ["**/generated/**/*"]
    rules: [reorder]
```

[Example config] · [Change reporting]

[reorder for C#]: languages/reorder/csharp.md
[Example config]: ../.rust-llm-tidy.example.yml
[Change reporting]: lints.md#change-reporting
