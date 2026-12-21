# TEST001 - non-behavioral test name

**Warning** · Reports on all lines by default

<!-- guidance -->

Name the test after the behavior you expect.
Avoid names like `test`, `test_*`, `case_*` and `test1`.

Example (before):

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
fn parse_should_accept_leading_zeroes() {
    // Arrange
    let input = "008";

    // Act
    let number = input.parse::<u32>();

    // Assert
    assert_eq!(number, Ok(8));
}
```

Why: A failure like `test_parse` doesn't tell you which input broke the parser.

Suggestions:
- Name what you test and what should happen.
- Add the condition if it matters, like `leading_zeroes`.

<!-- /guidance -->

The check recognizes `#[test]`, `#[rstest]`, `#[test_case]` and qualified
forms such as `#[tokio::test]`.
