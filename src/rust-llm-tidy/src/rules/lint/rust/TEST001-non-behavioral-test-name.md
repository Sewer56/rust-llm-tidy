# TEST001 - non-behavioral test name

**Warning** · Reports on all lines by default

<!-- guidance -->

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

Why: Behavioral names help readers understand a test's claim without opening
its body.

Suggestions:
- Rename it to describe the behavior asserted, using
  `subject_should_expectation`.
- Add `_when_condition` only for conditional or edge behavior.

<!-- /guidance -->

The check recognizes `#[test]`, `#[rstest]`, `#[test_case]` and qualified
forms such as `#[tokio::test]`.
