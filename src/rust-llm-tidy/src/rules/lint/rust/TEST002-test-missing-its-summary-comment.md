# TEST002 - test missing its summary comment

**Reminder** · Reports only on changed lines by default

<!-- guidance -->

Put `//` or `///` directly above the test attributes, with no blank line.

Example (before):

```rust
#[test]
fn parse_should_accept_leading_zeroes() {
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
fn parse_should_accept_leading_zeroes() {
    // Arrange
    let input = "008";

    // Act
    let number = input.parse::<u32>();

    // Assert
    assert_eq!(number, Ok(8));
}
```

Why: The test name says what happens, but may not say why it matters.

Suggestions:
- Explain the requirement or the bug this test guards against.
- Skip details the name already covers.
- For longer tests, use comments to label the steps: Arrange, Act, Assert.

<!-- /guidance -->

This checks for a comment, not its wording.
Changing only the test body won't trigger a changed-line reminder.

Rust checks top-level tests and test methods, even in `impl` blocks inside
ordinary inline modules.
It skips free functions in inline modules and tests inside `#[cfg(test)]`
modules.
