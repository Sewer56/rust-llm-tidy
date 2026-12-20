# DOC004 - missing `Arguments` section

**Warning** · Reports on all lines by default

<!-- guidance -->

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

Why: Readers need parameter roles and constraints to supply appropriate
inputs.

Suggestions:
- Add a `# Arguments` section describing the existing parameters and their
  actual roles and constraints.
- Do not change the signature or behavior to satisfy this lint.

<!-- /guidance -->

`# Arguments`, `# Parameters` and `# Params` all work, including their
singular forms.
Capitalization doesn't matter.
