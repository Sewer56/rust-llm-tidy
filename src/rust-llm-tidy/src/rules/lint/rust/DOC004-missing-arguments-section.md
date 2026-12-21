# DOC004 - missing `Arguments` section

**Warning** · Reports on all lines by default

<!-- guidance -->

Add `# Arguments` to a `pub fn` with named parameters other than `self`.

Example (before):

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
/// - `name`: The name to print in the greeting.
pub fn greet(name: &str) {
    println!("Hello, {name}");
}
```

Why: A type like `&str` doesn't tell callers what text to pass.

Suggestions:
- Give each parameter except `self` one line.
- Say what to pass and which values the function accepts.

<!-- /guidance -->

`# Arguments`, `# Parameters` and `# Params` all work, including their
singular forms.
Capitalization doesn't matter.
