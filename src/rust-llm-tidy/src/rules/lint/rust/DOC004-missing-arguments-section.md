# DOC004 - missing `Arguments` section

**Warning** · Reports on all lines by default

<!-- guidance -->

Use `# Arguments` to tell callers what to pass.

```diff
 /// Greets a user.
+///
+/// # Arguments
+/// - `name`: `greet` trims whitespace at both ends before printing.
 pub fn greet(name: &str) {
     let name = name.trim();
     println!("Hello, {name}");
 }
```

You can omit `# Arguments` when the body has one line of code or one
top-level statement or expression.
Here, the assignment and `self` share a line:

```rust
impl Config {
    /// Sets the port and returns the updated configuration.
    pub fn with_port(mut self, port: u16) -> Self {
        self.port = port; self
    }
}
```

Why: `&str` doesn't tell callers whether to trim the name first.

Suggestions:
- Give each parameter except `self` one line.

<!-- /guidance -->

`# Arguments`, `# Parameters` and `# Params` all work, including their
singular forms.
Capitalization doesn't matter.
