# LEN001 - oversized function or method

**Hint** · Reports on all lines by default

<!-- guidance -->

Consider splitting a long function into smaller steps.

Why: It's easy to lose track of what changes in a long function.

Suggestions:
- Look for a step you can name, like `validate_config`.
- Keep the helper private and avoid extra copies or repeated work.
- Don't split a function if it makes the code slower or harder to read.

<!-- /guidance -->

The default limit is 100 lines of Rust code inside the function.
Signatures, blank lines and comment-only lines don't count.

Tests and inner functions count too.
An inner function's lines also count toward its enclosing function.

## Threshold options

```yaml
method_length:
  max_lines: 100  # Review functions with more than 100 lines of code.
```
