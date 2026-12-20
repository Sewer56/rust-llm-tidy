# MOD005 - lone `mod.rs` directory

**Hint** · Reports on all lines by default

<!-- guidance -->

If the folder contains only `mod.rs`, consider using one file instead:

```text
Before: src/banana/mod.rs
After:  src/banana.rs
```

Why: This directory adds a navigation step without grouping other files.

Suggestions:
- Remove the empty directory after the move.
- Check relative `include!`, `include_str!`, `include_bytes!` and `#[path]`
  paths and explicit references to the old location.
- Preserve behavior; do not overwrite an existing file.

<!-- /guidance -->

Keep `mod banana;` in the parent.
The lint reports line 1 but never moves files.

Hidden or ignored files, assets and subdirectories all count.
The check skips symlinks and warns on unreadable directories.

You need a file on disk, but no Cargo manifest.
