# MOD005 - lone `mod.rs` directory

**Hint** · Reports on all lines by default

If the folder contains only `mod.rs`, consider using one file instead:

```text
Before: src/banana/mod.rs
After:  src/banana.rs
```

Keep `mod banana;` in the parent.  
The lint reports line 1 but never moves files.

Hidden or ignored files, assets and subdirectories all count.  
The check skips symlinks and warns on unreadable directories.

You need a file on disk, but no Cargo manifest.

## CLI output

```text
$ rust-llm-tidy --no-config --include MOD005 src/banana/mod.rs
src/banana/mod.rs:1: hint[MOD005]: directory `banana/` contains only `mod.rs`.

Why: This directory adds a navigation step without grouping other files.

Suggestions:
- Consider moving `banana/mod.rs` to `banana.rs` and removing the empty directory.
- Check relative `include!`, `include_str!`, `include_bytes!`, and `#[path]` paths,
  and explicit references to the old location. Preserve behavior; do not overwrite an existing file. (file)
```