# Lints

Check code and documentation without editing files:

```bash
rust-llm-tidy --checks-only src

# Check one rule, including on unchanged lines.
rust-llm-tidy --checks-only --include DOC001 --all-lines src/lib.rs
```

Only lint errors fail a check.  
For scripts and CI, see [JSON output] and [change reporting].

## Codes

The examples use Rust unless noted.  
See [lints for C#] for XML docs and [text lints] for other file types.

| Code      | Severity           | What to check                                       |
| --------- | ------------------ | --------------------------------------------------- |
| [DOC001]  | Error              | Missing documentation on a non-private item         |
| [DOC002]  | Error              | Missing `# Errors` on a `pub fn` returning `Result` |
| [DOC003]  | Warning            | No concrete error in `# Errors`                     |
| [DOC004]  | Warning            | Missing `# Arguments` on a `pub fn` with parameters |
| [DOC005]  | Warning            | A parameter missing from the argument section       |
| [DOC006]  | Warning            | `TODO`, `FIXME` or `TBD` in docs                    |
| [DOC008]  | Error              | Error variants out of alphabetical order            |
| [DOC009]  | Error              | Missing module docs in Rust or Python               |
| [DOC010]  | Error              | Rust sections or C# tags out of order               |
| [DOC011]  | Warning / Reminder | Missing return docs (`bool` only reminds)           |
| [TEXT001] | Error / Warning    | Paragraph or bullet over 240 characters             |
| [TEXT002] | Warning            | Line over 80 characters                             |
| [TEXT003] | Warning            | Sentence over 25 words                              |
| [TEXT004] | Warning            | Opener over 2 sentences or 160 characters           |
| [TEXT005] | Warning            | Code fence with no language or just `ignore`        |
| [TEXT006] | Hint               | Wordy phrases                                       |
| [TEXT007] | AI reminder        | Passive voice or implementation history             |
| [TEXT008] | Warning            | Bullet list over 10 source lines                    |
| [TEXT009] | Error              | Forbidden character in docs or comments             |
| [TEXT010] | AI reminder        | Audience of a documentation file                    |
| [TEST001] | Warning            | Test name that doesn't describe behavior            |
| [TEST002] | Reminder           | Missing test summary above the attributes           |
| [MOD001]  | Warning            | File over 500 lines by default                      |
| [MOD002]  | Error              | Function-local `use` without its own `#[cfg]`       |
| [MOD003]  | Hint               | Full namespace where a shorter path may work        |
| [MOD004]  | Hint               | Module or namespace with one caller                 |
| [MOD005]  | Hint               | Directory containing only `mod.rs`                  |
| [LEN001]  | Hint               | Rust function over 100 body lines by default        |
| [SYM]     | Configurable       | Text or symbol match (default: reminder)            |
| [DUP001]  | Reminder           | Repeated code in one file                           |

## Reporting scope

Reminders and AI reminders default to changed lines.  
Other severities default to whole files.

To check missing docs only on changed lines but see every symbol hint:

```yaml
lint_scopes:
  DOC001: changed_lines
  SYM: all
```

`--all-lines` overrides a symbol rule's `scope`, which overrides `lint_scopes`.  
Scope affects findings only, not file selection, enabled rules or edits.

### Git baseline

By default, the CLI compares the working tree with local `HEAD`.

```bash
# Include changes already committed on this branch.
rust-llm-tidy --checks-only --diff-base main src
```

- `--diff-base main` compares against the common ancestor of `HEAD` and
  `main`.  
  The flag overrides `RUST_LLM_TIDY_DIFF_BASE`.
- Without paths, the CLI checks changed and untracked files.  
  With a baseline but no paths, it scans the current directory recursively.
- Without Git history, the CLI warns and skips changed-line findings.  
  An invalid `--diff-base` stops the run.

## Examples

Each example shows the message for the original code.  
Check the code and its callers before documenting errors or guarantees.

### DOC001 - missing documentation

Document non-private items, including `pub(crate)` and `pub(super)` items.

Before:

```rust
pub fn load() {}
```

After:

```rust
/// Loads the configured data.
pub fn load() {}
```

Use `///`, `/** ... */` or `#[doc = "..."]` on functions, types, traits,
constants and statics.  
The same rule covers methods, constants and types inside `impl` blocks.

Modules, imports, macros, `extern crate` and `impl` blocks themselves don't
need docs for this check.

#### DOC001 CLI output

```text
$ rust-llm-tidy --no-config --include DOC001 src/lib.rs
src/lib.rs:1: error[DOC001]: non-private item is missing a doc comment.

Why: Readers need its purpose and contract without tracing the implementation.

Suggestions:
- Add `///` docs describing its purpose and actual contract, based on the implementation and relevant callers. (fn `load`)
Error: found 1 error(s)
```

### DOC002 - missing `Errors` section

For a `pub fn` returning `Result`, add `# Errors` and explain when it fails.

Before:

```rust
/// Loads the configuration.
///
/// # Returns
/// The contents of `config.toml`.
pub fn load() -> std::io::Result<String> {
    std::fs::read_to_string("config.toml")
}
```

After:

```rust
/// Loads the configuration.
///
/// # Returns
/// The contents of `config.toml`.
///
/// # Errors
/// [`std::io::Error`] if reading the file as UTF-8 fails.
pub fn load() -> std::io::Result<String> {
    std::fs::read_to_string("config.toml")
}
```

#### DOC002 CLI output

```text
$ rust-llm-tidy --no-config --include DOC002 src/lib.rs
src/lib.rs:1: error[DOC002]: pub fn returning Result is missing a `# Errors` doc section.

Why: Readers need to understand possible failures and when they occur.

Suggestions:
- Add a `# Errors` section describing each error the implementation can return and its specific trigger.
- If it cannot return an error, say so.
- Do not invent errors or change behavior to satisfy this lint. (fn `load`)
Error: found 1 error(s)
```

### DOC003 - vague `Errors` section

Name the error and say when it occurs.  
An empty `# Errors` section or one without `::` triggers a warning.

Before:

```rust
/// Loads the application mode.
///
/// # Returns
/// The value of `APP_MODE`.
///
/// # Errors
/// Returns an error.
pub fn load() -> Result<String, std::env::VarError> {
    std::env::var("APP_MODE")
}
```

After:

```rust
/// Loads the application mode.
///
/// # Returns
/// The value of `APP_MODE`.
///
/// # Errors
/// - [`std::env::VarError::NotPresent`] if `APP_MODE` is unset.
/// - [`std::env::VarError::NotUnicode`] if it isn't valid Unicode.
pub fn load() -> Result<String, std::env::VarError> {
    std::env::var("APP_MODE")
}
```

#### DOC003 CLI output

```text
$ rust-llm-tidy --no-config --include DOC003 src/lib.rs
src/lib.rs:1: warning[DOC003]: `# Errors` section has no `::` path naming a concrete error variant.

Why: Concrete error names help readers connect failure conditions to handling code.

Suggestions:
- Document each error the implementation can return and its specific trigger.
- Use variant paths where they exist.
- If the error type has no variants or the function cannot fail, document that contract.
- Do not invent variants or change behavior to silence this warning. (fn `load`)
```

### DOC004 - missing `Arguments` section

For a `pub fn` with named parameters other than `self`, explain each input.

Before:

```rust
/// Greets a user.
pub fn greet(name: &str) {
    println!("Hello, {name}");
}
```

After:

```rust
/// Greets a user.
///
/// # Arguments
/// - `name` - Name to greet.
pub fn greet(name: &str) {
    println!("Hello, {name}");
}
```

`# Arguments`, `# Parameters` and `# Params` all work, including their
singular forms.  
Capitalization doesn't matter.

#### DOC004 CLI output

```text
$ rust-llm-tidy --no-config --include DOC004 src/lib.rs
src/lib.rs:1: warning[DOC004]: pub fn with parameters is missing a `# Arguments` doc section.

Why: Readers need parameter roles and constraints to supply appropriate inputs.

Suggestions:
- Add a `# Arguments` section describing the existing parameters and their actual roles and constraints.
- Do not change the signature or behavior to satisfy this lint. (fn `greet`)
```

### DOC005 - undocumented parameter

Name each parameter except `self` under `# Arguments`.  
Use the whole name: `filename` doesn't cover `name`.

Before:

```rust
/// Formats text.
///
/// # Arguments
/// - `text` - Text to format.
///
/// # Returns
/// The padded text.
pub fn format(text: &str, width: usize) -> String {
    format!("{text:width$}")
}
```

After:

```rust
/// Formats text.
///
/// # Arguments
/// - `text` - Text to format.
/// - `width` - Minimum output width.
///
/// # Returns
/// The padded text.
pub fn format(text: &str, width: usize) -> String {
    format!("{text:width$}")
}
```

#### DOC005 CLI output

```text
$ rust-llm-tidy --no-config --include DOC005 src/lib.rs
src/lib.rs:1: warning[DOC005]: parameter(s) not documented in the `# Arguments` section: `width`.

Why: Omitted parameters leave readers guessing how to supply those inputs.

Suggestions:
- Describe these existing parameters and their actual roles and constraints.
- Do not add parameters or change behavior to satisfy this lint. (fn `format`)
```

### DOC006 - placeholder text

Replace whole-word `TODO`, `FIXME` and `TBD` markers with the missing detail.

Before:

```rust
/// TODO: document the default.
pub const TIMEOUT_SECONDS: u32 = 30;
```

After:

```rust
/// Default timeout in seconds.
pub const TIMEOUT_SECONDS: u32 = 30;
```

#### DOC006 CLI output

```text
$ rust-llm-tidy --no-config --include DOC006 src/lib.rs
src/lib.rs:1: warning[DOC006]: doc comment contains placeholder text (TODO/FIXME/TBD).

Why: Placeholders leave readers without an explanation of current behavior.

Suggestions:
- Replace it with documentation of the implemented behavior, not a promise of future behavior. (const `TIMEOUT_SECONDS`)
```

### DOC008 - error variants out of alphabetical order

Sort links to error variants in `# Errors` by name, respecting case.  
Keep the enum itself in its original order.

Before:

```rust
/// Checks the input length.
///
/// # Arguments
/// - `len` - Length in bytes.
///
/// # Returns
/// [`Ok`] for 1 to 8 bytes.
///
/// # Errors
/// - [`Error::TooLong`] above 8 bytes.
/// - [`Error::Empty`] for zero bytes.
pub fn check(len: usize) -> Result<(), Error> {
    if len == 0 { return Err(Error::Empty); }
    if len > 8 { return Err(Error::TooLong); }
    Ok(())
}

pub enum Error { TooLong, Empty }
```

After:

```rust
/// Checks the input length.
///
/// # Arguments
/// - `len` - Length in bytes.
///
/// # Returns
/// [`Ok`] for 1 to 8 bytes.
///
/// # Errors
/// - [`Error::Empty`] for zero bytes.
/// - [`Error::TooLong`] above 8 bytes.
pub fn check(len: usize) -> Result<(), Error> {
    if len == 0 { return Err(Error::Empty); }
    if len > 8 { return Err(Error::TooLong); }
    Ok(())
}

pub enum Error { TooLong, Empty }
```

The check only compares links to declared variants of a top-level error
enum in the same file.  
Both `[Error::Empty]` and `` [`crate::Error::Empty`] `` count.

#### DOC008 CLI output

```text
$ rust-llm-tidy --no-config --include DOC008 src/lib.rs
src/lib.rs:1: error[DOC008]: `# Errors` lists variants of `Error` out of alphabetical order.

Why: Alphabetical entries help readers locate a known error variant.

Suggestions:
- Reorder the documented entries by variant name, keeping each trigger with its variant.
- Do not reorder the enum or change error behavior. (fn `check`)
Error: found 1 error(s)
```

### DOC009 - module file without top-level docs

Use `//!` to describe the module before its first item.  
`///` describes only the item that follows it.

Before:

```rust
/// Loads the configured data.
pub fn load() {}
```

After:

```rust
//! Application settings.

/// Loads the configured data.
pub fn load() {}
```

In Python, put a module docstring first:

```python
"""Read application settings from the environment."""

import os
```

Empty modules need no introduction.

#### DOC009 CLI output

```text
$ rust-llm-tidy --no-config --include DOC009 src/lib.rs
src/lib.rs:1: error[DOC009]: module file is missing `//!` module docs.

Why: A purpose-first header helps readers understand the module
without reading its implementation.

Suggestions:
- Read the module and relevant callers; document only supported facts.
- Start with one concise sentence explaining what the module does and why.
  Do not just restate its name. A simple module needs no more.
- If more detail is useful, put it below the summary, separated by a blank doc line.
- Use that detail to outline major responsibilities, entry points, or non-obvious constraints.
- Use bullets for multiple topics.
- Link to item docs instead of repeating their details.
- Add `//!` docs before the first top-level item.
- For a module root (`mod.rs`, or `foo.rs` with child modules), identify
  main entry points and relevant child-module responsibilities.
- Keep this change to header writing; do not move code. (file)
Error: found 1 error(s)
```

### DOC010 - doc sections out of standard order

Keep the sections you need in this order.  
The check reports the first pair out of order and skips unknown sections.

- **Rust `pub` items:** `# Arguments`, `# Returns`, `# Examples`, `# Errors`,
  `# Panics`, `# Safety`, `# Remarks`.
- **Non-private C# declarations:** `inheritdoc`, `summary`, `typeparam`,
  `param`, `returns`, `value`, `exception`, `remarks`, `example`, `seealso`.

Before:

```rust
/// Reads the first byte.
///
/// # Errors
/// [`ReadError::Empty`] if `bytes` is empty.
///
/// # Arguments
/// - `bytes` - Input buffer.
///
/// # Returns
/// The first byte.
pub fn first(bytes: &[u8]) -> Result<u8, ReadError> {
    bytes.first().copied().ok_or(ReadError::Empty)
}

pub enum ReadError { Empty }
```

After:

```rust
/// Reads the first byte.
///
/// # Arguments
/// - `bytes` - Input buffer.
///
/// # Returns
/// The first byte.
///
/// # Errors
/// [`ReadError::Empty`] if `bytes` is empty.
pub fn first(bytes: &[u8]) -> Result<u8, ReadError> {
    bytes.first().copied().ok_or(ReadError::Empty)
}

pub enum ReadError { Empty }
```

Rust matches the whole heading without regard to case.  
It accepts the [DOC004] aliases, `# Return`, `# Example`, and `# Note` or
`# Notes` for `# Remarks`.

Both languages allow consecutive sections of the same kind.

#### DOC010 CLI output (Rust)

```text
$ rust-llm-tidy --no-config --include DOC010 src/lib.rs
src/lib.rs:1: error[DOC010]: sections out of canonical order: found `# Errors` before `# Arguments`.

Why: A consistent section order is easier for the reader to review.

Suggestions:
- Move the sections into canonical order: `# Arguments`, `# Returns`, `# Examples`, `# Errors`, `# Panics`, `# Safety`, `# Remarks`. (fn `first`)
Error: found 1 error(s)
```

#### DOC010 in C#

Only opening tags at the start of a doc line count toward [section order].  
Here `<param>` belongs before `<exception>`.

Before:

```csharp
public class Store
{
    /// <summary>Saves a setting.</summary>
    /// <exception cref="System.ArgumentException">Null or empty setting.</exception>
    /// <param name="setting">Value to save.</param>
    public void Save(string setting)
    {
        if (string.IsNullOrEmpty(setting)) throw new System.ArgumentException();
        Value = setting;
    }

    public string Value { get; private set; } = "";
}
```

After:

```csharp
public class Store
{
    /// <summary>Saves a setting.</summary>
    /// <param name="setting">Value to save.</param>
    /// <exception cref="System.ArgumentException">Null or empty setting.</exception>
    public void Save(string setting)
    {
        if (string.IsNullOrEmpty(setting)) throw new System.ArgumentException();
        Value = setting;
    }

    public string Value { get; private set; } = "";
}
```

#### DOC010 CLI output (C#)

```text
$ rust-llm-tidy --no-config --include DOC010 src/Store.cs
src/Store.cs:3: error[DOC010]: XML doc tags out of canonical order: found `<exception>` before `<param>`.

Why: A consistent tag order is easier for the reader to review.

Suggestions:
- Move the tags into canonical order: `inheritdoc`, `summary`, `typeparam`, `param`, `returns`, `value`, `exception`, `remarks`, `example`, `seealso`. (fn `Save`)
Error: found 1 error(s)
```

### DOC011 - missing `Returns` section or `<returns>` tag

Explain what a return value means, including units or special cases.  
Missing docs for `bool` only trigger a reminder.

Before:

```rust
/// Reports the viewport width.
pub fn width() -> u32 {
    640
}
```

After:

```rust
/// Reports the viewport width.
///
/// # Returns
///
/// The width in CSS pixels.
pub fn width() -> u32 {
    640
}
```

Rust accepts `# Returns` or `# Return` on `pub fn` and skips:

- No declared return type, `()` and `!`.
- `Self`, `&Self` and `&mut Self` for method chaining.
- `Result<(), _>` and types like `core::fmt::Result` where success means
  `()`.  
  `Result` on its own could name a type that holds a value, so it counts.

C# uses `<returns>` on non-private, non-`void` methods.  
See [lints for C#] for interface methods and an example.

#### DOC011 CLI output (Rust)

```text
$ rust-llm-tidy --no-config --include DOC011 src/lib.rs
src/lib.rs:1: warning[DOC011]: Function returns a value but has no `# Returns` section.

Why: Readers need to understand what the returned value represents, not just its type.

Suggestions:
- Add a `# Returns` section explaining what the value represents and any special cases callers need to handle.
- Describe only existing behavior. Do not invent guarantees or change the implementation to satisfy this lint. (fn `width`)
```

#### DOC011 for `bool`

Explain what `true` means if the name or summary leaves room for doubt.

Before:

```rust
/// Checks the input buffer.
///
/// # Arguments
/// - `bytes` - Input buffer.
pub fn has_data(bytes: &[u8]) -> bool {
    bytes.iter().any(|&byte| byte != 0)
}
```

After:

```rust
/// Checks the input buffer.
///
/// # Arguments
/// - `bytes` - Input buffer.
///
/// # Returns
/// `true` if any byte is nonzero, `false` otherwise.
pub fn has_data(bytes: &[u8]) -> bool {
    bytes.iter().any(|&byte| byte != 0)
}
```

#### DOC011 CLI output (Rust, `bool` reminder)

```text
$ rust-llm-tidy --no-config --all-lines --include DOC011 src/lib.rs
src/lib.rs:1: reminder[DOC011]: Function returns `bool` but has no `# Returns` section.

Why: Readers should not have to inspect the implementation to understand what `true` and `false` mean.

Suggestions:
- No change is needed if the function name or summary already makes both outcomes clear.
- Otherwise, consider a short `# Returns` section explaining when the function returns `true` and when it returns `false`. (fn `has_data`)
```

### TEST001 - non-behavioral test name

Name the behavior instead of using `test`, `test_*`, `case_*` or `test1`.

Before:

```rust
#[test]
fn test_parse() {
    // Arrange
    let input = "008";

    // Act
    let number = input.parse::<u32>();

    // Assert
    assert_eq!(number, Ok(8));
}
```

After:

```rust
#[test]
fn parse_accepts_leading_zeroes() {
    // Arrange
    let input = "008";

    // Act
    let number = input.parse::<u32>();

    // Assert
    assert_eq!(number, Ok(8));
}
```

The check recognizes `#[test]`, `#[rstest]`, `#[test_case]` and qualified
forms such as `#[tokio::test]`.

#### TEST001 CLI output

```text
$ rust-llm-tidy --no-config --include TEST001 src/lib.rs
src/lib.rs:1: warning[TEST001]: test function `test_parse` uses a discouraged test-name pattern.

Why: Behavioral names help readers understand a test's claim without opening its body.

Suggestions:
- Rename it to describe the behavior asserted, using `subject_should_expectation`.
- Add `_when_condition` only for conditional or edge behavior. (fn `test_parse`)
```

### TEST002 - test missing its summary comment

Put `//` or `///` directly above the test attributes, with no blank line.

Before:

```rust
#[test]
fn parse_accepts_leading_zeroes() {
    // Arrange
    let input = "008";

    // Act
    let number = input.parse::<u32>();

    // Assert
    assert_eq!(number, Ok(8));
}
```

After:

```rust
// A leading zero doesn't switch the parser to octal.
#[test]
fn parse_accepts_leading_zeroes() {
    // Arrange
    let input = "008";

    // Act
    let number = input.parse::<u32>();

    // Assert
    assert_eq!(number, Ok(8));
}
```

This checks for a comment, not its wording.  
Changing only the test body won't trigger a changed-line reminder.

Rust checks top-level tests and test methods, even in `impl` blocks inside
ordinary inline modules.  
It skips free functions in inline modules and tests inside `#[cfg(test)]`
modules.

#### TEST002 CLI output

```text
$ rust-llm-tidy --no-config --all-lines --include TEST002 src/lib.rs
src/lib.rs:1: reminder[TEST002]: test function `parse_accepts_leading_zeroes` is missing a short explanatory comment above its attributes.

Why: Readers need to understand why this test matters without tracing its body.

Suggestions:
- Explain the requirement, edge case, or regression the test protects against.
- Add context rather than restating the test name.
- Consider Arrange–Act–Assert: setup, action, then assertions, separated by comments. (fn `parse_accepts_leading_zeroes`)
```

### MOD001 - oversized module

The first line over the limit triggers one warning per file.  
With the default limit of 500, that's the 501st counted line.

Blank lines, comments and item docs count.  
The last line counts with or without a final newline.

#### MOD001 counting options

```yaml
module_size:
  max_lines: 500
  include_non_code: false       # Opt in to selected config, data and prose.
  include_in_file_tests: false  # Count top-level Rust #[cfg(test)] modules.
  include_test_files: false     # Count Rust files under tests/.
  exclude_module_headers: true  # Skip leading file comments and module docs.
```

Module headers include Rust `//!` docs and Python module docstrings.  
Other languages always count tests.

For `.ini` and `.json`, also add the extensions to your config.

#### MOD001 CLI output

```text
$ rust-llm-tidy --no-config --include MOD001 src/big.rs
src/big.rs:501: warning[MOD001]: file has 612 lines outside `#[cfg(test)]` mod regions,
over the 500-line budget (module_size.max_lines).
Why:
- Large files make readers search farther and keep more context in mind.
- Focused modules help readers find responsibilities without scanning unrelated code.
- Large files cost LLMs more input tokens when read in full and leave less
  context for other relevant code.
Suggestions:
- Consider keeping entry points and orchestration near the top level, with
  implementation details in focused child modules.
- Group code by responsibility, such as parsing or validation. Domain names
  usually explain more than catch-all names like `utils`.
- Let orchestration read as calls to clear operations, such as `parse_imports`
  or `validate_config`.
- Free functions suit stateless work. Methods suit behavior that manages a
  type's state.
- Keep closely related code together. A split need not add new types,
  forwarding wrappers, or a wider public API.
- Preserve behavior and performance across the split. Avoid needless
  allocations, clones, or repeated work just to cross module boundaries.
- Update overview docs to explain responsibilities and point readers to the
  entry points. Keep useful documentation; a split should not remove it.
- In Rust, the module root (`mod.rs` or `foo.rs`) is the usual home for
  those entry points.
- Selective re-exports can expose child-module entry points without a
  forwarding wrapper.
Counting:
- Top-level `#[cfg(test)]` test modules are excluded.
  Other lines count, including comments and blank lines.
- Rust files in `tests/` directories are skipped. (file)
```

### MOD002 - function-local `use` without `#[cfg]`

Move imports outside the function unless the `use` itself has a `#[cfg]`.

Before:

```rust
fn inspect(path: &str) {
    use std::path::Path;
    println!("{}", Path::new(path).display());
}
```

After:

```rust
use std::path::Path;

fn inspect(path: &str) {
    println!("{}", Path::new(path).display());
}
```

An enclosing `#[cfg]` or a `#[cfg_attr(...)]` on the import doesn't count.

#### MOD002 CLI output

```text
$ rust-llm-tidy --no-config --include MOD002 src/lib.rs
src/lib.rs:2: error[MOD002]: function-local `use` lacks its own `#[cfg]`.
Why: readers can find module-scope imports without searching function bodies.
Suggestions:
- Move it to the containing module's imports, keeping visibility private.
  Preserve its target and alias; check for name or trait-method conflicts.
- Preserve any enclosing compilation conditions when moving it.
  Keep it local if needed, with the real `#[cfg]` condition on the `use`. (use)
Error: found 1 error(s)
```

### MOD003 - full namespace qualification in code

Shorten a path when the import keeps its meaning clear.  
Check that it still resolves to the same item.

Before:

```rust
fn f() { std::sync::Arc::new(1); }
```

After:

```rust
use std::sync::Arc;

fn f() { Arc::new(1); }
```

An existing `use std::sync::Arc as Shared;` gives `Shared::new(1)` instead.

- The check recognizes `crate::`, `::`, `std`, `core`, `alloc` and names
  from unconditional `extern crate` declarations.
- It skips `self::`, `super::`, imported names and paths where a local name
  or `use ...::*` could change the meaning.
- It also skips imports, macros, attributes and functions containing `cfg`
  or `cfg_attr` conditions.

See [C# MOD003] for `using` and namespace aliases.

#### MOD003 CLI output

```text
$ rust-llm-tidy --no-config --include MOD003 example.rs
example.rs:1: hint[MOD003]: path `std::sync::Arc::new` includes the full namespace.
Why: full namespace prefixes give readers longer lines to scan before reaching the item name, making code harder to understand.
Suggestions:
- If clear at the call site, add `use std::sync::Arc;` at module scope and use `Arc::new`.
- Import a parent module if the bare name loses context: for example, import `std::process` and use `process::id()`, not `id()`.
- Keep the full path if shortening would reduce clarity or create a name conflict.
- Verify the shorter path resolves to the same item; this hint uses syntax, not compiler name resolution. (fn `f`)
```

If the file already imports `Arc`:

```text
$ rust-llm-tidy --no-config --include MOD003 example.rs
example.rs:3: hint[MOD003]: path `std::sync::Arc::new` includes the full namespace.
Why: full namespace prefixes give readers longer lines to scan before reaching the item name, making code harder to understand.
Suggestions:
- If clear at the call site, use `Arc::new`; `Arc` is already imported.
- Import a parent module if the bare name loses context: for example, import `std::process` and use `process::id()`, not `id()`.
- Keep the full path if shortening would reduce clarity or create a name conflict.
- Verify the shorter path resolves to the same item; this hint uses syntax, not compiler name resolution. (fn `f`)
```

### MOD004 - sole-caller module nesting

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

#### MOD004 CLI output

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

#### MOD004 in C#

C# counts namespaces in the nearest `.csproj` and its project references.  
Unrelated projects can share namespace names without affecting each other.

- Calls from `[Test]`, `[TestMethod]`, `[Fact]` or `[Theory]` members don't
  count.  
  Other tests may count.
- Check aliases, `global using`, reflection, string-built names, `nameof`,
  `dynamic`, implicit extension imports and source generators for hidden uses.

### MOD005 - lone `mod.rs` directory

If the folder contains only `mod.rs`, consider using one file instead:

```text
Before: src/banana/mod.rs
After:  src/banana.rs
```

Keep `mod banana;` in the parent.  
The lint reports line 1 but never moves files.

Hidden or ignored files, assets and subdirectories all count.  
The check skips symlinks and warns on unreadable directories.

You need a file on disk, but no Cargo manifest.

#### MOD005 CLI output

```text
$ rust-llm-tidy --no-config --include MOD005 src/banana/mod.rs
src/banana/mod.rs:1: hint[MOD005]: directory `banana/` contains only `mod.rs`.

Why: This directory adds a navigation step without grouping other files.

Suggestions:
- Consider moving `banana/mod.rs` to `banana.rs` and removing the empty directory.
- Check relative `include!`, `include_str!`, `include_bytes!`, and `#[path]` paths,
  and explicit references to the old location. Preserve behavior; do not overwrite an existing file. (file)
```

### LEN001 - oversized function or method

Review Rust function bodies over 100 code lines by default.  
Signatures, blanks and comment-only lines don't count.

Tests and inner functions count too.  
An inner function's lines also count toward its enclosing function.

#### LEN001 threshold options

```yaml
method_length:
  max_lines: 100  # Review functions with more than 100 lines of code.
```

#### LEN001 CLI output

```text
$ rust-llm-tidy --no-config --include LEN001 src/merge.rs
src/merge.rs:2: hint[LEN001]: fn `merge_all` has 101 body lines (blank and comment-only lines excluded),
over the 100-line budget (method_length.max_lines).
Why:
- Long functions can make readers track too much control flow and local state.
- Named, cohesive steps can help readers follow the flow without tracking every detail.
Suggestions:
- Consider extracting cohesive steps into functions named for what they do,
  so the outer function reads as an overview of the flow.
- Keep closely related work together. Avoid new types, forwarding wrappers,
  or a wider public API solely to shorten the body.
- Preserve behavior and performance. Avoid extra allocations, cloning, or
  repeated work; measure performance-sensitive changes.
- Mark extracted functions as `#[inline]` if needed.
- Inner functions still count toward the enclosing body.
- Keep the body intact if splitting would make it harder to follow or slower. (fn `merge_all`)
```

### SYM - configured symbol policies

Use [symbol rules] to match text, check Rust and C# calls, or exclude
declarations from checks and edits.

For example, the built-in capacity reminder checks `Vec::new()`:

```rust
fn example() { let items = Vec::<u8>::new(); }
```

#### SYM CLI output

```text
$ rust-llm-tidy --no-config --all-lines --include SYM src/lib.rs
src/lib.rs:1: reminder[SYM]: PERF001: API performance reminder: `Vec::new()` starts with zero capacity.

Why: filling it afterwards can repeatedly reallocate as it grows.

Suggestions:
- If the expected element count is known, use `Vec::with_capacity(count)`.
- Keep `Vec::new()` when the final size is unknown; a wrong guess wastes memory. (call `Vec::<u8>::new`)
```

### DUP001 - same-file textual duplication

By default, this flags five lines repeated in three separate places in one
file.  
Only lines with a letter or number count toward the five.

For example, adding `metrics` repeats five settings even though each host
differs:

```rust
let primary = ConnectionOptions {
    host: "primary.internal",
    port: 443,
    tls: true,
    timeout_secs: 30,
    retries: 3,
    keep_alive: true,
};
let backup = ConnectionOptions {
    host: "backup.internal",
    port: 443,
    tls: true,
    timeout_secs: 30,
    retries: 3,
    keep_alive: true,
};
let metrics = ConnectionOptions {
    host: "metrics.internal",
    port: 443,
    tls: true,
    timeout_secs: 30,
    retries: 3,
    keep_alive: true,
};
```

If those defaults belong together, put them in `ConnectionOptions::new`:

```rust
let primary = ConnectionOptions::new("primary.internal");
let backup = ConnectionOptions::new("backup.internal");
let metrics = ConnectionOptions::new("metrics.internal");
```

One complete copy must fit inside a single block of changed lines.  
The other copies can be anywhere in the file.

Use `--all-lines` to check without a diff.

Matching ignores leading and trailing whitespace by default.  
See the [example config] to change the limits or match whitespace exactly.

#### DUP001 CLI output

```text
$ rust-llm-tidy --no-config --include DUP001 input.rs
input.rs:19: reminder[DUP001]: 5 meaningful lines repeat at 3 non-overlapping sites in this file. Locations: 3-7, 11-15, 19-23.

Why:
- Less repeated code is easier to audit and keep consistent.

Suggestions:
- Consider a constructor or helper if it preserves behavior, contracts, and performance.
- A useful refactor may not clear this reminder. That is OK; do not force further changes just to silence it. (source sequence)
```

## Config

Use a code to skip one check or `lints` to skip them all:

```yaml
exclude:
  - paths: ["tests/**/*.rs"]
    rules: [DOC001]
  - paths: ["**/generated/**/*"]
    rules: [lints]  # Other operations can still edit these files.
```

To skip all processing, use `exclude_files` instead.  
See the [example config] for path rules.

## JSON output

`--json` (also `--output-mode json`) sends one array to stdout instead of
text diagnostics to stderr.

```bash
rust-llm-tidy --checks-only --include DOC001 --json src/lib.rs
```

For the [DOC001] example before the fix:

```json
[
  {
    "path": "src/lib.rs",
    "line": 1,
    "severity": "error",
    "code": "DOC001",
    "message": "non-private item is missing a doc comment.\n\nWhy: Readers need its purpose and contract without tracing the implementation.\n\nSuggestions:\n- Add `///` docs describing its purpose and actual contract, based on the implementation and relevant callers.",
    "item_kind": "fn",
    "item_name": "load",
    "title": "missing documentation"
  }
]
```

An empty report is `[]`.  
You still get a report when lint errors or proposed edits fail the run.

- `path` and `line` locate the finding.  
  Lines start at 1 or use `null` when no single line applies.
- `code`, `title` and `message` identify and explain the finding.  
  Changes have no `title` (`null`).
- `item_kind` and `item_name` describe the affected item.  
  Unnamed items have `item_name: null`.
- `severity` is `error`, `warning`, `hint`, `reminder` or `ai_reminder` for
  findings and `success` for edits.

## Hints and reminders

Hints suggest improvements.  
Reminders use [changed lines] by default.

Text output groups these separately and puts AI guidance last under
`Reminders for AI Language Models`.  
GitHub reports collapse that group.

## Change reporting

Normal runs report applied edits.  
`--dry-run` reports proposed edits and exits non-zero if any are needed.

Previews check the original files, so lint findings can differ after a fix.

| Operation | Code      | One record per                             |
| --------- | --------- | ------------------------------------------ |
| [tables]  | `FIX`     | File with realigned tables (`line: null`)  |
| [fences]  | `FIX`     | Changed opening or closing fence line      |
| [links]   | `FIX`     | Distinct link substitution (`line: null`)  |
| [reorder] | `REORDER` | Reported item move or member group reorder |
| [vis]     | `VIS`     | Item with narrower visibility              |
| [spacing] | `FIX`     | Inserted blank line                        |

For [spacing], the line points to the next member's first comment, attribute
or declaration in the input.

Text mode prints changes to stderr:

```text
src/lib.rs:2: success[REORDER]: rearrange fn run from pos 2 to pos 1 (before helper) (fn `run`)
```

[JSON output] includes changes in the same array as findings:

```json
[
  {
    "path": "src/lib.rs",
    "line": 2,
    "severity": "success",
    "code": "REORDER",
    "message": "rearrange fn run from pos 2 to pos 1 (before helper)",
    "item_kind": "fn",
    "item_name": "run",
    "title": null
  }
]
```

## Library access

For changed-line reporting, `run` needs `RunOptions::git_changed` or
`diff_base`.  
For checks without Git, see [library usage].

[DOC001]: #doc001---missing-documentation
[DOC002]: #doc002---missing-errors-section
[DOC003]: #doc003---vague-errors-section
[DOC004]: #doc004---missing-arguments-section
[DOC005]: #doc005---undocumented-parameter
[DOC006]: #doc006---placeholder-text
[DOC008]: #doc008---error-variants-out-of-alphabetical-order
[DOC009]: #doc009---module-file-without-top-level-docs
[DOC010]: #doc010---doc-sections-out-of-standard-order
[section order]: #doc010---doc-sections-out-of-standard-order
[DOC011]: #doc011---missing-returns-section-or-returns-tag
[TEXT001]: text-lints.md#text001---oversized-paragraph
[TEXT002]: text-lints.md#text002---long-line
[TEXT003]: text-lints.md#text003---long-sentence
[TEXT004]: text-lints.md#text004---header-opener-shape
[TEXT005]: text-lints.md#text005---fenced-code-block-without-a-language-tag
[TEXT006]: text-lints.md#text006---verbose-synonyms
[TEXT007]: text-lints.md#text007---passive-voice-and-past-behaviour
[TEXT008]: text-lints.md#text008---dense-bullet-list
[TEXT009]: text-lints.md#text009---forbidden-characters
[TEXT010]: text-lints.md#text010---documentation-context
[TEST001]: #test001---non-behavioral-test-name
[TEST002]: #test002---test-missing-its-summary-comment
[MOD001]: #mod001---oversized-module
[MOD002]: #mod002---function-local-use-without-cfg
[MOD003]: #mod003---full-namespace-qualification-in-code
[MOD004]: #mod004---sole-caller-module-nesting
[MOD005]: #mod005---lone-modrs-directory
[LEN001]: #len001---oversized-function-or-method
[SYM]: #sym---configured-symbol-policies
[DUP001]: #dup001---same-file-textual-duplication
[C# MOD003]: languages/lints/csharp.md#mod003---full-namespace-qualification-in-code
[lints for C#]: languages/lints/csharp.md
[text lints]: text-lints.md
[symbol rules]: symbol-rules.md
[example config]: ../.rust-llm-tidy.example.yml
[changed lines]: #reporting-scope
[JSON output]: #json-output
[change reporting]: #change-reporting
[tables]: tables.md
[fences]: fences.md
[links]: links.md
[reorder]: reorder.md
[vis]: vis.md
[spacing]: spacing.md
[library usage]: ../src/rust-llm-tidy/README.MD
