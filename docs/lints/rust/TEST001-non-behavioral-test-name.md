# TEST001 - non-behavioral test name

**Warning** · Reports on all lines by default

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

## CLI output

```text
$ rust-llm-tidy --no-config --include TEST001 src/lib.rs
src/lib.rs:1: warning[TEST001]: test function `test_parse` uses a discouraged test-name pattern.

Why: Behavioral names help readers understand a test's claim without opening its body.

Suggestions:
- Rename it to describe the behavior asserted, using `subject_should_expectation`.
- Add `_when_condition` only for conditional or edge behavior. (fn `test_parse`)
```