# Spacing

`spacing` adds blank lines in Rust and C#.

## Before standalone comments

**Before**

```csharp
[Fact]
public void Load_rejects_unknown_keys()
{
    // Arrange
    var loader = new Loader();
    // Act
    var error = Record.Exception(() => loader.Load("unknown")); // <- bad key
    // Assert
    Assert.IsType<ArgumentException>(error); // <- rejected
}
```

**After**

```csharp
[Fact]
public void Load_rejects_unknown_keys()
{
    // Arrange
    var loader = new Loader();

    // Act
    var error = Record.Exception(() => loader.Load("unknown")); // <- bad key

    // Assert
    Assert.IsType<ArgumentException>(error); // <- rejected
}
```

## After multiline blocks

**Before**

```rust
let num_items = items.len();
for i in 0..num_items {
    process_item(items, i);
}
let result = unsafe { collect_results() }; // No blank line after a one-line block.
save_result(result);
```

**After**

```rust
let num_items = items.len();
for i in 0..num_items {
    process_item(items, i);
}

let result = unsafe { collect_results() }; // No blank line after a one-line block.
save_result(result);
```

## Between members

**Before**

```rust
struct Edge {
    /// Address of the source instruction.
    source: u32,
    /// Address of the destination instruction.
    target: u32,
}
```

**After**

```rust
struct Edge {
    /// Address of the source instruction.
    source: u32,

    /// Address of the destination instruction.
    target: u32,
}
```

- **Rust:** braced structs, unions, enums, traits and `impl` blocks.
- **C#:** classes, structs, interfaces, records and enums.
  Inside `#if`, only nested blocks get spacing.
- **Skipped:** same-line members, Rust tuple and unit structs, and C#
  positional record parameters.

## Reference

- Skips files with syntax errors unless [`exclude_edits`] makes them fail.

`rust_llm_tidy::rules::transform::fix_spacing` returns the text and one edit
per inserted line.

[`exclude_edits`]: symbol-rules.md#declaration-exclusions
