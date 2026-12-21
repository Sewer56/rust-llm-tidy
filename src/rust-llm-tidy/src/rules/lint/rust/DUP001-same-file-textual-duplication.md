# DUP001 - same-file textual duplication

**Reminder** · Reports only on changed lines by default

<!-- guidance -->

Look for copies that should change together.

Example: Three connections use the same settings except for the host.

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

After moving the shared settings into `ConnectionOptions::new`:

```rust
let primary = ConnectionOptions::new("primary.internal");
let backup = ConnectionOptions::new("backup.internal");
let metrics = ConnectionOptions::new("metrics.internal");
```

Why: It's easy to update one copy and miss another.

Suggestions:
- Share a helper only if it keeps the same behavior and performance.
- Keep separate copies if they need to change independently.
- Stop when the code is clearer, even if the reminder stays.

<!-- /guidance -->

By default, the check looks for five lines repeated in three places in one file.
Only lines with a letter or number count toward the five.

One complete copy must fit inside a single block of changed lines.
The other copies can be anywhere in the file.

Use `--all-lines` to check without a diff.

Matching ignores leading and trailing whitespace by default.
See the [example config] to change the limits or match whitespace exactly.

[example config]: ../../../../../../.rust-llm-tidy.example.yml
