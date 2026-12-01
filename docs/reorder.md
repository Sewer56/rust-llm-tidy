# `reorder` - review-friendly item order

## What it does

Reorders top-level items of source code into a review-friendly
order, so you can review code by chronologically reading it from
top to bottom.

Other languages:
- [Reorder for C#]

## Phases

```rust,ignore
// 1. extern crate + uncategorized items keep source order.
extern crate serde;

// 2. use declarations (not sorted by this tool - use rustfmt).
use std::fs;

// 3. mod x; declarations sort alphabetically via rustfmt. Only inline
//    #[cfg(test)] mod { ... } definitions move to phase 10.
mod alpha;

// 4. Macros come before their first use; top-level invocations of local
//    macros move right after their definition.
macro_rules! say_hello { () => {}; }
say_hello!();

// 5-7. const/static, type items, traits (referrers before referenced).
const MAX: usize = 100;
struct App { config: Config }
struct Config { value: i32 }
trait Drawable { fn draw(&self); }

// 8. impls follow their type; inherent impls before trait impls; orphans last.
impl App { fn new() -> Self { todo!() } }
impl Drawable for App { fn draw(&self) { todo!() } }

// 9. Free functions by visibility tier; callers before callees.
pub fn public_fn() { private_helper(); }
fn main() {}
fn private_helper() {}

// 10. Inline #[cfg(test)] mod { ... } last (stable); all else stays
//     in phase 3.
#[cfg(test)]
mod tests {}
```

## Before

```rust,ignore
fn zeta() {}

fn check() {}

fn setup() {}

fn alpha() {}

fn run() { setup(); check(); }

fn main() { run(); }
```

## After

```rust,ignore
fn main() { run(); }           // entry point first

fn run() { setup(); check(); } // callers before callees

fn setup() {}                  // helpers in the order they are called
fn check() {}

fn alpha() {}                  // unrelated functions alphabetically
fn zeta() {}
```

## Config

Scope reorder via the config or flags:

```yaml
# Whitelist: run only reorder on src/**/*.rs
include:
  - paths: ["src/**/*.rs"]
    rules: [reorder]

# Blacklist: never reorder generated code
exclude:
  - paths: ["**/generated/**"]
    rules: [reorder]
```

```bash
# CLI: run only reorder for this invocation
rust-llm-tidy --include reorder --dry-run src/lib.rs
# CLI: skip reorder for this invocation
rust-llm-tidy --exclude reorder src
```

## Change output

Every run reports each move it applies (or would apply under `--dry-run`) as
one record. In text mode the record prints to stderr:

```text
src/lib.rs:20: success[REORDER]: rearrange fn a_main from pos 2 to pos 1 (before b_helper) (fn `a_main`)
```

In JSON mode the same record appears on stdout with `severity: "success"`:

```json
[
  {
    "path": "src/lib.rs",
    "line": 20,
    "severity": "success",
    "code": "REORDER",
    "message": "rearrange fn a_main from pos 2 to pos 1 (before b_helper)",
    "item_kind": "fn",
    "item_name": "a_main",
    "title": null
  }
]
```

See [Change reporting] for the shared format.
[Change reporting]: ./lints.md#change-reporting
[reorder for C#]: ./languages/reorder/csharp.md

## Library access

Use `rust_llm_tidy::rules::transform::reorder`.
For complete processing and project context, see [library entry points].

[library entry points]: architecture.md#library-entry-points
