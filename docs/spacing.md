# Spacing

Add a blank line between two Rust or C# members when either has docs or
attributes.

```bash
rust-llm-tidy --include spacing --dry-run src/lib.rs
```

## Before

```rust
struct Edge {
    /// Address of the source instruction.
    source: u32,
    /// Address of the destination instruction.
    target: u32,
}
```

## After

```rust
struct Edge {
    /// Address of the source instruction.
    source: u32,

    /// Address of the destination instruction.
    target: u32,
}
```

The blank line goes before the next member's comments and attributes.  
It matches the preceding line ending, including CRLF.

## Where spacing applies

Spacing runs after [reorder] and [vis].

- **Rust:** braced structs, unions, enums, traits and `impl` blocks.
- **C#:** classes, structs, interfaces, records and enums.
  Members inside `#if` blocks stay untouched.
  A leading `#if` stays with the next member.

Existing blank lines, same-line members, Rust tuple and unit structs, and
C# positional records stay as written.

The tool skips spacing in files with syntax errors.  
If you protect code with `exclude_edits`, a syntax error fails the file
instead.  
See [declaration exclusions].

## Library access

`rust_llm_tidy::rules::transform::fix_spacing` returns the text and one edit
per inserted line.

[Change reporting]

[reorder]: reorder.md
[vis]: vis.md
[declaration exclusions]: symbol-rules.md#declaration-exclusions
[Change reporting]: lints.md#change-reporting
