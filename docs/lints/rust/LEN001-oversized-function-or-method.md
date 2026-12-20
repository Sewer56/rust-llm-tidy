# LEN001 - oversized function or method

**Hint** · Reports on all lines by default

Review Rust function bodies over 100 code lines by default.  
Signatures, blanks and comment-only lines don't count.

Tests and inner functions count too.  
An inner function's lines also count toward its enclosing function.

## Threshold options

```yaml
method_length:
  max_lines: 100  # Review functions with more than 100 lines of code.
```

## CLI output

```text
$ rust-llm-tidy --no-config --include LEN001 src/merge.rs
src/merge.rs:2: hint[LEN001]: fn `merge_all` has 101 body lines (blank and comment-only lines excluded),
over the 100-line budget (method_length.max_lines).
Why:
- Long functions can make readers track too much control flow and local state.
- Named, cohesive steps can help readers follow the flow without tracking every detail.
Suggestions:
- Consider extracting cohesive steps into functions named for what they do,
  so the outer function reads as an overview of the flow.
- Keep closely related work together. Avoid new types, forwarding wrappers,
  or a wider public API solely to shorten the body.
- Preserve behavior and performance. Avoid extra allocations, cloning, or
  repeated work; measure performance-sensitive changes.
- Mark extracted functions as `#[inline]` if needed.
- Inner functions still count toward the enclosing body.
- Keep the body intact if splitting would make it harder to follow or slower. (fn `merge_all`)
```