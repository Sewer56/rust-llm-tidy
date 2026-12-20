# DUP001 - same-file textual duplication

**Reminder** · Reports only on changed lines by default

By default, this flags five lines repeated in three separate places in one
file.  
Only lines with a letter or number count toward the five.

For example, adding `metrics` repeats five settings even though each host
differs:

```rust
let primary = ConnectionOptions {
    host: "primary.internal",
    port: 443,
    tls: true,
    timeout_secs: 30,
    retries: 3,
    keep_alive: true,
};
let backup = ConnectionOptions {
    host: "backup.internal",
    port: 443,
    tls: true,
    timeout_secs: 30,
    retries: 3,
    keep_alive: true,
};
let metrics = ConnectionOptions {
    host: "metrics.internal",
    port: 443,
    tls: true,
    timeout_secs: 30,
    retries: 3,
    keep_alive: true,
};
```

If those defaults belong together, put them in `ConnectionOptions::new`:

```rust
let primary = ConnectionOptions::new("primary.internal");
let backup = ConnectionOptions::new("backup.internal");
let metrics = ConnectionOptions::new("metrics.internal");
```

One complete copy must fit inside a single block of changed lines.  
The other copies can be anywhere in the file.

Use `--all-lines` to check without a diff.

Matching ignores leading and trailing whitespace by default.  
See the [example config] to change the limits or match whitespace exactly.

## CLI output

```text
$ rust-llm-tidy --no-config --include DUP001 input.rs
input.rs:19: reminder[DUP001]: 5 meaningful lines repeat at 3 non-overlapping sites in this file. Locations: 3-7, 11-15, 19-23.

Why:
- Less repeated code is easier to audit and keep consistent.

Suggestions:
- Consider a constructor or helper if it preserves behavior, contracts, and performance.
- A useful refactor may not clear this reminder. That is OK; do not force further changes just to silence it. (source sequence)
```

[example config]: ../../../.rust-llm-tidy.example.yml