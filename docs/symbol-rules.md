# Symbol rules

Add `symbol_rules` to `.rust-llm-tidy.yml` to flag calls, find text or skip
checks for specific functions and types.

## Example config

Keep the rules you need. Uncomment optional settings to try them.

```yaml
symbol_rules:
  # Rust calls
  - symbol: load_data                  # Also matches storage::load_data().
    languages: [rust]                  # Omit for both Rust and C#.
    title: Check the cache             # Hints need a title and a message.
    message: Use the cached data if it's still valid.
    # extensions: [rs]                 # No leading dot.
    # target: usage                    # Default: match calls.
    # action: hint                     # Default: report a finding.
    # zero_arguments: true             # Match only calls without arguments.
    # severity: reminder               # Default for custom hints.
    # scope: changed_lines             # Use all to include unchanged lines.

  # C# arrays
  - symbol: new[]
    array_kind: explicit_sized_vector  # Match new T[length].
    no_initializer: true               # Skip arrays with initial values.
    title: Array initialization
    message: Check whether this array needs zeroes before its first use.

  # Text search
  - regex: '\bTODO\b'                  # Match the whole word.
    extensions: [rs, cs, py]
    comments: only                     # Skip code and strings.
    title: Unfinished work
    message: Check whether this task still needs doing.

  # Generated code
  - regex: 'generated_.*'              # Match the full declaration name.
    target: declaration                # Match the definition, not calls.
    action: exclude
    exclude_lints: [DOC001]            # Skip only the missing-docs check.
    exclude_edits: false               # Allow built-in edits.
    # exclude_post_process: true       # Skip external tools for the file.
```

Validate the config and preview the hints:

```bash
rust-llm-tidy --validate
rust-llm-tidy --checks-only --include SYM --all-lines src
```

## Symbol matching

The `load_data` rule matches calls by name:

```rust
load_data();          // Matches.
storage::load_data(); // Matches the same name at the end of the path.
reload_data();        // Different name.
let load = load_data; // No call.
```

Match the name as written, including case, but leave out generic arguments.  
Use `::` in the config, even for C#.

| Code                         | `symbol`             |
| ---------------------------- | -------------------- |
| `value.to_string()` in Rust  | `to_string`          |
| `format!("{value}")` in Rust | `format!`            |
| `Console.WriteLine()` in C#  | `Console::WriteLine` |
| `new Widget()` in C#         | `Widget::new`        |

The check doesn't follow aliases, distinguish overloads or expand macros.  
It can't infer the type of `value` or match `new()` to `Widget::new`.

## Regex matching

Use `comments` to choose where a regular expression (`regex`) searches:

- `include` (default): the whole file, including strings and comments.
- `exclude`: outside comments.
- `only`: each comment, including its markers.

With `only` or `exclude`, matches can't cross a comment boundary.  
`^` and `$` apply to each part you search.

If the tool can't identify comments, it warns and skips those rules.  
`include` still works.

Patterns match anywhere and respect case by default.  
Use `(?i)` to ignore case, `(?m)` for line boundaries or `(?s)` to let `.`
match newlines.

Matches from one pattern don't overlap.  
If two patterns match at the same position, the first rule wins.

## Declaration regex matching

Use `target: declaration` to match a function or type where you define it.  
The pattern must match the **whole name**, including modules or namespaces.

```rust
mod internal {
    fn load() {} // internal::load
}
```

```csharp
namespace Internal {
    class Store {
        void Load() {} // Internal::Store::Load
    }
}
```

Use `internal::.*` for the Rust module or `Internal::.*` for the C# namespace.

## Declaration exclusions

The [example config] skips DOC001 for names starting with `generated_`:

```rust
pub fn generated_load() {} // Skips DOC001.
pub fn load() {}           // Still needs docs.
```

Choose what to protect:

- `exclude_lints` defaults to `true`: skip all checks on the declaration.  
  List codes to skip just those checks, or use `false` or `[]` to keep them all.
- `exclude_edits` defaults to `true`: skip built-in edits to the code and
  its docs.
- `exclude_post_process` defaults to `false`: **external commands can still
  edit the code**.  
  Set it to `true` to skip those commands for the whole file.

Exclusions add up, regardless of order.  
`false` can't undo another rule's protection.

Exclusions work even with `SYM` or all lints off.  
File-wide checks like `MOD001` still apply when enabled.

If a syntax error prevents the tool from identifying code to protect,
processing fails for that file.

## Fields

Each rule needs exactly one of `symbol` or `regex`.

- `target`: `usage` (default) or `declaration`.
- `action`: `hint` (default) or `exclude` for declarations only.
- `languages`: `rust`, `csharp` or both (default).  
  For text searches, use `extensions` instead.
- `extensions`: `rs` or `cs` for calls and declarations, or any [text lint]
  extension for text searches.  
  Use `rs` or `RS`, not `.rs`.

If you set both filters, files must match both.  
Neither filter adds files to the run.

### Hint output

Supply a nonblank `title` and `message` for each hint.  
The CLI prints the title first.

- `severity`: `reminder` (default), `hint`, `warning`, `error` or
  `ai_reminder`. Only `error` fails the check.
- `scope`: `all` or `changed_lines`. See [reporting scope] for defaults.

The first matching custom hint wins for each call or declaration.  
Text matches and [built-in symbols] can report separately at the same spot.

### Usage constraints

These options apply only to `symbol` rules with `target: usage`:

- `zero_arguments: true` matches `build()` but not `build(8)`.
  Use `false` to require arguments.
- `no_initializer: true` skips calls or arrays with an initializer.
  Use `false` to require one.

Omit either option to allow both forms.  
Here's what the `new[]` rule in the [example config] matches:

```csharp
var empty = new byte[8];       // Matches: one length, no initializer.
var filled = new byte[] { 1 }; // Has an initializer.
var matrix = new byte[2, 4];   // Two dimensions.
```

`explicit_sized_vector` requires `new T[length]` where `T` isn't an array.  
`any` also matches other array forms, including `new[] { 1 }`.

Array sizes don't count as call arguments.  
The hint points to `new` and skips `stackalloc` and collection expressions.

## Built-in symbols

Two checks report as `SYM` reminders on changed lines by default:

- `PERF001`: review the starting capacity of [Rust containers] and
  [C# containers].
- `PERF002`: check whether a [C# array] created with `new T[length]` needs
  initial zeroes.

```yaml
perf_hints: [PERF001]  # Keep only the capacity check.
```

Omit `perf_hints` for both, or set it to `[]` for neither.  
This doesn't affect custom rules.

Use `SYM` in `lint_scopes`, `--include` and `--exclude`, not `PERF001` or
`PERF002`.

## Configuration errors

`rust-llm-tidy --validate` numbers rules starting at 1.

- Check for unknown fields, unsupported values and empty filter lists.
- Use `comments` only for text searches and `exclude_*` only for exclusions.
- Omit `title`, `message`, `scope` and call options from exclusions.
- Check regex syntax or simplify patterns that exceed the library's limits.

[example config]: #example-config
[text lint]: text-lints.md
[reporting scope]: lints.md#reporting-scope
[built-in symbols]: #built-in-symbols
[Rust containers]: ../src/rust-llm-tidy/src/rules/lint/symbols/builtins/rust_capacity.rs
[C# containers]: ../src/rust-llm-tidy/src/rules/lint/symbols/builtins/csharp_capacity.rs
[C# array]: ../src/rust-llm-tidy/src/rules/lint/symbols/builtins.rs
