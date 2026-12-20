# DOC004 - missing `Arguments` section

**Warning** · Reports on all lines by default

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

## CLI output

```text
$ rust-llm-tidy --no-config --include DOC004 src/lib.rs
src/lib.rs:1: warning[DOC004]: pub fn with parameters is missing a `# Arguments` doc section.

Why: Readers need parameter roles and constraints to supply appropriate inputs.

Suggestions:
- Add a `# Arguments` section describing the existing parameters and their actual roles and constraints.
- Do not change the signature or behavior to satisfy this lint. (fn `greet`)
```