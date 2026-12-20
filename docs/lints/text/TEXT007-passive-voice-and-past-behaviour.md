# TEXT007 - passive voice and past behaviour

**AI reminder** · Reports only on changed lines by default

This AI reminder flags possible passive voice and implementation history.  
Check the meaning before rewriting.

```text
Before: Errors are returned by the scanner.
After:  The scanner returns errors.

Before: This no longer panics.
After:  This returns an error. (Only if that's what the code does.)
```

## CLI output

```text
$ rust-llm-tidy --no-config --all-lines --include TEXT007 src/lib.rs
src/lib.rs:1: ai_reminder[TEXT007]: passive construction: `are returned`.
Why: Passive actions can obscure who does what. Readers usually need current behavior, not implementation history.
Suggestions:
  - Check the implementation before rewriting; this heuristic can flag valid state descriptions and runtime history.
  - For passive actions, name the actor and action when known; do not invent an actor or change the meaning.
  - For implementation history, state verified current behavior in present tense; remove old/new comparisons and redundant `now` or `currently` labels.
  - Delete sentences only when they contain implementation history alone; do not invent replacement behavior.
  - Preserve valid state descriptions, runtime history, exact conditions, guarantees, limitations, and code identifiers.
  - Keep implementation history out of comments and API docs, including internals, tests, and helpers. Use release or migration notes only for a genuine public-API compatibility concern. (file)
```

## Detection details

Each line gets at most one reminder.  
Passive voice takes priority over history wording.

- Passive voice: a form of `be` followed by a likely past participle.
  State descriptions such as `is required` and `is deprecated` pass.
- History: `no longer`, `previously` or `prior to this change`.
  Runtime descriptions such as `before validation` pass.

See [detection exceptions] for more examples.

## When to run TEXT007

TEXT007 defaults to changed lines.  
Use `--all-lines` or `lint_scopes: {TEXT007: all}` to check whole files.

To turn it off:

```yaml
passive_narration:
  enable: false
```

Explicitly including `TEXT007` overrides this setting, but including `lints`
doesn't.  
Exclusions and [reporting scope] still apply.

## Release notes

By default, the history check skips `CHANGELOG*`, `MIGRATION*` and files
under `releases/`, regardless of case.  
Passive voice still counts.

To check both in release notes:

```yaml
passive_narration:
  suppress_in_release_notes: false
```

[detection exceptions]: ../../../src/rust-llm-tidy/src/rules/lint/text/text007_passive_narration/mod.rs
[reporting scope]: ../../lints.md#reporting-scope