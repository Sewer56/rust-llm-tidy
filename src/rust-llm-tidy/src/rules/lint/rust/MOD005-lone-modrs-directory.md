# MOD005 - lone `mod.rs` directory

**Hint** · Reports on all lines by default

<!-- guidance -->

If a folder contains only `mod.rs`, consider using one file instead.

Example:

```text
Before: src/banana/mod.rs
After:  src/banana.rs
```

Why: Readers can open the module without going through an extra folder.

Suggestions:
- Check the destination first; do not overwrite an existing file.
- Update references to the old path.
- Check paths in `include!`, `include_str!`, `include_bytes!` and `#[path]`.
- Remove the folder only if it's empty.

<!-- /guidance -->

In this example, keep `mod banana;` in the parent.
The lint reports line 1 but never moves files.

Hidden or ignored files, assets and subdirectories all count.
The check skips symlinks and warns on unreadable directories.

You need a file on disk, but no Cargo manifest.
