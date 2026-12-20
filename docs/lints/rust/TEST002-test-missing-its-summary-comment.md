# TEST002 - test missing its summary comment

**Reminder** · Reports only on changed lines by default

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

## CLI output

```text
$ rust-llm-tidy --no-config --all-lines --include TEST002 src/lib.rs
src/lib.rs:1: reminder[TEST002]: test function `parse_accepts_leading_zeroes` is missing a short explanatory comment above its attributes.

Why: Readers need to understand why this test matters without tracing its body.

Suggestions:
- Explain the requirement, edge case, or regression the test protects against.
- Add context rather than restating the test name.
- Consider Arrange–Act–Assert: setup, action, then assertions, separated by comments. (fn `parse_accepts_leading_zeroes`)
```